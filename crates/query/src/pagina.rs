//! Busca paginada: filtros, opções de filtro com contagem e uma página de `TAMANHO_DA_PAGINA`
//! procedimentos, calculadas sobre o catálogo em memória (sem consulta SQL por item).

use crate::busca::{Achados, Busca, ItemApoio, ItemProcedimento};
use crate::catalogo::{Catalogo, LinhaDoCatalogo};
use crate::{Consulta, ErroConsulta};
use sa_core::Competencia;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Procedimentos por página.
pub const TAMANHO_DA_PAGINA: usize = 100;

/// Filtros da busca; cada lista vazia não restringe.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Filtros {
    /// `"procedimento"` ou o nome da tabela de apoio (`tb_cid`...).
    pub tipo: Vec<String>,
    /// `tp_complexidade`.
    pub complexidade: Vec<String>,
    /// Nome do instrumento de registro.
    pub instrumento: Vec<String>,
    /// Grupo (2 primeiros dígitos do código).
    pub grupo: Vec<String>,
    /// Forma de organização (6 primeiros dígitos).
    pub forma: Vec<String>,
    /// Só estes códigos (favoritos); `None` = sem restrição.
    pub codigos: Option<Vec<String>>,
    /// Só procedimentos ligados a estes códigos de apoio (consulta reversa, como os relatórios
    /// "Procedimento x CBO/CID/Habilitação/Serviço" do SIGTAP oficial); vários valem em conjunto (E).
    pub ligados: Vec<Ligado>,
}

/// Um código de apoio para a consulta reversa.
#[derive(Debug, Clone, Deserialize)]
pub struct Ligado {
    /// Tabela de apoio (`TABELAS_LIGADAS`) ou relação própria (`RELACOES_PROPRIAS`).
    pub tabela: String,
    /// Código (CBO, CID, habilitação) ou serviço+classificação (`145001` ou `145/001`).
    pub codigo: String,
}

/// Tabelas de apoio aceitas na consulta reversa (a relação `rl_*` é achada pelo manifesto de referências).
pub const TABELAS_LIGADAS: [&str; 8] = [
    "tb_ocupacao",
    "tb_cid",
    "tb_habilitacao",
    "tb_servico_classificacao",
    "tb_tipo_leito",
    "tb_regra_condicionada",
    "tb_componente_rede",
    "tb_renases",
];

/// Relações com nome próprio: apontam para uma só `rl_*` e, às vezes, num só sentido
/// (ex.: habilitação que só dá incremento, ou o procedimento de origem). Cada uma é
/// `(nome, relação, coluna do código informado, coluna com o procedimento devolvido)`.
pub const RELACOES_PROPRIAS: [(&str, &str, &str, &str); 5] = [
    (
        "incremento",
        "rl_procedimento_incremento",
        "co_habilitacao",
        "co_procedimento",
    ),
    (
        "exige_habilitacao",
        "rl_procedimento_habilitacao",
        "co_habilitacao",
        "co_procedimento",
    ),
    (
        "origem",
        "rl_procedimento_origem",
        "co_procedimento_origem",
        "co_procedimento",
    ),
    (
        "origem_de",
        "rl_procedimento_origem",
        "co_procedimento",
        "co_procedimento_origem",
    ),
    (
        "sia_sih",
        "rl_procedimento_sia_sih",
        "co_procedimento_sia_sih",
        "co_procedimento",
    ),
];

/// Uma opção de filtro e quantos resultados ela traz.
#[derive(Debug, Clone, Serialize)]
pub struct Faceta {
    pub valor: String,
    pub rotulo: Option<String>,
    pub n: usize,
}

/// Opções de filtro com contagem "disjuntiva": cada grupo conta os resultados que passam em
/// todos os outros filtros, ignorando a seleção do próprio grupo.
#[derive(Debug, Clone, Serialize, Default)]
pub struct Facetas {
    pub tipo: Vec<Faceta>,
    pub complexidade: Vec<Faceta>,
    pub instrumento: Vec<Faceta>,
    pub grupo: Vec<Faceta>,
    pub forma: Vec<Faceta>,
}

/// Uma página da busca, com as opções de filtro.
#[derive(Debug, Clone, Serialize)]
pub struct BuscaPaginada {
    pub consulta: String,
    pub competencia: String,
    pub modo: &'static str,
    /// Procedimentos achados, sem filtro.
    pub total: usize,
    /// Procedimentos que passam nos filtros.
    pub total_filtrado: usize,
    /// Página atual (a partir de 1) e quantidade de páginas (pelo menos 1).
    pub pagina: usize,
    pub paginas: usize,
    pub procedimentos: Vec<ItemProcedimento>,
    pub apoio: Vec<ItemApoio>,
    pub facetas: Facetas,
}

/// O procedimento passa nos filtros de atributo (todos, ou todos menos o grupo `sem`)?
fn passa(
    l: &LinhaDoCatalogo,
    f: &Filtros,
    sem: &str,
    restricao: Option<&BTreeSet<String>>,
) -> bool {
    let em = |lista: &[String], v: &str| lista.is_empty() || lista.iter().any(|x| x == v);
    (sem == "complexidade" || em(&f.complexidade, &l.tp_complexidade))
        && (sem == "instrumento"
            || f.instrumento.is_empty()
            || l.instrumentos.iter().any(|i| f.instrumento.contains(i)))
        && (sem == "grupo" || em(&f.grupo, &l.codigo[..2]))
        && (sem == "forma" || em(&f.forma, &l.forma))
        && restricao.is_none_or(|c| c.contains(l.codigo.as_str()))
}

/// Itens de apoio das tabelas escolhidas em `tipo` (todos, se `tipo` não restringe).
fn apoio_do_tipo(a: &Achados, f: &Filtros) -> Vec<ItemApoio> {
    a.apoio()
        .iter()
        .filter(|i| f.tipo.is_empty() || f.tipo.contains(&i.tabela))
        .cloned()
        .collect()
}

type Passam = Vec<(LinhaDoCatalogo, bool)>;

impl Consulta {
    /// Uma página (`TAMANHO_DA_PAGINA`) da busca, com filtros e a contagem das opções de filtro.
    /// `pagina` começa em 1 e é ajustada ao intervalo existente.
    pub fn buscar_pagina(
        &self,
        comp: Competencia,
        entrada: &str,
        f: &Filtros,
        pagina: usize,
    ) -> Result<BuscaPaginada, ErroConsulta> {
        let seq = self.exigir(comp)?;
        let restricao = self.restricao(seq, f)?;
        let (a, cat, passam) = self.filtrar(seq, entrada, f, restricao.as_ref())?;
        let facetas = facetas(&a, &cat, f, restricao.as_ref());
        let total_filtrado = passam.len();
        let paginas = total_filtrado.div_ceil(TAMANHO_DA_PAGINA).max(1);
        let pagina = pagina.clamp(1, paginas);
        let procedimentos = passam
            .iter()
            .skip((pagina - 1) * TAMANHO_DA_PAGINA)
            .take(TAMANHO_DA_PAGINA)
            .map(|(l, na_descricao)| l.item(*na_descricao))
            .collect();
        Ok(BuscaPaginada {
            consulta: entrada.trim().to_string(),
            competencia: comp.to_string(),
            modo: a.modo(),
            total: a.procedimentos(),
            total_filtrado,
            pagina,
            paginas,
            procedimentos,
            apoio: apoio_do_tipo(&a, f),
            facetas,
        })
    }

    /// Todos os procedimentos que passam nos filtros (para exportar a lista inteira).
    pub fn buscar_filtrado_todos(
        &self,
        comp: Competencia,
        entrada: &str,
        f: &Filtros,
    ) -> Result<Busca, ErroConsulta> {
        let seq = self.exigir(comp)?;
        let restricao = self.restricao(seq, f)?;
        let (a, _, passam) = self.filtrar(seq, entrada, f, restricao.as_ref())?;
        Ok(Busca {
            consulta: entrada.trim().to_string(),
            competencia: comp.to_string(),
            modo: a.modo(),
            total_procedimentos: passam.len(),
            procedimentos: passam
                .iter()
                .map(|(l, na_descricao)| l.item(*na_descricao))
                .collect(),
            apoio: apoio_do_tipo(&a, f),
        })
    }

    /// Os achados com o catálogo, já filtrados (na ordem da busca). Se `tipo` não inclui
    /// procedimentos, a lista sai vazia.
    fn filtrar(
        &self,
        seq: i64,
        entrada: &str,
        f: &Filtros,
        restricao: Option<&BTreeSet<String>>,
    ) -> Result<(Arc<Achados>, Arc<Catalogo>, Passam), ErroConsulta> {
        let a = self.achados(seq, entrada)?;
        let cat = self.catalogo(seq)?;
        let quer_procedimentos = f.tipo.is_empty() || f.tipo.iter().any(|t| t == "procedimento");
        let passam = if quer_procedimentos {
            a.codigos()
                .iter()
                .filter_map(|(c, nd)| cat.linha(c).map(|l| (l, *nd)))
                .filter(|(l, _)| passa(l, f, "", restricao))
                .map(|(l, nd)| (l.clone(), nd))
                .collect()
        } else {
            Vec::new()
        };
        Ok((a, cat, passam))
    }
}

impl Consulta {
    /// Códigos que sobram depois dos favoritos e da consulta reversa (`ligados`); `None` = sem restrição.
    fn restricao(&self, seq: i64, f: &Filtros) -> Result<Option<BTreeSet<String>>, ErroConsulta> {
        let mut r: Option<BTreeSet<String>> =
            f.codigos.as_ref().map(|c| c.iter().cloned().collect());
        for l in &f.ligados {
            let propria = RELACOES_PROPRIAS.iter().find(|r| r.0 == l.tabela);
            if propria.is_none() && !TABELAS_LIGADAS.contains(&l.tabela.as_str()) {
                return Err(ErroConsulta::Entrada(format!(
                    "Filtro por \"{}\" não existe. Use CBO, CID, habilitação, serviço/classificação, tipo de leito, regra condicionada, componente da rede, Renases, incremento, origem ou SIA/SIH.",
                    l.tabela
                )));
            }
            if let Some(&(_, rl, col, saida)) = propria {
                let achados = self.codigos_da_relacao(seq, &l.tabela, rl, col, saida, &l.codigo)?;
                r = Some(match r {
                    Some(antes) => antes.intersection(&achados).cloned().collect(),
                    None => achados,
                });
                continue;
            }
            // Serviço/classificação vira duas partes; os demais códigos podem ou não ter ponto no
            // dado oficial (HIPÓTESE: o componente da rede, ex. 95.02, guarda o ponto; CBO/CID não).
            // Por isso tenta o código como digitado e sem os pontos, e junta o que achar.
            let variantes: Vec<Vec<String>> = if l.tabela == "tb_servico_classificacao" {
                let d: String = l.codigo.chars().filter(char::is_ascii_digit).collect();
                if d.len() != 6 {
                    return Err(ErroConsulta::Entrada(
                        "Serviço/classificação: informe 6 dígitos (3 do serviço e 3 da classificação), por exemplo 145001."
                            .into(),
                    ));
                }
                vec![vec![d[..3].to_string(), d[3..].to_string()]]
            } else {
                let com = l.codigo.trim().to_uppercase();
                let sem = com.replace('.', "");
                let mut v = vec![vec![sem.clone()]];
                if com != sem {
                    v.push(vec![com]);
                }
                // Componente da rede: o código oficial tem ponto (95.02, provado no banco real);
                // 9502 digitado vira 95.02.
                if l.tabela == "tb_componente_rede"
                    && sem.len() >= 3
                    && sem.chars().all(|c| c.is_ascii_digit())
                {
                    let (a, b) = sem.split_at(sem.len() - 2);
                    v.push(vec![format!("{a}.{b}")]);
                }
                v
            };
            let mut achados = BTreeSet::new();
            for partes in &variantes {
                let refs: Vec<&str> = partes.iter().map(String::as_str).collect();
                achados.extend(self.codigos_ligados(seq, &l.tabela, &refs)?);
            }
            r = Some(match r {
                Some(antes) => antes.intersection(&achados).cloned().collect(),
                None => achados,
            });
        }
        Ok(r)
    }
}

/// As opções de filtro. As contagens de procedimento ignoram `tipo` (assim se vê o que há ao
/// voltar a incluí-los).
fn facetas(
    a: &Achados,
    cat: &Catalogo,
    f: &Filtros,
    restricao: Option<&BTreeSet<String>>,
) -> Facetas {
    let linhas: Vec<&LinhaDoCatalogo> = a
        .codigos()
        .iter()
        .filter_map(|(c, _)| cat.linha(c))
        .collect();
    let contar = |sem: &str, chaves: &dyn Fn(&LinhaDoCatalogo) -> Vec<String>| {
        let mut n: BTreeMap<String, usize> = BTreeMap::new();
        for l in linhas.iter().filter(|l| passa(l, f, sem, restricao)) {
            for k in chaves(l) {
                *n.entry(k).or_default() += 1;
            }
        }
        n
    };
    let montar = |n: BTreeMap<String, usize>, rotulo: &dyn Fn(&str) -> Option<String>| {
        n.into_iter()
            .map(|(valor, n)| Faceta {
                rotulo: rotulo(&valor),
                valor,
                n,
            })
            .collect::<Vec<_>>()
    };
    let nomes_de_complexidade: BTreeMap<&str, &str> = linhas
        .iter()
        .filter_map(|l| {
            l.complexidade
                .as_deref()
                .map(|c| (l.tp_complexidade.as_str(), c))
        })
        .collect();
    let complexidade = montar(
        contar("complexidade", &|l| vec![l.tp_complexidade.clone()]),
        &|v| nomes_de_complexidade.get(v).map(|s| s.to_string()),
    );
    let mut instrumento = montar(contar("instrumento", &|l| l.instrumentos.clone()), &|_| {
        None
    });
    // Instrumentos: os mais frequentes primeiro.
    instrumento.sort_by(|a, b| b.n.cmp(&a.n).then_with(|| a.valor.cmp(&b.valor)));
    let grupo = montar(
        contar("grupo", &|l| vec![l.codigo[..2].to_string()]),
        &|v| cat.grupos.get(v).cloned(),
    );
    let forma = montar(contar("forma", &|l| vec![l.forma.clone()]), &|v| {
        cat.formas.get(v).cloned()
    });
    let mut tipo = vec![Faceta {
        valor: "procedimento".into(),
        rotulo: Some("Procedimentos".into()),
        n: linhas.iter().filter(|l| passa(l, f, "", restricao)).count(),
    }];
    let mut por_tabela: BTreeMap<&str, usize> = BTreeMap::new();
    for i in a.apoio() {
        *por_tabela.entry(i.tabela.as_str()).or_default() += 1;
    }
    tipo.extend(por_tabela.into_iter().map(|(t, n)| Faceta {
        valor: t.to_string(),
        rotulo: None,
        n,
    }));
    Facetas {
        tipo,
        complexidade,
        instrumento,
        grupo,
        forma,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use sa_packs::sigtap::BancoSigtap;

    /// Banco sintético com uma competência e relações de pouco tamanho (dado inventado).
    fn consulta() -> (Consulta, i64) {
        let seq = Competencia::de_seq(2026 * 12 + 7).unwrap().seq();
        let b = BancoSigtap::em_memoria().unwrap();
        let rl = |nome: &str, cols: &str| {
            format!(
                "CREATE TABLE {nome}(sa_id INTEGER, sa_qtd INTEGER, {cols}); CREATE TABLE {nome}__vig(sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);"
            )
        };
        let mut sql = format!(
            "INSERT INTO sa_competencia VALUES({seq},'202608','x.zip',NULL,'h','2026-08-01');"
        );
        let tabelas = [
            (
                "rl_procedimento_leito",
                "co_procedimento TEXT, co_tipo_leito TEXT",
            ),
            (
                "rl_procedimento_regra_cond",
                "co_procedimento TEXT, co_regra_condicionada TEXT",
            ),
            (
                "rl_procedimento_comp_rede",
                "co_procedimento TEXT, co_componente_rede TEXT",
            ),
            (
                "rl_procedimento_renases",
                "co_procedimento TEXT, co_renases TEXT",
            ),
            (
                "rl_procedimento_incremento",
                "co_procedimento TEXT, co_habilitacao TEXT",
            ),
            (
                "rl_procedimento_habilitacao",
                "co_procedimento TEXT, co_habilitacao TEXT, nu_grupo_habilitacao TEXT",
            ),
            (
                "rl_procedimento_origem",
                "co_procedimento TEXT, co_procedimento_origem TEXT",
            ),
            (
                "rl_procedimento_sia_sih",
                "co_procedimento TEXT, co_procedimento_sia_sih TEXT, tp_procedimento TEXT",
            ),
        ];
        for (n, c) in tabelas {
            sql += &rl(n, c);
            sql += &format!(
                "INSERT INTO sa_tabela VALUES({seq},'{n}',0,0);INSERT INTO {n}__vig VALUES(1,{seq},{seq}),(2,{seq},{seq}),(3,1,2);"
            );
            for (i, col) in c.split(", ").enumerate() {
                sql += &format!(
                    "INSERT INTO sa_leiaute VALUES({seq},'{n}',{i},'{}','{}',1,1,1,'C');",
                    col.split(' ').next().unwrap(),
                    col.split(' ').next().unwrap().to_uppercase()
                );
            }
        }
        sql += "INSERT INTO rl_procedimento_leito VALUES(1,1,'0000000001','01'),(2,1,'0000000002','02'),(3,1,'0000000003','01');
                INSERT INTO rl_procedimento_regra_cond VALUES(1,1,'0000000001','0012');
                INSERT INTO rl_procedimento_comp_rede VALUES(1,1,'0000000002','03');
                INSERT INTO rl_procedimento_comp_rede VALUES(2,1,'0000000001','95.02');
                INSERT INTO rl_procedimento_renases VALUES(1,1,'0000000001','R1'),(2,1,'0000000002','R1');
                INSERT INTO rl_procedimento_incremento VALUES(1,1,'0000000001','0802');
                INSERT INTO rl_procedimento_habilitacao VALUES(1,1,'0000000002','0802','01');
                INSERT INTO rl_procedimento_origem VALUES(1,1,'0000000002','0000000001');
                INSERT INTO rl_procedimento_sia_sih VALUES(1,1,'0000000001','0101010010','A'),(2,1,'0000000002','0101010010','H');";
        b.conexao().execute_batch(&sql).unwrap();
        (Consulta::de_banco(b).unwrap(), seq)
    }

    fn lig(t: &str, c: &str) -> Filtros {
        Filtros {
            ligados: vec![Ligado {
                tabela: t.into(),
                codigo: c.into(),
            }],
            ..Default::default()
        }
    }

    fn codigos(q: &Consulta, seq: i64, t: &str, c: &str) -> Vec<String> {
        q.restricao(seq, &lig(t, c))
            .unwrap()
            .unwrap()
            .into_iter()
            .collect()
    }

    #[test]
    fn relacoes_do_manifesto_viram_consulta_reversa() {
        let (q, s) = consulta();
        // O procedimento 3 só vigora antes da competência: não entra.
        assert_eq!(codigos(&q, s, "tb_tipo_leito", "01"), ["0000000001"]);
        assert_eq!(
            codigos(&q, s, "tb_regra_condicionada", "0012"),
            ["0000000001"]
        );
        assert_eq!(codigos(&q, s, "tb_componente_rede", "03"), ["0000000002"]);
        // Código com ponto no dado oficial (95.02) acha digitado com ou sem o ponto.
        assert_eq!(
            codigos(&q, s, "tb_componente_rede", "95.02"),
            ["0000000001"]
        );
        assert_eq!(codigos(&q, s, "tb_componente_rede", "9502"), ["0000000001"]);
        assert_eq!(
            codigos(&q, s, "tb_renases", "r1"),
            ["0000000001", "0000000002"]
        );
        assert!(codigos(&q, s, "tb_tipo_leito", "99").is_empty());
    }

    #[test]
    fn incremento_e_exigencia_de_habilitacao_ficam_separados() {
        let (q, s) = consulta();
        assert_eq!(codigos(&q, s, "incremento", "0802"), ["0000000001"]);
        assert_eq!(codigos(&q, s, "exige_habilitacao", "0802"), ["0000000002"]);
    }

    #[test]
    fn origem_vale_nos_dois_sentidos_e_aceita_mascara() {
        let (q, s) = consulta();
        assert_eq!(codigos(&q, s, "origem", "0000000001"), ["0000000002"]);
        assert_eq!(
            codigos(&q, s, "origem_de", "00.00.00.000-2"),
            ["0000000001"]
        );
    }

    #[test]
    fn sia_sih_filtra_pelo_tipo_quando_informado() {
        let (q, s) = consulta();
        assert_eq!(
            codigos(&q, s, "sia_sih", "0101010010"),
            ["0000000001", "0000000002"]
        );
        assert_eq!(codigos(&q, s, "sia_sih", "A:0101010010"), ["0000000001"]);
        assert_eq!(codigos(&q, s, "sia_sih", "h:0101010010"), ["0000000002"]);
        assert!(q.restricao(s, &lig("sia_sih", "X:1")).is_err());
        assert!(q.restricao(s, &lig("sia_sih", " ")).is_err());
    }

    #[test]
    fn filtro_desconhecido_diz_o_que_usar() {
        let (q, s) = consulta();
        let e = q.restricao(s, &lig("tb_x", "1")).unwrap_err().to_string();
        assert!(e.contains("Use CBO"), "{e}");
    }
}
