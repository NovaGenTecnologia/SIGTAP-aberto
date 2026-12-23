//! Conferência de XML TISS (ANS): hash do epílogo e validação contra os XSD oficiais.
//!
//! Fronteira: o programa confere e orienta; não transmite à operadora. O XML (guia de
//! paciente) só é lido na máquina local. **Nenhum valor do XML entra em achado, relatório ou
//! log**: só regra, linha, caminho de elementos e código da restrição do XSD. As mensagens
//! livres do validador de esquema (que podem citar o valor inválido) são descartadas.
//!
//! Os XSD da ANS não ficam no repositório: o usuário aponta a pasta onde estão (baixados do
//! portal da ANS) e [`Esquemas::carregar`] compila o conjunto. Sem XSD, a conferência faz só
//! o que não depende dele (bem-formado, raiz, hash) e avisa com a regra TIS-010.

mod esquema;
mod hash;
mod instalar;
mod procedimentos;
mod regras;
mod texto;

pub use esquema::{EsquemaInvalido, Esquemas};
pub use hash::{HashTiss, calcular_hash, hash_informado};
pub use instalar::{Principal, achar_principal, instalar_pasta, instalar_zip};
pub use procedimentos::{CodigoTuss, codigos_tuss};
pub use regras::CATALOGO;

use sa_validate::{Achado, Relatorio};

/// Confere um arquivo XML TISS. `esquemas` é opcional: sem ele a regra TIS-010 avisa.
pub fn conferir_xml(dados: &[u8], esquemas: Option<&Esquemas>) -> Relatorio {
    let mut achados: Vec<Achado> = Vec::new();
    let rel = |achados: Vec<Achado>, linhas: usize, versao: Option<String>| Relatorio {
        leiaute: match versao {
            Some(v) => format!("TISS (XML), padrão {v}"),
            None => "TISS (XML)".to_string(),
        },
        competencia: None,
        linhas,
        achados,
    };

    let linhas = dados.iter().filter(|b| **b == b'\n').count() + 1;
    let texto = match texto::decodificar(dados) {
        Ok(t) => t,
        Err(motivo) => {
            let mut a = Achado::novo(regras::regra("TIS-000"));
            a.ocorrencias = 1;
            a.detalhe = Some(motivo);
            achados.push(a);
            return rel(achados, linhas, None);
        }
    };
    if let Some(a) = texto.achado_codificacao() {
        achados.push(a);
    }

    let doc = match roxmltree::Document::parse(&texto.conteudo) {
        Ok(d) => d,
        Err(e) => {
            let mut a = Achado::novo(regras::regra("TIS-000"));
            a.ocorrencias = 1;
            a.exemplos = vec![e.pos().row as usize];
            a.detalhe = Some(format!(
                "XML mal formado na linha {}, coluna {}",
                e.pos().row,
                e.pos().col
            ));
            achados.push(a);
            return rel(achados, linhas, None);
        }
    };

    let raiz = doc.root_element();
    let versao = hash::versao_padrao(&doc);
    if raiz.tag_name().name() != "mensagemTISS"
        || raiz.tag_name().namespace() != Some(hash::NS_TISS)
    {
        let mut a = Achado::novo(regras::regra("TIS-001"));
        a.ocorrencias = 1;
        a.detalhe = Some(format!(
            "elemento raiz encontrado: {}",
            raiz.tag_name().name()
        ));
        achados.push(a);
    } else {
        achados.extend(hash::conferir(&doc));
    }

    match esquemas {
        None => {
            let mut a = Achado::novo(regras::regra("TIS-010"));
            a.ocorrencias = 1;
            achados.push(a);
        }
        Some(e) => achados.extend(e.validar(&texto.conteudo, &doc)),
    }
    rel(achados, linhas, versao)
}
