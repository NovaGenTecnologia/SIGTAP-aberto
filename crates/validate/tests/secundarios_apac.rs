//! Secundários por principal numa APAC sintética (sem dado de paciente).

use sa_validate::{Leiaute, secundarios_por_principal};

fn linha(leiaute: &Leiaute, id: &str, tam: usize, campos: &[(&str, &str)]) -> Vec<u8> {
    let reg = leiaute.registros.iter().find(|r| r.id == id).unwrap();
    let mut l = vec![b' '; tam];
    l[..2].copy_from_slice(id.as_bytes());
    for (nome, v) in campos {
        let c = reg.campos.iter().find(|c| c.nome == *nome).unwrap();
        l[c.ini - 1..c.ini - 1 + v.len()].copy_from_slice(v.as_bytes());
    }
    l.push(b'\n');
    l
}

#[test]
fn secundario_e_agrupado_pelo_principal_da_mesma_apac() {
    let l = Leiaute::apac();
    let mut d = Vec::new();
    // APAC 1 (principal ...10): o principal e dois secundários, um repetido.
    d.extend(linha(
        &l,
        "14",
        537,
        &[("apa-num", "1111111111111"), ("apa-codprinc", "0901010014")],
    ));
    d.extend(linha(
        &l,
        "13",
        100,
        &[
            ("pap-num", "1111111111111"),
            ("pap-codproc", "0901010014"),
            ("pap-qtdprod", "0000001"),
        ],
    ));
    d.extend(linha(
        &l,
        "13",
        100,
        &[
            ("pap-num", "1111111111111"),
            ("pap-codproc", "0201010160"),
            ("pap-qtdprod", "0000002"),
        ],
    ));
    // APAC 2 (principal comum): o mesmo secundário, 1 unidade.
    d.extend(linha(
        &l,
        "14",
        537,
        &[("apa-num", "2222222222222"), ("apa-codprinc", "0301010072")],
    ));
    d.extend(linha(
        &l,
        "13",
        100,
        &[
            ("pap-num", "2222222222222"),
            ("pap-codproc", "0301010072"),
            ("pap-qtdprod", "0000001"),
        ],
    ));
    d.extend(linha(
        &l,
        "13",
        100,
        &[
            ("pap-num", "2222222222222"),
            ("pap-codproc", "0201010160"),
            ("pap-qtdprod", "0000001"),
        ],
    ));
    let s = secundarios_por_principal(&l, &d);
    assert_eq!((s.apac_sem_principal, s.apac_sem_corpo), (0, 0));
    let s = s.por_codigo;
    assert_eq!(
        s.len(),
        1,
        "o principal de cada APAC não conta como secundário"
    );
    let m = &s["0201010160"];
    assert_eq!(m["0901010014"], 2);
    assert_eq!(m["0301010072"], 1);
}

#[test]
fn bpa_nao_tem_secundario() {
    assert!(
        secundarios_por_principal(&Leiaute::bpa(), b"01#BPA#\n")
            .por_codigo
            .is_empty()
    );
}

#[test]
fn apac_sem_principal_ou_sem_corpo_e_contada_e_nao_deduzida() {
    let l = Leiaute::apac();
    let mut d = Vec::new();
    // APAC 1: corpo 14 com o principal em branco; suas linhas 13 não viram secundárias.
    d.extend(linha(&l, "14", 537, &[("apa-num", "1111111111111")]));
    d.extend(linha(
        &l,
        "13",
        100,
        &[
            ("pap-num", "1111111111111"),
            ("pap-codproc", "0201010160"),
            ("pap-qtdprod", "0000002"),
        ],
    ));
    // APAC 2: linhas 13 (duas) sem corpo 14: conta uma APAC.
    for cod in ["0201010160", "0301010072"] {
        d.extend(linha(
            &l,
            "13",
            100,
            &[
                ("pap-num", "2222222222222"),
                ("pap-codproc", cod),
                ("pap-qtdprod", "0000001"),
            ],
        ));
    }
    let s = secundarios_por_principal(&l, &d);
    assert!(s.por_codigo.is_empty());
    assert_eq!((s.apac_sem_principal, s.apac_sem_corpo), (1, 1));
}
