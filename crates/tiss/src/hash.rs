//! Hash do epílogo: MD5 da concatenação, na ordem do documento, do conteúdo de texto das
//! tags da mensagem (sem as tags, sem atributos e sem o próprio epílogo), em ISO-8859-1,
//! escrito em hexadecimal. Regra não confirmada: vem do padrão e do resumo do projeto, ainda
//! sem arquivo real aceito/recusado pela operadora (ver docs/fases/fase-6-tiss.md).

use crate::regras::regra;
use md5::{Digest, Md5};
use roxmltree::{Document, Node};
use sa_validate::Achado;

pub const NS_TISS: &str = "http://www.ans.gov.br/padroes/tiss/schemas";

#[derive(Debug, PartialEq, Eq)]
pub enum HashTiss {
    Calculado(String),
    /// Há caractere fora de ISO-8859-1.
    CaractereInvalido,
}

fn no_epilogo(n: Node) -> bool {
    n.ancestors()
        .any(|a| a.is_element() && a.tag_name().name() == "epilogo")
}

/// Texto de todas as folhas (elementos sem elemento filho) fora do epílogo, na ordem.
fn concatenado(doc: &Document) -> String {
    let mut s = String::new();
    for n in doc.root_element().descendants() {
        if !n.is_element() || no_epilogo(n) || n.children().any(|c| c.is_element()) {
            continue;
        }
        for t in n.children().filter(|c| c.is_text()) {
            s.push_str(t.text().unwrap_or(""));
        }
    }
    s
}

pub fn calcular_hash(doc: &Document) -> HashTiss {
    let mut bytes = Vec::new();
    for c in concatenado(doc).chars() {
        match u8::try_from(u32::from(c)) {
            Ok(b) => bytes.push(b),
            Err(_) => return HashTiss::CaractereInvalido,
        }
    }
    let d = Md5::digest(&bytes);
    HashTiss::Calculado(d.iter().map(|b| format!("{b:02x}")).collect())
}

/// Conteúdo de `epilogo/hash`, sem espaços nas pontas.
pub fn hash_informado(doc: &Document) -> Option<String> {
    let epi = doc
        .root_element()
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "epilogo")?;
    let h = epi
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "hash")?;
    Some(h.text().unwrap_or("").trim().to_string())
}

/// Versão do padrão informada em `cabecalho/Padrao`... (tag `Padrao` no cabeçalho).
pub fn versao_padrao(doc: &Document) -> Option<String> {
    doc.root_element()
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "Padrao")
        .and_then(|n| n.text())
        .map(|s| s.trim().to_string())
}

pub fn conferir(doc: &Document) -> Vec<Achado> {
    let mut out = Vec::new();
    let informado = hash_informado(doc);
    let Some(inf) = informado.filter(|h| !h.is_empty()) else {
        let mut a = Achado::novo(regra("TIS-002"));
        a.ocorrencias = 1;
        out.push(a);
        return out;
    };
    match calcular_hash(doc) {
        HashTiss::CaractereInvalido => {
            let mut a = Achado::novo(regra("TIS-005"));
            a.ocorrencias = 1;
            out.push(a);
        }
        HashTiss::Calculado(esp) => {
            if !esp.eq_ignore_ascii_case(&inf) {
                let mut a = Achado::novo(regra("TIS-003"));
                a.ocorrencias = 1;
                a.detalhe = Some(format!("hash informado {inf}; hash calculado {esp}"));
                out.push(a);
            }
        }
    }
    out
}
