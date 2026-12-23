//! Alertas por rotina (P95): lógica pura do comando `rotina`. Só compara avisos com a rodada anterior e
//! monta a saída; quem lê o painel e confere os arquivos é o `main.rs`. Nada sai da máquina: o aviso é um
//! arquivo local e o código de saída. Sem valor de campo nem dado de paciente: só regra, campo e arquivo.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub const ESQUEMA: &str = "sigtap-aberto/rotina/1";
const ESQUEMA_ESTADO: &str = "sigtap-aberto/rotina-estado/1";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Aviso {
    /// "painel" ou "remessa:<nome do arquivo>".
    pub origem: String,
    /// Identifica o aviso entre uma rodada e outra.
    pub chave: String,
    /// "erro", "advertencia" ou o que o painel disser (alerta, atencao...).
    pub gravidade: String,
    pub titulo: String,
    pub orientacao: String,
}

/// Avisos do painel do faturista (campo `alertas`). A chave inclui o texto: se o número do alerta mudar,
/// ele volta como novo (melhor avisar a mais do que esconder uma piora).
pub fn avisos_do_painel(painel: &Value) -> Vec<Aviso> {
    let lista = painel["alertas"].as_array().cloned().unwrap_or_default();
    lista
        .iter()
        .map(|a| {
            let tipo = a["tipo"].as_str().unwrap_or("alerta");
            let texto = a["texto"].as_str().unwrap_or("");
            Aviso {
                origem: "painel".into(),
                chave: format!("painel|{tipo}|{texto}"),
                gravidade: a["gravidade"].as_str().unwrap_or("alerta").to_string(),
                titulo: texto.to_string(),
                orientacao: "Abra o Painel do faturista do programa para ver o detalhe.".into(),
            }
        })
        .collect()
}

/// Avisos de um arquivo de remessa já conferido: só erros e advertências (informação não avisa).
pub fn avisos_da_remessa(nome: &str, rel: &sa_validate::Relatorio) -> Vec<Aviso> {
    use sa_validate::Severidade;
    rel.achados
        .iter()
        .filter(|a| matches!(a.severidade, Severidade::Erro | Severidade::Advertencia))
        .map(|a| Aviso {
            origem: format!("remessa:{nome}"),
            chave: format!(
                "remessa|{nome}|{}|{}",
                a.regra,
                a.campo.as_deref().unwrap_or("")
            ),
            gravidade: match a.severidade {
                Severidade::Erro => "erro",
                _ => "advertencia",
            }
            .into(),
            titulo: format!(
                "{} ({}, {} ocorrência(s))",
                a.titulo, a.regra, a.ocorrencias
            ),
            orientacao: a.orientacao.to_string(),
        })
        .collect()
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Estado {
    #[serde(default)]
    pub esquema: String,
    #[serde(default)]
    pub chaves: BTreeSet<String>,
}

impl Estado {
    /// Lê o estado; arquivo ausente ou ilegível vale rodada nova (tudo aparece como novo).
    pub fn ler(texto: Option<&str>) -> Estado {
        texto
            .and_then(|t| serde_json::from_str(t).ok())
            .unwrap_or_default()
    }

    pub fn json(chaves: &BTreeSet<String>) -> String {
        serde_json::to_string_pretty(&json!({ "esquema": ESQUEMA_ESTADO, "chaves": chaves }))
            .unwrap_or_default()
    }
}

/// Quanto a tabela SIGTAP paga pela produção de uma remessa (P103), em centavos. Informativo:
/// não entra no que é "novo" nem muda o código de saída.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ValorArquivo {
    pub arquivo: String,
    pub tipo: String,
    pub competencia: String,
    pub total_ambulatorial: i64,
    pub total_hospitalar: i64,
    pub linhas_ignoradas: usize,
    /// APAC sem principal informado ou sem corpo 14: a regra dos secundários (0009) não pôde ser
    /// verificada nelas e o total pode estar acima do que a tabela paga.
    pub apac_nao_verificadas: usize,
}

#[derive(Debug)]
pub struct Resultado {
    pub valores: Vec<ValorArquivo>,
    pub novos: Vec<Aviso>,
    pub continuam: Vec<Aviso>,
    pub resolvidos: usize,
    pub notas: Vec<String>,
}

impl Resultado {
    pub fn chaves(&self) -> BTreeSet<String> {
        self.novos
            .iter()
            .chain(&self.continuam)
            .map(|a| a.chave.clone())
            .collect()
    }

    pub fn json(&self) -> String {
        serde_json::to_string_pretty(&json!({
            "esquema": ESQUEMA,
            "novos": self.novos,
            "continuam": self.continuam,
            "resolvidos": self.resolvidos,
            "valores_das_remessas": self.valores,
            "notas": self.notas,
        }))
        .unwrap_or_default()
    }

    pub fn texto(&self) -> String {
        let mut s = String::from("Alertas por rotina — SIGTAP Aberto\n");
        s += &format!(
            "{} novo(s), {} que continua(m), {} resolvido(s) desde a rodada anterior.\n",
            self.novos.len(),
            self.continuam.len(),
            self.resolvidos
        );
        for (titulo, lista) in [("NOVOS", &self.novos), ("CONTINUAM", &self.continuam)] {
            if lista.is_empty() {
                continue;
            }
            s += &format!("\n{titulo}\n");
            for a in lista.iter() {
                s += &format!(
                    "- [{}] {}: {}\n  O que fazer: {}\n",
                    a.gravidade, a.origem, a.titulo, a.orientacao
                );
            }
        }
        if !self.valores.is_empty() {
            s += "\nVALOR DAS REMESSAS NA TABELA SIGTAP (sem teto, glosa nem incentivo)\n";
            for v in &self.valores {
                s += &format!(
                    "- {} ({}, {}): ambulatorial R$ {}, hospitalar R$ {}\n",
                    v.arquivo,
                    v.tipo,
                    v.competencia,
                    sa_query::simulador::reais(v.total_ambulatorial),
                    sa_query::simulador::reais(v.total_hospitalar)
                );
                if v.apac_nao_verificadas > 0 {
                    s += &format!(
                        "  ATENÇÃO: {} APAC sem principal informado ou sem corpo; a regra dos secundários (0009) não foi verificada nelas.\n",
                        v.apac_nao_verificadas
                    );
                }
            }
        }
        if !self.notas.is_empty() {
            s += "\nNOTAS\n";
            for n in &self.notas {
                s += &format!("- {n}\n");
            }
        }
        s
    }
}

/// Separa o que é novo do que já tinha sido avisado e conta o que sumiu.
pub fn comparar(anterior: &Estado, avisos: Vec<Aviso>, notas: Vec<String>) -> Resultado {
    let mut vistos = BTreeSet::new();
    let mut novos = Vec::new();
    let mut continuam = Vec::new();
    for a in avisos {
        if !vistos.insert(a.chave.clone()) {
            continue;
        }
        if anterior.chaves.contains(&a.chave) {
            continuam.push(a);
        } else {
            novos.push(a);
        }
    }
    let resolvidos = anterior.chaves.difference(&vistos).count();
    Resultado {
        valores: Vec::new(),
        novos,
        continuam,
        resolvidos,
        notas,
    }
}

/// Divide `tipo:pasta` (ex.: `bpa:C:\remessas`) no primeiro dois-pontos.
pub fn separar_pedido(pedido: &str) -> Result<(&str, &str), String> {
    match pedido.split_once(':') {
        Some((t, p)) if !t.is_empty() && !p.is_empty() => Ok((t, p)),
        _ => Err(format!(
            "--remessas \"{pedido}\" não está no formato tipo:pasta. Exemplo: --remessas bpa:C:\\remessas\\bpa (tipos: bpa, apac, raas, ciha)."
        )),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn aviso(chave: &str) -> Aviso {
        Aviso {
            origem: "painel".into(),
            chave: chave.into(),
            gravidade: "alerta".into(),
            titulo: chave.into(),
            orientacao: "x".into(),
        }
    }

    #[test]
    fn primeira_rodada_tudo_novo_e_segunda_so_o_que_apareceu() {
        let r1 = comparar(
            &Estado::default(),
            vec![aviso("a"), aviso("b"), aviso("a")],
            vec![],
        );
        assert_eq!(r1.novos.len(), 2, "repetido na mesma rodada conta uma vez");
        let ant = Estado {
            esquema: String::new(),
            chaves: r1.chaves(),
        };
        let r2 = comparar(&ant, vec![aviso("b"), aviso("c")], vec![]);
        assert_eq!(
            r2.novos
                .iter()
                .map(|a| a.chave.as_str())
                .collect::<Vec<_>>(),
            ["c"]
        );
        assert_eq!(r2.continuam.len(), 1);
        assert_eq!(r2.resolvidos, 1);
    }

    #[test]
    fn estado_ilegivel_vira_rodada_nova() {
        assert!(Estado::ler(Some("{quebrado")).chaves.is_empty());
        assert!(Estado::ler(None).chaves.is_empty());
        let c: BTreeSet<String> = ["k".to_string()].into();
        assert!(Estado::ler(Some(&Estado::json(&c))).chaves.contains("k"));
    }

    #[test]
    fn avisos_do_painel_leem_tipo_gravidade_e_texto() {
        let p =
            json!({"alertas":[{"tipo":"queda","gravidade":"atencao","texto":"Valor caiu 30%"}]});
        let v = avisos_do_painel(&p);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].chave, "painel|queda|Valor caiu 30%");
        assert!(avisos_do_painel(&json!({"disponivel":false})).is_empty());
    }

    #[test]
    fn pedido_de_remessa_aceita_letra_de_unidade() {
        assert_eq!(separar_pedido("bpa:C:\\x").unwrap(), ("bpa", "C:\\x"));
        assert!(separar_pedido("bpa").unwrap_err().contains("tipo:pasta"));
    }

    #[test]
    fn saida_em_texto_e_json_tem_o_que_fazer_e_o_esquema() {
        let r = comparar(&Estado::default(), vec![aviso("a")], vec!["nota".into()]);
        assert!(r.texto().contains("O que fazer"));
        let v: Value = serde_json::from_str(&r.json()).unwrap();
        assert_eq!(v["esquema"], ESQUEMA);
        assert_eq!(v["novos"][0]["chave"], "a");
    }

    #[test]
    fn valores_das_remessas_aparecem_no_json_e_no_texto_sem_virar_aviso() {
        let mut r = comparar(&Estado::default(), vec![], vec![]);
        r.valores.push(ValorArquivo {
            arquivo: "REM.TXT".into(),
            tipo: "bpa".into(),
            competencia: "202608".into(),
            total_ambulatorial: 123_456,
            total_hospitalar: 0,
            linhas_ignoradas: 1,
            apac_nao_verificadas: 2,
        });
        assert!(r.novos.is_empty());
        let j: serde_json::Value = serde_json::from_str(&r.json()).unwrap();
        assert_eq!(j["valores_das_remessas"][0]["total_ambulatorial"], 123_456);
        assert_eq!(j["valores_das_remessas"][0]["apac_nao_verificadas"], 2);
        assert!(r.texto().contains("2 APAC sem principal informado"));
        assert!(
            r.texto().contains("ambulatorial R$ 1234,56"),
            "{}",
            r.texto()
        );
    }
}
