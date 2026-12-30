//! Lista de preços de medicamentos da CMED (Anvisa), arquivo `TA_PRECO_MEDICAMENTO_GOV.csv`
//! (preço de fábrica PF e preço máximo de venda ao governo PMVG) ou `TA_PRECO_MEDICAMENTO.csv`
//! (PF e preço máximo ao consumidor PMC).
//!
//! Leiaute conferido no arquivo real em 29/12/2026: UTF-8 com BOM, separador `;`, decimal com
//! vírgula, 74 colunas, 26.635 linhas, uma por apresentação (código GGREM de 15 dígitos).
//! São preços **máximos regulados**, não o valor pago pelo SUS (esse vem do SIGTAP).
//! O arquivo não traz a competência de referência: o banco guarda quando e de onde foi obtido.
//! A lista nunca vai ao repositório: o programa a baixa da Anvisa na máquina do usuário.

use rusqlite::{Connection, params};
use std::path::Path;

/// Endereço oficial da lista com PMVG (venda ao governo).
pub const URL_GOV: &str = "https://dados.anvisa.gov.br/dados/TA_PRECO_MEDICAMENTO_GOV.csv";
/// Nome do arquivo guardado ao lado do banco.
pub const ARQ_GOV: &str = "TA_PRECO_MEDICAMENTO_GOV.csv";

/// Uma apresentação com seus preços e demais atributos.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Item {
    pub ggrem: String,
    pub substancia: String,
    pub cnpj: String,
    pub laboratorio: String,
    pub registro: String,
    pub ean: [String; 3],
    pub produto: String,
    pub apresentacao: String,
    pub classe: String,
    pub tipo: String,
    pub regime: String,
    pub precos: Vec<Preco>,
    /// Demais colunas do arquivo (restrição hospitalar, CAP, CONFAZ 87, tarja...), sem descarte.
    pub atributos: Vec<(String, String)>,
}

/// Um preço: grandeza (PF, PMVG ou PMC), alíquota de ICMS e valor em centavos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preco {
    pub grandeza: String,
    /// `sem impostos`, `0`, `12`, `17,5`...
    pub aliquota: String,
    /// Coluna "ALC" (área de livre comércio).
    pub alc: bool,
    pub centavos: i64,
    /// O arquivo marca o valor com asterisco (`7663,54*`, nota "(*)" da própria lista). O programa
    /// guarda a marca e não interpreta o significado, que o arquivo não explica.
    pub marcado: bool,
}

fn texto(bytes: &[u8]) -> String {
    let b = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(_) => b.iter().map(|&c| c as char).collect(), // latin1
    }
}

fn limpar(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Divide o texto em registros e campos (`;`, aspas duplas, quebra de linha dentro de aspas).
fn registros(t: &str) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    let (mut campo, mut linha, mut aspas) = (String::new(), Vec::new(), false);
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        match (aspas, c) {
            (true, '"') => {
                if it.peek() == Some(&'"') {
                    campo.push('"');
                    it.next();
                } else {
                    aspas = false;
                }
            }
            (true, c) => campo.push(c),
            (false, '"') => aspas = true,
            (false, ';') => linha.push(std::mem::take(&mut campo)),
            (false, '\r') => {}
            (false, '\n') => {
                linha.push(std::mem::take(&mut campo));
                out.push(std::mem::take(&mut linha));
            }
            (false, c) => campo.push(c),
        }
    }
    if !campo.is_empty() || !linha.is_empty() {
        linha.push(campo);
        out.push(linha);
    }
    out
}

/// Cabeçalho de preço: `PF Sem Impostos`, `PMVG 12 %`, `PMVG 17 %  ALC`, `PMC 17,5 %`.
fn coluna_de_preco(cab: &str) -> Option<(String, String, bool)> {
    let mut p = cab.split(' ');
    let g = p.next()?;
    if !matches!(g, "PF" | "PMVG" | "PMC") {
        return None;
    }
    let resto: Vec<&str> = p.collect();
    let (alc, resto) = match resto.last() {
        Some(&"ALC") => (true, &resto[..resto.len() - 1]),
        _ => (false, &resto[..]),
    };
    let aliquota = match resto {
        [a, b] if a.eq_ignore_ascii_case("sem") && b.eq_ignore_ascii_case("impostos") => {
            "sem impostos".to_string()
        }
        [n, "%"] if n.chars().all(|c| c.is_ascii_digit() || c == ',') && !n.is_empty() => {
            n.to_string()
        }
        [n] if n.ends_with('%') && n.len() > 1 => n.trim_end_matches('%').to_string(),
        _ => return None,
    };
    Some((g.to_string(), aliquota, alc))
}

/// "1682,97" → (168297, false); "7663,54*" → (766354, true). Vazio ou traço → `None`;
/// qualquer outra coisa é erro.
fn centavos(v: &str) -> Result<Option<(i64, bool)>, String> {
    let v = v.trim();
    if v.is_empty() || v == "-" {
        return Ok(None);
    }
    let (v, marcado) = match v.strip_suffix('*') {
        Some(r) => (r.trim_end(), true),
        None => (v, false),
    };
    let (i, f) = v.split_once(',').unwrap_or((v, "0"));
    let ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    if !ok(i) || !ok(f) || f.len() > 2 {
        return Err(format!("valor inválido: {v}"));
    }
    let f = format!("{f:0<2}");
    let c = i.parse::<i64>().map_err(|e| e.to_string())? * 100
        + f.parse::<i64>().map_err(|e| e.to_string())?;
    Ok(Some((c, marcado)))
}

fn campo_ou_vazio(v: &str) -> String {
    let v = limpar(v);
    if v == "-" { String::new() } else { v }
}

/// Lê o arquivo da CMED. Erro com o número da linha se o leiaute não for o esperado.
pub fn ler(bytes: &[u8]) -> Result<Vec<Item>, String> {
    let regs = registros(&texto(bytes));
    let cab: Vec<String> = regs
        .first()
        .ok_or("arquivo vazio")?
        .iter()
        .map(|c| limpar(c).to_uppercase())
        .collect();
    let pos = |nome: &str| {
        cab.iter().position(|c| c == nome).ok_or_else(|| {
            format!("coluna \"{nome}\" não encontrada: o arquivo não é a lista de preços da CMED")
        })
    };
    let (i_sub, i_cnpj, i_lab, i_gg, i_reg) = (
        pos("SUBSTÂNCIA")?,
        pos("CNPJ")?,
        pos("LABORATÓRIO")?,
        pos("CÓDIGO GGREM")?,
        pos("REGISTRO")?,
    );
    let i_ean = [pos("EAN 1")?, pos("EAN 2")?, pos("EAN 3")?];
    let (i_prod, i_apr, i_cla, i_tipo, i_reg_p) = (
        pos("PRODUTO")?,
        pos("APRESENTAÇÃO")?,
        pos("CLASSE TERAPÊUTICA")?,
        pos("TIPO DE PRODUTO (STATUS DO PRODUTO)")?,
        pos("REGIME DE PREÇO")?,
    );
    let fixas = [
        i_sub, i_cnpj, i_lab, i_gg, i_reg, i_ean[0], i_ean[1], i_ean[2], i_prod, i_apr, i_cla,
        i_tipo, i_reg_p,
    ];
    let precos: Vec<(usize, (String, String, bool))> = cab
        .iter()
        .enumerate()
        .filter_map(|(i, c)| coluna_de_preco(c).map(|p| (i, p)))
        .collect();
    if !precos.iter().any(|(_, (g, _, _))| g != "PF") {
        return Err("o arquivo não traz PMVG nem PMC".into());
    }
    let mut vistos = std::collections::HashSet::new();
    let mut itens = Vec::new();
    for (n, r) in regs.iter().enumerate().skip(1) {
        if r.len() == 1 && r[0].trim().is_empty() {
            continue;
        }
        let linha = n + 1;
        if r.len() != cab.len() {
            return Err(format!(
                "linha {linha}: {} colunas, esperava {}",
                r.len(),
                cab.len()
            ));
        }
        let gg = limpar(&r[i_gg]);
        if gg.is_empty() || !vistos.insert(gg.clone()) {
            return Err(format!("linha {linha}: código GGREM vazio ou repetido"));
        }
        let mut it = Item {
            ggrem: gg,
            substancia: campo_ou_vazio(&r[i_sub]),
            cnpj: campo_ou_vazio(&r[i_cnpj]),
            laboratorio: campo_ou_vazio(&r[i_lab]),
            registro: campo_ou_vazio(&r[i_reg]),
            ean: [
                campo_ou_vazio(&r[i_ean[0]]),
                campo_ou_vazio(&r[i_ean[1]]),
                campo_ou_vazio(&r[i_ean[2]]),
            ],
            produto: campo_ou_vazio(&r[i_prod]),
            apresentacao: campo_ou_vazio(&r[i_apr]),
            classe: campo_ou_vazio(&r[i_cla]),
            tipo: campo_ou_vazio(&r[i_tipo]),
            regime: campo_ou_vazio(&r[i_reg_p]),
            ..Item::default()
        };
        for (i, (g, a, alc)) in &precos {
            if let Some((c, marcado)) =
                centavos(&r[*i]).map_err(|e| format!("linha {linha}: {e}"))?
            {
                it.precos.push(Preco {
                    grandeza: g.clone(),
                    aliquota: a.clone(),
                    alc: *alc,
                    centavos: c,
                    marcado,
                });
            }
        }
        for (i, c) in cab.iter().enumerate() {
            if !fixas.contains(&i) && !precos.iter().any(|(p, _)| *p == i) {
                it.atributos.push((c.clone(), campo_ou_vazio(&r[i])));
            }
        }
        itens.push(it);
    }
    if itens.is_empty() {
        return Err("arquivo sem linhas de medicamento".into());
    }
    Ok(itens)
}

/// De onde e quando a lista foi obtida.
#[derive(Debug, Clone, Default)]
pub struct Origem {
    pub url: String,
    pub obtido_em: String,
    pub sha256: String,
    /// Cabeçalho `Last-Modified` do servidor, se houve.
    pub modificado_em: String,
}

/// Preços sem impostos de um registro: (centavos, marcado com asterisco).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PrecosDoRegistro {
    pub pf: Option<(i64, bool)>,
    pub pmvg: Option<(i64, bool)>,
}

pub struct Banco {
    c: Connection,
}

impl Banco {
    pub fn abrir(caminho: &Path) -> Result<Self, String> {
        let c = Connection::open(caminho).map_err(|e| e.to_string())?;
        Self::preparar(c)
    }

    pub fn em_memoria() -> Result<Self, String> {
        Self::preparar(Connection::open_in_memory().map_err(|e| e.to_string())?)
    }

    fn preparar(c: Connection) -> Result<Self, String> {
        c.execute_batch(
            "CREATE TABLE IF NOT EXISTS item (ggrem TEXT PRIMARY KEY, substancia TEXT, cnpj TEXT,
               laboratorio TEXT, registro TEXT, ean1 TEXT, ean2 TEXT, ean3 TEXT, produto TEXT,
               apresentacao TEXT, classe TEXT, tipo TEXT, regime TEXT);
             CREATE TABLE IF NOT EXISTS preco (ggrem TEXT NOT NULL, grandeza TEXT NOT NULL,
               aliquota TEXT NOT NULL, alc INTEGER NOT NULL, centavos INTEGER NOT NULL,
               marcado INTEGER NOT NULL, PRIMARY KEY (ggrem, grandeza, aliquota, alc)) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS atributo (ggrem TEXT NOT NULL, nome TEXT NOT NULL, valor TEXT NOT NULL,
               PRIMARY KEY (ggrem, nome)) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS origem (chave TEXT PRIMARY KEY, valor TEXT NOT NULL);
             CREATE INDEX IF NOT EXISTS item_registro ON item(registro);
             CREATE INDEX IF NOT EXISTS item_ean1 ON item(ean1);",
        )
        .map_err(|e| e.to_string())?;
        Ok(Self { c })
    }

    /// Troca todo o conteúdo pelos itens dados, numa transação.
    pub fn gravar(&mut self, itens: &[Item], o: &Origem) -> Result<(), String> {
        let t = self.c.transaction().map_err(|e| e.to_string())?;
        for tab in ["item", "preco", "atributo", "origem"] {
            t.execute(&format!("DELETE FROM {tab}"), [])
                .map_err(|e| e.to_string())?;
        }
        {
            let mut i = t
                .prepare("INSERT INTO item VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)")
                .map_err(|e| e.to_string())?;
            let mut p = t
                .prepare("INSERT INTO preco VALUES (?1,?2,?3,?4,?5,?6)")
                .map_err(|e| e.to_string())?;
            let mut a = t
                .prepare("INSERT INTO atributo VALUES (?1,?2,?3)")
                .map_err(|e| e.to_string())?;
            for x in itens {
                i.execute(params![
                    x.ggrem,
                    x.substancia,
                    x.cnpj,
                    x.laboratorio,
                    x.registro,
                    x.ean[0],
                    x.ean[1],
                    x.ean[2],
                    x.produto,
                    x.apresentacao,
                    x.classe,
                    x.tipo,
                    x.regime
                ])
                .map_err(|e| e.to_string())?;
                for r in &x.precos {
                    p.execute(params![
                        x.ggrem, r.grandeza, r.aliquota, r.alc, r.centavos, r.marcado
                    ])
                    .map_err(|e| e.to_string())?;
                }
                for (n, v) in &x.atributos {
                    a.execute(params![x.ggrem, n, v])
                        .map_err(|e| e.to_string())?;
                }
            }
        }
        for (k, v) in [
            ("url", &o.url),
            ("obtido_em", &o.obtido_em),
            ("sha256", &o.sha256),
            ("modificado_em", &o.modificado_em),
        ] {
            t.execute("INSERT INTO origem VALUES (?1,?2)", params![k, v])
                .map_err(|e| e.to_string())?;
        }
        t.commit().map_err(|e| e.to_string())
    }

    pub fn total(&self) -> Result<u64, String> {
        self.c
            .query_row("SELECT COUNT(*) FROM item", [], |r| r.get::<_, i64>(0))
            .map(|n| n as u64)
            .map_err(|e| e.to_string())
    }

    pub fn origem(&self) -> Result<Origem, String> {
        let mut o = Origem::default();
        let mut s = self
            .c
            .prepare("SELECT chave, valor FROM origem")
            .map_err(|e| e.to_string())?;
        for r in s
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| e.to_string())?
        {
            let (k, v) = r.map_err(|e| e.to_string())?;
            match k.as_str() {
                "url" => o.url = v,
                "obtido_em" => o.obtido_em = v,
                "sha256" => o.sha256 = v,
                "modificado_em" => o.modificado_em = v,
                _ => {}
            }
        }
        Ok(o)
    }

    /// Busca por registro, EAN ou GGREM (número exato) ou por trecho do produto, da substância
    /// ou do laboratório. Sem acento e sem diferença de maiúsculas só para ASCII: o arquivo
    /// da CMED vem em maiúsculas.
    pub fn buscar(&self, termo: &str, limite: usize) -> Result<Vec<Item>, String> {
        let t = limpar(termo);
        if t.is_empty() {
            return Ok(Vec::new());
        }
        let numero = t.chars().all(|c| c.is_ascii_digit());
        let like = format!(
            "%{}%",
            t.replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        );
        let sql = if numero {
            "SELECT ggrem FROM item WHERE registro=?1 OR ean1=?1 OR ean2=?1 OR ean3=?1 OR ggrem=?1
             ORDER BY produto, apresentacao LIMIT ?2"
        } else {
            "SELECT ggrem FROM item WHERE produto LIKE ?1 ESCAPE '\\' OR substancia LIKE ?1 ESCAPE '\\'
             OR laboratorio LIKE ?1 ESCAPE '\\' ORDER BY produto, apresentacao LIMIT ?2"
        };
        let chave = if numero { t.as_str() } else { like.as_str() };
        let mut s = self.c.prepare(sql).map_err(|e| e.to_string())?;
        let ids: Vec<String> = s
            .query_map(params![chave, limite as i64], |r| r.get(0))
            .map_err(|e| e.to_string())?
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        ids.iter().map(|g| self.item(g)).collect()
    }

    /// Registro ANVISA → substância (primeira apresentação de cada registro), para ligar a lista a
    /// outras tabelas. Só registros numéricos de 9 dígitos ou mais.
    pub fn substancias_por_registro(
        &self,
    ) -> Result<std::collections::HashMap<String, String>, String> {
        let mut s = self
            .c
            .prepare("SELECT registro, substancia FROM item WHERE substancia <> '' ORDER BY ggrem")
            .map_err(|e| e.to_string())?;
        let mut m = std::collections::HashMap::new();
        for r in s
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| e.to_string())?
        {
            let (reg, sub) = r.map_err(|e| e.to_string())?;
            if reg.len() >= 9 && reg.bytes().all(|b| b.is_ascii_digit()) {
                m.entry(reg).or_insert(sub);
            }
        }
        Ok(m)
    }

    /// Menor preço sem impostos (ICMS não aplicado, fora de área de livre comércio) de PF e PMVG por
    /// registro ANVISA, em centavos, e se o valor vem marcado com asterisco no arquivo.
    /// Registro sem preço na lista não aparece no resultado.
    pub fn precos_por_registro(
        &self,
        registros: &[&str],
    ) -> Result<std::collections::HashMap<String, PrecosDoRegistro>, String> {
        let mut m: std::collections::HashMap<String, PrecosDoRegistro> = Default::default();
        for lote in registros.chunks(200) {
            let marcas = vec!["?"; lote.len()].join(",");
            let sql = format!(
                "SELECT i.registro, p.grandeza, MIN(p.centavos), MAX(p.marcado) FROM item i
                 JOIN preco p ON p.ggrem = i.ggrem
                 WHERE i.registro IN ({marcas}) AND p.aliquota = 'sem impostos' AND p.alc = 0
                   AND p.grandeza IN ('PF', 'PMVG') GROUP BY i.registro, p.grandeza"
            );
            let mut s = self.c.prepare(&sql).map_err(|e| e.to_string())?;
            let linhas = s
                .query_map(rusqlite::params_from_iter(lote.iter()), |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, i64>(3)? != 0,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for l in linhas {
                let (reg, g, c, marcado) = l.map_err(|e| e.to_string())?;
                let e = m.entry(reg).or_default();
                if g == "PF" {
                    e.pf = Some((c, marcado));
                } else {
                    e.pmvg = Some((c, marcado));
                }
            }
        }
        Ok(m)
    }

    pub fn item(&self, ggrem: &str) -> Result<Item, String> {
        let mut x = self
            .c
            .query_row("SELECT * FROM item WHERE ggrem=?1", [ggrem], |r| {
                Ok(Item {
                    ggrem: r.get(0)?,
                    substancia: r.get(1)?,
                    cnpj: r.get(2)?,
                    laboratorio: r.get(3)?,
                    registro: r.get(4)?,
                    ean: [r.get(5)?, r.get(6)?, r.get(7)?],
                    produto: r.get(8)?,
                    apresentacao: r.get(9)?,
                    classe: r.get(10)?,
                    tipo: r.get(11)?,
                    regime: r.get(12)?,
                    ..Item::default()
                })
            })
            .map_err(|e| e.to_string())?;
        let mut s = self
            .c
            .prepare("SELECT grandeza, aliquota, alc, centavos, marcado FROM preco WHERE ggrem=?1 ORDER BY grandeza, aliquota, alc")
            .map_err(|e| e.to_string())?;
        x.precos = s
            .query_map([ggrem], |r| {
                Ok(Preco {
                    grandeza: r.get(0)?,
                    aliquota: r.get(1)?,
                    alc: r.get::<_, i64>(2)? != 0,
                    centavos: r.get(3)?,
                    marcado: r.get::<_, i64>(4)? != 0,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        let mut s = self
            .c
            .prepare("SELECT nome, valor FROM atributo WHERE ggrem=?1 ORDER BY nome")
            .map_err(|e| e.to_string())?;
        x.atributos = s
            .query_map([ggrem], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| e.to_string())?
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        Ok(x)
    }
}

/// Formata centavos como `1.234,56`.
pub fn reais(centavos: i64) -> String {
    let (i, f) = (centavos / 100, centavos % 100);
    let s = i.to_string();
    let mut g = String::new();
    for (k, c) in s.chars().enumerate() {
        if k > 0 && (s.len() - k) % 3 == 0 {
            g.push('.');
        }
        g.push(c);
    }
    format!("{g},{f:02}")
}

#[cfg(test)]
mod testes {
    use super::*;

    // Dados sintéticos com o leiaute real (cabeçalho reduzido a algumas alíquotas).
    const CAB: &str = "SUBSTÂNCIA;CNPJ;LABORATÓRIO;CÓDIGO GGREM;REGISTRO;EAN 1;EAN 2;EAN 3;PRODUTO;APRESENTAÇÃO;CLASSE TERAPÊUTICA;TIPO DE PRODUTO (STATUS DO PRODUTO);REGIME DE PREÇO;PF Sem Impostos;PF 17,5 %  ALC;PMVG Sem Impostos;PMVG 12 %;RESTRIÇÃO HOSPITALAR;CAP\r\n";

    fn arq() -> Vec<u8> {
        let mut v = vec![0xEF, 0xBB, 0xBF];
        v.extend(CAB.as_bytes());
        v.extend(
            "\"ALFA;BETA\";11.111.111/0001-11;LAB X S.A.;111111111111111;1234567890123;7890000000001;    -     ;    -     ;REMEDIO A;10 MG COMP CT 30;N1 - TESTE;Genérico;Regulado;10,5;12,3;8,4;;Sim;Não\r\nGAMA;22.222.222/0001-22;LAB Y;222222222222222;1234567890999;7890000000002;    -     ;    -     ;REMEDIO B;5 MG;N1 - TESTE;Novo;Liberado;1234,5;;1000,00;1100,01;Não;Sim\r\n".as_bytes(),
        );
        v
    }

    #[test]
    fn le_leiaute_e_precos() {
        let v = ler(&arq()).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].substancia, "ALFA;BETA");
        assert_eq!(v[0].ean[1], "");
        assert_eq!(v[0].registro, "1234567890123");
        let p: Vec<_> = v[0]
            .precos
            .iter()
            .map(|p| (p.grandeza.as_str(), p.aliquota.as_str(), p.alc, p.centavos))
            .collect();
        assert_eq!(
            p,
            [
                ("PF", "sem impostos", false, 1050),
                ("PF", "17,5", true, 1230),
                ("PMVG", "sem impostos", false, 840)
            ]
        );
        assert_eq!(v[1].precos.len(), 3); // PF ALC vazio não entra
        assert_eq!(v[1].precos[0].centavos, 123450);
        assert!(v[0].atributos.contains(&("CAP".into(), "Não".into())));
    }

    #[test]
    fn rejeita_arquivo_errado_e_repetido() {
        assert!(ler(b"A;B\n1;2\n").unwrap_err().contains("não é a lista"));
        let mut a = arq();
        a.extend("GAMA;2;L;222222222222222;1;7;-;-;P;A;C;T;R;1,00;;1,00;;Não;Não\r\n".as_bytes());
        assert!(ler(&a).unwrap_err().contains("repetido"));
        let curto = [CAB.as_bytes(), b"X;Y\r\n"].concat();
        assert!(ler(&curto).unwrap_err().contains("colunas"));
        let ruim = [
            CAB.as_bytes(),
            b"S;C;L;333333333333333;1;7;-;-;P;A;C;T;R;abc;;1,00;;N;N\r\n",
        ]
        .concat();
        assert!(ler(&ruim).unwrap_err().contains("valor inválido"));
    }

    #[test]
    fn banco_grava_e_busca() {
        let mut b = Banco::em_memoria().unwrap();
        let o = Origem {
            url: "u".into(),
            obtido_em: "2026-12-29T00:00:00Z".into(),
            sha256: "h".into(),
            modificado_em: String::new(),
        };
        b.gravar(&ler(&arq()).unwrap(), &o).unwrap();
        b.gravar(&ler(&arq()).unwrap(), &o).unwrap(); // regravar substitui
        assert_eq!(b.total().unwrap(), 2);
        assert_eq!(b.origem().unwrap().sha256, "h");
        assert_eq!(
            b.buscar("1234567890123", 10).unwrap()[0].produto,
            "REMEDIO A"
        );
        assert_eq!(
            b.buscar("7890000000002", 10).unwrap()[0].produto,
            "REMEDIO B"
        );
        assert_eq!(b.buscar("REMEDIO", 10).unwrap().len(), 2);
        assert_eq!(b.buscar("BETA", 10).unwrap().len(), 1);
        assert!(b.buscar("100%", 10).unwrap().is_empty());
        assert_eq!(b.buscar("lab x", 10).unwrap().len(), 1);
        let pr = b
            .precos_por_registro(&["1234567890123", "0000000000000"])
            .unwrap();
        assert_eq!(pr["1234567890123"].pf, Some((1050, false)));
        assert_eq!(pr["1234567890123"].pmvg, Some((840, false)));
        assert!(!pr.contains_key("0000000000000"));
        let m = b.substancias_por_registro().unwrap();
        assert_eq!(m["1234567890123"], "ALFA;BETA");
        assert_eq!(m["1234567890999"], "GAMA");
    }

    #[test]
    fn valor_com_asterisco_guarda_a_marca() {
        assert_eq!(centavos("7663,54*").unwrap(), Some((766354, true)));
        assert_eq!(centavos("12,00").unwrap(), Some((1200, false)));
        assert!(centavos("*").is_err());
        assert!(centavos("1*2").is_err());
    }

    #[test]
    fn formata_reais() {
        assert_eq!(reais(123456789), "1.234.567,89");
        assert_eq!(reais(5), "0,05");
    }
}
