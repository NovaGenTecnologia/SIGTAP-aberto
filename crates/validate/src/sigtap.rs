//! O que o SIGTAP da competência diz de cada procedimento, em forma que o motor entende.
//!
//! O motor de conferência não abre banco: quem chama (o aplicativo) monta esta referência a
//! partir do SIGTAP carregado, só para os procedimentos que o arquivo cita
//! ([`crate::cruzamento::codigos_de_procedimento`]).

use std::collections::{BTreeSet, HashMap, HashSet};

/// Regras de cobrança de um procedimento vigente na competência.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProcedimentoSigtap {
    /// Instrumentos de registro (`tb_registro`: 01 BPA-C, 02 BPA-I, 06 APAC principal...).
    pub registros: BTreeSet<String>,
    /// CBOs habilitados (`rl_procedimento_ocupacao`); vazio = o SIGTAP não restringe.
    pub cbos: BTreeSet<String>,
    /// CIDs permitidos (`rl_procedimento_cid`), sem ponto; vazio = o SIGTAP não restringe.
    pub cids: BTreeSet<String>,
    /// `tp_sexo` do procedimento: `b'M'`, `b'F'`; `None` quando é indiferente ou não se aplica.
    pub sexo: Option<u8>,
    /// Idade mínima e máxima em **meses**; `None` quando o SIGTAP diz "não se aplica" (9999).
    pub idade_min_meses: Option<u32>,
    pub idade_max_meses: Option<u32>,
    /// `qt_maxima_execucao`: quantidade máxima por execução; `None` quando é 9999 (não se aplica).
    pub qt_maxima: Option<u32>,
    /// Atributos complementares (`rl_procedimento_detalhe.co_detalhe`: `009`, `012`, `021`...).
    pub atributos: BTreeSet<String>,
}

/// Procedimentos vigentes de uma competência do SIGTAP que o arquivo cita.
/// Um código ausente do mapa significa "não existe ou não está vigente nessa competência".
#[derive(Debug, Clone, Default)]
pub struct ReferenciaSigtap {
    /// `AAAAMM` da competência do SIGTAP consultada.
    pub competencia: String,
    pub procedimentos: HashMap<String, ProcedimentoSigtap>,
    /// Pares incompatíveis (`rl_procedimento_compativel.tp_compatibilidade = 2`), nos dois
    /// sentidos, só entre procedimentos que o arquivo cita.
    pub incompativeis: HashSet<ParCompat>,
    /// Pares com exceção registrada em `rl_excecao_compatibilidade`: não são cobrados
    /// (o SIGTAP não descreve oficialmente a condição da exceção).
    pub excecoes: HashSet<ParCompat>,
    /// `rl_procedimento_compativel.qt_permitida` (> 0) dos pares compatíveis (tipos 1 e 3), só
    /// no sentido principal → compatível e só entre procedimentos que o arquivo cita.
    pub qt_permitida: HashMap<ParCompat, u32>,
}

/// `(procedimento A, registro de A, procedimento B, registro de B)`.
pub type ParCompat = (String, String, String, String);
