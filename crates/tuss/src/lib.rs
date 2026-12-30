//! Correlação TUSS × SIGTAP.
//!
//! A tabela TUSS é baixada da ANS na máquina do usuário e nunca entra no repositório.
//! No repositório fica só o **mapa de pares** (`catalogo/tuss_sigtap.csv`): código TUSS,
//! código SIGTAP, grau de equivalência, origem e data. A correlação é apoio, nunca verdade.
//!
//! Os candidatos para revisão vêm de similaridade de texto (TF-IDF por palavra, sem acento)
//! entre o termo TUSS e o nome do procedimento SIGTAP vigente, restrita aos subgrupos que o
//! próprio mapa já usa para o grupo do código TUSS. Retroteste contra o mapa da ANS (2017):
//! acerta em 1º lugar cerca de 56% e entre os 3 primeiros cerca de 66%; por isso só a
//! revisão humana transforma uma sugestão em par do mapa.

pub mod assinatura;
pub mod consenso;
pub mod envio;
pub mod ligacoes;
pub mod medicamentos;
pub mod revisao;
pub mod votos;

use std::collections::{HashMap, HashSet};
use std::path::Path;

pub const CABECALHO: &str = "co_tuss;co_sigtap;grau;origem;data";

/// Um par do mapa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Par {
    pub tuss: String,
    pub sigtap: String,
    /// 1 a 5 (tabela de equivalência da ANS); `None` quando a fonte não informa.
    pub grau: Option<u8>,
    pub origem: String,
    pub data: String,
}

pub(crate) fn so_digitos(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit())
}

pub(crate) fn data_valida(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && s[..4].bytes().all(|c| c.is_ascii_digit())
        && s[5..7].bytes().all(|c| c.is_ascii_digit())
        && s[8..].bytes().all(|c| c.is_ascii_digit())
}

/// Lê e confere o mapa. Qualquer linha fora do padrão é erro com o número da linha.
pub fn ler_mapa(texto: &str) -> Result<Vec<Par>, String> {
    let mut linhas = texto.lines();
    match linhas.next() {
        Some(c) if c.trim_end_matches('\r') == CABECALHO => {}
        _ => {
            return Err(format!(
                "o mapa deve começar com o cabeçalho \"{CABECALHO}\"."
            ));
        }
    }
    let mut v = Vec::new();
    let mut vistos = HashSet::new();
    for (i, l) in linhas.enumerate() {
        let n = i + 2;
        let l = l.trim_end_matches('\r');
        if l.is_empty() {
            continue;
        }
        let c: Vec<&str> = l.split(';').collect();
        if c.len() != 5 {
            return Err(format!(
                "linha {n} do mapa: esperava 5 campos, achei {}.",
                c.len()
            ));
        }
        if !so_digitos(c[0], 8) {
            return Err(format!(
                "linha {n} do mapa: código TUSS deve ter 8 dígitos."
            ));
        }
        if !so_digitos(c[1], 10) {
            return Err(format!(
                "linha {n} do mapa: código SIGTAP deve ter 10 dígitos."
            ));
        }
        let grau = match c[2] {
            "" => None,
            g => match g.parse::<u8>() {
                Ok(x) if (1..=5).contains(&x) => Some(x),
                _ => {
                    return Err(format!(
                        "linha {n} do mapa: grau deve estar vazio ou entre 1 e 5."
                    ));
                }
            },
        };
        if c[3].is_empty() {
            return Err(format!("linha {n} do mapa: a origem do par é obrigatória."));
        }
        if !data_valida(c[4]) {
            return Err(format!("linha {n} do mapa: data deve ser AAAA-MM-DD."));
        }
        if !vistos.insert((c[0].to_string(), c[1].to_string())) {
            return Err(format!("linha {n} do mapa: par repetido."));
        }
        v.push(Par {
            tuss: c[0].into(),
            sigtap: c[1].into(),
            grau,
            origem: c[3].into(),
            data: c[4].into(),
        });
    }
    Ok(v)
}

impl Par {
    pub fn linha(&self) -> String {
        format!(
            "{};{};{};{};{}",
            self.tuss,
            self.sigtap,
            self.grau.map(|g| g.to_string()).unwrap_or_default(),
            self.origem,
            self.data
        )
    }
}

/// Termos da TUSS baixada: um por linha, `codigo;termo` (UTF-8, primeira linha é cabeçalho).
pub fn ler_termos(texto: &str) -> Result<Vec<(String, String)>, String> {
    let mut v = Vec::new();
    for (i, l) in texto.lines().enumerate().skip(1) {
        let l = l.trim_end_matches('\r');
        if l.is_empty() {
            continue;
        }
        let Some((c, t)) = l.split_once(';') else {
            return Err(format!(
                "linha {} dos termos: faltou o \";\" entre código e termo.",
                i + 1
            ));
        };
        let c = c.trim();
        let cod = if so_digitos(c, 8) {
            c.to_string()
        } else if c.len() < 8 && !c.is_empty() && c.bytes().all(|b| b.is_ascii_digit()) {
            format!("{c:0>8}")
        } else {
            return Err(format!("linha {} dos termos: código TUSS inválido.", i + 1));
        };
        v.push((cod, t.trim().to_string()));
    }
    Ok(v)
}

pub(crate) fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
        'ç' | 'Ç' => 'c',
        c => c.to_ascii_lowercase(),
    }
}

/// Palavras em minúsculas, sem acento, só letras e dígitos (conjunto, sem repetição).
pub fn palavras(s: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut atual = String::new();
    for c in s.chars().map(sem_acento) {
        if c.is_ascii_alphanumeric() {
            atual.push(c);
        } else if !atual.is_empty() {
            out.insert(std::mem::take(&mut atual));
        }
    }
    if !atual.is_empty() {
        out.insert(atual);
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
pub struct Candidato {
    pub sigtap: String,
    pub nome: String,
    pub pontuacao: f64,
}

/// Índice dos procedimentos SIGTAP vigentes.
pub struct Indice {
    itens: Vec<(String, String, HashMap<String, f64>, f64)>,
    idf: HashMap<String, f64>,
}

impl Indice {
    pub fn novo(procs: &[(String, String)]) -> Self {
        let docs: Vec<HashSet<String>> = procs.iter().map(|p| palavras(&p.1)).collect();
        let mut df: HashMap<&str, usize> = HashMap::new();
        for d in &docs {
            for t in d {
                *df.entry(t).or_default() += 1;
            }
        }
        let n = docs.len() as f64;
        let idf: HashMap<String, f64> = df
            .iter()
            .map(|(t, c)| ((*t).to_string(), ((n + 1.0) / (*c as f64 + 1.0)).ln() + 1.0))
            .collect();
        let itens = procs
            .iter()
            .zip(&docs)
            .map(|((c, nome), d)| {
                let v: HashMap<String, f64> = d.iter().map(|t| (t.clone(), idf[t])).collect();
                let norma = v.values().map(|x| x * x).sum::<f64>().sqrt();
                (c.clone(), nome.clone(), v, norma)
            })
            .collect();
        Self { itens, idf }
    }

    /// Nome vigente de um código SIGTAP.
    pub fn nome(&self, sigtap: &str) -> Option<&str> {
        self.itens
            .iter()
            .find(|i| i.0 == sigtap)
            .map(|i| i.1.as_str())
    }

    /// Até `k` candidatos para o termo; com `subgrupos`, só procedimentos desses 4 dígitos iniciais.
    pub fn candidatos(
        &self,
        termo: &str,
        subgrupos: Option<&HashSet<String>>,
        k: usize,
    ) -> Vec<Candidato> {
        let q: HashMap<String, f64> = palavras(termo)
            .into_iter()
            .map(|t| {
                let p = self.idf.get(&t).copied().unwrap_or(1.0);
                (t, p)
            })
            .collect();
        let qn = q.values().map(|x| x * x).sum::<f64>().sqrt();
        if qn == 0.0 {
            return Vec::new();
        }
        let mut out: Vec<Candidato> = Vec::new();
        for (cod, nome, v, norma) in &self.itens {
            if let Some(s) = subgrupos
                && !s.contains(&cod[..4.min(cod.len())])
            {
                continue;
            }
            let dot: f64 = q.iter().filter_map(|(t, p)| v.get(t).map(|x| p * x)).sum();
            if dot > 0.0 && *norma > 0.0 {
                out.push(Candidato {
                    sigtap: cod.clone(),
                    nome: nome.clone(),
                    pontuacao: dot / (qn * norma),
                });
            }
        }
        out.sort_by(|a, b| {
            b.pontuacao
                .total_cmp(&a.pontuacao)
                .then_with(|| a.sigtap.cmp(&b.sigtap))
        });
        out.truncate(k);
        out
    }
}

/// Subgrupos SIGTAP (4 dígitos) mais usados pelo mapa para o grupo (3 primeiros dígitos) de um código TUSS.
pub fn subgrupos_do_grupo(mapa: &[Par], tuss: &str, max: usize) -> Option<HashSet<String>> {
    let grupo = tuss.get(..3)?;
    let mut cont: HashMap<&str, usize> = HashMap::new();
    for p in mapa.iter().filter(|p| p.tuss.starts_with(grupo)) {
        *cont.entry(&p.sigtap[..4]).or_default() += 1;
    }
    if cont.is_empty() {
        return None;
    }
    let mut v: Vec<(&str, usize)> = cont.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    Some(v.into_iter().take(max).map(|x| x.0.to_string()).collect())
}

fn abrir_banco(banco: &Path) -> Result<rusqlite::Connection, String> {
    rusqlite::Connection::open_with_flags(banco, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| {
            format!(
                "não consegui abrir {}: {e}. Confira o caminho do banco do SIGTAP.",
                banco.display()
            )
        })
}

/// O banco já tem a tabela de procedimentos e a de vigências? `false` = SIGTAP ainda não carregado.
pub fn tem_procedimentos(banco: &Path) -> Result<bool, String> {
    let c = abrir_banco(banco)?;
    let n: i64 = c
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('tb_procedimento','tb_procedimento__vig')",
            [],
            |r| r.get(0),
        )
        .map_err(|e| format!("não consegui ler o esquema do banco do SIGTAP ({e})."))?;
    Ok(n == 2)
}

/// Nome do procedimento na competência mais recente carregada; `None` se o código não está vigente.
pub fn nome_do_procedimento(banco: &Path, codigo: &str) -> Result<Option<String>, String> {
    let c = abrir_banco(banco)?;
    let r = c.query_row(
        "SELECT c.no_procedimento
         FROM tb_procedimento c JOIN tb_procedimento__vig v ON v.sa_id = c.sa_id
         WHERE c.co_procedimento = ?1
           AND v.vig_fim = (SELECT MAX(vig_fim) FROM tb_procedimento__vig) LIMIT 1",
        [codigo],
        |l| l.get::<_, String>(0),
    );
    match r {
        Ok(n) => Ok(Some(n)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(format!(
            "não consegui ler o procedimento no banco do SIGTAP ({e})."
        )),
    }
}

/// Procedimentos vigentes (código, nome) na competência mais recente carregada do banco do SIGTAP.
/// A vigência fica em `tb_procedimento__vig` (`vig_ini`..`vig_fim`, em sequência de competências); a
/// mais recente é a de maior `vig_fim`. Somente leitura. Um código aparece uma vez.
pub fn procedimentos_vigentes(banco: &Path) -> Result<Vec<(String, String)>, String> {
    use rusqlite::types::Value;
    let c = abrir_banco(banco)?;
    let mut st = c
        .prepare(
            "SELECT c.co_procedimento, c.no_procedimento
             FROM tb_procedimento c JOIN tb_procedimento__vig v ON v.sa_id = c.sa_id
             WHERE v.vig_fim = (SELECT MAX(vig_fim) FROM tb_procedimento__vig)
             ORDER BY c.co_procedimento",
        )
        .map_err(|e| format!("o banco do SIGTAP não tem as tabelas de procedimentos e vigências ({e}). Carregue o SIGTAP primeiro."))?;
    let texto = |v: Value| match v {
        Value::Text(t) => t,
        Value::Integer(n) => n.to_string(),
        _ => String::new(),
    };
    let mut r = st.query([]).map_err(|e| e.to_string())?;
    let mut v: Vec<(String, String)> = Vec::new();
    while let Some(l) = r.next().map_err(|e| e.to_string())? {
        let cod = texto(l.get(0).map_err(|e| e.to_string())?);
        let nome = texto(l.get(1).map_err(|e| e.to_string())?);
        if cod.len() == 10 && v.last().is_none_or(|u| u.0 != cod) {
            v.push((cod, nome));
        }
    }
    Ok(v)
}

/// Um termo da TUSS 22 (procedimentos e eventos em saúde) lido da planilha oficial da ANS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermoTuss {
    pub codigo: String,
    pub termo: String,
    /// Data de fim de vigência (AAAA-MM-DD); `None` = vigente.
    pub fim_vigencia: Option<String>,
}

/// Limite de bytes descompridos por parte do XLSX (proteção contra arquivo malicioso).
const LIMITE_PARTE: u64 = 256 * 1024 * 1024;

fn serial_para_data(n: i64) -> String {
    // Excel: dia 0 = 1899-12-30
    let z = n - 25_569 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

fn ler_parte<R: std::io::Read + std::io::Seek>(
    z: &mut zip::ZipArchive<R>,
    nome: &str,
) -> Result<Option<String>, String> {
    use std::io::Read;
    let Ok(f) = z.by_name(nome) else {
        return Ok(None);
    };
    let mut s = String::new();
    f.take(LIMITE_PARTE)
        .read_to_string(&mut s)
        .map_err(|e| format!("não consegui ler {nome} da planilha: {e}"))?;
    Ok(Some(s))
}

fn coluna_de(ref_celula: &str) -> &str {
    let fim = ref_celula
        .find(|c: char| c.is_ascii_digit())
        .unwrap_or(ref_celula.len());
    &ref_celula[..fim]
}

/// Linhas de dados (depois do cabeçalho) da aba de um XLSX cuja coluna A do cabeçalho é
/// `cabecalho`. Cada linha é coluna → texto; datas ficam como número serial do Excel.
pub(crate) fn linhas_da_aba(
    caminho: &Path,
    cabecalho: &str,
    rotulo: &str,
) -> Result<Vec<HashMap<String, String>>, String> {
    let arq = std::fs::File::open(caminho).map_err(|e| {
        format!(
            "não consegui abrir {}: {e}. Confira o caminho da planilha {rotulo}.",
            caminho.display()
        )
    })?;
    let mut z = zip::ZipArchive::new(arq).map_err(|e| {
        format!(
            "{} não é um XLSX válido ({e}). Baixe de novo a planilha {rotulo} da ANS.",
            caminho.display()
        )
    })?;
    let mut compartilhadas: Vec<String> = Vec::new();
    if let Some(x) = ler_parte(&mut z, "xl/sharedStrings.xml")? {
        let doc =
            roxmltree::Document::parse(&x).map_err(|e| format!("sharedStrings inválido: {e}"))?;
        for si in doc.descendants().filter(|n| n.has_tag_name("si")) {
            compartilhadas.push(
                si.descendants()
                    .filter(|n| n.has_tag_name("t"))
                    .map(|n| n.text().unwrap_or(""))
                    .collect(),
            );
        }
    }
    let nomes: Vec<String> = z
        .file_names()
        .filter_map(|n| n.ok().map(|c| c.into_owned()))
        .filter(|n| n.starts_with("xl/worksheets/sheet") && n.ends_with(".xml"))
        .collect();
    for nome in nomes {
        let Some(x) = ler_parte(&mut z, &nome)? else {
            continue;
        };
        let doc = roxmltree::Document::parse(&x).map_err(|e| format!("{nome} inválido: {e}"))?;
        let mut achou_cabecalho = false;
        let mut out = Vec::new();
        for linha in doc.descendants().filter(|n| n.has_tag_name("row")) {
            let mut cel: HashMap<String, String> = HashMap::new();
            for c in linha.children().filter(|n| n.has_tag_name("c")) {
                let col = coluna_de(c.attribute("r").unwrap_or(""));
                let v = c
                    .children()
                    .find(|n| n.has_tag_name("v"))
                    .and_then(|n| n.text())
                    .unwrap_or("");
                let val = if c.attribute("t") == Some("s") {
                    v.parse::<usize>()
                        .ok()
                        .and_then(|i| compartilhadas.get(i).cloned())
                        .unwrap_or_default()
                } else if c.attribute("t") == Some("inlineStr") {
                    c.descendants()
                        .filter(|n| n.has_tag_name("t"))
                        .map(|n| n.text().unwrap_or(""))
                        .collect()
                } else {
                    v.to_string()
                };
                cel.insert(col.to_string(), val);
            }
            if !achou_cabecalho {
                achou_cabecalho = cel
                    .get("A")
                    .is_some_and(|a| a.trim().eq_ignore_ascii_case(cabecalho));
                continue;
            }
            out.push(cel);
        }
        if achou_cabecalho {
            return Ok(out);
        }
    }
    Err(format!(
        "não achei, na planilha, a aba da {rotulo} (cabeçalho \"{cabecalho}\"). Confira se é o arquivo certo da ANS."
    ))
}

/// Lê a planilha oficial da TUSS 22 (xlsx baixado da ANS): acha a aba cujo cabeçalho começa em
/// "Código do Termo" e devolve os termos. Colunas: A código, B termo, D início, E fim de vigência
/// (datas como número serial do Excel).
pub fn ler_tuss22_xlsx(caminho: &Path) -> Result<Vec<TermoTuss>, String> {
    let linhas = linhas_da_aba(caminho, "Código do Termo", "TUSS 22")?;
    let mut out = Vec::new();
    for cel in linhas {
        let a = cel.get("A").map(|s| s.trim()).unwrap_or("");
        if !so_digitos(a, 8) {
            continue;
        }
        let fim = cel
            .get("E")
            .and_then(|s| s.trim().parse::<f64>().ok())
            .map(|n| serial_para_data(n as i64));
        out.push(TermoTuss {
            codigo: a.to_string(),
            termo: cel
                .get("B")
                .map(|s| s.trim().replace(';', ","))
                .unwrap_or_default(),
            fim_vigencia: fim,
        });
    }
    Ok(out)
}

/// Texto `codigo;termo` dos termos vigentes, no formato que `ler_termos` e `tuss-candidatos` aceitam.
pub fn termos_vigentes_csv(t: &[TermoTuss]) -> String {
    let mut s = String::from("codigo;termo\n");
    for x in t.iter().filter(|x| x.fim_vigencia.is_none()) {
        s.push_str(&format!("{};{}\n", x.codigo, x.termo));
    }
    s
}

/// Termos sem par no mapa (qualquer vigência do par conta como mapeado).
pub fn sem_par<'a>(termos: &'a [TermoTuss], mapa: &[Par]) -> Vec<&'a TermoTuss> {
    let ja: HashSet<&str> = mapa.iter().map(|p| p.tuss.as_str()).collect();
    termos
        .iter()
        .filter(|t| t.fim_vigencia.is_none() && !ja.contains(t.codigo.as_str()))
        .collect()
}

/// Resumo do mapa: (pares, tuss distintos, sigtap distintos, pares sem grau).
pub fn resumo(mapa: &[Par]) -> (usize, usize, usize, usize) {
    let t: HashSet<&str> = mapa.iter().map(|p| p.tuss.as_str()).collect();
    let s: HashSet<&str> = mapa.iter().map(|p| p.sigtap.as_str()).collect();
    (
        mapa.len(),
        t.len(),
        s.len(),
        mapa.iter().filter(|p| p.grau.is_none()).count(),
    )
}

/// Data de hoje (UTC) como AAAA-MM-DD, sem dependência extra.
pub fn hoje() -> String {
    let dias = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / 86_400)
        .unwrap_or(0) as i64;
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod testes {
    #[test]
    fn vigentes_vem_de_tb_procedimento_vig_na_competencia_mais_recente() {
        let d = std::env::temp_dir().join(format!("sa_tuss_vig_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("sigtap.db");
        let _ = std::fs::remove_file(&f);
        {
            let c = rusqlite::Connection::open(&f).unwrap();
            c.execute_batch(
                "CREATE TABLE tb_procedimento(sa_id INTEGER, co_procedimento TEXT, no_procedimento TEXT);
                 CREATE TABLE tb_procedimento__vig(sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);
                 INSERT INTO tb_procedimento VALUES (1,'0301010072','CONSULTA'),(2,'0301010080','ANTIGO'),(3,'0301010099','CONSULTA B');
                 INSERT INTO tb_procedimento__vig VALUES (1,1,10),(2,1,5),(3,7,10);",
            )
            .unwrap();
        }
        assert!(super::tem_procedimentos(&f).unwrap());
        let v = super::procedimentos_vigentes(&f).unwrap();
        let cods: Vec<&str> = v.iter().map(|x| x.0.as_str()).collect();
        assert_eq!(cods, ["0301010072", "0301010099"]);
        let vazio = d.join("vazio.db");
        let _ = std::fs::remove_file(&vazio);
        rusqlite::Connection::open(&vazio).unwrap();
        assert!(!super::tem_procedimentos(&vazio).unwrap());
        assert!(super::procedimentos_vigentes(&vazio).is_err());
        let _ = std::fs::remove_file(&f);
        let _ = std::fs::remove_file(&vazio);
        let _ = std::fs::remove_dir(&d);
    }

    use super::*;

    const MAPA: &str = "co_tuss;co_sigtap;grau;origem;data\n10101012;0301010013;3;ans-2017;2017-04-01\n10101012;0301010056;;ans-2017;2017-04-01\n";

    #[test]
    fn le_mapa_e_resume() {
        let m = ler_mapa(MAPA).unwrap();
        assert_eq!(resumo(&m), (2, 1, 2, 1));
        assert_eq!(m[0].linha(), "10101012;0301010013;3;ans-2017;2017-04-01");
    }

    #[test]
    fn recusa_mapa_ruim() {
        for ruim in [
            "x\n",
            "co_tuss;co_sigtap;grau;origem;data\n1010101;0301010013;3;a;2017-04-01\n",
            "co_tuss;co_sigtap;grau;origem;data\n10101012;301010013;3;a;2017-04-01\n",
            "co_tuss;co_sigtap;grau;origem;data\n10101012;0301010013;7;a;2017-04-01\n",
            "co_tuss;co_sigtap;grau;origem;data\n10101012;0301010013;3;;2017-04-01\n",
            "co_tuss;co_sigtap;grau;origem;data\n10101012;0301010013;3;a;01/04/2017\n",
            "co_tuss;co_sigtap;grau;origem;data\n10101012;0301010013;3;a;2017-04-01\n10101012;0301010013;3;a;2017-04-01\n",
        ] {
            assert!(ler_mapa(ruim).is_err(), "{ruim}");
        }
    }

    #[test]
    fn candidatos_por_texto_e_grupo() {
        let procs = vec![
            (
                "0301010013".to_string(),
                "CONSULTA AO PACIENTE CURADO DE TUBERCULOSE".to_string(),
            ),
            (
                "0301010056".to_string(),
                "CONSULTA MEDICA EM SAUDE DO TRABALHADOR".to_string(),
            ),
            ("0407010017".to_string(), "COLECTOMIA PARCIAL".to_string()),
        ];
        let ix = Indice::novo(&procs);
        let c = ix.candidatos("Consulta médica em saúde do trabalhador", None, 3);
        assert_eq!(c[0].sigtap, "0301010056");
        let so: HashSet<String> = ["0407".to_string()].into();
        assert!(ix.candidatos("consulta", Some(&so), 3).is_empty());
        assert!(ix.candidatos("   ", None, 3).is_empty());
    }

    #[test]
    fn termos_e_data() {
        let t = ler_termos("codigo;termo\n10101012;Consulta; em consultório\n1;x\n").unwrap();
        assert_eq!(t[0], ("10101012".into(), "Consulta; em consultório".into()));
        assert_eq!(t[1].0, "00000001");
        assert!(ler_termos("c;t\nabc;x\n").is_err());
        assert!(data_valida(&hoje()));
    }

    #[test]
    fn subgrupos_aprendidos() {
        let m = ler_mapa(MAPA).unwrap();
        let s = subgrupos_do_grupo(&m, "10199999", 6).unwrap();
        assert!(s.contains("0301"));
        assert!(subgrupos_do_grupo(&m, "99999999", 6).is_none());
    }

    #[test]
    fn serial_excel_vira_data() {
        assert_eq!(serial_para_data(39857), "2009-02-13");
        assert_eq!(serial_para_data(46446), "2027-02-28");
    }

    #[test]
    fn le_xlsx_da_tuss22() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("sa_tuss_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let arq = dir.join("t22.xlsx");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&arq).unwrap());
        let o = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        z.start_file("xl/sharedStrings.xml", o).unwrap();
        z.write_all("<sst><si><t>Código do Termo</t></si><si><t>Termo</t></si><si><t>Consulta; em consultório</t></si><si><t>Outro termo</t></si></sst>".as_bytes()).unwrap();
        z.start_file("xl/worksheets/sheet1.xml", o).unwrap();
        z.write_all(b"<worksheet><sheetData><row r=\"1\"><c r=\"A1\" t=\"s\"><v>1</v></c></row></sheetData></worksheet>").unwrap();
        z.start_file("xl/worksheets/sheet2.xml", o).unwrap();
        z.write_all(concat!(
            "<worksheet><sheetData>",
            "<row r=\"8\"><c r=\"A8\" t=\"s\"><v>0</v></c><c r=\"B8\" t=\"s\"><v>1</v></c></row>",
            "<row r=\"9\"><c r=\"A9\"><v>10101012</v></c><c r=\"B9\" t=\"s\"><v>2</v></c><c r=\"D9\"><v>39857</v></c></row>",
            "<row r=\"10\"><c r=\"A10\"><v>10101020</v></c><c r=\"B10\" t=\"s\"><v>3</v></c><c r=\"E10\"><v>46446</v></c></row>",
            "<row r=\"11\"><c r=\"A11\"><v>999</v></c></row>",
            "</sheetData></worksheet>").as_bytes()).unwrap();
        z.finish().unwrap();
        let t = ler_tuss22_xlsx(&arq).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].termo, "Consulta, em consultório");
        assert_eq!(t[1].fim_vigencia.as_deref(), Some("2027-02-28"));
        let csv = termos_vigentes_csv(&t);
        assert_eq!(csv, "codigo;termo\n10101012;Consulta, em consultório\n");
        assert_eq!(ler_termos(&csv).unwrap().len(), 1);
        let mapa = ler_mapa(MAPA).unwrap();
        assert!(sem_par(&t, &mapa).is_empty());
        assert!(ler_tuss22_xlsx(&dir.join("nao_existe.xlsx")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mapa_do_repositorio_confere() {
        let caminho =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../catalogo/tuss_sigtap.csv");
        let m = ler_mapa(&std::fs::read_to_string(caminho).unwrap()).unwrap();
        let (pares, tuss, _, _) = resumo(&m);
        assert_eq!((pares, tuss), (5799, 3971));
        // Pares por semelhança não são oficiais e levam a origem da busca que os criou.
        let v1: Vec<_> = m.iter().filter(|p| p.origem == "similaridade-v1").collect();
        assert_eq!(v1.len(), 394);
        assert!(
            v1.iter()
                .all(|p| p.grau.is_none() && p.data == "2026-12-23")
        );
        // v1: nenhum código TUSS recebe par por semelhança se a ANS já mapeou o código.
        let ans: std::collections::HashSet<_> = m
            .iter()
            .filter(|p| p.origem.starts_with("ans-"))
            .map(|p| &p.tuss)
            .collect();
        assert!(v1.iter().all(|p| !ans.contains(&p.tuss)));
        // v2 (busca nos dois sentidos): traz o tipo de proximidade na escala da ANS (1 a 4).
        let v2: Vec<_> = m.iter().filter(|p| p.origem == "similaridade-v2").collect();
        assert_eq!(v2.len(), 83);
        assert!(
            v2.iter()
                .all(|p| matches!(p.grau, Some(1..=4)) && p.data == "2026-12-29")
        );
        // v3 (leitura dos SIGTAP restantes): tipo 1 a 4; "parecido" (material x procedimento) sem tipo.
        let v3: Vec<_> = m.iter().filter(|p| p.origem == "similaridade-v3").collect();
        assert_eq!(v3.len(), 389);
        assert!(v3.iter().all(|p| matches!(p.grau, Some(1..=4))));
        let parecidos: Vec<_> = m
            .iter()
            .filter(|p| p.origem == "similaridade-parecido-v1")
            .collect();
        assert_eq!(parecidos.len(), 57);
        let v5 = m
            .iter()
            .filter(|p| p.origem == "similaridade-v5-descricao")
            .count();
        assert_eq!(v5, 367);
        let v6: Vec<_> = m
            .iter()
            .filter(|p| p.origem == "similaridade-v6-cirurgias")
            .collect();
        assert_eq!(v6.len(), 45);
        assert!(v6.iter().all(|p| matches!(p.grau, Some(1..=4))));
        // v7 (um para vários, vários para um): TUSS que já tinham par ganham os que faltavam.
        let v7: Vec<_> = m
            .iter()
            .filter(|p| p.origem == "similaridade-v7-multiplas")
            .collect();
        assert_eq!(v7.len(), 10);
        assert!(v7.iter().all(|p| matches!(p.grau, Some(1..=4))));
        assert!(parecidos.iter().all(|p| p.grau.is_none()));
        // v4 (leitura de nome e descrição do SIGTAP contra o termo da TUSS): tipo 1 a 4.
        let v4: Vec<_> = m
            .iter()
            .filter(|p| p.origem == "similaridade-v4-descricao")
            .collect();
        assert_eq!(v4.len(), 184);
        assert!(v4.iter().all(|p| matches!(p.grau, Some(1..=4))));
        // Todo par por semelhança continua marcado como não confirmado.
        assert!(
            m.iter()
                .filter(|p| p.origem.starts_with("similaridade-"))
                .all(|p| crate::ligacoes::Confianca::de_origem(&p.origem)
                    == crate::ligacoes::Confianca::NaoConfirmado)
        );
    }
}
