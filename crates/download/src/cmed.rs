//! Download da lista de preços de medicamentos da CMED (Anvisa, dados abertos).
//!
//! Um arquivo CSV de ~18 MB, num pedido só, com a cortesia padrão. A leitura e o banco ficam
//! no crate `sa-cmed`; aqui só se obtém o arquivo e se calcula a assinatura dele.

use crate::cortesia::Evento;
use crate::http::{ErroHttp, Http};
use sha2::{Digest, Sha256};
use std::sync::atomic::AtomicBool;

/// Arquivo baixado e a sua assinatura SHA-256 (hexadecimal).
pub struct Baixado {
    pub bytes: Vec<u8>,
    pub sha256: String,
}

/// Baixa a lista de `url` (use `sa_cmed::URL_GOV`).
pub fn baixar(
    http: &Http,
    url: &str,
    cancelar: &AtomicBool,
    aviso: &mut dyn FnMut(Evento),
) -> Result<Baixado, ErroHttp> {
    aviso(Evento::Iniciando {
        arquivo: "lista da CMED".into(),
        total: 0,
        retomando_de: 0,
    });
    let bytes = http.obter(url, cancelar, aviso)?;
    aviso(Evento::Concluido {
        arquivo: "lista da CMED".into(),
    });
    let sha256 = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok(Baixado { bytes, sha256 })
}
