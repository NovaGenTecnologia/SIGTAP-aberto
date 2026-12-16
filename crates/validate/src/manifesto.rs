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

/// Total de ações gravado nas folhas (RAAS): a soma dos totais das linhas `registro` precisa
/// ser igual ao número de linhas `acoes`.
#[derive(Debug, Clone, Deserialize)]
pub struct TotalAcoes {
    pub registro: String,
    pub campo: String,
    pub acoes: String,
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

    /// Leiaute da RAAS Psicossocial (cabeçalho, folha do paciente e ações) embutido no programa.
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
        for r in &self.registros {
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
        if let Some(t) = &self.total_acoes
            && (!existe(&t.registro, &t.campo) || self.registro(&t.acoes).is_none())
        {
            return erro(format!(
                "total de ações inexistente: {}/{}",
                t.registro, t.campo
            ));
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
        assert_eq!(raas.registro("15").unwrap().tamanho, 406);
        assert_eq!(raas.registro("16").unwrap().tamanho, 110);
        // Seq. 45 do PDF (CPF) e seq. 7 da linha 16 (ação) nas posições oficiais.
        let cpf = raas.registro("15").unwrap().campo("ras-cpfpct").unwrap();
        assert_eq!((cpf.ini, cpf.fim), (392, 402));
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
