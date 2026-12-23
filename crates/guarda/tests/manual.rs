//! Guarda do manual do faturista: todo botão, aba ou menu que `docs/ajuda` cita em negrito, numa frase
//! que manda clicar, escolher ou abrir, precisa existir como texto no código da interface.
//! Evita que um rótulo mude na tela e o manual continue mandando clicar num botão que não existe.

use std::path::{Path, PathBuf};

const GATILHOS: &[&str] = &[
    "clique", "clicar", "escolha", "abra", "use", "botão", "botões", "aba", "menu",
];

fn arquivos(dir: &Path, extensoes: &[&str], saida: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("pasta").flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name()
                .is_some_and(|n| n == "node_modules" || n == "dist")
            {
                continue;
            }
            arquivos(&p, extensoes, saida);
        } else if p
            .extension()
            .and_then(|x| x.to_str())
            .is_some_and(|x| extensoes.contains(&x))
        {
            let nome = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !nome.contains(".test.") {
                saida.push(p);
            }
        }
    }
}

/// Trechos em negrito (`**texto**`) de uma linha.
fn negritos(linha: &str) -> Vec<&str> {
    linha.split("**").skip(1).step_by(2).collect()
}

fn tem_gatilho(linha: &str) -> bool {
    let minuscula = linha.to_lowercase();
    minuscula
        .split(|c: char| !c.is_alphabetic())
        .any(|palavra| GATILHOS.contains(&palavra))
}

#[test]
fn rotulos_citados_no_manual_existem_na_interface() {
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut fontes = Vec::new();
    arquivos(
        &raiz.join("crates/app/web/src"),
        &["ts", "tsx"],
        &mut fontes,
    );
    assert!(
        !fontes.is_empty(),
        "não achei o código da interface em crates/app/web/src"
    );
    let codigo: String = fontes
        .iter()
        .map(|p| {
            std::fs::read_to_string(p)
                .unwrap_or_default()
                .to_lowercase()
        })
        .collect::<Vec<_>>()
        .join("\n");

    let mut faltam = Vec::new();
    for e in std::fs::read_dir(raiz.join("docs/ajuda"))
        .expect("docs/ajuda")
        .flatten()
    {
        let caminho = e.path();
        let nome = e.file_name().to_string_lossy().to_string();
        // A página de regras é gerada do catálogo e tem o próprio teste.
        if !nome.ends_with(".md") || nome.starts_with("08-") {
            continue;
        }
        let texto = std::fs::read_to_string(&caminho).expect("página do manual");
        for linha in texto.lines().filter(|l| tem_gatilho(l)) {
            for trecho in negritos(linha) {
                let t = trecho
                    .trim()
                    .trim_end_matches(['.', ':', '…'])
                    .to_lowercase();
                // Frase de aviso, não rótulo: termina em ponto ou tem mais de cinco palavras.
                if trecho.trim().ends_with('.') || t.split_whitespace().count() > 5 || t.is_empty()
                {
                    continue;
                }
                if !codigo.contains(&t) {
                    faltam.push(format!("{nome}: **{trecho}**"));
                }
            }
        }
    }
    assert!(
        faltam.is_empty(),
        "o manual manda usar rótulos que não existem no código da interface (mudou o rótulo? atualize docs/ajuda):\n{}",
        faltam.join("\n")
    );
}
