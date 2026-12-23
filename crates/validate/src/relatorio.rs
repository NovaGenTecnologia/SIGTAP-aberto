//! Relatório da conferência. Nunca contém valor de campo: só linha, posição, campo e regra.

use crate::regras::{Estado, Regra, Severidade};
use serde::Serialize;
use std::fmt::Write;

/// Versão do esquema da saída JSON; só muda com quebra de compatibilidade.
pub const ESQUEMA_JSON: &str = "sigtap-aberto/conferencia/1";

/// Um grupo de ocorrências da mesma regra no mesmo campo.
#[derive(Debug, Clone, Serialize)]
pub struct Achado {
    pub regra: &'static str,
    pub severidade: Severidade,
    pub estado: Estado,
    pub titulo: &'static str,
    pub orientacao: &'static str,
    pub moterro: Option<&'static str>,
    /// Críticas oficiais (ex.: ANS) que costumam corresponder à regra. Apoio, não prova.
    pub criticas: Vec<crate::criticas::CriticaOficial>,
    /// Tipo de linha (registro), quando se aplica.
    pub registro: Option<String>,
    /// Campo e posição (`nome (ini-fim)`), quando se aplica.
    pub campo: Option<String>,
    pub ocorrencias: usize,
    /// Até 5 números de linha (a partir de 1) para o faturista achar o problema.
    pub exemplos: Vec<usize>,
    /// Números e contagens sem dado pessoal (ex.: controle esperado e informado).
    pub detalhe: Option<String>,
}

impl Achado {
    pub fn novo(regra: &'static Regra) -> Achado {
        Achado {
            regra: regra.id,
            severidade: regra.severidade,
            estado: regra.estado,
            titulo: regra.titulo,
            orientacao: regra.orientacao,
            moterro: regra.moterro,
            criticas: crate::criticas::da_regra(regra.id),
            registro: None,
            campo: None,
            ocorrencias: 0,
            exemplos: Vec::new(),
            detalhe: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Relatorio {
    pub leiaute: String,
    pub competencia: Option<String>,
    pub linhas: usize,
    pub achados: Vec<Achado>,
}

impl Relatorio {
    pub fn contar(&self, s: Severidade) -> usize {
        self.achados
            .iter()
            .filter(|a| a.severidade == s)
            .map(|a| a.ocorrencias)
            .sum()
    }

    /// Sem nenhum erro: o arquivo pode seguir (advertências ainda merecem revisão).
    pub fn sem_erros(&self) -> bool {
        self.contar(Severidade::Erro) == 0
    }

    /// JSON estável para rotinas do hospital (agendador de tarefas). Esquema versionado em
    /// `docs/cli-json.md`; só números de linha, campo e regra, nunca valor do arquivo.
    pub fn json(&self) -> String {
        #[derive(Serialize)]
        struct Saida<'a> {
            esquema: &'static str,
            leiaute: &'a str,
            competencia: Option<&'a str>,
            linhas: usize,
            erros: usize,
            advertencias: usize,
            informacoes: usize,
            sem_erros: bool,
            achados: &'a [Achado],
        }
        let s = Saida {
            esquema: ESQUEMA_JSON,
            leiaute: &self.leiaute,
            competencia: self.competencia.as_deref(),
            linhas: self.linhas,
            erros: self.contar(Severidade::Erro),
            advertencias: self.contar(Severidade::Advertencia),
            informacoes: self.contar(Severidade::Informacao),
            sem_erros: self.sem_erros(),
            achados: &self.achados,
        };
        serde_json::to_string_pretty(&s).unwrap_or_else(|_| "{}".into())
    }

    /// Texto para tela ou terminal.
    pub fn texto(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "Conferência pré-envio: {}", self.leiaute);
        let _ = writeln!(
            s,
            "Competência: {}  |  Linhas: {}",
            self.competencia.as_deref().unwrap_or("não identificada"),
            self.linhas
        );
        let _ = writeln!(
            s,
            "Erros: {}  |  Advertências: {}  |  Informações: {}\n",
            self.contar(Severidade::Erro),
            self.contar(Severidade::Advertencia),
            self.contar(Severidade::Informacao)
        );
        if self.achados.is_empty() {
            let _ = writeln!(s, "Nada encontrado pelas regras desta versão.");
        }
        for a in &self.achados {
            let _ = write!(
                s,
                "[{}] {} ({})",
                a.severidade.rotulo().to_uppercase(),
                a.regra,
                a.titulo
            );
            let _ = writeln!(s);
            let mut onde = Vec::new();
            if let Some(r) = &a.registro {
                onde.push(format!("linha tipo {r}"));
            }
            if let Some(c) = &a.campo {
                onde.push(format!("campo {c}"));
            }
            onde.push(format!("{} ocorrência(s)", a.ocorrencias));
            if !a.exemplos.is_empty() {
                let ex: Vec<String> = a.exemplos.iter().map(|n| n.to_string()).collect();
                onde.push(format!("linhas {}", ex.join(", ")));
            }
            let _ = writeln!(s, "  Onde: {}", onde.join("; "));
            if let Some(d) = &a.detalhe {
                let _ = writeln!(s, "  Detalhe: {d}");
            }
            let _ = writeln!(s, "  O que fazer: {}", a.orientacao);
            if let Some(m) = a.moterro {
                let _ = writeln!(s, "  Código oficial (MOTERRO): {m}");
            }
            for c in &a.criticas {
                let _ = writeln!(
                    s,
                    "  Crítica oficial {} {} ({}): {}",
                    c.fonte_nome, c.codigo, c.grau, c.descricao
                );
            }
            if a.estado == Estado::NaoConfirmada {
                let _ = writeln!(
                    s,
                    "  Regra não confirmada: vem do leiaute oficial, sem rejeição real provada."
                );
            }
            let _ = writeln!(s);
        }
        s
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn json_tem_esquema_versionado_e_so_campos_esperados() {
        let mut a = Achado::novo(&crate::regras::CATALOGO[0]);
        a.ocorrencias = 2;
        a.exemplos = vec![3, 7];
        let r = Relatorio {
            leiaute: "BPA".into(),
            competencia: Some("202609".into()),
            linhas: 10,
            achados: vec![a],
        };
        let v: serde_json::Value = serde_json::from_str(&r.json()).unwrap();
        assert_eq!(v["esquema"], ESQUEMA_JSON);
        assert_eq!(v["linhas"], 10);
        assert_eq!(v["competencia"], "202609");
        assert_eq!(v["achados"][0]["ocorrencias"], 2);
        assert_eq!(v["achados"][0]["exemplos"], serde_json::json!([3, 7]));
        let total = v["erros"].as_u64().unwrap()
            + v["advertencias"].as_u64().unwrap()
            + v["informacoes"].as_u64().unwrap();
        assert_eq!(total, 2);
        assert_eq!(v["sem_erros"], v["erros"] == 0);
    }

    #[test]
    fn json_sem_competencia_vira_null() {
        let r = Relatorio {
            leiaute: "TISS".into(),
            competencia: None,
            linhas: 0,
            achados: vec![],
        };
        let v: serde_json::Value = serde_json::from_str(&r.json()).unwrap();
        assert!(v["competencia"].is_null());
        assert_eq!(v["sem_erros"], true);
    }
}
