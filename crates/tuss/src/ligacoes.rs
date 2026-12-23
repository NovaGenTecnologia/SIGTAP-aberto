//! Ligações TUSS × SIGTAP dos procedimentos citados em um arquivo TISS.
//!
//! É informação para quem confere, não crítica: código sem par no mapa não gera erro. Cada
//! par traz a origem; par por semelhança de texto aparece como **não confirmado**.

use crate::Par;
use std::collections::HashMap;

/// Mapa do catálogo do projeto, embutido no programa.
pub const MAPA_EMBUTIDO: &str = include_str!("../../../catalogo/tuss_sigtap.csv");

/// Máximo de procedimentos SIGTAP por código TUSS no texto (o CSV traz todos).
const LIMITE_NO_TEXTO: usize = 10;

/// Como o par foi obtido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confianca {
    /// Tabela de equivalência da ANS ou revisão humana.
    Oficial,
    Revisado,
    /// Semelhança de nomenclatura: ponto de partida, não confirmado.
    NaoConfirmado,
}

impl Confianca {
    pub fn de_origem(origem: &str) -> Self {
        if origem.starts_with("similaridade-") {
            Self::NaoConfirmado
        } else if origem.starts_with("ans-") {
            Self::Oficial
        } else {
            Self::Revisado
        }
    }
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Oficial => "tabela da ANS",
            Self::Revisado => "revisado por pessoa",
            Self::NaoConfirmado => "NÃO CONFIRMADO (por semelhança)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ligado {
    pub sigtap: String,
    /// Nome vigente no SIGTAP carregado; `None` se o SIGTAP não está carregado ou o código não está vigente.
    pub nome: Option<String>,
    pub grau: Option<u8>,
    pub origem: String,
    pub confianca: Confianca,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Situacao {
    Ligado(Vec<Ligado>),
    /// Revisão humana concluiu que não há procedimento SIGTAP equivalente.
    SemEquivalente,
    /// O mapa não tem este código.
    SemPar,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ligacao {
    pub tuss: String,
    pub citacoes: usize,
    pub situacao: Situacao,
}

/// Liga cada código TUSS citado (código, citações) aos procedimentos SIGTAP do mapa.
pub fn ligar(
    codigos: &[(String, usize)],
    mapa: &[Par],
    sem_equivalente: &[String],
    nomes: &HashMap<String, String>,
) -> Vec<Ligacao> {
    codigos
        .iter()
        .map(|(tuss, citacoes)| {
            let mut v: Vec<Ligado> = mapa
                .iter()
                .filter(|p| &p.tuss == tuss)
                .map(|p| Ligado {
                    sigtap: p.sigtap.clone(),
                    nome: nomes.get(&p.sigtap).cloned(),
                    grau: p.grau,
                    origem: p.origem.clone(),
                    confianca: Confianca::de_origem(&p.origem),
                })
                .collect();
            v.sort_by(|a, b| a.sigtap.cmp(&b.sigtap));
            let situacao = if !v.is_empty() {
                Situacao::Ligado(v)
            } else if sem_equivalente.iter().any(|s| s == tuss) {
                Situacao::SemEquivalente
            } else {
                Situacao::SemPar
            };
            Ligacao {
                tuss: tuss.clone(),
                citacoes: *citacoes,
                situacao,
            }
        })
        .collect()
}

/// Texto para terminal ou tela.
pub fn texto(l: &[Ligacao]) -> String {
    let mut s = String::from(
        "Ligações TUSS × SIGTAP dos procedimentos do arquivo (informação, não é crítica)\n",
    );
    if l.is_empty() {
        s.push_str("Nenhum procedimento da tabela TUSS 22 encontrado no arquivo.\n");
        return s;
    }
    let sem = l.iter().filter(|x| x.situacao == Situacao::SemPar).count();
    s.push_str(&format!(
        "{} código(s) TUSS distintos; {} sem par no mapa. Pares marcados NÃO CONFIRMADO vêm de semelhança de nomenclatura: confira antes de usar.\n\n",
        l.len(),
        sem
    ));
    for x in l {
        s.push_str(&format!("TUSS {} ({}x)\n", x.tuss, x.citacoes));
        match &x.situacao {
            Situacao::Ligado(v) => {
                for p in v.iter().take(LIMITE_NO_TEXTO) {
                    s.push_str(&format!(
                        "  -> SIGTAP {} {} | {}{}\n",
                        p.sigtap,
                        p.nome.as_deref().unwrap_or(
                            "(nome indisponível: SIGTAP não carregado ou código não vigente)"
                        ),
                        p.confianca.rotulo(),
                        p.grau.map(|g| format!(", grau {g}")).unwrap_or_default()
                    ));
                }
                if v.len() > LIMITE_NO_TEXTO {
                    s.push_str(&format!(
                        "  ... e mais {} procedimento(s) SIGTAP; a lista completa sai com --saida-ligacoes.\n",
                        v.len() - LIMITE_NO_TEXTO
                    ));
                }
            }
            Situacao::SemEquivalente => {
                s.push_str("  -> sem procedimento SIGTAP equivalente (revisão registrada)\n")
            }
            Situacao::SemPar => s.push_str("  -> sem par no mapa (ainda não revisado)\n"),
        }
    }
    s
}

/// CSV (`;`): uma linha por par, ou uma linha vazia de SIGTAP para código sem par.
pub fn csv(l: &[Ligacao]) -> String {
    let mut s =
        String::from("co_tuss;citacoes;situacao;co_sigtap;nome_sigtap;grau;origem;confianca\n");
    let limpo = |t: &str| t.replace([';', '\n', '\r'], " ");
    for x in l {
        match &x.situacao {
            Situacao::Ligado(v) => {
                for p in v {
                    s.push_str(&format!(
                        "{};{};ligado;{};{};{};{};{}\n",
                        x.tuss,
                        x.citacoes,
                        p.sigtap,
                        limpo(p.nome.as_deref().unwrap_or("")),
                        p.grau.map(|g| g.to_string()).unwrap_or_default(),
                        limpo(&p.origem),
                        p.confianca.rotulo()
                    ));
                }
            }
            Situacao::SemEquivalente => {
                s.push_str(&format!("{};{};sem_equivalente;;;;;\n", x.tuss, x.citacoes))
            }
            Situacao::SemPar => s.push_str(&format!("{};{};sem_par;;;;;\n", x.tuss, x.citacoes)),
        }
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::ler_mapa;

    #[test]
    fn liga_marca_confianca_e_nao_gera_erro_sem_par() {
        let m = ler_mapa("co_tuss;co_sigtap;grau;origem;data\n10101012;0301010072;3;ans-2017;2017-04-01\n10101012;0301010056;;similaridade-v1;2026-12-23\n20101015;0204030153;;revisao-manual;2026-12-23\n").unwrap();
        let nomes = HashMap::from([("0301010072".to_string(), "CONSULTA".to_string())]);
        let cods = vec![
            ("10101012".to_string(), 2),
            ("20101015".to_string(), 1),
            ("30000000".to_string(), 1),
            ("40000000".to_string(), 1),
        ];
        let l = ligar(&cods, &m, &["40000000".to_string()], &nomes);
        let Situacao::Ligado(v) = &l[0].situacao else {
            panic!()
        };
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].sigtap, "0301010056");
        assert_eq!(v[0].confianca, Confianca::NaoConfirmado);
        assert_eq!(v[1].confianca, Confianca::Oficial);
        assert_eq!(v[1].nome.as_deref(), Some("CONSULTA"));
        assert!(
            matches!(&l[1].situacao, Situacao::Ligado(v) if v[0].confianca == Confianca::Revisado)
        );
        assert_eq!(l[2].situacao, Situacao::SemPar);
        assert_eq!(l[3].situacao, Situacao::SemEquivalente);
        let t = texto(&l);
        assert!(t.contains("NÃO CONFIRMADO"));
        assert!(t.contains("1 sem par"));
        let c = csv(&l);
        assert_eq!(c.lines().count(), 1 + 2 + 1 + 1 + 1);
    }

    #[test]
    fn mapa_embutido_confere() {
        assert!(ler_mapa(MAPA_EMBUTIDO).unwrap().len() > 4000);
    }
}
