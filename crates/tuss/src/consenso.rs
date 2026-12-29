//! Consenso da base colaborativa TUSS × SIGTAP.
//!
//! Calcula, a partir dos votos de vários usuários, qual procedimento SIGTAP é o mais provável
//! para cada código TUSS. É só cálculo: não lê rede nem arquivo. Os limites abaixo são
//! **palpites a calibrar** com votos reais; ainda não há prova com dados reais.
//!
//! Regras: um voto por (chave, par), o último vale; o catálogo entra como voto prévio; a
//! decisão usa o limite inferior de Wilson (95%); trocar um par da ANS exige mais usuários e
//! limite maior; empate ou margem pequena mantém o par atual.

use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Usuários distintos mínimos para mudar um par.
pub const MIN_USUARIOS: usize = 5;
/// Limite inferior de Wilson mínimo para aceitar um par novo.
pub const LIMITE: f64 = 0.60;
/// Vantagem mínima sobre o segundo colocado e sobre o par atual.
pub const MARGEM: f64 = 0.15;
/// Para contrariar um par da ANS.
pub const MIN_USUARIOS_CONTRA_ANS: usize = 8;
pub const LIMITE_CONTRA_ANS: f64 = 0.70;
/// Peso máximo de um voto.
pub const PESO_MAXIMO: f64 = 1.5;

#[derive(Debug, Clone, PartialEq)]
pub struct Voto {
    /// Identificador anônimo da chave.
    pub usuario: String,
    pub tuss: String,
    pub sigtap: String,
    /// `true` = o par está certo; `false` = está errado.
    pub a_favor: bool,
    /// Número crescente por envio; o maior de cada (usuário, par) vale.
    pub ordem: u64,
    /// Peso do usuário (chave nova pesa pouco). Limitado a `PESO_MAXIMO`.
    pub peso: f64,
}

/// Par atual do catálogo para um código TUSS.
#[derive(Debug, Clone, PartialEq)]
pub struct Atual {
    pub sigtap: String,
    pub origem: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    /// Sem votos: vale o catálogo.
    SemVotos,
    /// A comunidade confirma o par atual.
    Confirmado,
    /// Poucos usuários para mudar.
    PoucosVotos,
    /// Empate ou margem pequena: fica o par atual.
    Conflito,
    /// A comunidade escolheu outro par.
    Comunidade,
    /// A comunidade escolheu outro par que o da ANS (exige revisão humana antes de publicar).
    DivergenteAns,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub tuss: String,
    /// Par escolhido (o atual, se nada mudou). `None` se não havia par e não houve consenso.
    pub sigtap: Option<String>,
    pub estado: Estado,
    pub usuarios: usize,
    pub limite_inferior: f64,
}

pub fn wilson_inferior(pos: f64, n: f64) -> f64 {
    if n <= 0.0 {
        return 0.0;
    }
    let z = 1.96_f64;
    let p = pos / n;
    let d = 1.0 + z * z / n;
    let c = p + z * z / (2.0 * n);
    let m = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt();
    ((c - m) / d).max(0.0)
}

/// Voto prévio do catálogo, em "votos".
fn prior(origem: &str) -> f64 {
    match origem {
        "revisao-manual" => 4.0,
        o if o.starts_with("ans-") => 3.0,
        o if o.starts_with("similaridade-") => 0.5,
        _ => 0.0,
    }
}

pub fn calcular(votos: &[Voto], catalogo: &HashMap<String, Atual>) -> Vec<Resultado> {
    // Último voto de cada (usuário, tuss, sigtap).
    let mut ultimo: HashMap<(&str, &str, &str), &Voto> = HashMap::new();
    for v in votos {
        let k = (v.usuario.as_str(), v.tuss.as_str(), v.sigtap.as_str());
        match ultimo.get(&k) {
            Some(o) if o.ordem >= v.ordem => {}
            _ => {
                ultimo.insert(k, v);
            }
        }
    }
    // tuss -> sigtap -> (a favor, contra, usuários)
    type Placar = (f64, f64, BTreeSet<String>);
    let mut por: BTreeMap<&str, BTreeMap<&str, Placar>> = BTreeMap::new();
    for v in ultimo.values() {
        let w = if v.peso.is_finite() {
            v.peso.clamp(0.0, PESO_MAXIMO)
        } else {
            0.0
        };
        let e = por
            .entry(&v.tuss)
            .or_default()
            .entry(&v.sigtap)
            .or_default();
        if v.a_favor {
            e.0 += w;
        } else {
            e.1 += w;
        }
        e.2.insert(v.usuario.clone());
    }
    let mut tuss: BTreeSet<&str> = por.keys().copied().collect();
    tuss.extend(catalogo.keys().map(String::as_str));
    let mut saida = Vec::new();
    for t in tuss {
        let atual = catalogo.get(t);
        let mut placar: Vec<(f64, &str, usize)> = Vec::new();
        if let Some(m) = por.get(t) {
            for (s, (pos, neg, us)) in m {
                let pr = match atual {
                    Some(a) if a.sigtap == *s => prior(&a.origem),
                    _ => 0.0,
                };
                placar.push((wilson_inferior(pos + pr, pos + neg + pr), s, us.len()));
            }
        }
        placar.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
        let mantem = atual.map(|a| a.sigtap.clone());
        let Some(&(li, s, nu)) = placar.first() else {
            saida.push(Resultado {
                tuss: t.to_string(),
                sigtap: mantem,
                estado: Estado::SemVotos,
                usuarios: 0,
                limite_inferior: 0.0,
            });
            continue;
        };
        let mut r = Resultado {
            tuss: t.to_string(),
            sigtap: mantem,
            estado: Estado::Conflito,
            usuarios: nu,
            limite_inferior: li,
        };
        if atual.is_some_and(|a| a.sigtap == s) {
            r.estado = if li >= LIMITE && nu >= MIN_USUARIOS {
                Estado::Confirmado
            } else {
                Estado::SemVotos
            };
            saida.push(r);
            continue;
        }
        let contra_ans = atual.is_some_and(|a| a.origem.starts_with("ans-"));
        let (lim, minu) = if contra_ans {
            (LIMITE_CONTRA_ANS, MIN_USUARIOS_CONTRA_ANS)
        } else {
            (LIMITE, MIN_USUARIOS)
        };
        let seg = placar.get(1).map_or(0.0, |p| p.0);
        let atual_li = atual
            .and_then(|a| placar.iter().find(|p| p.1 == a.sigtap))
            .map_or(0.0, |p| p.0);
        if nu < minu {
            r.estado = Estado::PoucosVotos;
        } else if li < lim || li - seg.max(atual_li) < MARGEM {
            r.estado = Estado::Conflito;
        } else {
            r.sigtap = Some(s.to_string());
            r.estado = if contra_ans {
                Estado::DivergenteAns
            } else {
                Estado::Comunidade
            };
        }
        saida.push(r);
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    fn votos(n: usize, t: &str, s: &str, a_favor: bool, ordem: u64, pref: &str) -> Vec<Voto> {
        (0..n)
            .map(|i| Voto {
                usuario: format!("{pref}{i}"),
                tuss: t.into(),
                sigtap: s.into(),
                a_favor,
                ordem,
                peso: 1.0,
            })
            .collect()
    }
    fn cat(s: &str, o: &str) -> HashMap<String, Atual> {
        HashMap::from([(
            "10101012".to_string(),
            Atual {
                sigtap: s.into(),
                origem: o.into(),
            },
        )])
    }
    const T: &str = "10101012";

    #[test]
    fn poucos_votos_nao_mudam() {
        let r = calcular(
            &votos(3, T, "B", true, 1, "u"),
            &cat("A", "similaridade-v1"),
        );
        assert_eq!(
            (r[0].sigtap.as_deref(), r[0].estado),
            (Some("A"), Estado::PoucosVotos)
        );
    }
    #[test]
    fn comunidade_vence_similaridade() {
        let r = calcular(
            &votos(7, T, "B", true, 1, "u"),
            &cat("A", "similaridade-v1"),
        );
        assert_eq!(
            (r[0].sigtap.as_deref(), r[0].estado),
            (Some("B"), Estado::Comunidade)
        );
    }
    #[test]
    fn contra_a_ans_exige_mais() {
        let c = cat("A", "ans-2017");
        assert_eq!(
            calcular(&votos(6, T, "B", true, 1, "u"), &c)[0].estado,
            Estado::PoucosVotos
        );
        let r = calcular(&votos(12, T, "B", true, 1, "u"), &c);
        assert_eq!(
            (r[0].sigtap.as_deref(), r[0].estado),
            (Some("B"), Estado::DivergenteAns)
        );
    }
    #[test]
    fn empate_mantem_o_atual() {
        let mut v = votos(6, T, "B", true, 1, "a");
        v.extend(votos(6, T, "C", true, 1, "b"));
        let r = calcular(&v, &cat("A", "similaridade-v1"));
        assert_eq!(r[0].sigtap.as_deref(), Some("A"));
    }
    #[test]
    fn mesmo_usuario_conta_uma_vez() {
        let v: Vec<Voto> = (0..50)
            .map(|i| Voto {
                usuario: "u0".into(),
                tuss: T.into(),
                sigtap: "B".into(),
                a_favor: true,
                ordem: i,
                peso: 1.0,
            })
            .collect();
        let r = calcular(&v, &cat("A", "similaridade-v1"));
        assert_eq!(r[0].estado, Estado::PoucosVotos);
    }
    #[test]
    fn voto_novo_reverte_o_antigo() {
        let mut v = votos(8, T, "B", true, 1, "u");
        v.extend(votos(8, T, "B", false, 2, "u"));
        let r = calcular(&v, &cat("A", "similaridade-v1"));
        assert_eq!(r[0].sigtap.as_deref(), Some("A"));
    }
    #[test]
    fn confirma_o_catalogo() {
        let r = calcular(&votos(6, T, "A", true, 1, "u"), &cat("A", "ans-2017"));
        assert_eq!(r[0].estado, Estado::Confirmado);
    }
    #[test]
    fn enxame_de_chaves_novas_nao_troca_par_da_ans() {
        let mut v = votos(30, T, "B", true, 1, "u");
        v.iter_mut().for_each(|x| x.peso = 0.2);
        let r = calcular(&v, &cat("A", "ans-2017"));
        assert_eq!(r[0].sigtap.as_deref(), Some("A"));
    }
    #[test]
    fn peso_invalido_ou_enorme_e_limitado() {
        let mut v = votos(8, T, "B", true, 1, "u");
        v.iter_mut().for_each(|x| x.peso = f64::NAN);
        assert_eq!(
            calcular(&v, &cat("A", "ans-2017"))[0].sigtap.as_deref(),
            Some("A")
        );
        v.iter_mut().for_each(|x| x.peso = 1e9);
        assert!(calcular(&v, &cat("A", "similaridade-v1"))[0].limite_inferior <= 1.0);
    }
    #[test]
    fn sem_catalogo_e_com_consenso_cria_par() {
        let r = calcular(&votos(7, T, "B", true, 1, "u"), &HashMap::new());
        assert_eq!(
            (r[0].sigtap.as_deref(), r[0].estado),
            (Some("B"), Estado::Comunidade)
        );
    }
}
