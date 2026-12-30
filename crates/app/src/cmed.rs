//! Lista de preços de medicamentos da CMED/Anvisa dentro do programa.
//!
//! O banco `cmed.db` fica em `dados\`; o arquivo bruto não é guardado. São preços máximos
//! regulados (PF e PMVG), não o valor pago pelo SUS.

use crate::servico::Pastas;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

fn banco(p: &Pastas) -> PathBuf {
    p.dados.join("cmed.db")
}

fn http() -> sa_download::http::Http {
    sa_download::http::Http::novo(sa_download::cortesia::Cortesia::default())
}

/// Situação da lista guardada: `{ instalada, apresentacoes, obtido_em, modificado_em, erro }`.
pub fn estado(p: &Pastas) -> Value {
    let arq = banco(p);
    if !arq.exists() {
        return json!({ "instalada": false });
    }
    let lido = sa_cmed::Banco::abrir(&arq).and_then(|b| Ok((b.total()?, b.origem()?)));
    match lido {
        Ok((n, o)) if n > 0 => json!({
            "instalada": true,
            "apresentacoes": n,
            "obtido_em": o.obtido_em,
            "modificado_em": o.modificado_em,
        }),
        Ok(_) => json!({ "instalada": false }),
        Err(e) => {
            json!({ "instalada": false, "erro": format!("Não consegui ler a lista da CMED ({e}). Baixe de novo.") })
        }
    }
}

/// Há lista mais nova no servidor? Só avisa: não baixa. Sem lista instalada, ou instalada sem a data
/// do servidor, não há com o que comparar e devolve `{}`.
pub fn verificar(p: &Pastas) -> Value {
    let Some(atual) = (match sa_cmed::Banco::abrir(&banco(p)).and_then(|b| b.origem()) {
        Ok(o) if !o.modificado_em.is_empty() => Some(o.modificado_em),
        _ => None,
    }) else {
        return json!({});
    };
    match sa_download::cmed::modificado_no_servidor(&http(), sa_cmed::URL_GOV) {
        Ok(Some(nova)) if nova != atual => json!({ "nova": nova, "atual": atual }),
        Ok(_) => json!({}),
        Err(e) => json!({ "erro": e.to_string() }),
    }
}

/// Baixa a lista da Anvisa, confere o leiaute e grava o banco (troca tudo numa transação).
pub fn baixar(p: &Pastas) -> Result<Value, String> {
    std::fs::create_dir_all(&p.dados)
        .map_err(|e| format!("Não consegui criar a pasta de dados ({e})."))?;
    let b = sa_download::cmed::baixar(
        &http(),
        sa_cmed::URL_GOV,
        &AtomicBool::new(false),
        &mut |_| {},
    )
    .map_err(|e| format!("Não consegui baixar a lista da CMED ({e}). Tente de novo mais tarde."))?;
    let itens = sa_cmed::ler(&b.bytes)
        .map_err(|e| format!("A lista baixada não tem o formato esperado ({e})."))?;
    let mut banco = sa_cmed::Banco::abrir(&banco(p))?;
    banco.gravar(
        &itens,
        &sa_cmed::Origem {
            url: sa_cmed::URL_GOV.into(),
            obtido_em: sa_core::tempo::agora_iso_utc(),
            sha256: b.sha256,
            modificado_em: b.modificado_em,
        },
    )?;
    Ok(estado(p))
}
