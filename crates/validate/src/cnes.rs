//! O que o CNES diz das unidades que o arquivo cita, em forma que o motor entende.
//!
//! Como o SIGTAP, o motor não abre banco: o aplicativo monta [`ReferenciaCnes`] só para os
//! CNES e os pares (CNES, procedimento) do arquivo ([`pares_do_arquivo`]).
//! Regras `CNE-*`, todas não confirmadas. Nenhum valor de paciente entra aqui.

use crate::conferir::{Acum, aparar, valor};
use crate::manifesto::{Leiaute, Papel, Registro};
use std::collections::{BTreeSet, HashMap};

/// O que o CNES carregado diz de uma unidade.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnidadeCnes {
    /// CBOs dos profissionais cadastrados na unidade; `None` = profissionais não carregados
    /// (não dá para dizer nada do CBO).
    pub cbos: Option<BTreeSet<String>>,
    /// Aptidão (habilitação e serviço/classificação) por procedimento; ausente = não avaliada.
    pub aptidao: HashMap<String, bool>,
}

/// Unidades do CNES carregado que o arquivo cita. CNES ausente do mapa = não consta no CNES
/// carregado.
#[derive(Debug, Clone, Default)]
pub struct ReferenciaCnes {
    /// `AAAAMM` do CNES consultado.
    pub competencia: String,
    pub unidades: HashMap<String, UnidadeCnes>,
}

/// CNES distintos e pares (CNES, procedimento) que o arquivo cita, para o aplicativo buscar.
pub fn pares_do_arquivo(
    leiaute: &Leiaute,
    dados: &[u8],
) -> (BTreeSet<String>, BTreeSet<(String, String)>) {
    let (mut cnes, mut pares) = (BTreeSet::new(), BTreeSet::new());
    for linha in dados.split(|b| *b == b'\n') {
        let linha = linha.strip_suffix(b"\r").unwrap_or(linha);
        let Some(id) = linha.get(..2) else { continue };
        let Some(reg) = leiaute
            .registros
            .iter()
            .find(|r| r.id.as_bytes() == id && !r.instrumentos.is_empty())
        else {
            continue;
        };
        let Some(c) = campo_cnes(reg, linha) else {
            continue;
        };
        if let Some(p) = procedimento(reg, linha) {
            pares.insert((c.clone(), p));
        }
        cnes.insert(c);
    }
    (cnes, pares)
}

fn campo_cnes(reg: &Registro, linha: &[u8]) -> Option<String> {
    let c = reg.campos.iter().find(|c| c.papel == Some(Papel::Cnes))?;
    texto_numerico(valor(linha, c), 7)
}

fn procedimento(reg: &Registro, linha: &[u8]) -> Option<String> {
    let c = reg
        .campos
        .iter()
        .find(|c| c.papel == Some(Papel::Procedimento))?;
    texto_numerico(valor(linha, c), 10)
}

fn texto_numerico(v: &[u8], tam: usize) -> Option<String> {
    let t = aparar(v);
    (t.len() == tam && t.iter().all(u8::is_ascii_digit))
        .then(|| String::from_utf8_lossy(t).into_owned())
}

/// Cruza uma linha de produção com o CNES (CNE-001 a CNE-003).
pub(crate) fn cruzar(reg: &Registro, linha: &[u8], n: usize, cnes: &ReferenciaCnes, ac: &mut Acum) {
    if reg.instrumentos.is_empty() {
        return;
    }
    let Some(cc) = reg.campos.iter().find(|c| c.papel == Some(Papel::Cnes)) else {
        return;
    };
    let Some(codigo) = campo_cnes(reg, linha) else {
        return;
    };
    let Some(u) = cnes.unidades.get(&codigo) else {
        ac.marcar("CNE-001", Some(reg), Some(cc), Some(n), None);
        return;
    };
    if let Some(p) = procedimento(reg, linha)
        && u.aptidao.get(&p) == Some(&false)
    {
        ac.marcar("CNE-002", Some(reg), Some(cc), Some(n), None);
    }
    if let (Some(cbos), Some(c)) = (
        &u.cbos,
        reg.campos.iter().find(|c| c.papel == Some(Papel::Cbo)),
    ) {
        let v = aparar(valor(linha, c));
        if !v.is_empty() && !cbos.iter().any(|x| x.as_bytes() == v) {
            ac.marcar("CNE-003", Some(reg), Some(c), Some(n), None);
        }
    }
}
