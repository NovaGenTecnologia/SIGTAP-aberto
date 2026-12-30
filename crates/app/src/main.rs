//! Aplicativo desktop do SIGTAP Aberto.
//!
//! Portátil: tudo o que o programa grava fica na pasta do executável. A pasta de dados do
//! WebView2 (cache, cookies, armazenamento) é `dados_webview\` ao lado do `.exe`; sem isso
//! o WebView2 gravaria em `%LOCALAPPDATA%`. Os dados ficam em `dados\`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cmed;
mod colaborar;
mod janela;
mod servico;
mod tarefas;
mod tuss;
mod unidade;
mod ver;

use sa_core::Competencia;
use sa_download::atualizador;
use servico::{Emissor, Pastas, PedidoDownload, Servico};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tarefas::{Contexto, Fonte, Quando, Recibo};
use tauri::{
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent,
    window::Color,
};

type Estado<'a> = State<'a, Arc<Servico>>;

fn json<T: serde::Serialize>(v: T) -> Result<serde_json::Value, String> {
    serde_json::to_value(v).map_err(|e| format!("falha ao montar a resposta ({e})"))
}

/// O que a abertura dos bancos está fazendo, para a tela "Abrindo o programa". Não espera a abertura.
#[tauri::command]
async fn estado_da_abertura(s: Estado<'_>) -> Result<serde_json::Value, String> {
    let (pronta, mensagem) = s.estado_da_abertura();
    Ok(serde_json::json!({ "pronta": pronta, "mensagem": mensagem }))
}

#[tauri::command]
async fn situacao(s: Estado<'_>) -> Result<serde_json::Value, String> {
    let s = s.inner().clone();
    tauri::async_runtime::spawn_blocking(move || s.situacao())
        .await
        .map_err(|e| format!("falha interna ao ler a situação ({e})"))?
}

#[tauri::command]
async fn arvore(
    s: Estado<'_>,
    competencia: Option<String>,
    pai: Option<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        json(q.arvore(c, pai.as_deref()).map_err(|e| e.to_string())?)
    })
}

#[tauri::command]
async fn buscar(
    s: Estado<'_>,
    competencia: Option<String>,
    texto: String,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        json(q.buscar(c, &texto).map_err(|e| e.to_string())?)
    })
}

/// A busca com todos os procedimentos encontrados, para exportar a lista inteira.
#[tauri::command]
async fn buscar_todos(
    s: Estado<'_>,
    competencia: Option<String>,
    texto: String,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        json(q.buscar_todos(c, &texto).map_err(|e| e.to_string())?)
    })
}

/// Uma página da busca, com filtros e a contagem das opções de filtro.
#[tauri::command]
async fn buscar_pagina(
    s: Estado<'_>,
    competencia: Option<String>,
    texto: String,
    filtros: sa_query::busca::Filtros,
    pagina: usize,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        json(
            q.buscar_pagina(c, &texto, &filtros, pagina)
                .map_err(|e| e.to_string())?,
        )
    })
}

/// Todos os procedimentos que passam nos filtros, para exportar a lista inteira.
#[tauri::command]
async fn buscar_exportar(
    s: Estado<'_>,
    competencia: Option<String>,
    texto: String,
    filtros: sa_query::busca::Filtros,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        json(
            q.buscar_filtrado_todos(c, &texto, &filtros)
                .map_err(|e| e.to_string())?,
        )
    })
}

#[tauri::command]
async fn ficha(
    s: Estado<'_>,
    competencia: Option<String>,
    codigo: String,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        json(q.ficha(c, &codigo).map_err(|e| e.to_string())?)
    })
}

/// Uma linha da tela do simulador: código (com ou sem máscara) e quantidade.
#[derive(serde::Deserialize)]
struct EntradaDaTela {
    codigo: String,
    quantidade: u64,
}

/// Simulador de produção: valores da tabela SIGTAP da competência vezes as quantidades.
#[tauri::command]
async fn simular(
    s: Estado<'_>,
    competencia: Option<String>,
    entradas: Vec<EntradaDaTela>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        let entradas = entradas
            .iter()
            .map(|e| {
                if e.quantidade == 0 {
                    return Err(format!(
                        "a quantidade de {} precisa ser 1 ou mais.",
                        e.codigo
                    ));
                }
                Ok(sa_query::simulador::EntradaSimulada {
                    codigo: sa_query::ficha::normalizar_codigo(&e.codigo)
                        .map_err(|e| e.to_string())?,
                    quantidade: e.quantidade,
                    secundaria_de: Default::default(),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        json(
            q.simular_producao(c, &entradas)
                .map_err(|e| e.to_string())?,
        )
    })
}

#[tauri::command]
async fn historico(s: Estado<'_>, codigo: String) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| json(q.historico(&codigo).map_err(|e| e.to_string())?))
}

#[tauri::command]
async fn mudou(
    s: Estado<'_>,
    de: Option<String>,
    para: Option<String>,
    tabela: Option<String>,
    desde: Option<usize>,
    so_afeta: Option<bool>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let para = s.competencia(q, para.as_deref())?;
        let de = match de.filter(|d| !d.is_empty()) {
            Some(d) => Competencia::de_texto(&d).map_err(|e| e.to_string())?,
            None => {
                let cs = q.competencias().map_err(|e| e.to_string())?;
                let pos = cs
                    .iter()
                    .position(|c| c.competencia == para.to_string())
                    .ok_or_else(|| format!("competência {para} não carregada"))?;
                if pos == 0 {
                    return Err(format!(
                        "não há competência carregada antes de {para}. Baixe o histórico em Dados para comparar."
                    ));
                }
                Competencia::de_texto(&cs[pos - 1].competencia).map_err(|e| e.to_string())?
            }
        };
        // Com `tabela`, é o "ver mais" daquela tabela; sempre com a marca `afeta` da unidade ativa.
        unidade::faturamento::mudancas_da_unidade(
            &unidade::local(&s.pastas),
            q,
            de,
            para,
            tabela.as_deref(),
            desde.unwrap_or(0),
            so_afeta.unwrap_or(false),
        )
    })
}

#[tauri::command]
async fn ligados(
    s: Estado<'_>,
    competencia: Option<String>,
    tabela: String,
    codigo: Vec<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        let cod: Vec<&str> = codigo.iter().map(String::as_str).collect();
        json(
            q.procedimentos_ligados(c, &tabela, &cod)
                .map_err(|e| e.to_string())?,
        )
    })
}

#[tauri::command]
async fn arvore_cid(
    s: Estado<'_>,
    competencia: Option<String>,
    pai: Option<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        json(q.arvore_cid(c, pai.as_deref()).map_err(|e| e.to_string())?)
    })
}

/// Confere a integridade dos bancos (rápida ou completa).
#[tauri::command]
async fn verificar_bancos(s: Estado<'_>, completo: bool) -> Result<serde_json::Value, String> {
    let s = s.inner().clone();
    tauri::async_runtime::spawn_blocking(move || s.verificar_bancos(completo))
        .await
        .map_err(|e| format!("falha interna na verificação ({e})"))
}

/// Refaz os bancos a partir dos ZIPs e arquivos guardados.
#[tauri::command]
fn recriar_banco(app: AppHandle, s: Estado<'_>, forcar: Option<bool>) -> Result<Recibo, String> {
    let s = s.inner().clone();
    let forcar = forcar.unwrap_or(true);
    em_segundo_plano(
        app,
        s,
        Fonte::Sigtap,
        "SIGTAP",
        None,
        move |sv, ctx, emissor, ao_dados| sv.recriar_com(&ctx.cancelar, emissor, ao_dados, forcar),
    )
}

/// Há dados novos no servidor oficial? (não baixa nada)
#[tauri::command]
async fn verificar_dados(s: Estado<'_>) -> Result<serde_json::Value, String> {
    let s = s.inner().clone();
    tauri::async_runtime::spawn_blocking(move || s.verificar_dados())
        .await
        .map_err(|e| format!("falha interna na verificação ({e})"))?
}

/// Perfil de usuário do GitHub (`https://github.com/<login>`), usado na lista de contribuidores.
fn perfil_github(u: &str) -> bool {
    // Regra do GitHub: letras e números, hífens só no meio e nunca dois seguidos.
    u.strip_prefix("https://github.com/").is_some_and(|l| {
        !l.is_empty()
            && l.len() <= 39
            && !l.starts_with('-')
            && !l.ends_with('-')
            && !l.contains("--")
            && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

/// Endereços que o programa abre no navegador: o site do SIGTAP e o repositório do projeto
/// (feedback, lançamentos, apoio). A interface não abre endereço qualquer.
fn url_permitida(u: &str) -> bool {
    let limpo = !u
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || c == '"' || c == '<' || c == '>');
    let repo = format!("https://github.com/{}", sa_core::REPOSITORIO);
    limpo
        && u.len() <= 7000
        && (u == sa_core::SITE_SIGTAP
            || u.starts_with("http://sigtap.datasus.gov.br/")
            || u == repo
            || u.starts_with(&format!("{repo}/"))
            || u.starts_with(&format!("{repo}?"))
            || u.starts_with("https://github.com/sponsors/")
            || perfil_github(u)
            || u == "https://cnes.datasus.gov.br/"
            || u.starts_with("https://cnes.datasus.gov.br/")
            || u == "https://novagentecnologia.com.br"
            || u.starts_with("https://novagentecnologia.com.br/")
            || u.starts_with("mailto:"))
}

#[tauri::command]
fn abrir_site(url: String) -> Result<(), String> {
    if !url_permitida(&url) {
        return Err("Este endereço não é permitido: o programa só abre o site do SIGTAP, o GitHub do projeto e o apoio ao projeto.".into());
    }
    #[cfg(windows)]
    let r = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", &url])
        .spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(&url).spawn();
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(&url).spawn();
    r.map(|_| ()).map_err(|e| {
        format!(
            "não foi possível abrir o navegador ({e}). Copie o endereço e cole no navegador: {url}"
        )
    })
}

/// Versão, repositório e dados do computador para o "Sobre" e o feedback. Nada de paciente.
#[tauri::command]
fn info_programa() -> serde_json::Value {
    #[cfg(windows)]
    let windows = {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("cmd")
            .args(["/C", "ver"])
            .creation_flags(0x0800_0000)
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    #[cfg(not(windows))]
    let windows: Option<String> = None;
    serde_json::json!({
        "versao": sa_core::VERSAO,
        "repositorio": sa_core::REPOSITORIO,
        "site_sigtap": sa_core::SITE_SIGTAP,
        "so": std::env::consts::OS,
        "arquitetura": std::env::consts::ARCH,
        "windows": windows,
        "webview2": tauri::webview_version().ok(),
    })
}

/// Texto de diagnóstico para o suporte (versão, sistema, competências, tamanhos dos bancos, fim dos
/// logs), já sem CPF, CNS, número de AIH/APAC, e-mail e caminho de usuário.
#[tauri::command]
async fn diagnostico_suporte(s: Estado<'_>) -> Result<String, String> {
    let s = s.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let competencias: Vec<String> = s
            .com_consulta(|q| q.competencias().map_err(|e| e.to_string()))
            .map(|v| v.into_iter().map(|c| c.competencia).collect())
            .unwrap_or_default();
        sa_unidade::diagnostico::gerar(&sa_unidade::diagnostico::Entrada {
            versao: sa_core::VERSAO,
            so: std::env::consts::OS,
            arquitetura: std::env::consts::ARCH,
            competencias: &competencias,
            pasta_dados: &s.pastas.dados,
        })
    })
    .await
    .map_err(|e| {
        format!("falha interna ao montar o diagnóstico ({e}). Feche e abra o programa de novo.")
    })?
}

/// Consulta o último lançamento do programa no GitHub.
#[tauri::command]
async fn consultar_atualizacao() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let sem_cancelar = std::sync::atomic::AtomicBool::new(false);
        let l = atualizador::consultar(sa_core::REPOSITORIO, &sem_cancelar)
            .map_err(|e| e.to_string())?;
        let nova = l.filter(|l| atualizador::e_mais_nova(sa_core::VERSAO, &l.versao));
        Ok(serde_json::json!({
            "atual": sa_core::VERSAO,
            "nova": nova,
            "automatica": atualizador::TROCA_AUTOMATICA,
        }))
    })
    .await
    .map_err(|e| format!("falha interna na consulta ({e})"))?
}

/// Baixa a versão nova, confere o SHA-256, troca o executável e reabre o programa.
/// Exclusiva: não começa com nenhum download em andamento.
#[tauri::command]
fn atualizar_programa(app: AppHandle, s: Estado<'_>) -> Result<Recibo, String> {
    if !atualizador::TROCA_AUTOMATICA {
        return Err("neste sistema o programa ainda não se troca sozinho: baixe a versão nova na página do lançamento (botão Ver a versão nova).".into());
    }
    let s = s.inner().clone();
    if s.ocupado() {
        return Err(
            "há uma tarefa em andamento. Espere terminar ou cancele, e atualize depois.".into(),
        );
    }
    let app2 = app.clone();
    em_segundo_plano(
        app,
        s,
        Fonte::Sigtap,
        "Atualização do programa",
        None,
        move |sv, ctx, _, _| {
            let avisar = |msg: &str, frac: f64| {
                let _ = app2.emit(
                    "progresso",
                    servico::ProgressoDeTarefa {
                        fonte: ctx.fonte,
                        tarefa: ctx.tarefa,
                        rotulo: "Atualização do programa".into(),
                        fase: servico::Fase::Baixando,
                        progresso: servico::Progresso {
                            resumo: "Atualizando o programa".into(),
                            mensagem: msg.into(),
                            fracao: frac,
                            indeterminado: false,
                        },
                    },
                );
            };
            let exe = std::env::current_exe()
                .map_err(|e| format!("não foi possível localizar o executável ({e})"))?;
            avisar("Consultando a versão mais recente", 0.05);
            let l = atualizador::consultar(sa_core::REPOSITORIO, &ctx.cancelar)
                .map_err(|e| e.to_string())?
                .filter(|l| atualizador::e_mais_nova(sa_core::VERSAO, &l.versao))
                .ok_or("não há versão nova para instalar")?;
            avisar(
                &format!("Baixando a versão {} e conferindo o SHA-256", l.versao),
                0.2,
            );
            let novo = atualizador::baixar_e_preparar(
                &l,
                sa_core::REPOSITORIO,
                &sv.pastas.dados.join("atualizacao"),
                &ctx.cancelar,
            )
            .map_err(|e| e.to_string())?;
            avisar("Trocando o programa", 0.9);
            atualizador::trocar(&exe, &novo).map_err(|e| e.to_string())?;
            std::process::Command::new(&exe)
            .arg("--apos-atualizacao")
            .spawn()
            .map_err(|e| format!("a versão {} foi instalada, mas não abriu sozinha ({e}). Abra o programa de novo", l.versao))?;
            app2.exit(0);
            Ok(l.versao)
        },
    )
}

/// Roda uma tarefa longa em segundo plano na vaga da `fonte`: uma por vez em cada fonte (as
/// seguintes, com `quando = "depois"`, esperam na fila), e fontes diferentes andam juntas.
/// Eventos: `progresso` (com fonte e tarefa), `dados_atualizados` e `tarefa_fim` (pela Agenda).
fn em_segundo_plano(
    app: AppHandle,
    s: Arc<Servico>,
    fonte: Fonte,
    rotulo: &str,
    quando: Option<Quando>,
    tarefa: impl FnOnce(&Servico, &Contexto, &Emissor, &(dyn Fn(bool) + Sync)) -> Result<String, String>
    + Send
    + 'static,
) -> Result<Recibo, String> {
    s.exigir_sem_bloqueio()?;
    let (sv, nome) = (s.clone(), rotulo.to_string());
    let trabalho: tarefas::Trabalho = Box::new(move |ctx| {
        let (a, r, id) = (app.clone(), nome.clone(), ctx.tarefa);
        let emissor: Emissor = Arc::new(move |p| {
            let _ = a.emit(
                "progresso",
                servico::ProgressoDeTarefa {
                    fonte,
                    tarefa: id,
                    rotulo: r.clone(),
                    fase: servico::fase_da_mensagem(&p.mensagem),
                    progresso: p,
                },
            );
        });
        let (a, s2) = (app.clone(), sv.clone());
        let ao_dados = move |reabrir: bool| {
            if reabrir
                && fonte == Fonte::Sigtap
                && let Err(e) = s2.reabrir()
            {
                eprintln!("Aviso: {e}");
            }
            let _ = a.emit("dados_atualizados", ());
        };
        let r = tarefa(&sv, ctx, &emissor, &ao_dados);
        // A consulta do SIGTAP só é reaberta depois de tarefas do SIGTAP.
        let reaberto = if fonte == Fonte::Sigtap {
            sv.reabrir()
        } else {
            Ok(())
        };
        match (r, reaberto) {
            (Ok(m), Ok(())) => Ok(m),
            (Err(e), _) | (Ok(_), Err(e)) => Err(e),
        }
    });
    s.agenda
        .enviar(fonte, rotulo, quando.unwrap_or_default(), trabalho)
}

#[tauri::command]
fn baixar(
    app: AppHandle,
    s: Estado<'_>,
    pedido: PedidoDownload,
    quando: Option<Quando>,
) -> Result<Recibo, String> {
    let s = s.inner().clone();
    em_segundo_plano(
        app,
        s,
        Fonte::Sigtap,
        "SIGTAP",
        quando,
        move |sv, ctx, emissor, ao_dados| {
            // O ZIP do SIGTAP é dado público e é o que reconstrói o banco: fica guardado (decisão do
            // cliente, 16/12/2026). Quem quiser espaço usa "Apagar ZIPs já carregados". O interruptor
            // "Manter arquivos baixados" vale só para as fontes com dado de paciente.
            let mut pedido = pedido.clone();
            pedido.apagar_zips = false;
            servico::executar_download(&sv.pastas, &pedido, &ctx.cancelar, emissor, ao_dados)
        },
    )
}

#[tauri::command]
fn importar(
    app: AppHandle,
    s: Estado<'_>,
    pasta: String,
    quando: Option<Quando>,
) -> Result<Recibo, String> {
    let s = s.inner().clone();
    em_segundo_plano(
        app,
        s,
        Fonte::Sigtap,
        "SIGTAP",
        quando,
        move |sv, ctx, emissor, _| {
            servico::importar(
                &sv.pastas,
                &PathBuf::from(pasta),
                &ctx.cancelar,
                emissor,
                false, // o ZIP do SIGTAP fica guardado, como no download
            )
        },
    )
}

/// Cancela a fonte pedida (a tarefa em andamento e a fila dela) ou, sem fonte, todas.
#[tauri::command]
fn cancelar(s: Estado<'_>, fonte: Option<Fonte>) {
    match fonte {
        Some(f) => s.agenda.cancelar(f),
        None => s.agenda.cancelar_tudo(),
    }
}

/// Fechar a janela com download em andamento pede confirmação à interface.
pub(crate) fn deve_pedir_confirmacao(agenda: &tarefas::Agenda) -> bool {
    agenda.alguma()
}

/// Confirmação do usuário: cancela o que está em andamento e fecha o programa.
#[tauri::command]
fn fechar_programa(app: AppHandle, s: Estado<'_>) {
    s.agenda.cancelar_tudo();
    app.exit(0);
}

/// Competências do servidor, para os tamanhos dos downloads parciais.
#[tauri::command]
async fn ofertas(s: Estado<'_>, de_novo: Option<bool>) -> Result<serde_json::Value, String> {
    let s = s.inner().clone();
    tauri::async_runtime::spawn_blocking(move || s.ofertas(de_novo.unwrap_or(false)))
        .await
        .map_err(|e| format!("falha interna ao listar o servidor ({e})"))?
}

#[tauri::command]
async fn apagar_zips(s: Estado<'_>) -> Result<String, String> {
    let s = s.inner().clone();
    tauri::async_runtime::spawn_blocking(move || s.apagar_zips())
        .await
        .map_err(|e| format!("falha interna ao apagar os ZIPs ({e})"))?
}

// ---- Fase 3: CNES, minha unidade, favoritos, anotações e exportação ----

/// Situação do módulo CNES: UFs carregadas, competência de cada uma e a unidade escolhida.
#[tauri::command]
async fn cnes_situacao(s: Estado<'_>) -> Result<serde_json::Value, String> {
    Ok(unidade::situacao(&unidade::local(&s.pastas)))
}

#[tauri::command]
fn cnes_baixar(
    app: AppHandle,
    s: Estado<'_>,
    pedido: unidade::PedidoCnes,
    quando: Option<Quando>,
) -> Result<Recibo, String> {
    let s = s.inner().clone();
    let rotulo = format!("CNES de {}", pedido.uf);
    em_segundo_plano(
        app,
        s,
        Fonte::Cnes,
        &rotulo,
        quando,
        move |sv, ctx, emissor, _| {
            unidade::baixar_cnes(
                &unidade::local(&sv.pastas),
                &pedido,
                &ctx.cancelar,
                &unidade::repassar(emissor),
            )
        },
    )
}

#[tauri::command]
fn cnes_importar(
    app: AppHandle,
    s: Estado<'_>,
    pasta: String,
    uf: String,
    quando: Option<Quando>,
) -> Result<Recibo, String> {
    let s = s.inner().clone();
    let rotulo = format!("CNES de {uf}");
    em_segundo_plano(
        app,
        s,
        Fonte::Cnes,
        &rotulo,
        quando,
        move |sv, _, emissor, _| {
            unidade::importar_cnes(
                &unidade::local(&sv.pastas),
                &PathBuf::from(pasta),
                &uf,
                &unidade::repassar(emissor),
            )
        },
    )
}

/// Competências do CNES que o servidor oficial tem para a UF.
#[tauri::command]
async fn cnes_competencias(uf: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || unidade::competencias_no_servidor(&uf))
        .await
        .map_err(|e| format!("falha interna ao listar o servidor ({e})"))?
}

/// Há CNES mais novo no servidor para as UFs carregadas?
#[tauri::command]
async fn cnes_verificar(s: Estado<'_>) -> Result<serde_json::Value, String> {
    let p = unidade::local(&s.pastas);
    tauri::async_runtime::spawn_blocking(move || unidade::verificar_cnes(&p))
        .await
        .map_err(|e| format!("falha interna ao consultar o servidor ({e})"))
}

/// Há produção (SIA e SIH) mais nova no servidor para as UFs carregadas? Só avisa: não baixa.
#[tauri::command]
async fn producao_verificar(s: Estado<'_>) -> Result<serde_json::Value, String> {
    let p = unidade::local(&s.pastas);
    tauri::async_runtime::spawn_blocking(move || unidade::producao::verificar_producao(&p))
        .await
        .map_err(|e| format!("falha interna ao consultar o servidor ({e})"))
}

#[tauri::command]
async fn cnes_apagar(s: Estado<'_>, uf: String) -> Result<String, String> {
    if s.agenda.ocupada(Fonte::Cnes) {
        return Err("há um download do CNES em andamento. Espere terminar ou cancele.".into());
    }
    unidade::apagar_uf(&unidade::local(&s.pastas), &uf)
}

#[tauri::command]
async fn cnes_buscar(
    s: Estado<'_>,
    uf: String,
    texto: String,
) -> Result<serde_json::Value, String> {
    unidade::buscar_estabelecimentos(&unidade::local(&s.pastas), &uf, &texto)
}

/// Regiões de saúde e municípios da UF, e o escopo atual do CNES dela.
#[tauri::command]
async fn cnes_escopo_opcoes(s: Estado<'_>, uf: String) -> Result<serde_json::Value, String> {
    unidade::opcoes_de_escopo(&unidade::local(&s.pastas), &uf)
}

/// Guarda o escopo do CNES da UF (`uf`, `regiao:<código>`, `macro:<código>`, `municipio:<código>`); refaz o banco se já houver arquivos.
#[tauri::command]
async fn cnes_escopo_definir(
    s: Estado<'_>,
    uf: String,
    escopo: String,
) -> Result<serde_json::Value, String> {
    unidade::definir_escopo(&unidade::local(&s.pastas), &uf, &escopo)
}

#[tauri::command]
async fn unidade_definir(
    s: Estado<'_>,
    uf: String,
    cnes: String,
) -> Result<serde_json::Value, String> {
    unidade::definir_minha(&unidade::local(&s.pastas), &uf, &cnes)
}

#[tauri::command]
async fn unidade_limpar(s: Estado<'_>) -> Result<(), String> {
    unidade::limpar_minha(&unidade::local(&s.pastas))
}

/// Tira uma unidade da lista de troca rápida.
#[tauri::command]
async fn unidade_remover(s: Estado<'_>, uf: String, cnes: String) -> Result<(), String> {
    unidade::remover_unidade(&unidade::local(&s.pastas), &uf, &cnes)
}

/// Cadastra um terceiro contratado da unidade `uf`/`cnes`.
#[tauri::command]
async fn terceiro_adicionar(
    s: Estado<'_>,
    uf: String,
    cnes: String,
    terceiro_uf: String,
    terceiro_cnes: String,
) -> Result<serde_json::Value, String> {
    unidade::adicionar_terceiro(
        &unidade::local(&s.pastas),
        &uf,
        &cnes,
        &terceiro_uf,
        &terceiro_cnes,
    )
}

#[tauri::command]
async fn terceiro_remover(
    s: Estado<'_>,
    uf: String,
    cnes: String,
    terceiro_uf: String,
    terceiro_cnes: String,
) -> Result<(), String> {
    unidade::remover_terceiro(
        &unidade::local(&s.pastas),
        &uf,
        &cnes,
        &terceiro_uf,
        &terceiro_cnes,
    )
}

/// Uma unidade completa: a indicada (UF e CNES) ou, sem indicação, a ativa.
#[tauri::command]
async fn unidade_ver(
    s: Estado<'_>,
    competencia: Option<String>,
    uf: Option<String>,
    cnes: Option<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        let alvo = uf.as_deref().zip(cnes.as_deref());
        unidade::unidade(&unidade::local(&s.pastas), q, c, alvo)
    })
}

/// Marcador de habilitação da unidade ativa para uma lista de procedimentos.
#[tauri::command]
async fn marcadores(
    s: Estado<'_>,
    competencia: Option<String>,
    codigos: Vec<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        unidade::marcadores(&unidade::local(&s.pastas), q, c, &codigos)
    })
}

/// Procedimentos que uma unidade pode cobrar pelo cadastro.
#[tauri::command]
async fn unidade_procedimentos(
    s: Estado<'_>,
    competencia: Option<String>,
    uf: String,
    cnes: String,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        unidade::procedimentos_da_unidade(&unidade::local(&s.pastas), q, c, &uf, &cnes)
    })
}

/// Estabelecimentos por nome ou número, em todas as UFs carregadas (busca da barra).
#[tauri::command]
async fn unidades_buscar(s: Estado<'_>, texto: String) -> Result<serde_json::Value, String> {
    Ok(unidade::buscar_unidades(
        &unidade::local(&s.pastas),
        &texto,
        8,
    ))
}

/// "Minha unidade está apta?" para um procedimento. `null` sem unidade escolhida.
#[tauri::command]
async fn aptidao(
    s: Estado<'_>,
    competencia: Option<String>,
    codigo: String,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        unidade::aptidao(&unidade::local(&s.pastas), q, c, &codigo)
    })
}

/// "Quem faz na rede": município, região de saúde e UF da unidade escolhida.
#[tauri::command]
async fn rede(
    s: Estado<'_>,
    competencia: Option<String>,
    codigo: String,
    escopo: Option<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        unidade::rede(
            &unidade::local(&s.pastas),
            q,
            c,
            &codigo,
            escopo.as_deref().unwrap_or("municipio"),
        )
    })
}

// ---- Fase 4: produção do SUS (SIA, SIH) e rejeições ----

/// Situação do módulo de produção: UFs carregadas e os arquivos somados.
#[tauri::command]
async fn producao_situacao(s: Estado<'_>) -> Result<serde_json::Value, String> {
    Ok(unidade::producao::situacao_producao(&unidade::local(
        &s.pastas,
    )))
}

/// O que seria baixado (arquivos e tamanho), para o usuário confirmar antes.
#[tauri::command]
async fn producao_plano(uf: String, meses: Option<usize>) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        unidade::producao::plano_producao(&uf, meses.unwrap_or(0))
    })
    .await
    .map_err(|e| format!("falha interna ao consultar o servidor ({e})"))?
}

#[tauri::command]
fn producao_baixar(
    app: AppHandle,
    s: Estado<'_>,
    pedido: unidade::producao::PedidoProducao,
    quando: Option<Quando>,
) -> Result<Recibo, String> {
    let s = s.inner().clone();
    em_segundo_plano(
        app,
        s,
        Fonte::Producao,
        "Produção",
        quando,
        move |sv, ctx, emissor, _| {
            unidade::producao::baixar_producao(
                &unidade::local(&sv.pastas),
                &pedido,
                &ctx.cancelar,
                &unidade::repassar(emissor),
            )
        },
    )
}

#[tauri::command]
fn producao_importar(
    app: AppHandle,
    s: Estado<'_>,
    pasta: String,
    uf: String,
    quando: Option<Quando>,
) -> Result<Recibo, String> {
    let s = s.inner().clone();
    em_segundo_plano(
        app,
        s,
        Fonte::Producao,
        "Produção",
        quando,
        move |sv, _, emissor, _| {
            unidade::producao::importar_producao(
                &unidade::local(&sv.pastas),
                &PathBuf::from(pasta),
                &uf,
                &unidade::repassar(emissor),
            )
        },
    )
}

#[tauri::command]
async fn producao_apagar(s: Estado<'_>, uf: String) -> Result<String, String> {
    if s.agenda.ocupada(Fonte::Producao) {
        return Err("há um download da produção em andamento. Espere terminar ou cancele.".into());
    }
    unidade::producao::apagar_producao(&unidade::local(&s.pastas), &uf)
}

/// A chave "guardar os arquivos baixados" (padrão: desligada).
#[tauri::command]
async fn manter_brutos_obter(s: Estado<'_>) -> Result<bool, String> {
    Ok(unidade::producao::manter_brutos(&unidade::local(&s.pastas)))
}

#[tauri::command]
async fn manter_brutos_definir(s: Estado<'_>, ligada: bool) -> Result<bool, String> {
    let p = unidade::local(&s.pastas);
    unidade::producao::definir_manter_brutos(&p, ligada)?;
    Ok(unidade::producao::manter_brutos(&p))
}

/// Refaz a produção da UF dos arquivos guardados, sem baixar nada.
#[tauri::command]
fn producao_reconstruir(
    app: AppHandle,
    s: Estado<'_>,
    uf: String,
    quando: Option<Quando>,
) -> Result<Recibo, String> {
    let s = s.inner().clone();
    em_segundo_plano(
        app,
        s,
        Fonte::Producao,
        "Produção",
        quando,
        move |sv, _, emissor, _| {
            unidade::producao::reconstruir_producao(
                &unidade::local(&sv.pastas),
                &uf,
                &unidade::repassar(emissor),
            )
        },
    )
}

/// Regiões de saúde e municípios da UF, com o escopo da produção (configurado e o do banco).
#[tauri::command]
async fn producao_escopo_opcoes(s: Estado<'_>, uf: String) -> Result<serde_json::Value, String> {
    let p = unidade::local(&s.pastas);
    let mut v = unidade::opcoes_de_escopo(&p, &uf)?;
    v["atual"] = unidade::producao::escopo_da_producao(&p, &uf)
        .texto()
        .into();
    v["banco"] = unidade::producao::escopo_do_banco(&p, &uf).into();
    Ok(v)
}

/// Guarda o escopo da produção da UF; se há arquivos guardados, refaz o banco (sem rede).
#[tauri::command]
fn producao_escopo_definir(
    app: AppHandle,
    s: Estado<'_>,
    uf: String,
    escopo: String,
    quando: Option<Quando>,
) -> Result<Recibo, String> {
    let s = s.inner().clone();
    em_segundo_plano(
        app,
        s,
        Fonte::Producao,
        "Produção",
        quando,
        move |sv, _, emissor, _| {
            unidade::producao::definir_escopo_producao(
                &unidade::local(&sv.pastas),
                &uf,
                &escopo,
                &unidade::repassar(emissor),
            )
            .map(|v| v.to_string())
        },
    )
}

#[tauri::command]
async fn producao_apagar_guardados(s: Estado<'_>, uf: String) -> Result<String, String> {
    if s.agenda.ocupada(Fonte::Producao) {
        return Err("há um download da produção em andamento. Espere terminar ou cancele.".into());
    }
    unidade::producao::apagar_guardados(&unidade::local(&s.pastas), &uf)
}

/// Quem produziu o procedimento na UF da unidade escolhida (ou na `uf` pedida).
#[tauri::command]
async fn producao_procedimento(
    s: Estado<'_>,
    competencia: Option<String>,
    codigo: String,
    uf: Option<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        unidade::producao::producao_do_procedimento(
            &unidade::local(&s.pastas),
            q,
            c,
            &codigo,
            uf.as_deref(),
        )
    })
}

/// Selo "produzido na UF" e volume de 12 meses dos procedimentos de uma página da busca.
#[tauri::command]
async fn producao_volume(
    s: Estado<'_>,
    codigos: Vec<String>,
    uf: Option<String>,
) -> Result<serde_json::Value, String> {
    if codigos.len() > 500 {
        return Err("Peça no máximo 500 códigos por vez.".into());
    }
    unidade::producao::volume_na_busca(&unidade::local(&s.pastas), uf.as_deref(), &codigos)
}

/// O que a unidade produziu e o que o SIH rejeitou nela.
#[tauri::command]
async fn producao_unidade(
    s: Estado<'_>,
    competencia: Option<String>,
    uf: Option<String>,
    cnes: Option<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        let alvo = uf.as_deref().zip(cnes.as_deref());
        unidade::producao::producao_da_unidade(&unidade::local(&s.pastas), q, c, alvo)
    })
}

/// Procedimentos da unidade por valor (curva ABC), de 50 em 50, de um sistema (SIA ou SIH).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn producao_procedimentos(
    s: Estado<'_>,
    competencia: Option<String>,
    uf: Option<String>,
    cnes: Option<String>,
    origem: String,
    q: Option<String>,
    classe: Option<String>,
    ordem: Option<String>,
    desde: Option<usize>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|sig| {
        let c = s.competencia(sig, competencia.as_deref())?;
        let alvo = uf.as_deref().zip(cnes.as_deref());
        unidade::faturamento::procedimentos_da_unidade(
            &unidade::local(&s.pastas),
            sig,
            c,
            alvo,
            &origem,
            q.as_deref(),
            classe.as_deref(),
            ordem.as_deref(),
            desde.unwrap_or(0),
        )
    })
}

/// Rejeições, tendência, curva ABC, apresentado x aprovado, financiamento, leitos e pares da unidade.
#[tauri::command]
async fn faturamento_unidade(
    s: Estado<'_>,
    competencia: Option<String>,
    uf: Option<String>,
    cnes: Option<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        let alvo = uf.as_deref().zip(cnes.as_deref());
        let p = unidade::local(&s.pastas);
        s.cache_faturamento.obter(&p, c, alvo, || {
            unidade::faturamento::faturamento_da_unidade(&p, q, c, alvo)
        })
    })
}

/// Procedimentos da unidade diante da aptidão e da produção, e habilitações com a produção delas.
#[tauri::command]
async fn faturamento_procedimentos(
    s: Estado<'_>,
    competencia: Option<String>,
    uf: Option<String>,
    cnes: Option<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        let alvo = uf.as_deref().zip(cnes.as_deref());
        unidade::faturamento::procedimentos_com_producao(&unidade::local(&s.pastas), q, c, alvo)
    })
}

/// Aptidão da unidade por prioridade: resumo, uma página de um grupo e as habilitações.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn aptidao_unidade(
    s: Estado<'_>,
    competencia: Option<String>,
    uf: Option<String>,
    cnes: Option<String>,
    grupo: Option<String>,
    q: Option<String>,
    hab: Option<String>,
    desde: Option<usize>,
    so_produzidos_na_uf: Option<bool>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|sig| {
        let c = s.competencia(sig, competencia.as_deref())?;
        let alvo = uf.as_deref().zip(cnes.as_deref());
        unidade::faturamento::aptidao_da_unidade(
            &unidade::local(&s.pastas),
            sig,
            c,
            alvo,
            grupo.as_deref(),
            q.as_deref(),
            hab.as_deref(),
            desde.unwrap_or(0),
            so_produzidos_na_uf.unwrap_or(false),
        )
    })
}

/// Um procedimento na UF: série mensal, tendência, concentração, financiamento, mudanças de valor.
#[tauri::command]
async fn faturamento_procedimento(
    s: Estado<'_>,
    competencia: Option<String>,
    codigo: String,
    uf: Option<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        unidade::faturamento::faturamento_do_procedimento(
            &unidade::local(&s.pastas),
            q,
            c,
            &codigo,
            uf.as_deref(),
        )
    })
}

/// Impacto financeiro estimado das mudanças da tabela na produção.
#[tauri::command]
async fn faturamento_impacto(
    s: Estado<'_>,
    de: Option<String>,
    para: Option<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let para = s.competencia(q, para.as_deref())?;
        let de = match de.filter(|d| !d.is_empty()) {
            Some(d) => Some(Competencia::de_texto(&d).map_err(|e| e.to_string())?),
            None => None,
        };
        unidade::faturamento::impacto_das_mudancas(&unidade::local(&s.pastas), q, de, para, None)
    })
}

/// Painel do faturista da unidade ativa (tela de início).
#[tauri::command]
async fn faturamento_painel(
    s: Estado<'_>,
    competencia: Option<String>,
) -> Result<serde_json::Value, String> {
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        let p = unidade::local(&s.pastas);
        // Mesmo cache da tela de Produção: o fechamento da unidade é calculado uma vez por abertura.
        unidade::faturamento::painel_do_faturista_com(&p, q, c, |alvo| {
            s.cache_faturamento.obter(&p, c, alvo, || {
                unidade::faturamento::faturamento_da_unidade(&p, q, c, alvo)
            })
        })
    })
}

#[tauri::command]
async fn marcar_favorito(
    s: Estado<'_>,
    tipo: String,
    codigo: String,
    favorito: bool,
) -> Result<serde_json::Value, String> {
    let u = unidade::usuario(&unidade::local(&s.pastas))?;
    u.favoritar(&tipo, &codigo, favorito)
        .map_err(|e| e.to_string())?;
    json(u.marcado(&tipo, &codigo).map_err(|e| e.to_string())?)
}

#[tauri::command]
async fn anotar(
    s: Estado<'_>,
    tipo: String,
    codigo: String,
    texto: String,
) -> Result<serde_json::Value, String> {
    let u = unidade::usuario(&unidade::local(&s.pastas))?;
    u.anotar(&tipo, &codigo, &texto)
        .map_err(|e| e.to_string())?;
    json(u.marcado(&tipo, &codigo).map_err(|e| e.to_string())?)
}

#[tauri::command]
async fn marcado(s: Estado<'_>, tipo: String, codigo: String) -> Result<serde_json::Value, String> {
    json(
        unidade::usuario(&unidade::local(&s.pastas))?
            .marcado(&tipo, &codigo)
            .map_err(|e| e.to_string())?,
    )
}

/// Favoritos e anotações do tipo, com o nome de cada procedimento na competência pedida.
#[tauri::command]
async fn marcados(
    s: Estado<'_>,
    tipo: String,
    competencia: Option<String>,
) -> Result<serde_json::Value, String> {
    let itens = unidade::usuario(&unidade::local(&s.pastas))?
        .marcados(&tipo)
        .map_err(|e| e.to_string())?;
    s.com_consulta(|q| {
        let c = s.competencia(q, competencia.as_deref())?;
        unidade::marcados_com_nome(q, c, &itens)
    })
}

/// Janela de arquivo com a janela do programa como dona: sem isso o Windows pode abri-la
/// atrás do programa, que parece travado.
fn dialogo_de_arquivo(app: &AppHandle) -> tauri_plugin_dialog::FileDialogBuilder<tauri::Wry> {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;
    let dialogo = app.dialog().file();
    match app.get_webview_window("principal") {
        Some(janela) => dialogo.set_parent(&janela),
        None => dialogo,
    }
}

/// Exporta uma planilha montada pela interface. Abre a janela "Salvar como"; a extensão
/// escolhida (.xlsx ou .csv) decide o formato. Devolve `null` se o usuário desistir.
#[tauri::command]
async fn exportar(
    app: AppHandle,
    planilha: sa_query::exportar::Planilha,
    nome: String,
    aba: Option<usize>,
) -> Result<Option<String>, String> {
    planilha.validar()?;
    let limpo: String = nome
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "-_ .".contains(c) {
                c
            } else {
                '_'
            }
        })
        .take(80)
        .collect();
    let Some(destino) = dialogo_de_arquivo(&app)
        .set_title("Exportar")
        .set_file_name(format!("{limpo}.xlsx"))
        .add_filter("Planilha do Excel (.xlsx)", &["xlsx"])
        .add_filter("Texto separado por ponto e vírgula (.csv)", &["csv"])
        .blocking_save_file()
        .and_then(|p| p.into_path().ok())
    else {
        return Ok(None);
    };
    unidade::exportar(&destino, &planilha, aba.unwrap_or(0)).map(Some)
}

/// Janela do Windows para escolher a pasta de importação.
#[tauri::command]
async fn escolher_pasta(app: AppHandle) -> Option<String> {
    dialogo_de_arquivo(&app)
        .set_title("Escolha a pasta com os arquivos para importar")
        .blocking_pick_folder()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
}

/// Janela para escolher o arquivo de dados (`.dbf`/`.dbc`) ou a definição (`.def`) do "Ver arquivo".
#[tauri::command]
async fn ver_escolher(app: AppHandle, definicao: bool) -> Option<String> {
    let (titulo, nome, exts): (&str, &str, &[&str]) = if definicao {
        (
            "Escolha o arquivo de definição do TabWin",
            "Definição do TabWin (.def)",
            &["def", "DEF"],
        )
    } else {
        (
            "Escolha o arquivo de dados",
            "Dados do DATASUS (.dbc, .dbf)",
            &["dbc", "dbf", "DBC", "DBF"],
        )
    };
    dialogo_de_arquivo(&app)
        .set_title(titulo)
        .add_filter(nome, exts)
        .blocking_pick_file()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
}

/// Abre o arquivo (e o DEF, se houver) e devolve resumo, cobertura e a primeira página.
#[tauri::command]
async fn ver_abrir(
    v: tauri::State<'_, Arc<ver::Ver>>,
    caminho: String,
    definicao: Option<String>,
) -> Result<ver::ResumoVer, String> {
    let v = v.inner().clone();
    tauri::async_runtime::spawn_blocking(move || v.abrir(&caminho, definicao.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}

/// Uma página (100 registros) do arquivo aberto, a partir do registro `deslocamento`.
#[tauri::command]
async fn ver_pagina(
    v: tauri::State<'_, Arc<ver::Ver>>,
    deslocamento: usize,
) -> Result<sa_sources::tabwin_ver::Pagina, String> {
    let v = v.inner().clone();
    tauri::async_runtime::spawn_blocking(move || v.pagina(deslocamento))
        .await
        .map_err(|e| e.to_string())?
}

/// Confere os códigos de procedimento e de estabelecimento do arquivo aberto contra o SIGTAP da
/// competência (a do arquivo, se ele a traz; senão a pedida; senão a mais recente) e o CNES
/// carregado. Só contagens e códigos de tabela; nada de paciente.
#[tauri::command]
async fn ver_conferir(
    s: Estado<'_>,
    v: tauri::State<'_, Arc<ver::Ver>>,
    competencia: Option<String>,
) -> Result<serde_json::Value, String> {
    use sa_query::ver_referencia::ReferenciaVer;
    let s = s.inner().clone();
    let v = v.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let do_arquivo = v.competencia_do_arquivo();
        let (texto, origem) = match (competencia.filter(|c| !c.is_empty()), do_arquivo) {
            (Some(c), _) => (Some(c), "escolhida"),
            (None, Some(c)) => (Some(c), "do arquivo"),
            (None, None) => (None, "mais recente"),
        };
        let bancos: Vec<(String, PathBuf)> = sa_download::cnes::UFS
            .iter()
            .map(|u| {
                (
                    u.to_string(),
                    unidade::banco_cnes(&unidade::local(&s.pastas), u),
                )
            })
            .filter(|(_, p)| p.exists())
            .collect();
        // O SIGTAP pode não estar carregado: a conferência segue só com o CNES.
        let (comp_usada, campos, ufs, tem_sigtap) = match s.com_consulta(|q| {
            let comp = match texto.as_deref() {
                Some(t) => Competencia::de_texto(t).ok(),
                None => q.mais_recente().ok(),
            };
            let r = ReferenciaVer::nova(Some(q), comp, bancos.clone())
                .map_err(|e| e.to_string())?
                .com_territorio(&s.pastas.territorio_db());
            let campos = v.conferir(&r)?;
            Ok((
                comp.map(|c| c.to_string()),
                campos,
                r.ufs_cnes(),
                r.tem_sigtap(),
            ))
        }) {
            Ok(x) => x,
            Err(_) => {
                let r = ReferenciaVer::nova(None, None, bancos)
                    .map_err(|e| e.to_string())?
                    .com_territorio(&s.pastas.territorio_db());
                (None, v.conferir(&r)?, r.ufs_cnes(), false)
            }
        };
        Ok(serde_json::json!({
            "competencia": comp_usada,
            "origem_competencia": origem,
            "sigtap_carregado": tem_sigtap,
            "ufs_cnes": ufs,
            "campos": campos,
        }))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Libera da memória o arquivo aberto.
#[tauri::command]
async fn ver_fechar(v: tauri::State<'_, Arc<ver::Ver>>) -> Result<(), String> {
    v.fechar();
    Ok(())
}

/// Janela do Windows para escolher o arquivo de remessa (BPA ou APAC) a conferir.
#[tauri::command]
async fn escolher_arquivo_remessa(app: AppHandle) -> Option<String> {
    dialogo_de_arquivo(&app)
        .set_title("Escolha o arquivo de faturamento (BPA, APAC ou RAAS) para conferir")
        .add_filter(
            "Arquivo de remessa",
            &["txt", "TXT", "bpa", "apac", "raas", "BPA", "APAC", "RAAS"],
        )
        .add_filter("Todos os arquivos", &["*"])
        .blocking_pick_file()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
}

/// Janela do Windows para escolher vários arquivos de remessa de uma vez (conferência em lote).
#[tauri::command]
async fn escolher_arquivos_remessa(app: AppHandle) -> Vec<String> {
    dialogo_de_arquivo(&app)
        .set_title("Escolha os arquivos de faturamento (BPA, APAC ou RAAS) para conferir")
        .add_filter(
            "Arquivo de remessa",
            &["txt", "TXT", "bpa", "apac", "raas", "BPA", "APAC", "RAAS"],
        )
        .add_filter("Todos os arquivos", &["*"])
        .blocking_pick_files()
        .map(|v| {
            v.into_iter()
                .filter_map(|p| p.into_path().ok())
                .map(|p| p.display().to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// Maior arquivo de remessa aceito (um BPA de hospital grande tem poucas dezenas de MB).
const MAX_REMESSA: u64 = 256 * 1024 * 1024;

/// Lê um arquivo de remessa com os limites e as mensagens da conferência.
/// Mensagem de quando o cabeçalho não diz o tipo; arquivo vazio ou sem cabeçalho não tem como ser reconhecido.
fn remessa_nao_reconhecida(dados: &[u8]) -> String {
    if dados.iter().all(u8::is_ascii_whitespace) {
        return "O arquivo está vazio. Confira o arquivo.".into();
    }
    "Arquivo não reconhecido: a primeira linha deveria ter o cabeçalho BPA (#BPA#), APAC (#APAC), RAAS (#RAS#) ou CIHA. Escolha o tipo na lista ou confira o arquivo.".into()
}

fn ler_remessa(caminho: &Path) -> Result<(Vec<u8>, u64), String> {
    let meta = std::fs::metadata(caminho)
        .map_err(|e| format!("Não consegui abrir o arquivo ({e}). Escolha o arquivo de novo."))?;
    if !meta.is_file() {
        return Err(
            "O caminho escolhido não é um arquivo. Escolha o arquivo BPA, APAC, RAAS ou CIHA."
                .into(),
        );
    }
    if meta.len() > MAX_REMESSA {
        return Err(format!(
            "O arquivo tem {} MB, mais do que o programa confere ({} MB). Confira se é mesmo uma remessa BPA, APAC, RAAS ou CIHA.",
            meta.len() / 1_048_576,
            MAX_REMESSA / 1_048_576
        ));
    }
    let dados = std::fs::read(caminho).map_err(|e| {
        format!("Não consegui ler o arquivo ({e}). Feche-o em outro programa e tente de novo.")
    })?;
    Ok((dados, meta.len()))
}

/// Confere um arquivo BPA, APAC ou RAAS antes do envio. O arquivo é lido só na máquina; o relatório
/// traz linha, campo e regra, nunca o conteúdo de um campo. Com o SIGTAP da competência do
/// arquivo carregado, cruza com ele.
#[tauri::command]
async fn conferir_arquivo(
    s: Estado<'_>,
    caminho: String,
    tipo: Option<String>,
) -> Result<serde_json::Value, String> {
    use sa_query::conferencia::{TipoRemessa, conferir_remessa_completa};
    let s = s.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let caminho = PathBuf::from(caminho);
        let (dados, tamanho) = ler_remessa(&caminho)?;
        let tipo = match tipo.as_deref().filter(|t| !t.is_empty() && *t != "auto") {
            Some(t) => TipoRemessa::de_texto(t).ok_or_else(|| {
                format!("Tipo \"{t}\" não reconhecido: use BPA, APAC, RAAS ou CIHA.")
            })?,
            None => TipoRemessa::detectar(&dados).ok_or_else(|| remessa_nao_reconhecida(&dados))?,
        };
        // Sem SIGTAP carregado a conferência segue só pelo leiaute (o relatório avisa).
        // Os bancos de CNES (um por UF) importados; sem nenhum, o relatório avisa com CNE-000.
        let cnes = unidade::bancos_cnes_abertos(&unidade::local(&s.pastas));
        let producao = unidade::producao::bancos_producao_abertos(&unidade::local(&s.pastas));
        let rel = s
            .com_consulta(|q| {
                Ok(conferir_remessa_completa(
                    Some(q),
                    &cnes,
                    &producao,
                    tipo,
                    &dados,
                ))
            })
            .unwrap_or_else(|_| conferir_remessa_completa(None, &[], &[], tipo, &dados));
        let ciha = tipo == TipoRemessa::Ciha;
        let cruzou = !ciha && !rel.achados.iter().any(|a| a.regra == "SIG-000");
        let cruzou_cnes = !ciha && !rel.achados.iter().any(|a| a.regra == "CNE-000");
        // P102: quanto a tabela SIGTAP paga pela produção (só BPA e APAC com a competência
        // carregada). Falha aqui não derruba a conferência: o bloco só não aparece.
        let valor = if cruzou && matches!(tipo, TipoRemessa::Bpa | TipoRemessa::Apac) {
            s.com_consulta(|q| q.valorizar_remessa(tipo, &dados).map_err(|e| e.to_string()))
                .ok()
        } else {
            None
        };
        let nome = caminho
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        json(serde_json::json!({
            "arquivo": nome,
            "valor": valor,
            "tipo": match tipo {
                TipoRemessa::Bpa => "bpa",
                TipoRemessa::Apac => "apac",
                TipoRemessa::Raas => "raas",
                TipoRemessa::Ciha => "ciha",
            },
            "tamanho_bytes": tamanho,
            "cruzou_sigtap": cruzou,
            "cruzou_cnes": cruzou_cnes,
            "texto": rel.texto(),
            "relatorio": rel,
        }))
    })
    .await
    .map_err(|e| format!("falha interna ao conferir o arquivo ({e})"))?
}

/// Compara duas remessas do mesmo tipo (antes e depois de uma correção): o que a conferência
/// resolveu, criou e manteve, e a diferença de valor SIGTAP. Mesmo núcleo do comando
/// `comparar-remessas`. Só estrutura: regra, registro, campo e contagem; nunca valor de campo.
#[tauri::command]
async fn comparar_remessas(
    s: Estado<'_>,
    antes: String,
    depois: String,
    tipo: Option<String>,
) -> Result<serde_json::Value, String> {
    use sa_query::conferencia::{TipoRemessa, comparar_remessas as comparar};
    let s = s.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (da, _) = ler_remessa(&PathBuf::from(&antes))?;
        let (dd, _) = ler_remessa(&PathBuf::from(&depois))?;
        let reconhecer =
            |d: &[u8]| TipoRemessa::detectar(d).ok_or_else(|| remessa_nao_reconhecida(d));
        let tipo = match tipo.as_deref().filter(|t| !t.is_empty() && *t != "auto") {
            Some(t) => TipoRemessa::de_texto(t).ok_or_else(|| {
                format!("Tipo \"{t}\" não reconhecido: use BPA, APAC, RAAS ou CIHA.")
            })?,
            None => {
                let (ta, td) = (reconhecer(&da)?, reconhecer(&dd)?);
                if ta != td {
                    return Err(
                        "Os dois arquivos são de tipos diferentes. Escolha dois do mesmo tipo."
                            .into(),
                    );
                }
                ta
            }
        };
        let cnes = unidade::bancos_cnes_abertos(&unidade::local(&s.pastas));
        let producao = unidade::producao::bancos_producao_abertos(&unidade::local(&s.pastas));
        let r = s
            .com_consulta(|q| Ok(comparar(Some(q), &cnes, &producao, tipo, &da, &dd)))
            .unwrap_or_else(|_| comparar(None, &[], &[], tipo, &da, &dd));
        let mut texto = r.comparacao.texto();
        if let Some(v) = &r.valor {
            texto = format!("{texto}\n{}", v.texto());
        }
        json(serde_json::json!({
            "tipo": match tipo {
                TipoRemessa::Bpa => "bpa",
                TipoRemessa::Apac => "apac",
                TipoRemessa::Raas => "raas",
                TipoRemessa::Ciha => "ciha",
            },
            "antes": r.antes,
            "depois": r.depois,
            "comparacao": r.comparacao,
            "valor": r.valor,
            // Mesmo conteúdo nos dois arquivos (não só o mesmo nome): a comparação não tem o que mostrar.
            "conteudo_igual": da == dd,
            "texto": texto,
        }))
    })
    .await
    .map_err(|e| format!("falha interna ao comparar as remessas ({e})"))?
}

// ---- Revisão do mapa TUSS × SIGTAP ----

/// Maior planilha TUSS aceita na importação manual (a oficial tem ~1 MB).
const MAX_PLANILHA_TUSS: u64 = 128 * 1024 * 1024;
/// Maior consenso da comunidade aceito (6 mil códigos TUSS ocupam menos de 1 MB).
const MAX_CONSENSO_TUSS: u64 = 8 * 1024 * 1024;

type EstadoTuss<'a> = State<'a, Arc<tuss::Gestor>>;

async fn tuss_em_fundo<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| format!("falha interna na revisão TUSS ({e})"))?
}

#[tauri::command]
async fn tuss_estado(s: Estado<'_>, g: EstadoTuss<'_>) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || tuss::estado(&p, &g)).await
}

#[tauri::command]
async fn tuss_fila(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    situacao: String,
    busca: String,
    deslocamento: usize,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    let sit = match situacao.as_str() {
        "pendente" => sa_tuss::revisao::Situacao::Pendente,
        "mapeado" => sa_tuss::revisao::Situacao::Mapeado,
        "sem-equivalente" => sa_tuss::revisao::Situacao::SemEquivalente,
        _ => return Err("Situação desconhecida: use pendente, mapeado ou sem-equivalente.".into()),
    };
    tuss_em_fundo(move || tuss::fila(&p, &g, sit, &busca, deslocamento)).await
}

#[tauri::command]
async fn tuss_candidatos(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    codigo: String,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || tuss::candidatos(&p, &g, &codigo)).await
}

#[tauri::command]
async fn tuss_buscar_sigtap(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    busca: String,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || tuss::buscar_sigtap(&p, &g, &busca)).await
}

#[tauri::command]
async fn tuss_aceitar(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    tuss_codigo: String,
    sigtap: String,
    grau: Option<u8>,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || tuss::aceitar(&p, &g, &tuss_codigo, &sigtap, grau)).await
}

#[tauri::command]
async fn tuss_remover_par(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    tuss_codigo: String,
    sigtap: String,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || tuss::remover_par(&p, &g, &tuss_codigo, &sigtap)).await
}

#[tauri::command]
async fn tuss_sem_equivalente(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    tuss_codigo: String,
    marcar: bool,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || tuss::sem_equivalente(&p, &g, &tuss_codigo, marcar)).await
}

#[tauri::command]
async fn tuss_do_sigtap(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    codigo: String,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || tuss::ligacoes_do_sigtap(&p, &g, &codigo)).await
}

#[tauri::command]
async fn tuss_consultar(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    busca: String,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || tuss::consultar(&p, &g, &busca)).await
}

#[tauri::command]
async fn tuss_texto(s: Estado<'_>, g: EstadoTuss<'_>, qual: String) -> Result<String, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || tuss::texto(&p, &g, &qual)).await
}

/// Situação da lista de preços de medicamentos da CMED (Anvisa).
#[tauri::command]
async fn cmed_estado(s: Estado<'_>) -> Result<serde_json::Value, String> {
    let p = s.pastas.clone();
    tauri::async_runtime::spawn_blocking(move || cmed::estado(&p))
        .await
        .map_err(|e| format!("falha interna ao ler a lista da CMED ({e})"))
}

/// Há lista da CMED mais nova no servidor da Anvisa? Só avisa: não baixa.
#[tauri::command]
async fn cmed_verificar(s: Estado<'_>) -> Result<serde_json::Value, String> {
    let p = s.pastas.clone();
    tauri::async_runtime::spawn_blocking(move || cmed::verificar(&p))
        .await
        .map_err(|e| format!("falha interna ao consultar o servidor ({e})"))
}

/// Baixa a lista de preços da CMED (Anvisa) e grava o banco local.
#[tauri::command]
async fn cmed_baixar(s: Estado<'_>) -> Result<serde_json::Value, String> {
    let p = s.pastas.clone();
    tauri::async_runtime::spawn_blocking(move || cmed::baixar(&p))
        .await
        .map_err(|e| format!("falha interna ao baixar a lista da CMED ({e})"))?
}

/// Há TUSS 22 mais nova no portal da ANS? Só avisa: não baixa.
#[tauri::command]
async fn tuss_verificar(s: Estado<'_>) -> Result<serde_json::Value, String> {
    let p = s.pastas.clone();
    tauri::async_runtime::spawn_blocking(move || tuss::verificar(&p))
        .await
        .map_err(|e| format!("falha interna ao consultar o servidor ({e})"))
}

/// Baixa a planilha da TUSS 22 do portal da ANS lendo só o trecho necessário do ZIP.
#[tauri::command]
async fn tuss_baixar(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    endereco: Option<String>,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || {
        let parar = std::sync::atomic::AtomicBool::new(false);
        // Sem endereço: procura o ZIP mais novo publicado pela ANS; com endereço, usa o informado.
        let b = match endereco.filter(|e| !e.trim().is_empty()) {
            Some(end) => sa_download::tuss::baixar_planilha(&end, &parar, &mut |_| {})?,
            None => sa_download::tuss::baixar_planilha_mais_nova(&sa_tuss::hoje(), &parar)?,
        };
        let r = tuss::instalar_planilha(&p, &g, &b.bytes, &b.origem)?;
        // Quem já tem a TUSS 20 a recebe na mesma versão; falha aqui não desfaz a TUSS 22.
        if tuss::tem_tuss20(&p) {
            let _ = sa_download::tuss::baixar_tuss20_mais_nova(&sa_tuss::hoje(), &parar)
                .and_then(|n| tuss::instalar_planilha20(&p, &g, &n.bytes, &n.origem));
        }
        Ok(r)
    })
    .await
}

/// Baixa a planilha da TUSS 20 (medicamentos) do mesmo ZIP da ANS, lendo só o trecho necessário.
#[tauri::command]
async fn tuss20_baixar(s: Estado<'_>, g: EstadoTuss<'_>) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || {
        let parar = std::sync::atomic::AtomicBool::new(false);
        let b = sa_download::tuss::baixar_tuss20_mais_nova(&sa_tuss::hoje(), &parar)?;
        tuss::instalar_planilha20(&p, &g, &b.bytes, &b.origem)
    })
    .await
}

/// Estado da TUSS 20 (instalada, origem).
#[tauri::command]
async fn tuss20_estado(s: Estado<'_>) -> Result<serde_json::Value, String> {
    Ok(tuss::estado20(&s.pastas))
}

/// Medicamentos da TUSS 20 que correspondem a um item do grupo 06 do SIGTAP.
#[tauri::command]
async fn tuss20_do_sigtap(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    codigo: String,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || tuss::medicamentos_do_sigtap(&p, &g, &codigo)).await
}

/// Sentido inverso: apresentações da TUSS 20 e os itens do grupo 06 do SIGTAP ligados a elas.
#[tauri::command]
async fn tuss20_consultar(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    busca: String,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || tuss::medicamentos_consultar(&p, &g, &busca)).await
}

/// Instala a planilha da TUSS 22 que a pessoa baixou no navegador.
#[tauri::command]
async fn tuss_importar(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    caminho: String,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || {
        let c = PathBuf::from(&caminho);
        let meta = std::fs::metadata(&c).map_err(|e| {
            format!("Não consegui abrir o arquivo ({e}). Escolha a planilha de novo.")
        })?;
        if !meta.is_file() || meta.len() > MAX_PLANILHA_TUSS {
            return Err(
                "Escolha a planilha \"TUSS 22 - Procedimentos e eventos em saúde\" (.xlsx) da ANS."
                    .into(),
            );
        }
        let bytes = std::fs::read(&c).map_err(|e| {
            format!("Não consegui ler o arquivo ({e}). Feche-o em outro programa e tente de novo.")
        })?;
        tuss::instalar_planilha(
            &p,
            &g,
            &bytes,
            &format!(
                "arquivo importado: {}",
                c.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            ),
        )
    })
    .await
}

/// Instala o consenso da comunidade (`consenso.csv`) escolhido pela pessoa.
#[tauri::command]
async fn tuss_consenso_importar(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    caminho: String,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || {
        let c = PathBuf::from(&caminho);
        let meta = std::fs::metadata(&c)
            .map_err(|e| format!("Não consegui abrir o arquivo ({e}). Escolha de novo."))?;
        if !meta.is_file() || meta.len() > MAX_CONSENSO_TUSS {
            return Err("O arquivo é grande demais ou não é um arquivo. Escolha o consenso.csv publicado pelo projeto.".into());
        }
        let bytes = std::fs::read(&c).map_err(|e| {
            format!("Não consegui ler o arquivo ({e}). Feche-o em outro programa e tente de novo.")
        })?;
        tuss::importar_consenso(&p, &g, &bytes)
    })
    .await
}

#[tauri::command]
async fn tuss_participar_estado(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || Ok(colaborar::estado(&p, &g))).await
}

#[tauri::command]
async fn tuss_participar_ligar(s: Estado<'_>, ligar: bool) -> Result<serde_json::Value, String> {
    let p = s.pastas.clone();
    tuss_em_fundo(move || colaborar::ligar(&p, ligar)).await
}

#[tauri::command]
async fn tuss_participar_fila(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || colaborar::fila(&p, &g)).await
}

#[tauri::command]
async fn tuss_consenso_baixar(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || colaborar::baixar_consenso(&p, &g)).await
}

/// Há consenso da comunidade mais novo publicado? Só avisa: não instala.
#[tauri::command]
async fn tuss_consenso_verificar(s: Estado<'_>) -> Result<serde_json::Value, String> {
    let p = s.pastas.clone();
    tauri::async_runtime::spawn_blocking(move || colaborar::verificar_consenso(&p))
        .await
        .map_err(|e| format!("falha interna ao consultar o servidor ({e})"))
}

#[tauri::command]
async fn tuss_participar_enviar(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
) -> Result<serde_json::Value, String> {
    let (p, g) = (s.pastas.clone(), g.inner().clone());
    tuss_em_fundo(move || colaborar::enviar(&p, &g)).await
}

/// Janela para escolher o consenso da comunidade.
#[tauri::command]
async fn escolher_consenso_tuss(app: AppHandle) -> Option<String> {
    dialogo_de_arquivo(&app)
        .set_title("Escolha o consenso da comunidade (consenso.csv)")
        .add_filter("Arquivo CSV", &["csv", "CSV"])
        .blocking_pick_file()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
}

/// Janela para escolher a planilha da TUSS 22 baixada no navegador.
#[tauri::command]
async fn escolher_planilha_tuss(app: AppHandle) -> Option<String> {
    dialogo_de_arquivo(&app)
        .set_title("Escolha a planilha TUSS 22 (Procedimentos e eventos em saúde)")
        .add_filter("Planilha Excel", &["xlsx", "XLSX"])
        .blocking_pick_file()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
}

// ---- Conferência de XML TISS ----

/// Estado dos XSD da ANS instalados (a conferência funciona sem eles, só avisa com TIS-010).
fn estado_xsd(pasta: &std::path::Path) -> serde_json::Value {
    match sa_tiss::achar_principal(pasta) {
        Some(p) => serde_json::json!({
            "instalado": true,
            "versao": p.versao,
            "principal": p.caminho.display().to_string(),
            "pasta": pasta.display().to_string(),
        }),
        None => serde_json::json!({
            "instalado": false,
            "versao": null,
            "principal": null,
            "pasta": pasta.display().to_string(),
        }),
    }
}

#[tauri::command]
async fn tiss_xsd_estado(s: Estado<'_>) -> Result<serde_json::Value, String> {
    json(estado_xsd(&s.pastas.tiss_xsd()))
}

/// Troca a pasta dos XSD pela nova instalação (grava numa pasta vizinha e só então substitui,
/// para uma falha no meio não apagar o que já funcionava).
fn instalar_xsd(
    pasta: &std::path::Path,
    gravar: impl FnOnce(&std::path::Path) -> Result<usize, String>,
) -> Result<serde_json::Value, String> {
    let novo = pasta.with_file_name("tiss_xsd_novo");
    let _ = std::fs::remove_dir_all(&novo);
    std::fs::create_dir_all(&novo)
        .map_err(|e| format!("Não consegui criar a pasta dos XSD ({e})."))?;
    let r = gravar(&novo).and_then(|n| {
        sa_tiss::achar_principal(&novo).map(|_| n).ok_or_else(|| {
            "Os arquivos não incluem o XSD principal (tissV…_…_….xsd). Use o ZIP do Componente de Comunicação do padrão TISS.".to_string()
        })
    });
    let n = match r {
        Ok(n) => n,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&novo);
            return Err(e);
        }
    };
    let _ = std::fs::remove_dir_all(pasta);
    std::fs::rename(&novo, pasta)
        .map_err(|e| format!("Não consegui ativar os XSD ({e}). Feche outros programas que usem a pasta e tente de novo."))?;
    let mut est = estado_xsd(pasta);
    est["arquivos"] = n.into();
    Ok(est)
}

/// Janela para escolher o ZIP (ou um .xsd) do padrão TISS baixado do portal da ANS.
#[tauri::command]
async fn escolher_zip_xsd(app: AppHandle) -> Option<String> {
    dialogo_de_arquivo(&app)
        .set_title("Escolha o ZIP do Componente de Comunicação do padrão TISS")
        .add_filter("ZIP do padrão TISS", &["zip", "ZIP"])
        .blocking_pick_file()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
}

/// Janela para escolher a pasta onde o ZIP do padrão TISS foi extraído.
#[tauri::command]
async fn escolher_pasta_xsd(app: AppHandle) -> Option<String> {
    dialogo_de_arquivo(&app)
        .set_title("Escolha a pasta com os XSD do padrão TISS")
        .blocking_pick_folder()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
}

/// Instala os XSD a partir de um ZIP ou de uma pasta já extraída.
#[tauri::command]
async fn tiss_xsd_importar(s: Estado<'_>, caminho: String) -> Result<serde_json::Value, String> {
    let pasta = s.pastas.tiss_xsd();
    tauri::async_runtime::spawn_blocking(move || {
        let origem = PathBuf::from(caminho);
        let meta = std::fs::metadata(&origem).map_err(|e| {
            format!("Não consegui abrir o que você escolheu ({e}). Escolha de novo.")
        })?;
        if meta.is_dir() {
            instalar_xsd(&pasta, |d| sa_tiss::instalar_pasta(&origem, d))
        } else {
            if meta.len() > 64 * 1024 * 1024 {
                return Err("O arquivo é grande demais para ser o ZIP do padrão TISS.".into());
            }
            let bytes = std::fs::read(&origem).map_err(|e| {
                format!("Não consegui ler o arquivo ({e}). Feche-o em outro programa.")
            })?;
            instalar_xsd(&pasta, |d| sa_tiss::instalar_zip(&bytes, d))
        }
    })
    .await
    .map_err(|e| format!("falha interna ao importar os XSD ({e})"))?
}

/// Baixa os XSD do portal da ANS (página do padrão ou link do ZIP). Se o portal bloquear, a
/// mensagem manda baixar no navegador e importar.
#[tauri::command]
async fn tiss_xsd_baixar(
    s: Estado<'_>,
    endereco: Option<String>,
) -> Result<serde_json::Value, String> {
    let pasta = s.pastas.tiss_xsd();
    tauri::async_runtime::spawn_blocking(move || {
        let end = endereco
            .filter(|e| !e.trim().is_empty())
            .unwrap_or_else(|| sa_download::tiss::PAGINA_PADRAO.to_string());
        let parar = std::sync::atomic::AtomicBool::new(false);
        let (origem, bytes) = sa_download::tiss::baixar_zip(&end, &parar, &mut |_| {})?;
        // Guarda de que ZIP veio a instalação, para o vigia saber se há versão mais nova.
        instalar_xsd(&pasta, |d| {
            let n = sa_tiss::instalar_zip(&bytes, d)?;
            std::fs::write(d.join("origem.txt"), format!("{origem}\n"))
                .map_err(|e| format!("Não consegui gravar a origem dos XSD ({e})."))?;
            Ok(n)
        })
    })
    .await
    .map_err(|e| format!("falha interna ao baixar os XSD ({e})"))?
}

/// Há XSD do padrão TISS mais novo no portal da ANS? Só avisa: não baixa. Instalação à mão (sem origem
/// gravada) não tem com o que comparar e devolve `{}`.
#[tauri::command]
async fn tiss_xsd_verificar(s: Estado<'_>) -> Result<serde_json::Value, String> {
    let pasta = s.pastas.tiss_xsd();
    tauri::async_runtime::spawn_blocking(move || {
        let origem = std::fs::read_to_string(pasta.join("origem.txt")).unwrap_or_default();
        let parar = std::sync::atomic::AtomicBool::new(false);
        match sa_download::tiss::versao_nova(origem.lines().next().unwrap_or(""), &parar) {
            Ok(Some(nova)) => {
                serde_json::json!({ "nova": nova, "atual": sa_download::tuss::competencia_do_zip(&origem) })
            }
            Ok(None) => serde_json::json!({}),
            Err(e) => serde_json::json!({ "erro": e }),
        }
    })
    .await
    .map_err(|e| format!("falha interna ao consultar o servidor ({e})"))
}

/// Janela para escolher o XML TISS a conferir.
#[tauri::command]
async fn escolher_arquivo_tiss(app: AppHandle) -> Option<String> {
    dialogo_de_arquivo(&app)
        .set_title("Escolha o arquivo XML TISS para conferir")
        .add_filter("XML TISS", &["xml", "XML"])
        .add_filter("Todos os arquivos", &["*"])
        .blocking_pick_file()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
}

/// Maior XML aceito (lotes de guias grandes passam de dezenas de MB, mas não de centenas).
const MAX_TISS: u64 = 256 * 1024 * 1024;

/// Confere um XML TISS: bem-formado, raiz, hash do epílogo e, com os XSD instalados, o esquema.
/// O arquivo é lido só na máquina; o relatório nunca traz valor de campo.
#[tauri::command]
async fn conferir_tiss(
    s: Estado<'_>,
    g: EstadoTuss<'_>,
    caminho: String,
) -> Result<serde_json::Value, String> {
    let pasta = s.pastas.tiss_xsd();
    let (pastas, gestor) = (s.pastas.clone(), g.inner().clone());
    tauri::async_runtime::spawn_blocking(move || {
        let caminho = PathBuf::from(caminho);
        let meta = std::fs::metadata(&caminho)
            .map_err(|e| format!("Não consegui abrir o arquivo ({e}). Escolha o arquivo de novo."))?;
        if !meta.is_file() {
            return Err("O caminho escolhido não é um arquivo. Escolha o XML TISS.".into());
        }
        if meta.len() > MAX_TISS {
            return Err(format!(
                "O arquivo tem {} MB, mais do que o programa confere ({} MB). Confira se é mesmo um XML TISS.",
                meta.len() / 1_048_576,
                MAX_TISS / 1_048_576
            ));
        }
        let dados = std::fs::read(&caminho)
            .map_err(|e| format!("Não consegui ler o arquivo ({e}). Feche-o em outro programa e tente de novo."))?;
        let (esquemas, aviso_xsd) = match sa_tiss::achar_principal(&pasta) {
            Some(p) => match sa_tiss::Esquemas::carregar(&p.caminho) {
                Ok(e) => (Some(e), None),
                Err(e) => (None, Some(format!("Os XSD instalados não puderam ser usados ({e}). Importe-os de novo."))),
            },
            None => (None, None),
        };
        let rel = sa_tiss::conferir_xml(&dados, esquemas.as_ref());
        let ligacoes = tuss::ligacoes_do_tiss(&pastas, &gestor, &dados);
        let nome = caminho
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        json(serde_json::json!({
            "arquivo": nome,
            "tamanho_bytes": meta.len(),
            "usou_xsd": esquemas.is_some(),
            "aviso_xsd": aviso_xsd,
            "texto": rel.texto(),
            "relatorio": rel,
            "ligacoes_tuss": ligacoes,
        }))
    })
    .await
    .map_err(|e| format!("falha interna ao conferir o XML ({e})"))?
}

/// Salva o relatório da conferência em texto (janela "Salvar como"). Devolve `null` se desistir.
#[tauri::command]
async fn salvar_relatorio(
    app: AppHandle,
    nome: String,
    texto: String,
) -> Result<Option<String>, String> {
    let limpo: String = nome
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "-_ .".contains(c) {
                c
            } else {
                '_'
            }
        })
        .take(80)
        .collect();
    let csv = limpo.to_lowercase().ends_with(".csv");
    let (nome_arq, filtro, ext) = if csv {
        (limpo.clone(), "Planilha (.csv)", "csv")
    } else {
        (format!("{limpo}.txt"), "Texto (.txt)", "txt")
    };
    let Some(destino) = dialogo_de_arquivo(&app)
        .set_title("Salvar relatório")
        .set_file_name(nome_arq)
        .add_filter(filtro, &[ext])
        .blocking_save_file()
        .and_then(|p| p.into_path().ok())
    else {
        return Ok(None);
    };
    std::fs::write(&destino, texto.as_bytes()).map_err(|e| {
        format!(
            "Não consegui gravar {} ({e}). Escolha outra pasta.",
            destino.display()
        )
    })?;
    Ok(Some(destino.display().to_string()))
}

/// Pasta onde o programa guarda tudo o que grava: ao lado do executável (Windows), do arquivo
/// `.AppImage` (Linux) ou do `SIGTAP Aberto.app` (macOS). Nada vai para pastas do sistema.
fn pasta_do_programa() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| {
        format!(
            "Não foi possível localizar o executável ({e}). Copie o programa para uma pasta sua."
        )
    })?;
    // Só o Linux tem AppImage; em outro sistema a variável é ignorada.
    let appimage = if cfg!(target_os = "linux") {
        std::env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    } else {
        None
    };
    pasta_para(&exe, appimage.as_deref())
}

/// Regra da pasta de dados, separada para testar em qualquer sistema.
fn pasta_para(
    exe: &std::path::Path,
    appimage: Option<&std::path::Path>,
) -> Result<PathBuf, String> {
    const MOVER: &str = "Arraste a pasta do SIGTAP Aberto para um lugar seu (por exemplo, Documentos) e abra o programa de lá.";
    // Linux, AppImage: o executável roda de uma montagem só de leitura; vale a pasta do .AppImage.
    if let Some(a) = appimage {
        return a
            .parent()
            .map(|p| p.to_path_buf())
            .ok_or_else(|| format!("Não foi possível identificar a pasta do AppImage. {MOVER}"));
    }
    let texto = exe.to_string_lossy();
    // macOS: aberto direto do download, o sistema copia o app para uma pasta temporária só de leitura.
    if texto.contains("/AppTranslocation/") {
        return Err(format!(
            "O macOS abriu o programa numa pasta temporária, onde ele não consegue gravar. {MOVER}"
        ));
    }
    // macOS: .../SIGTAP Aberto.app/Contents/MacOS/<exe> -> pasta que contém o .app.
    let pais: Vec<&std::path::Path> = exe.ancestors().collect();
    if pais.len() > 3
        && pais[1].file_name().is_some_and(|n| n == "MacOS")
        && pais[2].file_name().is_some_and(|n| n == "Contents")
        && pais[3].extension().is_some_and(|e| e == "app")
    {
        return pais[3]
            .parent()
            .map(|p| p.to_path_buf())
            .ok_or_else(|| format!("Não foi possível identificar a pasta do programa. {MOVER}"));
    }
    exe.parent()
        .map(|p| p.to_path_buf())
        .ok_or_else(|| "Não foi possível identificar a pasta do executável. Copie o programa para uma pasta sua e abra de novo.".to_string())
}

/// Mostra um erro de abertura antes da janela existir (no macOS e no Linux não há console).
fn avisar_e_sair(msg: &str) -> ! {
    eprintln!("{msg}");
    #[cfg(target_os = "macos")]
    {
        let texto = msg.replace('\\', "\\\\").replace('"', "\\\"");
        let _ = std::process::Command::new("osascript")
            .args([
                "-e",
                &format!("display alert \"SIGTAP Aberto\" message \"{texto}\" as critical"),
            ])
            .status();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("zenity")
            .args(["--error", "--title=SIGTAP Aberto", &format!("--text={msg}")])
            .status();
    }
    std::process::exit(1);
}

/// Tempo desde o início do programa, só com `SA_PERFIL` definido (diagnóstico da abertura; nada vai ao usuário).
fn perfil(inicio: &std::time::Instant, etapa: &str) {
    if std::env::var_os("SA_PERFIL").is_some() {
        eprintln!(
            "PERFIL abertura {etapa}: {:.1} ms desde o início do programa",
            inicio.elapsed().as_secs_f64() * 1000.0
        );
    }
}

/// Pasta `dados` ao lado do programa (a mesma do serviço).
fn pasta_dados_da_janela() -> Option<PathBuf> {
    pasta_do_programa().ok().map(|p| p.join("dados"))
}

fn guardar_estado_da_janela(janela: &tauri::Window) {
    let Some(dados) = pasta_dados_da_janela() else {
        return;
    };
    if janela.is_minimized().unwrap_or(false) {
        return;
    }
    let (Ok(pos), Ok(tam), Ok(max)) = (
        janela.outer_position(),
        janela.inner_size(),
        janela.is_maximized(),
    ) else {
        return;
    };
    let atual = janela::Estado {
        x: pos.x,
        y: pos.y,
        largura: tam.width,
        altura: tam.height,
        maximizada: max,
    };
    janela::gravar(&dados, &janela::combinar(janela::ler(&dados), atual));
}

fn restaurar_estado_da_janela(janela: &tauri::WebviewWindow) {
    let Some(dados) = pasta_dados_da_janela() else {
        return;
    };
    let Some(estado) = janela::ler(&dados) else {
        return;
    };
    let monitores: Vec<janela::Area> = janela
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| {
            (
                m.position().x,
                m.position().y,
                m.size().width,
                m.size().height,
            )
        })
        .collect();
    // Monitor mudou: fica no padrão (centralizada, 1360x860).
    if !janela::cabe_na_tela(&estado, &monitores) {
        return;
    }
    let _ = janela.set_size(tauri::PhysicalSize::new(estado.largura, estado.altura));
    let _ = janela.set_position(tauri::PhysicalPosition::new(estado.x, estado.y));
    if estado.maximizada {
        let _ = janela.maximize();
    }
}

fn main() {
    let inicio = std::time::Instant::now();
    let pasta = match pasta_do_programa() {
        Ok(p) => p,
        Err(msg) => avisar_e_sair(&msg),
    };
    // Depois de uma atualização, o programa novo espera o antigo fechar e apaga os restos.
    if std::env::args().any(|a| a == "--apos-atualizacao") {
        std::thread::sleep(std::time::Duration::from_millis(1500));
    }
    if let Ok(exe) = std::env::current_exe() {
        atualizador::limpar_restos(&exe, &pasta.join("dados"));
    }
    perfil(&inicio, "pasta do programa e restos da atualização");
    let dados_webview = pasta.join("dados_webview");
    let servico = Arc::new(Servico::novo(Pastas {
        dados: pasta.join("dados"),
    }));
    // A janela abre já, com "Abrindo o programa"; a conferência e a abertura dos bancos rodam em segundo
    // plano e quem precisa dos bancos espera o fim (ver `Servico::iniciar_em_segundo_plano`).
    servico.iniciar_em_segundo_plano();
    perfil(
        &inicio,
        "serviço iniciado (versão do esquema, integridade, abrir SIGTAP)",
    );

    let para_eventos = servico.clone();
    let para_verificar = servico.clone();
    let resultado = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(servico)
        .manage(Arc::new(ver::Ver::default()))
        .manage(Arc::new(tuss::Gestor::default()))
        .invoke_handler(tauri::generate_handler![
            estado_da_abertura,
            situacao,
            simular,
            escolher_arquivo_remessa,
            escolher_arquivos_remessa,
            conferir_arquivo,
            comparar_remessas,
            tiss_xsd_estado,
            escolher_zip_xsd,
            escolher_pasta_xsd,
            tiss_xsd_importar,
            tiss_xsd_baixar,
            tiss_xsd_verificar,
            escolher_arquivo_tiss,
            conferir_tiss,
            tuss_estado,
            tuss_fila,
            tuss_candidatos,
            tuss_buscar_sigtap,
            tuss_aceitar,
            tuss_remover_par,
            tuss_sem_equivalente,
            tuss_do_sigtap,
            tuss_consultar,
            tuss_texto,
            tuss_baixar,
            tuss20_baixar,
            tuss20_estado,
            tuss20_do_sigtap,
            tuss20_consultar,
            tuss_verificar,
            cmed_estado,
            cmed_verificar,
            cmed_baixar,
            tuss_importar,
            escolher_planilha_tuss,
            tuss_consenso_importar,
            tuss_participar_estado,
            tuss_participar_ligar,
            tuss_participar_fila,
            tuss_participar_enviar,
            tuss_consenso_baixar,
            tuss_consenso_verificar,
            escolher_consenso_tuss,
            salvar_relatorio,
            arvore,
            arvore_cid,
            verificar_bancos,
            recriar_banco,
            verificar_dados,
            abrir_site,
            info_programa,
            diagnostico_suporte,
            consultar_atualizacao,
            atualizar_programa,
            buscar,
            buscar_todos,
            buscar_pagina,
            buscar_exportar,
            ficha,
            historico,
            mudou,
            ligados,
            baixar,
            importar,
            cancelar,
            ofertas,
            apagar_zips,
            escolher_pasta,
            cnes_situacao,
            cnes_baixar,
            cnes_importar,
            cnes_competencias,
            cnes_apagar,
            cnes_verificar,
            producao_verificar,
            cnes_buscar,
            cnes_escopo_opcoes,
            cnes_escopo_definir,
            unidade_definir,
            unidade_limpar,
            unidade_ver,
            unidade_remover,
            marcadores,
            terceiro_adicionar,
            terceiro_remover,
            unidade_procedimentos,
            unidades_buscar,
            aptidao,
            rede,
            producao_situacao,
            producao_plano,
            producao_baixar,
            producao_importar,
            producao_apagar,
            manter_brutos_obter,
            manter_brutos_definir,
            producao_reconstruir,
            producao_escopo_opcoes,
            producao_escopo_definir,
            producao_apagar_guardados,
            producao_procedimento,
            producao_volume,
            producao_unidade,
            faturamento_unidade,
            producao_procedimentos,
            faturamento_procedimentos,
            aptidao_unidade,
            faturamento_procedimento,
            faturamento_impacto,
            faturamento_painel,
            marcar_favorito,
            anotar,
            marcado,
            marcados,
            exportar,
            fechar_programa,
            ver_escolher,
            ver_abrir,
            ver_pagina,
            ver_conferir,
            ver_fechar
        ])
        .on_window_event(|janela, evento| {
            if let WindowEvent::CloseRequested { api, .. } = evento {
                guardar_estado_da_janela(janela);
                let servico = janela.state::<Arc<Servico>>();
                if deve_pedir_confirmacao(&servico.agenda) {
                    api.prevent_close();
                    let _ = janela.emit("pedido_de_fechar", ());
                }
            }
        })
        .setup(move |app| {
            let h = app.handle().clone();
            para_eventos.ligar_eventos(move |f| {
                let _ = h.emit("tarefa_fim", f);
            });
            let janela = WebviewWindowBuilder::new(app, "principal", WebviewUrl::App("index.html".into()))
                .title(format!("SIGTAP Aberto {}", sa_core::VERSAO))
                .inner_size(1360.0, 860.0)
                .min_inner_size(1024.0, 640.0)
                // Sem estado salvo, abre no centro do monitor; com estado salvo, restaurar_estado_da_janela reposiciona.
                .center()
                // Mesma cor de fundo da página: sem o flash preto do WebView2 antes do primeiro quadro.
                .background_color(Color(242, 244, 247, 255))
                .data_directory(dados_webview.clone());
            #[cfg(all(windows, feature = "depuracao-remota"))]
            let janela = match std::env::var("SA_DEPURACAO_PORTA").ok().and_then(|p| p.parse::<u16>().ok()) {
                // Só em compilação de desenvolvimento: o WebView2 recente ignora a variável de ambiente do
                // próprio WebView2, então a porta vai pelo mesmo canal dos argumentos que o Tauri já usa.
                Some(porta) => janela.additional_browser_args(&format!(
                    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required --remote-debugging-port={porta}"
                )),
                None => janela,
            };
            perfil(&inicio, "antes de criar a janela");
            let janela = janela.build()?;
            restaurar_estado_da_janela(&janela);
            perfil(&inicio, "janela criada");
            // Depois da janela: verificação periódica dos bancos que a abertura deixou de ler.
            let sv = para_verificar.clone();
            let h = app.handle().clone();
            let _ = std::thread::Builder::new()
                .name("verificar-bancos".into())
                .spawn(move || {
                    // A tela se atualiza sozinha quando a verificação acha problema.
                    if sv.verificar_vencidos() {
                        let _ = h.emit("integridade_aviso", ());
                    }
                });
            Ok(())
        })
        .run(tauri::generate_context!());

    if let Err(e) = resultado {
        eprintln!(
            "O SIGTAP Aberto não conseguiu abrir a janela: {e}. \
             Verifique se o Microsoft Edge WebView2 Runtime está instalado \
             (https://developer.microsoft.com/microsoft-edge/webview2/) e tente de novo."
        );
        std::process::exit(1);
    }
}

#[cfg(test)]
mod testes {
    use super::{instalar_xsd, pasta_para, url_permitida};
    use std::path::{Path, PathBuf};

    #[test]
    fn instalar_xsd_so_troca_a_pasta_quando_tem_o_xsd_principal() {
        let t = std::env::temp_dir().join(format!("sa_xsd_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let pasta = t.join("tiss_xsd");
        std::fs::create_dir_all(&pasta).unwrap();
        std::fs::write(pasta.join("antigo.txt"), "x").unwrap();
        // Sem o XSD principal: recusa e preserva o que já estava instalado.
        let e = instalar_xsd(&pasta, |d| {
            std::fs::write(d.join("outro.xsd"), "<a/>").unwrap();
            Ok(1)
        })
        .unwrap_err();
        assert!(e.contains("XSD principal"));
        assert!(pasta.join("antigo.txt").exists());
        assert!(!t.join("tiss_xsd_novo").exists());
        // Com o principal: substitui e informa a versão.
        let ok = instalar_xsd(&pasta, |d| {
            std::fs::create_dir_all(d.join("v040300")).unwrap();
            std::fs::write(d.join("v040300/tissV4_03_00.xsd"), "<a/>").unwrap();
            Ok(1)
        })
        .unwrap();
        assert_eq!(ok["versao"], "4.03.00");
        assert_eq!(ok["instalado"], true);
        assert!(!pasta.join("antigo.txt").exists());
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn pasta_de_dados_em_cada_sistema() {
        // Windows (e qualquer executável solto): a pasta do executável.
        assert_eq!(
            pasta_para(Path::new("/d/SIGTAP Aberto/sigtap-aberto.exe"), None).unwrap(),
            PathBuf::from("/d/SIGTAP Aberto")
        );
        // Linux, AppImage: a pasta do .AppImage, não a montagem temporária.
        assert_eq!(
            pasta_para(
                Path::new("/tmp/.mount_SIGTAPx/usr/bin/sigtap-aberto"),
                Some(Path::new(
                    "/home/ana/SIGTAP/SIGTAP-Aberto-linux-x64.AppImage"
                ))
            )
            .unwrap(),
            PathBuf::from("/home/ana/SIGTAP")
        );
        // macOS: a pasta que contém o .app.
        assert_eq!(
            pasta_para(
                Path::new("/Users/ana/Documents/SIGTAP Aberto/SIGTAP Aberto.app/Contents/MacOS/sigtap-aberto"),
                None
            )
            .unwrap(),
            PathBuf::from("/Users/ana/Documents/SIGTAP Aberto")
        );
        // macOS aberto direto do download (App Translocation): recusa com orientação.
        let e = pasta_para(
            Path::new("/private/var/folders/x/AppTranslocation/ABC/d/SIGTAP Aberto.app/Contents/MacOS/sigtap-aberto"),
            None,
        )
        .unwrap_err();
        assert!(e.contains("Arraste"), "{e}");
    }

    #[test]
    fn so_abre_enderecos_do_projeto_e_do_sigtap() {
        let repo = format!("https://github.com/{}", sa_core::REPOSITORIO);
        for ok in [
            sa_core::SITE_SIGTAP.to_string(),
            format!("{repo}/issues/new?title=a%20b&body=c%0Ad&labels=bug"),
            repo.clone(),
            "https://github.com/sponsors/alguem".to_string(),
            "https://github.com/alguem-1".to_string(),
            "https://cnes.datasus.gov.br/".to_string(),
            "https://novagentecnologia.com.br".to_string(),
            "mailto:contato@exemplo.com.br?subject=Oi%20mundo".to_string(),
        ] {
            assert!(url_permitida(&ok), "{ok}");
        }
        for ruim in [
            "https://exemplo.com/".to_string(),
            "file:///C:/Windows/System32/calc.exe".to_string(),
            "javascript:alert(1)".to_string(),
            format!("{repo}x/outro"),
            format!("{repo}/issues/new?title=a b"),
            "https://github.com/outro/repo".to_string(),
            "https://github.com/-x".to_string(),
            "https://github.com/x-".to_string(),
            "https://github.com/a--b".to_string(),
            format!("{repo}/\"\n"),
        ] {
            assert!(!url_permitida(&ruim), "{ruim:?}");
        }
    }
}
