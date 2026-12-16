//! Instalação dos XSD oficiais da ANS numa pasta do programa: a partir de um ZIP baixado do
//! portal da ANS, de uma pasta já extraída ou de um único .xsd. Só arquivos .xsd são gravados;
//! caminhos fora da pasta de destino são recusados e há limites de tamanho (ZIP não confiável).

use std::io::Read;
use std::path::{Component, Path, PathBuf};

const MAX_ARQUIVOS: usize = 2_000;
const MAX_POR_ARQUIVO: u64 = 32 * 1024 * 1024;
const MAX_TOTAL: u64 = 256 * 1024 * 1024;

/// XSD principal encontrado numa pasta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Principal {
    pub caminho: PathBuf,
    /// Versão do padrão de comunicação, como `4.03.00`.
    pub versao: String,
}

fn caminho_seguro(nome: &str) -> Option<PathBuf> {
    let p = Path::new(nome);
    let mut saida = PathBuf::new();
    for c in p.components() {
        match c {
            Component::Normal(s) => saida.push(s),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!saida.as_os_str().is_empty()).then_some(saida)
}

fn e_xsd(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("xsd"))
}

fn gravar(destino: &Path, relativo: &Path, dados: &[u8]) -> Result<(), String> {
    let alvo = destino.join(relativo);
    if let Some(pai) = alvo.parent() {
        std::fs::create_dir_all(pai)
            .map_err(|e| format!("não consegui criar {}: {e}", pai.display()))?;
    }
    std::fs::write(&alvo, dados).map_err(|e| format!("não consegui gravar {}: {e}", alvo.display()))
}

/// Extrai os .xsd de um ZIP para `destino`, mantendo as subpastas. Devolve quantos gravou.
pub fn instalar_zip(zip_bytes: &[u8], destino: &Path) -> Result<usize, String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes))
        .map_err(|_| "O arquivo não é um ZIP válido. Baixe de novo o ZIP do padrão TISS (Componente de Comunicação) no portal da ANS.".to_string())?;
    if zip.len() > MAX_ARQUIVOS {
        return Err(format!(
            "O ZIP tem {} entradas, mais do que o esperado para o padrão TISS.",
            zip.len()
        ));
    }
    let (mut total, mut n) = (0u64, 0usize);
    for i in 0..zip.len() {
        let mut f = zip
            .by_index(i)
            .map_err(|e| format!("ZIP com entrada ilegível ({e})"))?;
        if f.is_dir() {
            continue;
        }
        let Ok(nome) = f.name() else { continue };
        let Some(rel) = caminho_seguro(&nome) else {
            continue;
        };
        if !e_xsd(&rel) {
            continue;
        }
        let mut dados = Vec::new();
        f.by_ref()
            .take(MAX_POR_ARQUIVO + 1)
            .read_to_end(&mut dados)
            .map_err(|e| format!("falha ao ler {} do ZIP ({e})", rel.display()))?;
        if dados.len() as u64 > MAX_POR_ARQUIVO {
            return Err(format!(
                "{} é grande demais para um XSD; o ZIP foi recusado.",
                rel.display()
            ));
        }
        total += dados.len() as u64;
        if total > MAX_TOTAL {
            return Err("Os XSD do ZIP passam do limite de segurança; o ZIP foi recusado.".into());
        }
        gravar(destino, &rel, &dados)?;
        n += 1;
    }
    if n == 0 {
        return Err("O ZIP não contém arquivos .xsd. Use o ZIP do Componente de Comunicação do padrão TISS.".into());
    }
    Ok(n)
}

/// Copia os .xsd de uma pasta (recursivo, com os mesmos limites) para `destino`.
pub fn instalar_pasta(origem: &Path, destino: &Path) -> Result<usize, String> {
    fn rec(
        base: &Path,
        atual: &Path,
        destino: &Path,
        n: &mut usize,
        total: &mut u64,
    ) -> Result<(), String> {
        let lista = std::fs::read_dir(atual)
            .map_err(|e| format!("não consegui ler a pasta {}: {e}", atual.display()))?;
        for ent in lista.flatten() {
            let p = ent.path();
            let tipo = ent.file_type().map_err(|e| e.to_string())?;
            if tipo.is_dir() {
                rec(base, &p, destino, n, total)?;
            } else if tipo.is_file() && e_xsd(&p) {
                let meta = ent.metadata().map_err(|e| e.to_string())?;
                *total += meta.len();
                *n += 1;
                if meta.len() > MAX_POR_ARQUIVO || *total > MAX_TOTAL || *n > MAX_ARQUIVOS {
                    return Err("A pasta tem XSD grandes ou numerosos demais; escolha só a pasta do padrão TISS.".into());
                }
                let dados = std::fs::read(&p)
                    .map_err(|e| format!("não consegui ler {}: {e}", p.display()))?;
                let rel = p.strip_prefix(base).map_err(|e| e.to_string())?;
                gravar(destino, rel, &dados)?;
            }
        }
        Ok(())
    }
    let (mut n, mut total) = (0usize, 0u64);
    rec(origem, origem, destino, &mut n, &mut total)?;
    if n == 0 {
        return Err("A pasta não tem arquivos .xsd. Escolha a pasta onde o ZIP do padrão TISS foi extraído.".into());
    }
    Ok(n)
}

/// Procura o XSD principal de comunicação (`tissV<maior>_<menor>_<patch>.xsd`) na pasta, em
/// qualquer subpasta, e devolve o de maior versão.
pub fn achar_principal(pasta: &Path) -> Option<Principal> {
    fn rec(p: &Path, melhor: &mut Option<((u32, u32, u32), PathBuf)>, nivel: u32) {
        if nivel > 6 {
            return;
        }
        let Ok(lista) = std::fs::read_dir(p) else {
            return;
        };
        for ent in lista.flatten() {
            let c = ent.path();
            if c.is_dir() {
                rec(&c, melhor, nivel + 1);
            } else if let Some(v) = c
                .file_name()
                .and_then(|n| n.to_str())
                .and_then(versao_do_nome)
                && melhor.as_ref().is_none_or(|(m, _)| v > *m)
            {
                *melhor = Some((v, c));
            }
        }
    }
    let mut melhor = None;
    rec(pasta, &mut melhor, 0);
    melhor.map(|((a, b, c), caminho)| Principal {
        caminho,
        versao: format!("{a}.{b:02}.{c:02}"),
    })
}

/// `tissV4_03_00.xsd` → (4, 3, 0). Recusa `tissMonitoramentoV…`, `tissSimpleTypesV…` etc.
fn versao_do_nome(nome: &str) -> Option<(u32, u32, u32)> {
    let resto = nome
        .strip_prefix("tissV")
        .or_else(|| nome.strip_prefix("TissV"))?;
    let resto = resto
        .strip_suffix(".xsd")
        .or_else(|| resto.strip_suffix(".XSD"))?;
    let mut it = resto.split('_').map(|x| x.parse::<u32>().ok());
    let v = (it.next()??, it.next()??, it.next()??);
    it.next().is_none().then_some(v)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;

    fn zip_de(itens: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut z = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
            for (n, d) in itens {
                z.start_file(*n, zip::write::SimpleFileOptions::default())
                    .unwrap();
                z.write_all(d).unwrap();
            }
            z.finish().unwrap();
        }
        buf
    }

    #[test]
    fn extrai_so_xsd_e_acha_a_maior_versao() {
        let z = zip_de(&[
            ("v040300/tissV4_03_00.xsd", b"<a/>"),
            ("v040300/tissSimpleTypesV4_03_00.xsd", b"<a/>"),
            ("v010601/tissV1_06_01.xsd", b"<a/>"),
            ("leia-me.txt", b"x"),
        ]);
        let t = tempfile::tempdir().unwrap();
        assert_eq!(instalar_zip(&z, t.path()).unwrap(), 3);
        assert!(!t.path().join("leia-me.txt").exists());
        let p = achar_principal(t.path()).unwrap();
        assert_eq!(p.versao, "4.03.00");
        assert!(p.caminho.ends_with("v040300/tissV4_03_00.xsd"));
    }

    #[test]
    fn recusa_caminho_que_escapa_e_zip_sem_xsd() {
        let z = zip_de(&[("../fora.xsd", b"<a/>"), ("a.txt", b"x")]);
        let t = tempfile::tempdir().unwrap();
        let e = instalar_zip(&z, &t.path().join("d")).unwrap_err();
        assert!(e.contains("não contém"));
        assert!(!t.path().join("fora.xsd").exists());
        assert!(instalar_zip(b"nao e zip", t.path()).is_err());
    }

    #[test]
    fn copia_pasta_e_nome_de_versao() {
        let o = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(o.path().join("v1")).unwrap();
        std::fs::write(o.path().join("v1/tissV4_03_00.xsd"), "<a/>").unwrap();
        let d = tempfile::tempdir().unwrap();
        assert_eq!(instalar_pasta(o.path(), d.path()).unwrap(), 1);
        assert!(achar_principal(d.path()).is_some());
        assert_eq!(versao_do_nome("tissMonitoramentoV1_06_01.xsd"), None);
        assert_eq!(versao_do_nome("tissV4_03_00.xsd"), Some((4, 3, 0)));
    }
}
