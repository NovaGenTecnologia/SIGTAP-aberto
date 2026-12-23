//! Manifestos de leiaute: posições, tipos e obrigatoriedade como dados (TOML).
//!
//! As posições vêm dos PDFs oficiais do DATASUS (`Layout_Exportacao_*.pdf`). Contadas a
//! partir de 1, inclusivas, sem o CR+LF final.

use crate::verificadores::Verificador;
use serde::Deserialize;
use std::fmt;

const BPA_TOML: &str = include_str!("../leiautes/bpa.toml");
const APAC_TOML: &str = include_str!("../leiautes/apac.toml");
const RAAS_TOML: &str = include_str!("../leiautes/raas.toml");

/// Tipo de conteúdo de um campo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tipo {
    /// Só dígitos (ou em branco, se o campo for opcional).
    Num,
    /// Texto livre.
    Alfa,
    /// Data AAAAMMDD.
    Data,
    /// Competência AAAAMM.
    Competencia,
}

/// O que o campo significa para o cruzamento com o SIGTAP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Papel {
    /// Código do procedimento (10 dígitos).
    Procedimento,
    /// Código CBO da ocupação do profissional.
    Cbo,
    /// Código CID-10 (sem ponto).
    Cid,
    /// Sexo do paciente (M ou F).
    Sexo,
    /// Data de nascimento AAAAMMDD.
    Nascimento,
    /// Idade em anos completos.
    IdadeAnos,
    /// Código CNES (7 dígitos) da unidade que executou o procedimento.
    Cnes,
    /// Quantidade de procedimentos produzidos (só onde a linha é de um paciente: BPA-I, APAC).
    Quantidade,
    /// Quantidade somada de vários atendimentos (BPA consolidado). Não entra em SIG-007, que
    /// confere a quantidade de uma execução; só alimenta o valor da remessa.
    QuantidadeConsolidada,
    /// CNS do paciente.
    Cns,
    /// CPF do paciente.
    Cpf,
    /// Código do serviço (serviço/classificação do CNES).
    Servico,
    /// Código da classificação (serviço/classificação do CNES).
    Classificacao,
    /// CNPJ do fornecedor do material (cessão de crédito).
    CnpjFornecedor,
}

/// Obrigatoriedade de um campo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Obrigatorio {
    /// O PDF marca como obrigatório.
    Sim,
    /// Opcional ou condicional (a condição fica na descrição).
    Nao,
    /// O PDF marca como obrigatório, mas o arquivo real do hospital o traz em branco.
    /// Falta vira advertência até haver retorno oficial.
    Duvida,
}

/// Um campo de largura fixa.
#[derive(Debug, Clone, Deserialize)]
pub struct Campo {
    pub nome: String,
    pub ini: usize,
    pub fim: usize,
    pub tipo: Tipo,
    pub obrigatorio: Obrigatorio,
    pub descricao: String,
    /// Valores aceitos (comparados depois de tirar espaços das pontas).
    #[serde(default)]
    pub dominio: Vec<String>,
    /// Primeira competência (AAAAMM) em que o campo existe.
    pub vigencia_ini: Option<String>,
    pub nota: Option<String>,
    /// Campo numérico que aceita brancos nas pontas (completado com branco, não com zero).
    #[serde(default)]
    pub brancos_nas_pontas: bool,
    /// Documento (CPF ou CNS) cujo dígito verificador é conferido.
    pub verificador: Option<Verificador>,
    /// Significado para o cruzamento com o SIGTAP (ausente = não cruza).
    pub papel: Option<Papel>,
    /// Campo de documento em que só zeros significam "não informado" (RAAS: CNS e CPF
    /// zerados). Zeros não passam pelo dígito verificador nem contam como preenchido.
    #[serde(default)]
    pub zeros_sem_valor: bool,
    /// Formato de data do campo numérico, quando não é AAAAMMDD/AAAAMM (CIHA: `ddmmaaaa`,
    /// `mmaaaa`). Só a conferência da CIHA o usa.
    pub formato: Option<String>,
}

impl Campo {
    pub fn tamanho(&self) -> usize {
        self.fim - self.ini + 1
    }
}

/// Um tipo de linha (registro) do arquivo.
#[derive(Debug, Clone, Deserialize)]
pub struct Registro {
    pub id: String,
    pub nome: String,
    /// Tamanho oficial da linha, sem CR+LF.
    pub tamanho: usize,
    /// Tamanhos vistos em arquivo real que diferem do PDF; geram advertência, não erro.
    #[serde(default)]
    pub tamanhos_observados: Vec<usize>,
    /// O tamanho vem de fonte antiga ou indireta (ex.: planilha de 2013) e pode ter mudado:
    /// tamanho diferente vira advertência (LEI-010), não erro (LEI-001).
    #[serde(default)]
    pub tamanho_nao_confirmado: bool,
    /// Instrumentos de registro do SIGTAP (`tb_registro`) em que o procedimento desta linha
    /// precisa estar habilitado. Vazio = a linha não cruza com o SIGTAP.
    #[serde(default)]
    pub instrumentos: Vec<String>,
    #[serde(default, rename = "campo")]
    pub campos: Vec<Campo>,
}

impl Registro {
    pub fn campo(&self, nome: &str) -> Option<&Campo> {
        self.campos.iter().find(|c| c.nome == nome)
    }
}

/// Dados gerais do leiaute.
#[derive(Debug, Clone, Deserialize)]
pub struct Geral {
    pub id: String,
    pub nome: String,
    pub fonte: String,
    pub cabecalho: String,
    pub tipos_oficiais: Vec<String>,
    pub campo_competencia: String,
}

/// Referência a um campo de um registro.
#[derive(Debug, Clone, Deserialize)]
pub struct Ref {
    pub registro: String,
    pub campo: String,
}

/// Cálculo do campo de controle do cabeçalho.
#[derive(Debug, Clone, Deserialize)]
pub struct Controle {
    pub campo: String,
    pub modulo: u64,
    pub dominio_min: u64,
    pub dominio_max: u64,
    pub parcelas: Vec<Ref>,
    pub evidencia: String,
}

/// Contagem de linhas gravada no cabeçalho.
#[derive(Debug, Clone, Deserialize)]
pub struct Contagem {
    pub campo: String,
    /// Registros contados; `"*"` conta todas as linhas depois do cabeçalho.
    pub registros: Vec<String>,
    pub evidencia: String,
}

/// Domínio de folha e de sequência (BPA).
#[derive(Debug, Clone, Deserialize)]
pub struct Folha {
    pub campo_folha: String,
    pub folha_min: u64,
    pub folha_max: u64,
    pub campo_seq: String,
    pub seq_max: Vec<SeqMax>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SeqMax {
    pub registro: String,
    pub max: u64,
}

/// Paciente identificado por um único documento (BPA-I).
#[derive(Debug, Clone, Deserialize)]
pub struct Paciente {
    pub registro: String,
    pub campos_exclusivos: Vec<String>,
}

/// Total de ações gravado nas folhas (RAAS): a soma dos totais das linhas `registros` precisa
/// ser igual ao número de linhas `acoes` (psicossocial 15/16 e domiciliar 04/05 juntas).
#[derive(Debug, Clone, Deserialize)]
pub struct TotalAcoes {
    pub registros: Vec<String>,
    pub campo: String,
    pub acoes: Vec<String>,
}

/// Corpo da APAC.
#[derive(Debug, Clone, Deserialize)]
pub struct Corpo {
    pub registro: String,
    pub campo: String,
    /// Tipo de linha que o corpo precisa ter ao menos uma vez.
    pub exige_filho: Option<String>,
}

/// Vínculo entre corpo e linhas filhas pelo número da APAC.
#[derive(Debug, Clone, Deserialize)]
pub struct Vinculo {
    pub corpo: Corpo,
    pub filhos: Vec<Ref>,
}

/// Leiaute completo de um tipo de remessa.
#[derive(Debug, Clone, Deserialize)]
pub struct Leiaute {
    pub leiaute: Geral,
    pub controle: Controle,
    pub contagem: Contagem,
    pub folha: Option<Folha>,
    pub paciente: Option<Paciente>,
    pub total_acoes: Option<TotalAcoes>,
    pub vinculo: Option<Vinculo>,
    #[serde(rename = "registro")]
    pub registros: Vec<Registro>,
}

/// Manifesto com defeito: nunca deve acontecer com os manifestos embutidos (há teste).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestoInvalido(pub String);

impl fmt::Display for ManifestoInvalido {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "manifesto de leiaute inválido: {}", self.0)
    }
}

impl std::error::Error for ManifestoInvalido {}

impl Leiaute {
    /// Leiaute do BPA (cabeçalho, BPA-C e BPA-I) embutido no programa.
    pub fn bpa() -> Leiaute {
        Self::de_toml(BPA_TOML).expect("manifesto BPA embutido é válido")
    }

    /// Leiaute da APAC (cabeçalho, corpo, ações e laudo geral) embutido no programa.
    pub fn apac() -> Leiaute {
        Self::de_toml(APAC_TOML).expect("manifesto APAC embutido é válido")
    }

    /// Leiaute da RAAS (psicossocial 15/16 e domiciliar 04/05, com cabeçalho) embutido no programa.
    pub fn raas() -> Leiaute {
        Self::de_toml(RAAS_TOML).expect("manifesto RAAS embutido é válido")
    }

    /// Lê e verifica um manifesto.
    pub fn de_toml(texto: &str) -> Result<Leiaute, ManifestoInvalido> {
        let l: Leiaute = toml::from_str(texto).map_err(|e| ManifestoInvalido(e.to_string()))?;
        l.verificar()?;
        Ok(l)
    }

    pub fn registro(&self, id: &str) -> Option<&Registro> {
        self.registros.iter().find(|r| r.id == id)
    }

    /// Confere a coerência interna: campos contíguos de 1 até o tamanho, sem sobreposição,
    /// referências existentes e domínios do tamanho do campo.
    fn verificar(&self) -> Result<(), ManifestoInvalido> {
        let erro = |m: String| Err(ManifestoInvalido(m));
        if self.registro(&self.leiaute.cabecalho).is_none() {
            return erro("o cabeçalho não está entre os registros".into());
        }
        verificar_registros(&self.registros)?;
        let existe =
            |reg: &str, campo: &str| self.registro(reg).and_then(|r| r.campo(campo)).is_some();
        let cab = &self.leiaute.cabecalho;
        for (reg, campo) in [
            (cab.as_str(), self.leiaute.campo_competencia.as_str()),
            (cab.as_str(), self.controle.campo.as_str()),
            (cab.as_str(), self.contagem.campo.as_str()),
        ] {
            if !existe(reg, campo) {
                return erro(format!("referência inexistente: {reg}/{campo}"));
            }
        }
        for p in &self.controle.parcelas {
            if !existe(&p.registro, &p.campo) {
                return erro(format!(
                    "parcela do controle inexistente: {}/{}",
                    p.registro, p.campo
                ));
            }
        }
        if let Some(v) = &self.vinculo {
            for r in std::iter::once((&v.corpo.registro, &v.corpo.campo))
                .chain(v.filhos.iter().map(|f| (&f.registro, &f.campo)))
            {
                if !existe(r.0, r.1) {
                    return erro(format!("vínculo inexistente: {}/{}", r.0, r.1));
                }
            }
        }
        if let Some(f) = &self.folha {
            for r in &f.seq_max {
                if !existe(&r.registro, &f.campo_folha) || !existe(&r.registro, &f.campo_seq) {
                    return erro(format!(
                        "folha/sequência inexistente no registro {}",
                        r.registro
                    ));
                }
            }
        }
        if let Some(t) = &self.total_acoes {
            for r in &t.registros {
                if !existe(r, &t.campo) {
                    return erro(format!("total de ações inexistente: {}/{}", r, t.campo));
                }
            }
            for a in &t.acoes {
                if self.registro(a).is_none() {
                    return erro(format!("registro de ações inexistente: {a}"));
                }
            }
        }
        if let Some(p) = &self.paciente {
            for c in &p.campos_exclusivos {
                if !existe(&p.registro, c) {
                    return erro(format!(
                        "campo de paciente inexistente: {}/{}",
                        p.registro, c
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Confere a coerência dos registros: campos contíguos de 1 até o tamanho, sem sobreposição e
/// com domínios do tamanho do campo.
pub(crate) fn verificar_registros(registros: &[Registro]) -> Result<(), ManifestoInvalido> {
    let erro = |m: String| Err(ManifestoInvalido(m));
    for r in registros {
        let mut prox = 1;
        for c in &r.campos {
            if c.ini != prox || c.fim < c.ini {
                return erro(format!(
                    "registro {}, campo {}: posição {}-{} não continua a anterior (esperado início {})",
                    r.id, c.nome, c.ini, c.fim, prox
                ));
            }
            prox = c.fim + 1;
            if c.dominio.iter().any(|d| d.len() > c.tamanho()) {
                return erro(format!(
                    "registro {}, campo {}: domínio maior que o campo",
                    r.id, c.nome
                ));
            }
        }
        if prox - 1 != r.tamanho {
            return erro(format!(
                "registro {}: campos vão até {}, mas o tamanho é {}",
                r.id,
                prox - 1,
                r.tamanho
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn manifestos_embutidos_sao_coerentes() {
        let bpa = Leiaute::bpa();
        assert_eq!(bpa.registro("02").unwrap().tamanho, 48);
        assert_eq!(bpa.registro("03").unwrap().tamanho, 351);
        assert_eq!(bpa.registro("01").unwrap().tamanho, 130);
        let apac = Leiaute::apac();
        assert_eq!(apac.registro("14").unwrap().tamanho, 537);
        assert_eq!(apac.registro("13").unwrap().tamanho, 97);
        assert_eq!(apac.registro("01").unwrap().tamanho, 137);
    }

    #[test]
    fn manifesto_raas_confere_com_o_pdf() {
        let raas = Leiaute::raas();
        assert_eq!(raas.registro("01").unwrap().tamanho, 144);
        assert_eq!(raas.registro("15").unwrap().tamanho, 407);
        assert_eq!(raas.registro("16").unwrap().tamanho, 110);
        // Seq. 45 do PDF (CPF) e seq. 7 da linha 16 (ação) nas posições oficiais.
        let cpf = raas.registro("15").unwrap().campo("ras-cpfpct").unwrap();
        assert_eq!((cpf.ini, cpf.fim), (392, 402));
        // PDF de agosto/2026: campo 46 "sem CPF" em 403 e o reservado empurrado para 404-407.
        let sem = raas
            .registro("15")
            .unwrap()
            .campo("ras-pct-sem-cpf-rgc")
            .unwrap();
        assert_eq!((sem.ini, sem.fim), (403, 403));
        // Linhas 04 e 05 (RAAS.xls, 2013): 379 e 116 com CR+LF => 377 e 114.
        assert_eq!(raas.registro("04").unwrap().tamanho, 377);
        assert_eq!(raas.registro("05").unwrap().tamanho, 114);
        assert!(raas.registro("04").unwrap().tamanho_nao_confirmado);
        let ac = raas.registro("05").unwrap().campo("ras-acao").unwrap();
        assert_eq!((ac.ini, ac.fim), (41, 50));
        let q = raas.registro("05").unwrap().campo("ras-qtd").unwrap();
        assert_eq!((q.ini, q.fim), (98, 103));
        let tot = raas
            .registro("04")
            .unwrap()
            .campo("ras-total-acoes")
            .unwrap();
        assert_eq!((tot.ini, tot.fim), (291, 295));
        let acao = raas.registro("16").unwrap().campo("ras-acao").unwrap();
        assert_eq!((acao.ini, acao.fim), (41, 50));
    }

    #[test]
    fn manifesto_com_buraco_e_recusado() {
        let t = BPA_TOML
            .replace("\r\n", "\n")
            .replace("ini = 3\nfim = 9", "ini = 4\nfim = 9");
        let e = Leiaute::de_toml(&t).unwrap_err();
        assert!(e.0.contains("não continua"), "{e}");
    }
}
