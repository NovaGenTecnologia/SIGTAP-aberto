//! Download dos XSD do padrão TISS no portal da ANS (gov.br). Sem API: o programa lê a página
//! do padrão, acha o ZIP do Componente de Comunicação e baixa. O gov.br pode bloquear clientes
//! automáticos; nesse caso o erro orienta a baixar no navegador e importar o ZIP.

use crate::cortesia::{Cortesia, Evento};
use crate::http::{ErroHttp, Http};
use std::sync::atomic::AtomicBool;

/// Página-mãe do padrão TISS no portal da ANS: leva à página da versão vigente (conferido no Windows em
/// 29/12/2026: um único link, "Padrão TISS – Novembro/2026"). A tela deixa trocar o endereço.
pub const PAGINA_PADRAO: &str = "https://www.gov.br/ans/pt-br/assuntos/prestadores/padrao-para-troca-de-informacao-de-saude-suplementar-2013-tiss";

const MESES: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "marco",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

/// Página da versão mais nova do padrão, entre os links `.../padrao-tiss-<mês>-<ano>` da página-mãe.
pub fn pagina_da_versao(html: &str, base: &str) -> Option<String> {
    let origem = base
        .split_once("://")
        .and_then(|(e, r)| r.split('/').next().map(|h| format!("{e}://{h}")))
        .unwrap_or_default();
    let mut melhor: Option<(u32, String)> = None;
    for pedaco in html.split("href=").skip(1) {
        let Some(aspa) = pedaco.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            continue;
        };
        let Some(fim) = pedaco[1..].find(aspa) else {
            continue;
        };
        let url = pedaco[1..1 + fim].trim();
        let sem_consulta = url
            .split(['?', '#'])
            .next()
            .unwrap_or("")
            .trim_end_matches('/');
        let ultimo = sem_consulta.rsplit('/').next().unwrap_or("").to_lowercase();
        let Some(resto) = ultimo.strip_prefix("padrao-tiss-") else {
            continue;
        };
        let Some((mes, ano)) = resto.rsplit_once('-') else {
            continue;
        };
        let (Some(m), Ok(a)) = (MESES.iter().position(|n| *n == mes), ano.parse::<u32>()) else {
            continue;
        };
        let completa = if url.starts_with("http") {
            sem_consulta.to_string()
        } else if url.starts_with('/') {
            format!("{origem}{sem_consulta}")
        } else {
            continue;
        };
        let chave = a * 12 + m as u32;
        if melhor.as_ref().is_none_or(|(c, _)| chave > *c) {
            melhor = Some((chave, completa));
        }
    }
    melhor.map(|(_, u)| u)
}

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

const MANUAL: &str = " Alternativa: baixe o ZIP do Componente de Comunicação no navegador (portal da ANS) e use \"Importar ZIP ou pasta\".";

fn erro_http(e: ErroHttp) -> String {
    match e {
        ErroHttp::Status { codigo, .. } if codigo == 403 || codigo == 401 => {
            format!("O portal da ANS recusou o acesso automático (HTTP {codigo}).{MANUAL}")
        }
        outro => format!("{outro}.{MANUAL}"),
    }
}

fn escolher_zip(mut zips: Vec<String>) -> Option<String> {
    match zips.len() {
        0 => None,
        1 => Some(zips.remove(0)),
        _ => {
            // Mais de um (ex.: versões): o nome com a maior sequência numérica costuma ser o mais novo.
            zips.sort();
            zips.pop()
        }
    }
}

/// Endereço do ZIP do Componente de Comunicação. `endereco` pode ser o link direto do .zip, a página da
/// versão ou a página-mãe do padrão (que leva à versão mais nova).
pub fn zip_de_comunicacao(
    http: &Http,
    endereco: &str,
    cancelar: &AtomicBool,
    aviso: &mut dyn FnMut(Evento),
) -> Result<String, String> {
    let limpo = endereco.trim();
    if !limpo.starts_with("https://") {
        return Err(
            "Informe um endereço https:// da ANS (a página do padrão TISS ou o link do ZIP)."
                .into(),
        );
    }
    let sem_consulta = limpo.split(['?', '#']).next().unwrap_or("").to_lowercase();
    if sem_consulta.ends_with(".zip") {
        return Ok(limpo.to_string());
    }
    let pagina = http.obter(limpo, cancelar, aviso).map_err(erro_http)?;
    let html = String::from_utf8_lossy(&pagina);
    if let Some(z) = escolher_zip(zips_de_comunicacao(&html, limpo)) {
        return Ok(z);
    }
    // Sem ZIP na página: se for a página-mãe, segue para a página da versão mais nova.
    let Some(filha) = pagina_da_versao(&html, limpo) else {
        return Err(format!(
            "Não achei, nessa página, o ZIP do Componente de Comunicação.{MANUAL}"
        ));
    };
    let pagina = http.obter(&filha, cancelar, aviso).map_err(erro_http)?;
    escolher_zip(zips_de_comunicacao(
        &String::from_utf8_lossy(&pagina),
        &filha,
    ))
    .ok_or_else(|| {
        format!(
            "Não achei, na página da versão mais nova, o ZIP do Componente de Comunicação.{MANUAL}"
        )
    })
}

/// Baixa o ZIP dos XSD e devolve de qual endereço veio. `endereco` pode ser o link direto do .zip, a
/// página da versão ou a página-mãe do padrão.
pub fn baixar_zip(
    endereco: &str,
    cancelar: &AtomicBool,
    aviso: &mut dyn FnMut(Evento),
) -> Result<(String, Vec<u8>), String> {
    let http = Http::novo(Cortesia::default()).com_limite(LIMITE_ZIP);
    let alvo = zip_de_comunicacao(&http, endereco, cancelar, aviso)?;
    let bytes = http.obter(&alvo, cancelar, aviso).map_err(erro_http)?;
    Ok((alvo, bytes))
}

/// Há XSD mais novo no portal? `origem_instalada` é o endereço do ZIP que gerou a instalação (sem ele,
/// ou instalada à mão, não há como comparar: `None`). Devolve a competência nova (AAAAMM) quando maior.
pub fn versao_nova(
    origem_instalada: &str,
    cancelar: &AtomicBool,
) -> Result<Option<String>, String> {
    let Some(atual) = crate::tuss::competencia_do_zip(origem_instalada) else {
        return Ok(None);
    };
    let http = Http::novo(Cortesia::default()).com_limite(LIMITE_ZIP);
    let zip = zip_de_comunicacao(&http, PAGINA_PADRAO, cancelar, &mut |_| {})?;
    Ok(crate::tuss::competencia_do_zip(&zip).filter(|n| *n > atual))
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

    #[test]
    fn pagina_mae_leva_a_versao_mais_nova() {
        let html = r#"<a href="/ans/x/tiss/padrao-tiss-novembro-2026">Novembro/2026</a>
            <a href="https://www.gov.br/ans/x/tiss/padrao-tiss-janeiro-2025/">Janeiro/2025</a>
            <a href="/ans/x/tiss/padrao-tiss-dezembro-2025">Dezembro/2025</a>
            <a href="/ans/x/tiss/outra-pagina">x</a>"#;
        assert_eq!(
            pagina_da_versao(html, "https://www.gov.br/ans/x/tiss").as_deref(),
            Some("https://www.gov.br/ans/x/tiss/padrao-tiss-novembro-2026")
        );
        assert_eq!(
            pagina_da_versao("<a href=\"/a\">", "https://www.gov.br/x"),
            None
        );
    }

    #[test]
    fn instalacao_sem_origem_nao_compara() {
        let nao = AtomicBool::new(false);
        assert_eq!(versao_nova("", &nao), Ok(None));
        assert_eq!(versao_nova("importado de D:/x.zip", &nao), Ok(None));
    }
}
