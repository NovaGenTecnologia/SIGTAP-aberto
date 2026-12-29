//! Ligação dos medicamentos do SIGTAP (grupo 06) às apresentações da TUSS 20.
//!
//! O SIGTAP descreve o medicamento por substância, dose e forma ("LAMOTRIGINA 50 MG (POR
//! COMPRIMIDO)"); a TUSS 20 lista cada apresentação comercial ("50 MG COM CT BL AL X 30"). Por
//! isso a ligação é **um para muitos** e é feita por regra, sem gravar pares: o item SIGTAP liga
//! a todas as apresentações da TUSS 20 com a mesma substância, dose e forma. É sempre sugestão
//! (não confirmada); na dúvida, sem ligação.
//!
//! A TUSS 20 traz marca no termo em boa parte das linhas; a substância dessas vem do registro
//! ANVISA (planilha da TUSS 20 × lista de preços da CMED), quando o programa a tem.

use crate::{linhas_da_aba, sem_acento};
use std::collections::HashMap;
use std::path::Path;

/// Uma apresentação da TUSS 20 (medicamentos).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Apresentacao {
    pub codigo: String,
    pub termo: String,
    pub apresentacao: String,
    pub laboratorio: String,
    pub registro: String,
    /// Data de fim de vigência, quando houver (número serial do Excel no arquivo da ANS).
    pub vigente: bool,
}

/// Lê a planilha oficial da TUSS 20 (xlsx da ANS): cabeçalho "Código do Termo"; colunas A código,
/// B termo, C apresentação, D laboratório, F fim de vigência, H registro ANVISA.
pub fn ler_tuss20_xlsx(caminho: &Path) -> Result<Vec<Apresentacao>, String> {
    let linhas = linhas_da_aba(caminho, "Código do Termo", "TUSS 20")?;
    let mut out = Vec::new();
    for c in linhas {
        let a = c.get("A").map(|s| s.trim()).unwrap_or("");
        if a.is_empty() || !a.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let pega = |k: &str| c.get(k).map(|s| s.trim().to_string()).unwrap_or_default();
        out.push(Apresentacao {
            codigo: a.to_string(),
            termo: pega("B"),
            apresentacao: pega("C"),
            laboratorio: pega("D"),
            registro: pega("H"),
            vigente: pega("F").is_empty(),
        });
    }
    if out.is_empty() {
        return Err("a aba da TUSS 20 está sem linhas de dados. Baixe de novo a planilha \"TUSS 20 - Medicamentos\" da ANS.".into());
    }
    Ok(out)
}

/// Maiúsculas sem acento, espaços colapsados.
pub fn normalizar(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut esp = true;
    for c in s.chars().map(sem_acento) {
        let c = c.to_ascii_uppercase();
        if c.is_whitespace() {
            if !esp {
                o.push(' ');
            }
            esp = true;
        } else {
            o.push(c);
            esp = false;
        }
    }
    while o.ends_with(' ') {
        o.pop();
    }
    o
}

fn palavras(s: &str) -> Vec<&str> {
    s.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect()
}

fn tem_palavra(n: &str, exata: &[&str], comeca: &[&str]) -> bool {
    palavras(n)
        .iter()
        .any(|p| exata.contains(p) || comeca.iter().any(|c| p.starts_with(c)))
}

/// Número no formato brasileiro ("0,25", "4.000", "1.250,5") ou com ponto decimal ("2.5").
fn numero(s: &str) -> Option<f64> {
    let s = s.trim_matches(|c| c == '.' || c == ',');
    if s.is_empty() {
        return None;
    }
    if s.contains(',') {
        return s.replace('.', "").replace(',', ".").parse().ok();
    }
    let g: Vec<&str> = s.split('.').collect();
    let milhar = g.len() > 1
        && (1..=3).contains(&g[0].len())
        && g[1..]
            .iter()
            .all(|x| x.len() == 3 && x.bytes().all(|b| b.is_ascii_digit()));
    if milhar {
        s.replace('.', "").parse().ok()
    } else {
        s.parse().ok()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Medida {
    /// Massa, em microgramas.
    Massa,
    /// Unidades internacionais ou unidades.
    Unidade,
}

/// Dose lida do texto: valor na unidade-base e, se for concentração, o volume em mL.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dose {
    pub valor: f64,
    pub medida: Medida,
    pub concentracao: bool,
    pub ml: f64,
    /// Posição (em bytes) do início da dose no texto normalizado.
    pub pos: usize,
}

impl Dose {
    fn por_ml(&self) -> f64 {
        self.valor / if self.ml > 0.0 { self.ml } else { 1.0 }
    }
}

fn unidade(p: &str) -> Option<(f64, Medida)> {
    match p {
        "MG" => Some((1e3, Medida::Massa)),
        "MCG" => Some((1.0, Medida::Massa)),
        "G" => Some((1e6, Medida::Massa)),
        "UI" | "U" => Some((1.0, Medida::Unidade)),
        _ => None,
    }
}

/// Primeira dose do texto normalizado ("500 MG", "0,25 MCG", "4.000 UI", "10 MG/ML", "40 MG/0,4 ML").
pub fn achar_dose(n: &str) -> Option<Dose> {
    let b = n.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let inicio_ok = b[i].is_ascii_digit() && (i == 0 || !b[i - 1].is_ascii_alphanumeric());
        if !inicio_ok {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'.' || b[j] == b',') {
            j += 1;
        }
        let num = &n[i..j];
        let mut k = j;
        while k < b.len() && b[k] == b' ' {
            k += 1;
        }
        let ini_u = k;
        while k < b.len() && b[k].is_ascii_alphabetic() {
            k += 1;
        }
        let Some((fator, medida)) = unidade(&n[ini_u..k]) else {
            i = j.max(i + 1);
            continue;
        };
        let Some(v) = numero(num) else {
            i = j.max(i + 1);
            continue;
        };
        // concentração: "/ML" ou "/<n> ML"
        let mut m = k;
        while m < b.len() && b[m] == b' ' {
            m += 1;
        }
        let (mut conc, mut ml) = (false, 1.0);
        if m < b.len() && b[m] == b'/' {
            let mut q = m + 1;
            while q < b.len() && b[q] == b' ' {
                q += 1;
            }
            let ini_n = q;
            while q < b.len() && (b[q].is_ascii_digit() || b[q] == b'.' || b[q] == b',') {
                q += 1;
            }
            let vol = if q > ini_n {
                numero(&n[ini_n..q])
            } else {
                Some(1.0)
            };
            while q < b.len() && b[q] == b' ' {
                q += 1;
            }
            let ini_m = q;
            while q < b.len() && b[q].is_ascii_alphabetic() {
                q += 1;
            }
            if &n[ini_m..q] == "ML"
                && let Some(vol) = vol
            {
                conc = true;
                ml = vol;
            }
        }
        return Some(Dose {
            valor: v * fator,
            medida,
            concentracao: conc,
            ml,
            pos: i,
        });
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forma {
    Capsula,
    Comprimido,
    Supositorio,
    Injetavel,
    SolucaoOral,
}

fn forma_sigtap(n: &str) -> Option<Forma> {
    if tem_palavra(n, &["CAPS"], &["CAPSULA"]) {
        Some(Forma::Capsula)
    } else if tem_palavra(n, &[], &["COMPRIMIDO", "COMRIMIDO", "DRAGEA"]) {
        Some(Forma::Comprimido)
    } else if tem_palavra(n, &[], &["SUPOSIT"]) {
        Some(Forma::Supositorio)
    } else if tem_palavra(
        n,
        &[],
        &["INJETAVEL", "INJENTAVEL", "AMPOLA", "SERINGA", "LIOFILIZAD"],
    ) {
        Some(Forma::Injetavel)
    } else if n.contains("SOLUCAO ORAL") || n.contains("SUSPENSAO ORAL") {
        Some(Forma::SolucaoOral)
    } else {
        None
    }
}

/// A forma da apresentação da TUSS 20 é a indicada? ("COM REV", "CAP DURA", "SOL INJ", ...)
fn forma_confere(f: Forma, a: &str) -> bool {
    let p = palavras(a);
    match f {
        Forma::Capsula => p.contains(&"CAP"),
        Forma::Comprimido => p
            .iter()
            .any(|x| ["COM", "COMP", "CPR", "DRG", "DRAG"].contains(x)),
        Forma::Supositorio => p.iter().any(|x| x.starts_with("SUP")),
        Forma::Injetavel => {
            p.iter().any(|x| ["INJ", "SER", "AMP", "LIOF"].contains(x)) || a.contains("SOL INJ")
        }
        Forma::SolucaoOral => {
            a.contains("SOL OR")
                || a.contains("SUSP OR")
                || p.contains(&"XPE")
                || p.contains(&"GOT")
        }
    }
}

fn tem_comprimido_ou_capsula(a: &str) -> bool {
    let p = palavras(a);
    p.iter().any(|x| ["COM", "CAP", "CPR", "COMP"].contains(x))
}

fn especial_sigtap(n: &str) -> bool {
    ["DISPERS", "MASTIG", "SUSPENS", "ORODISP"]
        .iter()
        .any(|w| n.contains(w))
}

fn especial_tuss(a: &str) -> bool {
    let p = palavras(a);
    p.iter()
        .any(|x| ["SUS", "DISP", "MAST", "ORODISP"].contains(x))
        || p.windows(2).any(|w| w[0] == "COM" && w[1] == "OR")
}

fn liberacao_sigtap(n: &str) -> bool {
    ["PROLONGADA", "MODIFICADA", "RETARDADA", "CONTROLADA"]
        .iter()
        .any(|w| n.contains(&format!("LIBERACAO {w}")))
        || n.contains("DESINTEGRACAO LENTA")
}

fn liberacao_tuss(a: &str) -> bool {
    let p = palavras(a);
    let lib = p.windows(2).any(|w| {
        w[0] == "LIB"
            && ["PROL", "MOD", "RET", "CONT"]
                .iter()
                .any(|x| w[1].starts_with(x))
    });
    lib || p.iter().any(|x| {
        ["XR", "LP", "SR", "CR", "MR", "PROL"].contains(x)
            || x.starts_with("RETARD")
            || x.starts_with("LIBERACAO")
    })
}

/// Tamanho do frasco/bisnaga: "(10 G)", "DE 60 ML", "COM 10 ML".
fn pacote_sigtap(n: &str, a_partir: usize) -> Option<(f64, &'static str)> {
    let t = &n[a_partir..];
    let p: Vec<&str> = t.split(' ').collect();
    for (i, w) in p.iter().enumerate() {
        let (num, un, tem_gatilho) = {
            let w = w.trim_matches(|c| c == ')' || c == '.');
            // "(10" "G)" ou "10G" ou "10" "G"
            if let Some(r) = w.strip_prefix('(') {
                let r2 = r.trim_end_matches(|c: char| c.is_ascii_alphabetic());
                let un_colado = &r[r2.len()..];
                if un_colado == "G" || un_colado == "ML" {
                    (r2, un_colado, true)
                } else {
                    let prox = p
                        .get(i + 1)
                        .map(|x| x.trim_matches(|c| c == ')' || c == '.'))
                        .unwrap_or("");
                    (r, prox, true)
                }
            } else {
                let gatilho = i > 0 && ["DE", "COM", "CONTENDO", "EMBALAGEM"].contains(&p[i - 1]);
                let w2 = w.trim_end_matches(|c: char| c.is_ascii_alphabetic());
                let un_colado = &w[w2.len()..];
                if gatilho && (un_colado == "G" || un_colado == "ML") {
                    (w2, un_colado, true)
                } else {
                    let prox = p
                        .get(i + 1)
                        .map(|x| x.trim_matches(|c| c == ')' || c == '.'))
                        .unwrap_or("");
                    (w, prox, gatilho)
                }
            }
        };
        if !tem_gatilho || num.is_empty() || !num.bytes().next().is_some_and(|b| b.is_ascii_digit())
        {
            continue;
        }
        let un: &'static str = match un {
            "G" => "G",
            "ML" => "ML",
            _ => continue,
        };
        if let Some(v) = numero(num) {
            return Some((v, un));
        }
    }
    None
}

fn pacote_tuss(a: &str) -> Option<(f64, &'static str)> {
    let p: Vec<&str> = a.split(' ').collect();
    for (i, w) in p.iter().enumerate() {
        if *w != "X" {
            continue;
        }
        let Some(n) = p.get(i + 1) else { continue };
        let n2 = n.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        let colado = &n[n2.len()..];
        let (num, un) = if colado.is_empty() {
            (*n, p.get(i + 2).copied().unwrap_or(""))
        } else {
            (n2, colado)
        };
        let un: &'static str = match un {
            "G" => "G",
            "ML" => "ML",
            _ => continue,
        };
        if let Some(v) = numero(num) {
            return Some((v, un));
        }
    }
    None
}

/// O que se leu do nome de um medicamento do SIGTAP.
#[derive(Debug, Clone, PartialEq)]
pub enum Leitura {
    Item(Item),
    /// Associação de substâncias ("A + B"): não ligada.
    Combinacao,
    /// Sem dose no nome (ex.: "ABCIXIMABE"): não ligada.
    SemDose,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// Palavras da substância, normalizadas.
    pub substancia: Vec<String>,
    pub dose: Dose,
    pub forma: Option<Forma>,
    pub liberacao_modificada: bool,
    /// Comprimido dispersível, mastigável ou orodispersível: só liga a apresentação do mesmo tipo.
    pub forma_especial: bool,
    pub pacote: Option<(f64, &'static str)>,
}

/// Palavras que só complementam o nome do sal e podem faltar na TUSS ("CLORIDRATO DE X").
const SAIS: [&str; 11] = [
    "CLORIDRATO",
    "SULFATO",
    "ACETATO",
    "FUMARATO",
    "SODIO",
    "HIDRATADA",
    "MONOIDRATADO",
    "OLAMINA",
    "DIPROPIONATO",
    "BROMETO",
    "SODICA",
];
const IGNORAR: [&str; 5] = ["TIPO", "TRANSPLANTE", "LIBERACAO", "CONTROLADA", "PARA"];

fn sodio(w: &str) -> String {
    match w {
        "SODICA" | "SODICO" => "SODIO".to_string(),
        w => w.to_string(),
    }
}

/// Lê o nome de um medicamento do SIGTAP (ex.: "LAMOTRIGINA 50 MG (POR COMPRIMIDO)").
pub fn ler_item(nome: &str) -> Leitura {
    let n = normalizar(nome);
    let Some(dose) = achar_dose(&n) else {
        return Leitura::SemDose;
    };
    if n.contains(" + ") || n.contains("+ ") || n.contains(" +") {
        return Leitura::Combinacao;
    }
    let antes = &n[..dose.pos];
    let antes = antes.split('(').next().unwrap_or("");
    let substancia: Vec<String> = antes
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.len() >= 4 && !IGNORAR.contains(w))
        .map(sodio)
        .collect();
    if substancia.is_empty() {
        return Leitura::SemDose;
    }
    Leitura::Item(Item {
        substancia,
        dose,
        forma: forma_sigtap(&n),
        liberacao_modificada: liberacao_sigtap(&n),
        forma_especial: especial_sigtap(&n),
        pacote: pacote_sigtap(&n, dose.pos),
    })
}

/// Apresentação da TUSS 20 já preparada para a busca.
#[derive(Debug, Clone)]
pub struct Preparada {
    pub indice: usize,
    /// Palavras da substância (do termo e, se houver, da CMED), com SODICO = SODIO.
    palavras: Vec<String>,
    apres: String,
    dose: Option<Dose>,
    pacote: Option<(f64, &'static str)>,
    liberacao: bool,
    especial: bool,
    associacao: bool,
}

/// Prepara a TUSS 20. `substancia_por_registro` vem da lista da CMED (registro ANVISA → substância);
/// pode estar vazio (a ligação então só vê as linhas cujo termo já é a substância).
pub fn preparar(
    base: &[Apresentacao],
    substancia_por_registro: &HashMap<String, String>,
) -> Vec<Preparada> {
    base.iter()
        .enumerate()
        .map(|(indice, a)| {
            let termo = normalizar(&a.termo);
            let ap = normalizar(&a.apresentacao);
            let cmed = substancia_por_registro
                .get(a.registro.trim())
                .map(|s| normalizar(s))
                .unwrap_or_default();
            let mut palavras: Vec<String> = Vec::new();
            for t in [&termo, &cmed] {
                for w in t
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .filter(|w| !w.is_empty())
                {
                    palavras.push(sodio(w));
                }
            }
            let associacao = ap.contains('+') || termo.contains('+') || cmed.contains(';');
            Preparada {
                indice,
                palavras,
                dose: achar_dose(&ap),
                pacote: pacote_tuss(&ap),
                liberacao: liberacao_tuss(&ap),
                especial: especial_tuss(&ap),
                associacao,
                apres: ap,
            }
        })
        .collect()
}

fn dose_igual(s: &Dose, t: &Dose, apres: &str) -> bool {
    if s.medida != t.medida {
        return false;
    }
    let perto = |x: f64, y: f64| (x - y).abs() <= 1e-9 * x.abs().max(y.abs()).max(1.0);
    if s.concentracao == t.concentracao {
        return perto(s.por_ml(), t.por_ml());
    }
    if !s.concentracao && t.concentracao {
        // SIGTAP dá o total do frasco; a TUSS dá a concentração e o volume ("20 MG/ML ... X 5 ML")
        return match pacote_tuss(apres) {
            Some((v, "ML")) => perto(t.por_ml() * v, s.valor),
            _ => false,
        };
    }
    false
}

/// Índices (em `preparadas`) das apresentações da TUSS 20 que correspondem ao item.
pub fn ligar(item: &Item, preparadas: &[Preparada]) -> Vec<usize> {
    let obrigatorias: Vec<&String> = if item.substancia.len() > 1 {
        item.substancia
            .iter()
            .filter(|w| !SAIS.contains(&w.as_str()))
            .collect()
    } else {
        item.substancia.iter().collect()
    };
    preparadas
        .iter()
        .filter(|p| {
            if p.associacao {
                return false;
            }
            // todas as palavras da substância, inteiras, no termo ou na CMED
            let substancia_ok = obrigatorias
                .iter()
                .all(|w| p.palavras.iter().any(|x| x == *w))
                && item
                    .substancia
                    .iter()
                    .filter(|w| SAIS.contains(&w.as_str()) && **w == "SODIO")
                    .all(|w| p.palavras.iter().any(|x| x == w));
            if !substancia_ok {
                return false;
            }
            let Some(td) = p.dose else { return false };
            if !dose_igual(&item.dose, &td, &p.apres) {
                return false;
            }
            match item.forma {
                Some(f) if !forma_confere(f, &p.apres) => return false,
                None if tem_comprimido_ou_capsula(&p.apres) => return false,
                _ => {}
            }
            if item.liberacao_modificada != p.liberacao || item.forma_especial != p.especial {
                return false;
            }
            // "40 MG/0,4 ML": a seringa também tem de ter o volume do SIGTAP
            if item.dose.concentracao
                && (item.dose.ml - 1.0).abs() > 1e-9
                && p.pacote != Some((item.dose.ml, "ML"))
            {
                return false;
            }
            if let Some((v, u)) = item.pacote {
                match p.pacote {
                    Some((tv, tu)) if tu == u && (tv - v).abs() < 1e-9 => {}
                    _ => return false,
                }
            }
            true
        })
        .map(|p| p.indice)
        .collect()
}

/// Registro ANVISA → substância, lido da lista de preços da CMED (CSV da ANVISA, separador `;`,
/// colunas "SUBSTÂNCIA" e "REGISTRO"). Linha de associação vem como "A;B" entre aspas.
pub fn ler_cmed_substancias(texto: &str) -> Result<HashMap<String, String>, String> {
    fn campos(l: &str) -> Vec<String> {
        let (mut o, mut c, mut aspas) = (Vec::new(), String::new(), false);
        for ch in l.chars() {
            match ch {
                '"' => aspas = !aspas,
                ';' if !aspas => o.push(std::mem::take(&mut c)),
                _ => c.push(ch),
            }
        }
        o.push(c);
        o
    }
    let mut linhas = texto.trim_start_matches('\u{feff}').lines();
    let cab: Vec<String> = campos(linhas.next().unwrap_or(""))
        .iter()
        .map(|c| normalizar(c))
        .collect();
    let (Some(is), Some(ir)) = (
        cab.iter().position(|c| c == "SUBSTANCIA"),
        cab.iter().position(|c| c == "REGISTRO"),
    ) else {
        return Err("a lista da CMED não tem as colunas SUBSTÂNCIA e REGISTRO. Confira se é o arquivo \"TA_PRECO_MEDICAMENTO\" da ANVISA.".into());
    };
    let mut m = HashMap::new();
    for l in linhas {
        let c = campos(l);
        let (Some(s), Some(r)) = (c.get(is), c.get(ir)) else {
            continue;
        };
        let r = r.trim();
        if r.len() >= 9 && r.bytes().all(|b| b.is_ascii_digit()) {
            m.entry(r.to_string())
                .or_insert_with(|| s.trim().to_string());
        }
    }
    Ok(m)
}

/// Liga cada item do grupo 06 ("06...") às apresentações da TUSS 20. Devolve, na ordem dos
/// procedimentos, `(código, nome, quantidade de apresentações)`.
pub fn ligar_grupo06(
    procedimentos: &[(String, String)],
    preparadas: &[Preparada],
) -> Vec<(String, String, Vec<usize>)> {
    procedimentos
        .iter()
        .filter(|(c, _)| c.starts_with("06"))
        .map(|(c, n)| {
            let l = match ler_item(n) {
                Leitura::Item(i) => ligar(&i, preparadas),
                _ => Vec::new(),
            };
            (c.clone(), n.clone(), l)
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn item(nome: &str) -> Item {
        match ler_item(nome) {
            Leitura::Item(i) => i,
            o => panic!("{nome}: {o:?}"),
        }
    }

    fn ap(termo: &str, apres: &str, reg: &str) -> Apresentacao {
        Apresentacao {
            codigo: "90000001".into(),
            termo: termo.into(),
            apresentacao: apres.into(),
            laboratorio: "LAB".into(),
            registro: reg.into(),
            vigente: true,
        }
    }

    fn quantos(nome: &str, base: &[Apresentacao], cmed: &[(&str, &str)]) -> usize {
        let m: HashMap<String, String> = cmed
            .iter()
            .map(|(r, s)| (r.to_string(), s.to_string()))
            .collect();
        ligar(&item(nome), &preparar(base, &m)).len()
    }

    #[test]
    fn le_a_cmed_com_aspas_e_bom() {
        let t = "\u{feff}SUBSTÂNCIA;CNPJ;LABORATÓRIO;CÓDIGO GGREM;REGISTRO;EAN 1\n\"A;B\";1;L;1;1000000000001;-\nLAMOTRIGINA;1;L;2;1000000000002;-\n";
        let m = ler_cmed_substancias(t).unwrap();
        assert_eq!(m["1000000000001"], "A;B");
        assert_eq!(m["1000000000002"], "LAMOTRIGINA");
        assert!(ler_cmed_substancias("X;Y\n1;2").is_err());
    }

    #[test]
    fn numeros_no_formato_brasileiro() {
        assert_eq!(numero("0,25"), Some(0.25));
        assert_eq!(numero("4.000"), Some(4000.0));
        assert_eq!(numero("10.000.000"), Some(10_000_000.0));
        assert_eq!(numero("2.5"), Some(2.5));
        assert_eq!(numero("1.250,5"), Some(1250.5));
    }

    #[test]
    fn dose_total_concentracao_e_unidades() {
        let d = achar_dose("LAMOTRIGINA 50 MG (POR COMPRIMIDO)").unwrap();
        assert_eq!((d.valor, d.concentracao), (50_000.0, false));
        let d = achar_dose("CODEINA 3 MG/ML SOLUCAO ORAL").unwrap();
        assert_eq!((d.valor, d.concentracao, d.ml), (3_000.0, true, 1.0));
        let d = achar_dose("USTEQUINUMABE 45 MG/0,5ML SOLUCAO").unwrap();
        assert_eq!((d.valor, d.ml), (45_000.0, 0.5));
        let d = achar_dose("ALFAEPOETINA 4.000 UI INJETAVEL").unwrap();
        assert_eq!((d.valor, d.medida), (4000.0, Medida::Unidade));
        assert!(achar_dose("ABCIXIMABE").is_none());
        let d = achar_dose("LEVETIRACETAM 100 MG /ML SOLUCAO ORAL").unwrap();
        assert!(d.concentracao);
    }

    #[test]
    fn le_o_nome_do_sigtap() {
        assert!(matches!(ler_item("ABCIXIMABE"), Leitura::SemDose));
        assert!(matches!(
            ler_item("FORMOTEROL 12 MCG + BUDESONIDA 400 MCG (POR CAPSULA INALANTE)"),
            Leitura::Combinacao
        ));
        let i = item("CLORIDRATO DE DONEPEZILA 5 MG (POR COMPRIMIDO)");
        assert_eq!(i.substancia, vec!["CLORIDRATO", "DONEPEZILA"]);
        assert_eq!(i.forma, Some(Forma::Comprimido));
        let i = item("GALANTAMINA 8 MG (POR CÁPSULA DE LIBERAÇÃO PROLONGADA)");
        assert!(i.liberacao_modificada);
        let i = item("TACROLIMO 1 MG/G POMADA DERMATOLÓGICA (30 G)");
        assert_eq!(i.pacote, Some((30.0, "G")));
        let i = item("CICLOSPORINA 100 MG/ML SOLUCAO ORAL (POR FRASCO DE 50 ML)");
        assert_eq!(i.pacote, Some((50.0, "ML")));
        assert_eq!(item("CLOPIDOGREL 75MG (COMPRIMIDO)").dose.valor, 75_000.0);
    }

    #[test]
    fn liga_por_substancia_dose_e_forma() {
        let base = vec![
            ap("LAMOTRIGINA", "50 MG COM CT BL AL PLAS PVDC TRANS X 30", ""),
            ap("LAMOTRIGINA", "100 MG COM CT BL AL X 30", ""),
            ap("LAMICTAL", "50 MG COM CT BL AL X 30", "R1"),
            ap("OUTRA", "50 MG COM CT BL AL X 30", "R2"),
            ap("LAMOTRIGINA", "50 MG CAP DURA CT X 30", ""),
        ];
        let nome = "LAMOTRIGINA 50 MG (POR COMPRIMIDO)";
        assert_eq!(quantos(nome, &base, &[]), 1);
        // com a CMED, a marca também entra
        assert_eq!(
            quantos(nome, &base, &[("R1", "LAMOTRIGINA"), ("R2", "ZOLPIDEM")]),
            2
        );
    }

    #[test]
    fn dose_e_forma_diferentes_nao_ligam() {
        let base = vec![
            ap("MESALAZINA", "400 MG COM REV X 30", ""),
            ap("MESALAZINA", "800 MG COM REV X 30", ""),
            ap("RISEDRONATO SÓDICO", "35 MG COM REV X 4", ""),
        ];
        assert_eq!(quantos("MESALAZINA 500 MG (POR COMPRIMIDO)", &base, &[]), 0);
        assert_eq!(
            quantos("MESALAZINA 250 MG (POR SUPOSITORIO)", &base, &[]),
            0
        );
        assert_eq!(quantos("RISEDRONATO 5 MG (POR COMPRIMIDO)", &base, &[]), 0);
        assert_eq!(quantos("RISEDRONATO 35 MG (POR COMPRIMIDO)", &base, &[]), 1);
    }

    #[test]
    fn total_do_frasco_contra_concentracao_e_volume() {
        let base = vec![
            ap(
                "IMUNOGLOBULINA HUMANA",
                "50 MG/ML SOL INJ CT FA VD X 100ML",
                "",
            ),
            ap(
                "IMUNOGLOBULINA HUMANA",
                "50 MG/ML SOL INJ CT FA VD X 200ML",
                "",
            ),
        ];
        // 5 g = 50 mg/mL x 100 mL
        assert_eq!(
            quantos(
                "IMUNOGLOBULINA HUMANA 5,0 G INJETAVEL (POR FRASCO)",
                &base,
                &[]
            ),
            1
        );
        let sac = vec![ap(
            "FERROPURUM",
            "20 MG/ML SOL INJ IV CT 5 AMP VD AMB X 5 ML",
            "R",
        )];
        assert_eq!(
            quantos(
                "SACARATO DE HIDROXIDO FERRICO 100 MG INJETAVEL (POR FRASCO DE 5 ML)",
                &sac,
                &[("R", "SACARATO DE HIDROXIDO FERRICO")]
            ),
            1
        );
    }

    #[test]
    fn libera_modificada_e_tamanho_do_frasco_precisam_bater() {
        let base = vec![
            ap("QUETIAPINA", "300 MG COM REV LIB PROL CT BL X 30", ""),
            ap("QUETIAPINA", "300 MG COM REV CT BL X 30", ""),
        ];
        assert_eq!(quantos("QUETIAPINA 300 MG (POR COMPRIMIDO)", &base, &[]), 1);
        assert_eq!(
            quantos(
                "QUETIAPINA 300 MG (POR COMPRIMIDO DE LIBERAÇÃO PROLONGADA)",
                &base,
                &[]
            ),
            1
        );
        let pom = vec![
            ap("TACROLIMO", "1 MG/G POM DERM CT BG AL X 10 G", ""),
            ap("TACROLIMO", "1 MG/G POM DERM CT BG AL X 30 G", ""),
        ];
        assert_eq!(
            quantos("TACROLIMO 1 MG/G POMADA DERMATOLÓGICA (30 G)", &pom, &[]),
            1
        );
    }

    #[test]
    fn volume_da_seringa_e_forma_especial_precisam_bater() {
        let base = vec![
            ap("ENOXALOW", "100 MG/ML SOL INJ CX 1 SER VD INC X 0,4 ML", ""),
            ap("ENOXALOW", "100 MG/ML SOL INJ CX 1 SER VD INC X 0,8 ML", ""),
        ];
        let nome = "ENOXAPARINA SÓDICA 40 MG/0,4 ML SOLUÇÃO INJETÁVEL (POR SERINGA PREENCHIDA)";
        let m: HashMap<String, String> = HashMap::new();
        let mut b = base.clone();
        b.iter_mut()
            .for_each(|a| a.termo = "ENOXAPARINA SODICA".into());
        assert_eq!(ligar(&item(nome), &preparar(&b, &m)).len(), 1);
        let lam = vec![
            ap("LAMOTRIGINA", "25 MG COM CT BL AL X 30", ""),
            ap("LAMOTRIGINA", "25 MG COM SUS CT BL AL X 7", ""),
            ap("LAMOTRIGINA", "25 MG COM MAST DISP CT BL X 30", ""),
        ];
        assert_eq!(quantos("LAMOTRIGINA 25 MG (POR COMPRIMIDO)", &lam, &[]), 1);
        assert_eq!(
            quantos("LAMOTRIGINA 25 MG DISPERSÍVEL (POR COMPRIMIDO)", &lam, &[]),
            2
        );
    }

    #[test]
    fn associacao_e_forma_desconhecida_nao_ligam() {
        let base = vec![
            ap(
                "FORMOTEROL + BUDESONIDA",
                "12 MCG + 400 MCG CAP DURA PO INAL",
                "",
            ),
            ap("BUDESONIDA", "200 MCG CAP GEL DURA PO INAL X 60", ""),
        ];
        assert_eq!(
            ler_item("FORMOTEROL 12 MCG + BUDESONIDA 400 MCG (POR CAPSULA INALANTE)"),
            Leitura::Combinacao
        );
        // a associação da TUSS também não liga a item de uma substância só
        assert_eq!(
            quantos("FORMOTEROL 12 MCG (POR CAPSULA INALANTE)", &base, &[]),
            0
        );
        // inalador em frasco (sem cápsula no nome) não liga à cápsula inalante
        assert_eq!(
            quantos(
                "BUDESONIDA 200 MCG PO INALANTE OU AEROSSOL BUCAL (POR FRASCO C/ 100 DOSES)",
                &base,
                &[]
            ),
            0
        );
        assert_eq!(
            quantos("BUDESONIDA 200 MCG (POR CAPSULA INALANTE)", &base, &[]),
            1
        );
    }

    #[test]
    fn micofenolato_de_sodio_nao_liga_a_mofetila() {
        let base = vec![
            ap("MICOFENOLATO DE MOFETILA", "500 MG COM REV X 50", ""),
            ap("MICOFENOLATO DE SÓDIO", "180 MG COM REV X 120", ""),
        ];
        assert_eq!(
            quantos("MICOFENOLATO DE SODIO 180 MG (POR COMPRIMIDO)", &base, &[]),
            1
        );
        assert_eq!(
            quantos(
                "MICOFENOLATO DE MOFETILA 500 MG (POR COMPRIMIDO)",
                &base,
                &[]
            ),
            1
        );
        assert_eq!(
            quantos("MICOFENOLATO DE SODIO 500 MG (POR COMPRIMIDO)", &base, &[]),
            0
        );
    }
}
