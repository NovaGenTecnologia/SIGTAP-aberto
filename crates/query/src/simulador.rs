//! Simulador de produção: "quanto vale esta produção" na tabela SIGTAP da competência.
//!
//! Só usa o que o SIGTAP oficial da competência diz: valor unitário de serviço ambulatorial
//! (SA), hospitalar (SH) e profissional (SP) vezes a quantidade. Não estima, não projeta e
//! não sabe o que o gestor paga de fato (teto, glosa, incentivo): é a conta da tabela.
//! Avisos de quantidade máxima e de incompatibilidade vêm das mesmas regras da conferência
//! pré-envio e, como elas, **não estão confirmadas** contra rejeição real.

use crate::conferencia::referencia;
use crate::{Consulta, ErroConsulta};
use rusqlite::Connection;
use sa_core::Competencia;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Um procedimento e a quantidade a simular.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntradaSimulada {
    pub codigo: String,
    pub quantidade: u64,
    /// Parte da quantidade lançada como NÃO principal em APAC, por procedimento principal da
    /// mesma APAC (`principal → quantidade`). Se o principal tem a regra condicionada 0009 na
    /// competência, essa parte vale zero (regra 0009). Vazio em BPA e no simulador livre.
    pub secundaria_de: BTreeMap<String, u64>,
}

/// Resultado de um procedimento, valores em centavos.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ItemSimulado {
    pub codigo: String,
    pub nome: String,
    pub quantidade: u64,
    /// Valores unitários da tabela.
    pub sa_unitario: i64,
    pub sh_unitario: i64,
    pub sp_unitario: i64,
    /// Unitário × quantidade.
    pub sa: i64,
    pub sh: i64,
    pub sp: i64,
    /// SH + SP (o que a tabela paga no hospitalar).
    pub hospitalar: i64,
    pub financiamento: String,
    /// Valor que este item soma no total ambulatorial (SA × quantidade, ou 0 se ficou fora).
    pub no_total_ambulatorial: i64,
    /// Motivo de o item não somar no total da remessa (só no modo ambulatorial); `None` = soma.
    pub fora_do_total: Option<String>,
    /// Quantidade que ficou sem valor por ser secundária de principal com a regra 0009.
    pub quantidade_sem_valor_regra_0009: u64,
    pub avisos: Vec<String>,
}

/// Como a conta trata SA e SH+SP. `Livre`: dois totais separados, sem soma única.
/// `Remessa`: BPA/APAC, que são ambulatoriais; só o SA entra e só para procedimento que o
/// SIGTAP admite no instrumento (registros). Conferida na produção aprovada de MS, sem norma oficial localizada.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Modo {
    Livre,
    Remessa(&'static [&'static str]),
}

/// Par de procedimentos que o SIGTAP marca como incompatíveis entre si.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ParIncompativel {
    pub a: String,
    pub b: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Simulacao {
    pub competencia: String,
    pub itens: Vec<ItemSimulado>,
    /// Códigos que não existem ou não vigoram na competência (ficam fora dos totais).
    pub nao_encontrados: Vec<String>,
    pub incompativeis: Vec<ParIncompativel>,
    /// `livre` (SA e SH+SP em totais separados) ou `ambulatorial` (remessa BPA/APAC: só SA).
    pub modo: String,
    /// Soma do SA (ambulatorial), em centavos.
    pub total_ambulatorial: i64,
    /// Soma de SH + SP (hospitalar), em centavos. Sempre 0 no modo `ambulatorial`.
    pub total_hospitalar: i64,
    /// Totais ambulatoriais (SA) por código de financiamento; só entra financiamento com valor.
    pub por_financiamento: BTreeMap<String, i64>,
    /// Totais hospitalares (SH + SP) por código de financiamento; vazio no modo `ambulatorial`.
    pub por_financiamento_hospitalar: BTreeMap<String, i64>,
    pub aviso: String,
}

const AVISO: &str = "Conta feita só com os valores da tabela SIGTAP desta competência. \
Não considera teto, glosa, incentivos nem o que o gestor local paga. Os avisos de quantidade \
e incompatibilidade usam regras ainda não confirmadas com rejeição real.";

/// Regra condicionada da SIGTAP que marca os principais de OCI (Oferta de Cuidados
/// Integrados): os secundários da mesma APAC têm valor zerado. Fonte a confirmar no original
/// (Portaria SAES/MS 2.331/2024, Anexo II) depois da prova no Windows.
pub(crate) const REGRA_OCI: &str = "0009";

/// Dos principais citados em `secundaria_de`, os que têm a regra [`REGRA_OCI`] na competência.
fn principais_com_regra_oci(
    conn: &Connection,
    seq: i64,
    entradas: &[EntradaSimulada],
) -> Result<BTreeSet<String>, ErroConsulta> {
    let principais: BTreeSet<String> = entradas
        .iter()
        .flat_map(|e| e.secundaria_de.keys().cloned())
        .collect();
    let mut achados = BTreeSet::new();
    if principais.is_empty() {
        return Ok(achados);
    }
    let presentes: BTreeSet<String> = crate::util::tabelas(conn, seq)?.into_iter().collect();
    crate::conferencia::ler_ligacao(
        conn,
        seq,
        &presentes,
        ("rl_procedimento_regra_cond", "co_regra_condicionada"),
        &principais,
        |p, regra| {
            if regra == REGRA_OCI {
                achados.insert(p.to_string());
            }
        },
    )?;
    Ok(achados)
}

/// Junta entradas repetidas do mesmo código (soma as quantidades), na ordem da primeira.
fn agrupar(entradas: &[EntradaSimulada]) -> Vec<EntradaSimulada> {
    let mut ordem: Vec<String> = Vec::new();
    let mut soma: BTreeMap<String, (u64, BTreeMap<String, u64>)> = BTreeMap::new();
    for e in entradas {
        if !soma.contains_key(&e.codigo) {
            ordem.push(e.codigo.clone());
        }
        let acc = soma.entry(e.codigo.clone()).or_default();
        acc.0 += e.quantidade;
        for (p, q) in &e.secundaria_de {
            *acc.1.entry(p.clone()).or_insert(0) += q;
        }
    }
    ordem
        .into_iter()
        .map(|c| {
            let (quantidade, secundaria_de) = soma.remove(&c).unwrap_or_default();
            EntradaSimulada {
                codigo: c,
                quantidade,
                secundaria_de,
            }
        })
        .collect()
}

pub(crate) fn simular(
    conn: &Connection,
    seq: i64,
    competencia: &str,
    entradas: &[EntradaSimulada],
    modo: Modo,
) -> Result<Simulacao, ErroConsulta> {
    let entradas = agrupar(entradas);
    let codigos: BTreeSet<String> = entradas.iter().map(|e| e.codigo.clone()).collect();
    let mut valores: BTreeMap<String, (String, i64, i64, i64, String)> = BTreeMap::new();
    let mut st = conn.prepare(
        "SELECT t.co_procedimento, coalesce(t.no_procedimento, ''), t.vl_sa, t.vl_sh, t.vl_sp,
                coalesce(t.co_financiamento, '')
         FROM tb_procedimento t JOIN tb_procedimento__vig v ON v.sa_id = t.sa_id
         WHERE v.vig_ini <= ?1 AND v.vig_fim >= ?1",
    )?;
    let mut r = st.query([seq])?;
    while let Some(x) = r.next()? {
        let cod: String = x.get(0)?;
        if codigos.contains(&cod) {
            valores
                .entry(cod)
                .or_insert((x.get(1)?, x.get(2)?, x.get(3)?, x.get(4)?, x.get(5)?));
        }
    }
    let ref_ = referencia(conn, seq, competencia, &codigos)?;
    let com_regra_oci = if matches!(modo, Modo::Remessa(_)) {
        principais_com_regra_oci(conn, seq, &entradas)?
    } else {
        BTreeSet::new()
    };
    let mut itens = Vec::new();
    let mut nao_encontrados = Vec::new();
    let (mut tot_a, mut tot_h) = (0i64, 0i64);
    let mut por_fin: BTreeMap<String, i64> = BTreeMap::new();
    let mut por_fin_h: BTreeMap<String, i64> = BTreeMap::new();
    for e in &entradas {
        let Some((nome, sa, sh, sp, fin)) = valores.get(&e.codigo) else {
            nao_encontrados.push(e.codigo.clone());
            continue;
        };
        let q = i64::try_from(e.quantidade).unwrap_or(i64::MAX);
        let mut avisos = Vec::new();
        if let Some(max) = ref_.procedimentos.get(&e.codigo).and_then(|p| p.qt_maxima)
            && e.quantidade > u64::from(max)
        {
            avisos.push(format!(
                "Quantidade {} acima da máxima por execução do SIGTAP ({max}). Regra não confirmada.",
                e.quantidade
            ));
        }
        let (isa, ish, isp) = (
            sa.saturating_mul(q),
            sh.saturating_mul(q),
            sp.saturating_mul(q),
        );
        let mut fora = None;
        if let Modo::Remessa(admitidos) = modo {
            let regs = ref_.procedimentos.get(&e.codigo).map(|p| &p.registros);
            if let Some(regs) = regs.filter(|r| !r.is_empty()) {
                if !admitidos.iter().any(|a| regs.contains(*a)) {
                    fora = Some(
                        "O SIGTAP não admite este procedimento em BPA/APAC (SIG-002): não entra no total."
                            .to_string(),
                    );
                }
            } else {
                avisos.push(
                    "Registro (instrumento) do procedimento não conferido: tabela de registros ausente ou vazia."
                        .to_string(),
                );
            }
            if fora.is_none() && *sa == 0 {
                fora = Some(if *sh != 0 || *sp != 0 {
                    "Sem valor ambulatorial (SA = 0); só tem valor hospitalar (SH+SP), que não entra em remessa ambulatorial."
                        .to_string()
                } else {
                    "A tabela não traz valor ambulatorial para este procedimento.".to_string()
                });
            }
            if fora.is_none() && (*sh != 0 || *sp != 0) {
                avisos.push(
                    "Tem também valor hospitalar (SH+SP), que não entra na remessa ambulatorial; só o SA soma. Conferido na produção aprovada de MS (sem norma oficial localizada); complemento e incentivo podem dar valor diferente."
                        .to_string(),
                );
            }
        }
        let sem_valor_regra = e
            .secundaria_de
            .iter()
            .filter(|(p, _)| com_regra_oci.contains(*p))
            .map(|(_, q)| *q)
            .sum::<u64>()
            .min(e.quantidade);
        if sem_valor_regra > 0 && fora.is_none() && *sa != 0 {
            if sem_valor_regra == e.quantidade {
                fora = Some(format!(
                    "Procedimento secundário: o principal da mesma APAC tem a regra condicionada {REGRA_OCI}, então o valor é só o do principal e este não soma."
                ));
            } else {
                avisos.push(format!(
                    "{sem_valor_regra} de {} unidades são secundárias (principal da mesma APAC com a regra condicionada {REGRA_OCI}) e valem zero; só as demais somam.",
                    e.quantidade
                ));
            }
        }
        let (conta_a, conta_h) = match modo {
            Modo::Livre => (isa, ish.saturating_add(isp)),
            Modo::Remessa(_) if fora.is_some() => (0, 0),
            Modo::Remessa(_) => (
                sa.saturating_mul(
                    i64::try_from(e.quantidade - sem_valor_regra).unwrap_or(i64::MAX),
                ),
                0,
            ),
        };
        tot_a = tot_a.saturating_add(conta_a);
        tot_h = tot_h.saturating_add(conta_h);
        if conta_a != 0 {
            let e = por_fin.entry(fin.clone()).or_insert(0);
            *e = e.saturating_add(conta_a);
        }
        if conta_h != 0 {
            let e = por_fin_h.entry(fin.clone()).or_insert(0);
            *e = e.saturating_add(conta_h);
        }
        if *sa == 0 && *sh == 0 && *sp == 0 {
            avisos.push("A tabela não traz valor para este procedimento (0).".to_string());
        }
        itens.push(ItemSimulado {
            codigo: e.codigo.clone(),
            nome: nome.trim().to_string(),
            quantidade: e.quantidade,
            sa_unitario: *sa,
            sh_unitario: *sh,
            sp_unitario: *sp,
            sa: isa,
            sh: ish,
            sp: isp,
            hospitalar: ish.saturating_add(isp),
            financiamento: fin.clone(),
            no_total_ambulatorial: conta_a,
            fora_do_total: fora,
            quantidade_sem_valor_regra_0009: if sem_valor_regra > 0 && *sa != 0 {
                sem_valor_regra
            } else {
                0
            },
            avisos,
        });
    }
    // Incompatibilidade: par com tp_compatibilidade = 2 em algum instrumento e sem exceção
    // registrada. Só entre os procedimentos informados e achados.
    let achados: BTreeSet<&String> = itens.iter().map(|i| &i.codigo).collect();
    let mut pares: BTreeSet<(String, String)> = BTreeSet::new();
    for k in &ref_.incompativeis {
        if k.0 < k.2
            && achados.contains(&k.0)
            && achados.contains(&k.2)
            && !ref_.excecoes.contains(k)
        {
            pares.insert((k.0.clone(), k.2.clone()));
        }
    }
    let incompativeis: Vec<ParIncompativel> = pares
        .into_iter()
        .map(|(a, b)| ParIncompativel { a, b })
        .collect();
    Ok(Simulacao {
        competencia: competencia.to_string(),
        itens,
        nao_encontrados,
        incompativeis,
        modo: match modo {
            Modo::Livre => "livre",
            Modo::Remessa(_) => "ambulatorial",
        }
        .into(),
        total_ambulatorial: tot_a,
        total_hospitalar: tot_h,
        por_financiamento: por_fin,
        por_financiamento_hospitalar: por_fin_h,
        aviso: AVISO.to_string(),
    })
}

impl Consulta {
    /// Simula o valor de `entradas` na tabela da competência (precisa estar carregada).
    pub fn simular_producao(
        &self,
        comp: Competencia,
        entradas: &[EntradaSimulada],
    ) -> Result<Simulacao, ErroConsulta> {
        if entradas.is_empty() {
            return Err(ErroConsulta::Entrada(
                "informe ao menos um procedimento com a quantidade (ex.: 0301010072:10).".into(),
            ));
        }
        let seq = self.exigir(comp)?;
        simular(self.conn(), seq, &comp.to_string(), entradas, Modo::Livre)
    }

    /// Como [`Self::simular_producao`], para remessa BPA/APAC: só SA, só procedimento admitido.
    pub(crate) fn simular_remessa(
        &self,
        comp: Competencia,
        entradas: &[EntradaSimulada],
        registros: &'static [&'static str],
    ) -> Result<Simulacao, ErroConsulta> {
        let seq = self.exigir(comp)?;
        simular(
            self.conn(),
            seq,
            &comp.to_string(),
            entradas,
            Modo::Remessa(registros),
        )
    }
}

/// Lê `CODIGO:QTD` (10 dígitos, quantidade inteira ≥ 1).
pub fn ler_entrada(texto: &str) -> Result<EntradaSimulada, ErroConsulta> {
    let ruim = || {
        ErroConsulta::Entrada(format!(
            "'{texto}' não está no formato CÓDIGO:QUANTIDADE (ex.: 0301010072:10)."
        ))
    };
    let (c, q) = texto.split_once(':').ok_or_else(ruim)?;
    let codigo = crate::ficha::normalizar_codigo(c)?;
    let quantidade: u64 = q.trim().parse().map_err(|_| ruim())?;
    if quantidade == 0 {
        return Err(ruim());
    }
    Ok(EntradaSimulada {
        codigo,
        quantidade,
        secundaria_de: BTreeMap::new(),
    })
}

/// Centavos em reais, `1234` → `12,34`.
pub fn reais(centavos: i64) -> String {
    let s = centavos.unsigned_abs();
    format!(
        "{}{},{:02}",
        if centavos < 0 { "-" } else { "" },
        s / 100,
        s % 100
    )
}

/// Códigos de registro do SIGTAP (rl_procedimento_registro) que cada remessa usa; vêm dos
/// manifestos `bpa.toml` (01, 02) e `apac.toml` (06, 07).
pub(crate) fn registros_do_instrumento(nome: &str) -> &'static [&'static str] {
    if nome == "apac" {
        &["06", "07"]
    } else {
        &["01", "02"]
    }
}

/// Valor SIGTAP de uma remessa (BPA ou APAC) já escrita: a produção do arquivo, procedimento
/// por procedimento, com os valores da competência do cabeçalho. Não leva nada de paciente.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ValorDaRemessa {
    pub tipo: String,
    pub simulacao: Simulacao,
    /// Linhas de produção sem código de procedimento válido ou sem quantidade numérica.
    pub linhas_ignoradas: usize,
    /// APAC cujo corpo 14 vem sem procedimento principal válido: a regra dos secundários (0009)
    /// não pôde ser verificada nelas e o total pode estar acima do que a tabela paga.
    pub apac_sem_principal: usize,
    /// APAC com linhas 13 mas sem corpo 14: mesma limitação.
    pub apac_sem_corpo: usize,
}

impl ValorDaRemessa {
    /// Quantas APAC não puderam ter a regra dos secundários verificada.
    pub fn apac_nao_verificadas(&self) -> usize {
        self.apac_sem_principal + self.apac_sem_corpo
    }

    /// Resumo legível: totais, por financiamento e o que ficou de fora. Sem dado de paciente.
    pub fn texto(&self) -> String {
        use std::fmt::Write;
        let s = &self.simulacao;
        let mut t = String::new();
        let _ = writeln!(
            t,
            "Valor da remessa {} (tabela SIGTAP {}):",
            self.tipo.to_uppercase(),
            s.competencia
        );
        let _ = writeln!(
            t,
            "  Total ambulatorial (SA dos procedimentos admitidos em {}): R$ {}",
            self.tipo.to_uppercase(),
            reais(s.total_ambulatorial)
        );
        let fora: Vec<&ItemSimulado> = s
            .itens
            .iter()
            .filter(|i| i.fora_do_total.is_some())
            .collect();
        if !fora.is_empty() {
            let _ = writeln!(t, "Fora do total ({} procedimento(s)):", fora.len());
            for i in fora {
                let _ = writeln!(
                    t,
                    "  {}: {}",
                    i.codigo,
                    i.fora_do_total.as_deref().unwrap_or("")
                );
            }
        }
        for (titulo, mapa) in [
            ("Por financiamento (ambulatorial, SA)", &s.por_financiamento),
            (
                "Por financiamento (hospitalar, SH+SP)",
                &s.por_financiamento_hospitalar,
            ),
        ] {
            if !mapa.is_empty() {
                let _ = writeln!(t, "{titulo}:");
                for (f, v) in mapa {
                    let f = if f.is_empty() { "sem código" } else { f };
                    let _ = writeln!(t, "  {f}: R$ {}", reais(*v));
                }
            }
        }
        if !s.nao_encontrados.is_empty() {
            let _ = writeln!(
                t,
                "Fora dos totais (sem vigência na competência): {}",
                s.nao_encontrados.join(", ")
            );
        }
        if self.linhas_ignoradas > 0 {
            let _ = writeln!(
                t,
                "Linhas ignoradas (sem procedimento válido ou quantidade): {}",
                self.linhas_ignoradas
            );
        }
        if self.apac_nao_verificadas() > 0 {
            let _ = writeln!(
                t,
                "ATENÇÃO: {} APAC sem procedimento principal informado e {} APAC sem corpo (linha 14): a regra dos procedimentos secundários (0009) não pôde ser verificada nelas e o total pode estar acima do que a tabela paga.",
                self.apac_sem_principal, self.apac_sem_corpo
            );
        }
        let _ = writeln!(t, "{}", s.aviso);
        t
    }
}

/// Diferença de valor SIGTAP entre a remessa antes e depois da correção. Só totais em centavos.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DiferencaDeValor {
    pub competencia_antes: String,
    pub competencia_depois: String,
    pub total_antes: i64,
    pub total_depois: i64,
    /// `total_depois - total_antes`; negativo quando a correção reduziu o valor.
    pub diferenca: i64,
    pub linhas_ignoradas_antes: usize,
    pub linhas_ignoradas_depois: usize,
    /// Verdadeiro quando as competências dos cabeçalhos diferem (a conta usa tabelas distintas).
    pub competencias_diferentes: bool,
}

impl ValorDaRemessa {
    fn total(&self) -> i64 {
        self.simulacao.total_ambulatorial
    }

    /// Compara o valor desta remessa (antes) com o da corrigida (depois).
    pub fn diferenca(&self, depois: &ValorDaRemessa) -> DiferencaDeValor {
        DiferencaDeValor {
            competencia_antes: self.simulacao.competencia.clone(),
            competencia_depois: depois.simulacao.competencia.clone(),
            total_antes: self.total(),
            total_depois: depois.total(),
            diferenca: depois.total() - self.total(),
            linhas_ignoradas_antes: self.linhas_ignoradas,
            linhas_ignoradas_depois: depois.linhas_ignoradas,
            competencias_diferentes: self.simulacao.competencia != depois.simulacao.competencia,
        }
    }
}

impl DiferencaDeValor {
    pub fn texto(&self) -> String {
        let sinal = match self.diferenca {
            d if d > 0 => "+",
            d if d < 0 => "-",
            _ => "",
        };
        let mut t = format!(
            "Valor SIGTAP da remessa: R$ {} -> R$ {} ({sinal}R$ {}).\n",
            reais(self.total_antes),
            reais(self.total_depois),
            reais(self.diferenca.abs())
        );
        if self.competencias_diferentes {
            t += &format!(
                "Atenção: as competências dos cabeçalhos diferem ({} e {}); a conta usa tabelas SIGTAP distintas.\n",
                self.competencia_antes, self.competencia_depois
            );
        }
        if self.linhas_ignoradas_antes != self.linhas_ignoradas_depois {
            t += &format!(
                "Linhas ignoradas (sem procedimento válido ou quantidade): {} -> {}.\n",
                self.linhas_ignoradas_antes, self.linhas_ignoradas_depois
            );
        }
        t += "Conta só com valores da tabela SIGTAP, sem teto, glosa nem incentivo.\n";
        t
    }
}

/// Nome do instrumento, competência, produção, linhas ignoradas e APAC sem principal/sem corpo.
pub(crate) type ProducaoDaRemessa = (
    &'static str,
    Competencia,
    Vec<EntradaSimulada>,
    usize,
    (usize, usize),
);

impl Consulta {
    /// Competência do cabeçalho e produção (código e quantidade somados) de uma remessa BPA ou
    /// APAC, mais o número de linhas ignoradas. Só estrutura e contagens, nada de paciente.
    pub(crate) fn producao_da_remessa(
        tipo: crate::conferencia::TipoRemessa,
        dados: &[u8],
    ) -> Result<ProducaoDaRemessa, ErroConsulta> {
        use crate::conferencia::TipoRemessa;
        let (nome, leiaute) = match tipo {
            TipoRemessa::Bpa => ("bpa", sa_validate::Leiaute::bpa()),
            TipoRemessa::Apac => ("apac", sa_validate::Leiaute::apac()),
            _ => {
                return Err(ErroConsulta::Entrada(
                    "só BPA e APAC têm procedimento e quantidade para valorizar; use tipo bpa ou apac."
                        .into(),
                ));
            }
        };
        let comp = sa_validate::competencia_do_cabecalho(&leiaute, dados)
            .and_then(|c| Competencia::de_texto(&c).ok())
            .ok_or_else(|| {
                ErroConsulta::Entrada(
                    "não achei a competência no cabeçalho do arquivo; confira se é uma remessa do tipo informado."
                        .into(),
                )
            })?;
        let (soma, linhas_ignoradas) = sa_validate::producao_por_procedimento(&leiaute, dados);
        let sec = if nome == "apac" {
            sa_validate::secundarios_por_principal(&leiaute, dados)
        } else {
            sa_validate::SecundariosDaApac::default()
        };
        let nao_verificadas = (sec.apac_sem_principal, sec.apac_sem_corpo);
        let mut secundarias = sec.por_codigo;
        let entradas: Vec<EntradaSimulada> = soma
            .into_iter()
            .filter(|(_, q)| *q > 0)
            .map(|(codigo, quantidade)| {
                let secundaria_de = secundarias.remove(&codigo).unwrap_or_default();
                EntradaSimulada {
                    codigo,
                    quantidade,
                    secundaria_de,
                }
            })
            .collect();
        if entradas.is_empty() {
            return Err(ErroConsulta::Entrada(
                "o arquivo não tem linha de produção com procedimento e quantidade maiores que zero.".into(),
            ));
        }
        Ok((nome, comp, entradas, linhas_ignoradas, nao_verificadas))
    }

    /// Soma o valor da tabela SIGTAP da competência do arquivo para a produção dele.
    /// Só BPA e APAC; a competência do cabeçalho precisa estar carregada.
    pub fn valorizar_remessa(
        &self,
        tipo: crate::conferencia::TipoRemessa,
        dados: &[u8],
    ) -> Result<ValorDaRemessa, ErroConsulta> {
        let (nome, comp, entradas, linhas_ignoradas, (apac_sem_principal, apac_sem_corpo)) =
            Self::producao_da_remessa(tipo, dados)?;
        Ok(ValorDaRemessa {
            tipo: nome.into(),
            simulacao: self.simular_remessa(comp, &entradas, registros_do_instrumento(nome))?,
            linhas_ignoradas,
            apac_sem_principal,
            apac_sem_corpo,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn diferenca_de_valor_mostra_sinal_e_avisa_competencia_distinta() {
        let c = banco();
        let mk = |q: u64, comp: &str| ValorDaRemessa {
            tipo: "bpa".into(),
            simulacao: simular(&c, 5, comp, &[e("0000000001", q)], Modo::Livre).unwrap(),
            linhas_ignoradas: 0,
            apac_sem_principal: 0,
            apac_sem_corpo: 0,
        };
        let d = mk(3, "202608").diferenca(&mk(2, "202608"));
        assert_eq!(
            (d.total_antes, d.total_depois, d.diferenca),
            (3000, 2000, -1000)
        );
        assert!(!d.competencias_diferentes);
        assert!(
            d.texto().contains("R$ 30,00 -> R$ 20,00 (-R$ 10,00)"),
            "{}",
            d.texto()
        );
        let d = mk(2, "202608").diferenca(&mk(3, "202609"));
        assert!(d.competencias_diferentes);
        assert!(d.texto().contains("(+R$ 10,00)") && d.texto().contains("Atenção"));
    }

    fn banco() -> Connection {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch(
            "CREATE TABLE sa_tabela(seq INTEGER, tabela TEXT);
             CREATE TABLE tb_procedimento(sa_id INTEGER, co_procedimento TEXT, no_procedimento TEXT, tp_sexo TEXT, vl_idade_minima INTEGER, vl_idade_maxima INTEGER, qt_maxima_execucao INTEGER, vl_sa INTEGER, vl_sh INTEGER, vl_sp INTEGER, co_financiamento TEXT);
             CREATE TABLE tb_procedimento__vig(sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);
             CREATE TABLE rl_procedimento_compativel(sa_id INTEGER, co_procedimento_principal TEXT, co_registro_principal TEXT, co_procedimento_compativel TEXT, co_registro_compativel TEXT, tp_compatibilidade TEXT, qt_permitida INTEGER);
             CREATE TABLE rl_procedimento_compativel__vig(sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);
             INSERT INTO sa_tabela VALUES (5,'tb_procedimento'),(5,'rl_procedimento_compativel');
             INSERT INTO tb_procedimento VALUES
               (1,'0000000001','CONSULTA A','I',9999,9999,2,1000,0,0,'01'),
               (2,'0000000002','EXAME B','I',9999,9999,9999,250,0,0,'01'),
               (3,'0000000003','CIRURGIA C','I',9999,9999,9999,0,10000,5050,'04'),
               (4,'0000000004','ANTIGO D','I',9999,9999,9999,99,0,0,'01');
             INSERT INTO tb_procedimento__vig VALUES (1,3,9),(2,3,9),(3,3,9),(4,1,4);
             INSERT INTO rl_procedimento_compativel VALUES (1,'0000000001','02','0000000002','02','2',0);
             INSERT INTO rl_procedimento_compativel__vig VALUES (1,3,9);",
        )
        .unwrap();
        c
    }

    fn e(c: &str, q: u64) -> EntradaSimulada {
        EntradaSimulada {
            codigo: c.into(),
            quantidade: q,
            secundaria_de: Default::default(),
        }
    }

    #[test]
    fn soma_valores_da_tabela_e_separa_ambulatorial_de_hospitalar() {
        let c = banco();
        let s = simular(
            &c,
            5,
            "202608",
            &[
                e("0000000001", 2),
                e("0000000003", 3),
                e("0000000001", 0),
                e("0000000004", 1),
                e("0000000099", 1),
            ],
            Modo::Livre,
        )
        .unwrap();
        assert_eq!(s.itens.len(), 2, "o 0004 não vigora; o 0099 não existe");
        assert_eq!(s.nao_encontrados, ["0000000004", "0000000099"]);
        assert_eq!(s.total_ambulatorial, 2000);
        assert_eq!(s.total_hospitalar, 3 * (10000 + 5050));
        let p3 = &s.itens[1];
        assert_eq!(
            (p3.sa, p3.sh, p3.sp, p3.hospitalar),
            (0, 30000, 15150, 45150)
        );
        assert_eq!(s.por_financiamento["01"], 2000);
        // Financiamento separado: SA num mapa, SH+SP no outro; sem linha zerada.
        assert_eq!(s.por_financiamento.get("04"), None);
        assert_eq!(s.por_financiamento_hospitalar["04"], 45150);
        assert_eq!(s.por_financiamento_hospitalar.get("01"), None);
    }

    #[test]
    fn texto_da_remessa_mostra_totais_e_o_que_ficou_fora() {
        let c = banco();
        let simulacao = simular(
            &c,
            5,
            "202608",
            &[e("0000000001", 2), e("0000000003", 3), e("0000000099", 1)],
            Modo::Remessa(&["01", "02"]),
        )
        .unwrap();
        let v = ValorDaRemessa {
            tipo: "bpa".into(),
            simulacao,
            linhas_ignoradas: 2,
            apac_sem_principal: 0,
            apac_sem_corpo: 0,
        };
        let t = v.texto();
        assert!(!t.contains("ATENÇÃO"), "{t}");
        let t2 = ValorDaRemessa {
            apac_sem_principal: 2,
            apac_sem_corpo: 1,
            ..v.clone()
        }
        .texto();
        assert!(
            t2.contains("2 APAC sem procedimento principal") && t2.contains("1 APAC sem corpo"),
            "{t2}"
        );
        assert!(
            t.contains("Valor da remessa BPA (tabela SIGTAP 202608)"),
            "{t}"
        );
        assert!(
            t.contains("Total ambulatorial (SA dos procedimentos admitidos em BPA): R$ 20,00"),
            "{t}"
        );
        assert!(!t.contains("Hospitalar") && !t.contains("Total:"), "{t}");
        assert!(
            t.contains("Fora do total (1 procedimento(s))")
                && t.contains("0000000003: Sem valor ambulatorial"),
            "{t}"
        );
        assert!(t.contains("01: R$ 20,00"), "{t}");
        assert!(t.contains("0000000099"), "{t}");
        assert!(t.contains("Linhas ignoradas"), "{t}");
        assert!(
            t.contains("não considera teto") || t.contains("Não considera teto"),
            "{t}"
        );
    }

    #[test]
    fn avisa_quantidade_acima_da_maxima_e_incompatibilidade() {
        let c = banco();
        let s = simular(
            &c,
            5,
            "202608",
            &[e("0000000001", 3), e("0000000002", 1)],
            Modo::Livre,
        )
        .unwrap();
        assert!(s.itens[0].avisos[0].contains("acima da máxima"));
        assert!(s.itens[1].avisos.is_empty());
        assert_eq!(
            s.incompativeis,
            [ParIncompativel {
                a: "0000000001".into(),
                b: "0000000002".into()
            }]
        );
        let so_um = simular(&c, 5, "202608", &[e("0000000001", 1)], Modo::Livre).unwrap();
        assert!(so_um.incompativeis.is_empty() && so_um.itens[0].avisos.is_empty());
    }

    #[test]
    fn entrada_e_reais() {
        assert_eq!(ler_entrada("0301010072:10").unwrap(), e("0301010072", 10));
        assert!(ler_entrada("0301010072").is_err());
        assert!(ler_entrada("0301010072:0").is_err());
        assert!(ler_entrada("0301010072:x").is_err());
        assert_eq!(reais(1234), "12,34");
        assert_eq!(reais(5), "0,05");
    }

    #[test]
    fn remessa_soma_so_o_sa_e_deixa_de_fora_o_que_o_sigtap_nao_admite() {
        let c = banco();
        c.execute_batch(
            "CREATE TABLE rl_procedimento_registro(sa_id INTEGER, co_procedimento TEXT, co_registro TEXT);
             CREATE TABLE rl_procedimento_registro__vig(sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);
             INSERT INTO sa_tabela VALUES (5,'rl_procedimento_registro');
             INSERT INTO tb_procedimento VALUES (5,'0000000005','AMBULATORIAL E HOSPITALAR','I',9999,9999,9999,8569,6815,1754,'04');
             INSERT INTO tb_procedimento__vig VALUES (5,3,9);
             INSERT INTO rl_procedimento_registro VALUES
               (1,'0000000001','01'),(2,'0000000003','04'),(3,'0000000005','06');
             INSERT INTO rl_procedimento_registro__vig VALUES (1,3,9),(2,3,9),(3,3,9);",
        )
        .unwrap();
        let ent = [e("0000000001", 2), e("0000000003", 1), e("0000000005", 1)];
        let apac = simular(&c, 5, "202608", &ent, Modo::Remessa(&["06", "07"])).unwrap();
        assert_eq!(apac.modo, "ambulatorial");
        // 0005 soma só o SA (85,69); 0001 não é APAC; 0003 é só AIH e fica fora.
        assert_eq!((apac.total_ambulatorial, apac.total_hospitalar), (8569, 0));
        let fora: Vec<_> = apac
            .itens
            .iter()
            .filter(|i| i.fora_do_total.is_some())
            .map(|i| i.codigo.as_str())
            .collect();
        assert_eq!(fora, ["0000000001", "0000000003"]);
        assert!(
            apac.itens[2]
                .avisos
                .iter()
                .any(|a| a.contains("valor hospitalar"))
        );
        assert_eq!(apac.por_financiamento.get("04"), Some(&8569));
        // 0001 (só BPA) e 0003 (só AIH) ficaram fora: não geram linha de financiamento zerada.
        assert_eq!(apac.por_financiamento.get("01"), None);
        assert!(apac.por_financiamento_hospitalar.is_empty());
        let bpa = simular(&c, 5, "202608", &ent, Modo::Remessa(&["01", "02"])).unwrap();
        assert_eq!(bpa.total_ambulatorial, 2000);
        // Modo livre: dois totais, e o item 0005 aparece nos dois (nenhuma soma única).
        let livre = simular(&c, 5, "202608", &ent, Modo::Livre).unwrap();
        assert_eq!(livre.modo, "livre");
        assert_eq!(livre.total_ambulatorial, 2000 + 8569);
        assert_eq!(livre.total_hospitalar, 15050 + 6815 + 1754);
    }
    #[test]
    fn secundarios_de_oci_valem_zero_por_apac_e_so_com_a_regra_vigente() {
        let c = banco();
        c.execute_batch(
            "CREATE TABLE rl_procedimento_registro(sa_id INTEGER, co_procedimento TEXT, co_registro TEXT);
             CREATE TABLE rl_procedimento_registro__vig(sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);
             CREATE TABLE rl_procedimento_regra_cond(sa_id INTEGER, co_procedimento TEXT, co_regra_condicionada TEXT);
             CREATE TABLE rl_procedimento_regra_cond__vig(sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);
             INSERT INTO sa_tabela VALUES (5,'rl_procedimento_registro'),(5,'rl_procedimento_regra_cond'),
               (4,'tb_procedimento'),(4,'rl_procedimento_registro'),(4,'rl_procedimento_regra_cond');
             INSERT INTO tb_procedimento VALUES
               (5,'0000000010','PRINCIPAL OCI','I',9999,9999,9999,12500,0,0,'04'),
               (6,'0000000011','SECUNDARIO','I',9999,9999,9999,8569,0,0,'04'),
               (7,'0000000012','PRINCIPAL COMUM','I',9999,9999,9999,3000,0,0,'04');
             INSERT INTO tb_procedimento__vig VALUES (5,3,9),(6,3,9),(7,3,9);
             INSERT INTO rl_procedimento_registro VALUES (1,'0000000010','06'),(2,'0000000011','06'),(3,'0000000012','06');
             INSERT INTO rl_procedimento_registro__vig VALUES (1,3,9),(2,3,9),(3,3,9);
             -- regra 0009 só no principal de OCI, vigente da competência 5 em diante.
             INSERT INTO rl_procedimento_regra_cond VALUES (1,'0000000010','0009'),(2,'0000000012','0012');
             INSERT INTO rl_procedimento_regra_cond__vig VALUES (1,5,9),(2,3,9);",
        )
        .unwrap();
        let sec = |pares: &[(&str, u64)]| -> BTreeMap<String, u64> {
            pares.iter().map(|(p, q)| ((*p).to_string(), *q)).collect()
        };
        // Um arquivo mistura APAC de OCI (principal 10) e comum (principal 12): o secundário 11
        // tem 2 unidades na APAC de OCI e 1 na comum; só as 2 da OCI valem zero.
        let ent = [
            EntradaSimulada {
                secundaria_de: BTreeMap::new(),
                ..e("0000000010", 1)
            },
            EntradaSimulada {
                secundaria_de: sec(&[("0000000010", 2), ("0000000012", 1)]),
                ..e("0000000011", 3)
            },
            e("0000000012", 1),
        ];
        let s = simular(&c, 5, "202608", &ent, Modo::Remessa(&["06", "07"])).unwrap();
        let sec_item = &s.itens[1];
        assert_eq!(sec_item.quantidade_sem_valor_regra_0009, 2);
        assert_eq!(sec_item.no_total_ambulatorial, 8569);
        assert!(sec_item.fora_do_total.is_none());
        assert!(sec_item.avisos.iter().any(|a| a.contains("0009")));
        assert_eq!(s.total_ambulatorial, 12500 + 8569 + 3000);
        // Só secundário, todo dentro da APAC de OCI: fica fora, com o motivo.
        let so_oci = [
            e("0000000010", 1),
            EntradaSimulada {
                secundaria_de: sec(&[("0000000010", 2)]),
                ..e("0000000011", 2)
            },
        ];
        let s = simular(&c, 5, "202608", &so_oci, Modo::Remessa(&["06", "07"])).unwrap();
        assert_eq!(s.total_ambulatorial, 12500);
        let motivo = s.itens[1].fora_do_total.as_deref().unwrap();
        assert!(
            motivo.contains("Procedimento secundário") && motivo.contains("0009"),
            "{motivo}"
        );
        // 3 unidades, 1 delas em APAC de OCI: só as 2 fora da OCI somam.
        let tres = [
            e("0000000010", 1),
            e("0000000012", 1),
            EntradaSimulada {
                secundaria_de: sec(&[("0000000010", 1)]),
                ..e("0000000011", 3)
            },
        ];
        let s = simular(&c, 5, "202608", &tres, Modo::Remessa(&["06", "07"])).unwrap();
        assert_eq!(s.itens[2].no_total_ambulatorial, 2 * 8569);
        assert_eq!(s.total_ambulatorial, 12500 + 3000 + 2 * 8569);
        // Competência anterior à regra (vigência começa em 5): o secundário soma normalmente.
        let antes = simular(&c, 4, "202607", &so_oci, Modo::Remessa(&["06", "07"])).unwrap();
        assert_eq!(antes.total_ambulatorial, 12500 + 2 * 8569);
        assert_eq!(antes.itens[1].quantidade_sem_valor_regra_0009, 0);
        // BPA e simulador livre não olham a regra.
        let livre = simular(&c, 5, "202608", &so_oci, Modo::Livre).unwrap();
        assert_eq!(livre.total_ambulatorial, 12500 + 2 * 8569);
    }
}
