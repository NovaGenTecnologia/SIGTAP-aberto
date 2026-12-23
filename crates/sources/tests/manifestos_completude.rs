//! P86: completude dos manifestos (regra 4: nenhum atributo de fonte oficial é descartado sem
//! registro). Sem dado real: confere o manifesto embutido contra o inventário de campos que
//! `docs/fontes/inventario-de-dados.md` registra a partir do Informe Técnico e de arquivo real.
//!
//! Cada campo do inventário tem de estar (a) declarado no manifesto (lido, opcional ou dimensão),
//! (b) marcado como pessoal em `pessoais` (não gravado por privacidade) ou (c) na lista de
//! pendências abaixo, com o motivo. Pendência que o manifesto passou a cobrir também reprova
//! (a lista não pode apodrecer). `cargo test -p sa-sources --test manifestos_completude --
//! --nocapture` imprime o relatório de campos sem destino.

use sa_sources::{cnes, producao};
use std::collections::BTreeSet;

const INVENTARIO: &str = include_str!("../../../docs/fontes/inventario-de-dados.md");

/// Nomes de campo (em crases, só na primeira coluna das tabelas) de um trecho do inventário.
fn campos_do_trecho(inicio: &str, fim: &str) -> BTreeSet<String> {
    let a = INVENTARIO
        .find(inicio)
        .unwrap_or_else(|| panic!("trecho \"{inicio}\" sumiu do inventário: atualize o teste"));
    let resto = &INVENTARIO[a + inicio.len()..];
    let b = resto.find(fim).unwrap_or(resto.len());
    let mut nomes = BTreeSet::new();
    for linha in resto[..b].lines().filter(|l| l.starts_with('|')) {
        let Some(col) = linha.split('|').nth(1) else {
            continue;
        };
        for (i, parte) in col.split('`').enumerate() {
            let p = parte.trim();
            let campo = i % 2 == 1
                && p.len() >= 3
                && p.as_bytes()[0].is_ascii_uppercase()
                && p.bytes()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_');
            if campo {
                nomes.insert(p.to_string());
            }
        }
    }
    nomes
}

/// Compara o inventário com o manifesto e devolve (campos sem destino, pendências já cobertas).
fn auditar(
    tipo: &str,
    inventario: &BTreeSet<String>,
    pendencias: &[(&str, &str)],
) -> (Vec<String>, Vec<String>) {
    let m = producao::Manifesto::carregar();
    let t = m
        .tipos
        .iter()
        .find(|t| t.codigo == tipo)
        .expect("tipo no manifesto");
    let mut destino: BTreeSet<&str> = t.campos_lidos().into_iter().collect();
    destino.extend(t.campos_opcionais());
    destino.extend(t.pessoais.iter().map(String::as_str));
    let pend: BTreeSet<&str> = pendencias.iter().map(|(c, _)| *c).collect();
    let sem_destino: Vec<String> = inventario
        .iter()
        .filter(|c| !destino.contains(c.as_str()) && !pend.contains(c.as_str()))
        .cloned()
        .collect();
    let obsoletas: Vec<String> = pend
        .iter()
        .filter(|c| destino.contains(*c) || !inventario.contains(**c))
        .map(|c| c.to_string())
        .collect();
    println!(
        "== {tipo}: {} campos no inventário, {} com destino no manifesto, {} pendentes",
        inventario.len(),
        inventario
            .iter()
            .filter(|c| destino.contains(c.as_str()))
            .count(),
        pendencias.len()
    );
    for (c, motivo) in pendencias {
        println!("   pendente {c}: {motivo}");
    }
    (sem_destino, obsoletas)
}

const PA_PENDENCIAS: &[(&str, &str)] = &[
    (
        "PA_CIDSEC",
        "CID de paciente (APAC e BPA-I): vai para `dimensoes_uf` com o piso < 5 depois de medir tamanho e tempo da carga em SP (mesma condição de PA_CIDPRI)",
    ),
    (
        "PA_CIDCAS",
        "CID de paciente (APAC e BPA-I): vai para `dimensoes_uf` com o piso < 5 depois de medir tamanho e tempo da carga em SP (mesma condição de PA_CIDPRI)",
    ),
    (
        "NU_PA_TOT",
        "valor unitário da tabela (soma sem sentido): não gravado por decisão do inventário",
    ),
    (
        "NU_VPA_TOT",
        "valor unitário da tabela (soma sem sentido): não gravado por decisão do inventário",
    ),
    (
        "PA_INE",
        "identificação da equipe: vazio em todos os registros medidos (MS 07/2026)",
    ),
    (
        "PA_FNTORC",
        "atributo do estabelecimento: o cadastro do CNES já o traz; sem decisão de produto para repetir na produção",
    ),
    (
        "PA_TPUPS",
        "atributo do estabelecimento: o cadastro do CNES já o traz; sem decisão de produto para repetir na produção",
    ),
    (
        "PA_TIPPRE",
        "atributo do estabelecimento: o cadastro do CNES já o traz; sem decisão de produto para repetir na produção",
    ),
    (
        "PA_MN_IND",
        "atributo do estabelecimento: o cadastro do CNES já o traz; sem decisão de produto para repetir na produção",
    ),
    (
        "PA_NAT_JUR",
        "atributo do estabelecimento: o cadastro do CNES já o traz; sem decisão de produto para repetir na produção",
    ),
];

const RD_PENDENCIAS: &[(&str, &str)] = &[
    (
        "DIAG_PRINC",
        "diagnóstico (clínico): vai para `dimensoes_uf` com o piso < 5 junto com os CID do PA, depois de medir a carga em SP",
    ),
    (
        "CID_ASSO",
        "diagnóstico (clínico): vai para `dimensoes_uf` com o piso < 5 junto com os CID do PA, depois de medir a carga em SP",
    ),
    (
        "CID_MORTE",
        "diagnóstico (clínico): vai para `dimensoes_uf` com o piso < 5 junto com os CID do PA, depois de medir a carga em SP",
    ),
    (
        "CID_NOTIF",
        "diagnóstico (clínico): vai para `dimensoes_uf` com o piso < 5 junto com os CID do PA, depois de medir a carga em SP",
    ),
    (
        "MORTE",
        "óbito na internação: dado sensível por estabelecimento; só entra por UF com o piso < 5, depois da decisão do cliente",
    ),
    (
        "MARCA_UTI",
        "significado e valores não medidos em arquivo real (só o Informe Técnico): medir em RD real antes de gravar",
    ),
    (
        "MARCA_UCI",
        "significado e valores não medidos em arquivo real (só o Informe Técnico): medir em RD real antes de gravar",
    ),
    (
        "PROC_SOLIC",
        "significado e valores não medidos em arquivo real (só o Informe Técnico): medir em RD real antes de gravar",
    ),
    (
        "NAT_JUR",
        "atributo do estabelecimento ou indicador sem valores medidos em arquivo real: medir em RD real antes de gravar (o cadastro do CNES traz os do estabelecimento)",
    ),
    (
        "GESTAO",
        "atributo do estabelecimento ou indicador sem valores medidos em arquivo real: medir em RD real antes de gravar (o cadastro do CNES traz os do estabelecimento)",
    ),
    (
        "CNPJ_MANT",
        "atributo do estabelecimento ou indicador sem valores medidos em arquivo real: medir em RD real antes de gravar (o cadastro do CNES traz os do estabelecimento)",
    ),
    (
        "INFEHOSP",
        "atributo do estabelecimento ou indicador sem valores medidos em arquivo real: medir em RD real antes de gravar (o cadastro do CNES traz os do estabelecimento)",
    ),
    (
        "GESTRISCO",
        "atributo do estabelecimento ou indicador sem valores medidos em arquivo real: medir em RD real antes de gravar (o cadastro do CNES traz os do estabelecimento)",
    ),
    (
        "VINCPREV",
        "atributo do estabelecimento ou indicador sem valores medidos em arquivo real: medir em RD real antes de gravar (o cadastro do CNES traz os do estabelecimento)",
    ),
];

#[test]
fn pa_todo_campo_do_inventario_tem_destino() {
    let inv = campos_do_trecho("### 4.1 `PA`", "### 4.2 ");
    let (sem, obs) = auditar("PA", &inv, PA_PENDENCIAS);
    assert!(
        sem.is_empty(),
        "PA: campos do inventário sem destino no manifesto nem pendência registrada: {sem:?}"
    );
    assert!(
        obs.is_empty(),
        "PA: pendências que o manifesto já cobre (ou que saíram do inventário): {obs:?}"
    );
}

#[test]
fn rd_todo_campo_do_inventario_tem_destino() {
    let inv = campos_do_trecho("### 5.1 `RD`", "### 5.2 ");
    let (sem, obs) = auditar("RD", &inv, RD_PENDENCIAS);
    assert!(
        sem.is_empty(),
        "RD: campos do inventário sem destino no manifesto nem pendência registrada: {sem:?}"
    );
    assert!(
        obs.is_empty(),
        "RD: pendências que o manifesto já cobre (ou que saíram do inventário): {obs:?}"
    );
}

#[test]
fn producao_campo_gravado_nunca_e_pessoal() {
    for t in &producao::Manifesto::carregar().tipos {
        let pessoais: BTreeSet<&str> = t.pessoais.iter().map(String::as_str).collect();
        assert_eq!(
            pessoais.len(),
            t.pessoais.len(),
            "{}: campo pessoal repetido",
            t.codigo
        );
        let mut usados = t.campos_lidos();
        usados.extend(t.campos_opcionais());
        for c in usados {
            assert!(
                !pessoais.contains(c),
                "{}: {c} é lido/gravado e também marcado como pessoal",
                t.codigo
            );
        }
    }
}

#[test]
fn cnes_regra_de_privacidade_aponta_para_tipos_e_campos_validos() {
    let m = cnes::Manifesto::carregar();
    let tipos: BTreeSet<&str> = m
        .tipos
        .iter()
        .map(|t| t.codigo.as_str())
        .chain(["CAD"])
        .collect();
    for r in &m.privacidade {
        assert!(
            !r.motivo.trim().is_empty(),
            "regra de privacidade sem motivo: {:?}",
            r.campos
        );
        assert!(
            r.sempre != r.quando_campo.is_some(),
            "regra {:?}: use `sempre` ou `quando_campo`, não os dois nem nenhum",
            r.campos
        );
        assert_eq!(
            r.quando_campo.is_some(),
            r.quando_valor.is_some(),
            "regra {:?}: quando_campo e quando_valor andam juntos",
            r.campos
        );
        for t in &r.tipos {
            assert!(
                tipos.contains(t.as_str()),
                "regra de privacidade cita tipo {t} que não existe no manifesto"
            );
        }
        for c in &r.campos {
            assert!(
                c.bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'),
                "campo {c} fora do padrão"
            );
        }
    }
}
