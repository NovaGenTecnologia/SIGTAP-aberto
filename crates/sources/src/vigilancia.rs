//! Vigilância (SIM e SINASC): agregação local de declarações de óbito e de nascido vivo.
//!
//! O esquema vem do próprio `.dbc`; o manifesto (`manifestos/vigilancia.toml`) só diz qual campo é a
//! data, qual é o município de residência e quais campos categóricos formam as dimensões do cubo.
//! **Privacidade por construção**: a função só lê esses campos; nenhum campo pessoal é lido, e o
//! resultado é uma contagem por (mês, município, dimensões) em que **células com menos de
//! [`PISO`] registros nunca são devolvidas** (só a contagem agregada das omitidas).

use crate::dbf::Dbf;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Células com menos registros que isto são omitidas (mesma regra de privacidade da produção por CBO/CID).
pub const PISO: u64 = 5;

#[derive(Debug, Clone, Deserialize)]
pub struct Dimensao {
    pub campo: String,
    /// Quantos caracteres do início do código entram (CID: 3 = categoria). Sem valor: o código inteiro.
    pub prefixo: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Tipo {
    pub codigo: String,
    pub nome: String,
    pub pasta: String,
    /// Nomes de campo conferidos com um arquivo real?
    pub confirmado: bool,
    pub data: String,
    /// Único formato aceito hoje: `ddmmaaaa`.
    pub formato_data: String,
    pub municipio: String,
    pub dimensoes: Vec<Dimensao>,
    /// Campos pessoais do arquivo: nunca lidos nem gravados.
    pub pessoais: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Manifesto {
    pub tipo: Vec<Tipo>,
}

impl Manifesto {
    pub fn embutido() -> Result<Self, String> {
        Self::de_texto(include_str!("../manifestos/vigilancia.toml"))
    }

    pub fn de_texto(texto: &str) -> Result<Self, String> {
        let m: Self =
            toml::from_str(texto).map_err(|e| format!("manifesto de vigilância inválido: {e}"))?;
        for t in &m.tipo {
            if t.formato_data != "ddmmaaaa" {
                return Err(format!(
                    "{}: formato de data \"{}\" não suportado",
                    t.codigo, t.formato_data
                ));
            }
            let lidos = t.campos_lidos();
            if let Some(p) = t.pessoais.iter().find(|p| lidos.contains(&p.as_str())) {
                return Err(format!(
                    "{}: o campo pessoal {p} não pode ser lido pelo cubo",
                    t.codigo
                ));
            }
        }
        Ok(m)
    }

    pub fn tipo(&self, codigo: &str) -> Option<&Tipo> {
        self.tipo
            .iter()
            .find(|t| t.codigo.eq_ignore_ascii_case(codigo))
    }
}

impl Tipo {
    /// Campos que o cubo lê.
    pub fn campos_lidos(&self) -> Vec<&str> {
        let mut v = vec![self.data.as_str(), self.municipio.as_str()];
        v.extend(self.dimensoes.iter().map(|d| d.campo.as_str()));
        v
    }
}

/// Resultado da agregação de um arquivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cubo {
    /// Cabeçalho das colunas da chave: `competencia`, `municipio` e as dimensões.
    pub colunas: Vec<String>,
    /// (chave, contagem) só das células com pelo menos [`PISO`] registros, em ordem.
    pub celulas: Vec<(Vec<String>, u64)>,
    pub registros: u64,
    /// Registros sem data válida (ddmmaaaa) ou sem município: ficam fora do cubo e são contados aqui.
    pub sem_data_ou_municipio: u64,
    pub celulas_omitidas: u64,
    pub registros_omitidos: u64,
}

/// `ddmmaaaa` → `aaaamm`; qualquer outra coisa vira `None`.
pub fn competencia_da_data(d: &str) -> Option<String> {
    if d.len() != 8 || !d.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (mes, ano) = (&d[2..4], &d[4..8]);
    let m: u32 = mes.parse().ok()?;
    if !(1..=12).contains(&m) || ano == "0000" {
        return None;
    }
    Some(format!("{ano}{mes}"))
}

/// Agrega um DBF (já descomprimido) segundo o manifesto do tipo.
pub fn agregar(dbf: &[u8], tipo: &Tipo) -> Result<Cubo, String> {
    let d = Dbf::abrir(dbf).map_err(|e| e.to_string())?;
    let idx = |nome: &str| {
        d.cabecalho.indice(nome).ok_or_else(|| {
            let tem: Vec<&str> = d.cabecalho.campos.iter().map(|c| c.nome.as_str()).collect();
            format!(
                "o arquivo não tem o campo {nome}. Campos do arquivo: {}. Atualize manifestos/vigilancia.toml",
                tem.join(", ")
            )
        })
    };
    let i_data = idx(&tipo.data)?;
    let i_mun = idx(&tipo.municipio)?;
    let i_dim: Vec<usize> = tipo
        .dimensoes
        .iter()
        .map(|x| idx(&x.campo))
        .collect::<Result<_, _>>()?;

    let mut mapa: BTreeMap<Vec<String>, u64> = BTreeMap::new();
    let (mut registros, mut descartados) = (0u64, 0u64);
    for r in d.registros() {
        registros += 1;
        let (Some(comp), mun) = (competencia_da_data(&r.texto(i_data)), r.texto(i_mun)) else {
            descartados += 1;
            continue;
        };
        if mun.is_empty() {
            descartados += 1;
            continue;
        }
        let mut chave = vec![comp, mun];
        for (dim, &i) in tipo.dimensoes.iter().zip(&i_dim) {
            let v = r.texto(i);
            chave.push(match dim.prefixo {
                Some(n) => v.chars().take(n).collect(),
                None => v,
            });
        }
        *mapa.entry(chave).or_default() += 1;
    }
    let (mut celulas, mut omitidas, mut reg_omitidos) = (Vec::new(), 0u64, 0u64);
    for (k, n) in mapa {
        if n >= PISO {
            celulas.push((k, n));
        } else {
            omitidas += 1;
            reg_omitidos += n;
        }
    }
    let mut colunas = vec!["competencia".to_string(), "municipio".to_string()];
    colunas.extend(tipo.dimensoes.iter().map(|x| x.campo.to_lowercase()));
    Ok(Cubo {
        colunas,
        celulas,
        registros,
        sem_data_ou_municipio: descartados,
        celulas_omitidas: omitidas,
        registros_omitidos: reg_omitidos,
    })
}

impl Cubo {
    /// Texto do resumo: cabeçalho de contagens e uma linha por célula (TSV).
    pub fn texto(&self, tipo: &Tipo) -> String {
        let mut s = format!(
            "# {}\n# Fonte: Ministério da Saúde/DATASUS ({}). Elaborado a partir de dados do DATASUS; não é dado oficial.\n# Registros lidos: {}; sem data ou município válidos: {}\n# Células com menos de {PISO} registros omitidas: {} ({} registros)\n",
            tipo.nome,
            tipo.codigo.to_uppercase(),
            self.registros,
            self.sem_data_ou_municipio,
            self.celulas_omitidas,
            self.registros_omitidos
        );
        s.push_str(&self.colunas.join("\t"));
        s.push_str("\tregistros\n");
        for (k, n) in &self.celulas {
            s.push_str(&k.join("\t"));
            s.push_str(&format!("\t{n}\n"));
        }
        s
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dbf::testes::montar;

    fn sim() -> Tipo {
        Manifesto::embutido().unwrap().tipo("sim").unwrap().clone()
    }

    #[test]
    fn manifesto_embutido_vale_e_nao_le_campo_pessoal() {
        let m = Manifesto::embutido().unwrap();
        assert_eq!(m.tipo.len(), 2);
        for t in &m.tipo {
            assert!(
                t.campos_lidos()
                    .iter()
                    .all(|c| !t.pessoais.iter().any(|p| p == c))
            );
        }
    }

    #[test]
    fn manifesto_que_le_campo_pessoal_e_recusado() {
        let t = "[[tipo]]\ncodigo=\"x\"\nnome=\"x\"\npasta=\"x\"\nconfirmado=false\ndata=\"D\"\nformato_data=\"ddmmaaaa\"\nmunicipio=\"M\"\ndimensoes=[{campo=\"NOME\"}]\npessoais=[\"NOME\"]\n";
        assert!(Manifesto::de_texto(t).unwrap_err().contains("pessoal"));
    }

    #[test]
    fn datas() {
        assert_eq!(competencia_da_data("15032024").as_deref(), Some("202403"));
        assert_eq!(competencia_da_data("15132024"), None);
        assert_eq!(competencia_da_data("00000000"), None);
        assert_eq!(competencia_da_data("1503202"), None);
        assert_eq!(competencia_da_data("1503202a"), None);
    }

    #[test]
    fn agrega_com_prefixo_de_cid_e_omite_celulas_pequenas() {
        let campos = [
            ("DTOBITO", 'C', 8),
            ("CODMUNRES", 'C', 7),
            ("CAUSABAS", 'C', 4),
            ("SEXO", 'C', 1),
            ("LINHAA", 'C', 20),
        ];
        let mut linhas: Vec<Vec<&str>> = Vec::new();
        // 6 óbitos na categoria I21 (I210 e I219 juntos), mesmo mês, município e sexo.
        for cid in ["I210", "I219", "I210", "I219", "I210", "I219"] {
            linhas.push(vec!["10032024", "5002704", cid, "1", "CAMPO PESSOAL"]);
        }
        // 2 óbitos isolados: célula abaixo do piso.
        linhas.push(vec!["11032024", "5002704", "C349", "2", "X"]);
        linhas.push(vec!["11032024", "5002704", "C349", "2", "X"]);
        // sem data válida e sem município.
        linhas.push(vec!["99999999", "5002704", "I210", "1", "X"]);
        linhas.push(vec!["10032024", "", "I210", "1", "X"]);
        let refs: Vec<&[&str]> = linhas.iter().map(|l| l.as_slice()).collect();
        let dbf = montar(&campos, &refs, 0x0D);
        let c = agregar(&dbf, &sim()).unwrap();
        assert_eq!(c.registros, 10);
        assert_eq!(c.sem_data_ou_municipio, 2);
        assert_eq!(
            c.celulas,
            vec![(
                vec!["202403".into(), "5002704".into(), "I21".into(), "1".into()],
                6
            )]
        );
        assert_eq!((c.celulas_omitidas, c.registros_omitidos), (1, 2));
        let t = c.texto(&sim());
        assert!(t.contains("202403\t5002704\tI21\t1\t6"));
        assert!(!t.contains("C34"), "célula pequena não pode aparecer");
        assert!(!t.contains("CAMPO PESSOAL"));
        assert!(t.contains("Fonte: Ministério da Saúde/DATASUS (SIM)"));
    }

    #[test]
    fn campo_ausente_diz_quais_campos_o_arquivo_tem() {
        let dbf = montar(&[("DTOBITO", 'C', 8)], &[&["10032024"]], 0x0D);
        let e = agregar(&dbf, &sim()).unwrap_err();
        assert!(
            e.contains("CODMUNRES") && e.contains("Campos do arquivo: DTOBITO"),
            "{e}"
        );
    }
}
