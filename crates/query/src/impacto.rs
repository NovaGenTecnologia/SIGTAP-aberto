//! Impacto da mudança de tabela numa remessa BPA ou APAC: dos procedimentos que o arquivo cita,
//! quais mudaram de valor ou de regra entre a competência do cabeçalho e outra carregada
//! (por padrão a mais nova). Só informa: não cria regra de conferência. Saída com códigos de
//! procedimento, quantidades somadas e nomes de coluna do SIGTAP; nunca dado de paciente.

use crate::conferencia::TipoRemessa;
use crate::mudancas::diferentes;
use crate::simulador::{EntradaSimulada, ItemSimulado, Simulacao};
use crate::util::{self, COL_DT};
use crate::{Consulta, ErroConsulta};
use sa_core::Competencia;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Esquema da saída JSON da CLI (`impacto-remessa --formato json`).
pub const ESQUEMA_JSON: &str = "sigtap-aberto/impacto/1";

/// Itens de regra detalhados por procedimento; o resto só entra na contagem.
const LIMITE_REGRAS: usize = 40;

/// Colunas de valor da tabela de procedimentos: contam como valor, não como regra.
const COLUNAS_DE_VALOR: [&str; 3] = ["vl_sa", "vl_sh", "vl_sp"];

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MudancaDeRegra {
    pub tabela: String,
    /// `incluido`, `excluido` ou `alterado`.
    pub tipo: &'static str,
    /// Valores da chave natural da linha (códigos do SIGTAP).
    pub chave: BTreeMap<String, String>,
    /// Colunas com valor diferente (só em `alterado`).
    pub campos_alterados: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ValorMudado {
    pub sa_antes: i64,
    pub sa_depois: i64,
    pub sh_antes: i64,
    pub sh_depois: i64,
    pub sp_antes: i64,
    pub sp_depois: i64,
    /// Diferença no total da remessa (unitário × quantidade, SA + SH + SP), em centavos.
    pub diferenca_total: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProcedimentoImpactado {
    pub codigo: String,
    pub nome: String,
    /// Quantidade somada do procedimento na remessa.
    pub quantidade: u64,
    /// `mudou` ou `saiu_da_tabela` (não vigora na competência nova).
    pub situacao: &'static str,
    pub valor: Option<ValorMudado>,
    pub regras: Vec<MudancaDeRegra>,
    /// Mudanças de regra além do limite detalhado.
    pub regras_omitidas: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ImpactoDaRemessa {
    pub tipo: String,
    pub competencia_arquivo: String,
    pub competencia_nova: String,
    /// Procedimentos diferentes que a remessa cita e existem na tabela do arquivo.
    pub procedimentos: usize,
    pub sem_mudanca: usize,
    /// Códigos da remessa que não vigoram na competência do próprio arquivo (nada a comparar).
    pub fora_da_tabela_do_arquivo: Vec<String>,
    pub impactados: Vec<ProcedimentoImpactado>,
    /// Soma das diferenças de valor dos impactados, em centavos.
    pub diferenca_total: i64,
    pub aviso: String,
}

const AVISO: &str = "Comparação entre duas tabelas SIGTAP carregadas, só dos procedimentos que o \
arquivo cita. É informação: não diz que a remessa será rejeitada, nem cria regra de conferência. \
Valor é o da tabela, sem teto, glosa nem incentivo.";

impl ImpactoDaRemessa {
    pub fn json(&self) -> String {
        #[derive(Serialize)]
        struct Saida<'a> {
            esquema: &'static str,
            #[serde(flatten)]
            impacto: &'a ImpactoDaRemessa,
        }
        serde_json::to_string_pretty(&Saida {
            esquema: ESQUEMA_JSON,
            impacto: self,
        })
        .unwrap_or_else(|_| "{}".into())
    }

    pub fn texto(&self) -> String {
        use crate::simulador::reais;
        let mut t = format!(
            "Impacto da mudança de tabela na remessa {}: SIGTAP {} -> {}.\n",
            self.tipo.to_uppercase(),
            self.competencia_arquivo,
            self.competencia_nova
        );
        t += &format!(
            "{} procedimento(s) na remessa; {} mudaram de valor ou de regra; {} sem mudança.\n",
            self.procedimentos,
            self.impactados.len(),
            self.sem_mudanca
        );
        if self.competencia_arquivo == self.competencia_nova {
            t += "As competências são a mesma: não há o que comparar.\n";
        }
        for p in &self.impactados {
            t += &format!("\n{} {} (quantidade {})\n", p.codigo, p.nome, p.quantidade);
            if p.situacao == "saiu_da_tabela" {
                t += &format!(
                    "  Não vigora na competência {}: confira se ainda pode ser cobrado.\n",
                    self.competencia_nova
                );
            }
            if let Some(v) = &p.valor {
                let sinal = if v.diferenca_total > 0 { "+" } else { "" };
                t += &format!(
                    "  Valor: SA R$ {} -> {}; SH R$ {} -> {}; SP R$ {} -> {} (total {sinal}R$ {}).\n",
                    reais(v.sa_antes),
                    reais(v.sa_depois),
                    reais(v.sh_antes),
                    reais(v.sh_depois),
                    reais(v.sp_antes),
                    reais(v.sp_depois),
                    reais(v.diferenca_total)
                );
            }
            for r in &p.regras {
                let chave: Vec<&str> = r.chave.values().map(String::as_str).collect();
                t += &format!("  Regra {}: {} [{}]", r.tabela, r.tipo, chave.join(" "));
                if !r.campos_alterados.is_empty() {
                    t += &format!(" campos: {}", r.campos_alterados.join(", "));
                }
                t += "\n";
            }
            if p.regras_omitidas > 0 {
                t += &format!("  ... e mais {} mudança(s) de regra.\n", p.regras_omitidas);
            }
        }
        t += &format!(
            "\nDiferença de valor dos procedimentos impactados: {}R$ {}.\n{}\n",
            if self.diferenca_total > 0 { "+" } else { "" },
            reais(self.diferenca_total),
            self.aviso
        );
        t
    }
}

fn valor_mudado(a: &ItemSimulado, b: &ItemSimulado) -> Option<ValorMudado> {
    // Remessa ambulatorial: só o SA conta; mudar SH/SP sozinho não muda o valor da remessa.
    if a.sa_unitario == b.sa_unitario && a.fora_do_total.is_some() == b.fora_do_total.is_some() {
        return None;
    }
    let total = |i: &ItemSimulado| i.no_total_ambulatorial;
    Some(ValorMudado {
        sa_antes: a.sa_unitario,
        sa_depois: b.sa_unitario,
        sh_antes: a.sh_unitario,
        sh_depois: b.sh_unitario,
        sp_antes: a.sp_unitario,
        sp_depois: b.sp_unitario,
        diferenca_total: total(b).saturating_sub(total(a)),
    })
}

impl Consulta {
    /// Impacto da mudança de tabela na remessa. `ate`: competência de destino (carregada);
    /// sem ela, a mais nova carregada. A competência do cabeçalho também precisa estar carregada.
    pub fn impacto_da_remessa(
        &self,
        tipo: TipoRemessa,
        dados: &[u8],
        ate: Option<Competencia>,
    ) -> Result<ImpactoDaRemessa, ErroConsulta> {
        let (nome, de, entradas, _, _) = Self::producao_da_remessa(tipo, dados)?;
        let para = match ate {
            Some(c) => c,
            None => self.mais_recente()?,
        };
        self.impacto_das_entradas(nome, de, para, &entradas)
    }

    /// Núcleo de [`Self::impacto_da_remessa`] sobre a produção já somada (código e quantidade).
    pub(crate) fn impacto_das_entradas(
        &self,
        nome: &str,
        de: Competencia,
        para: Competencia,
        entradas: &[EntradaSimulada],
    ) -> Result<ImpactoDaRemessa, ErroConsulta> {
        let regs = crate::simulador::registros_do_instrumento(nome);
        let sim_a = self.simular_remessa(de, entradas, regs)?;
        let sim_b = self.simular_remessa(para, entradas, regs)?;
        let codigos = self.codigos_com_mudanca_de_regra(de, para, &sim_a)?;

        let por_codigo = |s: &Simulacao| -> HashMap<String, ItemSimulado> {
            s.itens
                .iter()
                .map(|i| (i.codigo.clone(), i.clone()))
                .collect()
        };
        let (ia, ib) = (por_codigo(&sim_a), por_codigo(&sim_b));
        let mut impactados = Vec::new();
        let mut total = 0i64;
        for (codigo, a) in &ia {
            let (valor, situacao) = match ib.get(codigo) {
                Some(b) => (valor_mudado(a, b), "mudou"),
                None => (None, "saiu_da_tabela"),
            };
            let (regras, omitidas) = codigos.get(codigo).cloned().unwrap_or_default();
            if situacao == "mudou" && valor.is_none() && regras.is_empty() {
                continue;
            }
            if let Some(v) = &valor {
                total = total.saturating_add(v.diferenca_total);
            }
            impactados.push(ProcedimentoImpactado {
                codigo: codigo.clone(),
                nome: a.nome.clone(),
                quantidade: a.quantidade,
                situacao,
                valor,
                regras,
                regras_omitidas: omitidas,
            });
        }
        impactados.sort_by(|x, y| x.codigo.cmp(&y.codigo));
        Ok(ImpactoDaRemessa {
            tipo: nome.into(),
            competencia_arquivo: de.to_string(),
            competencia_nova: para.to_string(),
            procedimentos: ia.len(),
            sem_mudanca: ia.len() - impactados.len(),
            fora_da_tabela_do_arquivo: sim_a.nao_encontrados.clone(),
            impactados,
            diferenca_total: total,
            aviso: AVISO.into(),
        })
    }

    /// Mudanças de regra (linhas que entraram, saíram ou mudaram de campo entre as duas
    /// competências) das tabelas que citam os procedimentos de `sim`, por código.
    #[allow(clippy::type_complexity)]
    fn codigos_com_mudanca_de_regra(
        &self,
        de: Competencia,
        para: Competencia,
        sim: &Simulacao,
    ) -> Result<HashMap<String, (Vec<MudancaDeRegra>, usize)>, ErroConsulta> {
        let mut saida: HashMap<String, (Vec<MudancaDeRegra>, usize)> = HashMap::new();
        if de == para || sim.itens.is_empty() {
            return Ok(saida);
        }
        let (sa, sb) = (self.exigir(de)?, self.exigir(para)?);
        let pa: BTreeSet<String> = util::tabelas(self.conn(), sa)?.into_iter().collect();
        let pb: BTreeSet<String> = util::tabelas(self.conn(), sb)?.into_iter().collect();
        let lista = serde_json::to_string(&sim.itens.iter().map(|i| &i.codigo).collect::<Vec<_>>())
            .map_err(|e| ErroConsulta::Entrada(e.to_string()))?;
        let colunas_proc: Vec<String> = self
            .ref_procedimento()
            .de
            .iter()
            .filter(|g| g.len() == 1)
            .map(|g| g[0].clone())
            .collect();
        let chaves = sa_sources::sigtap::chaves_naturais();
        for t in pa.union(&pb) {
            let existentes: BTreeSet<String> = crate::mudancas::colunas_do_banco(self.conn(), t)?
                .into_iter()
                .collect();
            let cols_proc: Vec<String> = if t == "tb_procedimento" {
                if existentes.contains("co_procedimento") {
                    vec!["co_procedimento".to_string()]
                } else {
                    Vec::new()
                }
            } else {
                colunas_proc
                    .iter()
                    .filter(|g| existentes.contains(*g))
                    .cloned()
                    .collect()
            };
            if cols_proc.is_empty() {
                continue;
            }
            let (saiu, entrou) = match (pa.contains(t), pb.contains(t)) {
                (true, true) => self.diferenca_vigencia(t, sa, sb)?,
                (true, false) => (self.ids_em(t, sa)?, Vec::new()),
                (false, true) => (Vec::new(), self.ids_em(t, sb)?),
                (false, false) => continue,
            };
            if saiu.is_empty() && entrou.is_empty() {
                continue;
            }
            let chave = chaves.get(t).cloned().unwrap_or_default();
            let tabela = util::ident(t)?;
            for g in cols_proc {
                let col = util::ident(&g)?;
                let mut st = self.conn().prepare_cached(&format!(
                    "SELECT sa_id, {col} FROM {tabela} WHERE {col} IN (SELECT value FROM json_each(?1))"
                ))?;
                let dono: HashMap<i64, String> = st
                    .query_map([&lista], |r| {
                        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
                    })?
                    .collect::<Result<_, _>>()?;
                let filtra = |ids: &[i64]| -> Vec<i64> {
                    ids.iter()
                        .copied()
                        .filter(|i| dono.contains_key(i))
                        .collect()
                };
                let (saiu_f, entrou_f) = (filtra(&saiu), filtra(&entrou));
                if saiu_f.is_empty() && entrou_f.is_empty() {
                    continue;
                }
                let com_codigo = |v: Vec<(i64, Vec<String>)>| -> Vec<(Vec<String>, i64)> {
                    v.into_iter()
                        .map(|(i, k)| {
                            let mut kk = vec![dono[&i].clone()];
                            kk.extend(k);
                            (kk, i)
                        })
                        .collect()
                };
                let ex = com_codigo(self.chaves_dos_ids(t, &chave, &saiu_f)?);
                let inc = com_codigo(self.chaves_dos_ids(t, &chave, &entrou_f)?);
                let pares = crate::mudancas::parear(ex, inc, true);
                let ids: Vec<i64> = pares
                    .iter()
                    .flat_map(|(_, x, y)| x.iter().chain(y.iter()).copied())
                    .collect();
                let cont = self.conteudos(t, &ids)?;
                for (k, x, y) in pares {
                    let codigo = k[0].clone();
                    let (tipo, campos) =
                        match (x.and_then(|i| cont.get(&i)), y.and_then(|i| cont.get(&i))) {
                            (Some(a), Some(b)) => {
                                let mut c = diferentes(&a.valores, &b.valores);
                                c.retain(|n| {
                                    n != COL_DT
                                        && !(t == "tb_procedimento"
                                            && COLUNAS_DE_VALOR.contains(&n.as_str()))
                                });
                                if c.is_empty() {
                                    continue;
                                }
                                ("alterado", c)
                            }
                            (Some(_), None) => ("excluido", Vec::new()),
                            _ => ("incluido", Vec::new()),
                        };
                    let e = saida.entry(codigo).or_default();
                    if e.0.len() >= LIMITE_REGRAS {
                        e.1 += 1;
                        continue;
                    }
                    e.0.push(MudancaDeRegra {
                        tabela: t.clone(),
                        tipo,
                        chave: chave
                            .iter()
                            .cloned()
                            .zip(k.iter().skip(1).cloned())
                            .collect(),
                        campos_alterados: campos,
                    });
                }
            }
        }
        Ok(saida)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use sa_packs::sigtap::BancoSigtap;

    fn e(c: &str, q: u64) -> EntradaSimulada {
        EntradaSimulada {
            codigo: c.into(),
            quantidade: q,
            secundaria_de: Default::default(),
        }
    }

    /// Duas competências consecutivas (202608 e 202609) com dado inventado.
    fn consulta() -> (Consulta, Competencia, Competencia) {
        let a = Competencia::de_texto("202608").unwrap();
        let b = Competencia::de_texto("202609").unwrap();
        let (sa, sb) = (a.seq(), b.seq());
        let banco = BancoSigtap::em_memoria().unwrap();
        let sql = format!(
            "INSERT INTO sa_competencia VALUES({sa},'202608','x.zip',NULL,'h','2026-08-01'),({sb},'202609','y.zip',NULL,'h','2026-09-01');
             INSERT INTO sa_tabela VALUES({sa},'tb_procedimento',0,0),({sb},'tb_procedimento',0,0),
                                          ({sa},'rl_procedimento_habilitacao',0,0),({sb},'rl_procedimento_habilitacao',0,0);
             CREATE TABLE tb_procedimento(sa_id INTEGER, sa_qtd INTEGER, co_procedimento TEXT, no_procedimento TEXT, tp_sexo TEXT, vl_idade_minima INTEGER, vl_idade_maxima INTEGER, qt_maxima_execucao INTEGER, vl_sa INTEGER, vl_sh INTEGER, vl_sp INTEGER, co_financiamento TEXT);
             CREATE TABLE tb_procedimento__vig(sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);
             CREATE TABLE rl_procedimento_habilitacao(sa_id INTEGER, sa_qtd INTEGER, co_procedimento TEXT, co_habilitacao TEXT, nu_grupo_habilitacao TEXT);
             CREATE TABLE rl_procedimento_habilitacao__vig(sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);
             INSERT INTO tb_procedimento VALUES
               (1,1,'0000000001','CONSULTA A','I',9999,9999,2,1000,0,0,'01'),
               (2,1,'0000000001','CONSULTA A','I',9999,9999,2,1200,0,0,'01'),
               (3,1,'0000000002','EXAME B','I',9999,9999,9999,250,0,0,'01'),
               (4,1,'0000000003','SAI C','I',9999,9999,9999,500,0,0,'01'),
               (5,1,'0000000004','REGRA D','I',9999,9999,2,80,0,0,'01'),
               (6,1,'0000000004','REGRA D','I',9999,9999,5,80,0,0,'01'),
               (7,1,'0000000005','IGUAL E','I',9999,9999,9999,10,0,0,'01');
             INSERT INTO tb_procedimento__vig VALUES(1,{sa},{sa}),(2,{sb},{sb}),(3,{sa},{sb}),(4,{sa},{sa}),(5,{sa},{sa}),(6,{sb},{sb}),(7,{sa},{sb});
             INSERT INTO rl_procedimento_habilitacao VALUES(1,1,'0000000002','0802','01'),(2,1,'0000000002','0903','01'),(3,1,'0000000009','0802','01');
             INSERT INTO rl_procedimento_habilitacao__vig VALUES(1,{sa},{sb}),(2,{sb},{sb}),(3,{sb},{sb});"
        );
        banco.conexao().execute_batch(&sql).unwrap();
        (Consulta::de_banco(banco).unwrap(), a, b)
    }

    #[test]
    fn separa_valor_regra_saida_da_tabela_e_o_que_nao_mudou() {
        let (c, a, b) = consulta();
        let r = c
            .impacto_das_entradas(
                "bpa",
                a,
                b,
                &[
                    e("0000000001", 3),
                    e("0000000002", 1),
                    e("0000000003", 2),
                    e("0000000004", 1),
                    e("0000000005", 7),
                    e("0000000077", 1),
                ],
            )
            .unwrap();
        assert_eq!(
            (r.competencia_arquivo.as_str(), r.competencia_nova.as_str()),
            ("202608", "202609")
        );
        assert_eq!(r.fora_da_tabela_do_arquivo, ["0000000077"]);
        assert_eq!(r.procedimentos, 5);
        assert_eq!(r.sem_mudanca, 1, "só o 0005 não mudou");
        let cods: Vec<&str> = r.impactados.iter().map(|p| p.codigo.as_str()).collect();
        assert_eq!(
            cods,
            ["0000000001", "0000000002", "0000000003", "0000000004"]
        );

        let p1 = &r.impactados[0];
        assert_eq!(p1.situacao, "mudou");
        let v = p1.valor.as_ref().unwrap();
        assert_eq!(
            (v.sa_antes, v.sa_depois, v.diferenca_total),
            (1000, 1200, 600)
        );
        assert!(p1.regras.is_empty(), "valor não vira mudança de regra");

        let p2 = &r.impactados[1];
        assert!(p2.valor.is_none());
        assert_eq!(p2.regras.len(), 1);
        assert_eq!(p2.regras[0].tabela, "rl_procedimento_habilitacao");
        assert_eq!(p2.regras[0].tipo, "incluido");
        assert_eq!(p2.regras[0].chave["co_habilitacao"], "0903");

        let p3 = &r.impactados[2];
        assert_eq!(p3.situacao, "saiu_da_tabela");

        let p4 = &r.impactados[3];
        assert!(p4.valor.is_none());
        assert_eq!(p4.regras.len(), 1);
        assert_eq!(p4.regras[0].tabela, "tb_procedimento");
        assert_eq!(p4.regras[0].tipo, "alterado");
        assert_eq!(p4.regras[0].campos_alterados, ["qt_maxima_execucao"]);

        assert_eq!(r.diferenca_total, 600);
        let texto = r.texto();
        assert!(
            texto.contains("0000000003") && texto.contains("Não vigora"),
            "{texto}"
        );
        let j: serde_json::Value = serde_json::from_str(&r.json()).unwrap();
        assert_eq!(j["esquema"], ESQUEMA_JSON);
        assert_eq!(j["impactados"].as_array().unwrap().len(), 4);
    }

    #[test]
    fn mesma_competencia_nao_tem_o_que_comparar() {
        let (c, a, _) = consulta();
        let r = c
            .impacto_das_entradas("bpa", a, a, &[e("0000000001", 1)])
            .unwrap();
        assert!(r.impactados.is_empty());
        assert!(r.texto().contains("não há o que comparar"));
    }
}
