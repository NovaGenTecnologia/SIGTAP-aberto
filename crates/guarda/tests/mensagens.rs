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

/// Textos fixos de `write!(f, "...")` nos `Display` dos erros dos crates de dados e de download.
/// Texto com `{…}` é moldura em volta de outra mensagem ("produção: {m}") e fica de fora; texto fixo precisa dizer o que houve.
const FIXAS_PERMITIDAS: &[&str] = &["download cancelado"];

fn textos_de_display(fonte: &str) -> Vec<String> {
    let producao = fonte.split("#[cfg(test)]\nmod ").next().unwrap_or(fonte);
    let compacto = producao.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut achados = Vec::new();
    let mut resto = compacto.as_str();
    while let Some(i) = resto
        .find("write!( f, \"")
        .or_else(|| resto.find("write!(f, \""))
    {
        let inicio = resto[i..].find('"').unwrap() + i + 1;
        let mut texto = String::new();
        let mut chars = resto[inicio..].chars();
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
        achados.push(texto);
        resto = &resto[inicio..];
    }
    achados
}

fn arquivos_rs(dir: &std::path::Path, saida: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("pasta").flatten() {
        let p = e.path();
        if p.is_dir() {
            arquivos_rs(&p, saida);
        } else if p.extension().is_some_and(|x| x == "rs") {
            saida.push(p);
        }
    }
}

#[test]
fn mensagens_fixas_dos_erros_dos_crates_dizem_o_que_houve() {
    let crates = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut arquivos = Vec::new();
    for nome in [
        "download", "packs", "sources", "query", "core", "unidade", "tiss", "tuss", "validate",
    ] {
        arquivos_rs(&crates.join(nome).join("src"), &mut arquivos);
    }
    let mut total = 0;
    let mut curtas = Vec::new();
    for caminho in arquivos {
        let fonte = std::fs::read_to_string(&caminho).expect("ler fonte");
        for t in textos_de_display(&fonte) {
            total += 1;
            if t.contains('{') || FIXAS_PERMITIDAS.contains(&t.as_str()) {
                continue;
            }
            if t.split_whitespace().count() < 4 {
                curtas.push(format!(
                    "{}: \"{t}\"",
                    caminho.file_name().unwrap().to_string_lossy()
                ));
            }
        }
    }
    assert!(
        total > 30,
        "a varredura deveria achar dezenas de textos, achou {total}"
    );
    assert!(
        curtas.is_empty(),
        "mensagens fixas curtas demais: {curtas:#?}"
    );
}
