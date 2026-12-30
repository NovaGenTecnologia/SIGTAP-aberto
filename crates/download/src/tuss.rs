//! Download da TUSS 22 (procedimentos) no portal da ANS.
//!
//! O pacote da terminologia tem centenas de MB e a tela só precisa de uma planilha de ~1 MB.
//! Por isso o programa lê o ZIP **por faixas de bytes** (HTTP Range): busca o índice no fim do
//! arquivo e baixa só a planilha da TUSS 22. Se o servidor não aceitar faixas, o erro manda
//! baixar no navegador e importar a planilha. A tabela TUSS nunca vai ao repositório.

use crate::cortesia::{Cortesia, Evento};
use crate::http::{ErroHttp, Http};
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::sync::atomic::AtomicBool;

/// Página da terminologia TUSS no portal da ANS. Muda de endereço com o tempo: a tela deixa colar
/// outro endereço (da página ou do ZIP).
pub const PAGINA_PADRAO: &str = "https://www.gov.br/ans/pt-br/assuntos/prestadores/terminologia-unificada-da-saude-suplementar-tuss";

/// Pasta e prefixo do ZIP da terminologia no portal da ANS; o nome termina com a competência
/// (AAAAMM) da versão, ex.: `..._202611.zip`. Conferido no Windows em 23/12/2026 (a página do
/// Padrão TISS não leva ao ZIP e o endereço antigo dava 404).
const ZIP_ANS: &str =
    "https://www.ans.gov.br/arquivos/extras/tiss/Padrao_TISS_Representacao_de_Conceitos_em_Saude_";
/// Quantos meses para trás a busca do ZIP mais novo olha.
const MESES_DE_BUSCA: u32 = 18;

/// Endereços prováveis do ZIP, do mês de `hoje` (AAAA-MM-DD) para trás, do mais novo ao mais antigo.
pub fn candidatos_zip_ans(hoje: &str, meses: u32) -> Vec<String> {
    let ano: i64 = hoje.get(0..4).and_then(|a| a.parse().ok()).unwrap_or(0);
    let mes: i64 = hoje.get(5..7).and_then(|m| m.parse().ok()).unwrap_or(0);
    if ano < 2000 || !(1..=12).contains(&mes) {
        return Vec::new();
    }
    (0..i64::from(meses))
        .map(|i| {
            let n = ano * 12 + (mes - 1) - i;
            format!(
                "{ZIP_ANS}{:04}{:02}.zip",
                n.div_euclid(12),
                n.rem_euclid(12) + 1
            )
        })
        .collect()
}

/// Maior planilha aceita depois de descomprimida.
const LIMITE_PLANILHA: u64 = 128 * 1024 * 1024;
/// Tamanho de cada pedido de faixa.
const BLOCO: u64 = 256 * 1024;
/// Máximo de blocos pedidos numa leitura (proteção: 256 KB × 4096 = 1 GB).
const MAX_PEDIDOS: usize = 4096;

fn sem_acento(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Links `.zip` da página cujo nome fala de TUSS, do mais novo (maior número no nome) ao mais antigo.
pub fn zips_da_tuss(html: &str, base: &str) -> Vec<String> {
    let origem = base
        .split_once("://")
        .and_then(|(e, r)| r.split('/').next().map(|h| format!("{e}://{h}")))
        .unwrap_or_default();
    let mut v: Vec<String> = Vec::new();
    for pedaco in html.split("href=").skip(1) {
        let Some(aspa) = pedaco.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            continue;
        };
        let Some(fim) = pedaco[1..].find(aspa) else {
            continue;
        };
        let url = pedaco[1..1 + fim].trim();
        let baixo = sem_acento(url);
        let sem_consulta = baixo.split(['?', '#']).next().unwrap_or("");
        if !sem_consulta.ends_with(".zip") || !sem_consulta.contains("tuss") {
            continue;
        }
        let completa = if url.starts_with("http") {
            url.to_string()
        } else if url.starts_with('/') {
            format!("{origem}{url}")
        } else {
            continue;
        };
        if !v.contains(&completa) {
            v.push(completa);
        }
    }
    let chave = |u: &str| -> u64 {
        let nome = u.rsplit('/').next().unwrap_or(u);
        let digitos: String = nome.chars().filter(char::is_ascii_digit).collect();
        digitos.parse().unwrap_or(0)
    };
    v.sort_by_key(|u| std::cmp::Reverse(chave(u)));
    v
}

/// Nome da planilha da TUSS 22 dentro do ZIP (procedimentos e eventos em saúde).
pub fn e_planilha_tuss22(nome: &str) -> bool {
    let n = sem_acento(nome);
    let base = n.rsplit('/').next().unwrap_or(&n);
    base.ends_with(".xlsx")
        && !base.starts_with("~$")
        && base.contains("22")
        && base.contains("procedimentos")
}

/// Nome da planilha da TUSS 20 (medicamentos) dentro do ZIP.
pub fn e_planilha_tuss20(nome: &str) -> bool {
    let n = sem_acento(nome);
    let base = n.rsplit('/').next().unwrap_or(&n);
    base.ends_with(".xlsx")
        && !base.starts_with("~$")
        && base.contains("tuss 20")
        && base.contains("medicamentos")
}

/// Arquivo remoto lido por faixas, com cache de blocos. Só serve para leitura com `Seek`.
struct Remoto<'a> {
    http: &'a Http,
    url: String,
    tamanho: u64,
    pos: u64,
    blocos: HashMap<u64, Vec<u8>>,
    pedidos: usize,
    cancelar: &'a AtomicBool,
    erro: Option<ErroHttp>,
}

impl<'a> Remoto<'a> {
    fn abrir(http: &'a Http, url: &str, cancelar: &'a AtomicBool) -> Result<Self, ErroHttp> {
        let (bytes, total) = http.obter_faixa(url, 0, BLOCO - 1, cancelar, &mut |_| {})?;
        let Some(tamanho) = total else {
            return Err(ErroHttp::Formato {
                url: url.to_string(),
                detalhe: "o servidor não informou o tamanho do arquivo (sem suporte a faixas)"
                    .into(),
            });
        };
        let mut blocos = HashMap::new();
        blocos.insert(0, bytes);
        Ok(Self {
            http,
            url: url.to_string(),
            tamanho,
            pos: 0,
            blocos,
            pedidos: 1,
            cancelar,
            erro: None,
        })
    }

    fn bloco(&mut self, n: u64) -> std::io::Result<&Vec<u8>> {
        if !self.blocos.contains_key(&n) {
            self.pedidos += 1;
            if self.pedidos > MAX_PEDIDOS {
                return Err(std::io::Error::other("pedidos demais ao servidor"));
            }
            let ini = n * BLOCO;
            let fim = (ini + BLOCO - 1).min(self.tamanho - 1);
            match self
                .http
                .obter_faixa(&self.url, ini, fim, self.cancelar, &mut |_| {})
            {
                Ok((b, _)) => {
                    self.blocos.insert(n, b);
                }
                Err(e) => {
                    let msg = e.to_string();
                    self.erro = Some(e);
                    return Err(std::io::Error::other(msg));
                }
            }
        }
        Ok(&self.blocos[&n])
    }
}

impl Read for Remoto<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.pos >= self.tamanho || buf.is_empty() {
            return Ok(0);
        }
        let n = self.pos / BLOCO;
        let desloc = (self.pos - n * BLOCO) as usize;
        let b = self.bloco(n)?;
        let util = &b[desloc.min(b.len())..];
        let c = util.len().min(buf.len());
        buf[..c].copy_from_slice(&util[..c]);
        self.pos += c as u64;
        if c == 0 {
            return Err(std::io::Error::other(
                "o servidor devolveu menos bytes do que o pedido",
            ));
        }
        Ok(c)
    }
}

impl Seek for Remoto<'_> {
    fn seek(&mut self, de: SeekFrom) -> std::io::Result<u64> {
        let nova = match de {
            SeekFrom::Start(p) => p as i128,
            SeekFrom::End(d) => self.tamanho as i128 + d as i128,
            SeekFrom::Current(d) => self.pos as i128 + d as i128,
        };
        if nova < 0 {
            return Err(std::io::Error::other("posição antes do início do arquivo"));
        }
        self.pos = nova as u64;
        Ok(self.pos)
    }
}

/// Resultado: a planilha da TUSS 22 e de onde veio.
#[derive(Debug)]
pub struct Baixado {
    pub nome: String,
    pub origem: String,
    pub bytes: Vec<u8>,
}

/// Lê a planilha da TUSS 22 dentro de um ZIP remoto, baixando só o índice e a planilha.
pub fn planilha_do_zip(url: &str, cancelar: &AtomicBool) -> Result<Baixado, String> {
    planilha_do_zip_com(
        url,
        cancelar,
        e_planilha_tuss22,
        "TUSS 22 - Procedimentos e eventos em saúde",
    )
}

/// Lê a planilha da TUSS 20 (medicamentos) dentro de um ZIP remoto.
pub fn planilha20_do_zip(url: &str, cancelar: &AtomicBool) -> Result<Baixado, String> {
    planilha_do_zip_com(url, cancelar, e_planilha_tuss20, "TUSS 20 - Medicamentos")
}

fn planilha_do_zip_com(
    url: &str,
    cancelar: &AtomicBool,
    e_a_planilha: fn(&str) -> bool,
    rotulo: &str,
) -> Result<Baixado, String> {
    let http = Http::novo(Cortesia::default()).com_limite(BLOCO + 1024);
    let mut remoto = Remoto::abrir(&http, url, cancelar).map_err(|e| e.to_string())?;
    let r = (|| {
        let mut z = zip::ZipArchive::new(&mut remoto).map_err(|e| e.to_string())?;
        let nomes: Vec<String> = z
            .file_names()
            .filter_map(|n| n.ok().map(|c| c.into_owned()))
            .collect();
        let Some(nome) = nomes.iter().find(|n| e_a_planilha(n)).cloned() else {
            return Err(format!(
                "o ZIP não tem a planilha \"{rotulo}\" ({} arquivos)",
                nomes.len()
            ));
        };
        let f = z.by_name(&nome).map_err(|e| e.to_string())?;
        if f.size() > LIMITE_PLANILHA {
            return Err(format!(
                "a planilha da {rotulo} passou do limite de segurança. Confira se escolheu a planilha certa; se for, avise o projeto"
            ));
        }
        let mut bytes = Vec::new();
        f.take(LIMITE_PLANILHA)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        Ok((nome, bytes))
    })();
    match r {
        Ok((nome, bytes)) => Ok(Baixado {
            nome,
            origem: url.to_string(),
            bytes,
        }),
        Err(m) => Err(remoto.erro.take().map(|e| e.to_string()).unwrap_or(m)),
    }
}

/// Competência (AAAAMM) no fim do nome de um ZIP do portal: `..._202611.zip`.
pub fn competencia_do_zip(url: &str) -> Option<String> {
    let nome = url.split(['?', '#']).next()?.rsplit('/').next()?;
    let base = nome
        .strip_suffix(".zip")
        .or_else(|| nome.strip_suffix(".ZIP"))?;
    let c = base.rsplit('_').next()?;
    (c.len() == 6 && c.bytes().all(|b| b.is_ascii_digit())).then(|| c.to_string())
}

const MANUAL_MAIS_NOVA: &str = " Baixe o ZIP \"Representação de Conceitos em Saúde\" no portal da ANS (www.ans.gov.br, Padrão TISS), extraia a planilha \"TUSS 22 - Procedimentos e eventos em saúde\" e use \"Importar planilha\"; ou cole aqui o link direto do ZIP.";

/// Endereço do ZIP mais novo que o portal publica: testa os endereços mês a mês (do atual para trás)
/// e usa o primeiro que existe. Só pede 1 byte de cada; não baixa nada.
pub fn zip_mais_novo(hoje: &str, cancelar: &AtomicBool) -> Result<String, String> {
    let manual = MANUAL_MAIS_NOVA;
    let candidatos = candidatos_zip_ans(hoje, MESES_DE_BUSCA);
    if candidatos.is_empty() {
        return Err(format!(
            "A data do computador está inválida; não consegui procurar a versão mais nova.{manual}"
        ));
    }
    let http = Http::novo(Cortesia::default()).com_limite(BLOCO + 1024);
    for url in &candidatos {
        match http.obter_faixa(url, 0, 0, cancelar, &mut |_| {}) {
            Ok(_) => return Ok(url.clone()),
            Err(ErroHttp::Status { codigo: 404, .. }) => continue,
            Err(e) => return Err(format!("{e}.{manual}")),
        }
    }
    Err(format!(
        "Não achei no portal da ANS um ZIP da TUSS dos últimos {MESES_DE_BUSCA} meses.{manual}"
    ))
}

/// O portal tem versão mais nova que a instalada? `origem_instalada` é o endereço do ZIP de onde a
/// planilha veio; planilha importada à mão (sem competência no nome) não tem como comparar: `None`.
/// Devolve a competência nova (AAAAMM) quando é maior que a instalada.
pub fn versao_nova(
    hoje: &str,
    origem_instalada: &str,
    cancelar: &AtomicBool,
) -> Result<Option<String>, String> {
    let Some(atual) = competencia_do_zip(origem_instalada) else {
        return Ok(None);
    };
    let nova = competencia_do_zip(&zip_mais_novo(hoje, cancelar)?);
    Ok(nova.filter(|n| *n > atual))
}

/// Baixa a planilha da TUSS 22 da versão mais nova que o portal publica.
pub fn baixar_planilha_mais_nova(hoje: &str, cancelar: &AtomicBool) -> Result<Baixado, String> {
    let url = zip_mais_novo(hoje, cancelar)?;
    planilha_do_zip(&url, cancelar).map_err(|e| format!("{e}.{MANUAL_MAIS_NOVA}"))
}

/// Baixa a planilha da TUSS 20 (medicamentos) da versão mais nova que o portal publica.
pub fn baixar_tuss20_mais_nova(hoje: &str, cancelar: &AtomicBool) -> Result<Baixado, String> {
    let url = zip_mais_novo(hoje, cancelar)?;
    planilha20_do_zip(&url, cancelar).map_err(|e| format!("{e}.{MANUAL_MAIS_NOVA}"))
}

/// Baixa a planilha da TUSS 22. `endereco` pode ser o link direto do ZIP ou a página da ANS.
pub fn baixar_planilha(
    endereco: &str,
    cancelar: &AtomicBool,
    aviso: &mut dyn FnMut(Evento),
) -> Result<Baixado, String> {
    let manual = " Alternativa: baixe o ZIP da terminologia TUSS no navegador (portal da ANS), extraia a planilha \"TUSS 22 - Procedimentos e eventos em saúde\" e use \"Importar planilha\".";
    let limpo = endereco.trim();
    if !limpo.starts_with("https://") {
        return Err(
            "Informe um endereço https:// da ANS (a página da TUSS ou o link do ZIP).".into(),
        );
    }
    let sem_consulta = limpo.split(['?', '#']).next().unwrap_or("").to_lowercase();
    let alvo = if sem_consulta.ends_with(".zip") {
        limpo.to_string()
    } else {
        let http = Http::novo(Cortesia::default());
        let pagina = http.obter(limpo, cancelar, aviso).map_err(|e| match e {
            ErroHttp::Status { codigo, .. } if codigo == 403 || codigo == 401 => {
                format!("O portal da ANS recusou o acesso automático (HTTP {codigo}).{manual}")
            }
            outro => format!("{outro}.{manual}"),
        })?;
        let mut zips = zips_da_tuss(&String::from_utf8_lossy(&pagina), limpo);
        if zips.is_empty() {
            return Err(format!("Não achei, nessa página, o ZIP da TUSS.{manual}"));
        }
        zips.remove(0)
    };
    planilha_do_zip(&alvo, cancelar).map_err(|e| format!("{e}.{manual}"))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::{Cursor, Write};
    use std::net::TcpListener;

    #[test]
    fn candidatos_vao_do_mes_atual_para_tras_virando_o_ano() {
        let c = candidatos_zip_ans("2026-12-23", 14);
        assert_eq!(c.len(), 14);
        assert!(c[0].ends_with("_Saude_202612.zip"));
        assert!(c[1].ends_with("_202611.zip"));
        assert!(c[11].ends_with("_202601.zip"));
        assert!(c[12].ends_with("_202512.zip"));
        assert!(candidatos_zip_ans("lixo", 5).is_empty());
    }

    #[test]
    fn acha_o_zip_mais_novo_da_tuss() {
        let html = r#"<a href="/x/TUSS_202609.zip">a</a><a href="/x/Tuss_202611.zip?d=1">b</a>
          <a href="/x/outro.zip">c</a><a href="/x/TUSS_202609.zip">dup</a>"#;
        let z = zips_da_tuss(html, "https://www.ans.gov.br/pagina");
        assert_eq!(
            z,
            vec![
                "https://www.ans.gov.br/x/Tuss_202611.zip?d=1",
                "https://www.ans.gov.br/x/TUSS_202609.zip"
            ]
        );
    }

    #[test]
    fn reconhece_a_planilha_da_tuss_22() {
        assert!(e_planilha_tuss22(
            "TUSS/TUSS 22 - PROCEDIMENTOS E EVENTOS EM SAÚDE.xlsx"
        ));
        assert!(!e_planilha_tuss22("TUSS 18 - Diárias.xlsx"));
        assert!(!e_planilha_tuss22("TUSS 22 - procedimentos.pdf"));
    }

    #[test]
    fn reconhece_a_planilha_da_tuss_20() {
        assert!(e_planilha_tuss20(
            "Padrao_TISS_202611/TUSS 20 - Medicamentos - VERS\u{fffd}O 202611.xlsx"
        ));
        assert!(!e_planilha_tuss20(
            "TUSS 20 - Medicamentos - VERSÃO 202611.pdf"
        ));
        assert!(!e_planilha_tuss20("TUSS 22 - PROCEDIMENTOS.xlsx"));
    }

    /// Servidor HTTP mínimo com suporte a Range (só para o teste).
    fn servir(corpo: Vec<u8>, aceita_faixa: bool) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for c in l.incoming() {
                let Ok(mut c) = c else { break };
                let mut req = vec![0u8; 4096];
                let n = c.read(&mut req).unwrap_or(0);
                let txt = String::from_utf8_lossy(&req[..n]).to_string();
                let faixa = txt.lines().find_map(|l| {
                    l.to_lowercase()
                        .strip_prefix("range: bytes=")
                        .map(str::to_string)
                });
                let total = corpo.len();
                let (cab, parte) = match (faixa, aceita_faixa) {
                    (Some(f), true) => {
                        let (a, b) = f.split_once('-').unwrap();
                        let a: usize = a.parse().unwrap();
                        let b: usize = b.trim().parse::<usize>().unwrap().min(total - 1);
                        (
                            format!(
                                "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {a}-{b}/{total}\r\n"
                            ),
                            corpo[a..=b].to_vec(),
                        )
                    }
                    _ => ("HTTP/1.1 200 OK\r\n".to_string(), corpo.clone()),
                };
                let _ = c.write_all(
                    format!(
                        "{cab}Content-Length: {}\r\nConnection: close\r\n\r\n",
                        parte.len()
                    )
                    .as_bytes(),
                );
                let _ = c.write_all(&parte);
            }
        });
        format!("http://127.0.0.1:{porta}/tuss.zip")
    }

    fn zip_de_teste() -> Vec<u8> {
        let mut buf = Cursor::new(Vec::new());
        let mut z = zip::ZipWriter::new(&mut buf);
        let o = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        z.start_file("grande.bin", o).unwrap();
        z.write_all(&vec![7u8; 900_000]).unwrap();
        z.start_file("TUSS 22 - PROCEDIMENTOS E EVENTOS EM SAUDE.xlsx", o)
            .unwrap();
        z.write_all(b"planilha-de-mentira").unwrap();
        z.finish().unwrap();
        buf.into_inner()
    }

    #[test]
    fn le_so_a_planilha_por_faixas() {
        let url = servir(zip_de_teste(), true);
        let parar = AtomicBool::new(false);
        let b = planilha_do_zip(&url, &parar).unwrap();
        assert_eq!(b.bytes, b"planilha-de-mentira");
        assert!(b.nome.contains("TUSS 22"));
    }

    #[test]
    fn servidor_sem_faixa_e_recusado_sem_baixar_tudo() {
        let url = servir(zip_de_teste(), false);
        let parar = AtomicBool::new(false);
        let e = planilha_do_zip(&url, &parar).unwrap_err();
        assert!(!e.is_empty());
    }

    #[test]
    fn competencia_no_fim_do_nome_do_zip() {
        assert_eq!(
            competencia_do_zip(
                "https://x/Padrao_TISS_Representacao_de_Conceitos_em_Saude_202611.zip"
            )
            .as_deref(),
            Some("202611")
        );
        assert_eq!(
            competencia_do_zip("https://x/a_202611.zip?v=1").as_deref(),
            Some("202611")
        );
        assert_eq!(competencia_do_zip("D:/Downloads/tuss22.xlsx"), None);
        assert_eq!(competencia_do_zip("https://x/tuss.zip"), None);
    }

    #[test]
    fn planilha_importada_a_mao_nao_compara() {
        let parar = AtomicBool::new(false);
        assert_eq!(
            versao_nova("2026-12-29", "importada de D:/x.xlsx", &parar),
            Ok(None)
        );
    }
}
