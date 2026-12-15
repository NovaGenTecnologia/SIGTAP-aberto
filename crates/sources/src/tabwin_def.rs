//! Leitor de arquivos de definição `.DEF` do TabWin, pelo manual oficial do TabWin
//! (`ManualTabWin.pdf`, págs. 86–89 e 136; ver `docs/fontes/tabwin.md`).
//!
//! Regras do manual: a 1ª linha é a descrição e começa com `;`. As demais linhas efetivas começam
//! com uma letra na posição 1 (a função) e trazem campos separados por vírgula. Linhas que começam
//! em branco ou com letra sem função definida são comentários. O texto já deve vir decodificado.

/// Função de uma linha do DEF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinhaDef {
    /// `A`: padrão de nomes dos arquivos de dados (ex.: `c:\tabwin\RD*.DBF`).
    Arquivos(String),
    /// `R`: arquivo do relatório de saída (só TABDOS).
    Relatorio(String),
    /// `S`, `L`, `C`, `Q`, `D`, `T`: opção de seleção, linha, coluna, quadro, dupla, tripla.
    Variavel(VariavelDef),
    /// `I`: incremento (soma de variável não categórica).
    Incremento { descricao: String, campo: String },
    /// `G`: dados grupados; o campo traz a quantidade de ocorrências do registro.
    Grupado(String),
    /// Linha S/L/C/D/T de **título de seção** do menu (2º campo literal `TITULO`, vista nos DEF
    /// reais do CNES e do SIA; não está no manual).
    Titulo { descricao: String },
}

/// Destino da variável no painel de tabulação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FuncaoVariavel {
    Selecao,
    Linha,
    Coluna,
    Quadro,
    /// Linha e quadro (no TabWin vale só para Linhas).
    Dupla,
    /// Linha, coluna e quadro (no TabWin vale para Linhas e Colunas).
    Tripla,
}

/// Como a variável é traduzida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Traducao {
    /// Campo D numérico: posição inicial no campo do DBF; campo E é uma tabela `.CNV`.
    Cnv {
        posicao_inicial: u32,
        arquivo: String,
    },
    /// Campo E termina em `.DBF`: relaciona com outro DBF; campo D é o campo de descrição nele.
    Dbf {
        campo_descricao: String,
        arquivo: String,
    },
    /// Combinação **não documentada** vista nos DEF reais (RD2008, RJ2008): o 3º campo é nome de
    /// campo de descrição, mas o arquivo é `.CNV`. Guardada como veio, sem interpretar.
    CnvComCampo {
        campo_descricao: String,
        arquivo: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariavelDef {
    pub funcao: FuncaoVariavel,
    /// Texto no menu (limite de 18 caracteres no manual; não truncado aqui).
    pub descricao: String,
    /// Nome do campo no DBF de dados.
    pub campo: String,
    pub traducao: Traducao,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Def {
    /// Descrição da 1ª linha (sem o `;`).
    pub descricao: String,
    pub linhas: Vec<LinhaDef>,
    /// Linhas toleradas mas fora do leiaute (linha base 1, motivo): ficam fora de `linhas`.
    pub avisos: Vec<(usize, String)>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ErroDef {
    pub linha: usize,
    pub mensagem: String,
}

/// Lê o texto de um `.DEF`.
pub fn ler(texto: &str) -> Result<Def, ErroDef> {
    let mut descricao = String::new();
    let mut linhas = Vec::new();
    let mut avisos = Vec::new();
    let texto = texto.split('\u{1a}').next().unwrap_or("");
    for (i, bruta) in texto.lines().enumerate() {
        let n = i + 1;
        let l = bruta.trim_end_matches(['\r', '\n']);
        if let (0, Some(d)) = (i, l.strip_prefix(';')) {
            descricao = d.trim().to_string();
            continue;
        }
        let Some(letra) = l.chars().next() else {
            continue;
        };
        let resto = &l[letra.len_utf8()..];
        let erro = |m: &str| ErroDef {
            linha: n,
            mensagem: m.to_string(),
        };
        let campos: Vec<String> = resto.split(',').map(|c| c.trim().to_string()).collect();
        match letra.to_ascii_uppercase() {
            'A' => linhas.push(LinhaDef::Arquivos(resto.trim().to_string())),
            'R' => linhas.push(LinhaDef::Relatorio(resto.trim().to_string())),
            'G' => linhas.push(LinhaDef::Grupado(resto.trim().to_string())),
            'I' => {
                if campos.len() < 2 || campos[1].is_empty() {
                    return Err(erro(
                        "linha I precisa de descrição e nome do campo (I<descrição>,<campo>)",
                    ));
                }
                linhas.push(LinhaDef::Incremento {
                    descricao: campos[0].clone(),
                    campo: campos[1].clone(),
                });
            }
            c @ ('S' | 'L' | 'C' | 'Q' | 'D' | 'T') => {
                let funcao = match c {
                    'S' => FuncaoVariavel::Selecao,
                    'L' => FuncaoVariavel::Linha,
                    'C' => FuncaoVariavel::Coluna,
                    'Q' => FuncaoVariavel::Quadro,
                    'D' => FuncaoVariavel::Dupla,
                    _ => FuncaoVariavel::Tripla,
                };
                if campos.len() >= 2 && campos[1].eq_ignore_ascii_case("TITULO") {
                    linhas.push(LinhaDef::Titulo {
                        descricao: campos[0].clone(),
                    });
                    continue;
                }
                if campos.len() < 4 {
                    avisos.push((
                        n,
                        "linha S/L/C/D/T com menos de 4 campos (descrição, campo, posição ou campo de descrição, arquivo); ignorada"
                            .to_string(),
                    ));
                    continue;
                }
                let arquivo = campos[3].clone();
                let maiusc = arquivo.to_ascii_uppercase();
                // Manual: o TabWin identifica DBF relacionado pela extensão do nome do arquivo.
                let traducao = if maiusc.ends_with(".DBF") {
                    Traducao::Dbf {
                        campo_descricao: campos[2].clone(),
                        arquivo,
                    }
                } else if let Ok(posicao_inicial) = campos[2].parse() {
                    Traducao::Cnv {
                        posicao_inicial,
                        arquivo,
                    }
                } else if maiusc.ends_with(".CNV") {
                    Traducao::CnvComCampo {
                        campo_descricao: campos[2].clone(),
                        arquivo,
                    }
                } else {
                    avisos.push((
                        n,
                        format!(
                            "arquivo \"{arquivo}\" não termina em .CNV nem .DBF; linha ignorada"
                        ),
                    ));
                    continue;
                };
                if campos.len() > 4 {
                    avisos.push((
                        n,
                        "linha com mais de 4 campos; os extras foram ignorados".to_string(),
                    ));
                }
                linhas.push(LinhaDef::Variavel(VariavelDef {
                    funcao,
                    descricao: campos[0].clone(),
                    campo: campos[1].clone(),
                    traducao,
                }));
            }
            // Brancos na posição 1 ou letra sem função definida: comentário (manual, pág. 87).
            _ => {}
        }
    }
    Ok(Def {
        descricao,
        linhas,
        avisos,
    })
}

impl Def {
    pub fn variaveis(&self) -> impl Iterator<Item = &VariavelDef> {
        self.linhas.iter().filter_map(|l| match l {
            LinhaDef::Variavel(v) => Some(v),
            _ => None,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Exemplo do manual (pág. 86), com a pasta trocada.
    const RD: &str = "; Autorização de Internação Hospitalar\r\n\
Ac:\\tabwin\\RD*.DBF\r\n\
\r\n\
LCID Capítulos, CID,           1,       CAUSCAPB.CNV\r\n\
LHospital,          CGC_HOSP, NOME_HOSP, HOSPITAL.DBF\r\n\
SHospital,          CGC_HOSP, NOME_HOSP, HOSPITAL.DBF\r\n\
CFaixa Etária (5), COD_IDADE, 1,        IDADEBAS.CNV\r\n\
\x20linha com branco na 1ª posição é comentário\r\n\
XNão tem função definida\r\n\
IValor Total,       VALOR_TOT\r\n\
IPermanência,       PERMANEN\r\n\
GQUANTIDADE\r\n";

    #[test]
    fn exemplo_do_manual() {
        let d = ler(RD).unwrap();
        assert_eq!(d.descricao, "Autorização de Internação Hospitalar");
        assert_eq!(
            d.linhas[0],
            LinhaDef::Arquivos("c:\\tabwin\\RD*.DBF".into())
        );
        let v: Vec<_> = d.variaveis().collect();
        assert_eq!(v.len(), 4);
        assert_eq!(v[0].funcao, FuncaoVariavel::Linha);
        assert_eq!(v[0].descricao, "CID Capítulos");
        assert_eq!(
            v[0].traducao,
            Traducao::Cnv {
                posicao_inicial: 1,
                arquivo: "CAUSCAPB.CNV".into()
            }
        );
        assert_eq!(
            v[1].traducao,
            Traducao::Dbf {
                campo_descricao: "NOME_HOSP".into(),
                arquivo: "HOSPITAL.DBF".into()
            }
        );
        assert_eq!(v[2].funcao, FuncaoVariavel::Selecao);
        assert!(d.linhas.contains(&LinhaDef::Incremento {
            descricao: "Permanência".into(),
            campo: "PERMANEN".into()
        }));
        assert_eq!(
            d.linhas.last(),
            Some(&LinhaDef::Grupado("QUANTIDADE".into()))
        );
    }

    #[test]
    fn variacoes_reais_toleradas() {
        let t = "; x\r\n\
L* RAZAO SOCIAL  *, TITULO   , COMENTARIO_REFERENTE_A_CNES\r\n\
SES Nome, CNES, NOMEFANT,  DBF\\HUF_FILIAL.DBFRA,   DBF\\HUF_FILIAL.DBF\r\n\
LSubTp FAEC, FAEC_TP, DS_TPFIN, CNV\\TP_FINAN.CNV\r\n\
LRegião CODUFMUN,1 , CNV\\br_regiaouf.cnv\r\n\
SOk, CAMPO, 1, X.CNV\r\n\
\x1a\r\n";
        let d = ler(t).unwrap();
        assert!(matches!(d.linhas[0], LinhaDef::Titulo { .. }));
        let v: Vec<_> = d.variaveis().collect();
        assert_eq!(v.len(), 2);
        assert!(matches!(v[0].traducao, Traducao::CnvComCampo { .. }));
        assert!(matches!(v[1].traducao, Traducao::Cnv { .. }));
        // linha "DBFRA" (arquivo inválido) e a de 3 campos viram avisos
        assert_eq!(d.avisos.len(), 2);
    }

    #[test]
    fn erros_com_orientacao() {
        assert!(ler("; x\nI Só\n").is_err());
    }
}
