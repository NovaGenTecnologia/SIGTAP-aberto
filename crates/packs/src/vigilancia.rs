//! Módulo de vigilância (SIM e SINASC): guarda o **cubo agregado** de cada arquivo importado.
//!
//! Só entram contagens (mês, município de residência, dimensões do manifesto) de células com pelo menos
//! [`sa_sources::vigilancia::PISO`] registros; nenhum registro individual nem campo pessoal vai ao banco.
//! Importar de novo o mesmo arquivo (mesmo sistema e mesmo nome) substitui o cubo anterior.

use rusqlite::{Connection, params};
use sa_sources::vigilancia::Cubo;
use std::fmt;
use std::path::Path;

const ESQUEMA: &str = "
CREATE TABLE IF NOT EXISTS sa_info (chave TEXT PRIMARY KEY, valor TEXT NOT NULL);
INSERT OR IGNORE INTO sa_info VALUES ('versao_esquema', '1');
CREATE TABLE IF NOT EXISTS vig_arquivo (
  id INTEGER PRIMARY KEY,
  sistema TEXT NOT NULL,
  origem TEXT NOT NULL,
  sha256 TEXT NOT NULL,
  colunas TEXT NOT NULL,
  registros INTEGER NOT NULL,
  sem_data_ou_municipio INTEGER NOT NULL,
  celulas_omitidas INTEGER NOT NULL,
  registros_omitidos INTEGER NOT NULL,
  UNIQUE (sistema, origem)
);
CREATE TABLE IF NOT EXISTS vig_cubo (
  arquivo_id INTEGER NOT NULL REFERENCES vig_arquivo(id) ON DELETE CASCADE,
  competencia TEXT NOT NULL,
  municipio TEXT NOT NULL,
  dimensoes TEXT NOT NULL,
  registros INTEGER NOT NULL,
  PRIMARY KEY (arquivo_id, competencia, municipio, dimensoes)
) WITHOUT ROWID;
";

#[derive(Debug)]
pub struct ErroVigilancia(pub String);

impl fmt::Display for ErroVigilancia {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "banco de vigilância: {}. Apague a pasta dados\\vigilancia e importe de novo",
            self.0
        )
    }
}

impl std::error::Error for ErroVigilancia {}

impl From<rusqlite::Error> for ErroVigilancia {
    fn from(e: rusqlite::Error) -> Self {
        Self(e.to_string())
    }
}

/// Totais de um arquivo importado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumoImportado {
    pub sistema: String,
    pub origem: String,
    pub registros: u64,
    pub guardados: u64,
    pub celulas: u64,
    pub registros_omitidos: u64,
    pub sem_data_ou_municipio: u64,
}

/// Uma linha do cruzamento SINASC × AIH de parto: um estabelecimento (CNES).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CruzamentoParto {
    pub cnes: String,
    pub nascidos: u64,
    pub aih_parto: u64,
}

pub struct BancoVigilancia {
    conn: Connection,
}

impl BancoVigilancia {
    pub fn abrir(caminho: &Path) -> Result<Self, ErroVigilancia> {
        Self::preparar(Connection::open(caminho)?)
    }

    pub fn em_memoria() -> Result<Self, ErroVigilancia> {
        Self::preparar(Connection::open_in_memory()?)
    }

    fn preparar(conn: Connection) -> Result<Self, ErroVigilancia> {
        conn.execute_batch(
            "PRAGMA foreign_keys=ON; PRAGMA synchronous=NORMAL; PRAGMA busy_timeout=30000;",
        )?;
        conn.execute_batch(ESQUEMA)?;
        Ok(Self { conn })
    }

    /// Guarda o cubo de um arquivo (`origem` = nome do arquivo, sem pasta), trocando o do mesmo arquivo.
    pub fn importar(
        &mut self,
        sistema: &str,
        origem: &str,
        sha256: &str,
        cubo: &Cubo,
    ) -> Result<ResumoImportado, ErroVigilancia> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM vig_arquivo WHERE sistema = ?1 AND origem = ?2",
            params![sistema, origem],
        )?;
        tx.execute(
            "INSERT INTO vig_arquivo (sistema, origem, sha256, colunas, registros, sem_data_ou_municipio, celulas_omitidas, registros_omitidos)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![sistema, origem, sha256, cubo.colunas.join(","), cubo.registros as i64, cubo.sem_data_ou_municipio as i64, cubo.celulas_omitidas as i64, cubo.registros_omitidos as i64],
        )?;
        let id = tx.last_insert_rowid();
        let mut guardados = 0u64;
        {
            let mut ins = tx.prepare("INSERT INTO vig_cubo VALUES (?1, ?2, ?3, ?4, ?5)")?;
            for (chave, n) in &cubo.celulas {
                // chave: competência, município, dimensões...
                ins.execute(params![
                    id,
                    chave[0],
                    chave[1],
                    chave[2..].join("|"),
                    *n as i64
                ])?;
                guardados += n;
            }
        }
        tx.commit()?;
        Ok(ResumoImportado {
            sistema: sistema.into(),
            origem: origem.into(),
            registros: cubo.registros,
            guardados,
            celulas: cubo.celulas.len() as u64,
            registros_omitidos: cubo.registros_omitidos,
            sem_data_ou_municipio: cubo.sem_data_ou_municipio,
        })
    }

    /// Registros guardados por competência, somando os arquivos do sistema.
    pub fn totais_por_competencia(
        &self,
        sistema: &str,
    ) -> Result<Vec<(String, u64)>, ErroVigilancia> {
        let mut st = self.conn.prepare(
            "SELECT c.competencia, SUM(c.registros) FROM vig_cubo c JOIN vig_arquivo a ON a.id = c.arquivo_id
             WHERE a.sistema = ?1 GROUP BY c.competencia ORDER BY c.competencia",
        )?;
        let linhas = st.query_map(params![sistema], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64))
        })?;
        Ok(linhas.collect::<Result<_, _>>()?)
    }

    /// Cruza nascidos vivos do SINASC (por estabelecimento de nascimento, `CODESTAB`) com as AIH de parto faturadas
    /// no SIH (`prod_hosp` do banco de produção em `producao`), nas competências `de..=ate` (`AAAAMM`) e nos
    /// procedimentos informados. É **apoio exploratório**: SINASC conta por data do nascimento e o SIH por competência
    /// de processamento; AIH não é nascido (gêmeos, mais de um procedimento por AIH); células pequenas ficam de fora do cubo.
    pub fn cruzar_partos(
        &self,
        producao: &Path,
        procedimentos: &[String],
        de: &str,
        ate: &str,
    ) -> Result<Vec<CruzamentoParto>, ErroVigilancia> {
        if procedimentos.is_empty() {
            return Ok(Vec::new());
        }
        if !producao.is_file() {
            return Err(ErroVigilancia(format!(
                "banco de produção não encontrado: {}",
                producao.display()
            )));
        }
        self.conn.execute(
            "ATTACH DATABASE ?1 AS prod",
            params![producao.to_string_lossy().to_string()],
        )?;
        let marcas = vec!["?"; procedimentos.len()].join(",");
        let sql = format!(
            "WITH n AS (
               SELECT substr(c.dimensoes, instr(c.dimensoes, '|') + 1) AS cnes, SUM(c.registros) AS q
               FROM vig_cubo c JOIN vig_arquivo a ON a.id = c.arquivo_id
               WHERE a.sistema = 'sinasc' AND c.competencia BETWEEN ?1 AND ?2 GROUP BY 1),
             f AS (
               SELECT cnes, SUM(aih) AS q FROM prod.prod_hosp
               WHERE comp BETWEEN ?1 AND ?2 AND proc IN ({marcas}) GROUP BY cnes),
             todos AS (SELECT cnes FROM n UNION SELECT cnes FROM f)
             SELECT t.cnes, COALESCE(n.q, 0), COALESCE(f.q, 0)
             FROM todos t LEFT JOIN n ON n.cnes = t.cnes LEFT JOIN f ON f.cnes = t.cnes
             ORDER BY COALESCE(n.q, 0) + COALESCE(f.q, 0) DESC, t.cnes"
        );
        let mut args: Vec<String> = vec![de.into(), ate.into()];
        args.extend(procedimentos.iter().cloned());
        let r = (|| -> Result<Vec<CruzamentoParto>, ErroVigilancia> {
            let mut st = self.conn.prepare(&sql)?;
            let linhas = st.query_map(rusqlite::params_from_iter(args.iter()), |r| {
                Ok(CruzamentoParto {
                    cnes: r.get(0)?,
                    nascidos: r.get::<_, i64>(1)? as u64,
                    aih_parto: r.get::<_, i64>(2)? as u64,
                })
            })?;
            Ok(linhas.collect::<Result<_, _>>()?)
        })();
        let _ = self.conn.execute_batch("DETACH DATABASE prod");
        r
    }

    /// Óbitos do SIM por categoria da CID-10 (3 caracteres, `CAUSABAS`) nas competências `de..=ate`, somando
    /// municípios e sexo. A primeira dimensão do cubo do SIM é a causa básica.
    pub fn obitos_por_categoria(
        &self,
        de: &str,
        ate: &str,
    ) -> Result<Vec<(String, u64)>, ErroVigilancia> {
        let mut st = self.conn.prepare(
            "SELECT CASE WHEN instr(c.dimensoes, '|') > 0 THEN substr(c.dimensoes, 1, instr(c.dimensoes, '|') - 1)
                         ELSE c.dimensoes END AS cid, SUM(c.registros)
             FROM vig_cubo c JOIN vig_arquivo a ON a.id = c.arquivo_id
             WHERE a.sistema = 'sim' AND c.competencia BETWEEN ?1 AND ?2
             GROUP BY 1 ORDER BY 2 DESC, 1",
        )?;
        let linhas = st.query_map(params![de, ate], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64))
        })?;
        Ok(linhas.collect::<Result<_, _>>()?)
    }

    /// Quantos arquivos há por sistema.
    pub fn arquivos(&self) -> Result<Vec<(String, String, u64)>, ErroVigilancia> {
        let mut st = self.conn.prepare(
            "SELECT sistema, origem, registros FROM vig_arquivo ORDER BY sistema, origem",
        )?;
        let linhas = st.query_map([], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? as u64))
        })?;
        Ok(linhas.collect::<Result<_, _>>()?)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn cubo(n: u64) -> Cubo {
        Cubo {
            colunas: vec!["competencia".into(), "municipio".into(), "causabas".into()],
            celulas: vec![
                (vec!["202401".into(), "1200401".into(), "I21".into()], n),
                (vec!["202402".into(), "1200401".into(), "I21".into()], 5),
            ],
            registros: n + 9,
            sem_data_ou_municipio: 1,
            celulas_omitidas: 2,
            registros_omitidos: 3,
        }
    }

    #[test]
    fn importa_soma_por_competencia_e_reimportar_substitui() {
        let mut b = BancoVigilancia::em_memoria().unwrap();
        let r = b.importar("sim", "DOAC2024.dbc", "abc", &cubo(7)).unwrap();
        assert_eq!((r.celulas, r.guardados, r.registros), (2, 12, 16));
        assert_eq!(
            b.totais_por_competencia("sim").unwrap(),
            vec![("202401".into(), 7), ("202402".into(), 5)]
        );
        // mesmo arquivo de novo: substitui, não soma.
        b.importar("sim", "DOAC2024.dbc", "def", &cubo(10)).unwrap();
        assert_eq!(
            b.totais_por_competencia("sim").unwrap(),
            vec![("202401".into(), 10), ("202402".into(), 5)]
        );
        // outro arquivo do mesmo sistema soma; outro sistema não entra.
        b.importar("sim", "DOMS2024.dbc", "ghi", &cubo(5)).unwrap();
        b.importar("sinasc", "DNAC2024.dbc", "jkl", &cubo(99))
            .unwrap();
        assert_eq!(
            b.totais_por_competencia("sim").unwrap()[0],
            ("202401".into(), 15)
        );
        assert_eq!(b.arquivos().unwrap().len(), 3);
    }

    #[test]
    fn banco_so_tem_contagens() {
        let b = BancoVigilancia::em_memoria().unwrap();
        let colunas: Vec<String> = b
            .conn
            .prepare("SELECT name FROM pragma_table_info('vig_cubo')")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(
            colunas,
            [
                "arquivo_id",
                "competencia",
                "municipio",
                "dimensoes",
                "registros"
            ]
        );
    }
    #[test]
    fn cruza_nascidos_do_sinasc_com_aih_de_parto() {
        let dir = std::env::temp_dir().join(format!("sa_p29_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let prod = dir.join("XX.db");
        let _ = std::fs::remove_file(&prod);
        let c = Connection::open(&prod).unwrap();
        c.execute_batch(
            "CREATE TABLE prod_hosp(arq TEXT, cnes TEXT, comp TEXT, proc TEXT, fin TEXT, aih INTEGER, valor_cent INTEGER);
             INSERT INTO prod_hosp VALUES('a','1111111','202401','0310010039','',8,0);
             INSERT INTO prod_hosp VALUES('a','1111111','202401','0411010034','',3,0);
             INSERT INTO prod_hosp VALUES('a','1111111','202401','0303010010','',50,0);
             INSERT INTO prod_hosp VALUES('a','2222222','202402','0310010039','',4,0);
             INSERT INTO prod_hosp VALUES('a','2222222','202501','0310010039','',9,0);",
        )
        .unwrap();
        drop(c);
        let mut b = BancoVigilancia::em_memoria().unwrap();
        let cubo = Cubo {
            colunas: vec![
                "competencia".into(),
                "municipio".into(),
                "parto".into(),
                "codestab".into(),
            ],
            celulas: vec![
                (
                    vec![
                        "202401".into(),
                        "1200401".into(),
                        "1".into(),
                        "1111111".into(),
                    ],
                    6,
                ),
                (
                    vec![
                        "202401".into(),
                        "1200401".into(),
                        "2".into(),
                        "1111111".into(),
                    ],
                    7,
                ),
                (
                    vec![
                        "202402".into(),
                        "1200401".into(),
                        "1".into(),
                        "3333333".into(),
                    ],
                    5,
                ),
            ],
            registros: 18,
            sem_data_ou_municipio: 0,
            celulas_omitidas: 0,
            registros_omitidos: 0,
        };
        b.importar("sinasc", "DNAC2024.dbc", "x", &cubo).unwrap();
        let r = b
            .cruzar_partos(
                &prod,
                &["0310010039".to_string(), "0411010034".to_string()],
                "202401",
                "202412",
            )
            .unwrap();
        let v: Vec<(&str, u64, u64)> = r
            .iter()
            .map(|l| (l.cnes.as_str(), l.nascidos, l.aih_parto))
            .collect();
        // 2025 fica fora da janela; procedimento que não é parto fica fora; 3333333 só tem nascidos.
        assert_eq!(
            v,
            vec![("1111111", 13, 11), ("3333333", 5, 0), ("2222222", 0, 4)]
        );
        assert!(
            b.cruzar_partos(
                &dir.join("nao.db"),
                &["0310010039".into()],
                "202401",
                "202412"
            )
            .is_err()
        );
        assert!(
            b.cruzar_partos(&prod, &[], "202401", "202412")
                .unwrap()
                .is_empty()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn obitos_por_categoria_somam_municipios_e_sexo_na_janela() {
        let mut b = BancoVigilancia::em_memoria().unwrap();
        let cubo = Cubo {
            colunas: vec![
                "competencia".into(),
                "municipio".into(),
                "causabas".into(),
                "sexo".into(),
            ],
            celulas: vec![
                (
                    vec!["202401".into(), "1200401".into(), "I21".into(), "1".into()],
                    6,
                ),
                (
                    vec!["202401".into(), "1200401".into(), "I21".into(), "2".into()],
                    5,
                ),
                (
                    vec!["202402".into(), "1200203".into(), "I21".into(), "1".into()],
                    7,
                ),
                (
                    vec!["202402".into(), "1200203".into(), "J18".into(), "1".into()],
                    9,
                ),
                (
                    vec!["202501".into(), "1200203".into(), "J18".into(), "1".into()],
                    50,
                ),
            ],
            registros: 77,
            sem_data_ou_municipio: 0,
            celulas_omitidas: 0,
            registros_omitidos: 0,
        };
        b.importar("sim", "DOAC.dbc", "x", &cubo).unwrap();
        b.importar("sinasc", "DNAC.dbc", "y", &cubo).unwrap();
        assert_eq!(
            b.obitos_por_categoria("202401", "202412").unwrap(),
            vec![("I21".to_string(), 18), ("J18".to_string(), 9)]
        );
    }
}
