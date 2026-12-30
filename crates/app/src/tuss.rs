//! Revisão do mapa TUSS × SIGTAP dentro do programa.
//!
//! A tabela TUSS (planilha da ANS) é baixada ou importada para `dados\tuss\` e nunca vai ao
//! repositório. O mapa de trabalho (`mapa.csv`) nasce da cópia embutida do catálogo do projeto e
//! guarda as revisões da pessoa; `sem_equivalente.csv` guarda os códigos sem procedimento
//! correspondente. Cada mudança grava os dois arquivos na hora (nunca grava mapa inválido).

use crate::servico::Pastas;
use sa_tuss::revisao::{Revisao, Situacao, ler_sem_equivalente, texto_mapa, texto_sem_equivalente};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Cópia do mapa do catálogo do projeto, usada para criar o mapa de trabalho.
const MAPA_BASE: &str = include_str!("../../../catalogo/tuss_sigtap.csv");
const PAGINA: usize = 25;

#[derive(Default)]
pub struct Gestor {
    revisao: Mutex<Option<Revisao>>,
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

/// Há TUSS 22 mais nova no portal da ANS? Só avisa: não baixa. Sem planilha instalada, ou instalada à mão
/// (sem competência no endereço), não há com o que comparar e devolve `{}`.
pub fn verificar(p: &Pastas) -> Value {
    let Some(o) = ler_origem(&pasta(p)) else {
        return json!({});
    };
    let origem = o["origem"].as_str().unwrap_or("");
    let parar = std::sync::atomic::AtomicBool::new(false);
    match sa_download::tuss::versao_nova(&sa_tuss::hoje(), origem, &parar) {
        Ok(Some(nova)) => {
            json!({ "nova": nova, "atual": sa_download::tuss::competencia_do_zip(origem) })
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
