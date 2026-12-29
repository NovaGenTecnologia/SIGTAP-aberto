//! Cabeçalho completo (74 colunas) e duas linhas do arquivo real da CMED (29/12/2026).
//! São dados públicos de produto, sem paciente.
use sa_cmed::{Banco, Origem, ler};

const CABECALHO: &str = "SUBSTÂNCIA;CNPJ;LABORATÓRIO;CÓDIGO GGREM;REGISTRO;EAN 1;EAN 2;EAN 3;PRODUTO;APRESENTAÇÃO;CLASSE TERAPÊUTICA;TIPO DE PRODUTO (STATUS DO PRODUTO);REGIME DE PREÇO;PF Sem Impostos;PF 0%;PF 12 %;PF 12 %  ALC;PF 17 %;PF 17 %  ALC;PF 17,5 %;PF 17,5 %  ALC;PF 18 %;PF 18 %  ALC;PF 19 %;PF 19 %  ALC;PF 19,5 %;PF 19,5 %  ALC;PF 20 %;PF 20 %  ALC;PF 20,5 %;PF 20,5 %  ALC;PF 21 %;PF 21 %  ALC;PF 22 %;PF 22 %  ALC;PF 22,5 %;PF 22,5 %  ALC;PF 23 %;PF 23 %  ALC;PMVG Sem Impostos;PMVG 0 %;PMVG 12 %;PMVG 12 %  ALC;PMVG 17 %;PMVG 17 %  ALC;PMVG 17,5 %;PMVG 17,5 %  ALC;PMVG 18 %;PMVG 18 %  ALC;PMVG 19 %;PMVG 19 %  ALC;PMVG 19,5 %;PMVG 19,5 %  ALC;PMVG 20 %;PMVG 20 %  ALC;PMVG 20,5 %;PMVG 20,5 %  ALC;PMVG 21 %;PMVG 21 %  ALC;PMVG 22 %;PMVG 22 %  ALC;PMVG 22,5 %;PMVG 22,5 %  ALC;PMVG 23 %;PMVG 23 %  ALC;RESTRIÇÃO HOSPITALAR;CAP;CONFAZ 87;ICMS 0%;ANÁLISE RECURSAL;LISTA DE CONCESSÃO DE CRÉDITO TRIBUTÁRIO (PIS/COFINS);COMERCIALIZAÇÃO 2025;TARJA;DESTINAÇÃO COMERCIAL 9";
const LINHA_1: &str = "\"21-ACETATO DE DEXAMETASONA;CLOTRIMAZOL\";18.459.628/0001-15;BAYER S.A.;538912020009303;1705600230032;7891106000956;    -     ;    -     ;BAYCUTEN N;10 MG/G + 0,443 MG/G CREM DERM CT BG AL X 40 G;D7B2 - CORTICOESTERÓIDES ASSOCIADOS A ANTIMICOTICOS;Novo;Regulado;27,44;30,73;34,92;31,18;37,02;33,06;37,25;33,26;37,48;33,46;37,94;33,87;38,17;34,08;38,41;34,30;38,65;34,51;38,90;34,73;39,40;35,18;39,65;35,40;39,91;35,63;22,01;24,65;28,01;25,01;29,69;26,52;29,88;26,68;30,06;26,84;30,43;27,17;30,62;27,33;30,81;27,51;31,00;27,68;31,20;27,86;31,60;28,22;31,80;28,39;32,01;28,58;Não;Não;Não;Não;;Negativa;Sim;- (*) ;";
const LINHA_2: &str = "ABATACEPTE;56.998.982/0001-07;BRISTOL-MYERS SQUIBB FARMACÊUTICA LTDA;505107701157215;1018003900019;7896016806469;    -     ;    -     ;ORENCIA;250 MG PO LIOF SOL INJ CT 1 FA + SER DESCARTÁVEL;M1C - AGENTES ANTI-REUMÁTICOS ESPECÍFICOS;Biológico;Regulado;2098,20;2123,68;2413,27;2384,31;2558,65;2527,95;2574,16;2543,27;2589,85;2558,78;2621,83;2590,37;2638,11;2606,45;2654,60;2622,74;2671,30;2639,24;2688,20;2655,94;2722,67;2689,99;2740,23;2707,35;2758,03;2724,93;1682,97;1703,40;1935,68;1912,46;2052,29;2027,67;2064,73;2039,96;2077,32;2052,40;2102,97;2077,74;2116,03;2090,63;2129,25;2103,70;2142,65;2116,93;2156,20;2130,33;2183,85;2157,64;2197,94;2171,57;2212,22;2185,67;Sim;Sim;Não;Não;;Positiva;Sim;Tarja Vermelha;";

fn amostra() -> Vec<u8> {
    let mut v = vec![0xEF, 0xBB, 0xBF];
    v.extend(format!("{CABECALHO}\r\n{LINHA_1}\r\n{LINHA_2}\r\n").as_bytes());
    v
}

#[test]
fn le_o_cabecalho_real() {
    let v = ler(&amostra()).unwrap();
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
