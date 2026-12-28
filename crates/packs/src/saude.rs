//! Verificação de integridade dos bancos SQLite e quarentena de bancos danificados.
//!
//! A verificação abre o arquivo só para leitura: não cria nem altera nada. Um banco danificado
//! nunca é apagado: vai para uma pasta de quarentena, para o usuário ou o projeto examinarem.

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Resultado da verificação de um banco.
#[derive(Debug, Clone, Serialize)]
pub struct Verificacao {
    /// O banco passou na verificação.
    pub ok: bool,
    /// O arquivo está danificado (não abre como SQLite ou a verificação achou erro).
    /// `false` com `ok = false` significa que a verificação não pôde rodar (ex.: arquivo em uso).
    pub danificado: bool,
    /// O que a verificação encontrou, em português; no máximo 10 linhas.
    pub mensagens: Vec<String>,
}

/// Erro do SQLite que indica arquivo danificado ou que não é um banco.
pub fn erro_de_corrupcao(e: &rusqlite::Error) -> bool {
    matches!(
        e.sqlite_error_code(),
        Some(rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase)
    )
}

/// Lê o arquivo de ponta a ponta, em ordem e em blocos de 1 MiB (memória fixa), só para o sistema
/// deixá-lo em cache. A verificação rápida lê as páginas espalhadas; em HD a frio isso levou 28 a 32 s
/// para 138 MB, contra 1,6 s lendo em sequência. Erros são ignorados: a verificação decide.
pub fn esquentar(caminho: &Path) {
    use std::io::Read;
    let Ok(mut f) = std::fs::File::open(caminho) else {
        return;
    };
    let mut bloco = vec![0u8; 1 << 20];
    while matches!(f.read(&mut bloco), Ok(n) if n > 0) {}
}

/// Verifica o banco. `completo` roda `integrity_check` (confere também índices e conteúdo);
/// senão roda `quick_check`, mais rápido (cerca de 1 s para 100 MB).
pub fn verificar(caminho: &Path, completo: bool) -> Verificacao {
    if !completo {
        esquentar(caminho);
    }
    let conn = match Connection::open_with_flags(
        caminho,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) {
        Ok(c) => c,
        Err(e) => return falha(&e, "abrir o arquivo"),
    };
    let _ = conn.busy_timeout(std::time::Duration::from_secs(30));
    let pragma = if completo {
        "PRAGMA integrity_check(10)"
    } else {
        "PRAGMA quick_check(10)"
    };
    let linhas: Result<Vec<String>, rusqlite::Error> = (|| {
        let mut st = conn.prepare(pragma)?;
        st.query_map([], |r| r.get::<_, String>(0))?.collect()
    })();
    match linhas {
        Ok(l) if l.len() == 1 && l[0] == "ok" => Verificacao {
            ok: true,
            danificado: false,
            mensagens: vec![],
        },
        Ok(l) => Verificacao {
            ok: false,
            danificado: true,
            mensagens: l.into_iter().take(10).collect(),
        },
        Err(e) => falha(&e, "verificar o conteúdo"),
    }
}

/// Arquivo ao lado do banco que guarda tamanho e data de gravação de quando ele passou na verificação.
fn arquivo_da_marca(caminho: &Path) -> PathBuf {
    let mut n = caminho.as_os_str().to_owned();
    n.push(".verificado");
    PathBuf::from(n)
}

/// Tamanho e data de gravação do banco, em texto estável.
fn assinatura(caminho: &Path) -> Option<String> {
    let m = std::fs::metadata(caminho).ok()?;
    let t = m
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    Some(format!("{};{}", m.len(), t.as_nanos()))
}

fn agora_em_segundos() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Lê a marca: (assinatura do arquivo, quando foi a última verificação de verdade, em segundos).
fn ler_marca(caminho: &Path) -> Option<(String, u64)> {
    let t = std::fs::read_to_string(arquivo_da_marca(caminho)).ok()?;
    let mut p = t.trim().rsplitn(2, ';');
    let quando = p.next()?.parse().ok()?;
    Some((p.next()?.to_string(), quando))
}

/// Há diário de gravação pendente (`-journal`) ou arquivo `-wal`? Então uma gravação pode estar fora do `.db`
/// (ou foi interrompida no meio) e tamanho e data não bastam para dizer que nada mudou.
fn tem_gravacao_pendente(caminho: &Path) -> bool {
    ["-journal", "-wal"].iter().any(|sufixo| {
        let mut n = caminho.as_os_str().to_owned();
        n.push(sufixo);
        PathBuf::from(n).exists()
    })
}

/// O banco passou na verificação e não mudou (tamanho e data de gravação iguais, sem diário nem WAL
/// pendentes) desde então? A verificação rápida lê o banco inteiro (39 s em disco frio na abertura do
/// programa); sem mudança no arquivo, repeti-la a cada abertura só custa tempo. Qualquer gravação no
/// arquivo invalida a marca. Os bancos do programa usam o diário padrão (sem WAL), e um programa
/// encerrado no meio de uma gravação deixa o `-journal`, que também invalida a marca. Corrupção silenciosa
/// do disco, sem mudar tamanho nem data, é pega pela verificação periódica ([`verificacao_vencida`]).
pub fn verificado_e_sem_mudanca(caminho: &Path) -> bool {
    let Some(atual) = assinatura(caminho) else {
        return false;
    };
    !tem_gravacao_pendente(caminho) && ler_marca(caminho).is_some_and(|(a, _)| a == atual)
}

/// Guarda que o banco, como está agora, passou na verificação. `de_verdade`: a verificação rodou agora (e
/// não foi pulada); só então a data da última verificação avança. Falha ao gravar só faz a próxima abertura verificar.
pub fn marcar_verificado(caminho: &Path, de_verdade: bool) {
    if tem_gravacao_pendente(caminho) {
        return;
    }
    let Some(a) = assinatura(caminho) else {
        return;
    };
    let quando = match ler_marca(caminho) {
        Some((_, q)) if !de_verdade => q,
        _ => agora_em_segundos(),
    };
    let _ = std::fs::write(arquivo_da_marca(caminho), format!("{a};{quando}"));
}

/// Apaga a marca de um banco que saiu do lugar (quarentena): ela não vale para um arquivo novo no mesmo caminho.
pub fn apagar_marca(caminho: &Path) {
    let _ = std::fs::remove_file(arquivo_da_marca(caminho));
}

/// A última verificação de verdade é mais velha que `dias` (ou não há registro)?
pub fn verificacao_vencida(caminho: &Path, dias: u64) -> bool {
    match ler_marca(caminho) {
        Some((_, q)) => agora_em_segundos().saturating_sub(q) > dias * 86_400,
        None => true,
    }
}

fn falha(e: &rusqlite::Error, etapa: &str) -> Verificacao {
    let danificado = erro_de_corrupcao(e);
    Verificacao {
        ok: false,
        danificado,
        mensagens: vec![if danificado {
            format!("o arquivo está danificado ou não é um banco SQLite (ao {etapa}: {e})")
        } else {
            format!(
                "não foi possível {etapa} ({e}). Feche outros programas que usem o arquivo e tente de novo"
            )
        }],
    }
}

/// Como a versão do esquema gravada num banco se compara com a que este programa usa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Compatibilidade {
    /// O banco não diz a versão (vazio ou sem `sa_info`): o programa grava a dele ao abrir.
    SemVersao,
    /// Mesma versão: usa como está.
    Igual,
    /// Gravado por uma versão anterior do programa: precisa ser refeito a partir dos arquivos oficiais.
    Anterior(String),
    /// Gravado por uma versão mais nova do programa: não mexer; o usuário deve atualizar o programa.
    MaisNova(String),
}

/// Lê `sa_info.versao_esquema` sem alterar o arquivo. `Ok(None)` se o banco não tem essa informação.
pub fn versao_esquema(caminho: &Path) -> Result<Option<String>, String> {
    let conn = Connection::open_with_flags(caminho, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("não foi possível abrir {} ({e})", caminho.display()))?;
    let tem: bool = conn
        .query_row(
            "SELECT count(*) > 0 FROM sqlite_master WHERE type = 'table' AND name = 'sa_info'",
            [],
            |r| r.get(0),
        )
        .map_err(|e| format!("não foi possível ler {} ({e})", caminho.display()))?;
    if !tem {
        return Ok(None);
    }
    conn.query_row(
        "SELECT valor FROM sa_info WHERE chave = 'versao_esquema'",
        [],
        |r| r.get::<_, String>(0),
    )
    .optional()
    .map_err(|e| format!("não foi possível ler {} ({e})", caminho.display()))
}

/// Compara a versão gravada com a atual (números inteiros; texto que não é número conta como anterior).
pub fn compatibilidade(gravada: Option<&str>, atual: &str) -> Compatibilidade {
    let Some(g) = gravada else {
        return Compatibilidade::SemVersao;
    };
    if g == atual {
        return Compatibilidade::Igual;
    }
    match (g.trim().parse::<u32>(), atual.trim().parse::<u32>()) {
        (Ok(a), Ok(b)) if a > b => Compatibilidade::MaisNova(g.to_string()),
        _ => Compatibilidade::Anterior(g.to_string()),
    }
}

/// Move o banco (e os arquivos auxiliares `-wal`, `-shm`, `-journal`) para uma pasta nova
/// `<dados>/banco_com_problema_N`, junto de um `LEIAME.txt` com o motivo. Devolve a pasta.
/// Nada é apagado.
pub fn por_em_quarentena(
    caminho: &Path,
    pasta_dados: &Path,
    motivo: &str,
) -> Result<PathBuf, String> {
    guardar_em_pasta(
        caminho,
        pasta_dados,
        "banco_com_problema",
        &format!(
            "Este banco foi guardado aqui pelo SIGTAP Aberto e não está mais em uso.\r\nMotivo: {motivo}\r\n\
             O programa refez o banco a partir dos arquivos oficiais. Se o problema se repetir, \
             envie esta pasta ao projeto (ela não contém dados de paciente) ou apague-a para liberar espaço.\r\n"
        ),
    )
}

/// Move o banco (e `-wal`, `-shm`, `-journal`) para uma pasta nova `<dados>/<prefixo>_N`, com um
/// `LEIAME.txt`. Devolve a pasta. Nada é apagado.
pub fn guardar_em_pasta(
    caminho: &Path,
    pasta_dados: &Path,
    prefixo: &str,
    leiame: &str,
) -> Result<PathBuf, String> {
    let mut n = 1;
    let destino = loop {
        let d = pasta_dados.join(format!("{prefixo}_{n}"));
        if !d.exists() {
            break d;
        }
        n += 1;
    };
    std::fs::create_dir_all(&destino)
        .map_err(|e| format!("não foi possível criar {} ({e})", destino.display()))?;
    let nome = caminho
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or("caminho de banco inválido")?;
    for sufixo in ["", "-wal", "-shm", "-journal"] {
        let origem = PathBuf::from(format!("{}{sufixo}", caminho.display()));
        if origem.exists() {
            let alvo = destino.join(format!("{nome}{sufixo}"));
            std::fs::rename(&origem, &alvo).map_err(|e| {
                format!(
                    "não foi possível mover {} para {} ({e}). Feche o programa, mova o arquivo à mão e abra de novo",
                    origem.display(),
                    alvo.display()
                )
            })?;
        }
    }
    let _ = std::fs::write(destino.join("LEIAME.txt"), leiame);
    Ok(destino)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn banco_de_teste(nome: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sa_saude_{nome}_{}", std::process::id()));
        let _ = std::fs::remove_file(&d);
        let c = Connection::open(&d).unwrap();
        c.execute_batch("CREATE TABLE t(a); INSERT INTO t VALUES(1);")
            .unwrap();
        d
    }

    #[test]
    fn marca_de_verificado_vale_so_para_o_arquivo_como_estava() {
        let d = banco_de_teste("marca");
        assert!(!verificado_e_sem_mudanca(&d), "sem marca: verifica");
        assert!(verificar(&d, false).ok);
        marcar_verificado(&d, true);
        assert!(verificado_e_sem_mudanca(&d), "sem mudança: pula");
        // Qualquer gravação invalida a marca.
        Connection::open(&d)
            .unwrap()
            .execute("INSERT INTO t VALUES(2)", [])
            .unwrap();
        assert!(
            !verificado_e_sem_mudanca(&d),
            "arquivo mudou: verifica de novo"
        );
        let _ = std::fs::remove_file(&d);
        let _ = std::fs::remove_file(arquivo_da_marca(&d));
    }

    #[test]
    fn diario_ou_wal_pendente_invalida_a_marca_mesmo_sem_mudar_o_db() {
        let d = banco_de_teste("diario");
        marcar_verificado(&d, true);
        assert!(verificado_e_sem_mudanca(&d));
        // Programa encerrado no meio de uma gravação: sobra o -journal e o .db pode estar igual.
        let mut j = d.as_os_str().to_owned();
        j.push("-journal");
        let j = PathBuf::from(j);
        std::fs::write(&j, b"x").unwrap();
        assert!(!verificado_e_sem_mudanca(&d), "diário pendente: verifica");
        std::fs::remove_file(&j).unwrap();
        assert!(verificado_e_sem_mudanca(&d));
        let mut w = d.as_os_str().to_owned();
        w.push("-wal");
        let w = PathBuf::from(w);
        std::fs::write(&w, b"x").unwrap();
        assert!(!verificado_e_sem_mudanca(&d), "WAL pendente: verifica");
        std::fs::remove_file(&w).unwrap();
        let _ = std::fs::remove_file(&d);
        let _ = std::fs::remove_file(arquivo_da_marca(&d));
    }

    #[test]
    fn verificacao_de_verdade_vence_em_dias_e_pular_nao_a_renova() {
        let d = banco_de_teste("vence");
        assert!(verificacao_vencida(&d, 7), "sem marca: vencida");
        marcar_verificado(&d, true);
        assert!(!verificacao_vencida(&d, 7));
        // Marca com verificação de 8 dias atrás.
        let a = assinatura(&d).unwrap();
        let velha = agora_em_segundos() - 8 * 86_400;
        std::fs::write(arquivo_da_marca(&d), format!("{a};{velha}")).unwrap();
        assert!(verificacao_vencida(&d, 7));
        assert!(
            verificado_e_sem_mudanca(&d),
            "vencida não impede pular na abertura"
        );
        // Abertura que pulou não renova; verificação de verdade renova.
        marcar_verificado(&d, false);
        assert!(verificacao_vencida(&d, 7));
        marcar_verificado(&d, true);
        assert!(!verificacao_vencida(&d, 7));
        apagar_marca(&d);
        assert!(
            !verificado_e_sem_mudanca(&d),
            "marca apagada (banco foi para a quarentena)"
        );
        let _ = std::fs::remove_file(&d);
        let _ = std::fs::remove_file(arquivo_da_marca(&d));
    }

    #[test]
    fn banco_danificado_depois_da_marca_e_pego_na_proxima_verificacao() {
        let d = banco_de_teste("corrompido");
        marcar_verificado(&d, true);
        assert!(verificado_e_sem_mudanca(&d));
        // Estraga o conteúdo (muda o tamanho e a data): a marca não vale mais e a verificação acusa.
        let mut b = std::fs::read(&d).unwrap();
        b.extend(std::iter::repeat_n(0xFFu8, 5000));
        for x in b.iter_mut().take(200).skip(100) {
            *x = 0xAB;
        }
        std::fs::write(&d, b).unwrap();
        assert!(!verificado_e_sem_mudanca(&d));
        assert!(verificar(&d, false).danificado);
        let _ = std::fs::remove_file(&d);
        let _ = std::fs::remove_file(arquivo_da_marca(&d));
    }

    #[test]
    fn compara_versoes_do_esquema() {
        assert_eq!(compatibilidade(None, "2"), Compatibilidade::SemVersao);
        assert_eq!(compatibilidade(Some("2"), "2"), Compatibilidade::Igual);
        assert_eq!(
            compatibilidade(Some("1"), "2"),
            Compatibilidade::Anterior("1".into())
        );
        assert_eq!(
            compatibilidade(Some("3"), "2"),
            Compatibilidade::MaisNova("3".into())
        );
        assert_eq!(
            compatibilidade(Some("x"), "2"),
            Compatibilidade::Anterior("x".into())
        );
    }

    #[test]
    fn le_a_versao_sem_alterar_o_banco() {
        let d = pasta("versao");
        let vazio = d.join("vazio.db");
        Connection::open(&vazio)
            .unwrap()
            .execute_batch("CREATE TABLE t(x)")
            .unwrap();
        assert_eq!(versao_esquema(&vazio).unwrap(), None);
        let com = d.join("com.db");
        Connection::open(&com)
            .unwrap()
            .execute_batch("CREATE TABLE sa_info(chave TEXT PRIMARY KEY, valor TEXT); INSERT INTO sa_info VALUES('versao_esquema','7')")
            .unwrap();
        let antes = std::fs::read(&com).unwrap();
        assert_eq!(versao_esquema(&com).unwrap().as_deref(), Some("7"));
        assert_eq!(std::fs::read(&com).unwrap(), antes);
        let _ = std::fs::remove_dir_all(&d);
    }

    fn pasta(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("sa_saude_{nome}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn banco_com_dados(p: &Path) {
        let mut c = Connection::open(p).unwrap();
        c.execute_batch("CREATE TABLE t(id INTEGER PRIMARY KEY, x TEXT); CREATE INDEX i ON t(x);")
            .unwrap();
        let c = c.transaction().unwrap();
        for i in 0..20000 {
            c.execute(
                "INSERT INTO t(x) VALUES (?1)",
                [format!("linha {i} {}", "z".repeat(60))],
            )
            .unwrap();
        }
        c.commit().unwrap();
    }

    #[test]
    fn banco_sao_passa_nas_duas_verificacoes() {
        let d = pasta("sao");
        let p = d.join("a.db");
        banco_com_dados(&p);
        assert!(verificar(&p, false).ok);
        assert!(verificar(&p, true).ok);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn arquivo_que_nao_e_banco_e_danificado() {
        let d = pasta("lixo");
        let p = d.join("a.db");
        std::fs::write(&p, vec![0x41u8; 8192]).unwrap();
        let v = verificar(&p, false);
        assert!(!v.ok && v.danificado, "{v:?}");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn paginas_do_meio_estragadas_sao_achadas_e_vao_para_quarentena() {
        let d = pasta("meio");
        let p = d.join("a.db");
        banco_com_dados(&p);
        let mut b = std::fs::read(&p).unwrap();
        assert!(b.len() > 200_000);
        // Estraga um trecho do meio (páginas de dados e de índice), mantendo o cabeçalho.
        for x in &mut b[100_000..130_000] {
            *x = 0xFF;
        }
        std::fs::write(&p, &b).unwrap();
        let v = verificar(&p, true);
        assert!(!v.ok && v.danificado, "{v:?}");
        assert!(!v.mensagens.is_empty());
        let q = por_em_quarentena(&p, &d, "teste").unwrap();
        assert!(!p.exists());
        assert!(q.join("a.db").exists() && q.join("LEIAME.txt").exists());
        // Segunda quarentena usa outra pasta e não sobrescreve a primeira.
        banco_com_dados(&p);
        let q2 = por_em_quarentena(&p, &d, "teste").unwrap();
        assert_ne!(q, q2);
        assert!(q.join("a.db").exists());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn esquentar_nao_altera_o_arquivo_e_ignora_o_que_nao_existe() {
        let p = pasta("esquentar");
        let db = p.join("e.db");
        banco_com_dados(&db);
        let antes = std::fs::read(&db).unwrap();
        esquentar(&db);
        esquentar(&p.join("nao_existe.db"));
        assert_eq!(std::fs::read(&db).unwrap(), antes);
        assert!(verificar(&db, false).ok);
    }

    #[test]
    fn arquivo_inexistente_nao_e_tratado_como_danificado() {
        let d = pasta("falta");
        let v = verificar(&d.join("nao_existe.db"), false);
        assert!(!v.ok && !v.danificado, "{v:?}");
        let _ = std::fs::remove_dir_all(d);
    }
}
