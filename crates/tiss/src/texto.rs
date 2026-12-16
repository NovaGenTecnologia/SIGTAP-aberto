//! Leitura dos bytes do arquivo: o padrão TISS manda ISO-8859-1; aceitamos também UTF-8
//! (com advertência, porque o hash é definido sobre ISO-8859-1).

use crate::regras::regra;
use sa_validate::Achado;

pub struct Texto {
    pub conteudo: String,
    /// Codificação declarada no prólogo, em minúsculas, se houver.
    pub declarada: Option<String>,
}

fn eh_latin1(d: &str) -> bool {
    matches!(d, "iso-8859-1" | "iso8859-1" | "latin1" | "latin-1")
}

fn eh_utf8(d: &str) -> bool {
    matches!(d, "utf-8" | "utf8")
}

impl Texto {
    /// TIS-004 quando a codificação não é a ISO-8859-1 do padrão.
    pub fn achado_codificacao(&self) -> Option<Achado> {
        let decl = self.declarada.as_deref();
        if decl.is_some_and(eh_latin1) {
            return None;
        }
        let mut a = Achado::novo(regra("TIS-004"));
        a.ocorrencias = 1;
        a.detalhe = Some(match decl {
            None => "o prólogo <?xml ...?> não declara a codificação".to_string(),
            Some(d) => format!("codificação declarada: {d}"),
        });
        Some(a)
    }
}

fn declarada(bytes: &[u8]) -> Option<String> {
    let cab: String = bytes[..bytes.len().min(200)]
        .iter()
        .map(|b| (*b as char).to_ascii_lowercase())
        .collect();
    if !cab.trim_start().starts_with("<?xml") {
        return None;
    }
    let fim_prologo = cab.find("?>")?;
    let prologo = &cab[..fim_prologo];
    let resto = &prologo[prologo.find("encoding")? + 8..];
    let aspas = resto.find(['"', '\''])?;
    let q = resto[aspas..].chars().next()?;
    let resto = &resto[aspas + 1..];
    Some(resto[..resto.find(q)?].trim().to_string())
}

pub fn decodificar(bytes: &[u8]) -> Result<Texto, String> {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    if bytes.is_empty() {
        return Err("o arquivo está vazio".into());
    }
    let declarada = declarada(bytes);
    let conteudo = match declarada.as_deref() {
        // Sem declaração, o XML é UTF-8 por definição; se não for, tenta ISO-8859-1.
        Some(d) if eh_utf8(d) => std::str::from_utf8(bytes)
            .map_err(|_| "o prólogo declara UTF-8, mas há bytes que não são UTF-8 válido")?
            .to_string(),
        None => match std::str::from_utf8(bytes) {
            Ok(s) => s.to_string(),
            Err(_) => bytes.iter().map(|b| *b as char).collect(),
        },
        // ISO-8859-1: cada byte é um ponto de código.
        Some(_) => bytes.iter().map(|b| *b as char).collect(),
    };
    Ok(Texto {
        conteudo,
        declarada,
    })
}
