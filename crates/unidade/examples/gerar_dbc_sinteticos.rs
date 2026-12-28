//! Gera `.dbc` 100% sintéticos (CNES de MS e produção SIA/SIH) para a varredura de telas no CI.
//! Estabelecimentos, valores e quantidades são inventados; nada é oficial nem de paciente.
//! Uso: `cargo run -p sa-unidade --example gerar_dbc_sinteticos -- <pasta>`; depois `cnes-importar` e `producao-importar`.
use sa_packs::producao::sintetico::{dbf, dbf_tipado};
use sa_sources::dbc::de_dbf_sintetico;
use std::path::Path;

fn l(v: &[&str]) -> Vec<String> {
    v.iter().map(ToString::to_string).collect()
}

fn gravar(pasta: &Path, nome: &str, campos: &[(&str, u8)], linhas: &[Vec<String>]) {
    std::fs::write(pasta.join(nome), de_dbf_sintetico(&dbf(campos, linhas))).unwrap();
}

fn gravar_t(pasta: &Path, nome: &str, campos: &[(&str, char, u8)], linhas: &[Vec<String>]) {
    std::fs::write(
        pasta.join(nome),
        de_dbf_sintetico(&dbf_tipado(campos, linhas)),
    )
    .unwrap();
}

/// Mesma regra do gerador de SIGTAP (scripts/ci/gerar_sigtap_sintetico.py).
fn codigo(i: u32) -> String {
    format!(
        "{:02}{:02}{:02}{:03}{}",
        1 + i % 5,
        1 + i % 4,
        1 + i % 3,
        i,
        i % 10
    )
}

fn main() {
    let raiz = std::path::PathBuf::from(std::env::args().nth(1).expect("informe a pasta de saída"));
    let (cnes, producao) = (raiz.join("cnes"), raiz.join("producao"));
    std::fs::create_dir_all(&cnes).unwrap();
    std::fs::create_dir_all(&producao).unwrap();

    // Três estabelecimentos; o primeiro é o "da unidade" e tem de tudo.
    let ests = [
        ("2000001", "500270"),
        ("2000002", "500270"),
        ("2000003", "500830"),
    ];
    let comp = "202603";
    let cab = |extra: &[(&'static str, u8)]| {
        let mut c = vec![("CNES", 7), ("CODUFMUN", 6)];
        c.extend_from_slice(extra);
        c.push(("COMPETEN", 6));
        c
    };
    let por_est = |f: &dyn Fn(&str, &str) -> Vec<Vec<String>>| -> Vec<Vec<String>> {
        ests.iter().flat_map(|(c, m)| f(c, m)).collect()
    };
    gravar(
        &cnes,
        "STMS2603.dbc",
        &cab(&[("PF_PJ", 1), ("TP_UNID", 2), ("NAT_JUR", 4)]),
        &por_est(&|c, m| vec![l(&[c, m, "3", "05", "1023", comp])]),
    );
    let habs = ["0601", "0602", "0701", "0702", "0801"];
    gravar(
        &cnes,
        "HBMS2603.dbc",
        &cab(&[("SGRUPHAB", 6), ("CMPT_INI", 6), ("CMPT_FIM", 6)]),
        &por_est(&|c, m| {
            habs.iter()
                .map(|h| l(&[c, m, h, "202001", "999999", comp]))
                .collect()
        }),
    );
    gravar(
        &cnes,
        "SRMS2603.dbc",
        &cab(&[("SERV_ESP", 3), ("CLASS_SR", 3)]),
        &por_est(&|c, m| {
            (1..=6)
                .map(|s| l(&[c, m, &format!("{:03}", 100 + s), "001", comp]))
                .collect()
        }),
    );
    gravar_t(
        &cnes,
        "LTMS2603.dbc",
        &[
            ("CNES", 'C', 7),
            ("CODUFMUN", 'C', 6),
            ("TP_LEITO", 'C', 2),
            ("CODLEITO", 'C', 2),
            ("QT_EXIST", 'N', 4),
            ("QT_SUS", 'N', 4),
            ("COMPETEN", 'C', 6),
        ],
        &por_est(&|c, m| {
            (1..=4)
                .map(|s| l(&[c, m, "01", &format!("{s:02}"), "0010", "0008", comp]))
                .collect()
        }),
    );
    gravar_t(
        &cnes,
        "EQMS2603.dbc",
        &[
            ("CNES", 'C', 7),
            ("CODUFMUN", 'C', 6),
            ("TIPEQUIP", 'C', 2),
            ("CODEQUIP", 'C', 2),
            ("QT_EXIST", 'N', 4),
            ("COMPETEN", 'C', 6),
        ],
        &por_est(&|c, m| {
            (1..=3)
                .map(|s| l(&[c, m, "01", &format!("{s:02}"), "0002", comp]))
                .collect()
        }),
    );
    let nomes = [
        "HOSPITAL REGIONAL SINTÉTICO DE REFERÊNCIA EM ALTA COMPLEXIDADE E ENSINO",
        "UNIDADE DE PRONTO ATENDIMENTO SINTÉTICA",
        "CLÍNICA SINTÉTICA DE DIAGNÓSTICO",
    ];
    let cad: Vec<Vec<String>> = ests
        .iter()
        .zip(nomes)
        .map(|((c, _), n)| l(&[c, n, n]))
        .collect();
    std::fs::write(
        cnes.join("CADGERMS.dbf"),
        dbf(&[("CNES", 7), ("FANTASIA", 80), ("RAZ_SOCI", 80)], &cad),
    )
    .unwrap();

    // Produção: 12 meses de SIA (PA) e SIH (RD) para os 3 CNES, com extremos (R$ 1.200.250,00 e nomes longos vêm do SIGTAP).
    for mes in 0..12u32 {
        let (ano, m) = if mes < 9 {
            (2025, mes + 4)
        } else {
            (2026, mes - 8)
        };
        let mvm = format!("{ano}{m:02}");
        let pa_campos = [
            ("PA_CODUNI", 7),
            ("PA_MVM", 6),
            ("PA_PROC_ID", 10),
            ("PA_QTDAPR", 8),
            ("PA_VALAPR", 12),
            ("PA_CNSMED", 15),
            ("PA_DOCORIG", 1),
            ("PA_INDICA", 1),
            ("PA_TPFIN", 2),
            ("PA_UFMUN", 6),
        ];
        let mut pa = Vec::new();
        for (c, mun) in ests {
            for i in 1..=60u32 {
                if (i + mes) % 7 == 0 {
                    continue;
                }
                let valor = if i == 5 {
                    "1200250.00".to_string()
                } else {
                    format!("{}.00", 10 * i)
                };
                pa.push(l(&[
                    c,
                    &mvm,
                    &codigo(i),
                    &format!("{}", 1 + (i * (mes + 1)) % 90),
                    &valor,
                    "",
                    "C",
                    "5",
                    "01",
                    mun,
                ]));
            }
        }
        gravar(
            &producao,
            &format!("PAMS{:02}{m:02}a.dbc", ano % 100),
            &pa_campos,
            &pa,
        );
        let rd_campos = [
            ("CNES", 7),
            ("ANO_CMPT", 4),
            ("MES_CMPT", 2),
            ("PROC_REA", 10),
            ("VAL_TOT", 12),
            ("N_AIH", 13),
            ("FINANC", 2),
            ("DIAS_PERM", 3),
            ("MUNIC_MOV", 6),
        ];
        let mut rd = Vec::new();
        for (c, mun) in ests {
            for i in 1..=60u32 {
                for k in 0..(1 + (i + mes) % 3) {
                    rd.push(l(&[
                        c,
                        &ano.to_string(),
                        &format!("{m:02}"),
                        &codigo(i),
                        &format!("{}.50", 120 * i),
                        &format!("5{mes:02}{i:03}{k:07}"),
                        "04",
                        &format!("{}", 1 + i % 12),
                        mun,
                    ]));
                }
            }
        }
        gravar(
            &producao,
            &format!("RDMS{:02}{m:02}.dbc", ano % 100),
            &rd_campos,
            &rd,
        );
    }
    println!("gerado em {}", raiz.display());
}
