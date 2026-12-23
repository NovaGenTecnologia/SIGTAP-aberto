//! Regras de cobrança dos procedimentos que um arquivo de remessa cita, para o cruzamento
//! da conferência pré-envio (`sa-validate`).
//!
//! Só lê o que o SIGTAP da competência diz; não interpreta. Tabela ou coluna ausente no ZIP
//! da competência vira "o SIGTAP não restringe" (o cruzamento correspondente não é feito).

use crate::cnes::ConsultaCnes;
use crate::producao::ConsultaProducao;
use crate::{Consulta, ErroConsulta, util};
use rusqlite::{Connection, types::Value};
use sa_core::Competencia;
use sa_validate::cnes::pares_do_arquivo;
use sa_validate::cruzamento::codigos_de_procedimento;
use sa_validate::{
    Leiaute, ReferenciaCnes, ReferenciaProducao, ReferenciaSigtap, Relatorio, UnidadeCnes,
    competencia_do_cabecalho, conferir_completo,
};
use std::collections::BTreeSet;

/// Coluna `(tabela, coluna)` ligada ao procedimento pela chave `co_procedimento`.
type Ligacao = (&'static str, &'static str);

pub(crate) fn ler_ligacao(
    conn: &Connection,
    seq: i64,
    presentes: &BTreeSet<String>,
    (tabela, coluna): Ligacao,
    codigos: &BTreeSet<String>,
    mut guardar: impl FnMut(&str, String),
) -> Result<(), ErroConsulta> {
    if !presentes.contains(tabela) {
        return Ok(());
    }
    let t = util::ident(tabela)?;
    let v = util::ident_vig(tabela)?;
    let c = util::ident(coluna)?;
    let mut st = conn.prepare(&format!(
        "SELECT t.co_procedimento, t.{c} FROM {t} t JOIN {v} v ON v.sa_id = t.sa_id
         WHERE v.vig_ini <= ?1 AND v.vig_fim >= ?1"
    ))?;
    let mut r = st.query([seq])?;
    while let Some(x) = r.next()? {
        let p: String = x.get(0)?;
        if codigos.contains(&p) {
            guardar(&p, util::texto(&x.get::<_, Value>(1)?).trim().to_string());
        }
    }
    Ok(())
}

fn meses(v: &Value) -> Option<u32> {
    let n = match v {
        Value::Integer(i) => *i,
        Value::Text(t) => t.trim().parse().ok()?,
        _ => return None,
    };
    // 9999 = "não se aplica" (sentinela oficial das colunas de idade).
    u32::try_from(n).ok().filter(|n| *n != 9999)
}

/// Regras de cobrança (instrumentos, CBO, CID, sexo, idade) dos `codigos` na competência.
/// Código ausente do resultado = não existe ou não está vigente na competência.
pub(crate) fn referencia(
    conn: &Connection,
    seq: i64,
    competencia: &str,
    codigos: &BTreeSet<String>,
) -> Result<ReferenciaSigtap, ErroConsulta> {
    let presentes: BTreeSet<String> = util::tabelas(conn, seq)?.into_iter().collect();
    let mut ref_ = ReferenciaSigtap {
        competencia: competencia.to_string(),
        ..Default::default()
    };
    if presentes.contains("tb_procedimento") {
        let mut st = conn.prepare(
            "SELECT t.co_procedimento, t.tp_sexo, t.vl_idade_minima, t.vl_idade_maxima, t.qt_maxima_execucao
             FROM tb_procedimento t JOIN tb_procedimento__vig v ON v.sa_id = t.sa_id
             WHERE v.vig_ini <= ?1 AND v.vig_fim >= ?1",
        )?;
        let mut r = st.query([seq])?;
        while let Some(x) = r.next()? {
            let cod: String = x.get(0)?;
            if !codigos.contains(&cod) {
                continue;
            }
            let sexo = util::texto(&x.get::<_, Value>(1)?);
            let p = ref_.procedimentos.entry(cod).or_default();
            p.sexo = match sexo.trim() {
                "M" => Some(b'M'),
                "F" => Some(b'F'),
                _ => None,
            };
            p.idade_min_meses = meses(&x.get::<_, Value>(2)?);
            p.idade_max_meses = meses(&x.get::<_, Value>(3)?);
            p.qt_maxima = meses(&x.get::<_, Value>(4)?);
        }
    }
    for (lig, destino) in [
        (("rl_procedimento_registro", "co_registro"), 0),
        (("rl_procedimento_ocupacao", "co_ocupacao"), 1),
        (("rl_procedimento_cid", "co_cid"), 2),
        (("rl_procedimento_detalhe", "co_detalhe"), 3),
    ] {
        let mut achados: Vec<(String, String)> = Vec::new();
        ler_ligacao(conn, seq, &presentes, lig, codigos, |p, v| {
            achados.push((p.to_string(), v));
        })?;
        for (p, v) in achados {
            if let Some(proc_) = ref_.procedimentos.get_mut(&p) {
                match destino {
                    0 => proc_.registros.insert(v),
                    1 => proc_.cbos.insert(v),
                    2 => proc_.cids.insert(v),
                    _ => proc_.atributos.insert(v),
                };
            }
        }
    }
    // Incompatibilidade (tp_compatibilidade = 2), só entre procedimentos citados no arquivo.
    if presentes.contains("rl_procedimento_compativel") {
        let mut st = conn.prepare(
            "SELECT t.co_procedimento_principal, t.co_registro_principal,
                    t.co_procedimento_compativel, t.co_registro_compativel, t.tp_compatibilidade,
                    t.qt_permitida
             FROM rl_procedimento_compativel t JOIN rl_procedimento_compativel__vig v ON v.sa_id = t.sa_id
             WHERE v.vig_ini <= ?1 AND v.vig_fim >= ?1",
        )?;
        let mut r = st.query([seq])?;
        while let Some(x) = r.next()? {
            let t = |i: usize| -> Result<String, ErroConsulta> {
                Ok(util::texto(&x.get::<_, Value>(i)?).trim().to_string())
            };
            let (a, ra, b, rb, tp) = (t(0)?, t(1)?, t(2)?, t(3)?, t(4)?);
            if tp == "2" && codigos.contains(&a) && codigos.contains(&b) {
                ref_.incompativeis
                    .insert((a.clone(), ra.clone(), b.clone(), rb.clone()));
                ref_.incompativeis
                    .insert((b.clone(), rb.clone(), a.clone(), ra.clone()));
            }
            // Quantidade permitida do compatível (0 = sem limite próprio); só os tipos 1 e 3,
            // que têm descrição oficial, e só no sentido principal → compatível.
            if (tp == "1" || tp == "3")
                && codigos.contains(&a)
                && codigos.contains(&b)
                && let Some(q) = t(5)?.parse::<u32>().ok().filter(|q| *q > 0)
            {
                let e = ref_.qt_permitida.entry((a, ra, b, rb)).or_insert(q);
                *e = (*e).max(q);
            }
        }
    }
    if presentes.contains("rl_excecao_compatibilidade") {
        let mut st = conn.prepare(
            "SELECT t.co_procedimento_principal, t.co_registro_principal,
                    t.co_procedimento_compativel, t.co_registro_compativel
             FROM rl_excecao_compatibilidade t JOIN rl_excecao_compatibilidade__vig v ON v.sa_id = t.sa_id
             WHERE v.vig_ini <= ?1 AND v.vig_fim >= ?1",
        )?;
        let mut r = st.query([seq])?;
        while let Some(x) = r.next()? {
            let t = |i: usize| -> Result<String, ErroConsulta> {
                Ok(util::texto(&x.get::<_, Value>(i)?).trim().to_string())
            };
            let (a, ra, b, rb) = (t(0)?, t(1)?, t(2)?, t(3)?);
            ref_.excecoes
                .insert((a.clone(), ra.clone(), b.clone(), rb.clone()));
            ref_.excecoes.insert((b, rb, a, ra));
        }
    }
    Ok(ref_)
}

/// Tipo de arquivo de faturamento que a conferência entende.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoRemessa {
    Bpa,
    Apac,
    Raas,
    /// CIHA (atendimentos não SUS): só estrutura, sem cruzamento com SIGTAP nem CNES.
    Ciha,
}

impl TipoRemessa {
    /// Reconhece pelo cabeçalho (`#BPA#`, `#APAC` ou `#RAS#`; CIHA: tipo 1 e CNES) na primeira linha.
    pub fn detectar(dados: &[u8]) -> Option<TipoRemessa> {
        let ini = dados.get(..8)?;
        if sa_validate::parece_ciha(ini) {
            return Some(TipoRemessa::Ciha);
        }
        if ini.starts_with(b"01#BPA#") {
            Some(TipoRemessa::Bpa)
        } else if ini.starts_with(b"01#APAC") {
            Some(TipoRemessa::Apac)
        } else if ini.starts_with(b"01#RAS#") {
            Some(TipoRemessa::Raas)
        } else {
            None
        }
    }

    pub fn de_texto(t: &str) -> Option<TipoRemessa> {
        match t.to_lowercase().as_str() {
            "bpa" => Some(TipoRemessa::Bpa),
            "apac" => Some(TipoRemessa::Apac),
            "raas" => Some(TipoRemessa::Raas),
            "ciha" => Some(TipoRemessa::Ciha),
            _ => None,
        }
    }

    /// Leiaute do tipo; a CIHA tem leiaute próprio (`sa_validate::LeiauteCiha`) e devolve `None`.
    pub fn leiaute(self) -> Option<Leiaute> {
        match self {
            TipoRemessa::Bpa => Some(Leiaute::bpa()),
            TipoRemessa::Apac => Some(Leiaute::apac()),
            TipoRemessa::Raas => Some(Leiaute::raas()),
            TipoRemessa::Ciha => None,
        }
    }
}

/// Confere um arquivo de remessa e, havendo o SIGTAP da competência do arquivo carregado,
/// cruza com ele. Sem consulta (ou sem a competência), o relatório avisa com `SIG-000`.
pub fn conferir_remessa(q: Option<&Consulta>, tipo: TipoRemessa, dados: &[u8]) -> Relatorio {
    conferir_remessa_com_cnes(q, &[], tipo, dados)
}

/// Comparação de duas remessas do mesmo tipo (antes e depois de uma correção): o que a
/// conferência resolveu, criou e manteve, mais a diferença de valor SIGTAP (BPA e APAC com as
/// competências carregadas). Núcleo único do comando `comparar-remessas` e da tela.
pub struct ComparacaoDeRemessas {
    pub antes: Relatorio,
    pub depois: Relatorio,
    pub comparacao: sa_validate::Comparacao,
    pub valor: Option<crate::simulador::DiferencaDeValor>,
}

/// Confere as duas remessas e as compara. O valor usa `valorizar_remessa`, a mesma conta da
/// conferência, para herdar qualquer correção feita nela.
pub fn comparar_remessas(
    q: Option<&Consulta>,
    cnes: &[ConsultaCnes],
    producao: &[ConsultaProducao],
    tipo: TipoRemessa,
    antes: &[u8],
    depois: &[u8],
) -> ComparacaoDeRemessas {
    let ra = conferir_remessa_completa(q, cnes, producao, tipo, antes);
    let rd = conferir_remessa_completa(q, cnes, producao, tipo, depois);
    let comparacao = ra.comparar(&rd);
    let valor = q.and_then(|q| {
        let a = q.valorizar_remessa(tipo, antes).ok()?;
        let d = q.valorizar_remessa(tipo, depois).ok()?;
        Some(a.diferenca(&d))
    });
    ComparacaoDeRemessas {
        antes: ra,
        depois: rd,
        comparacao,
        valor,
    }
}

/// Como [`conferir_remessa`], cruzando também com os bancos do CNES (um por UF) em `cnes`.
/// Sem banco de CNES, o relatório avisa com `CNE-000`. O CNES só é cruzado quando o SIGTAP da
/// competência do arquivo está carregado (a aptidão depende dele).
pub fn conferir_remessa_com_cnes(
    q: Option<&Consulta>,
    cnes: &[ConsultaCnes],
    tipo: TipoRemessa,
    dados: &[u8],
) -> Relatorio {
    conferir_remessa_completa(q, cnes, &[], tipo, dados)
}

/// Como [`conferir_remessa_com_cnes`], avisando também (`PRO-000` e `PRO-001`, só informação) o
/// procedimento que a unidade não produziu nos meses de SIA carregados antes da competência do
/// arquivo. `producao` são os bancos de produção por UF; vazio = o relatório avisa com `PRO-000`
/// que essa checagem não foi feita.
pub fn conferir_remessa_completa(
    q: Option<&Consulta>,
    cnes: &[ConsultaCnes],
    producao: &[ConsultaProducao],
    tipo: TipoRemessa,
    dados: &[u8],
) -> Relatorio {
    let Some(leiaute) = tipo.leiaute() else {
        // CIHA: só estrutura (a conferência não cruza com SIGTAP nem CNES).
        return sa_validate::conferir_ciha(dados);
    };
    let comp =
        competencia_do_cabecalho(&leiaute, dados).and_then(|c| Competencia::de_texto(&c).ok());
    let referencia = match (q, comp) {
        (Some(q), Some(c)) if q.tem_competencia(c) => {
            let codigos = codigos_de_procedimento(&leiaute, dados);
            q.referencia_para_conferencia(c, &codigos).ok()
        }
        _ => None,
    };
    let ref_cnes = match (q, comp) {
        (Some(q), Some(c)) if !cnes.is_empty() && q.tem_competencia(c) => {
            Some(referencia_cnes(q, c, cnes, &leiaute, dados))
        }
        _ => None,
    };
    let ref_producao = match (producao.is_empty(), comp) {
        (false, Some(c)) => Some(referencia_producao(
            producao,
            &c.to_string(),
            &leiaute,
            dados,
        )),
        _ => None,
    };
    conferir_completo(
        &leiaute,
        dados,
        referencia.as_ref(),
        ref_cnes.as_ref(),
        ref_producao.as_ref(),
    )
}

/// Procura cada CNES do arquivo nos bancos de produção por UF (o primeiro com produção da
/// unidade na janela vale).
fn referencia_producao(
    bancos: &[ConsultaProducao],
    competencia: &str,
    leiaute: &Leiaute,
    dados: &[u8],
) -> ReferenciaProducao {
    let (mut faltam, _) = pares_do_arquivo(leiaute, dados);
    let mut ref_ = ReferenciaProducao::default();
    for b in bancos {
        if faltam.is_empty() {
            break;
        }
        if let Ok(achadas) = b.historico_das_unidades(competencia, &faltam) {
            for (c, h) in achadas {
                faltam.remove(&c);
                ref_.unidades.insert(c, h);
            }
        }
    }
    ref_
}

/// Procura cada CNES do arquivo nos bancos por UF e avalia a aptidão de cada par
/// (CNES, procedimento). Aptidão não avaliada (CNES sem habilitações ou serviços carregados)
/// fica de fora, para não gerar falso alerta.
fn referencia_cnes(
    q: &Consulta,
    comp: Competencia,
    bancos: &[ConsultaCnes],
    leiaute: &Leiaute,
    dados: &[u8],
) -> ReferenciaCnes {
    let (codigos, pares) = pares_do_arquivo(leiaute, dados);
    let mut ref_ = ReferenciaCnes::default();
    for c in &codigos {
        for b in bancos {
            if !b.tem_estabelecimento(c) {
                continue;
            }
            let mut u = UnidadeCnes {
                cbos: b.cbos_da_unidade(c).ok().flatten(),
                ..Default::default()
            };
            for (pc, p) in &pares {
                if pc != c {
                    continue;
                }
                if let Ok(Some(a)) = b.aptidao(q, comp, p, c)
                    && !a.avisos.iter().any(|v| v.contains("não foram carregad"))
                {
                    u.aptidao.insert(p.clone(), a.apta);
                }
            }
            if ref_.competencia.is_empty() {
                ref_.competencia = b.competencia_dos_estabelecimentos();
            }
            ref_.unidades.insert(c.clone(), u);
            break;
        }
    }
    ref_
}

impl Consulta {
    /// O que o SIGTAP da competência diz de cada procedimento em `codigos` (10 dígitos), para
    /// o cruzamento da conferência pré-envio. A competência precisa estar carregada.
    pub fn referencia_para_conferencia(
        &self,
        comp: Competencia,
        codigos: &BTreeSet<String>,
    ) -> Result<ReferenciaSigtap, ErroConsulta> {
        let seq = self.exigir(comp)?;
        referencia(self.conn(), seq, &comp.to_string(), codigos)
    }

    /// `true` se a competência está carregada (o cruzamento só vale nela).
    pub fn tem_competencia(&self, comp: Competencia) -> bool {
        self.exigir(comp).is_ok()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn banco() -> Connection {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch(
            "CREATE TABLE sa_tabela(seq INTEGER, tabela TEXT);
             CREATE TABLE tb_procedimento(sa_id INTEGER, co_procedimento TEXT, tp_sexo TEXT, vl_idade_minima INTEGER, vl_idade_maxima INTEGER, qt_maxima_execucao INTEGER);
             CREATE TABLE tb_procedimento__vig(sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);
             CREATE TABLE rl_procedimento_registro(sa_id INTEGER, co_procedimento TEXT, co_registro TEXT);
             CREATE TABLE rl_procedimento_registro__vig(sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);
             CREATE TABLE rl_procedimento_cid(sa_id INTEGER, co_procedimento TEXT, co_cid TEXT);
             CREATE TABLE rl_procedimento_cid__vig(sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);
             INSERT INTO sa_tabela VALUES (5,'tb_procedimento'),(5,'rl_procedimento_registro'),(5,'rl_procedimento_cid');
             -- 0001 vigente de 3 a 9; 0002 vigente só até 4; 0003 fora do arquivo.
             INSERT INTO tb_procedimento VALUES (1,'0000000001','F',120,9999,3),(2,'0000000002','I',9999,9999,9999),(3,'0000000003','M',0,0,9999);
             INSERT INTO tb_procedimento__vig VALUES (1,3,9),(2,1,4),(3,1,9);
             INSERT INTO rl_procedimento_registro VALUES (1,'0000000001','01'),(2,'0000000001','02'),(3,'0000000001','06');
             INSERT INTO rl_procedimento_registro__vig VALUES (1,3,9),(2,3,9),(3,1,2);
             INSERT INTO rl_procedimento_cid VALUES (1,'0000000001','A000');
             INSERT INTO rl_procedimento_cid__vig VALUES (1,3,9);",
        )
        .unwrap();
        c
    }

    #[test]
    fn comparar_remessas_sem_consulta_nao_valoriza_e_compara_achados() {
        let ruim = b"01#BPA#202608";
        let r = comparar_remessas(None, &[], &[], TipoRemessa::Bpa, ruim, ruim);
        assert!(r.valor.is_none(), "sem SIGTAP não há valor");
        assert!(r.comparacao.resolvidos.is_empty() && r.comparacao.novos.is_empty());
        assert!(
            !r.comparacao.persistem.is_empty(),
            "o mesmo problema continua nos dois"
        );
        // Arquivo vazio depois: tudo o que havia antes é resolvido ou muda; nada some em silêncio.
        let r2 = comparar_remessas(None, &[], &[], TipoRemessa::Bpa, ruim, b"");
        let total = r2.comparacao.resolvidos.len()
            + r2.comparacao.novos.len()
            + r2.comparacao.persistem.len();
        assert!(total > 0);
    }

    #[test]
    fn tipo_pelo_cabecalho_e_sem_consulta_avisa() {
        assert_eq!(
            TipoRemessa::detectar(b"01#BPA#202608"),
            Some(TipoRemessa::Bpa)
        );
        assert_eq!(
            TipoRemessa::detectar(b"01#APAC202608"),
            Some(TipoRemessa::Apac)
        );
        assert_eq!(
            TipoRemessa::detectar(b"01#RAS#202608"),
            Some(TipoRemessa::Raas)
        );
        assert_eq!(TipoRemessa::de_texto("raas"), Some(TipoRemessa::Raas));
        assert_eq!(
            TipoRemessa::detectar(b"112345671.0.4.2"),
            Some(TipoRemessa::Ciha)
        );
        assert_eq!(TipoRemessa::de_texto("CIHA"), Some(TipoRemessa::Ciha));
        assert_eq!(TipoRemessa::detectar(b"02outra"), None);
        assert_eq!(TipoRemessa::de_texto("APAC"), Some(TipoRemessa::Apac));
        let r = conferir_remessa(None, TipoRemessa::Bpa, b"01#BPA#202608\r\n");
        assert!(r.achados.iter().any(|a| a.regra == "SIG-000"));
    }

    #[test]
    fn so_vigentes_na_competencia_e_so_os_citados() {
        let c = banco();
        let cod: BTreeSet<String> = ["0000000001".to_string(), "0000000002".to_string()].into();
        let r = referencia(&c, 5, "202608", &cod).unwrap();
        assert_eq!(r.procedimentos.len(), 1, "0000000002 não vigora em 5");
        let p = &r.procedimentos["0000000001"];
        assert_eq!(p.sexo, Some(b'F'));
        assert_eq!(p.idade_min_meses, Some(120));
        assert_eq!(p.idade_max_meses, None, "9999 = não se aplica");
        assert_eq!(p.qt_maxima, Some(3));
        assert_eq!(
            p.registros.iter().cloned().collect::<Vec<_>>(),
            ["01", "02"],
            "o registro 06 acabou na sequência 2"
        );
        assert!(p.cbos.is_empty(), "tabela ausente do ZIP = sem restrição");
        assert_eq!(p.cids.iter().cloned().collect::<Vec<_>>(), ["A000"]);
    }
}
