//! Histórico de produção da unidade (regras `PRO-*`): avisa quando a unidade não produziu o
//! procedimento nos meses de SIA carregados antes da competência do arquivo.
//!
//! Como o SIGTAP e o CNES, o motor não abre banco: o aplicativo monta [`ReferenciaProducao`]
//! só para as unidades do arquivo ([`crate::cnes::pares_do_arquivo`]). É informação, nunca
//! erro nem advertência, e nasce não confirmada. Nenhum valor de paciente entra aqui.

use crate::conferir::{Acum, aparar, valor};
use crate::manifesto::{Papel, Registro};
use crate::sigtap::ReferenciaSigtap;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Meses que a conferência gostaria de consultar antes da competência do arquivo.
pub const MESES_DA_JANELA: usize = 12;

/// Menos meses com produção da unidade que isto: a unidade é tratada como nova e o programa
/// só explica (`PRO-000`), em vez de listar procedimento por procedimento.
pub const MIN_MESES_COM_PRODUCAO: usize = 3;

/// O que a produção do SIA carregada diz de uma unidade na janela consultada.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HistoricoUnidade {
    /// Competências (`AAAAMM`) da janela que têm SIA carregado, em ordem.
    pub meses_consultados: Vec<String>,
    /// Em quantos desses meses a unidade produziu alguma coisa.
    pub meses_com_producao: usize,
    /// Procedimentos (10 dígitos) que a unidade produziu nesses meses.
    pub procedimentos: HashSet<String>,
}

/// Unidades do arquivo que aparecem na produção carregada. Unidade ausente do mapa = sem
/// produção dela nos meses consultados.
#[derive(Debug, Clone, Default)]
pub struct ReferenciaProducao {
    pub unidades: HashMap<String, HistoricoUnidade>,
}

type Pares = BTreeMap<(String, String), usize>;

/// Guarda o par (CNES, procedimento) da linha, com a primeira linha em que apareceu.
pub(crate) fn coletar(reg: &Registro, linha: &[u8], n: usize, pares: &mut Pares) {
    if reg.instrumentos.is_empty() {
        return;
    }
    let texto = |papel: Papel, tam: usize| {
        let c = reg.campos.iter().find(|c| c.papel == Some(papel))?;
        let t = aparar(valor(linha, c));
        (t.len() == tam && t.iter().all(u8::is_ascii_digit))
            .then(|| String::from_utf8_lossy(t).into_owned())
    };
    if let (Some(c), Some(p)) = (texto(Papel::Cnes, 7), texto(Papel::Procedimento, 10)) {
        pares.entry((c, p)).or_insert(n);
    }
}

fn faixa(meses: &[String]) -> String {
    match (meses.first(), meses.last()) {
        (Some(a), Some(b)) if a != b => format!("{a} a {b}"),
        (Some(a), _) => a.clone(),
        _ => String::new(),
    }
}

fn lista(itens: &[String], max: usize) -> String {
    let mut s = itens
        .iter()
        .take(max)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if itens.len() > max {
        s.push_str(&format!(" e mais {}", itens.len() - max));
    }
    s
}

/// Emite `PRO-000` (um aviso só, explicando) e `PRO-001` (um item por procedimento).
pub(crate) fn avisar(
    pares: &Pares,
    referencia: &ReferenciaProducao,
    sigtap: Option<&ReferenciaSigtap>,
    ac: &mut Acum,
) {
    let cnes: BTreeSet<&String> = pares.keys().map(|(c, _)| c).collect();
    let (mut sem_historico, mut pouco) = (Vec::new(), Vec::new());
    let mut conferiveis: BTreeSet<&String> = BTreeSet::new();
    for c in cnes {
        match referencia.unidades.get(c) {
            None => sem_historico.push(c.clone()),
            Some(h) if h.meses_com_producao < MIN_MESES_COM_PRODUCAO => {
                pouco.push(format!(
                    "{c} ({} de {})",
                    h.meses_com_producao,
                    h.meses_consultados.len()
                ));
            }
            Some(_) => {
                conferiveis.insert(c);
            }
        }
    }
    if !sem_historico.is_empty() || !pouco.is_empty() {
        let mut partes = Vec::new();
        if !sem_historico.is_empty() {
            partes.push(format!(
                "sem produção no SIA carregado nos meses consultados: {}",
                lista(&sem_historico, 8)
            ));
        }
        if !pouco.is_empty() {
            partes.push(format!(
                "com produção em menos de {MIN_MESES_COM_PRODUCAO} meses (meses com produção de meses consultados): {}",
                lista(&pouco, 8)
            ));
        }
        let primeira = pares
            .iter()
            .find(|((c, _), _)| {
                sem_historico.contains(c) || pouco.iter().any(|p| p.starts_with(c.as_str()))
            })
            .map(|(_, n)| *n);
        ac.marcar(
            "PRO-000",
            None,
            None,
            primeira,
            Some(format!(
                "unidades {}. Não dá para dizer se o procedimento é novo para elas",
                partes.join("; ")
            )),
        );
    }

    // Procedimento -> unidades que não o produziram.
    let mut por_proc: BTreeMap<&String, Vec<&String>> = BTreeMap::new();
    let mut primeira_linha: HashMap<&String, usize> = HashMap::new();
    for ((c, p), n) in pares {
        if !conferiveis.contains(c) {
            continue;
        }
        if sigtap.is_some_and(|s| !s.procedimentos.contains_key(p)) {
            continue; // já é SIG-001
        }
        let h = &referencia.unidades[c];
        if !h.procedimentos.contains(p) {
            por_proc.entry(p).or_default().push(c);
            let e = primeira_linha.entry(p).or_insert(*n);
            *e = (*e).min(*n);
        }
    }
    if por_proc.is_empty() {
        return;
    }
    let (mut menor, mut todos): (usize, BTreeSet<&String>) = (usize::MAX, BTreeSet::new());
    for cs in por_proc.values() {
        for c in cs {
            let h = &referencia.unidades[*c];
            menor = menor.min(h.meses_consultados.len());
            todos.extend(h.meses_consultados.iter());
        }
    }
    let todos: Vec<String> = todos.into_iter().cloned().collect();
    let incompleto = if menor < MESES_DA_JANELA {
        format!(
            "; só {menor} dos {MESES_DA_JANELA} meses estão carregados, então o procedimento pode ter sido produzido antes"
        )
    } else {
        String::new()
    };
    let itens: Vec<String> = por_proc
        .iter()
        .map(|(p, cs)| {
            if cs.len() == 1 {
                format!("{p} (CNES {})", cs[0])
            } else {
                format!("{p} ({} unidades)", cs.len())
            }
        })
        .collect();
    let detalhe = format!(
        "meses consultados: {menor} de {MESES_DA_JANELA} ({}){incompleto}. Procedimentos: {}",
        faixa(&todos),
        lista(&itens, 10)
    );
    for (p, cs) in &por_proc {
        for _ in cs {
            ac.marcar(
                "PRO-001",
                None,
                None,
                Some(primeira_linha[p]),
                Some(detalhe.clone()),
            );
        }
    }
}
