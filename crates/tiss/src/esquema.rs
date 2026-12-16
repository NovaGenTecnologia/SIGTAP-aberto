//! Validação contra os XSD oficiais da ANS (XSD 1.0), com a biblioteca `xsd-schema`.

use crate::regras::regra;
use sa_validate::Achado;
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

static CONTADOR: AtomicUsize = AtomicUsize::new(0);
use xsd_schema::SchemaSet;
use xsd_schema::SchemaSetBuilder;
use xsd_schema::validation::{
    CollectingValidationSink, DriveError, SchemaValidator, ValidationFlags, drive_quick_xml,
};
use xsd_schema::xml::ParseLimits;

/// Conjunto de XSD compilado, pronto para validar vários arquivos.
pub struct Esquemas {
    conjunto: SchemaSet,
}

#[derive(Debug)]
pub struct EsquemaInvalido(pub String);

impl fmt::Display for EsquemaInvalido {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EsquemaInvalido {}

impl Esquemas {
    /// Compila o XSD principal (ex.: `tissV4_03_00.xsd`); os `include`/`import` são lidos
    /// da mesma pasta. Falta de um arquivo referenciado é recusada com orientação.
    pub fn carregar(principal: &Path) -> Result<Esquemas, EsquemaInvalido> {
        // Os XSD oficiais da ANS vêm em ISO-8859-1 e a biblioteca só lê UTF-8: converte uma
        // cópia numa subpasta ao lado e apaga depois (os originais não são alterados).
        let pasta = principal.parent().unwrap_or_else(|| Path::new("."));
        let copia = pasta.join(format!(
            "_utf8_{}_{}",
            std::process::id(),
            CONTADOR.fetch_add(1, Ordering::Relaxed)
        ));
        let r = converter_para_utf8(pasta, &copia)
            .and_then(|()| Self::compilar(&copia.join(principal.file_name().unwrap_or_default())));
        let _ = std::fs::remove_dir_all(&copia);
        r
    }

    fn compilar(principal: &Path) -> Result<Esquemas, EsquemaInvalido> {
        let local = principal.to_str().ok_or_else(|| {
            EsquemaInvalido("o caminho do XSD tem caracteres que não consigo ler".into())
        })?;
        let compilado = SchemaSetBuilder::new()
            .add("", local)
            .and_then(|b| b.compile())
            .map_err(|e| {
                EsquemaInvalido(format!(
                    "não consegui compilar o XSD {}: {e}. Confira se a pasta tem todos os arquivos .xsd do padrão TISS (tiss*.xsd e xmldsig-core-schema.xsd).",
                    principal.display()
                ))
            })?;
        let falhas = compilado.directive_failures();
        if let Some(f) = falhas.first() {
            return Err(EsquemaInvalido(format!(
                "o XSD {} referencia {}, que não consegui ler. Coloque todos os arquivos do pacote de esquemas na mesma pasta.",
                principal.display(),
                f.schema_location().unwrap_or("(sem local)")
            )));
        }
        Ok(Esquemas {
            conjunto: compilado.into_schema_set(),
        })
    }

    /// Valida o XML (já em UTF-8). Os achados agrupam por restrição e caminho de elementos;
    /// o texto das mensagens do validador não entra porque pode citar o valor do paciente.
    pub fn validar(&self, xml: &str, doc: &roxmltree::Document) -> Vec<Achado> {
        let validador = SchemaValidator::new(&self.conjunto, ValidationFlags::default());
        let (mut erros, mut avisos) = (Vec::new(), Vec::new());
        let mut execucao = validador.start_run(CollectingValidationSink {
            errors: &mut erros,
            warnings: &mut avisos,
        });
        execucao.set_parse_limits(
            ParseLimits::none()
                .with_max_depth(64)
                .with_max_name_bytes(256)
                .with_max_nodes(5_000_000),
        );
        let resultado = drive_quick_xml(xml.as_bytes(), &mut execucao, &self.conjunto);
        drop(execucao);

        let mut grupos: BTreeMap<(String, String), (usize, Vec<usize>)> = BTreeMap::new();
        for e in &erros {
            let caminho = e.element_path().unwrap_or("(raiz)").to_string();
            let g = grupos
                .entry((e.constraint.to_string(), caminho))
                .or_default();
            g.0 += 1;
            let linha = e
                .instance_path()
                .and_then(|p| linha_do_caminho(doc, &p.to_string()));
            if let Some(l) = linha
                && g.1.len() < 5
                && !g.1.contains(&l)
            {
                g.1.push(l);
            }
        }
        let mut out = Vec::new();
        for ((restricao, caminho), (n, linhas)) in grupos {
            let mut a = Achado::novo(regra("TIS-011"));
            a.ocorrencias = n;
            a.exemplos = linhas;
            a.campo = Some(caminho);
            a.detalhe = Some(format!("restrição do XSD violada: {restricao}"));
            out.push(a);
        }
        if let Err(e) = resultado
            && !matches!(e, DriveError::NotWellFormed(_))
        {
            let mut a = Achado::novo(regra("TIS-011"));
            a.ocorrencias = 1;
            a.detalhe = Some(
                "a validação foi interrompida (arquivo grande ou profundo demais para o limite de segurança)"
                    .to_string(),
            );
            out.push(a);
        }
        out
    }
}

/// Linha (a partir de 1) do elemento de um caminho posicional `/Q{uri}nome[n]/...`.
/// Passo de atributo (`@Q{...}`) para no elemento dono.
fn linha_do_caminho(doc: &roxmltree::Document, caminho: &str) -> Option<usize> {
    let mut atual = doc.root();
    for passo in passos(caminho) {
        if passo.starts_with('@') {
            break;
        }
        let (nome, idx) = match passo.rsplit_once('[') {
            Some((n, i)) => (n, i.trim_end_matches(']').parse::<usize>().ok()?),
            None => (passo, 1),
        };
        let (uri, local) = match nome.strip_prefix("Q{") {
            Some(r) => r.split_once('}')?,
            None => ("", nome),
        };
        atual = atual
            .children()
            .filter(|c| {
                c.is_element()
                    && c.tag_name().name() == local
                    && c.tag_name().namespace().unwrap_or("") == uri
            })
            .nth(idx.checked_sub(1)?)?;
    }
    (atual != doc.root()).then(|| doc.text_pos_at(atual.range().start).row as usize)
}

/// Divide por `/` ignorando as barras dentro de `{...}` (URIs de namespace).
fn passos(caminho: &str) -> Vec<&str> {
    let (mut v, mut prof, mut ini) = (Vec::new(), 0usize, 0usize);
    for (i, c) in caminho.char_indices() {
        match c {
            '{' => prof += 1,
            '}' => prof = prof.saturating_sub(1),
            '/' if prof == 0 => {
                if i > ini {
                    v.push(&caminho[ini..i]);
                }
                ini = i + 1;
            }
            _ => {}
        }
    }
    if ini < caminho.len() {
        v.push(&caminho[ini..]);
    }
    v
}

/// Copia os `.xsd` de `origem` para `destino`, convertendo ISO-8859-1 em UTF-8 e acertando
/// a declaração `encoding` do prólogo.
fn converter_para_utf8(origem: &Path, destino: &Path) -> Result<(), EsquemaInvalido> {
    let erro = |e: std::io::Error| {
        EsquemaInvalido(format!(
            "não consegui preparar os XSD em {}: {e}. Confirme que a pasta permite gravação.",
            origem.display()
        ))
    };
    std::fs::create_dir_all(destino).map_err(erro)?;
    for ent in std::fs::read_dir(origem).map_err(erro)?.flatten() {
        let caminho = ent.path();
        let eh_xsd = caminho
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("xsd"));
        if !eh_xsd {
            continue;
        }
        let bytes = std::fs::read(&caminho).map_err(erro)?;
        let texto = match String::from_utf8(bytes) {
            Ok(t) => t,
            Err(e) => e.into_bytes().iter().map(|&b| b as char).collect(),
        };
        let texto = texto
            .replacen("encoding=\"ISO-8859-1\"", "encoding=\"UTF-8\"", 1)
            .replacen("encoding=\"iso-8859-1\"", "encoding=\"UTF-8\"", 1);
        std::fs::write(destino.join(ent.file_name()), texto).map_err(erro)?;
    }
    Ok(())
}
