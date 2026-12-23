//! P85: testes de propriedade nos leitores de remessa (BPA, APAC, RAAS, CIHA).
//! Entrada aleatória, truncada e com bytes inválidos: nunca pode haver panic; o leitor sempre
//! devolve um relatório. Só dados sintéticos.

use proptest::prelude::*;
use sa_validate::competencia_do_cabecalho;
use sa_validate::{Leiaute, LeiauteCiha, conferir, conferir_ciha, parece_ciha};

fn leiautes() -> Vec<Leiaute> {
    vec![Leiaute::bpa(), Leiaute::apac(), Leiaute::raas()]
}

/// Linhas que começam com um identificador de registro real, seguidas de bytes quaisquer.
fn linha_com_prefixo(ids: Vec<String>) -> impl Strategy<Value = Vec<u8>> {
    (
        proptest::sample::select(ids),
        proptest::collection::vec(any::<u8>(), 0..400),
    )
        .prop_map(|(id, resto)| {
            let mut v = id.into_bytes();
            v.extend(resto);
            v
        })
}

fn arquivo_estruturado(ids: Vec<String>) -> impl Strategy<Value = Vec<u8>> {
    proptest::collection::vec(linha_com_prefixo(ids), 0..12).prop_map(|linhas| {
        let mut v = Vec::new();
        for (i, l) in linhas.iter().enumerate() {
            v.extend(l);
            v.extend(if i % 2 == 0 { &b"\r\n"[..] } else { &b"\n"[..] });
        }
        v
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn bytes_quaisquer_nunca_dao_panic(dados in proptest::collection::vec(any::<u8>(), 0..2000)) {
        for l in leiautes() {
            let _ = conferir(&l, &dados);
            let _ = competencia_do_cabecalho(&l, &dados);
        }
        let _ = conferir_ciha(&dados);
        let _ = parece_ciha(&dados);
    }

    #[test]
    fn linhas_com_registro_real_e_lixo_nunca_dao_panic(
        dados in proptest::sample::select(vec![0usize, 1, 2]).prop_flat_map(|sel| {
            let ids: Vec<String> = leiautes()[sel].registros.iter().map(|r| r.id.clone()).collect();
            arquivo_estruturado(ids).prop_map(move |d| (sel, d))
        })
    ) {
        let (sel, dados) = dados;
        let l = &leiautes()[sel];
        let rel = conferir(l, &dados);
        prop_assert!(rel.linhas <= dados.iter().filter(|b| **b == b'\n').count() + 1);
    }

    #[test]
    fn arquivo_truncado_em_qualquer_ponto(corte in 0usize..400) {
        // Arquivo sintético com registros do leiaute, cortado no meio.
        for l in leiautes() {
            let mut dados = Vec::new();
            for r in &l.registros {
                let mut linha = r.id.clone().into_bytes();
                linha.resize(r.tamanho, b'0');
                dados.extend(linha);
                dados.extend(b"\r\n");
            }
            let n = corte.min(dados.len());
            let _ = conferir(&l, &dados[..n]);
        }
    }

    #[test]
    fn utf8_e_latin1_mistos(texto in "\\PC{0,300}", sufixo in proptest::collection::vec(0x80u8..=0xFF, 0..50)) {
        let mut dados = texto.into_bytes();
        dados.extend(sufixo);
        for l in leiautes() {
            let _ = conferir(&l, &dados);
        }
        let _ = conferir_ciha(&dados);
    }
}

#[test]
fn leiaute_ciha_embutido_carrega() {
    assert!(!LeiauteCiha::embutido().registros.is_empty());
}
