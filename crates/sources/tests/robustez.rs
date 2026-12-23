//! P85: testes de propriedade nos leitores de fonte (DBC, DBF, DCL, ZIP, Latin-1).
//! Entrada aleatória, truncada e com bytes inválidos: nunca pode haver panic nem alocação acima
//! do limite pedido; a falha tem de ser um erro (com orientação). Só dados sintéticos.

use proptest::prelude::*;
use sa_sources::dbc::{self, de_dbf_sintetico};
use sa_sources::dbf::Dbf;
use sa_sources::zip_seguro::{Limites, ZipSeguro};
use sa_sources::{dcl, latin1};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};

const LIMITE: usize = 1 << 20;

/// DBF mínimo: um campo de 10 bytes, cabeçalho de 65 bytes, registros declarados à vontade.
fn dbf_com_cabecalho(
    registros: u32,
    tam_registro: u16,
    tam_cabecalho: u16,
    corpo: &[u8],
) -> Vec<u8> {
    let mut v = vec![0u8; 65];
    v[0] = 0x03;
    v[4..8].copy_from_slice(&registros.to_le_bytes());
    v[8..10].copy_from_slice(&tam_cabecalho.to_le_bytes());
    v[10..12].copy_from_slice(&tam_registro.to_le_bytes());
    v[32..36].copy_from_slice(b"CAMP");
    v[43] = b'C';
    v[48] = 10;
    v[64] = 0x0D;
    v.extend_from_slice(corpo);
    v
}

fn dbf_valido(n: usize) -> Vec<u8> {
    let corpo: Vec<u8> = (0..n)
        .flat_map(|i| {
            let mut r = vec![b' '];
            r.extend(format!("{:<10}", i % 1000).bytes());
            r
        })
        .collect();
    dbf_com_cabecalho(n as u32, 11, 65, &corpo)
}

fn arquivo_temp(bytes: &[u8]) -> std::path::PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let p = std::env::temp_dir().join(format!(
        "sa-robustez-{}-{}.zip",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&p, bytes).unwrap();
    p
}

fn zip_valido() -> Vec<u8> {
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o = zip::write::SimpleFileOptions::default();
    for (n, c) in [
        ("a.txt", &b"conteudo a"[..]),
        ("b/c.txt", &b"conteudo b"[..]),
    ] {
        w.start_file(n, o).unwrap();
        w.write_all(c).unwrap();
    }
    w.finish().unwrap().into_inner()
}

fn tentar_zip(bytes: &[u8]) {
    let p = arquivo_temp(bytes);
    let lim = Limites {
        max_entradas: 10,
        max_bytes_entrada: 1 << 16,
        max_bytes_total: 1 << 17,
        max_razao: 100,
    };
    if let Ok(mut z) = ZipSeguro::abrir(&p, lim) {
        for n in z.nomes().to_vec() {
            if let Ok(d) = z.ler(&n) {
                assert!(d.len() as u64 <= 1 << 16, "entrada acima do limite");
            }
        }
    }
    let _ = std::fs::remove_file(&p);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn dbf_bytes_quaisquer(dados in proptest::collection::vec(any::<u8>(), 0..600)) {
        if let Ok(d) = Dbf::abrir(&dados) {
            let _ = d.registros().count();
        }
    }

    #[test]
    fn dbf_cabecalho_hostil(reg in any::<u32>(), tr in any::<u16>(), tc in any::<u16>(),
                            corpo in proptest::collection::vec(any::<u8>(), 0..200)) {
        let dbf = dbf_com_cabecalho(reg, tr, tc, &corpo);
        if let Ok(d) = Dbf::abrir(&dbf) {
            for r in d.registros().take(50) {
                for i in 0..d.cabecalho.campos.len() { let _ = r.texto(i); }
            }
        }
    }

    #[test]
    fn dbc_bytes_quaisquer(dados in proptest::collection::vec(any::<u8>(), 0..800)) {
        if let Ok(d) = dbc::para_dbf(&dados, LIMITE) { prop_assert!(d.len() <= LIMITE + 1); }
    }

    #[test]
    fn dbc_cabecalho_hostil_nao_estoura_memoria(reg in any::<u32>(), tr in any::<u16>(),
                                                corpo in proptest::collection::vec(any::<u8>(), 0..300)) {
        let dbc = dbf_com_cabecalho(reg, tr, 65, &corpo);
        if let Ok((d, _)) = dbc::para_dbf_com_crc(&dbc, LIMITE) { prop_assert!(d.len() <= LIMITE + 1); }
    }

    #[test]
    fn dbc_valido_corrompido_e_truncado(n in 0usize..40, corte in 0usize..2000,
                                        pos in any::<usize>(), byte in any::<u8>()) {
        let mut dbc = de_dbf_sintetico(&dbf_valido(n));
        if !dbc.is_empty() { let i = pos % dbc.len(); dbc[i] = byte; }
        dbc.truncate(corte.min(dbc.len()));
        let _ = dbc::para_dbf_com_crc(&dbc, LIMITE);
    }

    #[test]
    fn dcl_bytes_quaisquer(dados in proptest::collection::vec(any::<u8>(), 0..800), lim in 0usize..5000) {
        if let Ok(d) = dcl::descomprimir(&dados, lim) { prop_assert!(d.len() <= lim); }
    }

    #[test]
    fn latin1_nunca_da_panic(dados in proptest::collection::vec(any::<u8>(), 0..300), texto in "\\PC{0,100}") {
        let _ = latin1::decodificar(&dados);
        let _ = latin1::codificar(&texto);
    }

    #[test]
    fn zip_bytes_quaisquer(dados in proptest::collection::vec(any::<u8>(), 0..500)) {
        tentar_zip(&dados);
    }

    #[test]
    fn zip_valido_truncado_ou_corrompido(corte in 0usize..400, pos in any::<usize>(), byte in any::<u8>()) {
        let mut z = zip_valido();
        let i = pos % z.len();
        z[i] = byte;
        z.truncate(corte.min(z.len()));
        tentar_zip(&z);
    }
}

#[test]
fn zip_valido_abre() {
    let p = arquivo_temp(&zip_valido());
    let mut z = ZipSeguro::abrir(&p, Limites::default()).unwrap();
    assert_eq!(z.ler("a.txt").unwrap(), b"conteudo a");
    let _ = std::fs::remove_file(&p);
}

// P105: leitores de texto do TabWin (CNV e DEF) com entrada qualquer.
const CNV_VALIDO: &str = "2 3 1 0 0\n1 5 3 ,01,02,03\n";
const DEF_VALIDO: &str = "[Cabecalho]\nTitulo=teste\n[Linha]\nNome=Linha\n";

proptest! {
    #[test]
    fn cnv_aleatorio_nao_da_panic(bytes in proptest::collection::vec(any::<u8>(), 0..4096)) {
        let _ = sa_sources::tabwin_cnv::ler(&latin1::decodificar(&bytes));
        let _ = sa_sources::tabwin_cnv::ler(&String::from_utf8_lossy(&bytes));
    }

    #[test]
    fn def_aleatorio_nao_da_panic(bytes in proptest::collection::vec(any::<u8>(), 0..4096)) {
        let _ = sa_sources::tabwin_def::ler(&latin1::decodificar(&bytes));
        let _ = sa_sources::tabwin_def::ler(&String::from_utf8_lossy(&bytes));
    }

    #[test]
    fn cnv_def_truncados_e_corrompidos(pos in 0usize..64, byte in any::<u8>(), corte in 0usize..64) {
        for base in [CNV_VALIDO, DEF_VALIDO] {
            let mut b = base.as_bytes().to_vec();
            let i = pos % b.len();
            b[i] = byte;
            b.truncate(corte.min(b.len()));
            let t = latin1::decodificar(&b);
            let _ = sa_sources::tabwin_cnv::ler(&t);
            let _ = sa_sources::tabwin_def::ler(&t);
        }
    }
}
