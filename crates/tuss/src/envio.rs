//! Envio dos votos ao serviço da base colaborativa (só com consentimento).
//!
//! Aqui fica o que não depende de rede: prova de trabalho, corpo do envio e o que ainda falta
//! enviar. A fila é a diferença entre os votos atuais da pessoa (`votos::exportar`) e o que já
//! foi aceito pelo serviço; sem internet nada se perde e o envio recomeça de onde parou.

use crate::votos::{VotoArquivo, chave_valida};
use crate::{data_valida, so_digitos};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

/// Bits zero exigidos na prova de trabalho da primeira vez de uma chave.
pub const BITS_PROVA: u32 = 20;
/// Votos por envio (o serviço aceita até 50).
pub const LOTE: usize = 50;

/// Voto já aceito pelo serviço: (TUSS, SIGTAP, a favor).
pub type Enviado = (String, String, bool);

fn zeros_a_esquerda(h: &[u8], bits: u32) -> bool {
    let (inteiros, resto) = ((bits / 8) as usize, bits % 8);
    h[..inteiros].iter().all(|b| *b == 0) && (resto == 0 || h[inteiros] >> (8 - resto) == 0)
}

/// Prova de trabalho: `sha256("<chave>:<dia>:<nonce>")` com `bits` bits zero à esquerda.
pub fn minerar(chave: &str, dia: &str, bits: u32) -> Result<String, String> {
    if !chave_valida(chave) || !data_valida(dia) || bits > 32 {
        return Err("Chave ou dia inválido.".into());
    }
    let prefixo = format!("{chave}:{dia}:");
    for i in 0u64.. {
        let nonce = base36(i);
        let mut h = Sha256::new();
        h.update(prefixo.as_bytes());
        h.update(nonce.as_bytes());
        if zeros_a_esquerda(&h.finalize(), bits) {
            return Ok(nonce);
        }
    }
    unreachable!()
}

fn base36(mut n: u64) -> String {
    const D: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 {
        return "0".into();
    }
    let mut v = Vec::new();
    while n > 0 {
        v.push(D[(n % 36) as usize]);
        n /= 36;
    }
    v.reverse();
    String::from_utf8(v).unwrap_or_default()
}

/// Corpo JSON do envio. Só dígitos e hexadecimais entram no texto, então não há o que escapar.
pub fn corpo(chave: &str, prova: Option<&str>, votos: &[VotoArquivo]) -> Result<String, String> {
    if !chave_valida(chave) {
        return Err("Chave anônima inválida.".into());
    }
    if votos.is_empty() || votos.len() > LOTE {
        return Err(format!("Cada envio leva de 1 a {LOTE} votos."));
    }
    if let Some(p) = prova
        && (p.is_empty()
            || p.len() > 16
            || !p
                .bytes()
                .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase()))
    {
        return Err("Prova inválida.".into());
    }
    let mut s = format!("{{\"v\":1,\"chave\":\"{chave}\"");
    if let Some(p) = prova {
        s.push_str(&format!(",\"pow\":\"{p}\""));
    }
    s.push_str(",\"votos\":[");
    for (i, v) in votos.iter().enumerate() {
        if !so_digitos(&v.tuss, 8) || !so_digitos(&v.sigtap, 10) {
            return Err("Código fora do padrão.".into());
        }
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"t\":\"{}\",\"s\":\"{}\",\"v\":{}}}",
            v.tuss,
            v.sigtap,
            if v.a_favor { 1 } else { -1 }
        ));
    }
    s.push_str("]}");
    Ok(s)
}

/// Votos atuais que o serviço ainda não aceitou (ou cujo sentido mudou), em lotes.
pub fn pendentes(atuais: &[VotoArquivo], enviados: &BTreeSet<Enviado>) -> Vec<Vec<VotoArquivo>> {
    let falta: Vec<VotoArquivo> = atuais
        .iter()
        .filter(|v| !enviados.contains(&(v.tuss.clone(), v.sigtap.clone(), v.a_favor)))
        .cloned()
        .collect();
    falta.chunks(LOTE).map(<[_]>::to_vec).collect()
}

/// Registra um lote aceito. O voto novo de um par substitui o antigo (o serviço faz o mesmo).
pub fn marcar_enviados(enviados: &mut BTreeSet<Enviado>, lote: &[VotoArquivo]) {
    for v in lote {
        enviados.remove(&(v.tuss.clone(), v.sigtap.clone(), !v.a_favor));
        enviados.insert((v.tuss.clone(), v.sigtap.clone(), v.a_favor));
    }
}

pub fn texto_enviados(e: &BTreeSet<Enviado>) -> String {
    e.iter()
        .map(|(t, s, f)| format!("{t};{s};{}\n", if *f { "+1" } else { "-1" }))
        .collect()
}

/// Lê o registro; linha fora do padrão é ignorada (o pior caso é reenviar um voto, que é inofensivo).
pub fn ler_enviados(texto: &str) -> BTreeSet<Enviado> {
    texto
        .lines()
        .filter_map(|l| {
            let c: Vec<&str> = l.trim_end_matches('\r').split(';').collect();
            let [t, s, v] = c.as_slice() else { return None };
            if !so_digitos(t, 8) || !so_digitos(s, 10) {
                return None;
            }
            match *v {
                "+1" => Some(((*t).into(), (*s).into(), true)),
                "-1" => Some(((*t).into(), (*s).into(), false)),
                _ => None,
            }
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    const CH: &str = "0123456789abcdef0123456789abcdef";

    fn voto(t: &str, s: &str, f: bool) -> VotoArquivo {
        VotoArquivo {
            tuss: t.into(),
            sigtap: s.into(),
            a_favor: f,
            dia: "2026-12-29".into(),
            chave: CH.into(),
        }
    }

    #[test]
    fn prova_confere_com_o_que_o_servico_calcula() {
        let n = minerar(CH, "2026-12-29", 12).unwrap();
        let h = Sha256::digest(format!("{CH}:2026-12-29:{n}"));
        assert!(zeros_a_esquerda(&h, 12));
        assert!(minerar("xx", "2026-12-29", 8).is_err());
        assert!(minerar(CH, "29/12/2026", 8).is_err());
    }

    #[test]
    fn corpo_so_leva_o_combinado() {
        let c = corpo(CH, Some("5ll"), &[voto("10101012", "0101010010", false)]).unwrap();
        assert_eq!(
            c,
            format!(
                "{{\"v\":1,\"chave\":\"{CH}\",\"pow\":\"5ll\",\"votos\":[{{\"t\":\"10101012\",\"s\":\"0101010010\",\"v\":-1}}]}}"
            )
        );
        assert!(corpo(CH, None, &[]).is_err());
        assert!(corpo(CH, Some("a\"b"), &[voto("10101012", "0101010010", true)]).is_err());
        assert!(corpo(CH, None, &[voto("1010101", "0101010010", true)]).is_err());
        let muitos: Vec<_> = (0..51)
            .map(|_| voto("10101012", "0101010010", true))
            .collect();
        assert!(corpo(CH, None, &muitos).is_err());
    }

    #[test]
    fn fila_e_a_diferenca_para_o_que_ja_foi_aceito() {
        let atuais = vec![
            voto("10101012", "0101010010", true),
            voto("10101013", "0101010011", false),
        ];
        let mut e = BTreeSet::new();
        assert_eq!(pendentes(&atuais, &e).concat().len(), 2);
        marcar_enviados(&mut e, &atuais[..1]);
        assert_eq!(pendentes(&atuais, &e).concat(), vec![atuais[1].clone()]);
        // O sentido mudou: volta para a fila e substitui o antigo no registro.
        let mudou = vec![voto("10101012", "0101010010", false)];
        assert_eq!(pendentes(&mudou, &e).concat().len(), 1);
        marcar_enviados(&mut e, &mudou);
        assert_eq!(e.len(), 1);
        assert!(pendentes(&mudou, &e).is_empty());
    }

    #[test]
    fn lotes_de_50_e_registro_vai_e_volta() {
        let atuais: Vec<_> = (0..120)
            .map(|i| voto(&format!("{:08}", 10000000 + i), "0101010010", true))
            .collect();
        let l = pendentes(&atuais, &BTreeSet::new());
        assert_eq!(l.iter().map(Vec::len).collect::<Vec<_>>(), vec![50, 50, 20]);
        let mut e = BTreeSet::new();
        marcar_enviados(&mut e, &atuais);
        assert_eq!(ler_enviados(&texto_enviados(&e)), e);
        assert_eq!(ler_enviados("lixo\n1;2;+1\n").len(), 0);
    }
}
