//! Conferência estrutural do arquivo de importação do CIHA01 (Comunicação de Informação
//! Hospitalar e Ambulatorial, atendimentos não SUS).
//!
//! O leiaute é diferente de BPA, APAC e RAAS: o tipo de linha tem **um** caractere, o
//! cabeçalho só traz CNES e versão (sem competência, controle nem contagem) e a competência
//! (`DT_CMPT`, MMAAAA) vem em cada linha. Por isso a conferência tem módulo próprio, mas usa o
//! mesmo manifesto TOML, o mesmo catálogo de regras e o mesmo relatório.
//!
//! Só estrutura: tamanho, tipo, obrigatoriedade por tipo de linha, datas, domínios, dígito
//! verificador de CNS/CNPJ e coerência entre campos. Não cruza com SIGTAP nem CNES (próximo
//! passo). **Nenhum valor de campo entra no relatório.** Toda regra nasce não confirmada: não
//! há amostra real de CIHA nem retorno oficial.

use crate::conferir::{Acum, aparar, data_valida, em_branco, numero, so_digitos, so_zeros, valor};
use crate::manifesto::{Campo, ManifestoInvalido, Registro, Tipo, verificar_registros};
use crate::relatorio::Relatorio;
use crate::verificadores::Verificador;
use serde::Deserialize;

const CIHA_TOML: &str = include_str!("../leiautes/ciha.toml");

#[derive(Debug, Clone, Deserialize)]
pub struct GeralCiha {
    pub id: String,
    pub nome: String,
    pub fonte: String,
    pub versoes_conhecidas: Vec<String>,
    pub tipos_dados: Vec<String>,
    pub registro_de_dados: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Nivel {
    /// Obrigatório no documento oficial.
    Sim,
    /// Obrigatório no documento, mas outra fonte oficial diz que pode faltar.
    Duvida,
}

/// Campo exigido nos tipos de linha listados.
#[derive(Debug, Clone, Deserialize)]
pub struct Exigencia {
    pub campo: String,
    pub tipos: Vec<String>,
    pub nivel: Nivel,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Parto {
    pub procedimentos: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FonteRemuneracao {
    pub convenio: String,
    pub com_cnpj: Vec<String>,
}

/// Leiaute da CIHA como dado.
#[derive(Debug, Clone, Deserialize)]
pub struct LeiauteCiha {
    pub leiaute: GeralCiha,
    pub exigencia: Vec<Exigencia>,
    pub parto: Parto,
    pub fonte_remuneracao: FonteRemuneracao,
    #[serde(rename = "registro")]
    pub registros: Vec<Registro>,
}

impl LeiauteCiha {
    /// Leiaute da CIHA embutido no programa.
    pub fn embutido() -> LeiauteCiha {
        Self::de_toml(CIHA_TOML).expect("manifesto CIHA embutido é válido")
    }

    pub fn de_toml(texto: &str) -> Result<LeiauteCiha, ManifestoInvalido> {
        let l: LeiauteCiha = toml::from_str(texto).map_err(|e| ManifestoInvalido(e.to_string()))?;
        verificar_registros(&l.registros)?;
        let erro = |m: String| Err(ManifestoInvalido(m));
        if l.registro("1").is_none() {
            return erro("falta o cabeçalho (tipo 1)".into());
        }
        let Some(dados) = l.registro(&l.leiaute.registro_de_dados) else {
            return erro("falta o registro de dados".into());
        };
        for e in &l.exigencia {
            if dados.campo(&e.campo).is_none() {
                return erro(format!("exigência de campo inexistente: {}", e.campo));
            }
            if e.tipos.iter().any(|t| !l.leiaute.tipos_dados.contains(t)) {
                return erro(format!("exigência com tipo desconhecido: {}", e.campo));
            }
        }
        for nome in CAMPOS_USADOS {
            if dados.campo(nome).is_none() {
                return erro(format!("campo {nome} não existe no registro de dados"));
            }
        }
        Ok(l)
    }

    pub fn registro(&self, id: &str) -> Option<&Registro> {
        self.registros.iter().find(|r| r.id == id)
    }
}

/// Campos que as regras entre campos leem pelo nome.
const CAMPOS_USADOS: [&str; 14] = [
    "PROC_REA",
    "TP_FREMU",
    "REG_ANS",
    "CNPJ_OPER",
    "CO_BENEF",
    "NU_NASC",
    "NU_DN1",
    "NU_DN5",
    "DT_ATENDIMENTO",
    "DT_ALTA",
    "DT_CMPT",
    "QT_UTI",
    "QTD_ATENDIMENTO",
    "CO_MODALIDADE",
];

/// Reconhece o cabeçalho da CIHA: tipo 1 e sete dígitos de CNES. O BPA, a APAC e a RAAS
/// começam por `01`, então não há confusão.
pub fn parece_ciha(dados: &[u8]) -> bool {
    dados.len() >= 8 && dados[0] == b'1' && so_digitos(&dados[1..8])
}

/// Dias desde 1970-01-01 (calendário gregoriano); a data já foi validada.
fn dias_civis(a: i64, m: i64, d: i64) -> i64 {
    let a = if m <= 2 { a - 1 } else { a };
    let era = a.div_euclid(400);
    let yoe = a - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `(ano, mês, dia)` de uma data DDMMAAAA válida.
fn data_dma(v: &[u8]) -> Option<(i64, i64, i64)> {
    if v.len() != 8 {
        return None;
    }
    let aaaammdd: Vec<u8> = [&v[4..8], &v[2..4], &v[0..2]].concat();
    if !data_valida(&aaaammdd) {
        return None;
    }
    let n = |r: std::ops::Range<usize>| numero(&v[r]).map(|x| x as i64);
    Some((n(4..8)?, n(2..4)?, n(0..2)?))
}

fn competencia_mma_valida(v: &[u8]) -> bool {
    v.len() == 6
        && so_digitos(v)
        && matches!(numero(&v[0..2]), Some(1..=12))
        && numero(&v[2..6]).is_some_and(|a| a >= 1900)
}

fn preenchido(v: &[u8]) -> bool {
    !em_branco(v) && !so_zeros(aparar(v))
}

fn exigido(l: &LeiauteCiha, campo: &Campo, tipo: &str) -> Option<Nivel> {
    l.exigencia
        .iter()
        .find(|e| e.campo == campo.nome && e.tipos.iter().any(|t| t == tipo))
        .map(|e| e.nivel)
}

/// Confere um arquivo CIHA e devolve o relatório (só linha, campo e regra).
pub fn conferir_ciha(dados: &[u8]) -> Relatorio {
    conferir_ciha_com(&LeiauteCiha::embutido(), dados)
}

pub fn conferir_ciha_com(l: &LeiauteCiha, dados: &[u8]) -> Relatorio {
    let mut ac = Acum::default();
    let mut partes: Vec<&[u8]> = dados.split(|b| *b == b'\n').collect();
    if partes.last().is_some_and(|x| x.is_empty()) {
        partes.pop();
    }
    // O leiaute não fala de CR+LF: aceita linhas com ou sem ele.
    let linhas: Vec<&[u8]> = partes
        .iter()
        .map(|x| x.strip_suffix(b"\r").unwrap_or(x))
        .collect();

    let cab = l.registro("1").expect("verificado");
    let dad = l
        .registro(&l.leiaute.registro_de_dados)
        .expect("verificado");
    let campo = |n: &str| dad.campo(n).expect("verificado");
    let (c_proc, c_fonte, c_reg, c_cnpj, c_ben, c_nasc) = (
        campo("PROC_REA"),
        campo("TP_FREMU"),
        campo("REG_ANS"),
        campo("CNPJ_OPER"),
        campo("CO_BENEF"),
        campo("NU_NASC"),
    );
    let (c_ini, c_alta, c_cmpt, c_uti, c_qtd, c_mod) = (
        campo("DT_ATENDIMENTO"),
        campo("DT_ALTA"),
        campo("DT_CMPT"),
        campo("QT_UTI"),
        campo("QTD_ATENDIMENTO"),
        campo("CO_MODALIDADE"),
    );
    let c_dn: Vec<&Campo> = (1..=5).map(|i| campo(&format!("NU_DN{i}"))).collect();

    let mut competencia: Option<Vec<u8>> = None;
    let mut sem_movimento = 0usize;
    let mut com_movimento = 0usize;
    let mut primeira_sem_mov = 0usize;
    let mut cab_visto = false;

    for (i, linha) in linhas.iter().enumerate() {
        let n = i + 1;
        let t = linha.first().copied().unwrap_or(b' ');
        if t == b'1' {
            if cab_visto {
                ac.marcar("CAB-002", Some(cab), None, Some(n), None);
                continue;
            }
            cab_visto = true;
            if i > 0 {
                ac.marcar("CIH-001", Some(cab), None, Some(n), None);
            }
            if linha.len() != cab.tamanho {
                ac.marcar("LEI-010", Some(cab), None, Some(n), None);
            }
            for c in &cab.campos {
                let v = valor(linha, c);
                if em_branco(v) {
                    ac.marcar("LEI-005", Some(cab), Some(c), Some(n), None);
                    continue;
                }
                if c.tipo == Tipo::Num && !so_digitos(v) {
                    ac.marcar("LEI-004", Some(cab), Some(c), Some(n), None);
                } else if !c.dominio.is_empty()
                    && !c.dominio.iter().any(|d| d.as_bytes() == aparar(v))
                {
                    ac.marcar("LEI-006", Some(cab), Some(c), Some(n), None);
                }
            }
            if let Some(c) = cab.campo("VERSAO") {
                let v = aparar(valor(linha, c));
                if !v.is_empty()
                    && !l
                        .leiaute
                        .versoes_conhecidas
                        .iter()
                        .any(|k| k.as_bytes() == v)
                {
                    ac.marcar("CIH-020", Some(cab), Some(c), Some(n), None);
                }
            }
            continue;
        }
        if i == 0 {
            ac.marcar("CIH-001", Some(cab), None, Some(n), None);
        }
        let tipo = std::str::from_utf8(&[t]).unwrap_or("?").to_string();
        if !l.leiaute.tipos_dados.contains(&tipo) {
            ac.marcar("CIH-002", Some(dad), None, Some(n), None);
            continue;
        }
        if t == b'3' {
            sem_movimento += 1;
            if primeira_sem_mov == 0 {
                primeira_sem_mov = n;
            }
            if linha.len() > 1 && linha[1..].iter().any(|b| *b != b' ') {
                ac.marcar("CIH-004", Some(dad), None, Some(n), None);
            }
            continue;
        }
        com_movimento += 1;
        if linha.len() != dad.tamanho {
            ac.marcar("LEI-001", Some(dad), None, Some(n), None);
            continue;
        }
        for c in &dad.campos {
            let v = valor(linha, c);
            let formato = c.formato.as_deref();
            let vazio = em_branco(v) || (formato.is_some() && so_zeros(v));
            if vazio {
                match exigido(l, c, &tipo) {
                    Some(Nivel::Sim) => ac.marcar("LEI-005", Some(dad), Some(c), Some(n), None),
                    Some(Nivel::Duvida) => ac.marcar("LEI-011", Some(dad), Some(c), Some(n), None),
                    None => {}
                }
                continue;
            }
            if c.tipo == Tipo::Num && !so_digitos(v) {
                ac.marcar("LEI-004", Some(dad), Some(c), Some(n), None);
                continue;
            }
            match formato {
                Some("ddmmaaaa") if data_dma(v).is_none() => {
                    ac.marcar("CIH-021", Some(dad), Some(c), Some(n), None);
                    continue;
                }
                Some("mmaaaa") if !competencia_mma_valida(v) => {
                    ac.marcar("CIH-021", Some(dad), Some(c), Some(n), None);
                    continue;
                }
                _ => {}
            }
            if !c.dominio.is_empty() && !c.dominio.iter().any(|d| d.as_bytes() == aparar(v)) {
                ac.marcar("LEI-006", Some(dad), Some(c), Some(n), None);
            }
            if let Some(ver) = c.verificador {
                let t = aparar(v);
                if so_zeros(t) {
                    if c.zeros_sem_valor {
                        ac.marcar("CIH-016", Some(dad), Some(c), Some(n), None);
                    }
                } else if (ver == Verificador::Cnpj || so_digitos(t)) && !ver.valido(t) {
                    let id = match ver {
                        Verificador::Cpf => "DVR-001",
                        Verificador::Cns => "DVR-002",
                        Verificador::Cnpj => "DVR-003",
                    };
                    ac.marcar(id, Some(dad), Some(c), Some(n), None);
                }
            }
        }
        // Competência única na remessa.
        let vc = valor(linha, c_cmpt);
        if competencia_mma_valida(vc) {
            match &competencia {
                None => competencia = Some(vc.to_vec()),
                Some(p) if p != vc => ac.marcar("CIH-006", Some(dad), Some(c_cmpt), Some(n), None),
                _ => {}
            }
        }

        // Datas: alta depois do atendimento; competência é o mês da alta (internação) ou do
        // atendimento (ambulatorial individualizado).
        let ini = data_dma(valor(linha, c_ini));
        let alta = data_dma(valor(linha, c_alta));
        if tipo == "2"
            && let (Some(a), Some(b)) = (ini, alta)
        {
            let (di, da) = (dias_civis(a.0, a.1, a.2), dias_civis(b.0, b.1, b.2));
            if da < di {
                ac.marcar("CIH-007", Some(dad), Some(c_alta), Some(n), None);
            } else if let Some(uti) = numero(valor(linha, c_uti))
                && uti as i64 > da - di + 1
            {
                ac.marcar("CIH-009", Some(dad), Some(c_uti), Some(n), None);
            }
        }
        let base = if tipo == "2" {
            alta
        } else if tipo == "4" {
            ini
        } else {
            None
        };
        if let Some((a, m, _)) = base
            && competencia_mma_valida(vc)
            && (numero(&vc[0..2]) != Some(m as u64) || numero(&vc[2..6]) != Some(a as u64))
        {
            ac.marcar("CIH-008", Some(dad), Some(c_cmpt), Some(n), None);
        }

        // Quantidade.
        if let Some(0) = numero(valor(linha, c_qtd)) {
            ac.marcar("CIH-017", Some(dad), Some(c_qtd), Some(n), None);
        }
        // Modalidade x tipo de linha.
        let mo = aparar(valor(linha, c_mod));
        if (tipo == "2" && mo == b"01") || (tipo == "4" && mo == b"02") {
            ac.marcar("CIH-018", Some(dad), Some(c_mod), Some(n), None);
        }

        // Fonte de remuneração x dados da operadora e do beneficiário.
        let fonte = numero(aparar(valor(linha, c_fonte)));
        let (reg, cnpj, ben) = (
            preenchido(valor(linha, c_reg)),
            preenchido(valor(linha, c_cnpj)),
            preenchido(valor(linha, c_ben)),
        );
        let fr = &l.fonte_remuneracao;
        let eh = |s: &str| numero(s.as_bytes()) == fonte;
        let individual = tipo == "2" || tipo == "4";
        if fonte.is_some() {
            if eh(&fr.convenio) {
                if !(reg || cnpj) {
                    ac.marcar("CIH-010", Some(dad), Some(c_reg), Some(n), None);
                }
                if individual && !ben {
                    ac.marcar("CIH-011", Some(dad), Some(c_ben), Some(n), None);
                }
            } else if fr.com_cnpj.iter().any(|s| eh(s)) {
                if individual && !cnpj {
                    ac.marcar("CIH-012", Some(dad), Some(c_cnpj), Some(n), None);
                }
                if reg {
                    ac.marcar("CIH-013", Some(dad), Some(c_reg), Some(n), None);
                }
                if ben {
                    ac.marcar("CIH-013", Some(dad), Some(c_ben), Some(n), None);
                }
            } else {
                for (preench, c) in [(reg, c_reg), (cnpj, c_cnpj), (ben, c_ben)] {
                    if preench {
                        ac.marcar("CIH-013", Some(dad), Some(c), Some(n), None);
                    }
                }
            }
        }

        // Nascidos (só internação).
        if tipo == "2" {
            let nasc = numero(valor(linha, c_nasc)).unwrap_or(0);
            let declaracoes: Vec<bool> = c_dn.iter().map(|c| preenchido(valor(linha, c))).collect();
            let parto = l
                .parto
                .procedimentos
                .iter()
                .any(|p| p.as_bytes() == valor(linha, c_proc));
            if parto && nasc == 0 {
                ac.marcar("CIH-015", Some(dad), Some(c_nasc), Some(n), None);
            }
            let faltam = nasc > 5 || declaracoes.iter().take(nasc as usize).any(|ok| !ok);
            if faltam {
                ac.marcar("CIH-014", Some(dad), Some(c_nasc), Some(n), None);
            } else if nasc == 0 && declaracoes.iter().any(|x| *x) {
                ac.marcar("CIH-014", Some(dad), Some(c_dn[0]), Some(n), None);
            }
        }
    }

    if sem_movimento > 0 && com_movimento > 0 {
        ac.marcar("CIH-003", Some(dad), None, Some(primeira_sem_mov), None);
    }
    if cab_visto && sem_movimento == 0 && com_movimento == 0 {
        ac.marcar("CIH-005", Some(dad), None, None, None);
    }

    let comp_rel = competencia.as_ref().map(|c| {
        format!(
            "{}{}",
            String::from_utf8_lossy(&c[2..6]),
            String::from_utf8_lossy(&c[0..2])
        )
    });
    let mut achados = ac.achados;
    achados.retain(|a| a.ocorrencias > 0);
    Relatorio {
        leiaute: l.leiaute.nome.clone(),
        competencia: comp_rel,
        linhas: linhas.len(),
        achados,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const MARCA: &str = "ZZMARCAZZ";

    fn linha(tipo: &str, trocas: &[(&str, &str)]) -> String {
        let l = LeiauteCiha::embutido();
        let dad = l.registro("dados").unwrap();
        let mut b = vec![b' '; dad.tamanho];
        b[0] = tipo.as_bytes()[0];
        let padrao = [
            ("NOME_PAC", MARCA),
            ("DS_LOGR", "RUA DE TESTE"),
            ("COD_MUNIC", "500270"),
            ("DS_UF", "MS"),
            ("CEP", "79000000"),
            ("DT_NASC", "01011980"),
            ("SEXO", "F"),
            ("PROC_REA", "0301010072"),
            ("DIAG_PRIN", "A000"),
            ("DT_ATENDIMENTO", "10082026"),
            ("DT_ALTA", "12082026"),
            ("TP_ALTA", "11"),
            ("TP_FREMU", "02"),
            ("NU_PRONT", "123"),
            ("DT_CMPT", "082026"),
            ("QTD_ATENDIMENTO", "000001"),
            ("CO_MODALIDADE", "02"),
        ];
        for (nome, v) in padrao.iter().chain(trocas.iter()) {
            let c = dad.campo(nome).unwrap();
            let t = c.tamanho();
            let txt = if c.tipo == Tipo::Num {
                format!("{v:0>t$}")
            } else {
                format!("{v:<t$}")
            };
            b[c.ini - 1..c.fim].copy_from_slice(&txt.as_bytes()[..t]);
        }
        String::from_utf8(b).unwrap()
    }

    fn arquivo(linhas: &[String]) -> Vec<u8> {
        let mut s = String::from("112345671.0.4.2\r\n");
        for l in linhas {
            s.push_str(l);
            s.push_str("\r\n");
        }
        s.into_bytes()
    }

    fn ids(r: &Relatorio) -> Vec<&'static str> {
        r.achados.iter().map(|a| a.regra).collect()
    }

    #[test]
    fn manifesto_confere_com_o_documento() {
        let l = LeiauteCiha::embutido();
        assert_eq!(l.registro("1").unwrap().tamanho, 15);
        let d = l.registro("dados").unwrap();
        assert_eq!(d.tamanho, 390);
        let pos = |n: &str| {
            let c = d.campo(n).unwrap();
            (c.ini, c.fim)
        };
        assert_eq!(pos("NOME_PAC"), (2, 61));
        assert_eq!(pos("CNS"), (132, 146));
        assert_eq!(pos("PROC_REA"), (147, 156));
        assert_eq!(pos("TP_FREMU"), (183, 184));
        assert_eq!(pos("CNPJ_OPER"), (231, 244));
        assert_eq!(pos("NU_NASC"), (286, 286));
        assert_eq!(pos("NU_DN5"), (331, 341));
        assert_eq!(pos("DT_CMPT"), (357, 362));
        assert_eq!(pos("CO_MODALIDADE"), (369, 370));
        assert_eq!(pos("NU_TISS"), (371, 390));
        assert_eq!(d.campos.len(), 35);
    }

    #[test]
    fn arquivo_sintetico_correto_nao_gera_achado() {
        let d = arquivo(&[
            linha("2", &[]),
            linha("4", &[("CO_MODALIDADE", "01"), ("DT_ALTA", "")]),
            linha("5", &[("NOME_PAC", ""), ("DS_LOGR", "")]),
        ]);
        let r = conferir_ciha(&d);
        assert!(r.achados.is_empty(), "{:?}", ids(&r));
        assert_eq!(r.competencia.as_deref(), Some("202608"));
        assert_eq!(r.linhas, 4);
    }

    #[test]
    fn reconhece_pelo_cabecalho_sem_confundir_com_bpa_apac_raas() {
        assert!(parece_ciha(b"112345671.0.4.2"));
        assert!(!parece_ciha(b"01#BPA#202608"));
        assert!(!parece_ciha(b"01#APAC202608"));
        assert!(!parece_ciha(b"1ABC"));
    }

    #[test]
    fn sem_movimento_e_estrutura_da_remessa() {
        let ok = conferir_ciha(&arquivo(&["3".to_string()]));
        assert!(ok.achados.is_empty(), "{:?}", ids(&ok));
        let vazio = conferir_ciha(b"112345671.0.4.2\r\n");
        assert_eq!(ids(&vazio), ["CIH-005"]);
        let misto = conferir_ciha(&arquivo(&["3".into(), linha("2", &[])]));
        assert_eq!(ids(&misto), ["CIH-003"]);
        let sujo = conferir_ciha(&arquivo(&["3 ALGO".into()]));
        assert_eq!(ids(&sujo), ["CIH-004"]);
        let sem_cab = conferir_ciha(linha("2", &[]).as_bytes());
        assert!(ids(&sem_cab).contains(&"CIH-001"));
        let tipo = conferir_ciha(&arquivo(&["9".into()]));
        assert!(ids(&tipo).contains(&"CIH-002"));
        let dois = conferir_ciha(b"112345671.0.4.2\r\n112345671.0.4.2\r\n3\r\n");
        assert_eq!(ids(&dois), ["CAB-002"]);
        let versao = conferir_ciha(b"112345679.9.9.9\r\n3\r\n");
        assert_eq!(ids(&versao), ["CIH-020"]);
    }

    #[test]
    fn tamanho_obrigatorios_formatos_e_dominios() {
        let curta = linha("2", &[]);
        let r = conferir_ciha(&arquivo(&[curta[..300].to_string()]));
        assert_eq!(ids(&r), ["LEI-001"]);

        let r = conferir_ciha(&arquivo(&[linha(
            "2",
            &[
                ("NOME_PAC", ""),
                ("DT_ALTA", ""),
                ("SEXO", "X"),
                ("DT_NASC", "31022026"),
                ("COD_MUNIC", "50A270"),
            ],
        )]));
        let v = ids(&r);
        for esperado in ["LEI-005", "LEI-006", "CIH-021", "LEI-004"] {
            assert!(v.contains(&esperado), "{esperado} em {v:?}");
        }
        // Tipo 4 não exige alta; tipo 5 não exige paciente.
        let r = conferir_ciha(&arquivo(&[
            linha(
                "4",
                &[("DT_ALTA", ""), ("TP_ALTA", ""), ("CO_MODALIDADE", "01")],
            ),
            linha(
                "5",
                &[("NOME_PAC", ""), ("NU_PRONT", ""), ("DIAG_PRIN", "")],
            ),
        ]));
        assert!(r.achados.is_empty(), "{:?}", ids(&r));
        // DIAG_PRIN em branco no tipo 2 é só informação (Orientações Técnicas).
        let r = conferir_ciha(&arquivo(&[linha("2", &[("DIAG_PRIN", "")])]));
        assert_eq!(ids(&r), ["LEI-011"]);
        assert!(r.sem_erros());
    }

    #[test]
    fn datas_e_competencia() {
        let r = conferir_ciha(&arquivo(&[linha("2", &[("DT_ALTA", "01082026")])]));
        assert_eq!(ids(&r), ["CIH-007"]);
        let r = conferir_ciha(&arquivo(&[linha("2", &[("QT_UTI", "9")])]));
        assert_eq!(ids(&r), ["CIH-009"]);
        let r = conferir_ciha(&arquivo(&[linha("2", &[("QT_UTI", "3")])]));
        assert!(r.achados.is_empty());
        let r = conferir_ciha(&arquivo(&[linha("2", &[("DT_CMPT", "072026")])]));
        assert_eq!(ids(&r), ["CIH-008"]);
        let r = conferir_ciha(&arquivo(&[
            linha("2", &[]),
            linha(
                "2",
                &[
                    ("DT_CMPT", "092026"),
                    ("DT_ALTA", "12092026"),
                    ("DT_ATENDIMENTO", "10092026"),
                ],
            ),
        ]));
        assert_eq!(ids(&r), ["CIH-006"]);
        let r = conferir_ciha(&arquivo(&[linha("2", &[("DT_CMPT", "132026")])]));
        assert!(ids(&r).contains(&"CIH-021"));
    }

    #[test]
    fn fonte_de_remuneracao_e_operadora() {
        let r = conferir_ciha(&arquivo(&[linha("2", &[("TP_FREMU", "01")])]));
        let v = ids(&r);
        assert!(v.contains(&"CIH-010") && v.contains(&"CIH-011"), "{v:?}");
        let r = conferir_ciha(&arquivo(&[linha(
            "2",
            &[
                ("TP_FREMU", "01"),
                ("REG_ANS", "123456"),
                ("CO_BENEF", "ABC"),
            ],
        )]));
        assert!(r.achados.is_empty(), "{:?}", ids(&r));
        let r = conferir_ciha(&arquivo(&[linha("2", &[("TP_FREMU", "06")])]));
        assert_eq!(ids(&r), ["CIH-012"]);
        let r = conferir_ciha(&arquivo(&[linha(
            "2",
            &[("TP_FREMU", "02"), ("REG_ANS", "123456")],
        )]));
        assert_eq!(ids(&r), ["CIH-013"]);
        // CNPJ zerado vale como vazio.
        let r = conferir_ciha(&arquivo(&[linha(
            "2",
            &[("TP_FREMU", "02"), ("CNPJ_OPER", "0")],
        )]));
        assert!(r.achados.is_empty(), "{:?}", ids(&r));
        // CNPJ com dígito errado.
        let r = conferir_ciha(&arquivo(&[linha(
            "2",
            &[("TP_FREMU", "06"), ("CNPJ_OPER", "11111111000199")],
        )]));
        assert_eq!(ids(&r), ["DVR-003"]);
    }

    #[test]
    fn nascidos_e_parto() {
        let r = conferir_ciha(&arquivo(&[linha("2", &[("PROC_REA", "0310010039")])]));
        assert_eq!(ids(&r), ["CIH-015"]);
        let r = conferir_ciha(&arquivo(&[linha(
            "2",
            &[
                ("PROC_REA", "0310010039"),
                ("NU_NASC", "2"),
                ("NU_DN1", "12345678901"),
            ],
        )]));
        assert_eq!(ids(&r), ["CIH-014"]);
        let r = conferir_ciha(&arquivo(&[linha(
            "2",
            &[
                ("PROC_REA", "0310010039"),
                ("NU_NASC", "2"),
                ("NU_DN1", "12345678901"),
                ("NU_DN2", "99999999999"),
            ],
        )]));
        assert!(r.achados.is_empty(), "{:?}", ids(&r));
        let r = conferir_ciha(&arquivo(&[linha("2", &[("NU_DN1", "12345678901")])]));
        assert_eq!(ids(&r), ["CIH-014"]);
    }

    #[test]
    fn cns_quantidade_e_modalidade() {
        let r = conferir_ciha(&arquivo(&[linha("2", &[("CNS", "0")])]));
        assert_eq!(ids(&r), ["CIH-016"]);
        let r = conferir_ciha(&arquivo(&[linha("2", &[("CNS", "700000000000000")])]));
        assert_eq!(ids(&r), ["DVR-002"]);
        let r = conferir_ciha(&arquivo(&[linha("2", &[("QTD_ATENDIMENTO", "0")])]));
        assert_eq!(ids(&r), ["CIH-017"]);
        let r = conferir_ciha(&arquivo(&[linha("2", &[("CO_MODALIDADE", "01")])]));
        assert_eq!(ids(&r), ["CIH-018"]);
    }

    #[test]
    fn relatorio_nunca_traz_conteudo_de_campo_e_regras_nascem_nao_confirmadas() {
        let r = conferir_ciha(&arquivo(&[linha(
            "2",
            &[("SEXO", "X"), ("DT_ALTA", "01082026")],
        )]));
        assert!(!r.achados.is_empty());
        let texto = r.texto();
        let json = format!("{r:?}");
        assert!(!texto.contains(MARCA) && !json.contains(MARCA));
        assert!(!texto.contains("RUA DE TESTE"));
        for a in &r.achados {
            assert_eq!(a.estado, crate::regras::Estado::NaoConfirmada);
        }
    }

    #[test]
    fn manifesto_com_buraco_e_recusado() {
        let t = CIHA_TOML
            .replace("\r\n", "\n")
            .replace("ini = 62\nfim = 86", "ini = 63\nfim = 86");
        assert!(t.contains("ini = 63"));
        assert!(LeiauteCiha::de_toml(&t).is_err());
    }

    #[test]
    fn datas_civis() {
        assert_eq!(dias_civis(1970, 1, 1), 0);
        assert_eq!(dias_civis(2026, 3, 1) - dias_civis(2026, 2, 28), 1);
        assert_eq!(dias_civis(2028, 3, 1) - dias_civis(2028, 2, 28), 2);
    }
}
