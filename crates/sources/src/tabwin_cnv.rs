//! Leitor de tabelas de conversão `.CNV` do TabWin, pelo leiaute oficial do DATASUS
//! (`siab.datasus.gov.br/DATASUS/tabwin/defcnv.htm`, registrado em `docs/fontes/tabwin.md`).
//!
//! Diferente de [`crate::cnes::ler_cnv`] (que só devolve código → descrição), este leitor guarda a
//! estrutura inteira: categorias, subtotais, faixas de código e a regra "a última ocorrência de um
//! código vence". O texto já deve vir decodificado.

use std::collections::BTreeMap;

/// Modo declarado na primeira linha (3º campo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoCnv {
    /// Sem terceiro campo: código curto (≤ 4 caracteres) ou literal conforme o tamanho.
    Normal,
    /// `L`: códigos tratados como literais.
    Literal,
    /// `F` / "Faixas": a lista de códigos traz o limite superior de cada faixa (decimal com ponto).
    Faixas,
}

/// Uma linha de categoria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinhaCnv {
    /// Colunas 1–3: número da categoria que recebe o subtotal desta linha, se houver.
    pub subtotal_de: Option<u32>,
    /// Colunas 4–7: sequencial da categoria.
    pub categoria: u32,
    /// Colunas 10–59.
    pub descricao: String,
    /// Colunas 61 em diante, exatamente como escrito (sem o comentário após `;`).
    pub codigos: String,
}

/// Tabela `.CNV` lida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cnv {
    pub categorias: u32,
    pub tamanho_codigo: usize,
    pub modo: ModoCnv,
    /// Primeira linha começava com `N` (leiaute novo: 4 posições de subtotal, 100 de descrição).
    pub formato_n: bool,
    pub linhas: Vec<LinhaCnv>,
}

/// Erro de leitura, com a linha (base 1) e o que fazer.
#[derive(Debug, PartialEq, Eq)]
pub struct ErroCnv {
    pub linha: usize,
    pub mensagem: String,
}

fn tira_comentario(l: &str) -> &str {
    l.split(';').next().unwrap_or("")
}

fn fatia(l: &str, ini: usize, fim: Option<usize>) -> String {
    // colunas em caracteres, base 1; `fim` inclusivo
    l.chars()
        .skip(ini - 1)
        .take(fim.map_or(usize::MAX, |f| f + 1 - ini))
        .collect()
}

/// Lê o texto de um `.CNV`.
///
/// Além do leiaute do `defcnv.htm`, aceita variações **medidas nos arquivos reais** do DATASUS
/// (TAB_CNES, TAB_SIA, TAB_SIH, 15/12/2026):
/// - `0x1A` (Ctrl-Z do DOS) encerra o arquivo;
/// - formato `N` (`HISTORIA.TXT` do TabWin 3.7a): primeira linha começa com `N`; subtotal e
///   sequencial nas colunas 1–11, descrição nas colunas 12–111 e códigos da coluna 112 em diante;
/// - terceiro campo do cabeçalho que não é `L`/`F`: ignorado (há arquivos com rótulo ali);
/// - linha sem sequencial, só com códigos (TAB ou espaços na frente): continua a categoria anterior.
pub fn ler(texto: &str) -> Result<Cnv, ErroCnv> {
    let texto = texto.split('\u{1a}').next().unwrap_or("");
    let mut cab: Option<(u32, usize, ModoCnv)> = None;
    let mut formato_n = false;
    let mut linhas: Vec<LinhaCnv> = Vec::new();
    for (i, bruta) in texto.lines().enumerate() {
        let n = i + 1;
        let l = bruta.trim_end_matches(['\r', '\n']);
        // linha de comentário ou vazia
        if tira_comentario(l).trim().is_empty() {
            continue;
        }
        let err = |m: &str| ErroCnv {
            linha: n,
            mensagem: m.to_string(),
        };
        if cab.is_none() {
            let mut partes: Vec<&str> = tira_comentario(l).split_whitespace().collect();
            if partes.first().is_some_and(|p| p.eq_ignore_ascii_case("N")) {
                formato_n = true;
                partes.remove(0);
            }
            if partes.len() < 2 {
                return Err(err(
                    "a primeira linha útil deve ter o nº de categorias e o tamanho do código (ex.: \"5 4\")",
                ));
            }
            let c: u32 = partes[0]
                .parse()
                .map_err(|_| err("nº de categorias inválido na primeira linha"))?;
            let t: usize = partes[1]
                .parse()
                .map_err(|_| err("tamanho do código inválido na primeira linha"))?;
            let modo = match partes.get(2).map(|s| s.to_ascii_uppercase()) {
                Some(m) if m == "L" => ModoCnv::Literal,
                Some(m) if m == "F" || m == "FAIXAS" => ModoCnv::Faixas,
                _ => ModoCnv::Normal,
            };
            cab = Some((c, t, modo));
            continue;
        }
        let sem = tira_comentario(l);
        let (sub, seq, desc, cods) = if formato_n {
            (
                fatia(sem, 1, Some(4)),
                fatia(sem, 5, Some(9)),
                fatia(sem, 12, Some(111)),
                fatia(sem, 112, None),
            )
        } else {
            (
                fatia(sem, 1, Some(3)),
                fatia(sem, 4, Some(7)),
                fatia(sem, 10, Some(59)),
                fatia(sem, 61, None),
            )
        };
        let (sub, seq) = if formato_n {
            // Nos arquivos reais o subtotal às vezes invade a coluna 5; lê os números do prefixo.
            let prefixo = fatia(sem, 1, Some(11));
            let nums: Vec<&str> = prefixo.split_whitespace().collect();
            match nums.as_slice() {
                [s] => (String::new(), (*s).to_string()),
                [a, b] => ((*a).to_string(), (*b).to_string()),
                _ => (sub, seq),
            }
        } else {
            (sub, seq)
        };
        let inicio = sem.chars().take_while(|c| *c == ' ').count();
        let continuacao = sem.starts_with('\t')
            || seq.trim().is_empty()
            || inicio >= if formato_n { 9 } else { 8 };
        if continuacao {
            // Continuação de categoria: só há códigos.
            let Some(ultima) = linhas.last() else {
                return Err(err(
                    "linha sem sequencial da categoria antes de qualquer categoria",
                ));
            };
            let extra = sem.trim();
            linhas.push(LinhaCnv {
                subtotal_de: ultima.subtotal_de,
                categoria: ultima.categoria,
                descricao: ultima.descricao.clone(),
                codigos: extra.to_string(),
            });
            continue;
        }
        let categoria: u32 = seq.trim().parse().map_err(|_| {
            err("sequencial da categoria ausente ou inválido (colunas 4 a 7; no formato N, colunas 5 a 9)")
        })?;
        let subtotal_de = match sub.trim() {
            "" => None,
            s => Some(
                s.parse()
                    .map_err(|_| err("indicador de subtotal inválido"))?,
            ),
        };
        linhas.push(LinhaCnv {
            subtotal_de,
            categoria,
            descricao: desc.trim().to_string(),
            codigos: cods.trim().to_string(),
        });
    }
    let (categorias, tamanho_codigo, modo) = cab.ok_or(ErroCnv {
        linha: 0,
        mensagem: "arquivo sem a linha de cabeçalho (nº de categorias e tamanho do código)".into(),
    })?;
    Ok(Cnv {
        categorias,
        tamanho_codigo,
        modo,
        formato_n,
        linhas,
    })
}

fn poe(m: &mut BTreeMap<String, u32>, k: String, cat: u32, primeira_vence: bool) {
    if primeira_vence {
        m.entry(k).or_insert(cat);
    } else {
        m.insert(k, cat);
    }
}

/// Faixa de código com 1ª posição alfabética e o resto numérico (CID: `A00-B99`), expandida letra
/// a letra: na letra inicial vale do número inicial até o máximo; nas do meio, tudo; na final, do
/// zero ao número final. Só para o mesmo tamanho (até 4 caracteres, regra do defcnv.htm).
fn faixa_alfa(a: &str, b: &str) -> Option<Vec<String>> {
    let (ca, cb) = (a.chars().next()?, b.chars().next()?);
    let (ra, rb) = (&a[ca.len_utf8()..], &b[cb.len_utf8()..]);
    let digitos = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    if !(ca.is_ascii_alphabetic() && cb.is_ascii_alphabetic())
        || a.len() != b.len()
        || a.len() > 4
        || !digitos(ra)
        || !digitos(rb)
    {
        return None;
    }
    let (ca, cb) = (ca.to_ascii_uppercase(), cb.to_ascii_uppercase());
    if cb < ca {
        return None;
    }
    let n = ra.len();
    let max = 10u32.pow(n as u32) - 1;
    let (na, nb) = (ra.parse::<u32>().ok()?, rb.parse::<u32>().ok()?);
    let mut out = Vec::new();
    for letra in ca..=cb {
        let de = if letra == ca { na } else { 0 };
        let ate = if letra == cb { nb } else { max };
        for v in de..=ate {
            out.push(format!("{letra}{v:0n$}"));
        }
    }
    Some(out)
}

impl Cnv {
    /// Descrição de cada categoria (a primeira linha que a descreve).
    pub fn descricoes(&self) -> BTreeMap<u32, String> {
        let mut m = BTreeMap::new();
        for l in &self.linhas {
            m.entry(l.categoria).or_insert_with(|| l.descricao.clone());
        }
        m
    }

    /// Código → categoria, expandindo faixas (`001-139`) com zeros à esquerda até o tamanho do
    /// código; a **última** ocorrência vence. Em modo `Faixas` devolve vazio (use [`Cnv::faixas`]).
    pub fn mapa_codigos(&self) -> BTreeMap<String, u32> {
        let mut m = BTreeMap::new();
        if self.modo == ModoCnv::Faixas {
            return m;
        }
        let t = self.tamanho_codigo;
        // Manual do TabWin (pág. 90–91): códigos curtos (até 4 caracteres): a última ocorrência
        // vence; códigos longos (mais de 4) ou literais (`L`): vale a primeira referência.
        let primeira_vence = t > 4 || self.modo == ModoCnv::Literal;
        for l in &self.linhas {
            for item in l
                .codigos
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let numerico = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
                match item.split_once('-') {
                    Some((a, b)) if numerico(a) && numerico(b) => {
                        let (Ok(ia), Ok(ib)) = (a.parse::<u64>(), b.parse::<u64>()) else {
                            continue;
                        };
                        // limite de segurança contra faixas absurdas em arquivo não confiável
                        if ib < ia || ib - ia > 1_000_000 {
                            continue;
                        }
                        for v in ia..=ib {
                            poe(&mut m, format!("{v:0t$}"), l.categoria, primeira_vence);
                        }
                    }
                    Some((a, b)) if faixa_alfa(a, b).is_some() => {
                        for k in faixa_alfa(a, b).unwrap_or_default() {
                            poe(&mut m, k, l.categoria, primeira_vence);
                        }
                    }
                    _ => poe(&mut m, item.to_string(), l.categoria, primeira_vence),
                }
            }
        }
        m
    }

    /// Em modo `Faixas`: (limite superior, categoria) na ordem do arquivo.
    pub fn faixas(&self) -> Vec<(f64, u32)> {
        if self.modo != ModoCnv::Faixas {
            return Vec::new();
        }
        self.linhas
            .iter()
            .filter_map(|l| {
                l.codigos
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .map(|v| (v, l.categoria))
            })
            .collect()
    }

    /// Categoria que recebe o subtotal de cada categoria (só onde a coluna 1–3 foi preenchida).
    pub fn subtotais(&self) -> BTreeMap<u32, u32> {
        self.linhas
            .iter()
            .filter_map(|l| l.subtotal_de.map(|p| (l.categoria, p)))
            .collect()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn faixa_alfanumerica_de_cid_expande_por_letra() {
        let t = format!(
            "2 3\n{:>3}{:>4}  {:<50} A00-B99\n{:>3}{:>4}  {:<50} C00-C97,D00\n",
            "", 1, "Infecciosas", "", 2, "Neoplasias"
        );
        let m = ler(&t).unwrap().mapa_codigos();
        assert_eq!(m["A00"], 1);
        assert_eq!(m["A99"], 1);
        assert_eq!(m["B50"], 1);
        assert_eq!(m["B99"], 1);
        assert_eq!(m["C97"], 2);
        assert_eq!(m["D00"], 2);
        assert!(!m.contains_key("C98") && !m.contains_key("A100"));
    }

    /// Monta uma linha no leiaute oficial (subtotal 1–3, seq 4–7, descrição 10–59, códigos 61+).
    fn l(sub: &str, seq: u32, desc: &str, cods: &str) -> String {
        format!("{sub:>3}{seq:>4}  {desc:<50} {cods}")
    }

    #[test]
    fn meses_ultima_ocorrencia_vence() {
        // Exemplo MESES.CNV do defcnv.htm
        let t = format!(
            "13 2\n; Tabela de conversão para os meses do ano\n{}\n{}\n{}\n",
            l("", 13, "Ignorado", "00-99 ; ignorados"),
            l("", 1, "Janeiro", "01"),
            l("", 2, "Fevereiro", "02")
        );
        let c = ler(&t).unwrap();
        assert_eq!((c.categorias, c.tamanho_codigo), (13, 2));
        let m = c.mapa_codigos();
        assert_eq!(m["01"], 1);
        assert_eq!(m["02"], 2);
        assert_eq!(m["00"], 13);
        assert_eq!(m["99"], 13);
        assert_eq!(m.len(), 100);
    }

    #[test]
    fn capitulos_com_faixa_e_zeros() {
        let t = format!(
            "2 3\n{}\n{}\n",
            l("", 1, "I. Doenças infecciosas e parasitárias", "001-139"),
            l("", 2, "II. Neoplasmas", "140-239")
        );
        let c = ler(&t).unwrap();
        let m = c.mapa_codigos();
        assert_eq!(m["001"], 1);
        assert_eq!(m["139"], 1);
        assert_eq!(m["140"], 2);
        assert_eq!(c.descricoes()[&1], "I. Doenças infecciosas e parasitárias");
    }

    #[test]
    fn literal_e_continuacao_de_categoria() {
        let t = format!(
            "5 2 L\n{}\n{}\n",
            l("", 1, "Norte", "AM,PA,AC,RO,RR,AP"),
            l("", 1, "Norte", "TO")
        );
        let c = ler(&t).unwrap();
        assert_eq!(c.modo, ModoCnv::Literal);
        assert_eq!(c.mapa_codigos()["TO"], 1);
        assert_eq!(c.mapa_codigos()["AM"], 1);
    }

    #[test]
    fn subtotais() {
        let t = format!(
            "3 2\n{}\n{}\n{}\n",
            l("", 1, "Público", "10,30"),
            l("1", 2, ". Próprio", "10"),
            l("1", 3, ". Federal", "30")
        );
        let c = ler(&t).unwrap();
        assert_eq!(c.subtotais()[&2], 1);
        assert_eq!(c.subtotais()[&3], 1);
        assert_eq!(c.subtotais().len(), 2);
    }

    #[test]
    fn faixas_de_valor() {
        let t = format!(
            "2 14 Faixas\n{}\n{}\n",
            l("", 1, "Até 99,99", "99.99"),
            l("", 2, ">= 5000,00", "99999999999.99")
        );
        let c = ler(&t).unwrap();
        assert_eq!(c.modo, ModoCnv::Faixas);
        assert_eq!(c.faixas(), vec![(99.99, 1), (99999999999.99, 2)]);
        assert!(c.mapa_codigos().is_empty());
    }

    #[test]
    fn erros_com_orientacao() {
        assert_eq!(ler("; só comentário\n").unwrap_err().linha, 0);
        assert!(ler("abc 2\n").unwrap_err().mensagem.contains("categorias"));
        let e = ler("1 2\n   xx  Teste\n").unwrap_err();
        assert_eq!(e.linha, 2);
        assert!(e.mensagem.contains("colunas 4 a 7"));
    }

    #[test]
    fn codigo_longo_ou_literal_primeira_referencia_vence() {
        let t = format!(
            "2 5\n{}\n{}\n",
            l("", 1, "A", "12345"),
            l("", 2, "B", "12345")
        );
        assert_eq!(ler(&t).unwrap().mapa_codigos()["12345"], 1);
        let t = format!("2 2 L\n{}\n{}\n", l("", 1, "A", "XX"), l("", 2, "B", "XX"));
        assert_eq!(ler(&t).unwrap().mapa_codigos()["XX"], 1);
    }

    #[test]
    fn faixa_absurda_e_ignorada() {
        let t = format!("1 9\n{}\n", l("", 1, "X", "000000000-999999999"));
        assert!(ler(&t).unwrap().mapa_codigos().is_empty());
    }

    #[test]
    fn ctrl_z_encerra_o_arquivo() {
        let t = format!("1 2\n{}\n\u{1a}\r\n\n", l("", 1, "Único", "00"));
        let c = ler(&t).unwrap();
        assert_eq!(c.linhas.len(), 1);
    }

    #[test]
    fn terceiro_campo_desconhecido_e_ignorado() {
        let t = format!(
            "64  6                {:>40}\n{}\n",
            "35X091",
            l("", 1, "SP Adamantina", "350010")
        );
        let c = ler(&t).unwrap();
        assert_eq!(c.modo, ModoCnv::Normal);
        assert_eq!(c.mapa_codigos()["350010"], 1);
    }

    #[test]
    fn linha_so_de_codigos_continua_a_categoria() {
        let t = format!(
            "2 6\n{}\n\t   011110\n{}\n",
            l("", 1, "Geral", "001101"),
            l("", 2, "Outro", "111111")
        );
        let m = ler(&t).unwrap().mapa_codigos();
        assert_eq!(m["011110"], 1);
        assert_eq!(m["111111"], 2);
        assert!(ler("1 2\n\t99\n").is_err());
    }

    #[test]
    fn formato_n_com_subtotal_e_sequencial_largos() {
        // colunas: subtotal 1–4, sequencial 5–9, descrição 12–111, códigos 112+
        let n = |sub: &str, seq: u32, d: &str, c: &str| format!("{sub:>4}{seq:>5}  {d:<100}{c}");
        let t = format!(
            "N 3 4\n{}\n{}\n{}\n",
            n("", 103, "--- Não especificado", "-zzzz,"),
            n("", 1, "1. Administração Pública", "1000-1999,"),
            n("1", 2, "101-5 Órgão Público", "1015")
        );
        let c = ler(&t).unwrap();
        assert!(c.formato_n);
        assert_eq!(c.categorias, 3);
        assert_eq!(c.subtotais()[&2], 1);
        let m = c.mapa_codigos();
        assert_eq!(m["1015"], 2);
        assert_eq!(m["1500"], 1);
        assert_eq!(c.descricoes()[&2], "101-5 Órgão Público");
    }
}
