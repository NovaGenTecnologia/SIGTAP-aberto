//! P86: completude dos leiautes de remessa (BPA, APAC, RAAS, CIHA). Os campos cobrem a linha
//! inteira (sem buraco nem sobreposição), cada campo tem nome e descrição, e nenhum nome se
//! repete dentro do registro: o que o PDF oficial define não pode ficar sem declaração.

use sa_validate::{Leiaute, LeiauteCiha};
use std::collections::BTreeSet;

/// Campo: nome, início, fim, descrição. Registro: id, tamanho, campos.
type CampoLinha = (String, usize, usize, String);
type RegistroLinha = (String, usize, Vec<CampoLinha>);

fn conferir(nome: &str, registros: Vec<RegistroLinha>) {
    assert!(!registros.is_empty(), "{nome}: sem registros");
    let mut total = 0;
    for (id, tamanho, campos) in registros {
        let mut prox = 1;
        let mut nomes = BTreeSet::new();
        for (n, ini, fim, desc) in &campos {
            assert!(
                !n.trim().is_empty(),
                "{nome} registro {id}: campo sem nome na posição {ini}"
            );
            assert!(
                !desc.trim().is_empty(),
                "{nome} registro {id}, campo {n}: sem descrição"
            );
            assert_eq!(
                *ini, prox,
                "{nome} registro {id}, campo {n}: buraco ou sobreposição"
            );
            assert!(fim >= ini);
            assert!(
                nomes.insert(n.clone()),
                "{nome} registro {id}: campo {n} repetido"
            );
            prox = fim + 1;
            total += 1;
        }
        assert_eq!(
            prox - 1,
            tamanho,
            "{nome} registro {id}: campos não cobrem a linha inteira"
        );
    }
    println!("{nome}: {total} campos, todos com posição, nome e descrição");
}

fn de_leiaute(l: &Leiaute) -> Vec<RegistroLinha> {
    l.registros
        .iter()
        .map(|r| {
            let c = r
                .campos
                .iter()
                .map(|c| (c.nome.clone(), c.ini, c.fim, c.descricao.clone()))
                .collect();
            (r.id.clone(), r.tamanho, c)
        })
        .collect()
}

#[test]
fn bpa_apac_raas_cobrem_a_linha_inteira() {
    conferir("BPA", de_leiaute(&Leiaute::bpa()));
    conferir("APAC", de_leiaute(&Leiaute::apac()));
    conferir("RAAS", de_leiaute(&Leiaute::raas()));
}

#[test]
fn ciha_cobre_a_linha_inteira() {
    let l = LeiauteCiha::embutido();
    let regs = l
        .registros
        .iter()
        .map(|r| {
            let c = r
                .campos
                .iter()
                .map(|c| (c.nome.clone(), c.ini, c.fim, c.descricao.clone()))
                .collect();
            (r.id.clone(), r.tamanho, c)
        })
        .collect();
    conferir("CIHA", regs);
}
