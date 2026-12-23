//! Pacote de diagnóstico para o suporte: um texto com versão, sistema, competências carregadas,
//! tamanhos dos bancos e as últimas linhas de arquivos de log, para o usuário copiar ou gravar e
//! enviar ao suporte.
//!
//! Privacidade por construção: o texto só tem contagens, tamanhos e nomes de arquivos do próprio
//! programa. Mesmo assim, tudo passa por [`limpar`] (CPF, CNS, número de AIH/APAC, caminho de
//! usuário, e-mail) e, antes de entregar, [`gerar`] confere que a limpeza não teria mais o que
//! tirar; se tiver, recusa em vez de entregar texto duvidoso.

use std::fmt::Write;
use std::path::Path;

const DIGITOS_SENSIVEIS: usize = 11; // CPF (11), CNPJ (14), CNS (15), AIH/APAC (13)
const LINHAS_DE_LOG: usize = 30;
const ARQUIVOS_DE_LOG: usize = 5;

/// O que o chamador sabe e a camada de pastas não alcança.
pub struct Entrada<'a> {
    pub versao: &'a str,
    pub so: &'a str,
    pub arquitetura: &'a str,
    /// Competências do SIGTAP carregadas (`AAAAMM`), em qualquer ordem.
    pub competencias: &'a [String],
    pub pasta_dados: &'a Path,
}

/// Troca por marcadores o que pode identificar pessoa ou máquina.
pub fn limpar(texto: &str) -> String {
    let c: Vec<char> = texto.chars().collect();
    let mut passo1 = String::with_capacity(texto.len());
    let mut i = 0;
    while i < c.len() {
        // Caminho do Windows (C:\ ou C:/), UNC (\\servidor) e do Linux/macOS (/home, /Users, ~/ ...).
        let ant = if i == 0 { ' ' } else { c[i - 1] };
        let inicio_de_palavra = i == 0 || ant.is_whitespace() || "\"'([=,;".contains(ant);
        let windows = c[i].is_ascii_alphabetic()
            && c.get(i + 1) == Some(&':')
            && matches!(c.get(i + 2), Some('\\' | '/'))
            && (i == 0 || !ant.is_alphanumeric());
        let unc = c[i] == '\\' && c.get(i + 1) == Some(&'\\') && inicio_de_palavra;
        let unix = inicio_de_palavra
            && (c[i] == '/'
                && c.get(i + 1)
                    .is_some_and(|x| x.is_alphanumeric() || *x == '.')
                || c[i] == '~' && c.get(i + 1) == Some(&'/'));
        if windows || unc || unix {
            let sep = if c[i] == '/' || c[i] == '~' {
                '/'
            } else {
                '\\'
            };
            loop {
                while i < c.len() && !c[i].is_whitespace() && !"\"')]>".contains(c[i]) {
                    i += 1;
                }
                // Nome com espaço (C:\Users\Maria Silva\...): continua se, em até 3
                // palavras, aparecer o mesmo separador de pasta.
                match continua_apos_espaco(&c, i, sep) {
                    Some(j) => i = j,
                    None => break,
                }
            }
            passo1.push_str("<caminho removido>");
            continue;
        }
        passo1.push(c[i]);
        i += 1;
    }
    sem_numeros_e_emails(&passo1)
}

/// Em `i` há um espaço dentro de um caminho? Devolve a posição onde a busca segue.
fn continua_apos_espaco(c: &[char], i: usize, sep: char) -> Option<usize> {
    if c.get(i) != Some(&' ') {
        return None;
    }
    let mut j = i;
    for _ in 0..3 {
        j += 1; // pula o espaço
        let ini = j;
        while j < c.len() && !c[j].is_whitespace() && !"\"')]>,;".contains(c[j]) {
            if c[j] == sep {
                return Some(j);
            }
            j += 1;
        }
        if j == ini || c.get(j) != Some(&' ') {
            return None;
        }
    }
    None
}

fn sem_numeros_e_emails(texto: &str) -> String {
    let c: Vec<char> = texto.chars().collect();
    let mut saida = String::with_capacity(texto.len());
    let mut i = 0;
    while i < c.len() {
        if c[i].is_ascii_digit() && (i == 0 || !c[i - 1].is_ascii_digit()) {
            // Grupo: dígitos com separadores . - / entre dígitos (CPF e CNPJ formatados).
            let (mut j, mut digitos, mut seps) = (i, 0usize, 0usize);
            while j < c.len() {
                if c[j].is_ascii_digit() {
                    digitos += 1;
                } else if matches!(c[j], '.' | '-' | '/')
                    && c.get(j + 1).is_some_and(char::is_ascii_digit)
                    && j > i
                    && c[j - 1].is_ascii_digit()
                {
                    seps += 1;
                } else {
                    break;
                }
                j += 1;
            }
            let corrida = c[i..j].iter().take_while(|x| x.is_ascii_digit()).count();
            if digitos >= DIGITOS_SENSIVEIS && (seps >= 2 || seps == 0) {
                saida.push_str("<número removido>");
                i = j;
                continue;
            }
            if corrida >= DIGITOS_SENSIVEIS {
                saida.push_str("<número removido>");
                i += corrida;
                continue;
            }
            // Corrida curta: copia e segue (separador fica para a volta seguinte).
            saida.extend(&c[i..i + corrida]);
            i += corrida;
            continue;
        }
        if c[i] == '@' {
            // E-mail: remove a palavra inteira ao redor do arroba.
            while saida
                .chars()
                .last()
                .is_some_and(|x| x.is_alphanumeric() || "._%+-".contains(x))
            {
                saida.pop();
            }
            i += 1;
            while i < c.len() && (c[i].is_alphanumeric() || "._-".contains(c[i])) {
                i += 1;
            }
            saida.push_str("<e-mail removido>");
            continue;
        }
        saida.push(c[i]);
        i += 1;
    }
    saida
}

fn tamanho(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.0)
}

/// Monta o texto de diagnóstico. Só lê: tamanhos e nomes de arquivos do programa e o fim de
/// arquivos `.log` da pasta de dados.
pub fn gerar(e: &Entrada<'_>) -> Result<String, String> {
    let mut s = String::new();
    let _ = writeln!(s, "Diagnóstico do SIGTAP Aberto (sem dado de paciente)");
    let _ = writeln!(s, "Versão: {}", e.versao);
    let _ = writeln!(s, "Sistema: {} {}", e.so, e.arquitetura);
    let mut comp: Vec<&String> = e.competencias.iter().collect();
    comp.sort();
    match (comp.first(), comp.last()) {
        (Some(a), Some(b)) => {
            let _ = writeln!(
                s,
                "SIGTAP carregado: {} competências, de {a} a {b}",
                comp.len()
            );
        }
        _ => {
            let _ = writeln!(s, "SIGTAP carregado: nenhuma competência");
        }
    }
    let _ = writeln!(s, "\nBancos (pasta de dados do programa):");
    let (mut bancos, mut outros, mut bytes_outros) = (Vec::new(), 0usize, 0u64);
    let mut logs = Vec::new();
    if let Ok(rd) = std::fs::read_dir(e.pasta_dados) {
        for x in rd.flatten() {
            let nome = x.file_name().to_string_lossy().into_owned();
            let Ok(m) = x.metadata() else { continue };
            if m.is_file() && nome.to_ascii_lowercase().ends_with(".db") {
                bancos.push((nome, m.len()));
            } else if m.is_file() && nome.to_ascii_lowercase().ends_with(".log") {
                logs.push(x.path());
            } else if m.is_file() {
                outros += 1;
                bytes_outros += m.len();
            }
        }
    }
    bancos.sort();
    if bancos.is_empty() {
        let _ = writeln!(s, "  nenhum banco encontrado");
    }
    for (n, b) in &bancos {
        let _ = writeln!(s, "  {n}: {}", tamanho(*b));
    }
    if outros > 0 {
        let _ = writeln!(
            s,
            "  outros arquivos soltos: {outros} ({})",
            tamanho(bytes_outros)
        );
    }
    logs.sort();
    let _ = writeln!(s, "\nÚltimas linhas dos logs:");
    if logs.is_empty() {
        let _ = writeln!(s, "  nenhum arquivo de log na pasta de dados");
    }
    for p in logs.iter().take(ARQUIVOS_DE_LOG) {
        let nome = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let _ = writeln!(s, "  --- {nome}");
        if let Ok(t) = std::fs::read_to_string(p) {
            let linhas: Vec<&str> = t.lines().collect();
            for l in &linhas[linhas.len().saturating_sub(LINHAS_DE_LOG)..] {
                let _ = writeln!(s, "  {l}");
            }
        }
    }
    let limpo = limpar(&s);
    // Confere: limpar de novo não pode achar mais nada (marcadores não casam com os detectores).
    if limpar(&limpo) != limpo {
        return Err("não foi possível garantir que o diagnóstico está sem dado pessoal; nada foi gerado. Envie ao suporte só a versão do programa e o que você viu na tela.".into());
    }
    Ok(limpo)
}

#[cfg(test)]
mod testes {
    use super::*;

    const SUJO: &str = "erro com 123.456.789-09 e 12345678909, CNS 700000000000005, AIH 3526000123456 \
        em C:\\Users\\Maria Silva\\Documentos\\x.db e /home/joao/sigtap/dados e \\\\srv\\pasta\\a.txt, \
        contato maria@hospital.org.br, CNPJ 12.345.678/0001-95, ~/dados";

    #[test]
    fn limpar_tira_cpf_cns_aih_caminho_e_email() {
        let l = limpar(SUJO);
        for proibido in [
            "123.456.789-09",
            "12345678909",
            "700000000000005",
            "3526000123456",
            "Maria",
            "Silva",
            "joao",
            "srv",
            "maria@",
            "12.345.678/0001-95",
            "~/dados",
        ] {
            assert!(!l.contains(proibido), "sobrou {proibido:?} em {l}");
        }
        assert_eq!(limpar(&l), l);
    }

    #[test]
    fn limpar_preserva_competencia_cnes_e_versao() {
        let t = "competência 202609, CNES 2078015, versão 0.3.5, 09/2026, 2026-12-23, 1.234,56";
        assert_eq!(limpar(t), t);
    }

    #[test]
    fn diagnostico_com_log_sintetico_sujo_nao_deixa_nada_sair() {
        let d = std::env::temp_dir().join(format!("sa_diag_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("sigtap.db"), vec![0u8; 2048]).unwrap();
        std::fs::write(d.join("app.log"), format!("ok\n{SUJO}\nfim\n")).unwrap();
        let comp = vec!["202610".to_string(), "202609".to_string()];
        let r = gerar(&Entrada {
            versao: "0.3.5",
            so: "windows",
            arquitetura: "x86_64",
            competencias: &comp,
            pasta_dados: &d,
        });
        let _ = std::fs::remove_file(d.join("sigtap.db"));
        let _ = std::fs::remove_file(d.join("app.log"));
        let _ = std::fs::remove_dir(&d);
        let t = r.unwrap();
        assert!(t.contains("2 competências, de 202609 a 202610"));
        assert!(t.contains("sigtap.db: 0.0 MB"));
        assert!(t.contains("fim"));
        for proibido in [
            "123.456.789-09",
            "12345678909",
            "700000000000005",
            "3526000123456",
            "Maria",
            "Silva",
            "joao",
            "maria@",
            "Users",
            "/home",
        ] {
            assert!(!t.contains(proibido), "sobrou {proibido:?}");
        }
        assert!(!t.contains(&d.display().to_string()));
    }
}
