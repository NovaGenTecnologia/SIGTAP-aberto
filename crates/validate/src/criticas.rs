//! Códigos oficiais de crítica ligados às regras, como dados (`criticas/*.toml`).
//!
//! A ligação é apoio: mostra ao faturista o termo oficial (ex.: código da ANS) que costuma
//! corresponder à regra. Ela **não confirma** a regra; isso só acontece com arquivo rejeitado
//! real + retorno oficial. Regra sem ligação = nenhuma crítica oficial lida e comparada.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const ANS: &str = include_str!("../criticas/ans_monitoramento.toml");
const CNES: &str = include_str!("../criticas/cnes_glossario.toml");
const LIGACOES: &str = include_str!("../criticas/ligacoes.toml");

#[derive(Debug, Deserialize)]
struct ArqCriticas {
    critica: Vec<Critica>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Critica {
    pub codigo: String,
    pub descricao: String,
    /// Descrição completa, quando a fonte traz (glossário do CNES).
    #[serde(default)]
    pub completa: String,
    #[serde(default)]
    pub campo: Vec<CampoCritica>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CampoCritica {
    pub id: String,
    pub nome: String,
    pub criterio: String,
}

#[derive(Debug, Deserialize)]
struct ArqLigacoes {
    fonte: Vec<Fonte>,
    ligacao: Vec<Ligacao>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Fonte {
    pub id: String,
    pub nome: String,
    pub arquivo: String,
    pub aviso: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Ligacao {
    pub regra: String,
    pub fonte: String,
    pub codigo: String,
    pub grau: String,
    pub nota: String,
}

/// Crítica oficial ligada a uma regra, pronta para o relatório e a tela.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CriticaOficial {
    pub fonte: String,
    pub fonte_nome: String,
    pub codigo: String,
    pub descricao: String,
    /// "equivalente" ou "parecida".
    pub grau: String,
    pub nota: String,
    pub aviso: String,
}

struct Base {
    ans: Vec<Critica>,
    cnes: Vec<Critica>,
    fontes: Vec<Fonte>,
    ligacoes: Vec<Ligacao>,
}

fn base() -> &'static Base {
    static B: OnceLock<Base> = OnceLock::new();
    B.get_or_init(|| {
        let ans: ArqCriticas = toml::from_str(ANS).expect("criticas/ans_monitoramento.toml");
        let cnes: ArqCriticas = toml::from_str(CNES).expect("criticas/cnes_glossario.toml");
        let l: ArqLigacoes = toml::from_str(LIGACOES).expect("criticas/ligacoes.toml");
        Base {
            ans: ans.critica,
            cnes: cnes.critica,
            fontes: l.fonte,
            ligacoes: l.ligacao,
        }
    })
}

/// Críticas do glossário do SCNES (CNES); o código é `planilha:número`.
pub fn criticas_cnes() -> &'static [Critica] {
    &base().cnes
}

/// Críticas da fonte da ANS (monitoramento), com os campos e critérios.
pub fn criticas_ans() -> &'static [Critica] {
    &base().ans
}

fn buscar(fonte: &str, codigo: &str) -> Option<&'static Critica> {
    match fonte {
        "ans-monitoramento" => base().ans.iter().find(|c| c.codigo == codigo),
        "cnes-glossario" => base().cnes.iter().find(|c| c.codigo == codigo),
        _ => None,
    }
}

/// Críticas oficiais ligadas à regra (vazio quando não há ligação lida e comparada).
pub fn da_regra(regra: &str) -> Vec<CriticaOficial> {
    let b = base();
    b.ligacoes
        .iter()
        .filter(|l| l.regra == regra)
        .filter_map(|l| {
            let c = buscar(&l.fonte, &l.codigo)?;
            let f = b.fontes.iter().find(|f| f.id == l.fonte)?;
            Some(CriticaOficial {
                fonte: l.fonte.clone(),
                fonte_nome: f.nome.clone(),
                codigo: c.codigo.clone(),
                descricao: c.descricao.clone(),
                grau: l.grau.clone(),
                nota: l.nota.clone(),
                aviso: f.aviso.clone(),
            })
        })
        .collect()
}

/// Ligações cruas, para conferir contra os catálogos de regras (teste).
pub fn ligacoes() -> &'static [Ligacao] {
    &base().ligacoes
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tabela_da_ans_tem_78_codigos_e_227_linhas() {
        let c = criticas_ans();
        assert_eq!(c.len(), 78);
        assert_eq!(c.iter().map(|x| x.campo.len()).sum::<usize>(), 227);
        let mut cods: Vec<_> = c.iter().map(|x| &x.codigo).collect();
        cods.sort();
        cods.dedup();
        assert_eq!(cods.len(), 78, "código repetido");
    }

    #[test]
    fn toda_ligacao_aponta_para_critica_existente_com_grau_valido() {
        for l in ligacoes() {
            assert!(
                buscar(&l.fonte, &l.codigo).is_some(),
                "{}: {}",
                l.regra,
                l.codigo
            );
            assert!(
                matches!(l.grau.as_str(), "equivalente" | "parecida"),
                "{}",
                l.regra
            );
            assert!(base().fontes.iter().any(|f| f.id == l.fonte));
        }
    }

    #[test]
    fn glossario_do_cnes_tem_742_criticas_com_chave_unica() {
        let c = criticas_cnes();
        assert_eq!(c.len(), 742);
        let mut cods: Vec<_> = c.iter().map(|x| &x.codigo).collect();
        cods.sort();
        cods.dedup();
        assert_eq!(cods.len(), 742, "código repetido");
        assert!(c.iter().any(|x| x.codigo == "estabelecimento:80"));
    }

    #[test]
    fn cne_003_liga_ao_glossario_do_cnes_como_parecida() {
        let v = da_regra("CNE-003");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].fonte, "cnes-glossario");
        assert_eq!(v[0].grau, "parecida");
    }

    #[test]
    fn hash_do_tiss_liga_ao_5014() {
        let v = da_regra("TIS-003");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].codigo, "5014");
        assert_eq!(v[0].grau, "equivalente");
        assert!(da_regra("LEI-001").is_empty());
    }
}
