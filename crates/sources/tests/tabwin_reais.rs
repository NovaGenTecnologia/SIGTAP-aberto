//! Prova dos leitores de `.CNV` e `.DEF` do TabWin com arquivos reais do DATASUS (não versionados).
//!
//! `SA_TABWIN_DIR` = pasta (lida recursivamente) com o conteúdo do TAB415.zip ou de outro pacote
//! oficial. Sem a variável, o teste termina sem rodar. Só nomes e contagens vão para a saída.

use sa_sources::latin1::decodificar;
use sa_sources::{tabwin_cnv, tabwin_def};
use std::path::{Path, PathBuf};

fn varrer(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            varrer(&p, out);
        } else {
            out.push(p);
        }
    }
}

#[test]
fn cnv_e_def_reais_sao_lidos_sem_erro() {
    let Ok(dir) = std::env::var("SA_TABWIN_DIR") else {
        eprintln!("SA_TABWIN_DIR não definida: prova de DEF/CNV não executada");
        return;
    };
    let mut todos = Vec::new();
    varrer(Path::new(&dir), &mut todos);
    todos.sort();
    let (mut cnv_ok, mut def_ok) = (0, 0);
    let mut falhas = Vec::new();
    for p in &todos {
        let ext = p
            .extension()
            .map(|x| x.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        let nome = p.file_name().unwrap().to_string_lossy().into_owned();
        match ext.as_str() {
            "cnv" => {
                let t = decodificar(&std::fs::read(p).unwrap());
                match tabwin_cnv::ler(&t) {
                    Ok(c) => {
                        cnv_ok += 1;
                        let desc = c.descricoes();
                        let distintas = desc.len() as u32;
                        println!(
                            "CNV {nome}: {} categorias declaradas, {distintas} distintas, {} linhas, cod={} modo={:?}, {} códigos",
                            c.categorias,
                            c.linhas.len(),
                            c.tamanho_codigo,
                            c.modo,
                            c.mapa_codigos().len()
                        );
                    }
                    Err(e) => falhas.push(format!("CNV {nome}: linha {} {}", e.linha, e.mensagem)),
                }
            }
            "def" => {
                let t = decodificar(&std::fs::read(p).unwrap());
                match tabwin_def::ler(&t) {
                    Ok(d) => {
                        def_ok += 1;
                        println!(
                            "DEF {nome}: {} linhas, {} variáveis, {} avisos",
                            d.linhas.len(),
                            d.variaveis().count(),
                            d.avisos.len()
                        );
                        for (l, m) in &d.avisos {
                            println!("  AVISO {nome} linha {l}: {m}");
                        }
                    }
                    Err(e) => falhas.push(format!("DEF {nome}: linha {} {}", e.linha, e.mensagem)),
                }
            }
            _ => {}
        }
    }
    println!(
        "RESUMO: {cnv_ok} CNV e {def_ok} DEF lidos; {} falhas",
        falhas.len()
    );
    for f in &falhas {
        println!("FALHA {f}");
    }
    assert!(cnv_ok + def_ok > 0, "nenhum .cnv/.def em {dir}");
    assert!(falhas.is_empty(), "{} arquivos falharam", falhas.len());
}
