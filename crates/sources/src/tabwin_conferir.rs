//! "Ver arquivo": conferência dos códigos de um DBF/DBC do DATASUS contra o SIGTAP da competência
//! e o CNES carregados (o código existe? está vigente?). Só lê; nada é gravado nem enviado.
//!
//! Quais campos carregam código de procedimento ou de estabelecimento vem de `CAMPOS`, medido nos
//! DBC reais do MS (RD 2607, SP 2607, PA 2607, ST 2608, LT 2608; ver `docs/fontes/tabwin.md`).
//! Campo fora da lista não é conferido: o nome sozinho não prova o conteúdo em outros arquivos.

use crate::dbf::Dbf;
use crate::tabwin_ver::ArquivoVer;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Dominio {
    /// Procedimento do SIGTAP (10 dígitos), vigente na competência.
    Procedimento,
    /// Estabelecimento do CNES (7 dígitos).
    Cnes,
    /// Município do estabelecimento (código IBGE de 6 dígitos, sem dígito verificador).
    Municipio,
}

/// Campos conferíveis (nome no DBF → domínio). Cada nome foi visto com o tamanho certo
/// (C10 para procedimento, C7 para CNES) e com códigos do formato esperado nos arquivos reais.
pub const CAMPOS: &[(&str, Dominio)] = &[
    ("PROC_REA", Dominio::Procedimento),
    ("PROC_SOLIC", Dominio::Procedimento),
    ("SP_PROCREA", Dominio::Procedimento),
    ("PA_PROC_ID", Dominio::Procedimento),
    ("CNES", Dominio::Cnes),
    ("SP_CNES", Dominio::Cnes),
    ("PA_CODUNI", Dominio::Cnes),
    // Município do ESTABELECIMENTO, medido em 17/12/2026 nos DBC reais de MS e SP (SIA/SIH 2607,
    // CNES 2608): todos C(6), só dígitos, IBGE sem DV, sem vazios. Os campos de município do
    // paciente (MUNIC_RES, PA_MUNPCN) ficam de fora de propósito: são dado pessoal.
    ("PA_UFMUN", Dominio::Municipio),
    ("MUNIC_MOV", Dominio::Municipio),
    ("SP_M_HOSP", Dominio::Municipio),
    ("MUN_MOV", Dominio::Municipio),
    ("CODUFMUN", Dominio::Municipio),
];

/// Pares (ano, mês) ou campo único `AAAAMM` de onde sai a competência do arquivo, na ordem de
/// preferência. `ANO_CMPT`/`MES_CMPT` (RD) é a competência de processamento da AIH.
const CAMPOS_COMPETENCIA: &[(&str, Option<&str>)] = &[
    ("ANO_CMPT", Some("MES_CMPT")),
    ("SP_AA", Some("SP_MM")),
    ("PA_CMP", None),
    ("COMPETEN", None),
];

/// O que o programa sabe do SIGTAP e do CNES carregados.
pub trait Referencia {
    /// Dos `codigos` pedidos, os que existem (procedimento: vigente na competência). `None` =
    /// não há referência carregada para o domínio (a conferência desse campo é pulada).
    fn existentes(&self, dominio: Dominio, codigos: &BTreeSet<String>) -> Option<BTreeSet<String>>;
}

#[derive(Debug, Clone, Serialize)]
pub struct ConferenciaCampo {
    pub campo: String,
    pub dominio: Dominio,
    pub conferidos: usize,
    pub existentes: usize,
    pub inexistentes: usize,
    pub vazios: usize,
    /// Códigos distintos que não existem, os mais frequentes primeiro (até 5), com a contagem.
    pub exemplos_inexistentes: Vec<(String, usize)>,
}

impl ArquivoVer {
    /// Competência `AAAAMM` do 1º registro, se o arquivo tem os campos conhecidos e o valor é
    /// uma competência válida.
    pub fn competencia_do_arquivo(&self) -> Option<String> {
        let aberto = Dbf::abrir(&self.dbf).ok()?;
        let cab = &aberto.cabecalho;
        let r = aberto.registros().next()?;
        for (a, m) in CAMPOS_COMPETENCIA {
            let Some(ia) = cab.indice(a) else { continue };
            let texto = match m {
                Some(m) => format!("{}{}", r.texto(ia), r.texto(cab.indice(m)?)),
                None => r.texto(ia),
            };
            let (ano, mes) = (texto.get(..4)?, texto.get(4..)?);
            if texto.len() == 6
                && ano.bytes().all(|b| b.is_ascii_digit())
                && matches!(mes.parse::<u32>(), Ok(1..=12))
            {
                return Some(texto);
            }
        }
        None
    }

    /// Confere os campos de `CAMPOS` presentes no arquivo contra `referencia`.
    pub fn conferir(&self, referencia: &dyn Referencia) -> Vec<ConferenciaCampo> {
        let Ok(aberto) = Dbf::abrir(&self.dbf) else {
            return Vec::new();
        };
        let cab = &aberto.cabecalho;
        let mut saida = Vec::new();
        for (nome, dominio) in CAMPOS {
            let Some(i) = cab.indice(nome) else { continue };
            let mut contagem: BTreeMap<String, usize> = BTreeMap::new();
            let mut vazios = 0usize;
            for r in aberto.registros() {
                let t = r.texto(i);
                if t.is_empty() {
                    vazios += 1;
                } else {
                    *contagem.entry(t).or_default() += 1;
                }
            }
            let distintos: BTreeSet<String> = contagem.keys().cloned().collect();
            let Some(existem) = referencia.existentes(*dominio, &distintos) else {
                continue;
            };
            let mut ruins: Vec<(String, usize)> = contagem
                .iter()
                .filter(|(k, _)| !existem.contains(*k))
                .map(|(k, v)| (k.clone(), *v))
                .collect();
            let inexistentes: usize = ruins.iter().map(|(_, v)| v).sum();
            ruins.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            ruins.truncate(5);
            let conferidos: usize = contagem.values().sum();
            saida.push(ConferenciaCampo {
                campo: cab.campos[i].nome.clone(),
                dominio: *dominio,
                conferidos,
                existentes: conferidos - inexistentes,
                inexistentes,
                vazios,
                exemplos_inexistentes: ruins,
            });
        }
        saida
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dbf::testes::montar;
    use crate::tabwin_ver::{Formato, Tradutor};

    struct Fixa;
    impl Referencia for Fixa {
        fn existentes(&self, d: Dominio, c: &BTreeSet<String>) -> Option<BTreeSet<String>> {
            match d {
                Dominio::Procedimento => Some(
                    c.iter()
                        .filter(|x| x.as_str() == "0301060088")
                        .cloned()
                        .collect(),
                ),
                Dominio::Cnes => None,
                Dominio::Municipio => Some(
                    c.iter()
                        .filter(|x| x.as_str() == "500025")
                        .cloned()
                        .collect(),
                ),
            }
        }
    }

    fn arquivo(campos: &[(&str, char, u8)], regs: &[&[&str]]) -> ArquivoVer {
        ArquivoVer::abrir(
            montar(campos, regs, 0x0D),
            Formato::Dbf,
            Tradutor::default(),
        )
        .unwrap()
    }

    #[test]
    fn confere_procedimento_e_pula_dominio_sem_referencia() {
        let a = arquivo(
            &[("PROC_REA", 'C', 10), ("CNES", 'C', 7), ("OUTRO", 'C', 10)],
            &[
                &["0301060088", "2371618", "x"],
                &["0301060088", "2371618", "x"],
                &["9999999999", "2371618", "x"],
                &["", "2371618", "x"],
            ],
        );
        let r = a.conferir(&Fixa);
        assert_eq!(r.len(), 1, "CNES sem referência e OUTRO fora da lista");
        let c = &r[0];
        assert_eq!(c.campo, "PROC_REA");
        assert_eq!(
            (c.conferidos, c.existentes, c.inexistentes, c.vazios),
            (3, 2, 1, 1)
        );
        assert_eq!(c.exemplos_inexistentes, vec![("9999999999".to_string(), 1)]);
    }

    #[test]
    fn confere_municipio_do_estabelecimento_e_ignora_o_do_paciente() {
        let a = arquivo(
            &[("PA_UFMUN", 'C', 6), ("PA_MUNPCN", 'C', 6)],
            &[
                &["500025", "500025"],
                &["500025", "111111"],
                &["999999", "222222"],
            ],
        );
        let r = a.conferir(&Fixa);
        assert_eq!(r.len(), 1, "o município do paciente nunca é lido: {r:?}");
        let c = &r[0];
        assert_eq!(c.campo, "PA_UFMUN");
        assert_eq!(c.dominio, Dominio::Municipio);
        assert_eq!((c.conferidos, c.existentes, c.inexistentes), (3, 2, 1));
        assert_eq!(c.exemplos_inexistentes, vec![("999999".to_string(), 1)]);
    }

    #[test]
    fn competencia_do_arquivo_por_campos_conhecidos() {
        let a = arquivo(
            &[("ANO_CMPT", 'C', 4), ("MES_CMPT", 'C', 2)],
            &[&["2026", "07"]],
        );
        assert_eq!(a.competencia_do_arquivo().as_deref(), Some("202607"));
        let b = arquivo(&[("COMPETEN", 'C', 6)], &[&["202613"]]);
        assert_eq!(b.competencia_do_arquivo(), None, "mês inválido");
        let c = arquivo(&[("X", 'C', 6)], &[&["202607"]]);
        assert_eq!(c.competencia_do_arquivo(), None);
    }
}
