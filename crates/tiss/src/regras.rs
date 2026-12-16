//! Catálogo de regras TISS. Toda regra nasce não confirmada (sem rejeição real da operadora
//! ou do monitoramento da ANS que a prove).

use sa_validate::{Estado, Regra, Severidade};

const fn r(
    id: &'static str,
    severidade: Severidade,
    titulo: &'static str,
    orientacao: &'static str,
    origem: &'static str,
) -> Regra {
    Regra {
        id,
        severidade,
        estado: Estado::NaoConfirmada,
        titulo,
        orientacao,
        moterro: None,
        origem,
    }
}

use Severidade::{Advertencia as Adv, Erro, Informacao as Info};

pub const CATALOGO: &[Regra] = &[
    r(
        "TIS-000",
        Erro,
        "O arquivo não é um XML bem formado",
        "Gere o XML de novo no sistema de origem. Confira se o arquivo não foi cortado, editado à mão ou salvo em outra codificação.",
        "XML 1.0 (W3C). Erro ANS 5002 (por descrição, não confirmado)",
    ),
    r(
        "TIS-001",
        Erro,
        "A raiz não é ans:mensagemTISS do padrão TISS",
        "O arquivo precisa começar por <ans:mensagemTISS> no namespace http://www.ans.gov.br/padroes/tiss/schemas. Confira se é mesmo um arquivo de troca TISS.",
        "Padrão TISS, componente de comunicação. Erro ANS 5001 (por descrição, não confirmado)",
    ),
    r(
        "TIS-002",
        Erro,
        "O epílogo não traz o hash",
        "Inclua <ans:epilogo><ans:hash>…</ans:hash></ans:epilogo>. O sistema de origem deve calcular o hash depois de fechar a mensagem.",
        "Padrão TISS, componente de comunicação (epílogo)",
    ),
    r(
        "TIS-003",
        Erro,
        "O hash do epílogo não confere com o conteúdo da mensagem",
        "O conteúdo foi alterado depois de gerado o hash (ou o hash foi calculado errado). Recalcule o hash no sistema de origem; não edite o XML à mão.",
        "Padrão TISS: MD5 dos valores das tags, ISO-8859-1, em hexadecimal. Erro ANS 5014 (por descrição, não confirmado)",
    ),
    r(
        "TIS-004",
        Adv,
        "A codificação não é ISO-8859-1",
        "O padrão TISS usa ISO-8859-1, e o hash é calculado nessa codificação. Declare encoding=\"ISO-8859-1\" no prólogo e gere o arquivo nessa codificação.",
        "Padrão TISS, componente de comunicação",
    ),
    r(
        "TIS-005",
        Erro,
        "Há caracteres que não existem em ISO-8859-1",
        "O hash não pode ser calculado com caracteres fora de ISO-8859-1. Troque esses caracteres no cadastro do sistema de origem.",
        "Padrão TISS, componente de comunicação",
    ),
    r(
        "TIS-010",
        Info,
        "XSD da ANS não carregado: estrutura não conferida",
        "Aponte a pasta com os XSD oficiais do padrão TISS (baixados do portal da ANS) para conferir a estrutura, os tipos e os domínios.",
        "Padrão TISS: esquemas tissV*.xsd",
    ),
    r(
        "TIS-011",
        Erro,
        "O XML não obedece ao XSD do padrão TISS",
        "Corrija o elemento indicado no caminho: ele está ausente, fora de ordem, com valor de tipo, tamanho ou domínio inválido. O texto do valor não é mostrado por privacidade.",
        "XSD oficial da ANS (tissV*.xsd)",
    ),
];

pub fn regra(id: &str) -> &'static Regra {
    CATALOGO
        .iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("regra TISS inexistente: {id}"))
}

#[cfg(test)]
mod testes_criticas {
    use super::*;
    use sa_validate::criticas::ligacoes;

    #[test]
    fn toda_ligacao_tis_aponta_para_regra_do_catalogo() {
        for l in ligacoes().iter().filter(|l| l.regra.starts_with("TIS-")) {
            assert!(CATALOGO.iter().any(|r| r.id == l.regra), "{}", l.regra);
        }
    }
}
