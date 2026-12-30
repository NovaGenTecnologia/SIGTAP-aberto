//! Download e importação dos ZIPs do SIGTAP.
//!
//! Fonte: `ftp2.datasus.gov.br/pub/sistemas/tup/downloads` (catalogo/fontes.toml, [sigtap]).
//! O FTP guarda só a versão mais nova de cada competência; uma versão remota mais nova que a
//! local é uma republicação e deve ser baixada.

use crate::cortesia::{Cortesia, ErroDownload};
use crate::ftp::{Entrada, Ftp};
use sa_core::Competencia;
use sa_sources::sigtap::{ZipSigtap, interpretar_nome};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const SERVIDOR: &str = "ftp2.datasus.gov.br";
pub const PASTA: &str = "/pub/sistemas/tup/downloads";

#[cfg(feature = "servidor-local")]
pub fn servidor() -> &'static str {
    "127.0.0.1"
}
#[cfg(not(feature = "servidor-local"))]
pub fn servidor() -> &'static str {
    SERVIDOR
}
#[cfg(feature = "servidor-local")]
pub fn cortesia_da_prova(c: &Cortesia) -> Cortesia {
    Cortesia {
        porta: 1,
        ..c.clone()
    }
}
#[cfg(not(feature = "servidor-local"))]
pub fn cortesia_da_prova(c: &Cortesia) -> Cortesia {
    c.clone()
}

/// ZIP disponível no servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disponivel {
    pub competencia: Competencia,
    pub nome: String,
    pub versao: Option<String>,
    pub tamanho: u64,
}

/// ZIPs do SIGTAP numa listagem, um por competência (a versão mais nova).
pub fn disponiveis(entradas: &[Entrada]) -> Vec<Disponivel> {
    let mut por_comp: BTreeMap<Competencia, Disponivel> = BTreeMap::new();
    for e in entradas {
        let (Some(t), Some(n)) = (e.tamanho, interpretar_nome(&e.nome)) else {
            continue;
        };
        let d = Disponivel {
            competencia: n.competencia,
            nome: e.nome.clone(),
            versao: n.versao,
            tamanho: t,
        };
        match por_comp.get(&n.competencia) {
            Some(atual) if atual.versao >= d.versao => {}
            _ => {
                por_comp.insert(n.competencia, d);
            }
        }
    }
    por_comp.into_values().collect()
}

/// ZIPs do SIGTAP já presentes numa pasta local: competência → (versão, caminho).
pub fn locais(pasta: &Path) -> BTreeMap<Competencia, (Option<String>, PathBuf)> {
    let mut m: BTreeMap<Competencia, (Option<String>, PathBuf)> = BTreeMap::new();
    let Ok(rd) = std::fs::read_dir(pasta) else {
        return m;
    };
    for e in rd.flatten() {
        let nome = e.file_name().to_string_lossy().into_owned();
        if let Some(n) = interpretar_nome(&nome) {
            match m.get(&n.competencia) {
                Some((v, _)) if *v >= n.versao => {}
                _ => {
                    m.insert(n.competencia, (n.versao, e.path()));
                }
            }
        }
    }
    m
}

/// O que baixar: competências que não existem na pasta ou cuja versão remota é mais nova.
pub fn planejar(
    disp: &[Disponivel],
    pasta: &Path,
    filtro: impl Fn(Competencia) -> bool,
) -> Vec<Disponivel> {
    let ja = locais(pasta);
    disp.iter()
        .filter(|d| filtro(d.competencia))
        .filter(|d| match ja.get(&d.competencia) {
            None => true,
            Some((v, _)) => d.versao > *v,
        })
        .cloned()
        .collect()
}

/// Lista o servidor oficial.
pub fn listar_servidor(cortesia: &Cortesia) -> Result<Vec<Disponivel>, ErroDownload> {
    listar_de(servidor(), PASTA, &cortesia_da_prova(cortesia))
}

/// Lista os ZIPs do SIGTAP de um servidor FTP (o oficial, ou um falso nos testes).
pub fn listar_de(
    servidor: &str,
    pasta: &str,
    cortesia: &Cortesia,
) -> Result<Vec<Disponivel>, ErroDownload> {
    let mut f = Ftp::conectar(servidor, cortesia.porta, cortesia.tempo_limite)?;
    let e = f.listar(pasta)?;
    f.sair();
    Ok(disponiveis(&e))
}

/// Baixa os ZIPs do plano do FTP oficial para `pasta`, um por vez, com cortesia; cada arquivo
/// só entra na pasta depois de validado. Devolve os caminhos finais.
pub fn baixar(
    plano: &[Disponivel],
    pasta: &Path,
    cortesia: &Cortesia,
    cancelar: &std::sync::atomic::AtomicBool,
    progresso: impl FnMut(crate::cortesia::Evento),
) -> Result<Vec<PathBuf>, ErroDownload> {
    baixar_de(
        servidor(),
        PASTA,
        plano,
        pasta,
        &cortesia_da_prova(cortesia),
        cancelar,
        progresso,
    )
}

/// Como [`baixar`], de um servidor e pasta remota dados.
pub fn baixar_de(
    servidor: &str,
    pasta_remota: &str,
    plano: &[Disponivel],
    pasta: &Path,
    cortesia: &Cortesia,
    cancelar: &std::sync::atomic::AtomicBool,
    progresso: impl FnMut(crate::cortesia::Evento),
) -> Result<Vec<PathBuf>, ErroDownload> {
    let pedidos: Vec<crate::cortesia::Pedido> = plano
        .iter()
        .map(|d| crate::cortesia::Pedido {
            pasta_remota: pasta_remota.into(),
            nome: d.nome.clone(),
            tamanho: d.tamanho,
        })
        .collect();
    let nomes: BTreeMap<PathBuf, String> = pedidos
        .iter()
        .flat_map(|p| {
            [format!("{}.parcial", p.nome), p.nome.clone()]
                .map(|arquivo| (pasta.join(arquivo), p.nome.clone()))
        })
        .collect();
    crate::cortesia::baixar_lista(
        servidor,
        &pedidos,
        pasta,
        cortesia,
        cancelar,
        progresso,
        |p| validar_zip(p, nomes.get(p).map(String::as_str).unwrap_or_default()),
    )
}

/// Confere que um arquivo é um ZIP do SIGTAP legível (nome, limites e todas as tabelas).
/// `nome_oficial` é o nome com que ele vai ficar guardado.
pub fn validar_zip(arquivo: &Path, nome_oficial: &str) -> Result<(), String> {
    let mut z = ZipSigtap::abrir_como(arquivo, nome_oficial).map_err(|e| e.to_string())?;
    let tabelas = z.tabelas();
    if tabelas.is_empty() {
        return Err("nenhuma tabela no ZIP. Confira se é o ZIP da Tabela Unificada do SIGTAP e, se não for, baixe de novo".to_string());
    }
    for t in tabelas {
        z.ler_tabela(&t).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Resultado da importação: arquivos copiados e recusados (nome, motivo).
pub type Importacao = (Vec<PathBuf>, Vec<(String, String)>);

/// Modo manual: copia para `destino` os ZIPs do SIGTAP válidos encontrados em `origem`
/// (para rede que bloqueia FTP). Devolve (copiados, recusados com motivo).
pub fn importar_pasta(origem: &Path, destino: &Path) -> Result<Importacao, ErroDownload> {
    std::fs::create_dir_all(destino)
        .map_err(|e| ErroDownload::Arquivo(destino.to_path_buf(), e.to_string()))?;
    let mut ok = Vec::new();
    let mut recusados = Vec::new();
    let rd = std::fs::read_dir(origem)
        .map_err(|e| ErroDownload::Arquivo(origem.to_path_buf(), e.to_string()))?;
    let mut nomes: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    nomes.sort();
    for p in nomes {
        let nome = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if interpretar_nome(&nome).is_none() {
            continue;
        }
        match validar_zip(&p, &nome) {
            Ok(()) => {
                let alvo = destino.join(&nome);
                if alvo != p {
                    guardar_anterior(&alvo, &p)?;
                    std::fs::copy(&p, &alvo)
                        .map_err(|e| ErroDownload::Arquivo(alvo.clone(), e.to_string()))?;
                }
                ok.push(alvo);
            }
            Err(e) => recusados.push((nome, e)),
        }
    }
    Ok((ok, recusados))
}

/// Pasta (dentro de `dados\zips`) onde ficam as versões trocadas por outra de mesmo nome.
pub const PASTA_ANTERIORES: &str = "anteriores";

/// Se já existe `alvo` com o mesmo nome mas conteúdo diferente de `novo` (republicação que não mudou
/// o carimbo do nome), move o antigo para `anteriores\<nome>_<sha8>.zip` antes de ser sobrescrito.
/// Nada se perde e `locais` não enxerga a subpasta. Devolve o caminho guardado, se houve troca.
fn guardar_anterior(alvo: &Path, novo: &Path) -> Result<Option<PathBuf>, ErroDownload> {
    use sha2::{Digest, Sha256};
    let erro = |p: &Path, e: std::io::Error| ErroDownload::Arquivo(p.to_path_buf(), e.to_string());
    if !alvo.is_file() {
        return Ok(None);
    }
    let velho = std::fs::read(alvo).map_err(|e| erro(alvo, e))?;
    let atual = std::fs::read(novo).map_err(|e| erro(novo, e))?;
    if velho == atual {
        return Ok(None);
    }
    let hash = Sha256::digest(&velho);
    let curto: String = hash.iter().take(4).map(|b| format!("{b:02x}")).collect();
    let pasta = alvo
        .parent()
        .unwrap_or(Path::new("."))
        .join(PASTA_ANTERIORES);
    std::fs::create_dir_all(&pasta).map_err(|e| erro(&pasta, e))?;
    let nome = alvo
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let guardado = pasta.join(format!("{nome}_{curto}.zip"));
    if guardado.exists() {
        std::fs::remove_file(alvo).map_err(|e| erro(alvo, e))?;
    } else {
        std::fs::rename(alvo, &guardado).map_err(|e| erro(&guardado, e))?;
    }
    Ok(Some(guardado))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn republicacao_com_o_mesmo_nome_guarda_a_anterior() {
        let dir = std::env::temp_dir().join(format!("sa-dl-anterior-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let alvo = dir.join("TabelaUnificada_202609_v2612081050.zip");
        let novo = dir.join("novo.bin");
        std::fs::write(&novo, b"versao B").unwrap();
        // Não existe: nada a guardar.
        assert_eq!(guardar_anterior(&alvo, &novo).unwrap(), None);
        // Igual: nada a guardar.
        std::fs::write(&alvo, b"versao B").unwrap();
        assert_eq!(guardar_anterior(&alvo, &novo).unwrap(), None);
        assert!(alvo.exists());
        // Diferente: a antiga vai para anteriores\ com o hash no nome e o alvo sai do caminho.
        std::fs::write(&alvo, b"versao A").unwrap();
        let g = guardar_anterior(&alvo, &novo).unwrap().unwrap();
        assert_eq!(std::fs::read(&g).unwrap(), b"versao A");
        assert!(g.starts_with(dir.join(PASTA_ANTERIORES)));
        assert!(!alvo.exists());
        assert!(
            locais(&dir).is_empty(),
            "a subpasta não conta como ZIP corrente"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn e(nome: &str, t: u64) -> Entrada {
        Entrada {
            nome: nome.into(),
            tamanho: Some(t),
        }
    }

    #[test]
    fn escolhe_versao_mais_nova_e_ignora_o_resto() {
        let l = vec![
            e("TabelaUnificada_202608_v2608141139.zip", 10),
            e("TabelaUnificada_202609_v2609171117.zip", 20),
            e("TabelaUnificada_202609_v2610011200.zip", 21),
            e("sigtap-setup-1.4.1703301403.exe", 5),
            e("TabelaUnificada_200801.zip", 1),
            Entrada {
                nome: "notastecnicas".into(),
                tamanho: None,
            },
        ];
        let d = disponiveis(&l);
        assert_eq!(d.len(), 3);
        assert_eq!(d[2].nome, "TabelaUnificada_202609_v2610011200.zip");
        assert_eq!(d[0].competencia.to_string(), "200801");
    }

    #[test]
    fn planeja_so_o_que_falta_ou_foi_republicado() {
        let dir = std::env::temp_dir().join(format!("sa-dl-plan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("TabelaUnificada_202608_v2608141139.zip"), b"x").unwrap();
        std::fs::write(dir.join("TabelaUnificada_202609_v2609171117.zip"), b"x").unwrap();
        let d = disponiveis(&[
            e("TabelaUnificada_202607_v2607101010.zip", 1),
            e("TabelaUnificada_202608_v2608141139.zip", 1),
            e("TabelaUnificada_202609_v2610011200.zip", 1),
        ]);
        let p = planejar(&d, &dir, |_| true);
        let nomes: Vec<_> = p.iter().map(|x| x.nome.as_str()).collect();
        assert_eq!(
            nomes,
            [
                "TabelaUnificada_202607_v2607101010.zip",
                "TabelaUnificada_202609_v2610011200.zip"
            ]
        );
        let so_ultima = planejar(&d, &dir, |c| c.to_string() == "202607");
        assert_eq!(so_ultima.len(), 1);
    }
}
