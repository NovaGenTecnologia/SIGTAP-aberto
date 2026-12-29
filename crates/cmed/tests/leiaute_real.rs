//! Cabeçalho completo (74 colunas) e duas linhas do arquivo real da CMED (29/12/2026).
//! São dados públicos de produto, sem paciente.
use sa_cmed::{Banco, Origem, ler};

#[test]
fn le_o_cabecalho_real() {
    let v = ler(include_bytes!("amostras/amostra_real_gov.csv")).unwrap();
    assert_eq!(v.len(), 2);
    let a = &v[1];
    assert_eq!(
        (a.ggrem.as_str(), a.registro.as_str()),
        ("505107701157215", "1018003900019")
    );
    assert_eq!(a.ean[0], "7896016806469");
    assert_eq!(a.ean[1], "");
    // PF: sem impostos, 0% e 24 colunas de alíquota; PMVG igual.
    assert_eq!(a.precos.iter().filter(|p| p.grandeza == "PF").count(), 26);
    assert_eq!(a.precos.iter().filter(|p| p.grandeza == "PMVG").count(), 26);
    let pmvg = a
        .precos
        .iter()
        .find(|p| p.grandeza == "PMVG" && p.aliquota == "sem impostos")
        .unwrap();
    assert_eq!(pmvg.centavos, 168297);
    let c = |n: &str| {
        a.atributos
            .iter()
            .find(|(k, _)| k == n)
            .map(|(_, v)| v.as_str())
    };
    assert_eq!(c("CAP"), Some("Sim"));
    assert_eq!(c("TARJA"), Some("Tarja Vermelha"));
    assert_eq!(a.atributos.len(), 9);
    assert_eq!(v[0].substancia, "21-ACETATO DE DEXAMETASONA;CLOTRIMAZOL");
    let mut b = Banco::em_memoria().unwrap();
    b.gravar(&v, &Origem::default()).unwrap();
    assert_eq!(b.buscar("orencia", 5).unwrap()[0].precos.len(), 52);
}
