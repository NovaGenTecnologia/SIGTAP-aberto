//! Download dos XSD do padrão TISS no portal da ANS (gov.br). Sem API: o programa lê a página
//! do padrão, acha o ZIP do Componente de Comunicação e baixa. O gov.br pode bloquear clientes
//! automáticos; nesse caso o erro orienta a baixar no navegador e importar o ZIP.

use crate::cortesia::{Cortesia, Evento};
use crate::http::{ErroHttp, Http};
use std::sync::atomic::AtomicBool;

/// Página do padrão TISS vigente (nov/2026). Muda a cada publicação; a tela deixa trocar.
pub const PAGINA_PADRAO: &str = "https://www.gov.br/ans/pt-br/assuntos/prestadores/padrao-para-troca-de-informacao-de-saude-suplementar-2013-tiss/padrao-tiss-novembro-2026";

fn sem_acento(t: &str) -> String {
    t.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Links `.zip` da página cujo nome fala de comunicação (o componente com os XSD).
pub fn zips_de_comunicacao(html: &str, base: &str) -> Vec<String> {
    let origem = base
        .split_once("://")
        .and_then(|(e, r)| r.split('/').next().map(|h| format!("{e}://{h}")))
        .unwrap_or_default();
    let mut achados: Vec<String> = Vec::new();
    for pedaco in html.split("href=").skip(1) {
        let Some(aspa) = pedaco.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            continue;
        };
        let Some(fim) = pedaco[1..].find(aspa) else {
            continue;
        };
        let url = pedaco[1..1 + fim].trim();
        let baixo = sem_acento(&url.to_lowercase());
        let sem_consulta = baixo.split(['?', '#']).next().unwrap_or("");
        if !sem_consulta.ends_with(".zip") || !sem_consulta.contains("comunica") {
            continue;
        }
        let completa = if url.starts_with("http") {
            url.to_string()
        } else if url.starts_with('/') {
            format!("{origem}{url}")
        } else {
            continue;
        };
        if !achados.contains(&completa) {
            achados.push(completa);
        }
    }
    achados
}

/// Maior ZIP aceito (o componente de comunicação tem ~100 KB; folga para versões futuras).
const LIMITE_ZIP: u64 = 64 * 1024 * 1024;

/// Baixa o ZIP dos XSD. `endereco` pode ser o link direto do .zip ou a página do padrão.
pub fn baixar_zip(
    endereco: &str,
    cancelar: &AtomicBool,
    aviso: &mut dyn FnMut(Evento),
) -> Result<Vec<u8>, String> {
    let http = Http::novo(Cortesia::default()).com_limite(LIMITE_ZIP);
    let manual = " Alternativa: baixe o ZIP do Componente de Comunicação no navegador (portal da ANS) e use \"Importar ZIP ou pasta\".";
    let erro = |e: ErroHttp| match e {
        ErroHttp::Status { codigo, .. } if codigo == 403 || codigo == 401 => {
            format!("O portal da ANS recusou o acesso automático (HTTP {codigo}).{manual}")
        }
        outro => format!("{outro}.{manual}"),
    };
    let limpo = endereco.trim();
    if !limpo.starts_with("https://") {
        return Err(
            "Informe um endereço https:// da ANS (a página do padrão TISS ou o link do ZIP)."
                .into(),
        );
    }
    let sem_consulta = limpo.split(['?', '#']).next().unwrap_or("").to_lowercase();
    let alvo = if sem_consulta.ends_with(".zip") {
        limpo.to_string()
    } else {
        let pagina = http.obter(limpo, cancelar, aviso).map_err(erro)?;
        let html = String::from_utf8_lossy(&pagina);
        let mut zips = zips_de_comunicacao(&html, limpo);
        match zips.len() {
            0 => {
                return Err(format!(
                    "Não achei, nessa página, o ZIP do Componente de Comunicação.{manual}"
                ));
            }
            1 => zips.remove(0),
            _ => {
                // Mais de um (ex.: versões): o nome com a maior sequência numérica costuma ser o mais novo.
                zips.sort();
                zips.pop().unwrap_or_default()
            }
        }
    };
    http.obter(&alvo, cancelar, aviso).map_err(erro)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acha_zip_de_comunicacao_com_link_relativo_e_acento() {
        let html = r#"<a href="/ans/x/Componente_de_Comunicação_202511.zip">c</a>
            <a href='https://www.gov.br/a/organizacional_202609.zip'>o</a>
            <a href="/ans/x/componente_comunicacao_202511.zip?download=1">dup</a>"#;
        let z = zips_de_comunicacao(html, "https://www.gov.br/ans/pg");
        assert_eq!(z.len(), 2);
        assert!(z[0].starts_with("https://www.gov.br/ans/x/Componente_de_Comunica"));
    }

    #[test]
    fn endereco_sem_https_e_recusado() {
        let nao = AtomicBool::new(false);
        let e = baixar_zip("http://x/a.zip", &nao, &mut |_| {}).unwrap_err();
        assert!(e.contains("https://"));
    }
}
