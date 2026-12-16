//! Relatório da conferência. Nunca contém valor de campo: só linha, posição, campo e regra.

use crate::regras::{Estado, Regra, Severidade};
use serde::Serialize;
use std::fmt::Write;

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
