//! "Ver arquivo": visualização de um DBF/DBC com os códigos traduzidos pelas tabelas `.CNV`
//! indicadas no `.DEF` do TabWin (ver `docs/fontes/tabwin.md`).
//!
//! Semântica usada (manual do TabWin, págs. 86–91, e defcnv.htm): na variável `L/C/S/D/T Descrição,
//! CAMPO, POSIÇÃO, ARQ.CNV`, o código comparado são `T` caracteres do campo a partir da posição
//! inicial (base 1); `T` vem da 1ª linha do CNV. Nada é presumido além disso: código sem
//! categoria aparece como "sem tradução" e entra na cobertura. A tradução **não foi comparada com
//! uma tabulação do TabWin real**; a interface avisa isso.

use crate::dbc;
use crate::dbf::{Cabecalho, Campo, Dbf};
use crate::latin1;
use crate::tabwin_cnv::{Cnv, ModoCnv};
use crate::tabwin_def::{Def, Traducao};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Limite do DBF descomprimido aberto na tela (a tela guarda o arquivo inteiro em memória).
pub const LIMITE_BYTES: usize = 1024 * 1024 * 1024;

struct TraducaoDoCampo {
    variavel: String,
    arquivo_cnv: String,
    /// Posição inicial (base 1) e quantidade de caracteres comparados.
    posicao: usize,
    tamanho: usize,
    modo: ModoCnv,
    mapa: BTreeMap<String, u32>,
    descricoes: BTreeMap<u32, String>,
    faixas: Vec<(f64, u32)>,
    /// Tradução por outro DBF: valor do campo (sem espaços nas pontas) → descrição.
    por_dbf: Option<BTreeMap<String, String>>,
}

/// Lê um DBF relacionado do DEF: chave = campo de mesmo nome que `campo` (ou o 1º campo, como
/// diz o manual do TabWin, pág. 87) e descrição = `campo_descricao`. `None` se o arquivo não
/// abre ou não tem o campo de descrição.
fn mapa_do_dbf(
    bytes: &[u8],
    campo: &str,
    campo_descricao: &str,
) -> Result<BTreeMap<String, String>, String> {
    let aberto = Dbf::abrir(bytes).map_err(|e| e.to_string())?;
    let cab = &aberto.cabecalho;
    let desc = cab
        .indice(campo_descricao.trim())
        .ok_or_else(|| format!("não tem o campo de descrição {}", campo_descricao.trim()))?;
    let chave = cab.indice(campo).unwrap_or(0);
    let mut m = BTreeMap::new();
    for r in aberto.registros() {
        let k = r.texto(chave).trim().to_string();
        if !k.is_empty() {
            // Primeira ocorrência vence, como nos códigos longos do CNV.
            m.entry(k)
                .or_insert_with(|| r.texto(desc).trim().to_string());
        }
    }
    Ok(m)
}

/// Tradutor montado a partir de um DEF e das tabelas CNV que ele cita.
#[derive(Default)]
pub struct Tradutor {
    por_campo: BTreeMap<String, TraducaoDoCampo>,
    /// O que não pôde ser aplicado (CNV não encontrado, tradução por outro DBF, etc.).
    pub avisos: Vec<String>,
}

impl Tradutor {
    /// `ler_cnv(arquivo)` devolve o texto já decodificado do CNV citado pelo DEF, se existir.
    pub fn de_def(def: &Def, ler_cnv: impl Fn(&str) -> Option<String>) -> Self {
        Self::de_def_com_dbf(def, ler_cnv, |_| None)
    }

    /// Como `de_def`, e também traduz pelos DBF que o DEF relaciona (`ler_dbf(arquivo)` devolve
    /// os bytes do DBF citado, se existir).
    pub fn de_def_com_dbf(
        def: &Def,
        ler_cnv: impl Fn(&str) -> Option<String>,
        ler_dbf: impl Fn(&str) -> Option<Vec<u8>>,
    ) -> Self {
        let mut t = Tradutor::default();
        let mut cache_dbf: BTreeMap<String, Result<BTreeMap<String, String>, String>> =
            BTreeMap::new();
        let mut cache: BTreeMap<String, Option<Cnv>> = BTreeMap::new();
        for v in def.variaveis() {
            let campo = v.campo.trim().to_ascii_uppercase();
            let (posicao, arquivo) = match &v.traducao {
                Traducao::Cnv {
                    posicao_inicial,
                    arquivo,
                } => (*posicao_inicial as usize, arquivo.clone()),
                Traducao::Dbf {
                    campo_descricao,
                    arquivo,
                } => {
                    if t.por_campo.contains_key(&campo) {
                        t.aviso_unico(format!(
                            "Campo {campo} tem mais de uma tabela no DEF; usada a primeira."
                        ));
                        continue;
                    }
                    let chave =
                        format!("{}|{campo}|{campo_descricao}", arquivo.to_ascii_uppercase());
                    let lido = cache_dbf.entry(chave).or_insert_with(|| {
                        let bytes = ler_dbf(arquivo)
                            .ok_or_else(|| "não foi encontrado ao lado do DEF".to_string())?;
                        mapa_do_dbf(&bytes, &campo, campo_descricao)
                    });
                    match lido {
                        Ok(mapa) => {
                            t.por_campo.insert(
                                campo,
                                TraducaoDoCampo {
                                    variavel: v.descricao.clone(),
                                    arquivo_cnv: arquivo.clone(),
                                    posicao: 1,
                                    tamanho: 0,
                                    modo: ModoCnv::Literal,
                                    mapa: BTreeMap::new(),
                                    descricoes: BTreeMap::new(),
                                    faixas: Vec::new(),
                                    por_dbf: Some(mapa.clone()),
                                },
                            );
                        }
                        Err(motivo) => {
                            let m = format!(
                                "Campo {campo} ({}): o DBF {arquivo} {motivo}; sem tradução.",
                                v.descricao
                            );
                            t.aviso_unico(m);
                        }
                    }
                    continue;
                }
                Traducao::CnvComCampo { arquivo, .. } => {
                    t.aviso_unico(format!(
                        "Campo {campo} ({}): combinação do DEF não documentada ({arquivo}); não traduzido.",
                        v.descricao
                    ));
                    continue;
                }
            };
            if let Some(ja) = t.por_campo.get(&campo) {
                if !ja.arquivo_cnv.eq_ignore_ascii_case(&arquivo) {
                    t.aviso_unico(format!(
                        "Campo {campo} tem mais de uma tabela no DEF; usada a de «{}» ({}).",
                        ja.variavel, ja.arquivo_cnv
                    ));
                }
                continue;
            }
            let chave = arquivo.to_ascii_uppercase();
            let cnv = cache
                .entry(chave)
                .or_insert_with(|| {
                    ler_cnv(&arquivo).and_then(|txt| crate::tabwin_cnv::ler(&txt).ok())
                })
                .as_ref();
            let Some(cnv) = cnv else {
                t.aviso_unico(format!(
                    "Campo {campo} ({}): tabela {arquivo} não encontrada ou ilegível; sem tradução.",
                    v.descricao
                ));
                continue;
            };
            t.por_campo.insert(
                campo,
                TraducaoDoCampo {
                    variavel: v.descricao.clone(),
                    arquivo_cnv: arquivo,
                    posicao: posicao.max(1),
                    tamanho: cnv.tamanho_codigo,
                    modo: cnv.modo,
                    mapa: cnv.mapa_codigos(),
                    descricoes: cnv.descricoes(),
                    faixas: cnv.faixas(),
                    por_dbf: None,
                },
            );
        }
        t
    }

    fn aviso_unico(&mut self, a: String) {
        if !self.avisos.contains(&a) {
            self.avisos.push(a);
        }
    }

    /// Descrição da categoria do `valor` (texto cru do campo, sem cortar espaços), se houver.
    ///
    /// `registro` é o registro inteiro: o CNV do TabWin lê `T` caracteres a partir da posição do
    /// campo no registro, então um código mais largo que o campo continua nos campos seguintes
    /// (ANO_CMPT + MES_CMPT em ANOMES.CNV, PA_CODOCO + PA_FLQT em CODOCO.CNV; medido em arquivo
    /// real em 18/12/2026, ver docs/fontes/tabwin.md).
    ///
    /// Exceção (decisão de 23/12/2026): os campos `APnnCVkk` do ST são lidos **pelo nome**, não
    /// pela posição (ver `traduzir_ap_pelo_nome`).
    fn traduzir_no_registro(&self, c: &Campo, campos: &[Campo], registro: &[u8]) -> Option<&str> {
        if let Some(r) = self.traduzir_ap_pelo_nome(c, campos, registro) {
            return r;
        }
        let valor = latin1::decodificar(&registro[c.inicio..c.inicio + c.tamanho]);
        let t = self.por_campo.get(&c.nome.to_ascii_uppercase())?;
        if t.por_dbf.is_none() && t.modo != ModoCnv::Faixas && t.posicao - 1 + t.tamanho > c.tamanho
        {
            let fim = (c.inicio + t.posicao - 1 + t.tamanho).min(registro.len());
            let ampliado = latin1::decodificar(&registro[c.inicio..fim]);
            return self.traduzir(&c.nome, &ampliado);
        }
        self.traduzir(&c.nome, &valor)
    }

    /// ST, `AP01CV01` a `AP07CV07`: `AtPres0n.cnv` (4 caracteres) combina SUS, particular, plano
    /// público e plano privado, e `AtPresnX.cnv` (2 caracteres) combina seguro próprio e terceiro.
    /// O TabWin lê caracteres seguidos do registro; como a ordem dos campos mudou entre 2001 e
    /// 2401, isso troca os rótulos nos arquivos novos. Aqui a chave é montada pelo nome:
    /// `CV01`+`CV02`+`CV05`+`CV06` (4 caracteres) ou `CV03`+`CV04` (2 caracteres) do mesmo grupo.
    /// `None` = não se aplica (segue a leitura normal); `Some(r)` = resultado.
    fn traduzir_ap_pelo_nome(
        &self,
        c: &Campo,
        campos: &[Campo],
        registro: &[u8],
    ) -> Option<Option<&str>> {
        let nome = c.nome.to_ascii_uppercase();
        if !eh_campo_ap_cv(&nome) {
            return None;
        }
        let t = self.por_campo.get(&nome)?;
        if t.por_dbf.is_some() || t.modo == ModoCnv::Faixas {
            return None;
        }
        let sufixos: &[&str] = match t.tamanho {
            4 => &["CV01", "CV02", "CV05", "CV06"],
            2 => &["CV03", "CV04"],
            _ => return None,
        };
        let grupo = &nome[..4];
        let mut chave = String::new();
        for suf in sufixos {
            let alvo = format!("{grupo}{suf}");
            let f = campos.iter().find(|f| f.nome.eq_ignore_ascii_case(&alvo))?;
            let b = registro.get(f.inicio..f.inicio + f.tamanho)?;
            chave.push(latin1::decodificar(b).chars().next().unwrap_or(' '));
        }
        let cat = t.mapa.get(&chave)?;
        Some(t.descricoes.get(cat).map(String::as_str))
    }

    fn traduzir(&self, campo: &str, valor: &str) -> Option<&str> {
        let t = self.por_campo.get(&campo.to_ascii_uppercase())?;
        if let Some(m) = &t.por_dbf {
            return m.get(valor.trim()).map(String::as_str);
        }
        let cat = if t.modo == ModoCnv::Faixas {
            let n: f64 = valor.trim().parse().ok()?;
            t.faixas.iter().find(|(lim, _)| n <= *lim)?.1
        } else {
            let sub: String = valor.chars().skip(t.posicao - 1).take(t.tamanho).collect();
            *t.mapa.get(&sub).or_else(|| t.mapa.get(sub.trim()))?
        };
        t.descricoes.get(&cat).map(String::as_str)
    }
}

const AVISO_AP_CV: &str = "Campos AP..CV.. do CNES ST (atendimento prestado): lidos pelo nome do campo \
(CV01 SUS, CV02 particular, CV05 plano público, CV06 plano privado, CV03 seguro próprio, CV04 seguro \
terceiro). O TabWin lê pela posição e, nos arquivos novos, troca os rótulos de plano público e \
privado: o resultado aqui difere do TabWin de propósito. Não comparado com tabulação do TabWin.";

/// `AP01CV01`..`AP07CV07` (nome já em maiúsculas).
fn eh_campo_ap_cv(nome: &str) -> bool {
    let b = nome.as_bytes();
    b.len() == 8
        && b.starts_with(b"AP")
        && &b[4..6] == b"CV"
        && b[2..4].iter().all(u8::is_ascii_digit)
        && b[6..8].iter().all(u8::is_ascii_digit)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Formato {
    Dbf,
    Dbc,
}

/// Resumo de um campo traduzido, sobre o arquivo inteiro.
#[derive(Debug, Clone, Serialize)]
pub struct Cobertura {
    pub campo: String,
    pub variavel: String,
    pub tabela: String,
    pub traduzidos: usize,
    pub sem_traducao: usize,
    pub vazios: usize,
    /// Até 5 códigos sem tradução, com a contagem.
    pub exemplos_sem_traducao: Vec<(String, usize)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ColunaVer {
    pub nome: String,
    pub tipo: String,
    pub tamanho: usize,
    pub decimais: u8,
    pub traduzida: bool,
    /// Descrição oficial curta do campo (dicionário de campos), quando há fonte; preenchida pelo chamador.
    pub descricao: Option<String>,
    pub fonte: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Celula {
    pub valor: String,
    pub traducao: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Pagina {
    pub deslocamento: usize,
    pub linhas: Vec<Vec<Celula>>,
}

/// Arquivo aberto, com cobertura calculada.
pub struct ArquivoVer {
    pub(crate) dbf: Vec<u8>,
    pub(crate) cabecalho: Cabecalho,
    tradutor: Tradutor,
    pub formato: Formato,
    /// Registros não excluídos.
    pub total: usize,
    pub cobertura: Vec<Cobertura>,
    /// Teste de integridade do DBC (`None` para DBF, que não tem CRC).
    pub crc: Option<dbc::ConfCrc>,
}

impl ArquivoVer {
    /// `bytes` = conteúdo do arquivo; `formato` = DBF ou DBC (pela extensão).
    pub fn abrir(bytes: Vec<u8>, formato: Formato, mut tradutor: Tradutor) -> Result<Self, String> {
        let (dbf, crc) = match formato {
            Formato::Dbf => (bytes, None),
            Formato::Dbc => {
                let (d, c) = dbc::para_dbf_com_crc(&bytes, LIMITE_BYTES).map_err(|e| {
                    format!("Não foi possível descomprimir o DBC: {e}. Confira se o arquivo veio completo do DATASUS.")
                })?;
                (d, Some(c))
            }
        };
        let aberto = Dbf::abrir(&dbf)
            .map_err(|e| format!("Arquivo de dados inválido: {e}. Baixe o arquivo de novo."))?;
        let cabecalho = aberto.cabecalho.clone();
        if cabecalho.campos.iter().any(|c| {
            let n = c.nome.to_ascii_uppercase();
            eh_campo_ap_cv(&n) && tradutor.por_campo.contains_key(&n)
        }) {
            tradutor.aviso_unico(AVISO_AP_CV.to_string());
        }
        let nomes: Vec<Option<usize>> = cabecalho
            .campos
            .iter()
            .map(|c| {
                tradutor
                    .por_campo
                    .contains_key(&c.nome.to_ascii_uppercase())
                    .then_some(0)
            })
            .collect();
        let mut total = 0usize;
        // por campo traduzido: (traduzidos, vazios, sem tradução por código)
        let mut acum: Vec<(usize, usize, BTreeMap<String, usize>)> =
            vec![(0, 0, BTreeMap::new()); cabecalho.campos.len()];
        for r in aberto.registros() {
            total += 1;
            for (i, c) in cabecalho.campos.iter().enumerate() {
                if nomes[i].is_none() {
                    continue;
                }
                let bruto = latin1::decodificar(&r.bytes()[c.inicio..c.inicio + c.tamanho]);
                if bruto.trim().is_empty() {
                    acum[i].1 += 1;
                } else if tradutor
                    .traduzir_no_registro(c, &cabecalho.campos, r.bytes())
                    .is_some()
                {
                    acum[i].0 += 1;
                } else {
                    *acum[i].2.entry(bruto.trim().to_string()).or_default() += 1;
                }
            }
        }
        let cobertura = cabecalho
            .campos
            .iter()
            .enumerate()
            .filter(|(i, _)| nomes[*i].is_some())
            .map(|(i, c)| {
                let t = &tradutor.por_campo[&c.nome.to_ascii_uppercase()];
                let (ok, vazios, sem) = &acum[i];
                let mut ex: Vec<(String, usize)> =
                    sem.iter().map(|(k, v)| (k.clone(), *v)).collect();
                ex.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                ex.truncate(5);
                Cobertura {
                    campo: c.nome.clone(),
                    variavel: t.variavel.clone(),
                    tabela: t.arquivo_cnv.clone(),
                    traduzidos: *ok,
                    sem_traducao: sem.values().sum(),
                    vazios: *vazios,
                    exemplos_sem_traducao: ex,
                }
            })
            .collect();
        drop(aberto);
        Ok(Self {
            dbf,
            cabecalho,
            tradutor,
            formato,
            total,
            cobertura,
            crc,
        })
    }

    pub fn colunas(&self) -> Vec<ColunaVer> {
        self.cabecalho
            .campos
            .iter()
            .map(|c| ColunaVer {
                nome: c.nome.clone(),
                tipo: c.tipo.to_string(),
                tamanho: c.tamanho,
                decimais: c.decimais,
                traduzida: self
                    .tradutor
                    .por_campo
                    .contains_key(&c.nome.to_ascii_uppercase()),
                descricao: None,
                fonte: None,
            })
            .collect()
    }

    pub fn avisos(&self) -> &[String] {
        &self.tradutor.avisos
    }

    /// Até `limite` registros a partir do `deslocamento` (registros excluídos não contam).
    pub fn pagina(&self, deslocamento: usize, limite: usize) -> Pagina {
        let aberto = Dbf::abrir(&self.dbf).expect("já validado em abrir");
        let linhas = aberto
            .registros()
            .skip(deslocamento)
            .take(limite)
            .map(|r| {
                self.cabecalho
                    .campos
                    .iter()
                    .map(|c| {
                        let bruto = latin1::decodificar(&r.bytes()[c.inicio..c.inicio + c.tamanho]);
                        let traducao = if bruto.trim().is_empty() {
                            None
                        } else {
                            self.tradutor
                                .traduzir_no_registro(c, &self.cabecalho.campos, r.bytes())
                                .map(str::to_string)
                        };
                        Celula {
                            valor: bruto.trim().to_string(),
                            traducao,
                        }
                    })
                    .collect()
            })
            .collect();
        Pagina {
            deslocamento,
            linhas,
        }
    }
}

/// Acha, sem diferenciar maiúsculas, o arquivo `relativo` (com `\` ou `/`) a partir de `base`; se
/// não achar, procura só o nome em `base`, `base/CNV` e `base/DBF`.
pub fn achar_arquivo(base: &Path, relativo: &str) -> Option<PathBuf> {
    let partes: Vec<&str> = relativo
        .split(['\\', '/'])
        .filter(|p| !p.is_empty() && *p != "." && *p != "..")
        .collect();
    let por_nome = |dir: &Path, nome: &str| -> Option<PathBuf> {
        std::fs::read_dir(dir)
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(nome))
            .map(|e| e.path())
    };
    let mut atual = base.to_path_buf();
    let mut ok = !partes.is_empty();
    for p in &partes {
        match por_nome(&atual, p) {
            Some(n) => atual = n,
            None => {
                ok = false;
                break;
            }
        }
    }
    if ok && atual.is_file() {
        return Some(atual);
    }
    let nome = partes.last()?;
    let mut dirs = vec![base.to_path_buf()];
    dirs.extend(["CNV", "DBF"].iter().filter_map(|s| por_nome(base, s)));
    dirs.iter()
        .filter_map(|d| por_nome(d, nome))
        .find(|p| p.is_file())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dbf::testes::montar;

    fn l(seq: u32, desc: &str, cods: &str) -> String {
        format!("{:>3}{seq:>4}  {desc:<50} {cods}", "")
    }

    fn tradutor(def: &str, cnv: &str) -> Tradutor {
        let d = crate::tabwin_def::ler(def).unwrap();
        Tradutor::de_def(&d, |n| {
            n.eq_ignore_ascii_case("SEXO.CNV").then(|| cnv.to_string())
        })
    }

    fn cnv_sexo() -> String {
        format!(
            "3 1\n{}\n{}\n{}\n",
            l(1, "Masculino", "M"),
            l(2, "Feminino", "F"),
            l(3, "Ignorado", "I")
        )
    }

    #[test]
    fn traduz_pagina_e_calcula_cobertura() {
        let dbf = montar(
            &[("SEXO", 'C', 1), ("UF", 'C', 2)],
            &[&["M", "MS"], &["F", "SP"], &["X", "RJ"], &["", "MG"]],
            0x0D,
        );
        let t = tradutor(
            "; teste\nLSexo, SEXO, 1, SEXO.CNV\nLUF, UF, 1, SEXO.CNV\n",
            &cnv_sexo(),
        );
        let a = ArquivoVer::abrir(dbf, Formato::Dbf, t).unwrap();
        assert_eq!(a.total, 4);
        let p = a.pagina(0, 10);
        assert_eq!(p.linhas[0][0].traducao.as_deref(), Some("Masculino"));
        assert_eq!(p.linhas[1][0].traducao.as_deref(), Some("Feminino"));
        assert_eq!(p.linhas[2][0].traducao, None);
        assert_eq!(p.linhas[3][0].valor, "");
        let c = a.cobertura.iter().find(|c| c.campo == "SEXO").unwrap();
        assert_eq!((c.traduzidos, c.sem_traducao, c.vazios), (2, 1, 1));
        assert_eq!(c.exemplos_sem_traducao, vec![("X".to_string(), 1)]);
        assert!(a.colunas()[0].traduzida);
        // UF usa a mesma tabela e não casa: "M" ≠ "MS"? o código é o 1º caractere ("M"), então casa.
        assert_eq!(p.linhas[0][1].traducao.as_deref(), Some("Masculino"));
        assert_eq!(a.pagina(2, 1).linhas.len(), 1);
    }

    #[test]
    fn posicao_inicial_recorta_o_codigo() {
        let dbf = montar(&[("MUN", 'C', 6)], &[&["500830"]], 0x0D);
        let cnv = format!(
            "2 2\n{}\n{}\n",
            l(1, "Campo Grande", "08"),
            l(2, "Outro", "00")
        );
        let d = crate::tabwin_def::ler("; t\nLMun, MUN, 3, SEXO.CNV\n").unwrap();
        let t = Tradutor::de_def(&d, |_| Some(cnv.clone()));
        let a = ArquivoVer::abrir(dbf, Formato::Dbf, t).unwrap();
        assert_eq!(
            a.pagina(0, 1).linhas[0][0].traducao.as_deref(),
            Some("Campo Grande")
        );
    }

    #[test]
    fn codigo_mais_largo_que_o_campo_continua_no_campo_seguinte() {
        // Medido em RD (ANO_CMPT C4 + MES_CMPT C2 lidos por ANOMES.CNV, 6 caracteres) e em PA
        // (PA_CODOCO C1 + PA_FLQT C1 lidos por CODOCO.CNV, 2 caracteres).
        let dbf = montar(
            &[
                ("ANO", 'C', 4),
                ("MES", 'C', 2),
                ("OCO", 'C', 1),
                ("FLQT", 'C', 1),
            ],
            &[&["2026", "07", "1", "K"], &["2026", "13", "9", "Z"]],
            0x0D,
        );
        let cnv = format!(
            "2 6\n{}\n{}\n",
            l(1, "Julho de 2026", "202607"),
            l(2, "Outro", "202608")
        );
        let cnv2 = format!("1 2\n{}\n", l(1, "Ocorrência 1K", "1K"));
        let d = crate::tabwin_def::ler("; t\nLMes, ANO, 1, ANOMES.CNV\nLOco, OCO, 1, CODOCO.CNV\n")
            .unwrap();
        let t = Tradutor::de_def(&d, |n| {
            Some(if n.eq_ignore_ascii_case("ANOMES.CNV") {
                cnv.clone()
            } else {
                cnv2.clone()
            })
        });
        let a = ArquivoVer::abrir(dbf, Formato::Dbf, t).unwrap();
        let p = a.pagina(0, 2);
        assert_eq!(p.linhas[0][0].traducao.as_deref(), Some("Julho de 2026"));
        assert_eq!(p.linhas[0][2].traducao.as_deref(), Some("Ocorrência 1K"));
        assert_eq!(p.linhas[1][0].traducao, None);
        assert_eq!(p.linhas[1][2].traducao, None);
        let c = a.cobertura.iter().find(|c| c.campo == "ANO").unwrap();
        assert_eq!((c.traduzidos, c.sem_traducao), (1, 1));
    }

    #[test]
    fn campos_ap_cv_do_st_sao_lidos_pelo_nome() {
        // Ordem nova do ST (CV01..CV06 em sequência): pela posição, o TabWin leria "1100".
        let nomes = [
            "AP02CV01", "AP02CV02", "AP02CV03", "AP02CV04", "AP02CV05", "AP02CV06",
        ];
        let campos: Vec<(&str, char, u8)> = nomes.iter().map(|n| (*n, 'C', 1)).collect();
        let dbf = montar(&campos, &[&["1", "1", "0", "0", "1", "0"]], 0x0D);
        let cnv4 = format!(
            "2 4\n{}\n{}\n",
            l(1, "SUS/Particular", "1100"),
            l(2, "SUS/Particular/Plano Público", "1110")
        );
        let cnv2 = format!("1 2\n{}\n", l(1, "Sem seguro", "00"));
        let d = crate::tabwin_def::ler(
            "; t\nLAt, AP02CV01, 1, ATPRES02.CNV\nLSeg, AP02CV03, 1, ATPRES2X.CNV\n",
        )
        .unwrap();
        let t = Tradutor::de_def(&d, |n| {
            Some(if n.eq_ignore_ascii_case("ATPRES02.CNV") {
                cnv4.clone()
            } else {
                cnv2.clone()
            })
        });
        let a = ArquivoVer::abrir(dbf, Formato::Dbf, t).unwrap();
        let p = a.pagina(0, 1);
        assert_eq!(
            p.linhas[0][0].traducao.as_deref(),
            Some("SUS/Particular/Plano Público")
        );
        assert_eq!(p.linhas[0][2].traducao.as_deref(), Some("Sem seguro"));
        assert!(a.avisos().iter().any(|m| m.contains("lidos pelo nome")));
    }

    #[test]
    fn dbc_e_avisos_de_tabela_ausente() {
        let dbf = montar(&[("SEXO", 'C', 1)], &[&["M"]], 0x0D);
        let dbc = crate::dbc::de_dbf_sintetico(&dbf);
        let d = crate::tabwin_def::ler(
            "; t\nLSexo, SEXO, 1, SEXO.CNV\nLX, Y, 1, FALTA.CNV\nLHosp, H, N, HOSP.DBF\n",
        )
        .unwrap();
        let t = Tradutor::de_def(&d, |n| n.eq_ignore_ascii_case("SEXO.CNV").then(cnv_sexo));
        assert_eq!(t.avisos.len(), 2, "{:?}", t.avisos);
        let a = ArquivoVer::abrir(dbc, Formato::Dbc, t).unwrap();
        assert_eq!(a.formato, Formato::Dbc);
        assert_eq!(
            a.pagina(0, 5).linhas[0][0].traducao.as_deref(),
            Some("Masculino")
        );
    }

    #[test]
    fn traduz_por_outro_dbf_do_def() {
        let dados = montar(
            &[("PROC", 'C', 4), ("X", 'C', 1)],
            &[&["0001", "a"], &["0009", "b"], &["", "c"]],
            0x0D,
        );
        // Tabela relacionada: chave de mesmo nome (PROC) e descrição NOME; 2ª tabela sem o campo.
        let tab = montar(
            &[("COD", 'C', 4), ("PROC", 'C', 4), ("NOME", 'C', 10)],
            &[&["zz", "0001", "Consulta"]],
            0x0D,
        );
        let d = crate::tabwin_def::ler(
            "; t
LProc, PROC, NOME, TAB.DBF
LOutro, X, NAO, TAB.DBF
LAus, Y, NOME, FALTA.DBF
",
        )
        .unwrap();
        let t = Tradutor::de_def_com_dbf(
            &d,
            |_| None,
            |n| n.eq_ignore_ascii_case("TAB.DBF").then(|| tab.clone()),
        );
        assert_eq!(t.avisos.len(), 2, "{:?}", t.avisos);
        let a = ArquivoVer::abrir(dados, Formato::Dbf, t).unwrap();
        assert_eq!(
            a.pagina(0, 3).linhas[0][0].traducao.as_deref(),
            Some("Consulta")
        );
        let c = a.cobertura.iter().find(|c| c.campo == "PROC").unwrap();
        assert_eq!((c.traduzidos, c.sem_traducao, c.vazios), (1, 1, 1));
        assert_eq!(c.exemplos_sem_traducao, vec![("0009".to_string(), 1)]);
    }

    #[test]
    fn arquivo_invalido_da_mensagem_com_orientacao() {
        let e = ArquivoVer::abrir(vec![1, 2, 3], Formato::Dbf, Tradutor::default())
            .err()
            .unwrap();
        assert!(e.contains("Baixe o arquivo de novo"), "{e}");
    }

    #[test]
    fn acha_arquivo_sem_diferenciar_maiusculas() {
        let base = std::env::temp_dir().join(format!("sa_ver_{}", std::process::id()));
        std::fs::create_dir_all(base.join("cnv")).unwrap();
        std::fs::write(base.join("cnv").join("Sexo.cnv"), "x").unwrap();
        assert!(achar_arquivo(&base, "CNV\\SEXO.CNV").is_some());
        assert!(achar_arquivo(&base, "SEXO.CNV").is_some());
        assert!(achar_arquivo(&base, "../SEXO.CNV").is_some());
        assert!(achar_arquivo(&base, "NADA.CNV").is_none());
        std::fs::remove_dir_all(&base).unwrap();
    }
}
