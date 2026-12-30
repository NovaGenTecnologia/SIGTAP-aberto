//! Troca de correções TUSS × SIGTAP por arquivo (fase sem servidor).
//!
//! Cada pessoa exporta o que corrigiu em relação ao catálogo (`votos.csv`); o mantenedor junta
//! os arquivos, calcula o consenso (`consenso.csv`) e publica. O programa lê o consenso só para
//! avisar "a comunidade sugere outro": nunca troca o par decidido pela pessoa.
//!
//! O arquivo traz apenas códigos, voto, dia e um identificador anônimo sorteado no computador.

use crate::consenso::{Atual, Estado, Resultado, Voto};
use crate::{Par, data_valida, so_digitos};
use std::collections::{BTreeMap, HashMap, HashSet};

pub const CABECALHO_VOTOS: &str = "co_tuss;co_sigtap;voto;dia;chave";
pub const CABECALHO_CONSENSO: &str = "co_tuss;co_sigtap;estado;usuarios";
/// Teto de linhas por arquivo de votos: corta arquivo gigante antes de ler.
pub const MAX_LINHAS: usize = 200_000;
/// Votos aceitos por chave em um arquivo; o resto é descartado (uma pessoa não passa disso).
pub const MAX_POR_CHAVE: usize = 20_000;
const ORIGEM_PESSOA: &str = "revisao-manual";

/// Um voto lido do arquivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VotoArquivo {
    pub tuss: String,
    pub sigtap: String,
    pub a_favor: bool,
    pub dia: String,
    pub chave: String,
}

/// Chave anônima: 32 caracteres hexadecimais minúsculos.
pub fn chave_valida(c: &str) -> bool {
    c.len() == 32 && c.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Identificador público da chave: é o que o serviço guarda e o que vai nos arquivos e na tela. A chave
/// sorteada em si fica só neste computador (quem a tem vota em nome da instalação).
pub fn id_publico(chave: &str) -> String {
    use sha2::{Digest, Sha256};
    let h = Sha256::digest(format!("chave:{chave}"));
    h.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// Sorteia uma chave anônima nova (identifica só este computador; não revela nada sobre a pessoa).
pub fn nova_chave() -> Result<String, String> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(|e| format!("não consegui sortear a chave anônima: {e}"))?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

/// Correções da pessoa em relação ao catálogo: par decidido por ela (`revisao-manual`) que o
/// catálogo não tem vale +1; par do catálogo que ela substituiu ou marcou "sem equivalente" vale −1.
/// Quem só não revisou o código não vota (o mapa dela não recebe as novidades do catálogo).
pub fn exportar(
    mapa: &[Par],
    sem_equivalente: &[String],
    catalogo: &[Par],
    chave: &str,
    hoje: &str,
) -> Result<String, String> {
    if !chave_valida(chave) {
        return Err("A chave anônima deve ter 32 caracteres hexadecimais.".into());
    }
    if !data_valida(hoje) {
        return Err("Data inválida.".into());
    }
    let no_catalogo: HashSet<(&str, &str)> = catalogo
        .iter()
        .map(|p| (p.tuss.as_str(), p.sigtap.as_str()))
        .collect();
    let no_mapa: HashSet<(&str, &str)> = mapa
        .iter()
        .map(|p| (p.tuss.as_str(), p.sigtap.as_str()))
        .collect();
    let mut linhas: BTreeMap<(String, String), bool> = BTreeMap::new();
    let mut decididos: HashSet<&str> = HashSet::new();
    for p in mapa.iter().filter(|p| p.origem == ORIGEM_PESSOA) {
        decididos.insert(&p.tuss);
        if !no_catalogo.contains(&(p.tuss.as_str(), p.sigtap.as_str())) {
            linhas.insert((p.tuss.clone(), p.sigtap.clone()), true);
        }
    }
    decididos.extend(sem_equivalente.iter().map(String::as_str));
    for p in catalogo {
        if decididos.contains(p.tuss.as_str())
            && !no_mapa.contains(&(p.tuss.as_str(), p.sigtap.as_str()))
        {
            linhas.insert((p.tuss.clone(), p.sigtap.clone()), false);
        }
    }
    let mut s = format!("{CABECALHO_VOTOS}\n");
    for ((t, g), fav) in linhas {
        let v = if fav { "+1" } else { "-1" };
        s.push_str(&format!("{t};{g};{v};{hoje};{chave}\n"));
    }
    Ok(s)
}

/// Lê e confere um arquivo de votos; qualquer linha fora do padrão é erro com o número dela.
pub fn ler_votos(texto: &str) -> Result<Vec<VotoArquivo>, String> {
    let mut linhas = texto.lines();
    match linhas.next() {
        Some(c) if c.trim_end_matches('\r') == CABECALHO_VOTOS => {}
        _ => return Err(format!("O arquivo deve começar com \"{CABECALHO_VOTOS}\".")),
    }
    let mut v = Vec::new();
    let mut vistos = HashSet::new();
    let mut por_chave: HashMap<String, usize> = HashMap::new();
    for (i, l) in linhas.enumerate() {
        let n = i + 2;
        if i >= MAX_LINHAS {
            return Err(format!("Arquivo com mais de {MAX_LINHAS} linhas."));
        }
        let l = l.trim_end_matches('\r');
        if l.is_empty() {
            continue;
        }
        let c: Vec<&str> = l.split(';').collect();
        let [t, s, voto, dia, chave] = c.as_slice() else {
            return Err(format!("Linha {n}: esperadas 5 colunas."));
        };
        if !so_digitos(t, 8) {
            return Err(format!("Linha {n}: código TUSS deve ter 8 dígitos."));
        }
        if !so_digitos(s, 10) {
            return Err(format!("Linha {n}: código SIGTAP deve ter 10 dígitos."));
        }
        let a_favor = match *voto {
            "+1" => true,
            "-1" => false,
            _ => return Err(format!("Linha {n}: o voto deve ser +1 ou -1.")),
        };
        if !data_valida(dia) {
            return Err(format!("Linha {n}: dia deve ser AAAA-MM-DD."));
        }
        if !chave_valida(chave) {
            return Err(format!("Linha {n}: chave anônima inválida."));
        }
        if !vistos.insert((*t, *s, *chave, *dia)) {
            return Err(format!("Linha {n}: voto repetido no mesmo dia."));
        }
        let q = por_chave.entry((*chave).to_string()).or_default();
        *q += 1;
        if *q > MAX_POR_CHAVE {
            return Err(format!("Linha {n}: chave com votos demais no arquivo."));
        }
        v.push(VotoArquivo {
            tuss: (*t).into(),
            sigtap: (*s).into(),
            a_favor,
            dia: (*dia).into(),
            chave: (*chave).into(),
        });
    }
    Ok(v)
}

/// Junta votos de vários arquivos para o cálculo. Ordem = dia, depois posição: o voto mais novo
/// da mesma chave no mesmo par substitui o antigo. Peso 1 para todos (sem reputação na v1).
pub fn para_consenso(arquivos: &[Vec<VotoArquivo>]) -> Vec<Voto> {
    let mut saida = Vec::new();
    let mut seq: u64 = 0;
    for a in arquivos {
        for v in a {
            seq += 1;
            let dia: u64 = v.dia.replace('-', "").parse().unwrap_or(0);
            saida.push(Voto {
                usuario: v.chave.clone(),
                tuss: v.tuss.clone(),
                sigtap: v.sigtap.clone(),
                a_favor: v.a_favor,
                ordem: dia * 10_000_000 + seq,
                peso: 1.0,
            });
        }
    }
    saida
}

/// Catálogo como ponto de partida do cálculo: um par por TUSS (o de menor código SIGTAP entre
/// os da mesma TUSS que tiverem a origem de maior confiança; os demais não entram).
pub fn catalogo_atual(catalogo: &[Par]) -> HashMap<String, Atual> {
    fn rank(o: &str) -> u8 {
        if o == ORIGEM_PESSOA {
            3
        } else if o.starts_with("ans-") {
            2
        } else {
            1
        }
    }
    let mut m: HashMap<String, (u8, &Par)> = HashMap::new();
    for p in catalogo {
        let r = rank(&p.origem);
        match m.get(&p.tuss) {
            Some((rr, q))
                if (*rr, std::cmp::Reverse(&q.sigtap)) >= (r, std::cmp::Reverse(&p.sigtap)) => {}
            _ => {
                m.insert(p.tuss.clone(), (r, p));
            }
        }
    }
    m.into_iter()
        .map(|(t, (_, p))| {
            (
                t,
                Atual {
                    sigtap: p.sigtap.clone(),
                    origem: p.origem.clone(),
                },
            )
        })
        .collect()
}

fn nome_estado(e: Estado) -> Option<&'static str> {
    match e {
        Estado::Confirmado => Some("confirmado"),
        Estado::Comunidade => Some("comunidade"),
        Estado::DivergenteAns => Some("divergente-ans"),
        _ => None,
    }
}

/// Texto do `consenso.csv`: só o que a comunidade confirmou ou mudou, em ordem de código.
pub fn texto_consenso(r: &[Resultado]) -> String {
    let mut linhas: Vec<String> = r
        .iter()
        .filter_map(|x| {
            let e = nome_estado(x.estado)?;
            Some(format!(
                "{};{};{};{}",
                x.tuss,
                x.sigtap.as_deref()?,
                e,
                x.usuarios
            ))
        })
        .collect();
    linhas.sort();
    let mut s = format!("{CABECALHO_CONSENSO}\n");
    for l in linhas {
        s.push_str(&l);
        s.push('\n');
    }
    s
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoConsenso {
    Confirmado,
    Comunidade,
    DivergenteAns,
}

impl EstadoConsenso {
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Confirmado => "confirmado",
            Self::Comunidade => "comunidade",
            Self::DivergenteAns => "divergente-ans",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinhaConsenso {
    pub tuss: String,
    pub sigtap: String,
    pub estado: EstadoConsenso,
    pub usuarios: usize,
}

/// Lê o `consenso.csv`. Uma linha por código TUSS.
pub fn ler_consenso(texto: &str) -> Result<Vec<LinhaConsenso>, String> {
    let mut linhas = texto.lines();
    match linhas.next() {
        Some(c) if c.trim_end_matches('\r') == CABECALHO_CONSENSO => {}
        _ => {
            return Err(format!(
                "O consenso deve começar com \"{CABECALHO_CONSENSO}\"."
            ));
        }
    }
    let mut v = Vec::new();
    let mut vistos = HashSet::new();
    for (i, l) in linhas.enumerate() {
        let n = i + 2;
        if i >= MAX_LINHAS {
            return Err(format!("Consenso com mais de {MAX_LINHAS} linhas."));
        }
        let l = l.trim_end_matches('\r');
        if l.is_empty() {
            continue;
        }
        let c: Vec<&str> = l.split(';').collect();
        let [t, s, e, u] = c.as_slice() else {
            return Err(format!("Linha {n}: esperadas 4 colunas."));
        };
        if !so_digitos(t, 8) || !so_digitos(s, 10) {
            return Err(format!("Linha {n}: códigos fora do padrão."));
        }
        let estado = match *e {
            "confirmado" => EstadoConsenso::Confirmado,
            "comunidade" => EstadoConsenso::Comunidade,
            "divergente-ans" => EstadoConsenso::DivergenteAns,
            _ => return Err(format!("Linha {n}: estado desconhecido.")),
        };
        let usuarios: usize = u
            .parse()
            .map_err(|_| format!("Linha {n}: número de usuários inválido."))?;
        if !vistos.insert(*t) {
            return Err(format!("Linha {n}: código TUSS repetido."));
        }
        v.push(LinhaConsenso {
            tuss: (*t).into(),
            sigtap: (*s).into(),
            estado,
            usuarios,
        });
    }
    Ok(v)
}

#[cfg(test)]
mod testes {
    #[test]
    fn id_publico_bate_com_o_que_o_servico_guarda() {
        // sha256("chave:<chave>") nos 32 primeiros hex; o serviço calcula o mesmo (servico/consenso).
        assert_eq!(
            id_publico("0123456789abcdef0123456789abcdef"),
            "542e24f340c973bd9c852afe21fda451"
        );
        assert!(chave_valida(&id_publico(
            "0123456789abcdef0123456789abcdef"
        )));
    }

    use super::*;
    use crate::consenso::calcular;

    const K1: &str = "0123456789abcdef0123456789abcdef";
    const T: &str = "10101012";

    fn par(t: &str, s: &str, o: &str) -> Par {
        Par {
            tuss: t.into(),
            sigtap: s.into(),
            grau: None,
            origem: o.into(),
            data: "2026-01-01".into(),
        }
    }

    #[test]
    fn exporta_so_correcoes() {
        let cat = vec![
            par(T, "0101010010", "ans-2017"),
            par("10101013", "0202020020", "ans-2017"),
        ];
        let mapa = vec![
            par(T, "0303030030", "revisao-manual"),
            par("10101013", "0202020020", "ans-2017"),
        ];
        let s = exportar(&mapa, &[], &cat, K1, "2026-12-29").unwrap();
        assert_eq!(
            s,
            format!(
                "{CABECALHO_VOTOS}\n{T};0101010010;-1;2026-12-29;{K1}\n{T};0303030030;+1;2026-12-29;{K1}\n"
            )
        );
        // volta a ler o que exportou
        assert_eq!(ler_votos(&s).unwrap().len(), 2);
    }

    #[test]
    fn par_novo_do_catalogo_nao_vira_voto_contra() {
        // o catálogo ganhou um par que o mapa antigo da pessoa não tem: não é rejeição
        let cat = vec![par(T, "0101010010", "ans-2017")];
        let s = exportar(&[], &[], &cat, K1, "2026-12-29").unwrap();
        assert_eq!(s, format!("{CABECALHO_VOTOS}\n"));
    }

    #[test]
    fn sem_equivalente_rejeita_o_par_do_catalogo() {
        let cat = vec![par(T, "0101010010", "ans-2017")];
        let s = exportar(&[], &[T.to_string()], &cat, K1, "2026-12-29").unwrap();
        assert!(s.contains(&format!("{T};0101010010;-1;")));
    }

    #[test]
    fn rejeita_arquivo_fora_do_padrao() {
        let c = |l: &str| ler_votos(&format!("{CABECALHO_VOTOS}\n{l}\n"));
        assert!(c(&format!("{T};0101010010;+1;2026-12-29;{K1}")).is_ok());
        for ruim in [
            format!("1234;0101010010;+1;2026-12-29;{K1}"),
            format!("{T};01;+1;2026-12-29;{K1}"),
            format!("{T};0101010010;2;2026-12-29;{K1}"),
            format!("{T};0101010010;+1;29/12/2026;{K1}"),
            format!("{T};0101010010;+1;2026-12-29;ZZ"),
            format!("{T};0101010010;+1;2026-12-29;{K1};x"),
            format!("{T};0101010010;+1;2026-12-29;'; DROP TABLE x;--"),
        ] {
            assert!(c(&ruim).is_err(), "{ruim}");
        }
        assert!(ler_votos("outro\n").is_err());
    }

    #[test]
    fn linha_repetida_e_recusada() {
        let l = format!("{T};0101010010;+1;2026-12-29;{K1}");
        assert!(ler_votos(&format!("{CABECALHO_VOTOS}\n{l}\n{l}\n")).is_err());
    }

    #[test]
    fn muitas_linhas_sao_recusadas() {
        let l = format!("{T};0101010010;+1;2026-12-29;{K1}\n");
        let t = format!("{CABECALHO_VOTOS}\n{}", l.repeat(MAX_LINHAS + 1));
        assert!(ler_votos(&t).is_err());
    }

    fn chave(i: usize) -> String {
        format!("{i:032x}")
    }

    #[test]
    fn do_arquivo_ao_consenso_e_de_volta() {
        let cat = vec![par(T, "0101010010", "similaridade-v1")];
        let arqs: Vec<Vec<VotoArquivo>> = (1..=7)
            .map(|i| {
                let mapa = vec![par(T, "0303030030", "revisao-manual")];
                ler_votos(&exportar(&mapa, &[], &cat, &chave(i), "2026-12-29").unwrap()).unwrap()
            })
            .collect();
        let r = calcular(&para_consenso(&arqs), &catalogo_atual(&cat));
        let s = texto_consenso(&r);
        let lido = ler_consenso(&s).unwrap();
        assert_eq!(lido.len(), 1);
        assert_eq!(
            (lido[0].sigtap.as_str(), lido[0].estado, lido[0].usuarios),
            ("0303030030", EstadoConsenso::Comunidade, 7)
        );
    }

    #[test]
    fn mesma_chave_em_dois_arquivos_conta_uma_e_o_mais_novo_vale() {
        let mk = |v: &str, dia: &str| {
            ler_votos(&format!(
                "{CABECALHO_VOTOS}\n{T};0303030030;{v};{dia};{K1}\n"
            ))
            .unwrap()
        };
        // arquivo velho com +1 vem DEPOIS na lista, mas o dia manda
        let votos = para_consenso(&[mk("-1", "2026-12-30"), mk("+1", "2026-12-01")]);
        let cat = HashMap::new();
        let r = calcular(&votos, &cat);
        assert_eq!(r[0].usuarios, 1);
        assert!(r[0].limite_inferior < 0.01, "o -1 mais novo deve vencer");
    }

    #[test]
    fn consenso_com_estado_ou_codigo_ruim_e_recusado() {
        let c = |l: &str| ler_consenso(&format!("{CABECALHO_CONSENSO}\n{l}\n"));
        assert!(c(&format!("{T};0101010010;comunidade;7")).is_ok());
        assert!(c(&format!("{T};0101010010;qualquer;7")).is_err());
        assert!(c(&format!("{T};abc;comunidade;7")).is_err());
        assert!(c(&format!("{T};0101010010;comunidade;x")).is_err());
        assert!(
            ler_consenso(&format!(
                "{CABECALHO_CONSENSO}\n{T};0101010010;comunidade;7\n{T};0202020020;comunidade;7\n"
            ))
            .is_err()
        );
    }

    #[test]
    fn chave_sorteada_e_valida_e_muda() {
        let (a, b) = (nova_chave().unwrap(), nova_chave().unwrap());
        assert!(chave_valida(&a) && chave_valida(&b) && a != b);
    }

    #[test]
    fn chave_precisa_ser_hex_minusculo_de_32() {
        assert!(chave_valida(K1));
        assert!(!chave_valida(&K1.to_uppercase()));
        assert!(!chave_valida(&K1[..31]));
    }
}
