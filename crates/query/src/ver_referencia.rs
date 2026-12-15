//! Referência do "Ver arquivo": diz se os códigos de um DBF do DATASUS existem no SIGTAP da
//! competência e no CNES carregado (`sa_sources::tabwin_conferir`).

use crate::{Consulta, ErroConsulta};
use rusqlite::{Connection, OpenFlags};
use sa_core::Competencia;
use sa_sources::tabwin_conferir::{Dominio, Referencia};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// SIGTAP de uma competência carregada e os bancos de CNES por UF (`<UF>.db`).
pub struct ReferenciaVer<'a> {
    sigtap: Option<(&'a Consulta, i64)>,
    cnes: Vec<(String, Connection)>,
}

impl<'a> ReferenciaVer<'a> {
    /// `competencia`: precisa estar carregada para conferir procedimentos (senão, não há
    /// referência de procedimento). `bancos_cnes`: pares (UF, caminho); banco que não abre ou
    /// sem `cnes_st` é ignorado.
    pub fn nova(
        consulta: Option<&'a Consulta>,
        competencia: Option<Competencia>,
        bancos_cnes: Vec<(String, PathBuf)>,
    ) -> Result<Self, ErroConsulta> {
        let sigtap = match (consulta, competencia) {
            (Some(q), Some(c)) if q.tem_competencia(c) => Some((q, q.exigir(c)?)),
            _ => None,
        };
        let cnes = bancos_cnes
            .into_iter()
            .filter_map(|(uf, p)| {
                let c = Connection::open_with_flags(
                    &p,
                    OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
                )
                .ok()?;
                c.prepare("SELECT cnes FROM cnes_st LIMIT 0").ok()?;
                Some((uf, c))
            })
            .collect();
        Ok(Self { sigtap, cnes })
    }

    /// UFs cujo CNES foi consultado.
    pub fn ufs_cnes(&self) -> Vec<String> {
        self.cnes.iter().map(|(u, _)| u.clone()).collect()
    }

    pub fn tem_sigtap(&self) -> bool {
        self.sigtap.is_some()
    }
}

impl Referencia for ReferenciaVer<'_> {
    fn existentes(&self, dominio: Dominio, codigos: &BTreeSet<String>) -> Option<BTreeSet<String>> {
        match dominio {
            Dominio::Procedimento => {
                let (q, seq) = self.sigtap?;
                let cat = q.catalogo(seq).ok()?;
                Some(
                    codigos
                        .iter()
                        .filter(|c| cat.linha(c).is_some())
                        .cloned()
                        .collect(),
                )
            }
            Dominio::Cnes => {
                if self.cnes.is_empty() {
                    return None;
                }
                let mut achados = BTreeSet::new();
                for (_, c) in &self.cnes {
                    let Ok(mut st) = c.prepare("SELECT 1 FROM cnes_st WHERE cnes = ?1 LIMIT 1")
                    else {
                        continue;
                    };
                    for cod in codigos {
                        if !achados.contains(cod) && st.exists([cod]).unwrap_or(false) {
                            achados.insert(cod.clone());
                        }
                    }
                }
                Some(achados)
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cnes_por_uf_e_sem_banco_nao_ha_referencia() {
        let dir = std::env::temp_dir().join(format!("sa_verref_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("MS.db");
        let c = Connection::open(&p).unwrap();
        c.execute_batch("CREATE TABLE cnes_st(cnes TEXT); INSERT INTO cnes_st VALUES ('2371618');")
            .unwrap();
        drop(c);
        let r = ReferenciaVer::nova(
            None,
            None,
            vec![("MS".into(), p), ("SP".into(), dir.join("nao_existe.db"))],
        )
        .unwrap();
        assert_eq!(r.ufs_cnes(), ["MS"]);
        assert!(!r.tem_sigtap());
        let pedidos: BTreeSet<String> = ["2371618".to_string(), "0000001".to_string()].into();
        let ok = r.existentes(Dominio::Cnes, &pedidos).unwrap();
        assert_eq!(ok.into_iter().collect::<Vec<_>>(), ["2371618"]);
        assert!(r.existentes(Dominio::Procedimento, &pedidos).is_none());
        let vazia = ReferenciaVer::nova(None, None, vec![]).unwrap();
        assert!(vazia.existentes(Dominio::Cnes, &pedidos).is_none());
        // No Windows a pasta só sai depois de fechar as conexões.
        drop(r);
        drop(vazia);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
