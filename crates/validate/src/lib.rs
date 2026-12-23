//! Conferência pré-envio.
//!
//! Fronteira: leiautes de remessa (BPA, APAC, RAAS, CIHA; depois AIH, TISS) como manifestos
//! de dados e regras em tabela (severidade, mensagem, MOTERRO, estado "não confirmada").
//! Arquivo do hospital só na máquina local; **nenhum valor de paciente entra em achado,
//! relatório ou log**: o relatório cita linha, posição, campo e regra, nunca o conteúdo.
//!
//! Etapas:
//! 1. [`manifesto`]: leiautes oficiais lidos de TOML (posições vêm do PDF do DATASUS).
//! 2. [`regras`]: catálogo de regras com severidade, orientação e estado de prova.
//! 3. [`conferir`]: aplica manifesto e regras a um arquivo e devolve um [`relatorio::Relatorio`].

pub mod ciha;
pub mod cnes;
pub mod conferir;
pub mod criticas;
pub mod cruzamento;
pub mod lote;
pub mod manifesto;
pub mod producao;
pub mod regras;
pub mod relatorio;
pub mod sigtap;
pub mod verificadores;

pub use ciha::{LeiauteCiha, conferir_ciha, parece_ciha};
pub use cnes::{ReferenciaCnes, UnidadeCnes};
pub use conferir::{
    competencia_do_cabecalho, conferir, conferir_com_cnes, conferir_com_sigtap, conferir_completo,
};
pub use criticas::CriticaOficial;
pub use cruzamento::{SecundariosDaApac, producao_por_procedimento, secundarios_por_principal};
pub use lote::Lote;
pub use manifesto::{Leiaute, ManifestoInvalido};
pub use producao::{HistoricoUnidade, ReferenciaProducao};
pub use regras::{Estado, Regra, Severidade};
pub use relatorio::{Achado, Comparacao, Diferenca, Relatorio};
pub use sigtap::{ProcedimentoSigtap, ReferenciaSigtap};
