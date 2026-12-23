//! Códigos de procedimento TUSS citados no XML TISS.
//!
//! Só o código de 8 dígitos (tabela de domínio 22) e a contagem de citações saem daqui; o
//! restante do XML (paciente, beneficiário, valores) nunca é lido. Os códigos de procedimento
//! são do vocabulário público da ANS, não dado de paciente.

use crate::texto;
use std::collections::BTreeMap;

/// Um código TUSS e quantas vezes o arquivo o cita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodigoTuss {
    pub codigo: String,
    pub citacoes: usize,
}

/// Procedimentos do XML na tabela TUSS 22: todo `codigoProcedimento` de 8 dígitos cujo irmão
/// `codigoTabela` vale 22. Ordem crescente de código. XML ilegível ou sem procedimentos: lista vazia
/// (a conferência do arquivo já aponta o problema).
pub fn codigos_tuss(dados: &[u8]) -> Vec<CodigoTuss> {
    let Ok(t) = texto::decodificar(dados) else {
        return Vec::new();
    };
    let Ok(doc) = roxmltree::Document::parse(&t.conteudo) else {
        return Vec::new();
    };
    let mut cont: BTreeMap<String, usize> = BTreeMap::new();
    for n in doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "codigoProcedimento")
    {
        let cod = n.text().unwrap_or("").trim();
        if cod.len() != 8 || !cod.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let tabela_22 = n.parent().is_some_and(|p| {
            p.children().any(|c| {
                c.is_element()
                    && c.tag_name().name() == "codigoTabela"
                    && c.text().unwrap_or("").trim().trim_start_matches('0') == "22"
            })
        });
        if tabela_22 {
            *cont.entry(cod.to_string()).or_default() += 1;
        }
    }
    cont.into_iter()
        .map(|(codigo, citacoes)| CodigoTuss { codigo, citacoes })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    const XML: &str = r#"<?xml version="1.0" encoding="ISO-8859-1"?>
<ans:mensagemTISS xmlns:ans="http://www.ans.gov.br/padroes/tiss/schemas"><ans:procedimentos>
<ans:procedimento><ans:codigoTabela>22</ans:codigoTabela><ans:codigoProcedimento>10101012</ans:codigoProcedimento></ans:procedimento>
<ans:procedimento><ans:codigoTabela>22</ans:codigoTabela><ans:codigoProcedimento>10101012</ans:codigoProcedimento></ans:procedimento>
<ans:procedimento><ans:codigoTabela>18</ans:codigoTabela><ans:codigoProcedimento>20101015</ans:codigoProcedimento></ans:procedimento>
<ans:procedimento><ans:codigoTabela>22</ans:codigoTabela><ans:codigoProcedimento>1234</ans:codigoProcedimento></ans:procedimento>
<ans:procedimento><ans:codigoProcedimento>40301630</ans:codigoProcedimento></ans:procedimento>
<ans:procedimento><ans:codigoTabela>22</ans:codigoTabela><ans:codigoProcedimento>40301630</ans:codigoProcedimento></ans:procedimento>
</ans:procedimentos></ans:mensagemTISS>"#;

    #[test]
    fn conta_so_tabela_22_com_oito_digitos() {
        let v = codigos_tuss(XML.as_bytes());
        assert_eq!(
            v,
            vec![
                CodigoTuss {
                    codigo: "10101012".into(),
                    citacoes: 2
                },
                CodigoTuss {
                    codigo: "40301630".into(),
                    citacoes: 1
                },
            ]
        );
    }

    #[test]
    fn xml_ruim_da_lista_vazia() {
        assert!(codigos_tuss(b"<a><b></a>").is_empty());
        assert!(codigos_tuss(b"").is_empty());
    }
}
