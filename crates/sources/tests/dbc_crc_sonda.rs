//! Sonda do CRC-32 dos arquivos `.dbc` reais (não versionados).
//!
//! `SA_CRC_DBC` = pasta com `.dbc` do DATASUS. Para cada arquivo, calcula o CRC-32 (IEEE,
//! polinômio refletido 0xEDB88320) de várias regiões candidatas e compara com os 4 bytes que
//! seguem o cabeçalho, em little e big endian. Na saída só ficam nomes de hipóteses e contagens.
//! Sem a variável, o teste termina sem rodar.

use sa_sources::dbc;
use sa_sources::dbf::Cabecalho;
use std::collections::BTreeMap;

fn crc32(dados: &[u8]) -> u32 {
    let mut tabela = [0u32; 256];
    for (i, t) in tabela.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *t = c;
    }
    let mut c = 0xFFFF_FFFFu32;
    for &b in dados {
        c = tabela[((c ^ u32::from(b)) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

#[test]
fn sonda_crc_dbc() {
    let Ok(pasta) = std::env::var("SA_CRC_DBC") else {
        eprintln!("SA_CRC_DBC não definida: sonda não executada");
        return;
    };
    let mut acertos: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    let mut zerados = 0usize;
    for e in std::fs::read_dir(&pasta).unwrap().flatten() {
        let p = e.path();
        if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dbc")) {
            continue;
        }
        let bruto = std::fs::read(&p).unwrap();
        let Ok(cab) = Cabecalho::ler(&bruto) else {
            continue;
        };
        let n = cab.tamanho_cabecalho;
        let Ok(dbf) = dbc::para_dbf(&bruto, dbc::LIMITE_PADRAO) else {
            continue;
        };
        total += 1;
        let gravado: [u8; 4] = bruto[n..n + 4].try_into().unwrap();
        if gravado == [0; 4] {
            zerados += 1;
        }
        let le = u32::from_le_bytes(gravado);
        let be = u32::from_be_bytes(gravado);
        let corpo_sem = &dbf[n..n + cab.registros * cab.tamanho_registro];
        let candidatas: Vec<(&str, u32)> = vec![
            ("payload_comprimido", crc32(&bruto[n + 4..])),
            ("registros_sem_1A", crc32(corpo_sem)),
            ("registros_como_descomprimidos", crc32(&dbf[n..])),
            ("dbf_inteiro", crc32(&dbf)),
            ("cabecalho", crc32(&bruto[..n])),
            ("cabecalho+payload", {
                let mut v = bruto[..n].to_vec();
                v.extend_from_slice(&bruto[n + 4..]);
                crc32(&v)
            }),
            ("dbc_inteiro_sem_os_4_bytes", {
                let mut v = bruto[..n].to_vec();
                v.extend_from_slice(&bruto[n + 4..]);
                crc32(&v)
            }),
        ];
        for (nome, v) in candidatas {
            if v == le {
                *acertos
                    .entry(format!("{nome} (little endian)"))
                    .or_default() += 1;
            }
            if v == be {
                *acertos.entry(format!("{nome} (big endian)")).or_default() += 1;
            }
        }
    }
    eprintln!("{total} DBC lidos; {zerados} com os 4 bytes zerados");
    for (k, v) in &acertos {
        eprintln!("  {k}: {v}/{total}");
    }
    if acertos.is_empty() {
        eprintln!("  nenhuma hipótese bateu");
    }
}
