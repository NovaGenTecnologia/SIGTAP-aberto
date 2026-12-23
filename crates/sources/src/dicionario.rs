//! Dicionário de campos de produção (SIA PA, SIH RD): descrição curta de cada campo, lida do manifesto
//! `dicionario_campos.toml`. Só entra campo com significado em documento oficial; sem descrição inventada.

use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Entrada {
    pub tipo: String,
    pub campo: String,
    pub descricao: String,
    pub fonte: String,
}

#[derive(Debug, Deserialize)]
struct Arquivo {
    campo: Vec<Entrada>,
}

#[derive(Debug)]
pub struct Dicionario {
    por_campo: HashMap<String, Entrada>,
}

impl Dicionario {
    /// Dicionário embutido no programa (manifesto `dicionario_campos.toml`).
    pub fn embutido() -> Result<Self, String> {
        Self::de_texto(include_str!("../manifestos/dicionario_campos.toml"))
    }

    pub fn de_texto(texto: &str) -> Result<Self, String> {
        let a: Arquivo = toml::from_str(texto).map_err(|e| {
            format!("O dicionário de campos não pôde ser lido ({e}). Reinstale o programa.")
        })?;
        let mut por_campo = HashMap::new();
        for e in a.campo {
            let chave = e.campo.to_ascii_uppercase();
            if por_campo.insert(chave.clone(), e).is_some() {
                return Err(format!(
                    "O dicionário de campos repete o campo {chave}. Reinstale o programa."
                ));
            }
        }
        Ok(Self { por_campo })
    }

    /// Descrição do campo (sem diferenciar maiúsculas), ou `None` se não houver fonte oficial para ele.
    pub fn descricao(&self, campo: &str) -> Option<&Entrada> {
        self.por_campo.get(&campo.to_ascii_uppercase())
    }

    pub fn len(&self) -> usize {
        self.por_campo.len()
    }

    pub fn is_empty(&self) -> bool {
        self.por_campo.is_empty()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn manifesto_embutido_le_e_tem_fonte_em_todas_as_entradas() {
        let d = Dicionario::embutido().unwrap();
        assert!(d.len() > 30);
        for e in d.por_campo.values() {
            assert!(
                !e.descricao.trim().is_empty() && !e.fonte.trim().is_empty(),
                "{}",
                e.campo
            );
            assert!(e.tipo == "PA" || e.tipo == "RD", "{}", e.campo);
        }
    }

    #[test]
    fn campo_sem_significado_publicado_fica_sem_descricao() {
        let d = Dicionario::embutido().unwrap();
        assert!(d.descricao("PA_FLER").is_none());
        assert!(d.descricao("pa_indica").is_some());
    }

    #[test]
    fn campo_repetido_e_recusado() {
        let t = "[[campo]]\ntipo=\"PA\"\ncampo=\"X\"\ndescricao=\"a\"\nfonte=\"f\"\n[[campo]]\ntipo=\"PA\"\ncampo=\"x\"\ndescricao=\"b\"\nfonte=\"f\"\n";
        assert!(Dicionario::de_texto(t).unwrap_err().contains("repete"));
    }
}
