//! Prova do "Ver arquivo → Conferir códigos" com dados reais (não versionados).
//!
//! `SA_SIGTAP_BANCO_CONSULTA` = banco do SIGTAP; `SA_VER_DADOS` = pasta com `RDMS*.dbc`, `SPMS*.dbc`,
//! `PAMS*.dbc` e `STMS*.dbc` (os que existirem são conferidos). Sem as duas variáveis, não roda.
//! A saída traz só nomes de campo e contagens.

use sa_core::Competencia;
use sa_packs::cnes::{BancoCnes, Filtro, Origem};
use sa_query::Consulta;
use sa_query::ver_referencia::ReferenciaVer;
use sa_sources::tabwin_ver::{ArquivoVer, Formato, Tradutor};
use sa_sources::dbc;
use std::path::PathBuf;

#[test]
fn confere_codigos_dos_arquivos_reais() {
    let (Ok(sig), Ok(pasta)) = (
        std::env::var("SA_SIGTAP_BANCO_CONSULTA"),
        std::env::var("SA_VER_DADOS"),
    ) else {
        eprintln!("SA_SIGTAP_BANCO_CONSULTA/SA_VER_DADOS não definidas: prova não executada");
        return;
    };
    let pasta = PathBuf::from(pasta);
    let q = Consulta::abrir(&PathBuf::from(sig)).unwrap();
    let achar = |prefixo: &str| {
        std::fs::read_dir(&pasta)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .find(|p| {
                let n = p
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_ascii_uppercase();
                n.starts_with(prefixo) && n.ends_with(".DBC")
            })
    };
    // CNES: só o ST do MS, carregado num banco temporário.
    let cnes_db = std::env::temp_dir().join(format!("sa_ver_cnes_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&cnes_db);
    let mut bancos = Vec::new();
    if let Some(st) = achar("STMS") {
        let bruto = std::fs::read(&st).unwrap();
        let dbf = dbc::para_dbf(&bruto, dbc::LIMITE_PADRAO).unwrap();
        let mut b = BancoCnes::abrir(&cnes_db).unwrap();
        b.carregar(
            &sa_sources::cnes::Manifesto::carregar(),
            "ST",
            &Origem {
                uf: "MS",
                arquivo: "STMS.dbc",
                sha256: "prova",
                bytes: bruto.len() as u64,
            },
            &dbf,
            &Filtro::default(),
        )
        .unwrap();
        drop(b);
        bancos.push(("MS".to_string(), cnes_db.clone()));
    }
    for prefixo in ["RDMS", "SPMS", "PAMS", "STMS", "LTMS"] {
        let Some(p) = achar(prefixo) else { continue };
        let a = ArquivoVer::abrir(
            std::fs::read(&p).unwrap(),
            Formato::Dbc,
            Tradutor::default(),
        )
        .unwrap();
        let comp = a.competencia_do_arquivo();
        let ref_ = ReferenciaVer::nova(
            Some(&q),
            comp.as_deref().and_then(|c| Competencia::de_texto(c).ok()),
            bancos.clone(),
        )
        .unwrap();
        println!(
            "{prefixo}: {} registros, competência {:?}, sigtap_carregado={}",
            a.total,
            comp,
            ref_.tem_sigtap()
        );
        for c in a.conferir(&ref_) {
            println!(
                "  {} ({:?}): {} encontrados, {} não encontrados, {} vazios; sem match: {:?}",
                c.campo, c.dominio, c.existentes, c.inexistentes, c.vazios, c.exemplos_inexistentes
            );
        }
    }
    let _ = std::fs::remove_file(&cnes_db);
}
