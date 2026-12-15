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
                if campos.len() < 4 {
                    return Err(erro(
                        "linha S/L/C/D/T precisa de 4 campos: descrição, campo do DBF, posição (ou campo de descrição) e arquivo .CNV (ou .DBF)",
                    ));
                }
                let funcao = match c {
                    'S' => FuncaoVariavel::Selecao,
                    'L' => FuncaoVariavel::Linha,
                    'C' => FuncaoVariavel::Coluna,
                    'Q' => FuncaoVariavel::Quadro,
                    'D' => FuncaoVariavel::Dupla,
                    _ => FuncaoVariavel::Tripla,
                };
                let arquivo = campos[3].clone();
                // Manual: o TabWin identifica DBF relacionado pela extensão do nome do arquivo.
                let traducao = if arquivo.to_ascii_uppercase().ends_with(".DBF") {
                    Traducao::Dbf {
                        campo_descricao: campos[2].clone(),
                        arquivo,
                    }
                } else {
                    let posicao_inicial = campos[2].parse().map_err(|_| {
                        erro("o 3º campo deve ser a posição inicial (número) quando o arquivo é .CNV")
                    })?;
                    Traducao::Cnv {
                        posicao_inicial,
                        arquivo,
                    }
                };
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
    Ok(Def { descricao, linhas })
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
    fn erros_com_orientacao() {
        let e = ler("; x\nLApenas,CAMPO\n").unwrap_err();
        assert_eq!(e.linha, 2);
        assert!(e.mensagem.contains("4 campos"));
        let e = ler("; x\nLMês,DATA,abc,MESES.CNV\n").unwrap_err();
        assert!(e.mensagem.contains("posição inicial"));
        assert!(ler("; x\nI Só\n").is_err());
    }
}
