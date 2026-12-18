//! Guarda das mensagens de erro do aplicativo (lado Rust): nenhuma mensagem que a pessoa pode ler
//! pode ser curta e genérica ("estado interno travado"); precisa dizer o que houve e, em regra, o que fazer.

use std::path::PathBuf;

/// Mensagens de uma palavra que são estado, não erro, e a tela já trata como tal.
const PERMITIDAS: &[&str] = &["cancelado"];
const MINIMO_DE_PALAVRAS: usize = 5;
const ABERTURAS: &[&str] = &[
    "Err(\"",
    "Err(format!(\"",
    "Err(String::from(\"",
    "map_err(|_| \"",
];

fn mensagens_de(fonte: &str) -> Vec<String> {
    // Só o código de produção: os testes podem usar texto qualquer.
    let producao = fonte.split("#[cfg(test)]\nmod ").next().unwrap_or(fonte);
    // `.map_err(|_|` costuma ter a mensagem na linha de baixo.
    let producao: String = producao
        .replace("|_|\n", "|_| ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let producao = producao.as_str();
    let mut achadas = Vec::new();
    for abertura in ABERTURAS {
        let mut resto = producao;
        while let Some(i) = resto.find(abertura) {
            let depois = &resto[i + abertura.len()..];
            let mut texto = String::new();
            let mut chars = depois.chars();
            while let Some(c) = chars.next() {
                match c {
                    '\\' => {
                        if let Some(n) = chars.next() {
                            texto.push(n);
                        }
                    }
                    '"' => break,
                    _ => texto.push(c),
                }
            }
            achadas.push(texto);
            resto = depois;
        }
    }
    achadas
}

#[test]
fn mensagens_de_erro_do_app_dizem_o_que_houve() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/src");
    let mut total = 0;
    let mut curtas = Vec::new();
    for entrada in std::fs::read_dir(&dir).expect("pasta crates/app/src") {
        let caminho = entrada.expect("entrada").path();
        if caminho.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let fonte = std::fs::read_to_string(&caminho).expect("ler fonte");
        for m in mensagens_de(&fonte) {
            total += 1;
            let palavras = m.split_whitespace().count();
            if palavras < MINIMO_DE_PALAVRAS && !PERMITIDAS.contains(&m.as_str()) {
                curtas.push(format!(
                    "{}: \"{m}\"",
                    caminho.file_name().unwrap().to_string_lossy()
                ));
            }
        }
    }
    assert!(
        total > 10,
        "a varredura deveria achar mais de mensagens, achou {total}"
    );
    assert!(
        curtas.is_empty(),
        "mensagens curtas demais (diga o que houve e o que fazer): {curtas:#?}"
    );
}
