//! Participação na base colaborativa TUSS × SIGTAP: consentimento, fila local e envio.
//!
//! Tudo desligado por padrão. Enquanto não houver endereço do serviço (`ENDERECO_SERVICO`),
//! o recurso não existe: a tela não mostra nada e nenhum envio é possível.

use crate::servico::Pastas;
use crate::tuss::{self, Gestor};
use sa_download::consenso::{self, Resposta};
use sa_download::cortesia::Cortesia;
use sa_download::http::Http;
use sa_tuss::envio;
use sa_tuss::votos::VotoArquivo;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::Path;

const LIGADO: &str = "participar.txt";
const ENVIADOS: &str = "votos-enviados.csv";
const REGISTRADA: &str = "chave-registrada.txt";

fn ligado(dir: &Path) -> bool {
    dir.join(LIGADO).exists()
}

fn enviados(dir: &Path) -> BTreeSet<envio::Enviado> {
    envio::ler_enviados(&std::fs::read_to_string(dir.join(ENVIADOS)).unwrap_or_default())
}

/// Votos atuais da pessoa que o serviço ainda não aceitou.
fn fila_atual(p: &Pastas, g: &Gestor) -> Result<Vec<VotoArquivo>, String> {
    let atuais = sa_tuss::votos::ler_votos(&tuss::texto(p, g, "votos")?)?;
    Ok(envio::pendentes(&atuais, &enviados(&tuss::pasta(p))).concat())
}

/// Baixa o consenso assinado publicado pelo projeto e instala se a assinatura e a série conferirem.
pub fn baixar_consenso(p: &Pastas, g: &Gestor) -> Result<Value, String> {
    let url = consenso::ENDERECO_CONSENSO
        .ok_or_else(|| "O consenso da comunidade ainda não foi publicado.".to_string())?;
    baixar_consenso_de(p, g, url)
}

pub(crate) fn baixar_consenso_de(p: &Pastas, g: &Gestor, url: &str) -> Result<Value, String> {
    let http = Http::novo(Cortesia::default()).com_limite(consenso::LIMITE_CONSENSO);
    let parar = std::sync::atomic::AtomicBool::new(false);
    let bytes = consenso::baixar(&http, url, &parar)?;
    tuss::importar_consenso(p, g, &bytes)
}

/// Há consenso mais novo publicado? Só avisa: quem baixa e instala é `baixar_consenso`.
pub fn verificar_consenso(p: &Pastas) -> Value {
    match consenso::ENDERECO_CONSENSO {
        Some(url) => verificar_consenso_de(p, url),
        None => json!({}),
    }
}

pub(crate) fn verificar_consenso_de(p: &Pastas, url: &str) -> Value {
    let http = Http::novo(Cortesia::default()).com_limite(consenso::LIMITE_CONSENSO);
    let parar = std::sync::atomic::AtomicBool::new(false);
    let bytes = match consenso::baixar(&http, url, &parar) {
        Ok(b) => b,
        Err(e) => return json!({ "erro": e }),
    };
    // Primeira linha: sigtap-aberto-consenso;1;<chave>;<série>;<assinatura>. A assinatura só é conferida ao instalar.
    let nova = String::from_utf8_lossy(&bytes)
        .lines()
        .next()
        .and_then(|l| l.split(';').nth(3).map(str::to_string))
        .and_then(|s| s.parse::<u64>().ok());
    let atual = std::fs::read_to_string(tuss::pasta(p).join("consenso.serie"))
        .ok()
        .and_then(|t| t.trim().parse::<u64>().ok());
    match nova {
        Some(n) if n > atual.unwrap_or(0) => {
            json!({ "nova": n.to_string(), "atual": atual.map(|a| a.to_string()) })
        }
        _ => json!({}),
    }
}

pub fn estado(p: &Pastas, g: &Gestor) -> Value {
    let dir = tuss::pasta(p);
    let disponivel = consenso::ENDERECO_SERVICO.is_some();
    json!({
        "consenso_publicado": consenso::ENDERECO_CONSENSO.is_some(),
        "disponivel": disponivel,
        "ligado": disponivel && ligado(&dir),
        "pendentes": if disponivel { fila_atual(p, g).map(|f| f.len()).unwrap_or(0) } else { 0 },
    })
}

pub fn ligar(p: &Pastas, ligar: bool) -> Result<Value, String> {
    if consenso::ENDERECO_SERVICO.is_none() {
        return Err("A base colaborativa ainda não está disponível.".into());
    }
    let dir = tuss::pasta(p);
    if ligar {
        std::fs::create_dir_all(&dir).map_err(|e| format!("Não consegui criar a pasta ({e})."))?;
        tuss::gravar(&dir.join(LIGADO), "sim\n")?;
    } else if dir.join(LIGADO).exists() {
        std::fs::remove_file(dir.join(LIGADO)).map_err(|e| {
            format!("Não consegui desligar ({e}). Feche outros programas e tente de novo.")
        })?;
    }
    Ok(json!({ "ligado": ligar }))
}

/// O que seria enviado agora, exatamente: o identificador anônimo e cada voto.
pub fn fila(p: &Pastas, g: &Gestor) -> Result<Value, String> {
    let chave = sa_tuss::votos::id_publico(&tuss::chave_anonima(&tuss::pasta(p))?);
    let votos: Vec<Value> = fila_atual(p, g)?
        .iter()
        .map(|v| json!({ "tuss": v.tuss, "sigtap": v.sigtap, "certo": v.a_favor }))
        .collect();
    Ok(json!({ "chave": chave, "votos": votos }))
}

pub fn enviar(p: &Pastas, g: &Gestor) -> Result<Value, String> {
    let url = consenso::ENDERECO_SERVICO
        .ok_or_else(|| "A base colaborativa ainda não está disponível.".to_string())?;
    enviar_com(p, g, url, envio::BITS_PROVA)
}

pub(crate) fn enviar_com(p: &Pastas, g: &Gestor, url: &str, bits: u32) -> Result<Value, String> {
    let dir = tuss::pasta(p);
    if !ligado(&dir) {
        return Err("A participação está desligada. Ligue em Dados, aba TUSS.".into());
    }
    let chave = tuss::chave_anonima(&dir)?;
    let atuais = sa_tuss::votos::ler_votos(&tuss::texto(p, g, "votos")?)?;
    let mut feitos = enviados(&dir);
    let lotes = envio::pendentes(&atuais, &feitos);
    let http = Http::novo(Cortesia::default());
    let (mut aceitos, mut aviso) = (0usize, None);
    for lote in &lotes {
        let prova = if dir.join(REGISTRADA).exists() {
            None
        } else {
            Some(envio::minerar(&chave, &sa_tuss::hoje(), bits)?)
        };
        let corpo = envio::corpo(&chave, prova.as_deref(), lote)?;
        match consenso::enviar(&http, url, &corpo) {
            Resposta::Aceito => {
                envio::marcar_enviados(&mut feitos, lote);
                tuss::gravar(&dir.join(ENVIADOS), &envio::texto_enviados(&feitos))?;
                tuss::gravar(&dir.join(REGISTRADA), "sim\n")?;
                aceitos += lote.len();
            }
            Resposta::Adiar(m) | Resposta::Recusado(m) => {
                aviso = Some(m);
                break;
            }
        }
    }
    let restantes = envio::pendentes(&atuais, &feitos).concat().len();
    Ok(json!({ "enviados": aceitos, "restantes": restantes, "aviso": aviso }))
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    fn tmp(n: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("sa-colab-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    pub(crate) fn servidor(codigos: Vec<u16>) -> (String, Arc<Mutex<Vec<String>>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = l.local_addr().unwrap().port();
        let corpos = Arc::new(Mutex::new(Vec::new()));
        let c2 = corpos.clone();
        std::thread::spawn(move || {
            for (i, s) in l.incoming().enumerate() {
                let Ok(mut s) = s else { break };
                let mut r = BufReader::new(s.try_clone().unwrap());
                let mut l0 = String::new();
                r.read_line(&mut l0).unwrap();
                let mut tam = 0usize;
                loop {
                    let mut h = String::new();
                    r.read_line(&mut h).unwrap();
                    if h == "\r\n" || h.is_empty() {
                        break;
                    }
                    if let Some(x) = h.to_ascii_lowercase().strip_prefix("content-length:") {
                        tam = x.trim().parse().unwrap();
                    }
                }
                let mut b = vec![0u8; tam];
                r.read_exact(&mut b).unwrap();
                c2.lock().unwrap().push(String::from_utf8(b).unwrap());
                let c = codigos.get(i).copied().unwrap_or(500);
                let _ = write!(
                    s,
                    "HTTP/1.1 {c} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
            }
        });
        (format!("http://127.0.0.1:{porta}/v1/votos"), corpos)
    }

    #[test]
    fn recurso_nao_existe_sem_endereco() {
        let d = tmp("sem");
        let p = Pastas { dados: d.clone() };
        let g = Gestor::default();
        let e = estado(&p, &g);
        assert_eq!(e["disponivel"], json!(false));
        assert_eq!(e["ligado"], json!(false));
        assert!(ligar(&p, true).is_err());
        assert!(enviar(&p, &g).is_err());
        assert!(!d.join("tuss/participar.txt").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn desligado_nao_envia_e_fila_mostra_o_que_iria() {
        let d = tmp("deslig");
        let p = Pastas { dados: d.clone() };
        let g = Gestor::default();
        let (url, corpos) = servidor(vec![200]);
        assert!(enviar_com(&p, &g, &url, 4).is_err());
        assert!(corpos.lock().unwrap().is_empty());
        let f = fila(&p, &g).unwrap();
        assert_eq!(f["votos"], json!([]));
        assert_eq!(f["chave"].as_str().unwrap().len(), 32);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn consenso_sem_assinatura_valida_nao_instala() {
        let d = tmp("consenso");
        let p = Pastas { dados: d.clone() };
        let g = Gestor::default();
        let (url, _) = servidor(vec![200]);
        assert!(baixar_consenso_de(&p, &g, &url).is_err());
        assert!(!d.join("tuss/consenso.csv").exists());
        assert!(baixar_consenso(&p, &g).is_err(), "sem endereço publicado");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn verificar_so_avisa_quando_a_serie_publicada_e_maior() {
        let d = tmp("verif");
        let p = Pastas { dados: d.clone() };
        assert_eq!(verificar_consenso(&p), json!({}), "sem endereço publicado");
        // servidor devolve corpo vazio: sem série, sem aviso
        let (url, _) = servidor(vec![200]);
        assert_eq!(verificar_consenso_de(&p, &url), json!({}));
        let _ = std::fs::remove_dir_all(&d);
    }
}
