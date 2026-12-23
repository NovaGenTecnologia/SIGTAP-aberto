//! "Ver arquivo": abre um DBF/DBC do DATASUS e mostra os registros, traduzindo códigos pelas
//! tabelas CNV do DEF do TabWin. Tudo local; o arquivo aberto fica em memória até abrir outro.

use sa_sources::latin1;
use sa_sources::tabwin_def;
use sa_sources::tabwin_ver::{self, ArquivoVer, Cobertura, ColunaVer, Formato, Pagina, Tradutor};
use serde::Serialize;
use std::path::Path;
use std::sync::Mutex;

/// Registros por página na tela.
pub const POR_PAGINA: usize = 100;

#[derive(Default)]
pub struct Ver {
    atual: Mutex<Option<ArquivoVer>>,
}

#[derive(Serialize)]
pub struct ResumoVer {
    pub nome: String,
    pub formato: Formato,
    pub total: usize,
    pub colunas: Vec<ColunaVer>,
    pub cobertura: Vec<Cobertura>,
    pub crc: Option<sa_sources::dbc::ConfCrc>,
    pub avisos: Vec<String>,
    pub definicao: Option<String>,
    pub primeira: Pagina,
}

/// Junta a descrição oficial (manifesto `dicionario_campos.toml`) às colunas que a têm; as demais ficam sem texto.
fn com_dicionario(mut colunas: Vec<ColunaVer>) -> Vec<ColunaVer> {
    if let Ok(d) = sa_sources::dicionario::Dicionario::embutido() {
        for c in &mut colunas {
            if let Some(e) = d.descricao(&c.nome) {
                c.descricao = Some(e.descricao.clone());
                c.fonte = Some(e.fonte.clone());
            }
        }
    }
    colunas
}

fn formato_de(caminho: &Path) -> Result<Formato, String> {
    match caminho
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .as_deref()
    {
        Some("dbf") => Ok(Formato::Dbf),
        Some("dbc") => Ok(Formato::Dbc),
        _ => Err("Escolha um arquivo .dbf ou .dbc.".into()),
    }
}

fn ler_limitado(caminho: &Path) -> Result<Vec<u8>, String> {
    let meta = std::fs::metadata(caminho).map_err(|e| {
        format!("Não foi possível abrir o arquivo ({e}). Confira se ele ainda está nessa pasta.")
    })?;
    if meta.len() as usize > tabwin_ver::LIMITE_BYTES {
        return Err("O arquivo passa de 1 GB e não cabe na visualização. Use a conferência por linha de comando.".into());
    }
    std::fs::read(caminho).map_err(|e| format!("Não foi possível ler o arquivo ({e}). Confira se ele existe, se não está aberto em outro programa e se você tem permissão para lê-lo."))
}

impl Ver {
    pub fn abrir(&self, caminho: &str, def: Option<&str>) -> Result<ResumoVer, String> {
        let caminho = Path::new(caminho);
        let formato = formato_de(caminho)?;
        let tradutor = match def {
            None => Tradutor::default(),
            Some(d) => {
                let d = Path::new(d);
                let bytes = std::fs::read(d)
                    .map_err(|e| format!("Não foi possível ler o arquivo DEF ({e}). Confira se ele existe, se não está aberto em outro programa e se você tem permissão para lê-lo."))?;
                let def = tabwin_def::ler(&latin1::decodificar(&bytes)).map_err(|e| {
                    format!(
                        "O DEF não pôde ser lido (linha {}: {}). Escolha outro DEF.",
                        e.linha, e.mensagem
                    )
                })?;
                let base = d.parent().unwrap_or(Path::new("."));
                let mut t = Tradutor::de_def_com_dbf(
                    &def,
                    |rel| {
                        let p = tabwin_ver::achar_arquivo(base, rel)?;
                        std::fs::read(p).ok().map(|b| latin1::decodificar(&b))
                    },
                    |rel| {
                        let p = tabwin_ver::achar_arquivo(base, rel)?;
                        // DBF relacionado é pequeno (tabelas de domínio): mesmo limite do arquivo.
                        ler_limitado(&p).ok()
                    },
                );
                for (linha, motivo) in &def.avisos {
                    t.avisos.push(format!("DEF, linha {linha}: {motivo}"));
                }
                t
            }
        };
        let arq = ArquivoVer::abrir(ler_limitado(caminho)?, formato, tradutor)?;
        let nome = caminho
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let resumo = ResumoVer {
            nome,
            formato,
            total: arq.total,
            colunas: com_dicionario(arq.colunas()),
            cobertura: arq.cobertura.clone(),
            crc: arq.crc,
            avisos: arq.avisos().to_vec(),
            definicao: def.and_then(|d| {
                Path::new(d)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
            }),
            primeira: arq.pagina(0, POR_PAGINA),
        };
        *self.atual.lock().unwrap_or_else(|e| e.into_inner()) = Some(arq);
        Ok(resumo)
    }

    pub fn pagina(&self, deslocamento: usize) -> Result<Pagina, String> {
        let g = self.atual.lock().unwrap_or_else(|e| e.into_inner());
        g.as_ref()
            .map(|a| a.pagina(deslocamento, POR_PAGINA))
            .ok_or_else(|| "Nenhum arquivo aberto. Escolha um arquivo .dbf ou .dbc.".to_string())
    }

    /// Competência do arquivo aberto (campos conhecidos), se houver.
    pub fn competencia_do_arquivo(&self) -> Option<String> {
        let g = self.atual.lock().unwrap_or_else(|e| e.into_inner());
        g.as_ref().and_then(|a| a.competencia_do_arquivo())
    }

    /// Confere os códigos do arquivo aberto contra `referencia`.
    pub fn conferir(
        &self,
        referencia: &dyn sa_sources::tabwin_conferir::Referencia,
    ) -> Result<Vec<sa_sources::tabwin_conferir::ConferenciaCampo>, String> {
        let g = self.atual.lock().unwrap_or_else(|e| e.into_inner());
        g.as_ref()
            .map(|a| a.conferir(referencia))
            .ok_or_else(|| "Nenhum arquivo aberto. Escolha um arquivo .dbf ou .dbc.".to_string())
    }

    pub fn fechar(&self) {
        *self.atual.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_aceita_dbf_e_dbc() {
        assert_eq!(formato_de(Path::new("a/RD.DBC")).unwrap(), Formato::Dbc);
        assert_eq!(formato_de(Path::new("a/x.dbf")).unwrap(), Formato::Dbf);
        assert!(formato_de(Path::new("a/x.txt")).is_err());
    }

    #[test]
    fn sem_arquivo_aberto_orienta() {
        assert!(Ver::default().pagina(0).unwrap_err().contains("Escolha"));
    }
}

#[cfg(test)]
mod testes_dicionario {
    use super::*;

    fn coluna(nome: &str) -> ColunaVer {
        ColunaVer {
            nome: nome.into(),
            tipo: "C".into(),
            tamanho: 1,
            decimais: 0,
            traduzida: false,
            descricao: None,
            fonte: None,
        }
    }

    #[test]
    fn so_campo_com_fonte_oficial_ganha_descricao() {
        let c = com_dicionario(vec![
            coluna("PA_INDICA"),
            coluna("PA_FLER"),
            coluna("QUALQUER"),
        ]);
        assert!(c[0].descricao.is_some() && c[0].fonte.is_some());
        assert!(c[1].descricao.is_none() && c[2].descricao.is_none());
    }
}
