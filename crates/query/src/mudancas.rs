//! "O que mudou": diferença entre duas competências carregadas, por tabela, com inclusões,
//! exclusões e alterações pareadas pela chave natural (manifesto de chaves).

use crate::ficha::{Linha, LinhaBruta};
use crate::util::{self, ColunaLeiaute, ident, ident_vig, texto};
use crate::{Consulta, ErroConsulta};
use rusqlite::types::Value;
use sa_core::Competencia;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

/// Limite padrão de itens detalhados por tabela.
pub const LIMITE_ITENS: usize = 300;

/// Uma inclusão, exclusão ou alteração.
#[derive(Debug, Clone, Serialize)]
pub struct ItemMudanca {
    /// `incluido`, `excluido` ou `alterado`.
    pub tipo: &'static str,
    /// Valores da chave natural (vazio para tabelas sem chave natural).
    pub chave: BTreeMap<String, String>,
    pub antes: Option<Linha>,
    pub depois: Option<Linha>,
    /// Colunas com valor diferente (só em `alterado`).
    pub campos_alterados: Vec<String>,
}

/// Mudanças de uma tabela.
#[derive(Debug, Clone, Serialize)]
pub struct MudancaTabela {
    pub tabela: String,
    pub presente_antes: bool,
    pub presente_depois: bool,
    pub incluidos: usize,
    pub excluidos: usize,
    pub alterados: usize,
    pub itens: Vec<ItemMudanca>,
    /// Posição do primeiro item de `itens` na lista completa da tabela.
    pub desde: usize,
    /// Itens não detalhados depois de `itens` (por causa do limite).
    pub itens_omitidos: usize,
}

/// Resultado de "o que mudou".
#[derive(Debug, Clone, Serialize)]
pub struct Mudancas {
    pub de: String,
    pub para: String,
    pub tabelas: Vec<MudancaTabela>,
}

/// Linha de conteúdo com todas as colunas do banco (união de leiautes).
pub(crate) struct Conteudo {
    pub(crate) qtd: i64,
    /// Coluna → valor.
    pub(crate) valores: BTreeMap<String, Value>,
}

/// Colunas de origem da tabela no banco (união de todos os leiautes).
pub(crate) fn colunas_do_banco(
    conn: &rusqlite::Connection,
    tabela: &str,
) -> Result<Vec<String>, ErroConsulta> {
    let mut st = conn.prepare_cached("SELECT name FROM pragma_table_info(?1) ORDER BY cid")?;
    let v = st
        .query_map([tabela], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(v.into_iter().filter(|c| !c.starts_with("sa_")).collect())
}

/// Chave natural de uma linha (texto dos valores das colunas da chave).
pub(crate) fn chave_de(chave: &[String], valores: &BTreeMap<String, Value>) -> Vec<String> {
    chave
        .iter()
        .map(|c| valores.get(c).map(texto).unwrap_or_default())
        .collect()
}

/// Colunas cujos valores diferem.
pub(crate) fn diferentes(a: &BTreeMap<String, Value>, b: &BTreeMap<String, Value>) -> Vec<String> {
    let cols: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    cols.into_iter()
        .filter(|c| a.get(*c) != b.get(*c))
        .cloned()
        .collect()
}

/// Pareia exclusões e inclusões pela chave: mesma chave = alteração.
pub(crate) fn parear<T>(
    excluidos: Vec<(Vec<String>, T)>,
    incluidos: Vec<(Vec<String>, T)>,
    com_chave: bool,
) -> Vec<(Vec<String>, Option<T>, Option<T>)> {
    let mut por: BTreeMap<Vec<String>, (Vec<T>, Vec<T>)> = BTreeMap::new();
    for (k, x) in excluidos {
        por.entry(if com_chave { k } else { Vec::new() })
            .or_default()
            .0
            .push(x);
    }
    let mut saida = Vec::new();
    for (k, x) in incluidos {
        por.entry(if com_chave { k } else { Vec::new() })
            .or_default()
            .1
            .push(x);
    }
    for (k, (ex, inc)) in por {
        if !com_chave {
            saida.extend(ex.into_iter().map(|e| (k.clone(), Some(e), None)));
            saida.extend(inc.into_iter().map(|i| (k.clone(), None, Some(i))));
            continue;
        }
        let mut ex = ex.into_iter();
        let mut inc = inc.into_iter();
        loop {
            match (ex.next(), inc.next()) {
                (None, None) => break,
                (a, b) => saida.push((k.clone(), a, b)),
            }
        }
    }
    saida
}

/// Diferença de vigência entre duas competências, sem varrer o histórico inteiro:
/// devolve (saíram, entraram) = (vigentes em `a` e não em `b`, vigentes em `b` e não em `a`).
///
/// Um intervalo vigente nos dois extremos cobre todos os meses entre eles; por isso só
/// interessam os intervalos que começam ou terminam entre `a` e `b` (índices `vig_ini` e
/// `vig_fim`). O `NOT EXISTS` cobre o caso raro de o mesmo conteúdo ter dois intervalos.
pub(crate) fn diferenca_vigencia(
    conn: &rusqlite::Connection,
    tabela: &str,
    a: i64,
    b: i64,
) -> Result<(Vec<i64>, Vec<i64>), ErroConsulta> {
    if a == b {
        return Ok((Vec::new(), Vec::new()));
    }
    let v = ident_vig(tabela)?;
    let (lo, hi) = (a.min(b), a.max(b));
    // Vigentes em `lo` e não em `hi`: terminam em [lo, hi).
    let mut st = conn.prepare_cached(&format!(
        "SELECT DISTINCT x.sa_id FROM {v} x
         WHERE x.vig_fim >= ?1 AND x.vig_fim < ?2 AND x.vig_ini <= ?1
           AND NOT EXISTS (SELECT 1 FROM {v} y
                           WHERE y.sa_id = x.sa_id AND y.vig_fim >= ?2 AND y.vig_ini <= ?2)
         ORDER BY x.sa_id"
    ))?;
    let so_lo = st
        .query_map([lo, hi], |r| r.get::<_, i64>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    // Vigentes em `hi` e não em `lo`: começam em (lo, hi].
    let mut st = conn.prepare_cached(&format!(
        "SELECT DISTINCT x.sa_id FROM {v} x
         WHERE x.vig_ini > ?1 AND x.vig_ini <= ?2 AND x.vig_fim >= ?2
           AND NOT EXISTS (SELECT 1 FROM {v} y
                           WHERE y.sa_id = x.sa_id AND y.vig_fim >= ?1 AND y.vig_ini <= ?1)
         ORDER BY x.sa_id"
    ))?;
    let so_hi = st
        .query_map([lo, hi], |r| r.get::<_, i64>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(if a < b {
        (so_lo, so_hi)
    } else {
        (so_hi, so_lo)
    })
}

impl Consulta {
    /// Lê conteúdos por `sa_id` com todas as colunas do banco.
    pub(crate) fn conteudos(
        &self,
        tabela: &str,
        ids: &[i64],
    ) -> Result<BTreeMap<i64, Conteudo>, ErroConsulta> {
        let cols = colunas_do_banco(self.conn(), tabela)?;
        let t = ident(tabela)?;
        let lista = cols
            .iter()
            .map(|c| ident(c).map(|i| format!("c.{i}")))
            .collect::<Result<Vec<_>, _>>()?;
        let mut st = self.conn().prepare_cached(&format!(
            "SELECT c.sa_id, c.sa_qtd{}{} FROM {t} c WHERE c.sa_id = ?1",
            if lista.is_empty() { "" } else { ", " },
            lista.join(", ")
        ))?;
        let mut m = BTreeMap::new();
        for id in ids {
            let (qtd, valores) = st.query_row([id], |r| {
                let mut vals = BTreeMap::new();
                for (i, c) in cols.iter().enumerate() {
                    vals.insert(c.clone(), r.get::<_, Value>(i + 2)?);
                }
                Ok((r.get::<_, i64>(1)?, vals))
            })?;
            m.insert(*id, Conteudo { qtd, valores });
        }
        Ok(m)
    }

    /// Linha pronta para exibir com o leiaute da competência `seq`.
    pub(crate) fn linha_em(
        &self,
        seq: i64,
        presentes: &BTreeSet<String>,
        tabela: &str,
        c: &Conteudo,
        ignorar: Option<&str>,
    ) -> Result<Linha, ErroConsulta> {
        let cols: Vec<ColunaLeiaute> = util::colunas(self.conn(), seq, tabela)?;
        self.linha_com_colunas(seq, presentes, tabela, &cols, c, ignorar)
    }

    /// Como [`Self::linha_em`], com o leiaute já lido (evita uma consulta por linha).
    pub(crate) fn linha_com_colunas(
        &self,
        seq: i64,
        presentes: &BTreeSet<String>,
        tabela: &str,
        cols: &[ColunaLeiaute],
        c: &Conteudo,
        ignorar: Option<&str>,
    ) -> Result<Linha, ErroConsulta> {
        let bruta: LinhaBruta = (
            c.qtd,
            cols.iter()
                .map(|(n, _)| {
                    if n == util::COL_DT {
                        Value::Text(util::texto_competencia(seq))
                    } else {
                        c.valores.get(n).cloned().unwrap_or(Value::Null)
                    }
                })
                .collect(),
        );
        self.montar_linha(seq, presentes, tabela, cols, &bruta, ignorar)
    }

    /// Conteúdos vigentes em `seq` (usado só quando a tabela existe em um lado da comparação).
    pub(crate) fn ids_em(&self, tabela: &str, seq: i64) -> Result<Vec<i64>, ErroConsulta> {
        let v = ident_vig(tabela)?;
        let mut st = self.conn().prepare_cached(&format!(
            "SELECT DISTINCT sa_id FROM {v} WHERE vig_ini <= ?1 AND vig_fim >= ?1 ORDER BY sa_id"
        ))?;
        Ok(st
            .query_map([seq], |r| r.get::<_, i64>(0))?
            .collect::<Result<Vec<_>, _>>()?)
    }

    /// Ver [`diferenca_vigencia`].
    pub(crate) fn diferenca_vigencia(
        &self,
        tabela: &str,
        a: i64,
        b: i64,
    ) -> Result<(Vec<i64>, Vec<i64>), ErroConsulta> {
        diferenca_vigencia(self.conn(), tabela, a, b)
    }

    /// Valores da chave natural (texto) de cada linha, lendo só as colunas da chave.
    pub(crate) fn chaves_dos_ids(
        &self,
        tabela: &str,
        chave: &[String],
        ids: &[i64],
    ) -> Result<Vec<(i64, Vec<String>)>, ErroConsulta> {
        if chave.is_empty() {
            return Ok(ids.iter().map(|i| (*i, Vec::new())).collect());
        }
        let existentes: BTreeSet<String> =
            colunas_do_banco(self.conn(), tabela)?.into_iter().collect();
        let t = ident(tabela)?;
        let sel = chave
            .iter()
            .filter(|c| existentes.contains(*c))
            .map(|c| ident(c).map(|i| i.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        if sel.is_empty() {
            return Ok(ids
                .iter()
                .map(|i| (*i, vec![String::new(); chave.len()]))
                .collect());
        }
        let mut st = self.conn().prepare_cached(&format!(
            "SELECT {} FROM {t} WHERE sa_id = ?1",
            sel.join(", ")
        ))?;
        let mut saida = Vec::with_capacity(ids.len());
        for id in ids {
            let vals: Vec<Value> = st.query_row([id], |r| {
                (0..sel.len()).map(|i| r.get::<_, Value>(i)).collect()
            })?;
            let mut it = vals.iter();
            let k = chave
                .iter()
                .map(|c| {
                    if existentes.contains(c) {
                        it.next().map(texto).unwrap_or_default()
                    } else {
                        String::new()
                    }
                })
                .collect();
            saida.push((*id, k));
        }
        Ok(saida)
    }

    /// O que mudou de `de` para `para` (ambas carregadas). `limite` = itens detalhados por
    /// tabela (os demais só entram na contagem).
    pub fn o_que_mudou(
        &self,
        de: Competencia,
        para: Competencia,
        limite: usize,
    ) -> Result<Mudancas, ErroConsulta> {
        self.mudancas(de, para, None, 0, limite)
    }

    /// Mais itens de uma tabela de "o que mudou": `limite` itens a partir da posição `desde`
    /// (botão "ver mais" da interface). A ordem é a mesma de [`Self::o_que_mudou`].
    pub fn o_que_mudou_tabela(
        &self,
        de: Competencia,
        para: Competencia,
        tabela: &str,
        desde: usize,
        limite: usize,
    ) -> Result<Option<MudancaTabela>, ErroConsulta> {
        Ok(self
            .mudancas(de, para, Some(tabela), desde, limite)?
            .tabelas
            .into_iter()
            .next())
    }

    fn mudancas(
        &self,
        de: Competencia,
        para: Competencia,
        so: Option<&str>,
        desde: usize,
        limite: usize,
    ) -> Result<Mudancas, ErroConsulta> {
        let sa = self.exigir(de)?;
        let sb = self.exigir(para)?;
        let pa: BTreeSet<String> = util::tabelas(self.conn(), sa)?.into_iter().collect();
        let pb: BTreeSet<String> = util::tabelas(self.conn(), sb)?.into_iter().collect();
        if let Some(x) = so
            && !pa.contains(x)
            && !pb.contains(x)
        {
            let x: String = x.chars().take(40).collect();
            return Err(ErroConsulta::Entrada(format!(
                "a tabela '{x}' não existe nesta comparação"
            )));
        }
        let chaves = sa_sources::sigtap::chaves_naturais();
        let perfil = std::env::var_os("SA_PERFIL").is_some();
        let (mut t_vig, mut t_par, mut t_lin) = (Duration::ZERO, Duration::ZERO, Duration::ZERO);
        let mut tabelas = Vec::new();
        for t in pa.union(&pb) {
            if so.is_some_and(|x| x != t) {
                continue;
            }
            let t0 = Instant::now();
            let (saiu, entrou) = match (pa.contains(t), pb.contains(t)) {
                (true, true) => self.diferenca_vigencia(t, sa, sb)?,
                (true, false) => (self.ids_em(t, sa)?, Vec::new()),
                (false, true) => (Vec::new(), self.ids_em(t, sb)?),
                (false, false) => (Vec::new(), Vec::new()),
            };
            if saiu.is_empty() && entrou.is_empty() && pa.contains(t) == pb.contains(t) {
                continue;
            }
            t_vig += t0.elapsed();
            let t0 = Instant::now();
            let chave = chaves.get(t).cloned().unwrap_or_default();
            let ex = self.chaves_dos_ids(t, &chave, &saiu)?;
            let inc = self.chaves_dos_ids(t, &chave, &entrou)?;
            let pares = parear(
                ex.into_iter().map(|(i, k)| (k, i)).collect(),
                inc.into_iter().map(|(i, k)| (k, i)).collect(),
                !chave.is_empty(),
            );
            let (mut ni, mut ne, mut na) = (0, 0, 0);
            for (_, x, y) in &pares {
                match (x, y) {
                    (Some(_), Some(_)) => na += 1,
                    (Some(_), None) => ne += 1,
                    _ => ni += 1,
                }
            }
            t_par += t0.elapsed();
            let t0 = Instant::now();
            let pagina: Vec<_> = pares.iter().skip(desde).take(limite).collect();
            let ids_pagina: Vec<i64> = pagina
                .iter()
                .flat_map(|(_, x, y)| x.iter().chain(y.iter()).copied())
                .collect();
            let cont = self.conteudos(t, &ids_pagina)?;
            let cols_a = if pagina.is_empty() {
                Vec::new()
            } else {
                util::colunas(self.conn(), sa, t)?
            };
            let cols_b = if pagina.is_empty() {
                Vec::new()
            } else {
                util::colunas(self.conn(), sb, t)?
            };
            let mut itens = Vec::new();
            for (k, x, y) in pagina {
                let (x, y) = (x.and_then(|i| cont.get(&i)), y.and_then(|i| cont.get(&i)));
                let tipo = match (x, y) {
                    (Some(_), Some(_)) => "alterado",
                    (Some(_), None) => "excluido",
                    _ => "incluido",
                };
                let campos_alterados = match (x, y) {
                    (Some(a), Some(b)) => diferentes(&a.valores, &b.valores),
                    _ => Vec::new(),
                };
                itens.push(ItemMudanca {
                    tipo,
                    chave: chave.iter().cloned().zip(k.iter().cloned()).collect(),
                    antes: x
                        .map(|c| self.linha_com_colunas(sa, &pa, t, &cols_a, c, None))
                        .transpose()?,
                    depois: y
                        .map(|c| self.linha_com_colunas(sb, &pb, t, &cols_b, c, None))
                        .transpose()?,
                    campos_alterados,
                });
            }
            t_lin += t0.elapsed();
            tabelas.push(MudancaTabela {
                tabela: t.clone(),
                presente_antes: pa.contains(t),
                presente_depois: pb.contains(t),
                incluidos: ni,
                excluidos: ne,
                alterados: na,
                desde,
                itens_omitidos: pares.len().saturating_sub(desde + itens.len()),
                itens,
            });
        }
        if perfil {
            eprintln!(
                "PERFIL mudou: {} tabelas; vigência {:.1} ms; chaves+pareamento {:.1} ms; conteúdo+linhas {:.1} ms",
                tabelas.len(),
                t_vig.as_secs_f64() * 1000.0,
                t_par.as_secs_f64() * 1000.0,
                t_lin.as_secs_f64() * 1000.0
            );
        }
        Ok(Mudancas {
            de: de.to_string(),
            para: para.to_string(),
            tabelas,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use rusqlite::Connection;

    /// Gerador congruente simples (sem dependência) para dados reprodutíveis.
    struct Lcg(u64);
    impl Lcg {
        fn prox(&mut self, n: i64) -> i64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((self.0 >> 33) as i64) % n
        }
    }

    fn banco(ids: i64, seqs: i64, ac: &mut Lcg) -> Connection {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch(
            "CREATE TABLE t__vig(sa_id INTEGER NOT NULL, vig_ini INTEGER NOT NULL, vig_fim INTEGER NOT NULL);
             CREATE INDEX i1 ON t__vig(sa_id, vig_fim);
             CREATE INDEX i2 ON t__vig(vig_fim);
             CREATE INDEX i3 ON t__vig(vig_ini);",
        )
        .unwrap();
        let tx = c.unchecked_transaction().unwrap();
        for id in 1..=ids {
            // 1 a 3 intervalos disjuntos (o conteúdo some e volta, como numa republicação).
            let mut pos = ac.prox(seqs) + 1;
            for _ in 0..=ac.prox(3) {
                if pos > seqs {
                    break;
                }
                let fim = if ac.prox(3) == 0 {
                    seqs
                } else {
                    (pos + ac.prox(seqs)).min(seqs)
                };
                tx.execute("INSERT INTO t__vig VALUES (?1,?2,?3)", [id, pos, fim])
                    .unwrap();
                pos = fim + 2 + ac.prox(5);
            }
        }
        tx.commit().unwrap();
        c
    }

    fn bruto(c: &Connection, s: i64) -> BTreeSet<i64> {
        let mut st = c
            .prepare("SELECT sa_id FROM t__vig WHERE vig_ini <= ?1 AND vig_fim >= ?1")
            .unwrap();
        st.query_map([s], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    #[test]
    fn diferenca_de_vigencia_igual_a_varredura_completa() {
        let mut ac = Lcg(7);
        let c = banco(400, 40, &mut ac);
        for a in 1..=40 {
            for b in 1..=40 {
                let (x, y) = (bruto(&c, a), bruto(&c, b));
                let esperado = (
                    x.difference(&y).copied().collect::<Vec<_>>(),
                    y.difference(&x).copied().collect::<Vec<_>>(),
                );
                assert_eq!(
                    diferenca_vigencia(&c, "t", a, b).unwrap(),
                    esperado,
                    "{a}->{b}"
                );
            }
        }
    }

    /// Medição (não roda no CI): `cargo test -p sa-query --release --lib -- --ignored --nocapture`.
    /// Escala parecida com o SIGTAP completo: 225 competências, 400 mil conteúdos.
    #[test]
    #[ignore]
    fn medicao_diferenca_de_vigencia_em_escala() {
        let mut ac = Lcg(11);
        let c = banco(400_000, 225, &mut ac);
        let t = std::time::Instant::now();
        let antigo = (bruto(&c, 224), bruto(&c, 225));
        let t_antigo = t.elapsed();
        let t = std::time::Instant::now();
        let novo = diferenca_vigencia(&c, "t", 224, 225).unwrap();
        let t_novo = t.elapsed();
        assert_eq!(
            novo.0,
            antigo.0.difference(&antigo.1).copied().collect::<Vec<_>>()
        );
        eprintln!(
            "varredura completa: {:.1} ms; diferença por intervalo: {:.1} ms",
            t_antigo.as_secs_f64() * 1000.0,
            t_novo.as_secs_f64() * 1000.0
        );
    }
}
