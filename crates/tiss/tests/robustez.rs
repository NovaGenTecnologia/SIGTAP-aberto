//! P85: testes de propriedade no leitor de XML TISS. Entrada aleatória, truncada e com bytes
//! inválidos nunca pode dar panic; sempre volta um relatório. Só dados sintéticos.

use proptest::prelude::*;
use sa_tiss::conferir_xml;

const BASE: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<ans:mensagemTISS xmlns:ans=\"http://www.ans.gov.br/padroes/tiss/schemas\"><ans:cabecalho><ans:identificacaoTransacao><ans:tipoTransacao>ENVIO_LOTE_GUIAS</ans:tipoTransacao></ans:identificacaoTransacao><ans:Padrao>4.01.00</ans:Padrao></ans:cabecalho><ans:prestadorParaOperadora><ans:loteGuias><ans:numeroLote>1</ans:numeroLote></ans:loteGuias></ans:prestadorParaOperadora><ans:epilogo><ans:hash>00</ans:hash></ans:epilogo></ans:mensagemTISS>";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn bytes_quaisquer(dados in proptest::collection::vec(any::<u8>(), 0..2000)) {
        let _ = conferir_xml(&dados, None);
    }

    #[test]
    fn texto_com_marcas_xml(dados in "[<>/=\"'&;!?a-zA-Z0-9: \\n-]{0,600}") {
        let _ = conferir_xml(dados.as_bytes(), None);
    }

    #[test]
    fn xml_valido_truncado_ou_corrompido(corte in 0usize..800, pos in any::<usize>(), byte in any::<u8>()) {
        let mut b = BASE.as_bytes().to_vec();
        let i = pos % b.len();
        b[i] = byte;
        b.truncate(corte.min(b.len()));
        let _ = conferir_xml(&b, None);
    }

    #[test]
    fn declaracao_de_codificacao_estranha(enc in "[A-Za-z0-9_-]{0,20}", resto in proptest::collection::vec(any::<u8>(), 0..200)) {
        let mut b = format!("<?xml version=\"1.0\" encoding=\"{enc}\"?><a>").into_bytes();
        b.extend(resto);
        let _ = conferir_xml(&b, None);
    }

    #[test]
    fn aninhamento_profundo(n in 0usize..3000) {
        let s = format!("{}{}", "<a>".repeat(n), "</a>".repeat(n));
        let _ = conferir_xml(s.as_bytes(), None);
    }
}

#[test]
fn xml_base_e_lido() {
    let rel = conferir_xml(BASE.as_bytes(), None);
    assert!(rel.linhas >= 1);
}
