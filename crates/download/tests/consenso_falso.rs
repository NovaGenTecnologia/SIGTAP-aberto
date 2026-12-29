//! Envio de votos contra um servidor falso local: aceito, ocupado, recusado e sem conexão.

use sa_download::consenso::{Resposta, enviar};
use sa_download::cortesia::Cortesia;
use sa_download::http::Http;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Visto = (String, String, String);

fn servidor(codigos: Vec<u16>) -> (String, Arc<Mutex<Vec<Visto>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = l.local_addr().unwrap().port();
    let vistos = Arc::new(Mutex::new(Vec::new()));
    let v2 = vistos.clone();
    std::thread::spawn(move || {
        for (i, s) in l.incoming().enumerate() {
            let Ok(mut s) = s else { break };
            let mut r = BufReader::new(s.try_clone().unwrap());
            let mut linha = String::new();
            r.read_line(&mut linha).unwrap();
            let (mut tam, mut tipo) = (0usize, String::new());
            loop {
                let mut h = String::new();
                r.read_line(&mut h).unwrap();
                if h == "\r\n" || h.is_empty() {
                    break;
                }
                let m = h.to_ascii_lowercase();
                if let Some(x) = m.strip_prefix("content-length:") {
                    tam = x.trim().parse().unwrap();
                }
                if let Some(x) = m.strip_prefix("content-type:") {
                    tipo = x.trim().to_string();
                }
            }
            let mut corpo = vec![0u8; tam];
            r.read_exact(&mut corpo).unwrap();
            v2.lock().unwrap().push((
                linha.trim().to_string(),
                tipo,
                String::from_utf8(corpo).unwrap(),
            ));
            let c = codigos.get(i).copied().unwrap_or(500);
            let _ = write!(
                s,
                "HTTP/1.1 {c} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
        }
    });
    (format!("http://127.0.0.1:{porta}/v1/votos"), vistos)
}

fn http() -> Http {
    Http::novo(Cortesia {
        pausa_entre_arquivos: Duration::from_millis(10),
        tentativas: 1,
        espera_inicial: Duration::from_millis(10),
        tempo_limite: Duration::from_secs(5),
        porta: 0,
    })
}

#[test]
fn respostas_do_servico_viram_aceito_recusado_ou_adiar() {
    let (url, vistos) = servidor(vec![200, 429, 503, 400, 403]);
    let h = http();
    let corpo = "{\"v\":1}";
    assert_eq!(enviar(&h, &url, corpo), Resposta::Aceito);
    assert!(matches!(enviar(&h, &url, corpo), Resposta::Adiar(_)));
    assert!(matches!(enviar(&h, &url, corpo), Resposta::Adiar(_)));
    assert!(matches!(enviar(&h, &url, corpo), Resposta::Recusado(_)));
    assert!(matches!(enviar(&h, &url, corpo), Resposta::Recusado(_)));
    let v = vistos.lock().unwrap();
    assert_eq!(v.len(), 5, "uma tentativa por chamada, sem repetir sozinho");
    assert!(v[0].0.starts_with("POST /v1/votos"));
    assert!(v[0].1.starts_with("application/json"));
    assert_eq!(v[0].2, corpo);
}

#[test]
fn sem_conexao_adia_sem_perder_nada() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = l.local_addr().unwrap().port();
    drop(l);
    let r = enviar(&http(), &format!("http://127.0.0.1:{porta}/v1/votos"), "{}");
    assert!(matches!(r, Resposta::Adiar(_)));
}
