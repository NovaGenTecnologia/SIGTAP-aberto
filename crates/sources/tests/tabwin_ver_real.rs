//! Prova do "Ver arquivo" com arquivo real (não versionado).
//! `SA_VER_DADOS` = .dbc/.dbf; `SA_VER_DEF` = .def (as .cnv ao lado). Só contagens vão para a saída.

use sa_sources::latin1::decodificar;
use sa_sources::tabwin_def;
use sa_sources::tabwin_ver::{ArquivoVer, Formato, Tradutor, achar_arquivo};
use std::path::Path;

#[test]
fn ver_arquivo_real_traduz_e_mede_cobertura() {
    let (Ok(dados), Ok(def)) = (std::env::var("SA_VER_DADOS"), std::env::var("SA_VER_DEF")) else {
        eprintln!("SA_VER_DADOS/SA_VER_DEF não definidas: prova não executada");
        return;
    };
    let d = tabwin_def::ler(&decodificar(&std::fs::read(&def).unwrap())).unwrap();
    let base = Path::new(&def).parent().unwrap();
    let t = Tradutor::de_def(&d, |rel| {
        achar_arquivo(base, rel)
            .and_then(|p| std::fs::read(p).ok())
            .map(|b| decodificar(&b))
    });
    println!("avisos do tradutor: {}", t.avisos.len());
    let formato = if dados.to_ascii_lowercase().ends_with(".dbc") {
        Formato::Dbc
    } else {
        Formato::Dbf
    };
    let a = ArquivoVer::abrir(std::fs::read(&dados).unwrap(), formato, t).unwrap();
    println!(
        "registros: {}, campos traduzidos: {}",
        a.total,
        a.cobertura.len()
    );
    for c in &a.cobertura {
        println!(
            "{} ({}): {} traduzidos, {} sem tradução, {} vazios",
            c.campo, c.tabela, c.traduzidos, c.sem_traducao, c.vazios
        );
    }
    assert!(a.total > 0);
    assert!(
        !a.cobertura.is_empty(),
        "nenhum campo do DBF casou com o DEF"
    );
    assert_eq!(a.pagina(0, 5).linhas.len(), a.total.min(5));
}
