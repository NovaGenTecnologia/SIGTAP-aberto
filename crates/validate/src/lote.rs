//! Conferência de várias remessas de uma vez: resumo por arquivo e por regra, para rotina do
//! hospital (JSON estável) ou leitura no terminal. Como o relatório de um arquivo, nunca traz
//! valor de campo: só nome do arquivo, regra, contagens e competência.

use crate::regras::{Estado, Severidade};
use crate::relatorio::Relatorio;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write;

/// Versão do esquema da saída JSON; só muda com quebra de compatibilidade.
pub const ESQUEMA_JSON: &str = "sigtap-aberto/lote/1";

/// Uma regra dentro de um arquivo.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RegraNoArquivo {
    pub regra: &'static str,
    pub severidade: Severidade,
    pub titulo: &'static str,
    pub ocorrencias: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ArquivoDoLote {
    /// Só o nome do arquivo, sem a pasta.
    pub arquivo: String,
    /// Preenchido quando o arquivo nem pôde ser lido (então não há contagens).
    pub erro_de_leitura: Option<String>,
    pub leiaute: Option<String>,
    pub competencia: Option<String>,
    pub linhas: usize,
    pub erros: usize,
    pub advertencias: usize,
    pub informacoes: usize,
    pub sem_erros: bool,
    pub regras: Vec<RegraNoArquivo>,
}

/// Uma regra somada entre os arquivos do lote.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RegraNoLote {
    pub regra: &'static str,
    pub severidade: Severidade,
    pub estado: Estado,
    pub titulo: &'static str,
    pub orientacao: &'static str,
    /// Em quantos arquivos a regra apareceu.
    pub arquivos: usize,
    pub ocorrencias: usize,
}

#[derive(Debug, Clone, Serialize, Default, PartialEq, Eq)]
pub struct Totais {
    pub arquivos: usize,
    pub arquivos_sem_erros: usize,
    pub arquivos_com_erros: usize,
    pub arquivos_nao_lidos: usize,
    pub erros: usize,
    pub advertencias: usize,
    pub informacoes: usize,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Lote {
    pub arquivos: Vec<ArquivoDoLote>,
    por_regra: BTreeMap<&'static str, RegraNoLote>,
}

impl Lote {
    pub fn novo() -> Lote {
        Lote::default()
    }

    /// Junta o resultado de um arquivo: o relatório, ou o motivo de não ter sido lido.
    pub fn juntar(&mut self, arquivo: &str, resultado: Result<&Relatorio, String>) {
        let rel = match resultado {
            Ok(r) => r,
            Err(motivo) => {
                self.arquivos.push(ArquivoDoLote {
                    arquivo: arquivo.to_string(),
                    erro_de_leitura: Some(motivo),
                    leiaute: None,
                    competencia: None,
                    linhas: 0,
                    erros: 0,
                    advertencias: 0,
                    informacoes: 0,
                    sem_erros: false,
                    regras: Vec::new(),
                });
                return;
            }
        };
        let mut regras: BTreeMap<&'static str, RegraNoArquivo> = BTreeMap::new();
        for a in &rel.achados {
            let r = regras.entry(a.regra).or_insert(RegraNoArquivo {
                regra: a.regra,
                severidade: a.severidade,
                titulo: a.titulo,
                ocorrencias: 0,
            });
            r.ocorrencias += a.ocorrencias;
            let t = self.por_regra.entry(a.regra).or_insert(RegraNoLote {
                regra: a.regra,
                severidade: a.severidade,
                estado: a.estado,
                titulo: a.titulo,
                orientacao: a.orientacao,
                arquivos: 0,
                ocorrencias: 0,
            });
            t.ocorrencias += a.ocorrencias;
        }
        for id in regras.keys() {
            if let Some(t) = self.por_regra.get_mut(id) {
                t.arquivos += 1;
            }
        }
        self.arquivos.push(ArquivoDoLote {
            arquivo: arquivo.to_string(),
            erro_de_leitura: None,
            leiaute: Some(rel.leiaute.clone()),
            competencia: rel.competencia.clone(),
            linhas: rel.linhas,
            erros: rel.contar(Severidade::Erro),
            advertencias: rel.contar(Severidade::Advertencia),
            informacoes: rel.contar(Severidade::Informacao),
            sem_erros: rel.sem_erros(),
            regras: regras.into_values().collect(),
        });
    }

    /// Regras somadas, as mais graves e frequentes primeiro.
    pub fn por_regra(&self) -> Vec<&RegraNoLote> {
        let mut v: Vec<&RegraNoLote> = self.por_regra.values().collect();
        v.sort_by(|a, b| {
            b.severidade
                .cmp(&a.severidade)
                .then(b.ocorrencias.cmp(&a.ocorrencias))
                .then(a.regra.cmp(b.regra))
        });
        v
    }

    pub fn totais(&self) -> Totais {
        let mut t = Totais {
            arquivos: self.arquivos.len(),
            ..Default::default()
        };
        for a in &self.arquivos {
            if a.erro_de_leitura.is_some() {
                t.arquivos_nao_lidos += 1;
                continue;
            }
            if a.sem_erros {
                t.arquivos_sem_erros += 1;
            } else {
                t.arquivos_com_erros += 1;
            }
            t.erros += a.erros;
            t.advertencias += a.advertencias;
            t.informacoes += a.informacoes;
        }
        t
    }

    /// Nenhum arquivo com erro e nenhum que deixou de ser lido.
    pub fn sem_erros(&self) -> bool {
        let t = self.totais();
        t.arquivos_com_erros == 0 && t.arquivos_nao_lidos == 0
    }

    pub fn json(&self) -> String {
        #[derive(Serialize)]
        struct Saida<'a> {
            esquema: &'static str,
            totais: Totais,
            sem_erros: bool,
            arquivos: &'a [ArquivoDoLote],
            por_regra: Vec<&'a RegraNoLote>,
        }
        serde_json::to_string_pretty(&Saida {
            esquema: ESQUEMA_JSON,
            totais: self.totais(),
            sem_erros: self.sem_erros(),
            arquivos: &self.arquivos,
            por_regra: self.por_regra(),
        })
        .unwrap_or_else(|_| "{}".into())
    }

    pub fn texto(&self) -> String {
        let t = self.totais();
        let mut s = String::new();
        let _ = writeln!(
            s,
            "Conferência de {} arquivo(s): {} sem erros, {} com erros, {} não lido(s).",
            t.arquivos, t.arquivos_sem_erros, t.arquivos_com_erros, t.arquivos_nao_lidos
        );
        let _ = writeln!(
            s,
            "Erros: {}  |  Advertências: {}  |  Informações: {}\n",
            t.erros, t.advertencias, t.informacoes
        );
        let _ = writeln!(s, "Por arquivo:");
        for a in &self.arquivos {
            match &a.erro_de_leitura {
                Some(m) => {
                    let _ = writeln!(s, "  {}: NÃO LIDO. {m}", a.arquivo);
                }
                None => {
                    let _ = writeln!(
                        s,
                        "  {}: {} | competência {} | erros {} | advertências {} | informações {}",
                        a.arquivo,
                        a.leiaute.as_deref().unwrap_or("?"),
                        a.competencia.as_deref().unwrap_or("não identificada"),
                        a.erros,
                        a.advertencias,
                        a.informacoes
                    );
                }
            }
        }
        let regras = self.por_regra();
        if regras.is_empty() {
            let _ = writeln!(s, "\nNenhuma regra disparou nos arquivos lidos.");
        } else {
            let _ = writeln!(s, "\nPor regra (somando os arquivos):");
            for r in regras {
                let _ = writeln!(
                    s,
                    "  [{}] {} ({}): {} ocorrência(s) em {} arquivo(s){}\n      O que fazer: {}",
                    r.severidade.rotulo().to_uppercase(),
                    r.regra,
                    r.titulo,
                    r.ocorrencias,
                    r.arquivos,
                    if r.estado == Estado::NaoConfirmada {
                        " [regra não confirmada]"
                    } else {
                        ""
                    },
                    r.orientacao
                );
            }
        }
        s
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::regra;
    use crate::relatorio::Achado;

    fn rel(id: &str, ocorr: usize) -> Relatorio {
        let mut a = Achado::novo(regra(id));
        a.ocorrencias = ocorr;
        Relatorio {
            leiaute: "BPA".into(),
            competencia: Some("202608".into()),
            linhas: 10,
            achados: vec![a],
        }
    }

    #[test]
    fn soma_por_regra_e_resume_por_arquivo() {
        let (a, b) = (rel("CTL-001", 1), rel("CTL-001", 2));
        let vazio = Relatorio {
            leiaute: "BPA".into(),
            competencia: None,
            linhas: 3,
            achados: vec![],
        };
        let mut l = Lote::novo();
        l.juntar("a.txt", Ok(&a));
        l.juntar("b.txt", Ok(&b));
        l.juntar("c.txt", Ok(&vazio));
        l.juntar("d.txt", Err("não consegui ler".into()));
        let t = l.totais();
        assert_eq!(
            (
                t.arquivos,
                t.arquivos_sem_erros,
                t.arquivos_com_erros,
                t.arquivos_nao_lidos
            ),
            (4, 1, 2, 1)
        );
        assert_eq!(t.erros, 3);
        assert!(!l.sem_erros());
        let r = l.por_regra();
        assert_eq!(r.len(), 1);
        assert_eq!((r[0].ocorrencias, r[0].arquivos), (3, 2));
        let j: serde_json::Value = serde_json::from_str(&l.json()).unwrap();
        assert_eq!(j["esquema"], ESQUEMA_JSON);
        assert_eq!(j["arquivos"].as_array().unwrap().len(), 4);
        assert_eq!(j["arquivos"][3]["erro_de_leitura"], "não consegui ler");
        let txt = l.texto();
        assert!(
            txt.contains("NÃO LIDO") && txt.contains("2 arquivo(s)"),
            "{txt}"
        );
    }

    #[test]
    fn lote_so_com_arquivos_limpos_nao_tem_erro() {
        let vazio = Relatorio {
            leiaute: "APAC".into(),
            competencia: Some("202608".into()),
            linhas: 3,
            achados: vec![],
        };
        let mut l = Lote::novo();
        l.juntar("x.txt", Ok(&vazio));
        assert!(l.sem_erros());
        assert!(l.texto().contains("Nenhuma regra disparou"));
    }
}
