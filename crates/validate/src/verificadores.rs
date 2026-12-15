//! Dígitos verificadores de documentos (CPF, CNS e CNPJ).
//!
//! Algoritmos de fontes oficiais:
//! - CPF: módulo 11 da Receita Federal (dois dígitos, pesos 10..2 e 11..2; resto menor que 2
//!   vira 0). Sequências de um único dígito repetido (000..., 111...) são recusadas.
//! - CNS: Cartão Nacional de Saúde, regra do DATASUS. Números iniciados em 1 ou 2 derivam do
//!   PIS/PASEP (11 dígitos + "000" ou "001" + dígito); iniciados em 7, 8 ou 9 são provisórios e
//!   a soma ponderada (pesos 15 a 1) dos 15 dígitos deve ser múltipla de 11.
//!
//! - CNPJ (numérico e alfanumérico, vigente desde jul/2026): "Cálculo dos dígitos verificadores de
//!   CNPJ alfanumérico" (Receita Federal, manual-dv-cnpj.pdf). 12 caracteres [0-9A-Z] + 2 DV
//!   numéricos; valor do caractere = código ASCII - 48; pesos 2 a 9 da direita para a esquerda,
//!   recomeçando após o oitavo; módulo 11; resto 0 ou 1 dá DV 0, senão 11 - resto; o 2º DV usa
//!   os 12 caracteres mais o 1º DV. O CNPJ só de dígitos é o mesmo cálculo.
//!
//! CNES: o PDF diz "com dígito verificador", mas não há algoritmo em fonte oficial lida até
//! aqui; não é conferido (pendência registrada em docs/fases/fase-5.md).
//!
//! As funções recebem só dígitos ASCII e nunca devolvem nem registram o valor.

use serde::Deserialize;

/// Documento cujo dígito verificador um campo carrega.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verificador {
    Cpf,
    Cns,
    Cnpj,
}

impl Verificador {
    /// Número de dígitos que o documento tem.
    pub fn digitos(self) -> usize {
        match self {
            Verificador::Cpf => 11,
            Verificador::Cns => 15,
            Verificador::Cnpj => 14,
        }
    }

    /// `true` se `v` (só dígitos, já sem brancos) é um documento válido.
    pub fn valido(self, v: &[u8]) -> bool {
        match self {
            Verificador::Cpf => cpf_valido(v),
            Verificador::Cns => cns_valido(v),
            Verificador::Cnpj => cnpj_valido(v),
        }
    }
}

fn dig(v: &[u8]) -> Option<Vec<u32>> {
    v.iter()
        .map(|b| b.is_ascii_digit().then(|| u32::from(b - b'0')))
        .collect()
}

pub fn cpf_valido(v: &[u8]) -> bool {
    let Some(d) = dig(v) else { return false };
    if d.len() != 11 || d.iter().all(|x| *x == d[0]) {
        return false;
    }
    let dv = |n: usize| {
        let soma: u32 = d[..n]
            .iter()
            .enumerate()
            .map(|(i, x)| x * (n as u32 + 1 - i as u32))
            .sum();
        let r = soma * 10 % 11;
        if r == 10 { 0 } else { r }
    };
    dv(9) == d[9] && dv(10) == d[10]
}

/// CNPJ numérico ou alfanumérico (letras maiúsculas) com os dois DV corretos.
pub fn cnpj_valido(v: &[u8]) -> bool {
    if v.len() != 14 {
        return false;
    }
    let valor = |b: u8| -> Option<u32> {
        (b.is_ascii_digit() || b.is_ascii_uppercase()).then(|| u32::from(b - b'0'))
    };
    let Some(d) = v.iter().map(|b| valor(*b)).collect::<Option<Vec<u32>>>() else {
        return false;
    };
    if !v[12].is_ascii_digit() || !v[13].is_ascii_digit() {
        return false;
    }
    let dv = |n: usize| {
        let soma: u32 = d[..n]
            .iter()
            .rev()
            .enumerate()
            .map(|(i, x)| x * (2 + (i as u32 % 8)))
            .sum();
        let r = soma % 11;
        if r < 2 { 0 } else { 11 - r }
    };
    dv(12) == d[12] && dv(13) == d[13]
}

pub fn cns_valido(v: &[u8]) -> bool {
    let Some(d) = dig(v) else { return false };
    if d.len() != 15 {
        return false;
    }
    let soma = |n: usize| -> u32 {
        d[..n]
            .iter()
            .enumerate()
            .map(|(i, x)| x * (15 - i as u32))
            .sum()
    };
    match d[0] {
        1 | 2 => {
            let s = soma(11);
            let mut dv = 11 - s % 11;
            if dv == 11 {
                dv = 0;
            }
            let (sufixo, dv) = if dv == 10 {
                let s2 = s + 2;
                let mut dv2 = 11 - s2 % 11;
                if dv2 == 11 {
                    dv2 = 0;
                }
                ([0, 0, 1], dv2)
            } else {
                ([0, 0, 0], dv)
            };
            d[11..14] == sufixo && d[14] == dv
        }
        7..=9 => soma(15) % 11 == 0,
        _ => false,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Gera CNS definitivo sintético a partir de 11 dígitos de PIS fictícios.
    fn cns_definitivo(pis: &str) -> String {
        let d: Vec<u32> = pis.bytes().map(|b| u32::from(b - b'0')).collect();
        let s: u32 = d.iter().enumerate().map(|(i, x)| x * (15 - i as u32)).sum();
        let mut dv = 11 - s % 11;
        if dv == 11 {
            dv = 0;
        }
        if dv == 10 {
            let s2 = s + 2;
            let mut dv2 = 11 - s2 % 11;
            if dv2 == 11 {
                dv2 = 0;
            }
            format!("{pis}001{dv2}")
        } else {
            format!("{pis}000{dv}")
        }
    }

    #[test]
    fn cpf_exemplos_publicos() {
        // CPFs de teste amplamente publicados (não pertencem a pessoas reais conhecidas).
        assert!(cpf_valido(b"52998224725"));
        assert!(cpf_valido(b"11144477735"));
        assert!(!cpf_valido(b"52998224726"));
        assert!(!cpf_valido(b"12345678901"));
        assert!(!cpf_valido(b"11111111111"));
        assert!(!cpf_valido(b"00000000000"));
        assert!(!cpf_valido(b"5299822472"));
        assert!(!cpf_valido(b"5299822472a"));
    }

    #[test]
    fn cnpj_alfanumerico_exemplo_oficial_e_numericos() {
        // Exemplo do manual oficial da Receita: 12.ABC.345/01DE-35.
        assert!(cnpj_valido(b"12ABC34501DE35"));
        assert!(!cnpj_valido(b"12ABC34501DE36"));
        assert!(!cnpj_valido(b"12ABC34501DE3"));
        assert!(!cnpj_valido(b"12abc34501de35"));
        assert!(!cnpj_valido(b"12ABC34501DEAB"));
        // O CNPJ só de dígitos segue o mesmo cálculo (CNPJ publicado de exemplo).
        assert!(cnpj_valido(b"11222333000181"));
        assert!(!cnpj_valido(b"11222333000182"));
    }

    #[test]
    fn cns_provisorio_soma_multipla_de_11() {
        assert!(cns_valido(b"700000000000005"));
        assert!(!cns_valido(b"700000000000001"));
        assert!(!cns_valido(b"300000000000000"));
        assert!(!cns_valido(b"70000000000000"));
    }

    #[test]
    fn cns_definitivo_dos_dois_ramos() {
        let mut viu_001 = false;
        let mut viu_000 = false;
        for n in 0..2000u64 {
            let pis = format!("1{:010}", n * 7919 % 10_000_000_000);
            let c = cns_definitivo(&pis);
            assert!(cns_valido(c.as_bytes()), "{c}");
            viu_001 |= &c[11..14] == "001";
            viu_000 |= &c[11..14] == "000";
            // Trocar o último dígito invalida.
            let mut b = c.into_bytes();
            b[14] = if b[14] == b'9' { b'0' } else { b[14] + 1 };
            assert!(!cns_valido(&b));
        }
        assert!(viu_001 && viu_000, "os dois ramos precisam ser exercitados");
    }
}
