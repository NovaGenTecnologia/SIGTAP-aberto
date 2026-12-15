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
pub fn ler(texto: &str) -> Result<Cnv, ErroCnv> {
    let mut cab: Option<(u32, usize, ModoCnv)> = None;
    let mut linhas = Vec::new();
    for (i, bruta) in texto.lines().enumerate() {
        let n = i + 1;
        let l = bruta.trim_end_matches(['\r', '\n']);
        // linha de comentário ou vazia
        if tira_comentario(l).trim().is_empty() {
            continue;
        }
        if cab.is_none() {
            let partes: Vec<&str> = tira_comentario(l).split_whitespace().collect();
            let err = |m: &str| ErroCnv {
                linha: n,
                mensagem: m.to_string(),
            };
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
                None => ModoCnv::Normal,
                Some(m) if m == "L" => ModoCnv::Literal,
                Some(m) if m == "F" || m == "FAIXAS" => ModoCnv::Faixas,
                Some(_) => {
                    return Err(err(
                        "terceiro campo da primeira linha deve ser L ou F (Faixas)",
                    ));
                }
            };
            cab = Some((c, t, modo));
            continue;
        }
        let sem = tira_comentario(l);
        let sub = fatia(sem, 1, Some(3));
        let seq = fatia(sem, 4, Some(7));
        let desc = fatia(sem, 10, Some(59));
        let cods = fatia(sem, 61, None);
        let erro = |m: &str| ErroCnv {
            linha: n,
            mensagem: m.to_string(),
        };
        let categoria: u32 = seq
            .trim()
            .parse()
            .map_err(|_| erro("sequencial da categoria (colunas 4 a 7) ausente ou inválido"))?;
        let subtotal_de = match sub.trim() {
            "" => None,
            s => Some(
                s.parse()
                    .map_err(|_| erro("indicador de subtotal (colunas 1 a 3) inválido"))?,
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
}
