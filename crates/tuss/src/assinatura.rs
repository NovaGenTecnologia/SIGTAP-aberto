//! Assinatura do consenso da comunidade (Ed25519).
//!
//! O programa só aceita um `consenso.csv` assinado pelo mantenedor. O repositório é público, então
//! a defesa não depende de segredo no programa: só as **chaves públicas** (atual e reserva) vão em
//! `catalogo/chaves_consenso.txt`; a chave privada fica com o mantenedor, nunca no repositório,
//! no servidor nem em log.
//!
//! Formato: a primeira linha é `sigtap-aberto-consenso;1;<chave 0 ou 1>;<série>;<assinatura em hex>`
//! e o resto é o corpo (`consenso.csv` sem assinatura). A assinatura cobre
//! `sigtap-aberto-consenso-v1\n<série>\n<corpo>`. Série menor que a já aceita é recusada, para
//! ninguém voltar o programa a um consenso antigo.

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

/// Chaves públicas aceitas (uma por linha, 64 caracteres hexadecimais; a segunda é a reserva).
pub const CHAVES_EMBUTIDAS: &str = include_str!("../../../catalogo/chaves_consenso.txt");
const MARCA: &str = "sigtap-aberto-consenso";

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn de_hex<const N: usize>(s: &str) -> Option<[u8; N]> {
    if s.len() != N * 2 || !s.is_ascii() {
        return None;
    }
    let mut o = [0u8; N];
    for (i, b) in o.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(o)
}

/// Lê as chaves públicas de um texto (linhas de 64 hex; `#` começa comentário; no máximo 2).
pub fn ler_chaves(texto: &str) -> Result<Vec<[u8; 32]>, String> {
    let mut v = Vec::new();
    for l in texto.lines() {
        let l = l.split('#').next().unwrap_or("").trim();
        if l.is_empty() {
            continue;
        }
        let k =
            de_hex::<32>(l).ok_or("Chave pública fora do padrão (64 caracteres hexadecimais).")?;
        VerifyingKey::from_bytes(&k).map_err(|_| "Chave pública inválida.".to_string())?;
        v.push(k);
    }
    if v.len() > 2 {
        return Err("Só duas chaves públicas são aceitas (atual e reserva).".into());
    }
    Ok(v)
}

fn mensagem(serie: u64, corpo: &str) -> Vec<u8> {
    format!("{MARCA}-v1\n{serie}\n{corpo}").into_bytes()
}

/// Gera um par de chaves: (privada em hex, pública em hex).
pub fn gerar_par() -> Result<(String, String), String> {
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).map_err(|e| format!("não consegui sortear a chave: {e}"))?;
    let sk = SigningKey::from_bytes(&seed);
    Ok((hex(&seed), hex(sk.verifying_key().as_bytes())))
}

const MARCA_PRIVADA: &str = "sigtap-aberto-chave-privada";
pub const SENHA_MINIMA: usize = 12;

fn chave_da_senha(senha: &str, sal: &[u8; 16]) -> Result<Key, String> {
    // Argon2id, 64 MiB, 3 passadas: deixa o teste de senhas por força bruta caro.
    let params = Params::new(64 * 1024, 3, 1, Some(32)).map_err(|e| e.to_string())?;
    let mut k = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(senha.as_bytes(), sal, &mut k)
        .map_err(|e| format!("não consegui derivar a chave da senha: {e}"))?;
    Ok(*Key::from_slice(&k))
}

/// Cifra a chave privada (hex) com a senha: Argon2id + ChaCha20-Poly1305. É o que vai para o disco.
pub fn proteger(privada_hex: &str, senha: &str) -> Result<String, String> {
    if senha.chars().count() < SENHA_MINIMA {
        return Err(format!(
            "A senha deve ter pelo menos {SENHA_MINIMA} caracteres."
        ));
    }
    let seed = de_hex::<32>(privada_hex.trim()).ok_or("Chave privada fora do padrão.")?;
    let mut sal = [0u8; 16];
    let mut nonce = [0u8; 12];
    getrandom::fill(&mut sal).map_err(|e| e.to_string())?;
    getrandom::fill(&mut nonce).map_err(|e| e.to_string())?;
    let cifra = ChaCha20Poly1305::new(&chave_da_senha(senha, &sal)?)
        .encrypt(Nonce::from_slice(&nonce), seed.as_slice())
        .map_err(|_| "não consegui cifrar a chave".to_string())?;
    Ok(format!(
        "{MARCA_PRIVADA};1;{};{};{}\n",
        hex(&sal),
        hex(&nonce),
        hex(&cifra)
    ))
}

/// Abre a chave privada guardada com `proteger`. Devolve o hex da chave.
pub fn abrir(texto: &str, senha: &str) -> Result<String, String> {
    let c: Vec<&str> = texto.trim().split(';').collect();
    let [marca, "1", sal, nonce, cifra] = c.as_slice() else {
        return Err("O arquivo não é uma chave privada protegida por senha.".into());
    };
    if *marca != MARCA_PRIVADA {
        return Err("O arquivo não é uma chave privada protegida por senha.".into());
    }
    let sal = de_hex::<16>(sal).ok_or("Arquivo de chave estragado.")?;
    let nonce = de_hex::<12>(nonce).ok_or("Arquivo de chave estragado.")?;
    let cifra: Vec<u8> = (0..cifra.len() / 2)
        .map(|i| u8::from_str_radix(cifra.get(i * 2..i * 2 + 2).unwrap_or("zz"), 16))
        .collect::<Result<_, _>>()
        .map_err(|_| "Arquivo de chave estragado.")?;
    let seed = ChaCha20Poly1305::new(&chave_da_senha(senha, &sal)?)
        .decrypt(Nonce::from_slice(&nonce), cifra.as_slice())
        .map_err(|_| "Senha errada ou arquivo de chave alterado.".to_string())?;
    Ok(hex(&seed))
}

/// Assina o corpo. `indice` diz qual das duas chaves públicas confere (0 atual, 1 reserva).
pub fn assinar(privada_hex: &str, indice: u8, serie: u64, corpo: &str) -> Result<String, String> {
    if indice > 1 {
        return Err("O índice da chave é 0 (atual) ou 1 (reserva).".into());
    }
    let seed = de_hex::<32>(privada_hex.trim()).ok_or("Chave privada fora do padrão.")?;
    let sig = SigningKey::from_bytes(&seed).sign(&mensagem(serie, corpo));
    Ok(format!(
        "{MARCA};1;{indice};{serie};{}\n{corpo}",
        hex(&sig.to_bytes())
    ))
}

/// Confere a assinatura e devolve (série, corpo). `serie_aceita`: a maior série já aceita; menor é recusada.
pub fn verificar<'a>(
    texto: &'a str,
    chaves: &[[u8; 32]],
    serie_aceita: u64,
) -> Result<(u64, &'a str), String> {
    let (cab, corpo) = texto
        .split_once('\n')
        .ok_or("O arquivo não está assinado.")?;
    let c: Vec<&str> = cab.trim_end_matches('\r').split(';').collect();
    let [marca, versao, indice, serie, sig] = c.as_slice() else {
        return Err("O arquivo não está assinado.".into());
    };
    if *marca != MARCA || *versao != "1" {
        return Err("O arquivo não está assinado.".into());
    }
    if chaves.is_empty() {
        return Err("Este programa ainda não tem chave pública do consenso.".into());
    }
    let indice: usize = indice.parse().map_err(|_| "Assinatura inválida.")?;
    let chave = chaves
        .get(indice)
        .ok_or("Assinatura de uma chave que este programa não conhece.")?;
    let serie: u64 = serie.parse().map_err(|_| "Assinatura inválida.")?;
    let sig = de_hex::<64>(sig).ok_or("Assinatura inválida.")?;
    let vk = VerifyingKey::from_bytes(chave).map_err(|_| "Chave pública inválida.")?;
    // CRLF no corpo é normalizado na leitura do arquivo pelo programa, nunca aqui: o que se
    // confere é exatamente o que foi assinado.
    vk.verify_strict(&mensagem(serie, corpo), &Signature::from_bytes(&sig))
        .map_err(
            |_| "A assinatura do consenso não confere. O arquivo foi alterado ou não é do projeto.",
        )?;
    if serie < serie_aceita {
        return Err(format!(
            "Este consenso (série {serie}) é mais antigo que o já carregado (série {serie_aceita})."
        ));
    }
    Ok((serie, corpo))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn par() -> (String, [u8; 32]) {
        let (p, k) = gerar_par().unwrap();
        (p, de_hex::<32>(&k).unwrap())
    }
    const CORPO: &str = "co_tuss;co_sigtap;estado;usuarios\n10101012;0301010072;comunidade;9\n";

    #[test]
    fn assina_e_confere() {
        let (p, k) = par();
        let t = assinar(&p, 0, 7, CORPO).unwrap();
        assert_eq!(verificar(&t, &[k], 0).unwrap(), (7, CORPO));
    }

    #[test]
    fn corpo_alterado_ou_serie_trocada_e_recusado() {
        let (p, k) = par();
        let t = assinar(&p, 0, 7, CORPO).unwrap();
        let alterado = t.replace("comunidade;9", "comunidade;99");
        assert!(verificar(&alterado, &[k], 0).is_err());
        let serie = t.replacen(";0;7;", ";0;8;", 1);
        assert!(verificar(&serie, &[k], 0).is_err());
    }

    #[test]
    fn sem_assinatura_ou_de_outra_chave_e_recusado() {
        let (p, k) = par();
        let (_, outra) = par();
        assert!(verificar(CORPO, &[k], 0).is_err());
        let t = assinar(&p, 0, 1, CORPO).unwrap();
        assert!(verificar(&t, &[outra], 0).is_err());
        assert!(verificar(&t, &[], 0).is_err());
        // índice que o programa não tem
        let t1 = assinar(&p, 1, 1, CORPO).unwrap();
        assert!(verificar(&t1, &[k], 0).is_err());
    }

    #[test]
    fn serie_menor_que_a_aceita_e_recusada() {
        let (p, k) = par();
        let t = assinar(&p, 0, 5, CORPO).unwrap();
        assert!(verificar(&t, &[k], 6).is_err());
        assert!(verificar(&t, &[k], 5).is_ok());
    }

    #[test]
    fn reserva_assina_no_lugar_da_atual() {
        let (_, atual) = par();
        let (p2, reserva) = par();
        let t = assinar(&p2, 1, 3, CORPO).unwrap();
        assert!(verificar(&t, &[atual, reserva], 0).is_ok());
    }

    #[test]
    fn chave_privada_so_abre_com_a_senha() {
        let (p, k) = par();
        let guardada = proteger(&p, "uma senha bem longa").unwrap();
        assert!(!guardada.contains(&p), "a chave não pode aparecer em claro");
        assert_eq!(abrir(&guardada, "uma senha bem longa").unwrap(), p);
        assert!(abrir(&guardada, "outra senha bem longa").is_err());
        assert!(abrir(&guardada.replace(";1;", ";2;"), "uma senha bem longa").is_err());
        assert!(proteger(&p, "curta").is_err());
        // a chave aberta assina de verdade
        let t = assinar(
            &abrir(&guardada, "uma senha bem longa").unwrap(),
            0,
            1,
            CORPO,
        )
        .unwrap();
        assert!(verificar(&t, &[k], 0).is_ok());
    }

    #[test]
    fn le_chaves_com_comentario_e_recusa_lixo() {
        let (_, k) = par();
        let h = hex(&k);
        assert_eq!(ler_chaves(&format!("# atual\n{h}\n")).unwrap().len(), 1);
        assert_eq!(ler_chaves("").unwrap().len(), 0);
        assert!(ler_chaves("zz").is_err());
        assert!(ler_chaves(&format!("{h}\n{h}\n{h}\n")).is_err());
    }
}
