//! Aplica um [`Leiaute`] e o catálogo de regras a um arquivo de remessa.
//!
//! Lê bytes (os leiautes são de largura fixa em um byte por caractere). Nada do conteúdo
//! dos campos vai para o relatório.

use crate::cnes::{self, ReferenciaCnes};
use crate::cruzamento;
use crate::manifesto::{Campo, Leiaute, Obrigatorio, Registro, Tipo};
use crate::producao::{self, ReferenciaProducao};
use crate::regras::{Regra, regra};
use crate::relatorio::{Achado, Relatorio};
use crate::sigtap::ReferenciaSigtap;
use crate::verificadores::Verificador;
use std::collections::{HashMap, HashSet};

const MAX_EXEMPLOS: usize = 5;

#[derive(Default)]
pub(crate) struct Acum {
    pub(crate) achados: Vec<Achado>,
    indice: HashMap<(&'static str, String, String), usize>,
}

impl Acum {
    pub(crate) fn marcar(
        &mut self,
        id: &'static str,
        registro: Option<&Registro>,
        campo: Option<&Campo>,
        linha: Option<usize>,
        detalhe: Option<String>,
    ) {
        let r: &'static Regra = regra(id);
        let reg = registro.map(|r| r.id.clone());
        let cam = campo.map(|c| format!("{} ({}-{})", c.nome, c.ini, c.fim));
        let chave = (
            r.id,
            reg.clone().unwrap_or_default(),
            cam.clone().unwrap_or_default(),
        );
        let i = *self.indice.entry(chave).or_insert_with(|| {
            let mut a = Achado::novo(r);
            a.registro = reg;
            a.campo = cam;
            self.achados.push(a);
            self.achados.len() - 1
        });
        let a = &mut self.achados[i];
        a.ocorrencias += 1;
        if let Some(l) = linha
            && a.exemplos.len() < MAX_EXEMPLOS
        {
            a.exemplos.push(l);
        }
        if detalhe.is_some() {
            a.detalhe = detalhe;
        }
    }

    /// Desfaz uma ocorrência já marcada (a regra não vale para esta linha, por causa de um
    /// atributo do SIGTAP). Achados que ficam sem ocorrência saem do relatório.
    pub(crate) fn desmarcar(
        &mut self,
        id: &'static str,
        registro: &Registro,
        campo: &Campo,
        linha: usize,
    ) {
        let chave = (
            id,
            registro.id.clone(),
            format!("{} ({}-{})", campo.nome, campo.ini, campo.fim),
        );
        if let Some(&i) = self.indice.get(&chave) {
            let a = &mut self.achados[i];
            a.ocorrencias = a.ocorrencias.saturating_sub(1);
            a.exemplos.retain(|l| *l != linha);
        }
    }
}

pub(crate) fn valor<'a>(linha: &'a [u8], c: &Campo) -> &'a [u8] {
    let ini = c.ini - 1;
    if ini >= linha.len() {
        return &[];
    }
    &linha[ini..c.fim.min(linha.len())]
}

pub(crate) fn em_branco(v: &[u8]) -> bool {
    v.iter().all(|b| *b == b' ')
}

pub(crate) fn so_zeros(v: &[u8]) -> bool {
    !v.is_empty() && v.iter().all(|b| *b == b'0')
}

pub(crate) fn so_digitos(v: &[u8]) -> bool {
    v.iter().all(u8::is_ascii_digit)
}

pub(crate) fn numero(v: &[u8]) -> Option<u64> {
    if v.is_empty() || !so_digitos(v) {
        return None;
    }
    std::str::from_utf8(v).ok()?.parse().ok()
}

pub(crate) fn aparar(v: &[u8]) -> &[u8] {
    let ini = v.iter().position(|b| *b != b' ').unwrap_or(v.len());
    let fim = v.iter().rposition(|b| *b != b' ').map_or(ini, |p| p + 1);
    &v[ini..fim]
}

fn competencia_valida(v: &[u8]) -> bool {
    v.len() == 6 && so_digitos(v) && matches!(numero(&v[4..6]), Some(1..=12))
}

pub(crate) fn data_valida(v: &[u8]) -> bool {
    if v.len() != 8 || !so_digitos(v) {
        return false;
    }
    let (Some(a), Some(m), Some(d)) = (numero(&v[0..4]), numero(&v[4..6]), numero(&v[6..8])) else {
        return false;
    };
    let bissexto = (a % 4 == 0 && a % 100 != 0) || a % 400 == 0;
    let dias = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if bissexto => 29,
        2 => 28,
        _ => return false,
    };
    a >= 1900 && (1..=dias).contains(&d)
}

/// Competência (`AAAAMM`) do cabeçalho do arquivo, se a primeira linha for um cabeçalho válido.
pub fn competencia_do_cabecalho(leiaute: &Leiaute, dados: &[u8]) -> Option<String> {
    let g = &leiaute.leiaute;
    let primeira = dados.split(|b| *b == b'\n').next()?;
    let cab = leiaute.registro(&g.cabecalho)?;
    if !primeira.starts_with(g.cabecalho.as_bytes()) {
        return None;
    }
    let v = valor(primeira, cab.campo(&g.campo_competencia)?);
    competencia_valida(v).then(|| String::from_utf8_lossy(v).into_owned())
}

/// Confere `dados` contra `leiaute` e devolve o relatório (sem cruzar com o SIGTAP).
pub fn conferir(leiaute: &Leiaute, dados: &[u8]) -> Relatorio {
    conferir_interno(leiaute, dados, None, None, None)
}

/// Como [`conferir`], e cruza procedimento, instrumento, CBO, CID, sexo e idade com o SIGTAP.
/// Sem referência (ou com referência de outra competência), o relatório avisa com `SIG-000`
/// e o cruzamento não é feito.
pub fn conferir_com_sigtap(
    leiaute: &Leiaute,
    dados: &[u8],
    sigtap: Option<&ReferenciaSigtap>,
) -> Relatorio {
    conferir_interno(leiaute, dados, Some(sigtap), None, None)
}

/// Confere e cruza com o SIGTAP e com o CNES. `cnes = None` = CNES não carregado (`CNE-000`).
pub fn conferir_com_cnes(
    leiaute: &Leiaute,
    dados: &[u8],
    sigtap: Option<&ReferenciaSigtap>,
    cnes: Option<&ReferenciaCnes>,
) -> Relatorio {
    conferir_interno(leiaute, dados, Some(sigtap), Some(cnes), None)
}

/// Como [`conferir_com_cnes`], e avisa (`PRO-000`, `PRO-001`; só informação) o procedimento que a
/// unidade não produziu nos meses de SIA carregados antes da competência do arquivo.
/// `producao = None` = produção da unidade não carregada: o relatório avisa com `PRO-000`.
pub fn conferir_completo(
    leiaute: &Leiaute,
    dados: &[u8],
    sigtap: Option<&ReferenciaSigtap>,
    cnes: Option<&ReferenciaCnes>,
    producao: Option<&ReferenciaProducao>,
) -> Relatorio {
    conferir_interno(leiaute, dados, Some(sigtap), Some(cnes), Some(producao))
}

fn conferir_interno(
    leiaute: &Leiaute,
    dados: &[u8],
    cruzar_sigtap: Option<Option<&ReferenciaSigtap>>,
    cruzar_cnes: Option<Option<&ReferenciaCnes>>,
    ref_producao: Option<Option<&ReferenciaProducao>>,
) -> Relatorio {
    let mut ac = Acum::default();
    let mut partes: Vec<&[u8]> = dados.split(|b| *b == b'\n').collect();
    if partes.last().is_some_and(|l| l.is_empty()) {
        partes.pop();
    }
    let mut sem_cr = 0usize;
    let mut sem_cr_ex = Vec::new();
    let linhas: Vec<&[u8]> = partes
        .iter()
        .enumerate()
        .map(|(i, l)| match l.strip_suffix(b"\r") {
            Some(s) => s,
            None => {
                sem_cr += 1;
                if sem_cr_ex.len() < MAX_EXEMPLOS {
                    sem_cr_ex.push(i + 1);
                }
                l
            }
        })
        .collect();
    if sem_cr > 0 {
        let a = regra("LEI-008");
        let mut x = Achado::novo(a);
        x.ocorrencias = sem_cr;
        x.exemplos = sem_cr_ex;
        ac.achados.push(x);
    }

    let g = &leiaute.leiaute;
    let cab = leiaute
        .registro(&g.cabecalho)
        .expect("verificado no manifesto");
    let mut competencia: Option<String> = None;

    if let Some(primeira) = linhas.first() {
        if !primeira.starts_with(g.cabecalho.as_bytes()) {
            ac.marcar("CAB-001", Some(cab), None, Some(1), None);
        } else if let Some(c) = cab.campo(&g.campo_competencia) {
            let v = valor(primeira, c);
            if competencia_valida(v) {
                competencia = Some(String::from_utf8_lossy(v).into_owned());
            } else {
                ac.marcar("CAB-003", Some(cab), Some(c), Some(1), None);
            }
        }
    }

    // Cruzamento só vale com o SIGTAP da mesma competência do arquivo.
    let sigtap = match (cruzar_sigtap, competencia.as_deref()) {
        (Some(Some(s)), Some(c)) if s.competencia == c => Some(s),
        (Some(outra), c) => {
            let detalhe = match (outra, c) {
                (Some(s), Some(c)) => Some(format!(
                    "o arquivo é da competência {c}; o SIGTAP consultado é de {}",
                    s.competencia
                )),
                (None, Some(c)) => Some(format!("o SIGTAP de {c} não está carregado")),
                _ => Some("a competência do cabeçalho não pôde ser lida".to_string()),
            };
            ac.marcar("SIG-000", None, None, None, detalhe);
            None
        }
        (None, _) => None,
    };

    let ref_cnes = match cruzar_cnes {
        Some(Some(c)) => Some(c),
        Some(None) => {
            ac.marcar("CNE-000", None, None, None, None);
            None
        }
        None => None,
    };

    // Acúmulos para controle, contagem e vínculo.
    let mut pares_producao = std::collections::BTreeMap::new();
    let mut soma: u128 = 0;
    let mut contadas = 0usize;
    let mut cab_ok: Option<&[u8]> = None;
    let contar_todas = leiaute.contagem.registros.iter().any(|r| r == "*");
    let mut total_informado: u128 = 0;
    let mut total_lido = false;
    let mut n_acoes = 0usize;
    let mut corpos: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut com_filho: HashSet<Vec<u8>> = HashSet::new();
    let mut filhos: Vec<(Vec<u8>, usize)> = Vec::new();
    let mut por_apac: cruzamento::PorDocumento = HashMap::new();

    for (i, linha) in linhas.iter().enumerate() {
        let n = i + 1;
        let id = linha.get(..2).unwrap_or(&[]);
        let eh_cab = id == g.cabecalho.as_bytes();
        if eh_cab && i > 0 {
            ac.marcar("CAB-002", Some(cab), None, Some(n), None);
            continue;
        }
        if i > 0 {
            let conta = contar_todas
                || leiaute
                    .contagem
                    .registros
                    .iter()
                    .any(|r| r.as_bytes() == id);
            if conta {
                contadas += 1;
            }
        }
        let Some(reg) = leiaute.registros.iter().find(|r| r.id.as_bytes() == id) else {
            let oficial = g.tipos_oficiais.iter().any(|t| t.as_bytes() == id);
            if oficial {
                let fantasma = Registro {
                    id: String::from_utf8_lossy(id).into_owned(),
                    nome: String::new(),
                    tamanho: 0,
                    tamanhos_observados: vec![],
                    tamanho_nao_confirmado: false,
                    instrumentos: vec![],
                    campos: vec![],
                };
                ac.marcar("LEI-003", Some(&fantasma), None, Some(n), None);
            } else {
                ac.marcar("LEI-002", None, None, Some(n), None);
            }
            continue;
        };
        let tam_ok = linha.len() == reg.tamanho;
        if !tam_ok {
            if reg.tamanho_nao_confirmado || reg.tamanhos_observados.contains(&linha.len()) {
                ac.marcar("LEI-010", Some(reg), None, Some(n), None);
            } else {
                ac.marcar("LEI-001", Some(reg), None, Some(n), None);
                continue;
            }
        }
        if eh_cab {
            cab_ok = Some(linha);
        }
        conferir_campos(leiaute, reg, linha, n, competencia.as_deref(), &mut ac);
        if let (Some(s), Some(c)) = (sigtap, competencia.as_deref()) {
            cruzamento::cruzar(reg, linha, n, c, s, &mut ac);
        }
        if let Some(c) = ref_cnes {
            cnes::cruzar(reg, linha, n, c, &mut ac);
        }
        if matches!(ref_producao, Some(Some(_))) {
            producao::coletar(reg, linha, n, &mut pares_producao);
        }

        for p in &leiaute.controle.parcelas {
            if p.registro == reg.id
                && let Some(c) = reg.campo(&p.campo)
                && let Some(v) = numero(valor(linha, c))
            {
                soma += u128::from(v);
            }
        }
        if let Some(f) = &leiaute.folha
            && let Some(sm) = f.seq_max.iter().find(|s| s.registro == reg.id)
        {
            if let Some(c) = reg.campo(&f.campo_folha)
                && let Some(v) = numero(valor(linha, c))
                && !(f.folha_min..=f.folha_max).contains(&v)
            {
                ac.marcar("FOL-001", Some(reg), Some(c), Some(n), None);
            }
            if let Some(c) = reg.campo(&f.campo_seq)
                && let Some(v) = numero(valor(linha, c))
                && !(1..=sm.max).contains(&v)
            {
                ac.marcar("FOL-002", Some(reg), Some(c), Some(n), None);
            }
        }
        if let Some(p) = &leiaute.paciente
            && p.registro == reg.id
        {
            let preenchidos = p
                .campos_exclusivos
                .iter()
                .filter_map(|nome| reg.campo(nome))
                .filter(|c| {
                    let v = valor(linha, c);
                    !em_branco(v) && !(c.zeros_sem_valor && so_zeros(v))
                })
                .count();
            if preenchidos > 1 {
                ac.marcar("PAC-001", Some(reg), None, Some(n), None);
            }
        }
        if let Some(t) = &leiaute.total_acoes {
            if t.acoes.contains(&reg.id) {
                n_acoes += 1;
            }
            if t.registros.contains(&reg.id)
                && let Some(c) = reg.campo(&t.campo)
                && let Some(v) = numero(valor(linha, c))
            {
                total_informado += u128::from(v);
                total_lido = true;
            }
        }
        if let Some(v) = &leiaute.vinculo {
            if let Some(c) = reg
                .campo(&v.corpo.campo)
                .filter(|_| v.corpo.registro == reg.id)
                && sigtap.is_some()
            {
                cruzamento::coletar(reg, c, linha, n, &mut por_apac);
            }
            for f in v.filhos.iter().filter(|f| f.registro == reg.id) {
                if let Some(c) = reg.campo(&f.campo)
                    && sigtap.is_some()
                {
                    cruzamento::coletar(reg, c, linha, n, &mut por_apac);
                }
            }
            if v.corpo.registro == reg.id
                && let Some(c) = reg.campo(&v.corpo.campo)
            {
                corpos.entry(aparar(valor(linha, c)).to_vec()).or_insert(n);
            }
            for f in &v.filhos {
                if f.registro == reg.id
                    && let Some(c) = reg.campo(&f.campo)
                {
                    let num = aparar(valor(linha, c)).to_vec();
                    if v.corpo.exige_filho.as_deref() == Some(reg.id.as_str()) {
                        com_filho.insert(num.clone());
                    }
                    filhos.push((num, n));
                }
            }
        }
    }

    if let Some(s) = sigtap {
        cruzamento::conferir_incompatibilidade(&por_apac, s, &mut ac);
        cruzamento::conferir_quantidade_compativel(&por_apac, s, &mut ac);
    }

    match ref_producao {
        Some(Some(r)) => producao::avisar(&pares_producao, r, sigtap, &mut ac),
        Some(None) if competencia.is_some() => ac.marcar(
            "PRO-000",
            None,
            None,
            None,
            Some(
                "a produção (SIA) da UF não está carregada: carregue em Módulos e dados, em Produção, os 12 meses anteriores à competência do arquivo".to_string(),
            ),
        ),
        _ => {}
    }

    // Controle.
    if let Some(linha) = cab_ok {
        let ctl = &leiaute.controle;
        if let Some(c) = cab.campo(&ctl.campo)
            && let Some(informado) = numero(valor(linha, c))
        {
            let calculado = (soma % u128::from(ctl.modulo)) as u64 + ctl.modulo;
            if !(ctl.dominio_min..=ctl.dominio_max).contains(&informado) {
                ac.marcar(
                    "CTL-002",
                    Some(cab),
                    Some(c),
                    Some(1),
                    Some(format!("informado {informado}")),
                );
            }
            if informado != calculado {
                ac.marcar(
                    "CTL-001",
                    Some(cab),
                    Some(c),
                    Some(1),
                    Some(format!(
                        "calculado {calculado}, informado no cabeçalho {informado}"
                    )),
                );
            }
        }
        if let Some(c) = cab.campo(&leiaute.contagem.campo)
            && let Some(informado) = numero(valor(linha, c))
            && informado != contadas as u64
        {
            ac.marcar(
                "CNT-001",
                Some(cab),
                Some(c),
                Some(1),
                Some(format!(
                    "cabeçalho informa {informado}, o arquivo tem {contadas} linhas depois dele"
                )),
            );
        }
    }

    // Total de ações das folhas x linhas de ação (RAAS).
    if let (Some(t), Some(_)) = (&leiaute.total_acoes, cab_ok)
        && total_lido
        && total_informado != n_acoes as u128
    {
        ac.marcar(
            "RAA-001",
            t.registros.first().and_then(|id| leiaute.registro(id)),
            t.registros
                .first()
                .and_then(|id| leiaute.registro(id))
                .and_then(|r| r.campo(&t.campo)),
            None,
            Some(format!(
                "as folhas informam {total_informado} ações no total, o arquivo tem {n_acoes} linhas de ação"
            )),
        );
    }

    // Vínculo corpo x filhos (APAC).
    if let Some(v) = &leiaute.vinculo {
        for (num, n) in &filhos {
            if !corpos.contains_key(num) {
                let reg = linhas.get(n - 1).and_then(|l| {
                    leiaute
                        .registros
                        .iter()
                        .find(|r| r.id.as_bytes() == l.get(..2).unwrap_or(&[]))
                });
                ac.marcar("APA-001", reg, None, Some(*n), None);
            }
        }
        if v.corpo.exige_filho.is_some() {
            let mut sem: Vec<(&Vec<u8>, &usize)> = corpos
                .iter()
                .filter(|(num, _)| !com_filho.contains(*num))
                .collect();
            sem.sort_by_key(|(_, n)| **n);
            let corpo = leiaute.registro(&v.corpo.registro);
            for (_, n) in sem {
                ac.marcar("APA-002", corpo, None, Some(*n), None);
            }
        }
    }

    let mut achados = ac.achados;
    achados.retain(|a| a.ocorrencias > 0);
    achados.sort_by(|a, b| b.severidade.cmp(&a.severidade).then(a.regra.cmp(b.regra)));
    Relatorio {
        leiaute: g.nome.clone(),
        competencia,
        linhas: linhas.len(),
        achados,
    }
}

fn conferir_campos(
    leiaute: &Leiaute,
    reg: &Registro,
    linha: &[u8],
    n: usize,
    competencia: Option<&str>,
    ac: &mut Acum,
) {
    let eh_cab = reg.id == leiaute.leiaute.cabecalho;
    for c in &reg.campos {
        let v = valor(linha, c);
        if em_branco(v) {
            match c.obrigatorio {
                Obrigatorio::Sim => ac.marcar("LEI-005", Some(reg), Some(c), Some(n), None),
                Obrigatorio::Duvida => ac.marcar("LEI-011", Some(reg), Some(c), Some(n), None),
                Obrigatorio::Nao => {}
            }
            continue;
        }
        match c.tipo {
            Tipo::Num => {
                let v = if c.brancos_nas_pontas { aparar(v) } else { v };
                if !so_digitos(v) {
                    ac.marcar("LEI-004", Some(reg), Some(c), Some(n), None);
                    continue;
                }
            }
            Tipo::Data => {
                if !data_valida(v) {
                    ac.marcar("LEI-009", Some(reg), Some(c), Some(n), None);
                    continue;
                }
            }
            Tipo::Competencia => {
                if !competencia_valida(v) {
                    ac.marcar("LEI-009", Some(reg), Some(c), Some(n), None);
                    continue;
                }
                if !eh_cab && competencia.is_some_and(|k| k.as_bytes() != v) {
                    ac.marcar("CMP-001", Some(reg), Some(c), Some(n), None);
                }
            }
            Tipo::Alfa => {}
        }
        if !c.dominio.is_empty() {
            let t = aparar(v);
            if !c.dominio.iter().any(|d| d.as_bytes() == t) {
                ac.marcar("LEI-006", Some(reg), Some(c), Some(n), None);
            }
        }
        if let Some(ver) = c.verificador
            && !(c.zeros_sem_valor && so_zeros(v))
        {
            let t = aparar(v);
            // CPF e CNS: só confere com todos os dígitos. CNPJ pode ter letras (desde 07/2026),
            // então qualquer conteúdo é conferido.
            if (ver == Verificador::Cnpj || so_digitos(t)) && !ver.valido(t) {
                let id = match ver {
                    Verificador::Cpf => "DVR-001",
                    Verificador::Cns => "DVR-002",
                    Verificador::Cnpj => "DVR-003",
                };
                ac.marcar(id, Some(reg), Some(c), Some(n), None);
            }
        }
        if let (Some(vig), Some(comp)) = (&c.vigencia_ini, competencia)
            && comp < vig.as_str()
        {
            ac.marcar("LEI-007", Some(reg), Some(c), Some(n), None);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::Severidade;

    /// Monta uma linha sintética (sem dado real) a partir do manifesto.
    fn linha(l: &Leiaute, reg: &str, comp: &str, trocas: &[(&str, &str)]) -> Vec<u8> {
        let r = l.registro(reg).unwrap();
        let mut buf = vec![b' '; r.tamanho];
        for c in &r.campos {
            let tam = c.tamanho();
            let v: String = if let Some(t) = trocas.iter().find(|(n, _)| *n == c.nome) {
                format!("{:<tam$}", t.1)
            } else if !c.dominio.is_empty() {
                format!("{:<tam$}", c.dominio[0])
            } else {
                match c.tipo {
                    _ if c.verificador == Some(Verificador::Cns)
                        && c.obrigatorio != Obrigatorio::Nao =>
                    {
                        "700000000000005".to_string()
                    }
                    _ if c.verificador == Some(Verificador::Cpf)
                        && c.obrigatorio != Obrigatorio::Nao =>
                    {
                        "52998224725".to_string()
                    }
                    Tipo::Competencia => comp.to_string(),
                    Tipo::Data => "20260115".to_string(),
                    Tipo::Num if c.obrigatorio != Obrigatorio::Nao => format!("{:0>tam$}", "1"),
                    _ if c.obrigatorio != Obrigatorio::Nao => format!("{:<tam$}", "X"),
                    _ => " ".repeat(tam),
                }
            };
            buf[c.ini - 1..c.fim].copy_from_slice(v.as_bytes());
        }
        buf.extend_from_slice(b"\r\n");
        buf
    }

    fn zeros(l: &Leiaute, reg: &str, campo: &str, v: u64) -> String {
        let c = l.registro(reg).unwrap().campo(campo).unwrap();
        format!("{:0>w$}", v, w = c.tamanho())
    }

    fn ids(r: &Relatorio) -> Vec<&'static str> {
        r.achados.iter().map(|a| a.regra).collect()
    }

    fn bpa_ok() -> (Leiaute, Vec<u8>) {
        let l = Leiaute::bpa();
        let pa = zeros(&l, "02", "prd-pa", 301010072);
        let qt = zeros(&l, "02", "prd-qt", 7);
        let c = linha(&l, "02", "202608", &[("prd-pa", &pa), ("prd-qt", &qt)]);
        let pa3 = zeros(&l, "03", "prd-pa", 301010030);
        let qt3 = zeros(&l, "03", "prd-qt", 2);
        let cns = "700000000000005";
        let i = linha(
            &l,
            "03",
            "202608",
            &[("prd-pa", &pa3), ("prd-qt", &qt3), ("prd-cnspac", cns)],
        );
        // O cabeçalho precisa de zeros nos campos numéricos de contagem.
        let n = zeros(&l, "01", "cbc-lin", 2);
        let f = zeros(&l, "01", "cbc-flh", 1);
        let corpo = vec![c, i];
        let mut soma = 0u64;
        soma += 301010072 + 7 + 301010030 + 2;
        let ctl = (soma % 1111 + 1111).to_string();
        let mut bytes = linha(
            &l,
            "01",
            "202608",
            &[("cbc-lin", &n), ("cbc-flh", &f), ("cbc-smt-vrf", &ctl)],
        );
        for lin in &corpo {
            bytes.extend_from_slice(lin);
        }
        (l, bytes)
    }

    /// Privacidade por construção: o relatório (texto e estrutura inteira) nunca carrega valor de
    /// paciente, mesmo quando o próprio campo do paciente é a causa do achado.
    #[test]
    fn relatorio_nao_carrega_valor_de_paciente() {
        let l = Leiaute::bpa();
        let pa3 = zeros(&l, "03", "prd-pa", 301010030);
        let qt3 = zeros(&l, "03", "prd-qt", 2);
        let sentinelas = [
            "123456789012345",
            "SENTINELANOMEPACIENTE",
            "11111111111",
            "RUASENTINELAENDERECO",
        ];
        let i = linha(
            &l,
            "03",
            "202608",
            &[
                ("prd-pa", &pa3),
                ("prd-qt", &qt3),
                ("prd-cnspac", sentinelas[0]),
                ("prd-nmpac", sentinelas[1]),
                ("prd-cpf-pcnte", sentinelas[2]),
                ("prd-end-pcnte", sentinelas[3]),
            ],
        );
        let n = zeros(&l, "01", "cbc-lin", 1);
        let f = zeros(&l, "01", "cbc-flh", 1);
        let mut bytes = linha(&l, "01", "202608", &[("cbc-lin", &n), ("cbc-flh", &f)]);
        bytes.extend_from_slice(&i);
        let r = conferir(&l, &bytes);
        assert!(
            r.achados.iter().any(|a| a.regra == "DVR-002"),
            "o teste só vale se o CNS inválido gerar achado: {}",
            r.texto()
        );
        let tudo = format!("{}\n{:?}", r.texto(), r);
        for s in sentinelas {
            assert!(
                !tudo.contains(s),
                "valor de paciente vazou no relatório: {s}"
            );
        }
    }

    #[test]
    fn bpa_sintetico_correto_nao_gera_erro() {
        let (l, b) = bpa_ok();
        let r = conferir(&l, &b);
        assert_eq!(r.competencia.as_deref(), Some("202608"));
        assert_eq!(r.linhas, 3);
        assert!(r.sem_erros(), "{}", r.texto());
        assert!(r.achados.is_empty(), "{}", r.texto());
    }

    #[test]
    fn controle_errado_e_apontado_com_valores_de_controle_apenas() {
        let (l, mut b) = bpa_ok();
        // Altera um dígito da quantidade do BPA-C sem refazer o controle.
        let c = l.registro("02").unwrap().campo("prd-qt").unwrap();
        let off = 132 + c.fim - 1;
        b[off] = b'9';
        let r = conferir(&l, &b);
        let a = r
            .achados
            .iter()
            .find(|a| a.regra == "CTL-001")
            .expect("CTL-001");
        assert_eq!(a.severidade, Severidade::Erro);
        assert!(a.detalhe.as_ref().unwrap().contains("calculado"));
        assert!(!r.sem_erros());
    }

    #[test]
    fn contagem_de_linhas_errada() {
        let (l, b) = bpa_ok();
        let mut b = b;
        // Remove a última linha (BPA-I): contagem e controle deixam de bater.
        let pos = b.len() - (351 + 2);
        b.truncate(pos);
        let r = conferir(&l, &b);
        assert!(ids(&r).contains(&"CNT-001"), "{}", r.texto());
        assert!(ids(&r).contains(&"CTL-001"));
    }

    #[test]
    fn linha_curta_cpf_e_cns_juntos_e_dominio() {
        let (l, b) = bpa_ok();
        let mut b = b;
        let r = l.registro("03").unwrap();
        let ini_linha_i = b.len() - (351 + 2);
        let cpf = r.campo("prd-cpf-pcnte").unwrap();
        b[ini_linha_i + cpf.ini - 1..ini_linha_i + cpf.fim].copy_from_slice(b"12345678901");
        let sexo = r.campo("prd-sexo").unwrap();
        b[ini_linha_i + sexo.ini - 1] = b'X';
        let rel = conferir(&l, &b);
        let v = ids(&rel);
        assert!(v.contains(&"PAC-001"), "{}", rel.texto());
        assert!(v.contains(&"LEI-006"));
        // Linha encurtada.
        let mut curto = b.clone();
        let fim = curto.len() - 2;
        curto.drain(fim - 5..fim);
        let rel2 = conferir(&l, &curto);
        assert!(ids(&rel2).contains(&"LEI-001"));
    }

    #[test]
    fn digito_verificador_de_cpf_e_cns() {
        let (l, b) = bpa_ok();
        let r = l.registro("03").unwrap();
        let ini = b.len() - (351 + 2);
        let mut ruim = b.clone();
        let cns = r.campo("prd-cnspac").unwrap();
        ruim[ini + cns.ini - 1..ini + cns.fim].copy_from_slice(b"700000000000001");
        let rel = conferir(&l, &ruim);
        assert!(ids(&rel).contains(&"DVR-002"), "{}", rel.texto());
        assert!(!ids(&rel).contains(&"DVR-001"));
        // CPF válido aceito; inválido apontado, sem o valor no relatório.
        let mut cpf = b.clone();
        let c = r.campo("prd-cpf-pcnte").unwrap();
        cpf[ini + c.ini - 1..ini + c.fim].copy_from_slice(b"52998224725");
        let rel = conferir(&l, &cpf);
        assert!(!ids(&rel).contains(&"DVR-001"));
        cpf[ini + c.ini - 1..ini + c.fim].copy_from_slice(b"52998224726");
        let rel = conferir(&l, &cpf);
        assert!(ids(&rel).contains(&"DVR-001"));
        assert!(!rel.texto().contains("52998224726"));
        // CNPJ alfanumérico: exemplo oficial aceito; DV errado ou letra minúscula apontados.
        let r13 = l.registro("03").unwrap();
        let cn = r13.campo("prd-cnpj").unwrap();
        let mut c1 = b.clone();
        c1[ini + cn.ini - 1..ini + cn.fim].copy_from_slice(b"12ABC34501DE35");
        assert!(!ids(&conferir(&l, &c1)).contains(&"DVR-003"));
        c1[ini + cn.ini - 1..ini + cn.fim].copy_from_slice(b"12ABC34501DE36");
        let rel = conferir(&l, &c1);
        assert!(ids(&rel).contains(&"DVR-003"), "{}", rel.texto());
        assert!(!rel.texto().contains("12ABC34501DE36"));
        assert!(!ids(&rel).contains(&"LEI-004"));
        // A remessa sintética correta não gera DVR.
        assert!(!ids(&conferir(&l, &b)).iter().any(|i| i.starts_with("DVR")));
    }

    #[test]
    fn campos_obrigatorios_e_numericos() {
        let (l, mut b) = bpa_ok();
        let r = l.registro("03").unwrap();
        let ini = b.len() - (351 + 2);
        let cnes = r.campo("prd-cnes").unwrap();
        b[ini + cnes.ini - 1..ini + cnes.fim].fill(b' ');
        let qt = r.campo("prd-qt").unwrap();
        b[ini + qt.ini - 1] = b'A';
        let rel = conferir(&l, &b);
        let v = ids(&rel);
        assert!(v.contains(&"LEI-005"), "{}", rel.texto());
        assert!(v.contains(&"LEI-004"));
    }

    #[test]
    fn vigencia_de_campo_novo_e_dado_do_manifesto() {
        let (l, mut b) = bpa_ok();
        let r = l.registro("03").unwrap();
        let ini = b.len() - (351 + 2);
        let c = r.campo("prd-sem-cpf").unwrap();
        b[ini + c.ini - 1] = b'S';
        let rel = conferir(&l, &b); // competência 202608: campo vale desde 202607
        assert!(!ids(&rel).contains(&"LEI-007"));
        // Mesma linha em remessa de 202606: campo ainda não existia.
        let mut antigo = b.clone();
        let cmp = l.registro("01").unwrap().campo("cbc-mvm").unwrap();
        antigo[cmp.ini - 1..cmp.fim].copy_from_slice(b"202606");
        let rel = conferir(&l, &antigo);
        assert!(ids(&rel).contains(&"LEI-007"), "{}", rel.texto());
    }

    #[test]
    fn tipo_desconhecido_e_cabecalho_ausente() {
        let (l, b) = bpa_ok();
        let mut sem_cab = b[(130 + 2)..].to_vec();
        let r = conferir(&l, &sem_cab);
        assert!(ids(&r).contains(&"CAB-001"));
        sem_cab[0] = b'9';
        let r = conferir(&l, &sem_cab);
        assert!(ids(&r).contains(&"LEI-002"));
    }

    #[test]
    fn fim_de_linha_sem_cr_e_competencia_invalida() {
        let (l, b) = bpa_ok();
        let lf: Vec<u8> = b.iter().copied().filter(|x| *x != b'\r').collect();
        assert!(ids(&conferir(&l, &lf)).contains(&"LEI-008"));
        let mut ruim = b.clone();
        let cmp = l.registro("01").unwrap().campo("cbc-mvm").unwrap();
        ruim[cmp.ini - 1..cmp.fim].copy_from_slice(b"202613");
        assert!(ids(&conferir(&l, &ruim)).contains(&"CAB-003"));
    }

    const CNPJ_OK: &str = "11222333000181";

    /// RAAS sintética: cabeçalho, `folhas` linhas 15 e `acoes` linhas 16, com controle certo.
    fn raas_ok(
        folhas: usize,
        acoes: usize,
        total: u64,
        extra15: &[(&str, &str)],
    ) -> (Leiaute, Vec<u8>) {
        let l = Leiaute::raas();
        let (proc, qtd, cnes) = (304100010u64, 3u64, 2269988u64);
        let tot = zeros(&l, "15", "ras-total-acoes", total);
        let cnes_t = zeros(&l, "15", "ras-codcnes", cnes);
        let mut t15 = vec![
            ("ras-total-acoes", tot.as_str()),
            ("ras-codcnes", cnes_t.as_str()),
        ];
        t15.extend_from_slice(extra15);
        let p = zeros(&l, "16", "ras-acao", proc);
        let q = zeros(&l, "16", "ras-qtd", qtd);
        let c16 = zeros(&l, "16", "ras-codcnes", cnes);
        let mut linhas = Vec::new();
        for _ in 0..folhas {
            linhas.push(linha(&l, "15", "202608", &t15));
        }
        for _ in 0..acoes {
            linhas.push(linha(
                &l,
                "16",
                "202608",
                &[("ras-acao", &p), ("ras-qtd", &q), ("ras-codcnes", &c16)],
            ));
        }
        let soma = (proc + qtd) * acoes as u64 + cnes * folhas as u64;
        let ctl = (soma % 1111 + 1111).to_string();
        let n = zeros(&l, "01", "cbc-lin", folhas as u64);
        let mut bytes = linha(
            &l,
            "01",
            "202608",
            &[
                ("cbc-lin", &n),
                ("cbc-smt-vrf", &ctl),
                ("cbc-cgccpf", CNPJ_OK),
            ],
        );
        for x in &linhas {
            bytes.extend_from_slice(x);
        }
        (l, bytes)
    }

    #[test]
    fn raas_sintetica_correta_nao_gera_erro_nem_advertencia() {
        let (l, b) = raas_ok(1, 2, 2, &[]);
        let r = conferir(&l, &b);
        assert!(
            !r.achados
                .iter()
                .any(|a| a.severidade >= Severidade::Advertencia),
            "{:?}",
            ids(&r)
        );
    }

    #[test]
    fn raas_controle_folhas_e_total_de_acoes() {
        let (l, b) = raas_ok(1, 2, 2, &[]);
        // Controle: muda a quantidade de uma linha 16.
        let mut ruim = b.clone();
        let q = l.registro("16").unwrap().campo("ras-qtd").unwrap();
        let pos = b.windows(2).rposition(|w| w == b"16").unwrap() + q.ini - 1;
        ruim[pos..pos + q.tamanho()].copy_from_slice(b"000004");
        assert!(ids(&conferir(&l, &ruim)).contains(&"CTL-001"));
        // Total de ações da folha diferente do número de linhas 16.
        let (l, b) = raas_ok(1, 2, 3, &[]);
        assert!(ids(&conferir(&l, &b)).contains(&"RAA-001"));
        // Cabeçalho informa folhas a mais.
        let (l, b) = raas_ok(2, 2, 1, &[]);
        let mut ruim = b.clone();
        let c = l.registro("01").unwrap().campo("cbc-lin").unwrap();
        ruim[c.ini - 1..c.fim].copy_from_slice(b"000003");
        assert!(ids(&conferir(&l, &ruim)).contains(&"CNT-001"));
    }

    #[test]
    fn raas_cns_e_cpf_zerados_valem_como_ausentes() {
        let l = Leiaute::raas();
        let z_cns = "0".repeat(15);
        let z_cpf = "0".repeat(11);
        // Os dois zerados: sem dígito verificador e sem conflito (RAAS manda zerar o que falta).
        let (_, b) = raas_ok(1, 1, 1, &[("ras-cnspct", &z_cns), ("ras-cpfpct", &z_cpf)]);
        let r = ids(&conferir(&l, &b));
        assert!(
            !r.contains(&"DVR-001") && !r.contains(&"DVR-002") && !r.contains(&"PAC-001"),
            "{r:?}"
        );
        // CNS válido e CPF zerado: ok. CNS e CPF preenchidos: PAC-001.
        let (_, b) = raas_ok(
            1,
            1,
            1,
            &[("ras-cnspct", "700000000000005"), ("ras-cpfpct", &z_cpf)],
        );
        let r = ids(&conferir(&l, &b));
        assert!(!r.contains(&"PAC-001") && !r.contains(&"DVR-002"), "{r:?}");
        let (_, b) = raas_ok(
            1,
            1,
            1,
            &[
                ("ras-cnspct", "700000000000005"),
                ("ras-cpfpct", "52998224725"),
            ],
        );
        assert!(ids(&conferir(&l, &b)).contains(&"PAC-001"));
        // CNS diferente de zero e inválido.
        let (_, b) = raas_ok(1, 1, 1, &[("ras-cnspct", "700000000000006")]);
        assert!(ids(&conferir(&l, &b)).contains(&"DVR-002"));
    }

    #[test]
    fn raas_dominios_e_cruzamento_com_sigtap_usam_o_instrumento_09() {
        let (l, b) = raas_ok(1, 1, 1, &[("ras-sexopcnte", "X")]);
        assert!(ids(&conferir(&l, &b)).contains(&"LEI-006"));
        let mut ref_ = ReferenciaSigtap {
            competencia: "202608".into(),
            procedimentos: Default::default(),
            ..Default::default()
        };
        use crate::sigtap::ProcedimentoSigtap;
        ref_.procedimentos.insert(
            "0304100010".into(),
            ProcedimentoSigtap {
                registros: ["06".to_string()].into(),
                ..Default::default()
            },
        );
        // Procedimento habilitado só para APAC (06): a RAAS exige o instrumento 09.
        let r = conferir_com_sigtap(&l, &b, Some(&ref_));
        assert!(ids(&r).contains(&"SIG-002"), "{:?}", ids(&r));
        ref_.procedimentos.get_mut("0304100010").unwrap().registros = ["09".to_string()].into();
        let r = conferir_com_sigtap(&l, &b, Some(&ref_));
        assert!(!ids(&r).contains(&"SIG-002") && !ids(&r).contains(&"SIG-001"));
    }

    /// RAAS de atenção domiciliar sintética: `folhas` linhas 04 e `acoes` linhas 05, controle certo.
    fn raas_ad_ok(folhas: usize, acoes: usize, total: u64) -> (Leiaute, Vec<u8>) {
        let l = Leiaute::raas();
        let (proc, qtd, cnes, cns) = (301050038u64, 2u64, 2269988u64, 700000000000005u64);
        let tot = zeros(&l, "04", "ras-total-acoes", total);
        let cnes4 = zeros(&l, "04", "ras-codcnes", cnes);
        let cns4 = zeros(&l, "04", "ras-cnspct", cns);
        let p = zeros(&l, "05", "ras-acao", proc);
        let q = zeros(&l, "05", "ras-qtd", qtd);
        let c5 = zeros(&l, "05", "ras-codcnes", cnes);
        let n5 = zeros(&l, "05", "ras-cnspct", cns);
        let mut bytes_linhas = Vec::new();
        for _ in 0..folhas {
            bytes_linhas.push(linha(
                &l,
                "04",
                "202608",
                &[
                    ("ras-total-acoes", &tot),
                    ("ras-codcnes", &cnes4),
                    ("ras-cnspct", &cns4),
                ],
            ));
        }
        for _ in 0..acoes {
            bytes_linhas.push(linha(
                &l,
                "05",
                "202608",
                &[
                    ("ras-acao", &p),
                    ("ras-qtd", &q),
                    ("ras-codcnes", &c5),
                    ("ras-cnspct", &n5),
                    ("ras-cns", "700000000000005"),
                ],
            ));
        }
        let soma = (proc + qtd) * acoes as u64 + (cnes + cns) * folhas as u64;
        let ctl = (soma % 1111 + 1111).to_string();
        let n = zeros(&l, "01", "cbc-lin", folhas as u64);
        let mut bytes = linha(
            &l,
            "01",
            "202608",
            &[
                ("cbc-lin", &n),
                ("cbc-smt-vrf", &ctl),
                ("cbc-cgccpf", CNPJ_OK),
            ],
        );
        for x in &bytes_linhas {
            bytes.extend_from_slice(x);
        }
        (l, bytes)
    }

    #[test]
    fn raas_ad_sintetica_correta_nao_gera_erro_nem_advertencia() {
        let (l, b) = raas_ad_ok(1, 2, 2);
        let r = conferir(&l, &b);
        assert!(
            !r.achados
                .iter()
                .any(|a| a.severidade >= Severidade::Advertencia),
            "{}",
            r.texto()
        );
    }

    #[test]
    fn raas_ad_controle_total_de_acoes_e_dominios() {
        // Controle: muda a quantidade de uma linha 05.
        let (l, b) = raas_ad_ok(1, 2, 2);
        let mut ruim = b.clone();
        let q = l.registro("05").unwrap().campo("ras-qtd").unwrap();
        let pos = b.len() - (114 + 2) + q.ini - 1;
        ruim[pos..pos + q.tamanho()].copy_from_slice(b"000009");
        assert!(ids(&conferir(&l, &ruim)).contains(&"CTL-001"));
        // Total de ações da folha 04 diferente do número de linhas 05.
        let (l, b) = raas_ad_ok(1, 2, 5);
        assert!(ids(&conferir(&l, &b)).contains(&"RAA-001"));
        // Destino fora do domínio da atenção domiciliar (07 não existe; no PSI o máximo é 04).
        let (l, mut b) = raas_ad_ok(1, 1, 1);
        let d = l
            .registro("04")
            .unwrap()
            .campo("ras-dest-paciente")
            .unwrap();
        // A linha 04 começa logo depois do cabeçalho (144 posições + CR+LF).
        let ini = 146;
        b[ini + d.ini - 1..ini + d.fim].copy_from_slice(b"07");
        assert!(ids(&conferir(&l, &b)).contains(&"LEI-006"));
    }

    #[test]
    fn raas_ad_tamanho_diferente_e_advertencia_nao_erro() {
        let (l, mut b) = raas_ad_ok(1, 1, 1);
        // Corta 3 bytes do fim da última linha (05): leiaute de 2013 pode ter mudado.
        let fim = b.len() - 2;
        b.drain(fim - 3..fim);
        let r = ids(&conferir(&l, &b));
        assert!(r.contains(&"LEI-010") && !r.contains(&"LEI-001"), "{r:?}");
    }

    #[test]
    fn raas_ad_cruza_com_sigtap_pelo_instrumento_08() {
        let (l, b) = raas_ad_ok(1, 1, 1);
        let mut ref_ = ReferenciaSigtap {
            competencia: "202608".into(),
            procedimentos: Default::default(),
            ..Default::default()
        };
        use crate::sigtap::ProcedimentoSigtap;
        // Habilitado só para a RAAS psicossocial (09): a atenção domiciliar exige o 08.
        ref_.procedimentos.insert(
            "0301050038".into(),
            ProcedimentoSigtap {
                registros: ["09".to_string()].into(),
                ..Default::default()
            },
        );
        let r = conferir_com_sigtap(&l, &b, Some(&ref_));
        assert!(ids(&r).contains(&"SIG-002"), "{:?}", ids(&r));
        ref_.procedimentos.get_mut("0301050038").unwrap().registros = ["08".to_string()].into();
        let r = conferir_com_sigtap(&l, &b, Some(&ref_));
        assert!(
            !ids(&r).contains(&"SIG-002") && !ids(&r).contains(&"SIG-001"),
            "{:?}",
            ids(&r)
        );
    }

    fn apac_ok(com_filho: bool, num_filho: &str) -> (Leiaute, Vec<u8>) {
        let l = Leiaute::apac();
        let num = "1234567890123";
        let corpo = linha(&l, "14", "202608", &[("apa-num", num)]);
        let proc = zeros(&l, "13", "pap-codproc", 304100010);
        let qt = zeros(&l, "13", "pap-qtdprod", 3);
        let mut linhas = vec![corpo];
        if com_filho {
            linhas.push(linha(
                &l,
                "13",
                "202608",
                &[
                    ("pap-num", num_filho),
                    ("pap-codproc", &proc),
                    ("pap-qtdprod", &qt),
                ],
            ));
        }
        let soma: u64 = if com_filho { 304100010 + 3 } else { 0 } + 1234567890123u64;
        let ctl = (soma % 1111 + 1111).to_string();
        let n = zeros(&l, "01", "cbc-lin", linhas.len() as u64);
        let mut bytes = linha(
            &l,
            "01",
            "202608",
            &[("cbc-lin", &n), ("cbc-smt-vrf", &ctl)],
        );
        for x in &linhas {
            bytes.extend_from_slice(x);
        }
        (l, bytes)
    }

    /// APAC sintética com corpo 14, uma linha 13 e uma parte variável `var` com número `num_var`.
    fn apac_com_variavel(var: &str, num_var: &str, trocas: &[(&str, &str)]) -> (Leiaute, Vec<u8>) {
        let l = Leiaute::apac();
        let num = "1234567890123";
        let corpo = linha(&l, "14", "202608", &[("apa-num", num)]);
        let proc = zeros(&l, "13", "pap-codproc", 304100010);
        let qt = zeros(&l, "13", "pap-qtdprod", 3);
        let acao = linha(
            &l,
            "13",
            "202608",
            &[
                ("pap-num", num),
                ("pap-codproc", &proc),
                ("pap-qtdprod", &qt),
            ],
        );
        let mut t = vec![("apa-num", num_var)];
        t.extend_from_slice(trocas);
        let v = linha(&l, var, "202608", &t);
        let soma: u64 = 304100010 + 3 + 1234567890123u64;
        let ctl = (soma % 1111 + 1111).to_string();
        let n = zeros(&l, "01", "cbc-lin", 3);
        let mut bytes = linha(
            &l,
            "01",
            "202608",
            &[("cbc-lin", &n), ("cbc-smt-vrf", &ctl)],
        );
        for x in [corpo, acao, v] {
            bytes.extend_from_slice(&x);
        }
        (l, bytes)
    }

    const VARIAVEIS: [(&str, usize); 10] = [
        ("07", 142),
        ("08", 161),
        ("09", 67),
        ("10", 33),
        ("11", 111),
        ("12", 33),
        ("17", 83),
        ("18", 80),
        ("19", 72),
        ("20", 46),
    ];

    #[test]
    fn partes_variaveis_da_apac_conferem_campo_a_campo() {
        for (id, tam) in VARIAVEIS {
            let (l, b) = apac_com_variavel(id, "1234567890123", &[]);
            assert_eq!(l.registro(id).unwrap().tamanho, tam, "tamanho do {id}");
            let r = conferir(&l, &b);
            assert!(
                !ids(&r).contains(&"LEI-003"),
                "{id} ainda sem conferência: {}",
                r.texto()
            );
            assert!(
                r.achados.iter().all(|a| a.severidade < Severidade::Erro),
                "{id}: {}",
                r.texto()
            );
            // Sem corpo com o mesmo número: vínculo quebrado.
            let (l, b) = apac_com_variavel(id, "9999999999999", &[]);
            assert!(ids(&conferir(&l, &b)).contains(&"APA-001"), "{id}");
        }
    }

    #[test]
    fn parte_variavel_com_dominio_e_data_invalidos() {
        // Quimioterapia: linfonodos aceita S, N ou 3; data da identificação precisa ser real.
        let (l, b) = apac_com_variavel(
            "07",
            "1234567890123",
            &[("apa-linfin", "X"), ("apa-dtiden", "20261340")],
        );
        let v = ids(&conferir(&l, &b));
        assert!(v.contains(&"LEI-006") && v.contains(&"LEI-009"), "{v:?}");
        // Prótese de mama: marca só 1 ou 2.
        let (l, b) = apac_com_variavel("12", "1234567890123", &[("apa-mprt", "3")]);
        assert!(ids(&conferir(&l, &b)).contains(&"LEI-006"));
    }

    #[test]
    fn apac_sintetica_correta() {
        let (l, b) = apac_ok(true, "1234567890123");
        let r = conferir(&l, &b);
        assert!(r.achados.is_empty(), "{}", r.texto());
    }

    #[test]
    fn apac_filho_sem_corpo_e_corpo_sem_procedimento() {
        let (l, b) = apac_ok(true, "9999999999999");
        let r = conferir(&l, &b);
        assert!(ids(&r).contains(&"APA-001"), "{}", r.texto());
        assert!(ids(&r).contains(&"APA-002"));
        let (l, b) = apac_ok(false, "");
        let r = conferir(&l, &b);
        assert!(ids(&r).contains(&"APA-002"), "{}", r.texto());
        assert!(
            !ids(&r).contains(&"CTL-001"),
            "controle só com número da APAC deve bater"
        );
    }

    #[test]
    fn tamanho_observado_em_arquivo_real_vira_advertencia() {
        // Corpo da APAC com 533 posições (sem os campos novos), como no arquivo real.
        let (l, b) = apac_ok(true, "1234567890123");
        let mut out = Vec::new();
        for lin in b.split_inclusive(|x| *x == b'\n') {
            if lin.starts_with(b"14") {
                let mut c = lin[..533].to_vec();
                c.extend_from_slice(b"\r\n");
                out.extend_from_slice(&c);
            } else {
                out.extend_from_slice(lin);
            }
        }
        let r = conferir(&l, &out);
        let v = ids(&r);
        assert!(v.contains(&"LEI-010"), "{}", r.texto());
        assert!(!v.contains(&"LEI-001"));
        assert!(r.sem_erros(), "{}", r.texto());
    }

    #[test]
    fn relatorio_nunca_traz_conteudo_de_campo() {
        let (l, mut b) = bpa_ok();
        let r = l.registro("03").unwrap();
        let ini = b.len() - (351 + 2);
        let nm = r.campo("prd-nmpac").unwrap();
        b[ini + nm.ini - 1..ini + nm.ini + 6].copy_from_slice(b"SEGREDO");
        let qt = r.campo("prd-qt").unwrap();
        b[ini + qt.ini - 1] = b'Z';
        let t = conferir(&l, &b).texto();
        assert!(!t.contains("SEGREDO"));
    }

    #[test]
    fn telefone_com_branco_nas_pontas_e_aceito_mas_letra_nao() {
        let (l, mut b) = bpa_ok();
        let r = l.registro("03").unwrap();
        let ini = b.len() - (351 + 2);
        let t = r.campo("prd-ddtel-pcnte").unwrap();
        b[ini + t.ini - 1..ini + t.fim].copy_from_slice(b"1199999999 ");
        assert!(!ids(&conferir(&l, &b)).contains(&"LEI-004"));
        b[ini + t.ini - 1] = b'A';
        assert!(ids(&conferir(&l, &b)).contains(&"LEI-004"));
    }

    #[test]
    fn datas_e_competencias() {
        assert!(data_valida(b"20240229"));
        assert!(!data_valida(b"20230229"));
        assert!(!data_valida(b"20261301"));
        assert!(competencia_valida(b"202612"));
        assert!(!competencia_valida(b"202600"));
    }

    fn referencia() -> ReferenciaSigtap {
        use crate::sigtap::ProcedimentoSigtap;
        let mut m = std::collections::HashMap::new();
        // 0301010072: só BPA-C (01); 0301010030: BPA-I (02).
        m.insert(
            "0301010072".to_string(),
            ProcedimentoSigtap {
                registros: ["01".to_string()].into(),
                ..Default::default()
            },
        );
        m.insert(
            "0301010030".to_string(),
            ProcedimentoSigtap {
                registros: ["02".to_string()].into(),
                ..Default::default()
            },
        );
        ReferenciaSigtap {
            competencia: "202608".into(),
            procedimentos: m,
            ..Default::default()
        }
    }

    #[test]
    fn cruzamento_correto_nao_gera_achado() {
        let (l, b) = bpa_ok();
        let r = conferir_com_sigtap(&l, &b, Some(&referencia()));
        assert!(r.achados.is_empty(), "{}", r.texto());
        let cods = crate::cruzamento::codigos_de_procedimento(&l, &b);
        assert_eq!(
            cods.into_iter().collect::<Vec<_>>(),
            ["0301010030", "0301010072"]
        );
    }

    #[test]
    fn sem_sigtap_ou_de_outra_competencia_avisa_e_nao_cruza() {
        let (l, b) = bpa_ok();
        let r = conferir_com_sigtap(&l, &b, None);
        assert_eq!(ids(&r), ["SIG-000"]);
        let mut outra = referencia();
        outra.competencia = "202607".into();
        let r = conferir_com_sigtap(&l, &b, Some(&outra));
        assert_eq!(ids(&r), ["SIG-000"]);
        assert!(r.achados[0].detalhe.as_ref().unwrap().contains("202607"));
        // `conferir` sozinho nunca fala de SIGTAP.
        assert!(conferir(&l, &b).achados.is_empty());
    }

    #[test]
    fn procedimento_ausente_e_instrumento_errado() {
        let (l, b) = bpa_ok();
        let mut r = referencia();
        r.procedimentos.remove("0301010072");
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert_eq!(ids(&rel), ["SIG-001"]);
        // BPA-I citando procedimento que só vale para BPA-C.
        let mut r = referencia();
        r.procedimentos.get_mut("0301010030").unwrap().registros = ["01".to_string()].into();
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert_eq!(ids(&rel), ["SIG-002"]);
        assert_eq!(rel.achados[0].registro.as_deref(), Some("03"));
    }

    #[test]
    fn producao_por_procedimento_soma_bpa_c_e_bpa_i() {
        let (l, b) = bpa_ok();
        let (soma, ignoradas) = crate::cruzamento::producao_por_procedimento(&l, &b);
        assert_eq!(ignoradas, 0);
        assert_eq!(soma.get("0301010072"), Some(&7));
        assert_eq!(soma.get("0301010030"), Some(&2));
        assert_eq!(soma.len(), 2);
        // O mesmo código em duas linhas soma; linha com quantidade em branco é ignorada.
        let mut dobro = b.clone();
        dobro.extend_from_slice(&b);
        let (soma, _) = crate::cruzamento::producao_por_procedimento(&l, &dobro);
        assert_eq!(soma.get("0301010072"), Some(&14));
    }

    /// P109: remessa grande (centenas de milhares de linhas, dado sintético) confere e valoriza
    /// em tempo e memória limitados. Mede o tempo e falha se passar de um teto folgado para
    /// build de teste (sem otimização), para pegar um gargalo quadrático.
    #[test]
    fn remessa_grande_confere_em_tempo_limitado() {
        let (l, b) = bpa_ok();
        let copias = 100_000;
        let mut grande = Vec::with_capacity(b.len() * copias);
        for _ in 0..copias {
            grande.extend_from_slice(&b);
        }
        let linhas = grande.iter().filter(|&&c| c == b'\n').count();
        assert!(linhas >= 300_000, "{linhas} linhas");
        let t0 = std::time::Instant::now();
        let rel = conferir(&l, &grande);
        let t_conferir = t0.elapsed();
        let t1 = std::time::Instant::now();
        let (soma, _) = crate::cruzamento::producao_por_procedimento(&l, &grande);
        let t_soma = t1.elapsed();
        eprintln!("P109: {linhas} linhas; conferir {t_conferir:?}; somar {t_soma:?}");
        assert_eq!(rel.linhas, linhas);
        assert_eq!(soma.get("0301010072"), Some(&(7 * copias as u64)));
        // Achados agrupam por regra: não podem crescer com o número de linhas.
        assert!(rel.achados.len() < 100, "{} achados", rel.achados.len());
        assert!(rel.achados.iter().all(|a| a.exemplos.len() <= 5));
        assert!(t_conferir.as_secs() < 60, "conferir levou {t_conferir:?}");
        assert!(t_soma.as_secs() < 30, "somar levou {t_soma:?}");
    }

    #[test]
    fn cbo_cid_sexo_e_idade_do_bpa_i() {
        let (l, b) = bpa_ok();
        let reg = l.registro("03").unwrap();
        let ini = b.len() - (351 + 2);
        let por = |b: &mut Vec<u8>, nome: &str, v: &str| {
            let c = reg.campo(nome).unwrap();
            let v = format!("{:<w$}", v, w = c.tamanho());
            b[ini + c.ini - 1..ini + c.fim].copy_from_slice(v.as_bytes());
        };
        let mut b = b;
        por(&mut b, "prd-cbo", "225125");
        por(&mut b, "prd-cid", "A000");
        por(&mut b, "prd-sexo", "M");
        por(&mut b, "prd-dtnasc", "20260115");
        let mut r = referencia();
        {
            let p = r.procedimentos.get_mut("0301010030").unwrap();
            p.cbos = ["225151".to_string()].into();
            p.cids = ["B24".to_string()].into();
            p.sexo = Some(b'F');
            p.idade_min_meses = Some(120);
            p.idade_max_meses = Some(600);
        }
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        for id in ["SIG-003", "SIG-004", "SIG-005", "SIG-006"] {
            assert!(ids(&rel).contains(&id), "{id}\n{}", rel.texto());
        }
        // Tudo compatível: nada a apontar.
        {
            let p = r.procedimentos.get_mut("0301010030").unwrap();
            p.cbos.insert("225125".to_string());
            p.cids.insert("A000".to_string());
            p.sexo = Some(b'M');
            p.idade_min_meses = None;
        }
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert!(rel.achados.is_empty(), "{}", rel.texto());
    }

    #[test]
    fn quantidade_acima_do_maximo_so_vale_para_linha_de_paciente() {
        let (l, b) = bpa_ok();
        let reg = l.registro("03").unwrap();
        let ini = b.len() - (351 + 2);
        let c = reg.campo("prd-qt").unwrap();
        let mut b = b;
        let v = format!("{:0>w$}", 5, w = c.tamanho());
        b[ini + c.ini - 1..ini + c.fim].copy_from_slice(v.as_bytes());
        let mut r = referencia();
        r.procedimentos.get_mut("0301010030").unwrap().qt_maxima = Some(4);
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert!(ids(&rel).contains(&"SIG-007"), "{}", rel.texto());
        r.procedimentos.get_mut("0301010030").unwrap().qt_maxima = Some(5);
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert!(!ids(&rel).contains(&"SIG-007"), "{}", rel.texto());
        r.procedimentos.get_mut("0301010030").unwrap().qt_maxima = None;
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert!(!ids(&rel).contains(&"SIG-007"), "9999 = sem limite");
    }

    /// Preenche com `v` (ou espaços, se `v` vazio) o campo do primeiro registro `reg_id` do arquivo.
    fn pr_campo(l: &Leiaute, b: &mut [u8], reg_id: &str, nome: &str, v: &str) {
        let reg = l.registro(reg_id).unwrap();
        let c = reg.campo(nome).unwrap();
        let mut ini = 0;
        for lin in b
            .split_inclusive(|x| *x == b'\n')
            .map(<[u8]>::len)
            .collect::<Vec<_>>()
        {
            if b[ini..].starts_with(reg_id.as_bytes()) {
                let w = c.tamanho();
                let txt = format!("{v:<w$}");
                b[ini + c.ini - 1..ini + c.fim].copy_from_slice(txt.as_bytes());
                return;
            }
            ini += lin;
        }
        panic!("registro {reg_id} ausente");
    }

    fn com_atributos(cod: &str, attrs: &[&str]) -> ReferenciaSigtap {
        let mut r = referencia();
        r.procedimentos
            .get_mut(cod)
            .unwrap()
            .atributos
            .extend(attrs.iter().map(|a| a.to_string()));
        r
    }

    #[test]
    fn atributos_do_sigtap_exigem_cpf_cns_cid_e_servico_no_bpa_i() {
        let (l, mut b) = bpa_ok();
        for (c, v) in [
            ("prd-cnspac", ""),
            ("prd-cpf-pcnte", ""),
            ("prd-cid", ""),
            ("prd-srv", ""),
            ("prd-clf", ""),
        ] {
            pr_campo(&l, &mut b, "03", c, v);
        }
        // Sem atributo nenhum, nada dispara.
        let rel = conferir_com_sigtap(&l, &b, Some(&referencia()));
        for id in ["SIG-009", "SIG-010", "SIG-011", "SIG-014"] {
            assert!(!ids(&rel).contains(&id), "{id}: {}", rel.texto());
        }
        let r = com_atributos("0301010030", &["009", "058", "048", "038"]);
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        for id in ["SIG-009", "SIG-010", "SIG-011", "SIG-014"] {
            assert!(ids(&rel).contains(&id), "{id}: {}", rel.texto());
        }
        // Com o CPF preenchido, 009 (CPF ou CNS) e 058 ficam satisfeitos.
        pr_campo(&l, &mut b, "03", "prd-cpf-pcnte", "52998224725");
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert!(
            !ids(&rel).contains(&"SIG-009") && !ids(&rel).contains(&"SIG-010"),
            "{}",
            rel.texto()
        );
        assert!(ids(&rel).contains(&"SIG-011"));
        // CPF zerado vale como ausente.
        pr_campo(&l, &mut b, "03", "prd-cpf-pcnte", "00000000000");
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert!(ids(&rel).contains(&"SIG-010"), "{}", rel.texto());
    }

    #[test]
    fn atributo_012_exige_idade_no_bpa_c_e_021_dispensa_o_cbo() {
        let (l, mut b) = bpa_ok();
        pr_campo(&l, &mut b, "02", "prd-ldade", "");
        pr_campo(&l, &mut b, "03", "prd-cbo", "");
        let rel = conferir_com_sigtap(&l, &b, Some(&referencia()));
        assert!(!ids(&rel).contains(&"SIG-012"));
        assert!(ids(&rel).contains(&"LEI-005"), "{}", rel.texto());
        let mut r = com_atributos("0301010072", &["012"]);
        r.procedimentos
            .get_mut("0301010030")
            .unwrap()
            .atributos
            .insert("021".into());
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert!(ids(&rel).contains(&"SIG-012"), "{}", rel.texto());
        assert!(
            !ids(&rel).contains(&"LEI-005"),
            "021 dispensa o CBO: {}",
            rel.texto()
        );
        // Idade informada (inclusive 000): 012 satisfeito.
        pr_campo(&l, &mut b, "02", "prd-ldade", "000");
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert!(!ids(&rel).contains(&"SIG-012"), "{}", rel.texto());
    }

    #[test]
    fn atributo_037_exige_cnpj_do_fornecedor_na_linha_13_da_apac() {
        let (l, mut b) = apac_ok(true, "1234567890123");
        pr_campo(&l, &mut b, "13", "pap-cgc", "");
        let mut r = referencia();
        r.procedimentos.insert(
            "0304100010".to_string(),
            crate::sigtap::ProcedimentoSigtap {
                registros: ["06".to_string()].into(),
                ..Default::default()
            },
        );
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert!(!ids(&rel).contains(&"SIG-013"), "{}", rel.texto());
        r.procedimentos
            .get_mut("0304100010")
            .unwrap()
            .atributos
            .insert("037".into());
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert!(ids(&rel).contains(&"SIG-013"), "{}", rel.texto());
    }

    #[test]
    fn cid_principal_e_secundario_da_linha_13_da_apac_cruzam_com_o_sigtap() {
        let (l, b) = apac_ok(true, "1234567890123");
        let reg = l.registro("13").unwrap();
        let ini = b.len() - (reg.tamanho + 2);
        let mut b = b;
        for (nome, v) in [("pap-cidp", "A000"), ("pap-cids", "B24 ")] {
            let c = reg.campo(nome).unwrap();
            b[ini + c.ini - 1..ini + c.fim].copy_from_slice(v.as_bytes());
        }
        let mut r = referencia();
        r.procedimentos.insert(
            "0304100010".to_string(),
            crate::sigtap::ProcedimentoSigtap {
                registros: ["06".to_string()].into(),
                cids: ["A000".to_string()].into(),
                ..Default::default()
            },
        );
        // A000 é admitido, B24 não: um achado só, no secundário.
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        let cid: Vec<_> = ids(&rel).into_iter().filter(|i| *i == "SIG-004").collect();
        assert_eq!(cid, ["SIG-004"], "{}", rel.texto());
        assert!(rel.texto().contains("pap-cids") && !rel.texto().contains("B24"));
        // Procedimento sem restrição de CID: nada a apontar.
        r.procedimentos.get_mut("0304100010").unwrap().cids.clear();
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert!(!ids(&rel).contains(&"SIG-004"));
    }

    #[test]
    fn incompatibilidade_na_mesma_apac_respeita_numero_e_excecao() {
        use crate::sigtap::ProcedimentoSigtap;
        let l = Leiaute::apac();
        let (pa, pb) = ("0304100010", "0304100029");
        let mk = |num: &str, proc: &str| {
            let p = zeros(&l, "13", "pap-codproc", proc.parse().unwrap());
            linha(&l, "13", "202608", &[("pap-num", num), ("pap-codproc", &p)])
        };
        let n1 = "1234567890123";
        let n2 = "1234567890124";
        let corpo = |num: &str| linha(&l, "14", "202608", &[("apa-num", num)]);
        let monta = |linhas: Vec<Vec<u8>>| {
            let mut b = linha(&l, "01", "202608", &[]);
            for x in linhas {
                b.extend_from_slice(&x);
            }
            b
        };
        let mut ref_ = ReferenciaSigtap {
            competencia: "202608".into(),
            ..Default::default()
        };
        for c in [pa, pb] {
            ref_.procedimentos.insert(
                c.into(),
                ProcedimentoSigtap {
                    registros: ["06".to_string(), "07".to_string()].into(),
                    ..Default::default()
                },
            );
        }
        let par = |a: &str, b: &str| {
            (
                a.to_string(),
                "07".to_string(),
                b.to_string(),
                "07".to_string(),
            )
        };
        ref_.incompativeis.insert(par(pa, pb));
        ref_.incompativeis.insert(par(pb, pa));
        let ids = |b: &[u8], r: &ReferenciaSigtap| {
            let r = conferir_com_sigtap(&l, b, Some(r));
            r.achados.iter().map(|a| a.regra).collect::<Vec<_>>()
        };
        // Mesma APAC: aponta.
        let junto = monta(vec![corpo(n1), mk(n1, pa), mk(n1, pb)]);
        assert!(ids(&junto, &ref_).contains(&"SIG-008"));
        // APAC diferentes: não aponta.
        let separado = monta(vec![corpo(n1), corpo(n2), mk(n1, pa), mk(n2, pb)]);
        assert!(!ids(&separado, &ref_).contains(&"SIG-008"));
        // Mesmo procedimento repetido: não aponta.
        let repetido = monta(vec![corpo(n1), mk(n1, pa), mk(n1, pa)]);
        assert!(!ids(&repetido, &ref_).contains(&"SIG-008"));
        // Com exceção registrada: não aponta.
        ref_.excecoes.insert(par(pa, pb));
        assert!(!ids(&junto, &ref_).contains(&"SIG-008"));
    }

    #[test]
    fn quantidade_acima_da_permitida_no_par_principal_compativel() {
        use crate::sigtap::ProcedimentoSigtap;
        let l = Leiaute::apac();
        let (pp, pc) = ("0304100010", "0304100029");
        let n1 = "1234567890123";
        let corpo = {
            let p = zeros(&l, "14", "apa-codprinc", pp.parse().unwrap());
            linha(&l, "14", "202608", &[("apa-num", n1), ("apa-codprinc", &p)])
        };
        let mk = |proc: &str, qtd: u64| {
            let p = zeros(&l, "13", "pap-codproc", proc.parse().unwrap());
            let q = zeros(&l, "13", "pap-qtdprod", qtd);
            linha(
                &l,
                "13",
                "202608",
                &[("pap-num", n1), ("pap-codproc", &p), ("pap-qtdprod", &q)],
            )
        };
        let monta = |linhas: Vec<Vec<u8>>| {
            let mut b = linha(&l, "01", "202608", &[]);
            for x in linhas {
                b.extend_from_slice(&x);
            }
            b
        };
        let mut ref_ = ReferenciaSigtap {
            competencia: "202608".into(),
            ..Default::default()
        };
        for c in [pp, pc] {
            ref_.procedimentos.insert(
                c.into(),
                ProcedimentoSigtap {
                    registros: ["06".to_string(), "07".to_string()].into(),
                    ..Default::default()
                },
            );
        }
        let chave = |a: &str, b: &str| {
            (
                a.to_string(),
                "06".to_string(),
                b.to_string(),
                "07".to_string(),
            )
        };
        let ids = |b: &[u8], r: &ReferenciaSigtap| {
            let r = conferir_com_sigtap(&l, b, Some(r));
            r.achados.iter().map(|a| a.regra).collect::<Vec<_>>()
        };
        let acima = monta(vec![corpo.clone(), mk(pc, 3)]);
        // Sem limite cadastrado: não aponta.
        assert!(!ids(&acima, &ref_).contains(&"SIG-015"));
        ref_.qt_permitida.insert(chave(pp, pc), 2);
        assert!(ids(&acima, &ref_).contains(&"SIG-015"));
        // No limite: não aponta.
        let no_limite = monta(vec![corpo.clone(), mk(pc, 2)]);
        assert!(!ids(&no_limite, &ref_).contains(&"SIG-015"));
        // Sentido contrário (compatível → principal): não vale.
        ref_.qt_permitida.clear();
        ref_.qt_permitida.insert(chave(pc, pp), 1);
        assert!(!ids(&acima, &ref_).contains(&"SIG-015"));
    }

    #[test]
    fn idade_do_bpa_c_e_cbo_em_branco_nao_geram_falso_alerta() {
        let (l, mut b) = bpa_ok();
        let c = l.registro("02").unwrap().campo("prd-ldade").unwrap();
        b[132 + c.ini - 1..132 + c.fim]
            .copy_from_slice(format!("{:0>w$}", 1, w = c.tamanho()).as_bytes());
        let mut r = referencia();
        let p = r.procedimentos.get_mut("0301010072").unwrap();
        p.idade_min_meses = Some(12 * 60); // 60 anos; BPA-C tem idade 001 (1 ano)
        let rel = conferir_com_sigtap(&l, &b, Some(&r));
        assert_eq!(ids(&rel), ["SIG-006"]);
        assert!(!rel.texto().contains("225"));
    }

    fn ref_cnes(l: &Leiaute, b: &[u8]) -> ReferenciaCnes {
        let (cnes, pares) = crate::cnes::pares_do_arquivo(l, b);
        assert!(!cnes.is_empty() && !pares.is_empty());
        let mut r = ReferenciaCnes {
            competencia: "202608".into(),
            ..Default::default()
        };
        for c in cnes {
            let mut u = crate::cnes::UnidadeCnes::default();
            for (pc, p) in &pares {
                if *pc == c {
                    u.aptidao.insert(p.clone(), true);
                }
            }
            r.unidades.insert(c, u);
        }
        r
    }

    #[test]
    fn cnes_correto_e_sem_cnes_avisa() {
        let (l, b) = bpa_ok();
        let r = conferir_com_cnes(&l, &b, Some(&referencia()), Some(&ref_cnes(&l, &b)));
        assert!(r.achados.is_empty(), "{}", r.texto());
        let r = conferir_com_cnes(&l, &b, Some(&referencia()), None);
        assert_eq!(ids(&r), ["CNE-000"]);
        // As funções antigas nunca falam de CNES.
        assert!(
            conferir_com_sigtap(&l, &b, Some(&referencia()))
                .achados
                .is_empty()
        );
    }

    #[test]
    fn cnes_ausente_inapto_e_cbo_sem_profissional() {
        let (l, b) = bpa_ok();
        let mut rc = ref_cnes(&l, &b);
        let cnes: Vec<String> = rc.unidades.keys().cloned().collect();
        // Unidade inapta a todos os procedimentos e com profissionais de outro CBO.
        for u in rc.unidades.values_mut() {
            for v in u.aptidao.values_mut() {
                *v = false;
            }
            u.cbos = Some(["999999".to_string()].into());
        }
        let r = conferir_com_cnes(&l, &b, Some(&referencia()), Some(&rc));
        for id in ["CNE-002", "CNE-003"] {
            assert!(ids(&r).contains(&id), "{id}\n{}", r.texto());
        }
        // Profissionais não carregados: nada a dizer do CBO.
        for u in rc.unidades.values_mut() {
            u.cbos = None;
        }
        let r = conferir_com_cnes(&l, &b, Some(&referencia()), Some(&rc));
        assert!(!ids(&r).contains(&"CNE-003"));
        // CNES que não consta no banco.
        for c in cnes {
            rc.unidades.remove(&c);
        }
        let r = conferir_com_cnes(&l, &b, Some(&referencia()), Some(&rc));
        assert!(!ids(&r).is_empty() && ids(&r).iter().all(|i| *i == "CNE-001"));
    }

    fn historico(meses: usize, com_producao: usize, procs: &[&str]) -> crate::HistoricoUnidade {
        crate::HistoricoUnidade {
            meses_consultados: (0..meses).map(|i| format!("2025{:02}", i + 1)).collect(),
            meses_com_producao: com_producao,
            procedimentos: procs.iter().map(|p| p.to_string()).collect(),
        }
    }

    fn ref_producao(l: &Leiaute, b: &[u8], h: crate::HistoricoUnidade) -> ReferenciaProducao {
        let (cnes, _) = crate::cnes::pares_do_arquivo(l, b);
        ReferenciaProducao {
            unidades: cnes.into_iter().map(|c| (c, h.clone())).collect(),
        }
    }

    #[test]
    fn procedimento_sem_producao_da_unidade_vira_so_informacao_agrupada() {
        let (l, b) = bpa_ok();
        // A unidade produziu 0301010072 mas nunca 0301010030.
        let rp = ref_producao(&l, &b, historico(12, 12, &["0301010072"]));
        let rel = conferir_completo(&l, &b, Some(&referencia()), None, Some(&rp));
        let pro: Vec<_> = rel
            .achados
            .iter()
            .filter(|a| a.regra.starts_with("PRO-"))
            .collect();
        assert_eq!(pro.len(), 1, "{}", rel.texto());
        assert_eq!(pro[0].regra, "PRO-001");
        assert_eq!(pro[0].severidade, Severidade::Informacao);
        assert_eq!(pro[0].estado, crate::Estado::NaoConfirmada);
        let d = pro[0].detalhe.as_ref().unwrap();
        assert!(
            d.contains("12 de 12") && d.contains("0301010030") && !d.contains("0301010072"),
            "{d}"
        );
        // Não vira erro nem advertência.
        assert_eq!(rel.contar(Severidade::Erro), 0, "{}", rel.texto());
        assert_eq!(rel.contar(Severidade::Advertencia), 0, "{}", rel.texto());
    }

    #[test]
    fn menos_de_12_meses_diz_quantos_foram_consultados() {
        let (l, b) = bpa_ok();
        let rp = ref_producao(&l, &b, historico(5, 5, &["0301010072"]));
        let rel = conferir_completo(&l, &b, Some(&referencia()), None, Some(&rp));
        let d = rel
            .achados
            .iter()
            .find(|a| a.regra == "PRO-001")
            .unwrap()
            .detalhe
            .clone()
            .unwrap();
        assert!(
            d.contains("5 de 12") && d.contains("só 5 dos 12 meses"),
            "{d}"
        );
    }

    #[test]
    fn unidade_sem_producao_ou_nova_so_explica() {
        let (l, b) = bpa_ok();
        // Unidade ausente da produção carregada.
        let vazio = ReferenciaProducao::default();
        let rel = conferir_completo(&l, &b, Some(&referencia()), None, Some(&vazio));
        assert_eq!(
            ids(&rel)
                .into_iter()
                .filter(|i| i.starts_with("PRO-"))
                .collect::<Vec<_>>(),
            ["PRO-000"]
        );
        // Unidade com produção em só 2 meses (nova): também só explica.
        let rp = ref_producao(&l, &b, historico(12, 2, &["0301010072"]));
        let rel = conferir_completo(&l, &b, Some(&referencia()), None, Some(&rp));
        assert_eq!(
            ids(&rel)
                .into_iter()
                .filter(|i| i.starts_with("PRO-"))
                .collect::<Vec<_>>(),
            ["PRO-000"]
        );
    }

    #[test]
    fn sem_producao_carregada_avisa_que_nao_checou_e_procedimento_que_nao_existe_fica_com_sig_001()
    {
        let (l, b) = bpa_ok();
        let rel = conferir_completo(&l, &b, Some(&referencia()), None, None);
        let a = rel
            .achados
            .iter()
            .find(|a| a.regra == "PRO-000")
            .expect("avisa");
        assert!(a.detalhe.as_ref().unwrap().contains("não está carregada"));
        assert_eq!(a.severidade, Severidade::Informacao);
        // As outras entradas não falam de produção.
        assert!(
            ids(&conferir_com_sigtap(&l, &b, Some(&referencia())))
                .iter()
                .all(|i| !i.starts_with("PRO-"))
        );
        let mut r = referencia();
        r.procedimentos.remove("0301010030");
        let rp = ref_producao(&l, &b, historico(12, 12, &["0301010072"]));
        let rel = conferir_completo(&l, &b, Some(&r), None, Some(&rp));
        assert!(
            ids(&rel).contains(&"SIG-001") && !ids(&rel).contains(&"PRO-001"),
            "{}",
            rel.texto()
        );
    }
}
