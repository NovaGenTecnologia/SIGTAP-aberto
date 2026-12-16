//! Provas com XML e XSD SINTÉTICOS (nada de paciente, nada da ANS). Hash de referência
//! calculado por fora com `printf ... | iconv -t latin1 | md5sum`.

use sa_tiss::{Esquemas, conferir_xml};
use sa_validate::Severidade;
use std::path::PathBuf;

const HASH_OK: &str = "e1807b3eb5dc687e293b0977188fbed8";

fn latin1(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| u8::try_from(u32::from(c)).unwrap())
        .collect()
}

fn xml(codigo: &str, tipo: &str, hash: &str) -> Vec<u8> {
    latin1(&format!(
        "<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?>\n\
<ans:mensagemTISS xmlns:ans=\"http://www.ans.gov.br/padroes/tiss/schemas\">\n\
  <ans:cabecalho>\n    <ans:Padrao>04.03.00</ans:Padrao>\n  </ans:cabecalho>\n\
  <ans:corpo>\n    <ans:codigo>{codigo}</ans:codigo>\n    <ans:tipo>{tipo}</ans:tipo>\n    <ans:descricao>Ação</ans:descricao>\n  </ans:corpo>\n\
  <ans:epilogo>\n    <ans:hash>{hash}</ans:hash>\n  </ans:epilogo>\n\
</ans:mensagemTISS>\n"
    ))
}

fn esquemas() -> Esquemas {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/esquemas/sintetico.xsd");
    Esquemas::carregar(&p).expect("XSD sintético compila")
}

fn regras(r: &sa_validate::Relatorio) -> Vec<&str> {
    r.achados.iter().map(|a| a.regra).collect()
}

#[test]
fn arquivo_correto_passa_sem_achados() {
    let r = conferir_xml(&xml("123456", "A", HASH_OK), Some(&esquemas()));
    assert!(r.achados.is_empty(), "{}", r.texto());
    assert!(r.sem_erros());
    assert_eq!(r.leiaute, "TISS (XML), padrão 04.03.00");
}

#[test]
fn hash_alterado_e_detectado() {
    let r = conferir_xml(&xml("123456", "A", &"0".repeat(32)), Some(&esquemas()));
    assert_eq!(regras(&r), ["TIS-003"]);
    assert!(r.achados[0].detalhe.as_ref().unwrap().contains(HASH_OK));
}

#[test]
fn hash_em_maiusculas_e_aceito() {
    let r = conferir_xml(&xml("123456", "A", &HASH_OK.to_uppercase()), None);
    assert_eq!(regras(&r), ["TIS-010"]);
}

#[test]
fn conteudo_alterado_com_hash_antigo_e_detectado() {
    // Troca um dígito do código: o XSD ainda aceita, mas o hash não confere mais.
    let r = conferir_xml(&xml("123457", "A", HASH_OK), Some(&esquemas()));
    assert_eq!(regras(&r), ["TIS-003"]);
}

#[test]
fn hash_ausente() {
    let r = conferir_xml(&xml("123456", "A", ""), None);
    assert!(regras(&r).contains(&"TIS-002"));
}

#[test]
fn violacoes_do_xsd_nao_vazam_o_valor() {
    // Código fora do padrão e tipo fora da enumeração; os valores NÃO podem aparecer.
    let r = conferir_xml(&xml("SEGREDO", "ZZZ", HASH_OK), Some(&esquemas()));
    let t = r.texto();
    assert!(!t.contains("SEGREDO") && !t.contains("ZZZ"), "{t}");
    assert!(
        regras(&r).contains(&"TIS-003"),
        "o conteúdo mudou, o hash também"
    );
    let xsd: Vec<_> = r.achados.iter().filter(|a| a.regra == "TIS-011").collect();
    assert_eq!(xsd.len(), 2, "{t}");
    assert!(xsd.iter().all(|a| a.severidade == Severidade::Erro));
    assert!(
        xsd.iter()
            .any(|a| a.campo.as_deref().is_some_and(|c| c.contains("codigo")))
    );
    // <codigo> está na linha 7 e <tipo> na linha 8 do XML de teste.
    let linhas: Vec<_> = xsd.iter().flat_map(|a| a.exemplos.clone()).collect();
    assert!(linhas.contains(&7) && linhas.contains(&8), "{linhas:?}");
}

#[test]
fn elemento_obrigatorio_ausente() {
    let s: String = xml("123456", "A", HASH_OK)
        .iter()
        .map(|b| *b as char)
        .collect();
    let r = conferir_xml(
        &latin1(&s.replace("<ans:tipo>A</ans:tipo>", "")),
        Some(&esquemas()),
    );
    assert!(regras(&r).contains(&"TIS-011"), "{}", r.texto());
}

#[test]
fn sem_xsd_avisa_e_ainda_confere_o_hash() {
    let r = conferir_xml(&xml("123456", "A", HASH_OK), None);
    assert_eq!(regras(&r), ["TIS-010"]);
    assert!(r.sem_erros());
}

#[test]
fn xml_mal_formado() {
    let r = conferir_xml(
        b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><a><b></a>",
        None,
    );
    assert_eq!(regras(&r), ["TIS-000"]);
    assert!(!r.sem_erros());
}

#[test]
fn raiz_que_nao_e_tiss() {
    let r = conferir_xml(b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><x/>", None);
    assert!(regras(&r).contains(&"TIS-001"));
}

#[test]
fn utf8_gera_advertencia_e_hash_continua_em_latin1() {
    // Mesmo conteúdo em UTF-8: a codificação é avisada, e o hash ainda bate porque é
    // calculado sobre os caracteres convertidos para ISO-8859-1, não sobre os bytes do arquivo.
    let r = conferir_xml(xml_utf8().as_bytes(), None);
    assert!(regras(&r).contains(&"TIS-004"), "{}", r.texto());
    assert!(!regras(&r).contains(&"TIS-003"), "{}", r.texto());
}

fn xml_utf8() -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<ans:mensagemTISS xmlns:ans=\"http://www.ans.gov.br/padroes/tiss/schemas\"><ans:cabecalho><ans:Padrao>04.03.00</ans:Padrao></ans:cabecalho><ans:corpo><ans:codigo>123456</ans:codigo><ans:tipo>A</ans:tipo><ans:descricao>Ação</ans:descricao></ans:corpo><ans:epilogo><ans:hash>{HASH_OK}</ans:hash></ans:epilogo></ans:mensagemTISS>"
    )
}

#[test]
fn caractere_fora_de_latin1() {
    let s = xml_utf8().replace("Ação", "Ação €");
    let r = conferir_xml(s.as_bytes(), None);
    assert!(regras(&r).contains(&"TIS-005"), "{}", r.texto());
}

#[test]
fn xsd_com_arquivo_faltando_e_recusado_com_orientacao() {
    let dir = std::env::temp_dir().join(format!("sa_tiss_prova_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let origem = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/esquemas/sintetico.xsd");
    std::fs::copy(origem, dir.join("sintetico.xsd")).unwrap(); // sem sintetico_tipos.xsd
    let e = Esquemas::carregar(&dir.join("sintetico.xsd"))
        .err()
        .expect("deve recusar");
    assert!(
        e.to_string().contains("mesma pasta") || e.to_string().contains("compilar"),
        "{e}"
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// Prova com o XSD OFICIAL da ANS, só quando `SA_TISS_XSD` aponta para o `tissV4_03_00.xsd`
/// (baixado do portal da ANS pelo usuário; não vai para o repositório).
#[test]
fn xsd_oficial_compila_se_informado() {
    let Some(p) = std::env::var_os("SA_TISS_XSD") else {
        eprintln!("SA_TISS_XSD não definido: prova com o XSD oficial não executada");
        return;
    };
    Esquemas::carregar(std::path::Path::new(&p)).expect("o XSD oficial da ANS deve compilar");
}

/// Os XSD oficiais da ANS vêm em ISO-8859-1 (com acento em comentários e anotações):
/// a compilação precisa aceitar isso.
#[test]
fn xsd_em_iso_8859_1_compila() {
    let dir = std::env::temp_dir().join(format!("sa_tiss_latin1_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/esquemas");
    for nome in ["sintetico.xsd", "sintetico_tipos.xsd"] {
        let t = std::fs::read_to_string(base.join(nome)).unwrap();
        let t = t.replacen("encoding=\"UTF-8\"", "encoding=\"ISO-8859-1\"", 1);
        let t = t.replacen("<xs:schema", "<!-- Ação e conteúdo -->\n<xs:schema", 1);
        let t = t.replacen("\n<!-- Ação", "<!-- Ação", 1);
        std::fs::write(dir.join(nome), latin1(&t)).unwrap();
    }
    let r = Esquemas::carregar(&dir.join("sintetico.xsd"));
    let _ = std::fs::remove_dir_all(&dir);
    r.expect("XSD em ISO-8859-1 deve compilar");
}
