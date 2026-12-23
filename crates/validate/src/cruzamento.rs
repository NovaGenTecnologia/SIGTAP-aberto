//! Cruzamento das linhas de produção com o SIGTAP da competência (regras `SIG-*`).
//!
//! Quais campos entram vem do manifesto (`papel` do campo e `instrumentos` do registro).
//! Nenhum valor de paciente vai para o relatório: só linha, campo e regra.

use crate::conferir::{Acum, aparar, data_valida, em_branco, numero, valor};
use crate::manifesto::{Leiaute, Papel, Registro};
use crate::sigtap::{ProcedimentoSigtap, ReferenciaSigtap};
use std::collections::{BTreeSet, HashMap};

/// Códigos de procedimento distintos que o arquivo cita (10 dígitos), para o aplicativo
/// buscar só esses no SIGTAP.
pub fn codigos_de_procedimento(leiaute: &Leiaute, dados: &[u8]) -> BTreeSet<String> {
    let mut s = BTreeSet::new();
    for linha in dados.split(|b| *b == b'\n') {
        let linha = linha.strip_suffix(b"\r").unwrap_or(linha);
        let Some(reg) = registro_da_linha(leiaute, linha) else {
            continue;
        };
        for c in reg
            .campos
            .iter()
            .filter(|c| c.papel == Some(Papel::Procedimento))
        {
            if let Some(cod) = codigo(valor(linha, c)) {
                s.insert(cod);
            }
        }
    }
    s
}

/// Quantidade produzida por procedimento (10 dígitos), somada em todas as linhas de produção
/// do arquivo (BPA-C, BPA-I e ações da APAC). Só código e quantidade: nada de paciente.
/// Linha sem código válido ou com quantidade não numérica fica de fora; o número de linhas
/// ignoradas vai no segundo valor.
pub fn producao_por_procedimento(
    leiaute: &Leiaute,
    dados: &[u8],
) -> (std::collections::BTreeMap<String, u64>, usize) {
    let mut soma = std::collections::BTreeMap::new();
    let mut ignoradas = 0usize;
    for linha in dados.split(|b| *b == b'\n') {
        let linha = linha.strip_suffix(b"\r").unwrap_or(linha);
        let Some(reg) = registro_da_linha(leiaute, linha) else {
            continue;
        };
        let proc_ = reg
            .campos
            .iter()
            .find(|c| c.papel == Some(Papel::Procedimento));
        let qtd = reg.campos.iter().find(|c| {
            matches!(
                c.papel,
                Some(Papel::Quantidade | Papel::QuantidadeConsolidada)
            )
        });
        let (Some(p), Some(q)) = (proc_, qtd) else {
            continue;
        };
        match (codigo(valor(linha, p)), numero(valor(linha, q))) {
            (Some(cod), Some(n)) => {
                let e: &mut u64 = soma.entry(cod).or_insert(0);
                *e = e.saturating_add(n);
            }
            _ => ignoradas += 1,
        }
    }
    (soma, ignoradas)
}

/// O que a APAC permite saber sobre procedimentos secundários: `por_codigo` é
/// `código → principal → quantidade` (só onde o principal da mesma APAC é conhecido). Os dois
/// contadores dizem em quantas APAC a relação principal × secundário NÃO pôde ser verificada:
/// corpo 14 sem procedimento principal válido (em branco ou fora do formato) e número de APAC
/// com linhas 13 mas sem corpo 14. O principal nunca é deduzido das linhas 13.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SecundariosDaApac {
    pub por_codigo: std::collections::BTreeMap<String, std::collections::BTreeMap<String, u64>>,
    pub apac_sem_principal: usize,
    pub apac_sem_corpo: usize,
}

/// Quantidade de cada procedimento lançado como NÃO principal numa APAC, agrupada pelo
/// procedimento principal da mesma APAC. Usa o corpo 14 (número da APAC e procedimento
/// principal) e as linhas 13 (número da APAC, procedimento e quantidade); procedimento igual ao
/// principal da própria APAC não conta. Só códigos, quantidades e contagens: nada de paciente.
/// Vale só para o leiaute da APAC (campos `apa-num`, `apa-codprinc`, `pap-num`, `pap-codproc`,
/// `pap-qtdprod`); em outro leiaute devolve vazio.
pub fn secundarios_por_principal(leiaute: &Leiaute, dados: &[u8]) -> SecundariosDaApac {
    let mut saida = SecundariosDaApac::default();
    let acha = |id: &str| leiaute.registros.iter().find(|r| r.id == id);
    let (Some(r14), Some(r13)) = (acha("14"), acha("13")) else {
        return saida;
    };
    let campo = |r: &'_ Registro, nome: &str| r.campos.iter().find(|c| c.nome == nome).cloned();
    let (Some(a_num), Some(a_prin), Some(p_num), Some(p_cod), Some(p_qtd)) = (
        campo(r14, "apa-num"),
        campo(r14, "apa-codprinc"),
        campo(r13, "pap-num"),
        campo(r13, "pap-codproc"),
        campo(r13, "pap-qtdprod"),
    ) else {
        return saida;
    };
    let linhas: Vec<&[u8]> = dados
        .split(|b| *b == b'\n')
        .map(|l| l.strip_suffix(b"\r").unwrap_or(l))
        .collect();
    let mut principal: HashMap<Vec<u8>, String> = HashMap::new();
    let mut com_corpo: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    for l in &linhas {
        if l.get(..2) != Some(b"14") {
            continue;
        }
        com_corpo.insert(aparar(valor(l, &a_num)).to_vec());
        match codigo(valor(l, &a_prin)) {
            Some(cod) => {
                principal.insert(aparar(valor(l, &a_num)).to_vec(), cod);
            }
            None => saida.apac_sem_principal += 1,
        }
    }
    let mut sem_corpo: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    for l in &linhas {
        if l.get(..2) != Some(b"13") {
            continue;
        }
        let num = aparar(valor(l, &p_num));
        if !com_corpo.contains(num) {
            sem_corpo.insert(num.to_vec());
            continue;
        }
        let Some(prin) = principal.get(num) else {
            continue;
        };
        if let (Some(cod), Some(n)) = (codigo(valor(l, &p_cod)), numero(valor(l, &p_qtd)))
            && &cod != prin
            && n > 0
        {
            let e = saida
                .por_codigo
                .entry(cod)
                .or_default()
                .entry(prin.clone())
                .or_insert(0);
            *e = e.saturating_add(n);
        }
    }
    saida.apac_sem_corpo = sem_corpo.len();
    saida
}

fn registro_da_linha<'a>(leiaute: &'a Leiaute, linha: &[u8]) -> Option<&'a Registro> {
    let id = linha.get(..2)?;
    leiaute
        .registros
        .iter()
        .find(|r| r.id.as_bytes() == id && !r.instrumentos.is_empty())
}

fn codigo(v: &[u8]) -> Option<String> {
    let t = aparar(v);
    if t.len() == 10 && t.iter().all(u8::is_ascii_digit) {
        Some(String::from_utf8_lossy(t).into_owned())
    } else {
        None
    }
}

/// Idade em meses completos no fim da competência, como intervalo `(mín, máx)`: sem o dia
/// do mês de nascimento comparado ao dia da produção, o valor exato pode ser um mês a menos.
fn meses_de_vida(nasc: &[u8], competencia: &str) -> Option<(u32, u32)> {
    if !data_valida(nasc) || competencia.len() != 6 {
        return None;
    }
    let n = |b: &[u8]| numero(b).and_then(|x| u32::try_from(x).ok());
    let (an, mn) = (n(&nasc[0..4])?, n(&nasc[4..6])?);
    let (ac, mc) = (
        n(competencia.as_bytes().get(0..4)?)?,
        n(competencia.as_bytes().get(4..6)?)?,
    );
    let dif = (ac * 12 + mc).checked_sub(an * 12 + mn)?;
    Some((dif.saturating_sub(1), dif))
}

fn idade_fora(p: &ProcedimentoSigtap, (de, ate): (u32, u32)) -> bool {
    p.idade_min_meses.is_some_and(|min| ate < min) || p.idade_max_meses.is_some_and(|max| de > max)
}

/// Cruza uma linha de produção com o SIGTAP. `competencia` é a do cabeçalho do arquivo.
pub(crate) fn cruzar(
    reg: &Registro,
    linha: &[u8],
    n: usize,
    competencia: &str,
    sigtap: &ReferenciaSigtap,
    ac: &mut Acum,
) {
    if reg.instrumentos.is_empty() {
        return;
    }
    let campo = |papel: Papel| reg.campos.iter().find(|c| c.papel == Some(papel));
    let Some(cp) = campo(Papel::Procedimento) else {
        return;
    };
    let Some(cod) = codigo(valor(linha, cp)) else {
        return;
    };
    let Some(proc_) = sigtap.procedimentos.get(&cod) else {
        ac.marcar("SIG-001", Some(reg), Some(cp), Some(n), None);
        return;
    };
    if !reg.instrumentos.iter().any(|i| proc_.registros.contains(i)) {
        ac.marcar("SIG-002", Some(reg), Some(cp), Some(n), None);
    }
    if let Some(c) = campo(Papel::Cbo) {
        let v = aparar(valor(linha, c));
        if !v.is_empty() && !proc_.cbos.is_empty() && !proc_.cbos.iter().any(|x| x.as_bytes() == v)
        {
            ac.marcar("SIG-003", Some(reg), Some(c), Some(n), None);
        }
    }
    // Pode haver mais de um CID por linha (APAC 13: principal e secundário).
    for c in reg.campos.iter().filter(|c| c.papel == Some(Papel::Cid)) {
        let v = aparar(valor(linha, c));
        if !v.is_empty() && !proc_.cids.is_empty() && !proc_.cids.iter().any(|x| x.as_bytes() == v)
        {
            ac.marcar("SIG-004", Some(reg), Some(c), Some(n), None);
        }
    }
    if let Some(c) = campo(Papel::Sexo) {
        let v = aparar(valor(linha, c));
        if let (Some(exigido), [dado @ (b'M' | b'F')]) = (proc_.sexo, v)
            && exigido != *dado
        {
            ac.marcar("SIG-005", Some(reg), Some(c), Some(n), None);
        }
    }
    let faixa = if let Some(c) = campo(Papel::Nascimento)
        && !em_branco(valor(linha, c))
    {
        meses_de_vida(valor(linha, c), competencia).map(|f| (c, f))
    } else if let Some(c) = campo(Papel::IdadeAnos)
        && let Some(anos) = numero(valor(linha, c)).and_then(|a| u32::try_from(a).ok())
    {
        Some((c, (anos * 12, anos * 12 + 11)))
    } else {
        None
    };
    // Só onde a linha é de um paciente: no BPA-C a quantidade é a soma de vários atendimentos.
    if let Some(c) = campo(Papel::Quantidade)
        && let Some(max) = proc_.qt_maxima
        && numero(valor(linha, c)).is_some_and(|q| q > u64::from(max))
    {
        ac.marcar("SIG-007", Some(reg), Some(c), Some(n), None);
    }
    conferir_atributos(reg, linha, n, proc_, ac);
    if let Some((c, f)) = faixa
        && idade_fora(proc_, f)
    {
        ac.marcar("SIG-006", Some(reg), Some(c), Some(n), None);
    }
}

/// Atributos complementares do SIGTAP (`rl_procedimento_detalhe`) que mudam o que a linha
/// precisa trazer. Só entram atributos cuja aplicação está escrita nos manuais oficiais do
/// SIA (BPA, APAC) ou no nome do atributo no `tb_detalhe` do SIGTAP.
fn conferir_atributos(
    reg: &Registro,
    linha: &[u8],
    n: usize,
    p: &ProcedimentoSigtap,
    ac: &mut Acum,
) {
    let tem = |a: &str| p.atributos.contains(a);
    let campos = |papel: Papel| reg.campos.iter().filter(move |c| c.papel == Some(papel));
    let vazio = |papel: Papel| {
        let mut it = campos(papel).peekable();
        it.peek().is_some() && it.all(|c| sem_valor(linha, c, papel))
    };
    // 021 Não Exige CBO: o CBO em branco deixa de ser falta (Manual do BPA, BPA-C).
    if tem("021") {
        for c in campos(Papel::Cbo).filter(|c| em_branco(valor(linha, c))) {
            ac.desmarcar("LEI-005", reg, c, n);
        }
    }
    let primeiro = |papel: Papel| campos(papel).next();
    // 009 Exige CPF/CNS: um dos dois basta. 034 (Não exige) e 058 (CPF) são independentes.
    if tem("009")
        && vazio(Papel::Cns)
        && vazio(Papel::Cpf)
        && let Some(c) = primeiro(Papel::Cns)
    {
        ac.marcar("SIG-009", Some(reg), Some(c), Some(n), None);
    }
    if tem("058")
        && vazio(Papel::Cpf)
        && let Some(c) = primeiro(Papel::Cpf)
    {
        ac.marcar("SIG-010", Some(reg), Some(c), Some(n), None);
    }
    if tem("048")
        && vazio(Papel::Cid)
        && let Some(c) = primeiro(Papel::Cid)
    {
        ac.marcar("SIG-011", Some(reg), Some(c), Some(n), None);
    }
    // 012 vale para o BPA consolidado, onde a idade é campo do papel idade_anos sem data de nascimento.
    if tem("012")
        && reg.instrumentos.iter().any(|i| i == "01")
        && vazio(Papel::IdadeAnos)
        && let Some(c) = primeiro(Papel::IdadeAnos)
    {
        ac.marcar("SIG-012", Some(reg), Some(c), Some(n), None);
    }
    if tem("037")
        && vazio(Papel::CnpjFornecedor)
        && let Some(c) = primeiro(Papel::CnpjFornecedor)
    {
        ac.marcar("SIG-013", Some(reg), Some(c), Some(n), None);
    }
    if tem("038")
        && (vazio(Papel::Servico) || vazio(Papel::Classificacao))
        && let Some(c) = primeiro(Papel::Servico)
    {
        ac.marcar("SIG-014", Some(reg), Some(c), Some(n), None);
    }
}

/// Campo em branco; para CNS e CPF, também só zeros (zerado vale como ausente).
fn sem_valor(linha: &[u8], c: &crate::manifesto::Campo, papel: Papel) -> bool {
    let v = valor(linha, c);
    em_branco(v)
        || (matches!(papel, Papel::Cns | Papel::Cpf) && v.iter().all(|b| *b == b'0' || *b == b' '))
}

/// Procedimento de uma linha de APAC, guardado para a conferência de incompatibilidade.
pub(crate) struct ItemApac<'a> {
    pub linha: usize,
    pub codigo: String,
    pub reg: &'a Registro,
    pub campo_proc: &'a crate::manifesto::Campo,
    /// Campo e valor da quantidade, quando o registro tem (a linha 13 tem; o corpo 14 não).
    pub quantidade: Option<(&'a crate::manifesto::Campo, Option<u64>)>,
}

/// Itens (procedimento) agrupados pelo número do documento (APAC).
pub(crate) type PorDocumento<'a> = HashMap<Vec<u8>, Vec<ItemApac<'a>>>;

/// Guarda o procedimento da linha sob o número do documento (`campo_num`), se for citável.
pub(crate) fn coletar<'a>(
    reg: &'a Registro,
    campo_num: &crate::manifesto::Campo,
    linha: &[u8],
    n: usize,
    saida: &mut PorDocumento<'a>,
) {
    if reg.instrumentos.is_empty() {
        return;
    }
    let Some(cp) = reg
        .campos
        .iter()
        .find(|c| c.papel == Some(Papel::Procedimento))
    else {
        return;
    };
    let Some(cod) = codigo(valor(linha, cp)) else {
        return;
    };
    let quantidade = reg
        .campos
        .iter()
        .find(|c| c.papel == Some(Papel::Quantidade))
        .map(|c| (c, numero(valor(linha, c))));
    saida
        .entry(aparar(valor(linha, campo_num)).to_vec())
        .or_default()
        .push(ItemApac {
            linha: n,
            codigo: cod,
            reg,
            campo_proc: cp,
            quantidade,
        });
}

/// `SIG-008`: pares de procedimentos da mesma APAC que o SIGTAP marca como incompatíveis.
/// O mesmo código repetido não conta; a ocorrência é apontada na linha do segundo item.
pub(crate) fn conferir_incompatibilidade(
    por_doc: &PorDocumento<'_>,
    sigtap: &ReferenciaSigtap,
    ac: &mut Acum,
) {
    if sigtap.incompativeis.is_empty() {
        return;
    }
    for itens in por_doc.values() {
        for (j, b) in itens.iter().enumerate() {
            for a in &itens[..j] {
                if a.codigo != b.codigo && par_incompativel(a, b, sigtap) {
                    ac.marcar(
                        "SIG-008",
                        Some(b.reg),
                        Some(b.campo_proc),
                        Some(b.linha),
                        None,
                    );
                    break;
                }
            }
        }
    }
}

/// `SIG-015`: quantidade de um item da APAC acima da `qt_permitida` do par principal → compatível.
/// O principal é o item do registro sem campo de quantidade (corpo 14); os demais, com
/// quantidade, são os compatíveis. Compara a linha, sem somar linhas do mesmo código.
pub(crate) fn conferir_quantidade_compativel(
    por_doc: &PorDocumento<'_>,
    sigtap: &ReferenciaSigtap,
    ac: &mut Acum,
) {
    if sigtap.qt_permitida.is_empty() {
        return;
    }
    for itens in por_doc.values() {
        for p in itens.iter().filter(|i| i.quantidade.is_none()) {
            for c in itens.iter().filter(|i| i.codigo != p.codigo) {
                let Some((campo_qtd, Some(qtd))) = c.quantidade else {
                    continue;
                };
                let limite = p
                    .reg
                    .instrumentos
                    .iter()
                    .flat_map(|rp| c.reg.instrumentos.iter().map(move |rc| (rp, rc)))
                    .filter_map(|(rp, rc)| {
                        sigtap.qt_permitida.get(&(
                            p.codigo.clone(),
                            rp.clone(),
                            c.codigo.clone(),
                            rc.clone(),
                        ))
                    })
                    .max();
                if limite.is_some_and(|l| qtd > u64::from(*l)) {
                    ac.marcar("SIG-015", Some(c.reg), Some(campo_qtd), Some(c.linha), None);
                }
            }
        }
    }
}

fn par_incompativel(a: &ItemApac<'_>, b: &ItemApac<'_>, s: &ReferenciaSigtap) -> bool {
    let mut achou = false;
    for ra in &a.reg.instrumentos {
        for rb in &b.reg.instrumentos {
            let k = (a.codigo.clone(), ra.clone(), b.codigo.clone(), rb.clone());
            if s.excecoes.contains(&k) {
                return false;
            }
            achou |= s.incompativeis.contains(&k);
        }
    }
    achou
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn meses_de_vida_com_folga_de_um_mes() {
        assert_eq!(meses_de_vida(b"20260115", "202608"), Some((6, 7)));
        assert_eq!(meses_de_vida(b"20260801", "202608"), Some((0, 0)));
        assert_eq!(meses_de_vida(b"20270101", "202608"), None);
        assert_eq!(meses_de_vida(b"20261301", "202608"), None);
    }

    #[test]
    fn idade_fora_so_quando_o_intervalo_inteiro_esta_fora() {
        let p = ProcedimentoSigtap {
            idade_min_meses: Some(12),
            idade_max_meses: Some(24),
            ..Default::default()
        };
        assert!(idade_fora(&p, (0, 11)));
        assert!(!idade_fora(&p, (11, 12)));
        assert!(!idade_fora(&p, (24, 25)));
        assert!(idade_fora(&p, (25, 26)));
    }
}
