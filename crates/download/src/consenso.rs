//! Base colaborativa TUSS × SIGTAP: conversa com o serviço de votos e baixa do consenso.
//!
//! Enquanto os endereços abaixo estiverem vazios o recurso não existe: nada aparece para a
//! pessoa e nada é enviado. Sem o serviço, o resto do programa funciona igual.

use crate::http::Http;

/// Endereço do serviço de votos (`https://.../v1/votos`). Vazio até o serviço existir.
#[cfg(not(feature = "servico-local"))]
pub const ENDERECO_SERVICO: Option<&str> = None;
#[cfg(feature = "servico-local")]
pub const ENDERECO_SERVICO: Option<&str> = Some("http://127.0.0.1:8799/v1/votos");
/// Endereço do arquivo de consenso assinado. Vazio até a primeira publicação.
#[cfg(not(feature = "servico-local"))]
pub const ENDERECO_CONSENSO: Option<&str> = None;
#[cfg(feature = "servico-local")]
pub const ENDERECO_CONSENSO: Option<&str> = Some("http://127.0.0.1:8798/consenso.csv");

/// Resultado de um envio.
#[derive(Debug, PartialEq, Eq)]
pub enum Resposta {
    /// O serviço guardou os votos.
    Aceito,
    /// O serviço recusou e repetir não adianta (dados fora do padrão, prova ou data erradas).
    Recusado(String),
    /// Sem internet ou serviço ocupado: os votos continuam na fila para outra hora.
    Adiar(String),
}

/// Envia um lote. Não repete: a fila local é quem tenta de novo.
pub fn enviar(http: &Http, url: &str, corpo: &str) -> Resposta {
    match http.postar_json(url, corpo) {
        Ok(200) => Resposta::Aceito,
        Ok(429) => Resposta::Adiar("Muitos envios em pouco tempo; os votos seguem na fila.".into()),
        Ok(c) if c >= 500 => {
            Resposta::Adiar("O serviço está ocupado; os votos seguem na fila.".into())
        }
        Ok(403) => Resposta::Recusado(
            "O serviço não aceitou a identificação. Confira a data e a hora do computador.".into(),
        ),
        Ok(c) => Resposta::Recusado(format!("O serviço recusou o envio ({c}).")),
        Err(_) => Resposta::Adiar("Sem conexão com o serviço; os votos seguem na fila.".into()),
    }
}

/// Tamanho máximo do arquivo de consenso (só pares de códigos e contagens).
pub const LIMITE_CONSENSO: u64 = 8 * 1024 * 1024;

/// Baixa o arquivo de consenso. A assinatura é conferida por quem instala, não aqui.
pub fn baixar(
    http: &Http,
    url: &str,
    cancelar: &std::sync::atomic::AtomicBool,
) -> Result<Vec<u8>, String> {
    if !url.starts_with("https://") && !url.starts_with("http://127.0.0.1") {
        return Err("Endereço do consenso inválido.".into());
    }
    http.obter(url, cancelar, &mut |_| {}).map_err(|e| {
        format!("Não consegui baixar o consenso da comunidade ({e}). Tente de novo mais tarde.")
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[cfg(not(feature = "servico-local"))]
    #[test]
    fn sem_endereco_o_recurso_nao_existe() {
        assert!(ENDERECO_SERVICO.is_none());
        assert!(ENDERECO_CONSENSO.is_none());
    }
}
