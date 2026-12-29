//! Revisão humana do mapa TUSS × SIGTAP: a lógica por trás da tela de revisão.
//!
//! Cada código TUSS vigente está em um de três estados: **mapeado** (tem pelo menos um par no
//! mapa), **sem equivalente** (a revisão concluiu que não existe procedimento SIGTAP
//! correspondente) ou **pendente**. Só a pessoa transforma sugestão em par; a sugestão
//! automática (texto + grupo) é ponto de partida.

use crate::votos::{EstadoConsenso, LinhaConsenso};
use crate::{
    Candidato, Indice, Par, TermoTuss, ler_mapa, palavras, so_digitos, subgrupos_do_grupo,
};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

pub const CABECALHO_SEM: &str = "co_tuss;origem;data";
/// Origem gravada nos pares e marcas feitos pela tela.
pub const ORIGEM_REVISAO: &str = "revisao-manual";

/// Código TUSS marcado como "sem equivalente no SIGTAP".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemEquivalente {
    pub tuss: String,
    pub origem: String,
    pub data: String,
}

pub fn ler_sem_equivalente(texto: &str) -> Result<Vec<SemEquivalente>, String> {
    let mut linhas = texto.lines();
    match linhas.next() {
        Some(c) if c.trim_end_matches('\r') == CABECALHO_SEM => {}
        _ => {
            return Err(format!(
                "o arquivo deve começar com o cabeçalho \"{CABECALHO_SEM}\"."
            ));
        }
    }
    let mut v = Vec::new();
    let mut vistos = HashSet::new();
    for (i, l) in linhas.enumerate() {
        let l = l.trim_end_matches('\r');
        if l.is_empty() {
            continue;
        }
        let n = i + 2;
        let c: Vec<&str> = l.split(';').collect();
        if c.len() != 3 || !so_digitos(c[0], 8) || c[1].is_empty() || !crate::data_valida(c[2]) {
            return Err(format!(
                "linha {n} dos sem-equivalente: esperava código TUSS de 8 dígitos;origem;AAAA-MM-DD."
            ));
        }
        if !vistos.insert(c[0].to_string()) {
            return Err(format!("linha {n} dos sem-equivalente: código repetido."));
        }
        v.push(SemEquivalente {
            tuss: c[0].into(),
            origem: c[1].into(),
            data: c[2].into(),
        });
    }
    Ok(v)
}

pub fn texto_sem_equivalente(s: &[SemEquivalente]) -> String {
    let mut t = format!("{CABECALHO_SEM}\n");
    for x in s {
        t.push_str(&format!("{};{};{}\n", x.tuss, x.origem, x.data));
    }
    t
}

pub fn texto_mapa(m: &[Par]) -> String {
    let mut t = format!("{}\n", crate::CABECALHO);
    for p in m {
        t.push_str(&p.linha());
        t.push('\n');
    }
    t
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Situacao {
    Pendente,
    Mapeado,
    SemEquivalente,
}

#[derive(Debug, Clone, Serialize)]
pub struct ParVisto {
    pub sigtap: String,
    /// Nome vigente no SIGTAP; `None` quando o código não está vigente (ou o SIGTAP não foi carregado).
    pub nome: Option<String>,
    pub grau: Option<u8>,
    pub origem: String,
    pub data: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ParDoSigtap {
    pub tuss: String,
    /// Termo na TUSS 22 vigente instalada; `None` quando a TUSS não foi baixada ou o código não está vigente.
    pub termo: Option<String>,
    pub grau: Option<u8>,
    pub origem: String,
    pub data: String,
    /// Mesmo sentido de `Linha::fora_da_versao`.
    pub fora_da_versao: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Linha {
    pub codigo: String,
    pub termo: String,
    pub situacao: Situacao,
    pub pares: Vec<ParVisto>,
    pub marca: Option<(String, String)>,
    /// Com a TUSS baixada: o código não está vigente nela (saiu da tabela ou foi encerrado). O par
    /// continua no mapa; a tela só avisa. Sem a TUSS baixada, sempre `false` (não dá para saber).
    pub fora_da_versao: bool,
    /// A comunidade escolheu outro procedimento que os do mapa de trabalho. Só aviso: o mapa da
    /// pessoa não muda sozinho.
    pub comunidade: Option<Sugestao>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Sugestao {
    pub sigtap: String,
    pub nome: Option<String>,
    /// "comunidade" ou "divergente-ans".
    pub estado: String,
    pub usuarios: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Resumo {
    pub vigentes: usize,
    pub mapeados: usize,
    pub sem_equivalente: usize,
    pub pendentes: usize,
    pub pares: usize,
}

pub struct Revisao {
    termos: Vec<TermoTuss>,
    mapa: Vec<Par>,
    sem: Vec<SemEquivalente>,
    nomes: HashMap<String, String>,
    indice: Option<Indice>,
    consenso: HashMap<String, LinhaConsenso>,
}

impl Revisao {
    /// `termos`: a TUSS 22 lida; só os vigentes entram na revisão.
    pub fn novo(termos: Vec<TermoTuss>, mapa: Vec<Par>, sem: Vec<SemEquivalente>) -> Self {
        let termos = termos
            .into_iter()
            .filter(|t| t.fim_vigencia.is_none())
            .collect();
        Self {
            termos,
            mapa,
            sem,
            nomes: HashMap::new(),
            indice: None,
            consenso: HashMap::new(),
        }
    }

    /// Consenso da comunidade (arquivo já conferido): habilita "a comunidade sugere outro".
    pub fn com_consenso(mut self, c: Vec<LinhaConsenso>) -> Self {
        self.consenso = c.into_iter().map(|l| (l.tuss.clone(), l)).collect();
        self
    }

    /// Procedimentos vigentes do SIGTAP (código, nome): habilita candidatos e a conferência dos códigos aceitos.
    pub fn com_sigtap(mut self, procs: &[(String, String)]) -> Self {
        self.nomes = procs.iter().cloned().collect();
        self.indice = Some(Indice::novo(procs));
        self
    }

    pub fn tem_sigtap(&self) -> bool {
        self.indice.is_some()
    }
    pub fn mapa(&self) -> &[Par] {
        &self.mapa
    }
    pub fn sem_equivalente(&self) -> &[SemEquivalente] {
        &self.sem
    }

    pub fn situacao(&self, cod: &str) -> Situacao {
        if self.mapa.iter().any(|p| p.tuss == cod) {
            Situacao::Mapeado
        } else if self.sem.iter().any(|s| s.tuss == cod) {
            Situacao::SemEquivalente
        } else {
            Situacao::Pendente
        }
    }

    pub fn resumo(&self) -> Resumo {
        let com_par: HashSet<&str> = self.mapa.iter().map(|p| p.tuss.as_str()).collect();
        let com_marca: HashSet<&str> = self.sem.iter().map(|s| s.tuss.as_str()).collect();
        let mapeados = self
            .termos
            .iter()
            .filter(|t| com_par.contains(t.codigo.as_str()))
            .count();
        let sem = self
            .termos
            .iter()
            .filter(|t| {
                !com_par.contains(t.codigo.as_str()) && com_marca.contains(t.codigo.as_str())
            })
            .count();
        Resumo {
            vigentes: self.termos.len(),
            mapeados,
            sem_equivalente: sem,
            pendentes: self.termos.len() - mapeados - sem,
            pares: self.mapa.len(),
        }
    }

    fn fora_da_versao(&self, cod: &str) -> bool {
        !self.termos.is_empty() && !self.termos.iter().any(|t| t.codigo == cod)
    }

    fn sugestao(&self, codigo: &str) -> Option<Sugestao> {
        let c = self.consenso.get(codigo)?;
        if c.estado == EstadoConsenso::Confirmado
            || self
                .mapa
                .iter()
                .any(|p| p.tuss == codigo && p.sigtap == c.sigtap)
        {
            return None;
        }
        Some(Sugestao {
            sigtap: c.sigtap.clone(),
            nome: self.nomes.get(&c.sigtap).cloned(),
            estado: c.estado.rotulo().into(),
            usuarios: c.usuarios,
        })
    }

    fn linha(&self, t: &TermoTuss) -> Linha {
        self.linha_de(&t.codigo, &t.termo)
    }

    fn linha_de(&self, codigo: &str, termo: &str) -> Linha {
        let pares = self
            .mapa
            .iter()
            .filter(|p| p.tuss == codigo)
            .map(|p| ParVisto {
                sigtap: p.sigtap.clone(),
                nome: self.nomes.get(&p.sigtap).cloned(),
                grau: p.grau,
                origem: p.origem.clone(),
                data: p.data.clone(),
            })
            .collect();
        Linha {
            codigo: codigo.to_string(),
            termo: termo.to_string(),
            situacao: self.situacao(codigo),
            fora_da_versao: self.fora_da_versao(codigo),
            comunidade: self.sugestao(codigo),
            pares,
            marca: self
                .sem
                .iter()
                .find(|s| s.tuss == codigo)
                .map(|s| (s.origem.clone(), s.data.clone())),
        }
    }

    /// Uma página da fila: `situacao` filtra o estado; `busca` casa com o código (prefixo) ou
    /// com todas as palavras do termo, sem acento. Devolve (total, página).
    pub fn listar(
        &self,
        situacao: Situacao,
        busca: &str,
        deslocamento: usize,
        limite: usize,
    ) -> (usize, Vec<Linha>) {
        let b = busca.trim();
        let por_codigo = !b.is_empty() && b.bytes().all(|c| c.is_ascii_digit());
        let pal = palavras(b);
        let casa = |t: &TermoTuss| {
            b.is_empty()
                || if por_codigo {
                    t.codigo.starts_with(b)
                } else {
                    palavras(&t.termo).is_superset(&pal)
                }
        };
        let achados: Vec<&TermoTuss> = self
            .termos
            .iter()
            .filter(|t| self.situacao(&t.codigo) == situacao && casa(t))
            .collect();
        let total = achados.len();
        let v = achados
            .into_iter()
            .skip(deslocamento)
            .take(limite)
            .map(|t| self.linha(t))
            .collect();
        (total, v)
    }

    /// Consulta de um item TUSS em qualquer situação. Dígitos: código por prefixo (inclui códigos que só
    /// existem no mapa, com termo vazio quando a TUSS não foi baixada); texto: todas as palavras do termo.
    /// Busca vazia não devolve nada. Devolve (total, até `limite` linhas em ordem de código).
    pub fn consultar(&self, busca: &str, limite: usize) -> (usize, Vec<Linha>) {
        let b = busca.trim();
        if b.is_empty() {
            return (0, Vec::new());
        }
        let mut achados: std::collections::BTreeMap<&str, &str> = std::collections::BTreeMap::new();
        if b.bytes().all(|c| c.is_ascii_digit()) {
            for t in self.termos.iter().filter(|t| t.codigo.starts_with(b)) {
                achados.insert(&t.codigo, &t.termo);
            }
            let soltos = self
                .mapa
                .iter()
                .map(|p| p.tuss.as_str())
                .chain(self.sem.iter().map(|s| s.tuss.as_str()));
            for c in soltos.filter(|c| c.starts_with(b)) {
                achados.entry(c).or_insert("");
            }
        } else {
            let pal = palavras(b);
            for t in self
                .termos
                .iter()
                .filter(|t| palavras(&t.termo).is_superset(&pal))
            {
                achados.insert(&t.codigo, &t.termo);
            }
        }
        let total = achados.len();
        let v = achados
            .into_iter()
            .take(limite)
            .map(|(c, t)| self.linha_de(c, t))
            .collect();
        (total, v)
    }

    /// Ligações dos códigos TUSS (código, citações) citados em um arquivo, com o mapa de trabalho
    /// (revisões da pessoa incluídas), os códigos sem equivalente e os nomes do SIGTAP carregado.
    pub fn ligar_codigos(&self, codigos: &[(String, usize)]) -> Vec<crate::ligacoes::Ligacao> {
        let nomes: std::collections::HashMap<String, String> = self
            .mapa
            .iter()
            .filter(|p| codigos.iter().any(|c| c.0 == p.tuss))
            .filter_map(|p| {
                let n = self.indice.as_ref()?.nome(&p.sigtap)?;
                Some((p.sigtap.clone(), n.to_string()))
            })
            .collect();
        let sem: Vec<String> = self.sem.iter().map(|s| s.tuss.clone()).collect();
        crate::ligacoes::ligar(codigos, &self.mapa, &sem, &nomes)
    }

    /// Códigos TUSS ligados a um procedimento do SIGTAP (sentido SIGTAP → TUSS), com origem, grau e data.
    pub fn pares_do_sigtap(&self, sigtap: &str) -> Vec<ParDoSigtap> {
        let mut v: Vec<ParDoSigtap> = self
            .mapa
            .iter()
            .filter(|p| p.sigtap == sigtap)
            .map(|p| ParDoSigtap {
                tuss: p.tuss.clone(),
                termo: self
                    .termos
                    .iter()
                    .find(|t| t.codigo == p.tuss)
                    .map(|t| t.termo.clone()),
                grau: p.grau,
                origem: p.origem.clone(),
                data: p.data.clone(),
                fora_da_versao: self.fora_da_versao(&p.tuss),
            })
            .collect();
        v.sort_by(|a, b| a.tuss.cmp(&b.tuss));
        v
    }

    fn termo(&self, cod: &str) -> Result<&TermoTuss, String> {
        self.termos.iter().find(|t| t.codigo == cod).ok_or_else(|| {
            format!("O código TUSS {cod} não está na tabela TUSS 22 vigente instalada.")
        })
    }

    /// Sugestões automáticas para um código (ponto de partida, nunca decisão).
    pub fn candidatos(&self, cod: &str, k: usize) -> Result<Vec<Candidato>, String> {
        let t = self.termo(cod)?;
        let ix = self
            .indice
            .as_ref()
            .ok_or("Carregue o SIGTAP (aba Dados) para ver sugestões de procedimentos.")?;
        let sub = subgrupos_do_grupo(&self.mapa, cod, 6);
        Ok(ix.candidatos(&t.termo, sub.as_ref(), k))
    }

    /// Nome vigente de um código SIGTAP (para a busca manual na tela).
    pub fn buscar_sigtap(&self, busca: &str, k: usize) -> Vec<Candidato> {
        let Some(ix) = self.indice.as_ref() else {
            return Vec::new();
        };
        let b = busca.trim();
        if !b.is_empty() && b.bytes().all(|c| c.is_ascii_digit()) {
            let mut v: Vec<Candidato> = self
                .nomes
                .iter()
                .filter(|(c, _)| c.starts_with(b))
                .map(|(c, n)| Candidato {
                    sigtap: c.clone(),
                    nome: n.clone(),
                    pontuacao: 1.0,
                })
                .collect();
            v.sort_by(|a, b| a.sigtap.cmp(&b.sigtap));
            v.truncate(k);
            return v;
        }
        ix.candidatos(b, None, k)
    }

    /// Aceita um par. O código SIGTAP precisa estar vigente (quando o SIGTAP está carregado).
    pub fn aceitar(
        &mut self,
        tuss: &str,
        sigtap: &str,
        grau: Option<u8>,
        hoje: &str,
    ) -> Result<(), String> {
        self.termo(tuss)?;
        if !so_digitos(sigtap, 10) {
            return Err("O código SIGTAP deve ter 10 dígitos.".into());
        }
        if grau.is_some_and(|g| !(1..=5).contains(&g)) {
            return Err("O grau de equivalência vai de 1 a 5.".into());
        }
        if self.tem_sigtap() && !self.nomes.contains_key(sigtap) {
            return Err(format!(
                "O procedimento {sigtap} não está vigente no SIGTAP carregado."
            ));
        }
        if self
            .mapa
            .iter()
            .any(|p| p.tuss == tuss && p.sigtap == sigtap)
        {
            return Err("Esse par já está no mapa.".into());
        }
        self.sem.retain(|s| s.tuss != tuss);
        self.mapa.push(Par {
            tuss: tuss.into(),
            sigtap: sigtap.into(),
            grau,
            origem: ORIGEM_REVISAO.into(),
            data: hoje.into(),
        });
        Ok(())
    }

    /// Tira um par (inclusive os da ANS 2017): o código volta a pendente se for o único.
    pub fn remover_par(&mut self, tuss: &str, sigtap: &str) -> Result<(), String> {
        let antes = self.mapa.len();
        self.mapa
            .retain(|p| !(p.tuss == tuss && p.sigtap == sigtap));
        if self.mapa.len() == antes {
            return Err("Esse par não está no mapa.".into());
        }
        Ok(())
    }

    /// Marca (ou desmarca) "sem equivalente". Com pares no mapa, recusa: remova os pares antes.
    pub fn marcar_sem_equivalente(
        &mut self,
        tuss: &str,
        marcar: bool,
        hoje: &str,
    ) -> Result<(), String> {
        self.termo(tuss)?;
        if marcar {
            if self.mapa.iter().any(|p| p.tuss == tuss) {
                return Err("Esse código já tem par no mapa. Remova os pares antes de marcar \"sem equivalente\".".into());
            }
            if !self.sem.iter().any(|s| s.tuss == tuss) {
                self.sem.push(SemEquivalente {
                    tuss: tuss.into(),
                    origem: ORIGEM_REVISAO.into(),
                    data: hoje.into(),
                });
            }
        } else {
            self.sem.retain(|s| s.tuss != tuss);
        }
        Ok(())
    }

    /// Confere o mapa antes de gravar (nunca grava mapa inválido).
    pub fn conferir(&self) -> Result<(), String> {
        ler_mapa(&texto_mapa(&self.mapa)).map(|_| ())?;
        ler_sem_equivalente(&texto_sem_equivalente(&self.sem)).map(|_| ())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn termo(c: &str, t: &str, fim: Option<&str>) -> TermoTuss {
        TermoTuss {
            codigo: c.into(),
            termo: t.into(),
            fim_vigencia: fim.map(Into::into),
        }
    }
    fn rev() -> Revisao {
        let termos = vec![
            termo("10101012", "Consulta em consultório", None),
            termo("10101039", "Consulta em pronto socorro", None),
            termo("10101047", "Consulta antiga", Some("2020-01-01")),
            termo("20101015", "Radiografia de tórax", None),
        ];
        let mapa = ler_mapa(
            "co_tuss;co_sigtap;grau;origem;data\n10101012;0301010072;3;ans-2017;2017-04-01\n",
        )
        .unwrap();
        Revisao::novo(termos, mapa, vec![]).com_sigtap(&[
            (
                "0301010072".into(),
                "CONSULTA MEDICA EM ATENCAO ESPECIALIZADA".into(),
            ),
            (
                "0301060029".into(),
                "ATENDIMENTO DE URGENCIA EM ATENCAO ESPECIALIZADA".into(),
            ),
            ("0204030153".into(), "RADIOGRAFIA DE TORAX (PA)".into()),
        ])
    }

    #[test]
    fn comunidade_sugere_outro_sem_mexer_no_mapa() {
        let c = |sig: &str, e| LinhaConsenso {
            tuss: "10101012".into(),
            sigtap: sig.into(),
            estado: e,
            usuarios: 9,
        };
        // consenso diferente do par do mapa: aparece como sugestão
        let r = rev().com_consenso(vec![c("0301060029", EstadoConsenso::Comunidade)]);
        let l = &r.consultar("10101012", 5).1[0];
        let s = l.comunidade.as_ref().unwrap();
        assert_eq!(
            (s.sigtap.as_str(), s.estado.as_str(), s.usuarios),
            ("0301060029", "comunidade", 9)
        );
        assert!(s.nome.as_deref().unwrap().contains("URGENCIA"));
        assert_eq!(l.pares[0].sigtap, "0301010072", "o mapa continua igual");
        // consenso igual ao par do mapa, ou só "confirmado": nada a mostrar
        let r = rev().com_consenso(vec![c("0301010072", EstadoConsenso::Comunidade)]);
        assert!(r.consultar("10101012", 5).1[0].comunidade.is_none());
        let r = rev().com_consenso(vec![c("0301060029", EstadoConsenso::Confirmado)]);
        assert!(r.consultar("10101012", 5).1[0].comunidade.is_none());
        // sem consenso: nada
        assert!(rev().consultar("10101012", 5).1[0].comunidade.is_none());
    }

    #[test]
    fn ligar_codigos_usa_mapa_de_trabalho_e_sem_equivalente() {
        let mapa = ler_mapa(
            "co_tuss;co_sigtap;grau;origem;data\n10101012;0301010072;;similaridade-v1;2026-12-23\n",
        )
        .unwrap();
        let sem = vec![SemEquivalente {
            tuss: "40000000".into(),
            origem: "x".into(),
            data: "2026-12-23".into(),
        }];
        let r = Revisao::novo(Vec::new(), mapa, sem)
            .com_sigtap(&[("0301010072".to_string(), "CONSULTA".to_string())]);
        let l = r.ligar_codigos(&[("10101012".into(), 1), ("40000000".into(), 1)]);
        assert!(
            matches!(&l[0].situacao, crate::ligacoes::Situacao::Ligado(v) if v[0].nome.as_deref() == Some("CONSULTA"))
        );
        assert_eq!(l[1].situacao, crate::ligacoes::Situacao::SemEquivalente);
    }

    #[test]
    fn consulta_por_codigo_texto_e_sentido_inverso() {
        let r = rev();
        assert!(!r.pares_do_sigtap("0301010072")[0].fora_da_versao);
        let (n, v) = r.consultar("10101012", 10);
        assert_eq!((n, v.len()), (1, 1));
        assert_eq!(v[0].pares[0].sigtap, "0301010072");
        assert_eq!(v[0].pares[0].origem, "ans-2017");
        let (n, v) = r.consultar("consulta consultorio", 10);
        assert_eq!((n, v[0].codigo.as_str()), (1, "10101012"));
        // sem par: aparece como pendente, sem presumir equivalente
        let (_, v) = r.consultar("20101015", 10);
        assert_eq!(v[0].situacao, Situacao::Pendente);
        assert!(v[0].pares.is_empty());
        assert_eq!(r.consultar("  ", 10).0, 0);
        let p = r.pares_do_sigtap("0301010072");
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].tuss, "10101012");
        assert_eq!(p[0].termo.as_deref(), Some("Consulta em consultório"));
        assert_eq!(p[0].grau, Some(3));
        assert!(r.pares_do_sigtap("0204030153").is_empty());
    }

    #[test]
    fn consulta_sem_planilha_acha_codigo_so_do_mapa() {
        let mapa = ler_mapa(
            "co_tuss;co_sigtap;grau;origem;data\n10101012;0301010072;;similaridade-v1;2026-12-23\n",
        )
        .unwrap();
        let r = Revisao::novo(vec![], mapa.clone(), vec![]);
        let (n, v) = r.consultar("1010", 10);
        assert_eq!((n, v[0].termo.as_str()), (1, ""));
        assert!(!v[0].fora_da_versao, "sem TUSS baixada não dá para saber");
        // TUSS baixada sem o código do mapa: o par fica, marcado como fora da versão
        let r2 = Revisao::novo(vec![termo("20101015", "Radiografia", None)], mapa, vec![]);
        assert!(r2.consultar("10101012", 10).1[0].fora_da_versao);
        assert!(r2.pares_do_sigtap("0301010072")[0].fora_da_versao);
        assert_eq!(v[0].pares[0].grau, None);
        assert_eq!(r.pares_do_sigtap("0301010072")[0].termo, None);
    }

    #[test]
    fn resumo_conta_so_vigentes() {
        let r = rev();
        assert_eq!(
            r.resumo(),
            Resumo {
                vigentes: 3,
                mapeados: 1,
                sem_equivalente: 0,
                pendentes: 2,
                pares: 1
            }
        );
    }

    #[test]
    fn lista_por_situacao_e_busca() {
        let r = rev();
        let (n, v) = r.listar(Situacao::Pendente, "", 0, 10);
        assert_eq!((n, v.len()), (2, 2));
        let (n, v) = r.listar(Situacao::Pendente, "radiografia torax", 0, 10);
        assert_eq!((n, v[0].codigo.as_str()), (1, "20101015"));
        let (n, _) = r.listar(Situacao::Pendente, "2010", 0, 10);
        assert_eq!(n, 1);
        let (n, v) = r.listar(Situacao::Mapeado, "", 0, 10);
        assert_eq!(n, 1);
        assert_eq!(
            v[0].pares[0].nome.as_deref(),
            Some("CONSULTA MEDICA EM ATENCAO ESPECIALIZADA")
        );
        let (n, v) = r.listar(Situacao::Pendente, "", 1, 10);
        assert_eq!((n, v.len()), (2, 1));
    }

    #[test]
    fn aceitar_confere_e_desmarca_sem_equivalente() {
        let mut r = rev();
        r.marcar_sem_equivalente("20101015", true, "2026-12-16")
            .unwrap();
        assert_eq!(r.situacao("20101015"), Situacao::SemEquivalente);
        r.aceitar("20101015", "0204030153", Some(4), "2026-12-16")
            .unwrap();
        assert_eq!(r.situacao("20101015"), Situacao::Mapeado);
        assert!(r.sem_equivalente().is_empty());
        assert_eq!(r.mapa().last().unwrap().origem, ORIGEM_REVISAO);
        assert!(
            r.aceitar("20101015", "0204030153", None, "x").is_err(),
            "repetido"
        );
        assert!(
            r.aceitar("20101015", "0301060029", Some(9), "x").is_err(),
            "grau"
        );
        assert!(
            r.aceitar("20101015", "0999999999", None, "x").is_err(),
            "fora do SIGTAP vigente"
        );
        assert!(
            r.aceitar("99999999", "0301060029", None, "x").is_err(),
            "TUSS desconhecido"
        );
        r.conferir().unwrap();
    }

    #[test]
    fn nao_marca_sem_equivalente_com_par_e_remove_par() {
        let mut r = rev();
        assert!(
            r.marcar_sem_equivalente("10101012", true, "2026-12-16")
                .is_err()
        );
        r.remover_par("10101012", "0301010072").unwrap();
        assert_eq!(r.situacao("10101012"), Situacao::Pendente);
        assert!(r.remover_par("10101012", "0301010072").is_err());
        r.marcar_sem_equivalente("10101012", true, "2026-12-16")
            .unwrap();
        r.marcar_sem_equivalente("10101012", false, "2026-12-16")
            .unwrap();
        assert_eq!(r.situacao("10101012"), Situacao::Pendente);
    }

    #[test]
    fn candidatos_vem_do_texto() {
        let r = rev();
        let c = r.candidatos("20101015", 3).unwrap();
        assert_eq!(c[0].sigtap, "0204030153");
        assert!(r.candidatos("00000000", 3).is_err());
        let b = r.buscar_sigtap("0301", 5);
        assert_eq!(b.len(), 2);
    }

    #[test]
    fn sem_equivalente_vai_e_volta_em_texto() {
        let s = vec![SemEquivalente {
            tuss: "20101015".into(),
            origem: ORIGEM_REVISAO.into(),
            data: "2026-12-16".into(),
        }];
        assert_eq!(ler_sem_equivalente(&texto_sem_equivalente(&s)).unwrap(), s);
        assert!(
            ler_sem_equivalente(
                "co_tuss;origem;data
123;a;2026-12-16
"
            )
            .is_err()
        );
        assert!(
            ler_sem_equivalente(
                "x
"
            )
            .is_err()
        );
    }
}
