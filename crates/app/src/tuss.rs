//! Revisão do mapa TUSS × SIGTAP dentro do programa.
//!
//! A tabela TUSS (planilha da ANS) é baixada ou importada para `dados\tuss\` e nunca vai ao
//! repositório. O mapa de trabalho (`mapa.csv`) nasce da cópia embutida do catálogo do projeto e
//! guarda as revisões da pessoa; `sem_equivalente.csv` guarda os códigos sem procedimento
//! correspondente. Cada mudança grava os dois arquivos na hora (nunca grava mapa inválido).

use crate::servico::Pastas;
use sa_tuss::revisao::{Revisao, Situacao, ler_sem_equivalente, texto_mapa, texto_sem_equivalente};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Cópia do mapa do catálogo do projeto, usada para criar o mapa de trabalho.
const MAPA_BASE: &str = include_str!("../../../catalogo/tuss_sigtap.csv");
const PAGINA: usize = 25;

/// TUSS 20 lida e preparada para a ligação dos medicamentos (guardada para não reler a cada ficha).
pub struct Medicamentos {
    base: Vec<sa_tuss::medicamentos::Apresentacao>,
    prep: Vec<sa_tuss::medicamentos::Preparada>,
    com_substancia_da_cmed: usize,
    /// Sentido inverso (índice da apresentação → itens do grupo 06 do SIGTAP), refeito se o banco do SIGTAP mudar.
    inverso: Mutex<Option<(String, Inverso)>>,
}

#[derive(Default)]
pub struct Gestor {
    revisao: Mutex<Option<Revisao>>,
    medicamentos: Mutex<Option<Arc<Medicamentos>>>,
}

pub(crate) fn pasta(p: &Pastas) -> PathBuf {
    p.dados.join("tuss")
}

pub(crate) fn gravar(caminho: &Path, texto: &str) -> Result<(), String> {
    let tmp = caminho.with_extension("tmp");
    std::fs::write(&tmp, texto)
        .map_err(|e| format!("Não consegui gravar {} ({e}).", caminho.display()))?;
    std::fs::rename(&tmp, caminho)
        .map_err(|e| format!("Não consegui gravar {} ({e}).", caminho.display()))
}

fn ler_origem(p: &Path) -> Option<Value> {
    let t = std::fs::read_to_string(p.join("origem.txt")).ok()?;
    let mut l = t.lines();
    Some(json!({ "origem": l.next()?, "data": l.next().unwrap_or("") }))
}

/// Há TUSS mais nova no portal da ANS? Só avisa: não baixa. Compara com a mais antiga das planilhas
/// instaladas (22 e 20 vêm do mesmo pacote). Sem planilha instalada, ou instalada à mão (sem
/// competência no endereço), não há com o que comparar e devolve `{}`.
pub fn verificar(p: &Pastas) -> Value {
    let origem_de = |arq: &str| {
        let t = std::fs::read_to_string(pasta(p).join(arq)).ok()?;
        Some(t.lines().next()?.to_string())
    };
    let mais_antiga = [origem_de("origem.txt"), origem_de("origem20.txt")]
        .into_iter()
        .flatten()
        .filter_map(|o| sa_download::tuss::competencia_do_zip(&o).map(|c| (c, o)))
        .min();
    let Some((_, origem)) = mais_antiga else {
        return json!({});
    };
    let parar = std::sync::atomic::AtomicBool::new(false);
    match sa_download::tuss::versao_nova(&sa_tuss::hoje(), &origem, &parar) {
        Ok(Some(nova)) => {
            json!({ "nova": nova, "atual": sa_download::tuss::competencia_do_zip(&origem) })
        }
        Ok(None) => json!({}),
        Err(e) => json!({ "erro": e }),
    }
}

/// Instala a planilha (bytes de um .xlsx) conferindo que é a TUSS 22 antes de substituir a anterior.
pub fn instalar_planilha(
    p: &Pastas,
    g: &Gestor,
    bytes: &[u8],
    origem: &str,
) -> Result<Value, String> {
    let dir = pasta(p);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Não consegui criar a pasta da TUSS ({e})."))?;
    let novo = dir.join("tuss22_novo.xlsx");
    std::fs::write(&novo, bytes).map_err(|e| format!("Não consegui gravar a planilha ({e})."))?;
    let termos = match sa_tuss::ler_tuss22_xlsx(&novo) {
        Ok(t) => t,
        Err(e) => {
            let _ = std::fs::remove_file(&novo);
            return Err(e);
        }
    };
    std::fs::rename(&novo, dir.join("tuss22.xlsx"))
        .map_err(|e| format!("Não consegui gravar a planilha ({e})."))?;
    gravar(
        &dir.join("origem.txt"),
        &format!("{origem}\n{}\n", sa_tuss::hoje()),
    )?;
    *g.revisao.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let vigentes = termos.iter().filter(|t| t.fim_vigencia.is_none()).count();
    Ok(json!({ "codigos": termos.len(), "vigentes": vigentes }))
}

fn carregar(p: &Pastas) -> Result<Revisao, String> {
    let dir = pasta(p);
    // Sem a planilha o mapa ainda serve às consultas (códigos, origem, grau, data); só faltam os termos.
    let planilha = dir.join("tuss22.xlsx");
    let termos = if planilha.exists() {
        sa_tuss::ler_tuss22_xlsx(&planilha)?
    } else {
        Vec::new()
    };
    let mapa_txt =
        std::fs::read_to_string(dir.join("mapa.csv")).unwrap_or_else(|_| MAPA_BASE.to_string());
    let mapa = sa_tuss::ler_mapa(&mapa_txt)
        .map_err(|e| format!("O mapa de trabalho está inválido: {e}"))?;
    let sem = match std::fs::read_to_string(dir.join("sem_equivalente.csv")) {
        Ok(t) => ler_sem_equivalente(&t)?,
        Err(_) => Vec::new(),
    };
    let mut r = Revisao::novo(termos, mapa, sem);
    // Consenso da comunidade: a assinatura é conferida de novo a cada leitura; arquivo alterado
    // depois da importação é ignorado.
    if let Some(c) = std::fs::read_to_string(dir.join("consenso.csv"))
        .ok()
        .and_then(|t| ler_consenso_assinado(&t, &chaves_embutidas(), 0).ok())
    {
        r = r.com_consenso(c.1);
    }
    let banco = p.sigtap_db();
    if banco.exists() && sa_tuss::tem_procedimentos(&banco)? {
        // Erro de leitura do banco não é engolido: a tela mostra a causa. Só o SIGTAP ainda não
        // carregado abre a revisão sem sugestões.
        let procs = sa_tuss::procedimentos_vigentes(&banco)?;
        return Ok(r.com_sigtap(&procs));
    }
    Ok(r)
}

fn com_revisao<T>(
    p: &Pastas,
    g: &Gestor,
    f: impl FnOnce(&mut Revisao) -> Result<T, String>,
) -> Result<T, String> {
    let mut guarda = g.revisao.lock().unwrap_or_else(|e| e.into_inner());
    if guarda.is_none() {
        *guarda = Some(carregar(p)?);
    }
    f(guarda.as_mut().expect("carregada acima"))
}

/// Executa a mudança e grava; se a gravação falhar, a memória volta ao estado do disco.
fn mudar(
    p: &Pastas,
    g: &Gestor,
    f: impl FnOnce(&mut Revisao) -> Result<(), String>,
) -> Result<Value, String> {
    let r = com_revisao(p, g, |r| {
        f(r)?;
        r.conferir()?;
        let dir = pasta(p);
        gravar(&dir.join("mapa.csv"), &texto_mapa(r.mapa()))?;
        gravar(
            &dir.join("sem_equivalente.csv"),
            &texto_sem_equivalente(r.sem_equivalente()),
        )?;
        Ok(r.resumo())
    });
    if r.is_err() {
        *g.revisao.lock().unwrap_or_else(|e| e.into_inner()) = None; // recarrega do disco
    }
    r.map(|x| json!(x))
}

pub fn estado(p: &Pastas, g: &Gestor) -> Result<Value, String> {
    let dir = pasta(p);
    let instalada = dir.join("tuss22.xlsx").exists();
    let mut v = json!({
        "planilha_instalada": instalada,
        "fonte": ler_origem(&dir),
        "pasta": dir.display().to_string(),
        "sigtap_carregado": false,
        "consenso": dir.join("consenso.csv").exists(),
        // Sem chave pública no programa nenhum consenso é aceito: a tela esconde o botão.
        "consenso_aceito": !chaves_embutidas().is_empty(),
        "resumo": null,
        "erro": null,
    });
    if instalada {
        match com_revisao(p, g, |r| Ok((r.tem_sigtap(), r.resumo()))) {
            Ok((sig, res)) => {
                v["sigtap_carregado"] = json!(sig);
                v["resumo"] = json!(res);
            }
            Err(e) => v["erro"] = json!(e),
        }
    }
    Ok(v)
}

pub fn fila(
    p: &Pastas,
    g: &Gestor,
    situacao: Situacao,
    busca: &str,
    deslocamento: usize,
) -> Result<Value, String> {
    com_revisao(p, g, |r| {
        let (total, linhas) = r.listar(situacao, busca, deslocamento, PAGINA);
        Ok(json!({ "total": total, "pagina": PAGINA, "linhas": linhas }))
    })
}

// ---- TUSS 20 (medicamentos) ----

fn planilha20(p: &Pastas) -> PathBuf {
    pasta(p).join("tuss20.xlsx")
}

/// Lista de preços da CMED (`dados\cmed.db`), se estiver instalada: dá a substância das apresentações
/// que a TUSS 20 lista só pela marca. Sem ela, a ligação só vê as linhas cujo termo já é a substância.
fn banco_cmed(p: &Pastas) -> PathBuf {
    p.dados.join("cmed.db")
}

/// A TUSS 20 está instalada? (a atualização da TUSS refaz a 20 junto da 22)
pub fn tem_tuss20(p: &Pastas) -> bool {
    planilha20(p).exists()
}

/// Estado da TUSS 20: instalada? de onde veio? quantas apresentações?
pub fn estado20(p: &Pastas) -> Value {
    let instalada = planilha20(p).exists();
    let fonte = std::fs::read_to_string(pasta(p).join("origem20.txt"))
        .ok()
        .and_then(|t| {
            let mut l = t.lines();
            Some(json!({ "origem": l.next()?, "data": l.next().unwrap_or("") }))
        });
    json!({ "planilha_instalada": instalada, "fonte": fonte })
}

/// Instala a planilha da TUSS 20 (bytes de um .xlsx), conferindo que é a TUSS 20 antes de substituir a anterior.
pub fn instalar_planilha20(
    p: &Pastas,
    g: &Gestor,
    bytes: &[u8],
    origem: &str,
) -> Result<Value, String> {
    let dir = pasta(p);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Não consegui criar a pasta da TUSS ({e})."))?;
    let novo = dir.join("tuss20_novo.xlsx");
    std::fs::write(&novo, bytes).map_err(|e| format!("Não consegui gravar a planilha ({e})."))?;
    let base = match sa_tuss::medicamentos::ler_tuss20_xlsx(&novo) {
        Ok(t) => t,
        Err(e) => {
            let _ = std::fs::remove_file(&novo);
            return Err(e);
        }
    };
    std::fs::rename(&novo, planilha20(p))
        .map_err(|e| format!("Não consegui gravar a planilha ({e})."))?;
    gravar(
        &dir.join("origem20.txt"),
        &format!("{origem}\n{}\n", sa_tuss::hoje()),
    )?;
    *g.medicamentos.lock().unwrap_or_else(|e| e.into_inner()) = None;
    Ok(json!({ "apresentacoes": base.len() }))
}

fn carregar_medicamentos(p: &Pastas, g: &Gestor) -> Result<Option<Arc<Medicamentos>>, String> {
    let mut guarda = g.medicamentos.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(m) = guarda.as_ref() {
        return Ok(Some(m.clone()));
    }
    if !planilha20(p).exists() {
        return Ok(None);
    }
    let base = sa_tuss::medicamentos::ler_tuss20_xlsx(&planilha20(p))?;
    // A CMED é só um complemento: arquivo ilegível não impede a ligação pelo termo.
    let subst = Some(banco_cmed(p))
        .filter(|c| c.exists())
        .and_then(|c| sa_cmed::Banco::abrir(&c).ok())
        .and_then(|b| b.substancias_por_registro().ok())
        .unwrap_or_default();
    let com = base
        .iter()
        .filter(|a| subst.contains_key(a.registro.trim()))
        .count();
    let prep = sa_tuss::medicamentos::preparar(&base, &subst);
    let m = Arc::new(Medicamentos {
        base,
        prep,
        com_substancia_da_cmed: com,
        inverso: Mutex::new(None),
    });
    *guarda = Some(m.clone());
    Ok(Some(m))
}

/// Máximo de apresentações devolvidas por item (o total vai junto).
const LIMITE_MEDICAMENTOS: usize = 40;

/// Sentido SIGTAP → TUSS 20: apresentações de medicamento que correspondem ao item do grupo 06.
/// Sempre sugestão, nunca confirmada; sem dose, associação ou sem correspondência, não liga.
pub fn medicamentos_do_sigtap(p: &Pastas, g: &Gestor, codigo: &str) -> Result<Value, String> {
    use sa_tuss::medicamentos::{Leitura, ler_item, ligar};
    let Some(m) = carregar_medicamentos(p, g)? else {
        return Ok(json!({ "planilha_instalada": false }));
    };
    let Some(nome) = sa_tuss::nome_do_procedimento(&p.sigtap_db(), codigo)? else {
        return Ok(json!({ "planilha_instalada": true, "situacao": "fora_do_sigtap" }));
    };
    let (situacao, idx) = match ler_item(&nome) {
        Leitura::Combinacao => ("associacao", Vec::new()),
        Leitura::SemDose => ("sem_dose", Vec::new()),
        Leitura::Item(i) => {
            let v = ligar(&i, &m.prep);
            (if v.is_empty() { "nenhuma" } else { "ligado" }, v)
        }
    };
    // Preço máximo regulado da CMED pelo registro ANVISA (se a lista estiver instalada).
    let mostradas: Vec<usize> = idx.iter().copied().take(LIMITE_MEDICAMENTOS).collect();
    let precos = Some(banco_cmed(p))
        .filter(|c| c.exists())
        .and_then(|c| sa_cmed::Banco::abrir(&c).ok())
        .and_then(|b| {
            let regs: Vec<&str> = mostradas
                .iter()
                .map(|&i| m.base[i].registro.trim())
                .collect();
            b.precos_por_registro(&regs).ok()
        })
        .unwrap_or_default();
    let preco =
        |v: Option<(i64, bool)>| v.map(|(c, marcado)| json!({ "centavos": c, "marcado": marcado }));
    let linhas: Vec<Value> = mostradas
        .iter()
        .map(|&i| {
            let a = &m.base[i];
            let pr = precos.get(a.registro.trim()).copied().unwrap_or_default();
            json!({
                "codigo": a.codigo, "termo": a.termo, "apresentacao": a.apresentacao,
                "laboratorio": a.laboratorio,
                "pf": preco(pr.pf), "pmvg": preco(pr.pmvg),
            })
        })
        .collect();
    Ok(json!({
        "planilha_instalada": true,
        "situacao": situacao,
        "total": idx.len(),
        "linhas": linhas,
        "substancia_pela_cmed": m.com_substancia_da_cmed > 0,
        "preco_da_cmed": banco_cmed(p).exists(),
    }))
}

/// Palavra no texto; número só casa com número inteiro (50 não casa com 500 nem 150).
fn contem_palavra(t: &str, w: &str) -> bool {
    if !w.chars().all(|c| c.is_ascii_digit()) {
        return t.contains(w);
    }
    t.match_indices(w).any(|(i, _)| {
        let antes = t[..i].chars().next_back();
        let depois = t[i + w.len()..].chars().next();
        !antes.is_some_and(|c| c.is_ascii_digit() || c == ',' || c == '.')
            && !depois.is_some_and(|c| c.is_ascii_digit() || c == ',')
    })
}

type Inverso = Arc<HashMap<usize, Vec<(String, String)>>>;

fn inverso_dos_medicamentos(p: &Pastas, m: &Medicamentos) -> Result<Inverso, String> {
    let banco = p.sigtap_db();
    let chave = std::fs::metadata(&banco)
        .map(|x| format!("{}:{:?}", x.len(), x.modified().ok()))
        .unwrap_or_default();
    let mut g = m.inverso.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, v)) = g.as_ref().filter(|(k, _)| *k == chave) {
        return Ok(v.clone());
    }
    let mut mapa: HashMap<usize, Vec<(String, String)>> = HashMap::new();
    if banco.exists() && sa_tuss::tem_procedimentos(&banco)? {
        let procs = sa_tuss::procedimentos_vigentes(&banco)?;
        for (c, n, l) in sa_tuss::medicamentos::ligar_grupo06(&procs, &m.prep) {
            for i in l {
                mapa.entry(i).or_default().push((c.clone(), n.clone()));
            }
        }
    }
    let v = Arc::new(mapa);
    *g = Some((chave, v.clone()));
    Ok(v)
}

/// Sentido TUSS 20 → SIGTAP: apresentações de medicamento (código por prefixo ou palavras do termo)
/// com os itens do grupo 06 do SIGTAP que a regra liga a elas. Sempre sugestão, nunca confirmada.
pub fn medicamentos_consultar(p: &Pastas, g: &Gestor, busca: &str) -> Result<Value, String> {
    let Some(m) = carregar_medicamentos(p, g)? else {
        return Ok(json!({ "planilha_instalada": false }));
    };
    let inv = inverso_dos_medicamentos(p, &m)?;
    let q = sa_tuss::medicamentos::normalizar(busca);
    let palavras: Vec<&str> = q.split_whitespace().collect();
    let digitos = !q.is_empty() && q.chars().all(|c| c.is_ascii_digit());
    let acha = |a: &sa_tuss::medicamentos::Apresentacao| {
        if palavras.is_empty() {
            false
        } else if digitos {
            a.codigo.starts_with(q.as_str())
        } else {
            let t = sa_tuss::medicamentos::normalizar(&format!("{} {}", a.termo, a.apresentacao));
            palavras.iter().all(|w| contem_palavra(&t, w))
        }
    };
    let achados: Vec<usize> = (0..m.base.len()).filter(|&i| acha(&m.base[i])).collect();
    let linhas: Vec<Value> = achados
        .iter()
        .take(LIMITE_CONSULTA)
        .map(|&i| {
            let a = &m.base[i];
            let sig: Vec<Value> = inv
                .get(&i)
                .map(|v| {
                    v.iter()
                        .map(|(c, n)| json!({ "sigtap": c, "nome": n }))
                        .collect()
                })
                .unwrap_or_default();
            json!({
                "codigo": a.codigo, "termo": a.termo, "apresentacao": a.apresentacao,
                "laboratorio": a.laboratorio, "sigtap": sig,
            })
        })
        .collect();
    Ok(json!({
        "planilha_instalada": true,
        "sigtap_carregado": p.sigtap_db().exists(),
        "total": achados.len(),
        "linhas": linhas,
    }))
}

/// Máximo de itens TUSS devolvidos por consulta.
const LIMITE_CONSULTA: usize = 30;

/// Sentido SIGTAP → TUSS: códigos TUSS ligados a um procedimento, com origem, grau e data.
pub fn ligacoes_do_sigtap(p: &Pastas, g: &Gestor, sigtap: &str) -> Result<Value, String> {
    let instalada = pasta(p).join("tuss22.xlsx").exists();
    com_revisao(p, g, |r| {
        Ok(json!({ "planilha_instalada": instalada, "pares": r.pares_do_sigtap(sigtap) }))
    })
}

/// Ligações TUSS × SIGTAP dos procedimentos citados em um XML TISS: (texto para o relatório, JSON para a tela).
/// Informação, não crítica; nunca falha a conferência (erro vira texto de aviso).
pub fn ligacoes_do_tiss(p: &Pastas, g: &Gestor, dados: &[u8]) -> Value {
    use sa_tuss::ligacoes::{Confianca, Situacao};
    let codigos: Vec<(String, usize)> = sa_tiss::codigos_tuss(dados)
        .into_iter()
        .map(|c| (c.codigo, c.citacoes))
        .collect();
    let sigtap = p.sigtap_db().exists();
    match com_revisao(p, g, |r| Ok(r.ligar_codigos(&codigos))) {
        Err(e) => json!({ "erro": e, "itens": [], "texto": "" }),
        Ok(l) => {
            let itens: Vec<Value> = l
                .iter()
                .map(|x| {
                    let (situacao, pares) = match &x.situacao {
                        Situacao::Ligado(v) => (
                            "ligado",
                            v.iter()
                                .map(|q| {
                                    json!({
                                        "sigtap": q.sigtap, "nome": q.nome, "grau": q.grau,
                                        "origem": q.origem,
                                        "nao_confirmado": q.confianca == Confianca::NaoConfirmado,
                                    })
                                })
                                .collect::<Vec<_>>(),
                        ),
                        Situacao::SemEquivalente => ("sem_equivalente", Vec::new()),
                        Situacao::SemPar => ("sem_par", Vec::new()),
                    };
                    json!({ "tuss": x.tuss, "citacoes": x.citacoes, "situacao": situacao, "pares": pares })
                })
                .collect();
            json!({ "erro": null, "sigtap_carregado": sigtap, "itens": itens, "texto": sa_tuss::ligacoes::texto(&l) })
        }
    }
}

/// Sentido TUSS → SIGTAP: consulta de itens TUSS (código por prefixo ou palavras do termo) com seus pares.
pub fn consultar(p: &Pastas, g: &Gestor, busca: &str) -> Result<Value, String> {
    let instalada = pasta(p).join("tuss22.xlsx").exists();
    com_revisao(p, g, |r| {
        let (total, linhas) = r.consultar(busca, LIMITE_CONSULTA);
        Ok(json!({
            "planilha_instalada": instalada,
            "sigtap_carregado": r.tem_sigtap(),
            "total": total,
            "linhas": linhas,
        }))
    })
}

pub fn candidatos(p: &Pastas, g: &Gestor, codigo: &str) -> Result<Value, String> {
    com_revisao(p, g, |r| {
        let c = r.candidatos(codigo, 6)?;
        Ok(json!(
            c.into_iter()
                .map(|x| json!({"sigtap": x.sigtap, "nome": x.nome, "pontuacao": x.pontuacao}))
                .collect::<Vec<_>>()
        ))
    })
}

pub fn buscar_sigtap(p: &Pastas, g: &Gestor, busca: &str) -> Result<Value, String> {
    com_revisao(p, g, |r| {
        let c = r.buscar_sigtap(busca, 12);
        Ok(json!(
            c.into_iter()
                .map(|x| json!({"sigtap": x.sigtap, "nome": x.nome, "pontuacao": x.pontuacao}))
                .collect::<Vec<_>>()
        ))
    })
}

pub fn aceitar(
    p: &Pastas,
    g: &Gestor,
    tuss: &str,
    sigtap: &str,
    grau: Option<u8>,
) -> Result<Value, String> {
    mudar(p, g, |r| r.aceitar(tuss, sigtap, grau, &sa_tuss::hoje()))
}

pub fn remover_par(p: &Pastas, g: &Gestor, tuss: &str, sigtap: &str) -> Result<Value, String> {
    mudar(p, g, |r| r.remover_par(tuss, sigtap))
}

pub fn sem_equivalente(p: &Pastas, g: &Gestor, tuss: &str, marcar: bool) -> Result<Value, String> {
    mudar(p, g, |r| {
        r.marcar_sem_equivalente(tuss, marcar, &sa_tuss::hoje())
    })
}

/// Texto de um dos dois arquivos de revisão, para o "Salvar como" (contribuição ao projeto).
pub fn texto(p: &Pastas, g: &Gestor, qual: &str) -> Result<String, String> {
    com_revisao(p, g, |r| match qual {
        "mapa" => Ok(texto_mapa(r.mapa())),
        "sem" => Ok(texto_sem_equivalente(r.sem_equivalente())),
        "votos" => {
            let catalogo = sa_tuss::ler_mapa(MAPA_BASE)?;
            let sem: Vec<String> = r.sem_equivalente().iter().map(|s| s.tuss.clone()).collect();
            let chave = sa_tuss::votos::id_publico(&chave_anonima(&pasta(p))?);
            sa_tuss::votos::exportar(r.mapa(), &sem, &catalogo, &chave, &sa_tuss::hoje())
        }
        _ => Err("Escolha qual lista salvar: \"mapa\", \"sem\" ou \"votos\".".into()),
    })
}

/// Identificador anônimo deste computador: sorteado na primeira vez e guardado em `dados\tuss`.
pub(crate) fn chave_anonima(dir: &Path) -> Result<String, String> {
    let arq = dir.join("chave-anonima.txt");
    if let Ok(c) = std::fs::read_to_string(&arq)
        && sa_tuss::votos::chave_valida(c.trim())
    {
        return Ok(c.trim().to_string());
    }
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("Não consegui criar a pasta da TUSS ({e})."))?;
    let c = sa_tuss::votos::nova_chave()?;
    gravar(&arq, &c)?;
    Ok(c)
}

fn chaves_embutidas() -> Vec<[u8; 32]> {
    sa_tuss::assinatura::ler_chaves(sa_tuss::assinatura::CHAVES_EMBUTIDAS).unwrap_or_default()
}

fn ler_consenso_assinado(
    texto: &str,
    chaves: &[[u8; 32]],
    serie_aceita: u64,
) -> Result<(u64, Vec<sa_tuss::votos::LinhaConsenso>), String> {
    let (serie, corpo) = sa_tuss::assinatura::verificar(texto, chaves, serie_aceita)?;
    Ok((serie, sa_tuss::votos::ler_consenso(corpo)?))
}

/// Instala o consenso da comunidade (`consenso.csv`) só se a assinatura do projeto conferir e a série
/// não for menor que a já instalada. Só vira aviso na revisão.
pub fn importar_consenso(p: &Pastas, g: &Gestor, bytes: &[u8]) -> Result<Value, String> {
    importar_consenso_com(p, g, bytes, &chaves_embutidas())
}

fn importar_consenso_com(
    p: &Pastas,
    g: &Gestor,
    bytes: &[u8],
    chaves: &[[u8; 32]],
) -> Result<Value, String> {
    let texto = std::str::from_utf8(bytes)
        .map_err(|_| "O arquivo não é um consenso da comunidade.".to_string())?;
    let dir = pasta(p);
    let aceita = std::fs::read_to_string(dir.join("consenso.serie"))
        .ok()
        .and_then(|t| t.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let (serie, c) = ler_consenso_assinado(texto, chaves, aceita)?;
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Não consegui criar a pasta da TUSS ({e})."))?;
    gravar(&dir.join("consenso.csv"), texto)?;
    gravar(&dir.join("consenso.serie"), &format!("{serie}\n"))?;
    *g.revisao.lock().unwrap_or_else(|e| e.into_inner()) = None;
    Ok(json!({ "codigos": c.len() }))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;

    fn tmp(nome: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sa_tuss_app_{nome}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn mapa_base_embutido_confere() {
        assert!(sa_tuss::ler_mapa(MAPA_BASE).unwrap().len() > 4000);
    }

    fn xlsx() -> Vec<u8> {
        let mut buf = std::io::Cursor::new(Vec::new());
        let mut z = zip::ZipWriter::new(&mut buf);
        let o = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        z.start_file("xl/sharedStrings.xml", o).unwrap();
        z.write_all("<sst><si><t>Código do Termo</t></si><si><t>Termo</t></si><si><t>Termo novo sem par</t></si><si><t>Outro termo sem par</t></si></sst>".as_bytes()).unwrap();
        z.start_file("xl/worksheets/sheet1.xml", o).unwrap();
        z.write_all(concat!(
            "<worksheet><sheetData>",
            "<row r=\"8\"><c r=\"A8\" t=\"s\"><v>0</v></c><c r=\"B8\" t=\"s\"><v>1</v></c></row>",
            "<row r=\"9\"><c r=\"A9\"><v>99990001</v></c><c r=\"B9\" t=\"s\"><v>2</v></c></row>",
            "<row r=\"10\"><c r=\"A10\"><v>99990002</v></c><c r=\"B10\" t=\"s\"><v>3</v></c></row>",
            "</sheetData></worksheet>").as_bytes()).unwrap();
        z.finish().unwrap();
        buf.into_inner()
    }

    #[test]
    fn consulta_funciona_sem_a_tuss_baixada_nos_dois_sentidos() {
        let d = tmp("sem_planilha");
        let p = Pastas { dados: d.clone() };
        let g = Gestor::default();
        // mapa embutido: o 1º par do catálogo vale nos dois sentidos, sem termo
        let primeiro = MAPA_BASE
            .lines()
            .nth(1)
            .unwrap()
            .split(';')
            .collect::<Vec<_>>();
        let (tuss, sigtap) = (primeiro[0], primeiro[1]);
        let c = consultar(&p, &g, tuss).unwrap();
        assert_eq!(c["planilha_instalada"], json!(false));
        assert_eq!(c["linhas"][0]["codigo"], json!(tuss));
        assert!(!c["linhas"][0]["pares"].as_array().unwrap().is_empty());
        let l = ligacoes_do_sigtap(&p, &g, sigtap).unwrap();
        assert!(
            l["pares"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x["tuss"] == json!(tuss))
        );
        assert!(l["pares"][0]["termo"].is_null());
        assert!(
            !d.join("tuss/mapa.csv").exists(),
            "consultar não grava nada"
        );
    }

    #[test]
    fn revisao_grava_no_disco_e_sobrevive_a_reabrir() {
        let d = tmp("fluxo");
        let p = Pastas { dados: d.clone() };
        let g = Gestor::default();
        let r = instalar_planilha(&p, &g, &xlsx(), "teste").unwrap();
        assert_eq!(r["vigentes"], json!(2));
        let e = estado(&p, &g).unwrap();
        assert_eq!(e["resumo"]["pendentes"], json!(2));
        assert_eq!(e["sigtap_carregado"], json!(false));
        aceitar(&p, &g, "99990001", "0301010072", Some(3)).unwrap();
        sem_equivalente(&p, &g, "99990002", true).unwrap();
        assert!(aceitar(&p, &g, "99990002", "0301010072", Some(9)).is_err());
        // outro processo: novo gestor lê do disco
        let g2 = Gestor::default();
        let e = estado(&p, &g2).unwrap();
        assert_eq!(e["resumo"]["mapeados"], json!(1));
        assert_eq!(e["resumo"]["sem_equivalente"], json!(1));
        assert_eq!(e["resumo"]["pendentes"], json!(0));
        let f = fila(&p, &g2, Situacao::SemEquivalente, "", 0).unwrap();
        assert_eq!(f["linhas"][0]["codigo"], json!("99990002"));
        assert!(
            texto(&p, &g2, "mapa")
                .unwrap()
                .contains("99990001;0301010072;3;revisao-manual;")
        );
        // reinstalar a planilha não perde a revisão
        instalar_planilha(&p, &g2, &xlsx(), "teste").unwrap();
        assert_eq!(estado(&p, &g2).unwrap()["resumo"]["pendentes"], json!(0));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn envio_so_do_que_falta_e_a_fila_sobrevive_a_queda() {
        use crate::colaborar::{enviar_com, testes::servidor};
        let d = tmp("envio");
        let p = Pastas { dados: d.clone() };
        let g = Gestor::default();
        instalar_planilha(&p, &g, &xlsx(), "teste").unwrap();
        aceitar(&p, &g, "99990001", "0301010072", Some(3)).unwrap();
        std::fs::write(d.join("tuss/participar.txt"), "sim\n").unwrap();
        let (url, corpos) = servidor(vec![503, 200, 200]);
        let r1 = enviar_com(&p, &g, &url, 4).unwrap();
        assert_eq!(
            (r1["enviados"].clone(), r1["restantes"].clone()),
            (json!(0), json!(1))
        );
        assert!(r1["aviso"].is_string());
        let r2 = enviar_com(&p, &g, &url, 4).unwrap();
        assert_eq!(
            (r2["enviados"].clone(), r2["restantes"].clone()),
            (json!(1), json!(0))
        );
        let r3 = enviar_com(&p, &g, &url, 4).unwrap();
        assert_eq!(r3["enviados"], json!(0));
        let c = corpos.lock().unwrap();
        assert_eq!(c.len(), 2, "o que já foi aceito não vai de novo");
        assert!(c[1].contains("\"t\":\"99990001\"") && c[1].contains("\"pow\""));
        assert!(!c[1].contains("revisao"), "só códigos, voto e chave");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Prova manual contra o Worker local (`wrangler dev`): SA_URL_SERVICO_TESTE=http://127.0.0.1:8799/v1/votos
    #[test]
    #[ignore = "precisa do Worker local rodando"]
    fn envio_contra_o_worker_local() {
        use crate::colaborar::enviar_com;
        let Ok(url) = std::env::var("SA_URL_SERVICO_TESTE") else {
            return;
        };
        let d = tmp("worker");
        let p = Pastas { dados: d.clone() };
        let g = Gestor::default();
        instalar_planilha(&p, &g, &xlsx(), "teste").unwrap();
        aceitar(&p, &g, "99990001", "0301010072", Some(3)).unwrap();
        std::fs::write(d.join("tuss/participar.txt"), "sim\n").unwrap();
        let r = enviar_com(&p, &g, &url, sa_tuss::envio::BITS_PROVA).unwrap();
        assert_eq!(r["enviados"], json!(1), "{r}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn planilha_invalida_nao_substitui_nem_instala() {
        let d = tmp("inval");
        let p = Pastas { dados: d.clone() };
        let g = Gestor::default();
        let e = instalar_planilha(&p, &g, b"nao sou xlsx", "teste").unwrap_err();
        assert!(!e.is_empty());
        assert!(!d.join("tuss/tuss22.xlsx").exists());
        assert!(!d.join("tuss/tuss22_novo.xlsx").exists());
        let est = estado(&p, &g).unwrap();
        assert_eq!(est["planilha_instalada"], json!(false));
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::io::stdout().flush();
    }

    /// TUSS 20 sintética (cabeçalho como o da ANS: A..H).
    fn xlsx20() -> Vec<u8> {
        let mut buf = std::io::Cursor::new(Vec::new());
        let mut z = zip::ZipWriter::new(&mut buf);
        let o = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        z.start_file("xl/sharedStrings.xml", o).unwrap();
        z.write_all("<sst><si><t>Código do Termo</t></si><si><t>LAMOTRIGINA</t></si><si><t>50 MG COM CT BL AL X 30</t></si><si><t>100 MG COM CT BL AL X 30</t></si><si><t>LAB X</t></si></sst>".as_bytes()).unwrap();
        z.start_file("xl/worksheets/sheet1.xml", o).unwrap();
        z.write_all(concat!(
            "<worksheet><sheetData>",
            "<row r=\"1\"><c r=\"A1\" t=\"s\"><v>0</v></c></row>",
            "<row r=\"2\"><c r=\"A2\"><v>90000001</v></c><c r=\"B2\" t=\"s\"><v>1</v></c><c r=\"C2\" t=\"s\"><v>2</v></c><c r=\"D2\" t=\"s\"><v>4</v></c></row>",
            "<row r=\"3\"><c r=\"A3\"><v>90000002</v></c><c r=\"B3\" t=\"s\"><v>1</v></c><c r=\"C3\" t=\"s\"><v>3</v></c><c r=\"D3\" t=\"s\"><v>4</v></c></row>",
            "</sheetData></worksheet>").as_bytes()).unwrap();
        z.finish().unwrap();
        buf.into_inner()
    }

    #[test]
    fn medicamentos_da_tuss_20_ligam_pelo_programa() {
        let d = tmp("tuss20");
        let p = Pastas { dados: d.clone() };
        let g = Gestor::default();
        // sem a planilha: pede o download
        assert_eq!(
            medicamentos_do_sigtap(&p, &g, "0604500041").unwrap()["planilha_instalada"],
            json!(false)
        );
        assert!(estado20(&p)["planilha_instalada"] == json!(false));
        // planilha que não é a TUSS 20 não instala
        assert!(instalar_planilha20(&p, &g, b"nao e xlsx", "x").is_err());
        assert!(!tem_tuss20(&p));
        let r = instalar_planilha20(&p, &g, &xlsx20(), "https://ans/x_202611.zip").unwrap();
        assert_eq!(r["apresentacoes"], json!(2));
        assert!(tem_tuss20(&p));
        // banco do SIGTAP sintético com um item do grupo 06 e uma associação
        let c = rusqlite::Connection::open(p.sigtap_db()).unwrap();
        c.execute_batch(
            "CREATE TABLE tb_procedimento (sa_id INTEGER, co_procedimento TEXT, no_procedimento TEXT);
             CREATE TABLE tb_procedimento__vig (sa_id INTEGER, vig_ini INTEGER, vig_fim INTEGER);
             INSERT INTO tb_procedimento VALUES (1,'0604500041','LAMOTRIGINA 50 MG (POR COMPRIMIDO)'),
               (2,'0604040059','FORMOTEROL 12 MCG + BUDESONIDA 400 MCG PO INALANTE'),
               (3,'0604500050','LAMOTRIGINA 25 MG (POR COMPRIMIDO)');
             INSERT INTO tb_procedimento__vig VALUES (1,1,1),(2,1,1),(3,1,1);",
        )
        .unwrap();
        drop(c);
        let v = medicamentos_do_sigtap(&p, &g, "0604500041").unwrap();
        assert_eq!(
            (v["situacao"].as_str(), v["total"].as_u64()),
            (Some("ligado"), Some(1))
        );
        assert_eq!(v["linhas"][0]["codigo"], json!("90000001"));
        // sem a lista da CMED instalada, não há preço
        assert_eq!(v["preco_da_cmed"], json!(false));
        assert!(v["linhas"][0]["pf"].is_null());
        // sentido inverso: o item da TUSS 20 mostra o SIGTAP ligado; o outro, nenhum
        let v = medicamentos_consultar(&p, &g, "9000000").unwrap();
        assert_eq!(v["total"], json!(2));
        let por_codigo = |c: &str| {
            v["linhas"]
                .as_array()
                .unwrap()
                .iter()
                .find(|l| l["codigo"] == json!(c))
                .unwrap()["sigtap"]
                .clone()
        };
        assert_eq!(por_codigo("90000001")[0]["sigtap"], json!("0604500041"));
        assert_eq!(por_codigo("90000002").as_array().unwrap().len(), 0);
        assert_eq!(
            medicamentos_consultar(&p, &g, "").unwrap()["total"],
            json!(0)
        );
        let v = medicamentos_do_sigtap(&p, &g, "0604040059").unwrap();
        assert_eq!(v["situacao"], json!("associacao"));
        let v = medicamentos_do_sigtap(&p, &g, "0604500050").unwrap();
        assert_eq!(v["situacao"], json!("nenhuma"));
        assert_eq!(
            medicamentos_do_sigtap(&p, &g, "0699999999").unwrap()["situacao"],
            json!("fora_do_sigtap")
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn votos_e_consenso_pelo_programa() {
        let d = tmp("colab");
        let p = Pastas { dados: d.clone() };
        let g = Gestor::default();
        // sem revisão nenhuma: arquivo só com cabeçalho; a chave anônima fica guardada e é a mesma
        let v1 = texto(&p, &g, "votos").unwrap();
        assert_eq!(v1.lines().count(), 1);
        let k1 = std::fs::read_to_string(d.join("tuss/chave-anonima.txt")).unwrap();
        assert!(sa_tuss::votos::chave_valida(&k1));
        // sem assinatura (ou sem chave no programa) não instala
        let corpo = "co_tuss;co_sigtap;estado;usuarios\n10101012;0301010072;comunidade;9\n";
        assert!(importar_consenso(&p, &g, corpo.as_bytes()).is_err());
        let (priv_, pub_) = sa_tuss::assinatura::gerar_par().unwrap();
        let chaves = sa_tuss::assinatura::ler_chaves(&pub_).unwrap();
        let assinado = |serie| sa_tuss::assinatura::assinar(&priv_, 0, serie, corpo).unwrap();
        assert!(importar_consenso_com(&p, &g, corpo.as_bytes(), &chaves).is_err());
        assert!(!d.join("tuss/consenso.csv").exists());
        let r = importar_consenso_com(&p, &g, assinado(5).as_bytes(), &chaves).unwrap();
        assert_eq!(r["codigos"], json!(1));
        assert_eq!(estado(&p, &g).unwrap()["consenso"], json!(true));
        // série menor é recusada e o arquivo instalado não muda
        assert!(importar_consenso_com(&p, &g, assinado(4).as_bytes(), &chaves).is_err());
        assert!(importar_consenso_com(&p, &g, assinado(6).as_bytes(), &chaves).is_ok());
        let _ = std::fs::remove_dir_all(&d);
    }
}
