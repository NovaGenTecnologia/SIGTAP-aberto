//! Estado da janela (maximizada, tamanho e posição), guardado ao lado do programa em `dados/janela.json`.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Estado {
    pub x: i32,
    pub y: i32,
    pub largura: u32,
    pub altura: u32,
    pub maximizada: bool,
}

const NOME: &str = "janela.json";
const MIN_LARGURA: u32 = 1024;
const MIN_ALTURA: u32 = 640;

pub fn ler(dados: &Path) -> Option<Estado> {
    let texto = std::fs::read_to_string(dados.join(NOME)).ok()?;
    serde_json::from_str(&texto).ok()
}

pub fn gravar(dados: &Path, estado: &Estado) {
    if let Ok(texto) = serde_json::to_string(estado) {
        let _ = std::fs::create_dir_all(dados);
        let _ = std::fs::write(dados.join(NOME), texto);
    }
}

/// Junta o que a janela mostra agora com o último tamanho normal: maximizada, o tamanho e a posição
/// de antes são mantidos para o "restaurar".
pub fn combinar(anterior: Option<Estado>, atual: Estado) -> Estado {
    match anterior {
        Some(a) if atual.maximizada => Estado {
            maximizada: true,
            ..a
        },
        // Primeira vez já maximizada: sem tamanho normal conhecido, o "restaurar" volta ao padrão.
        None if atual.maximizada => Estado {
            x: 100,
            y: 100,
            largura: 1360,
            altura: 860,
            maximizada: true,
        },
        _ => atual,
    }
}

/// Retângulo (x, y, largura, altura) de um monitor.
pub type Area = (i32, i32, u32, u32);

/// O estado só vale se o tamanho é razoável e a janela cai em algum monitor ligado.
/// Se o monitor mudou, o chamador abre no padrão (centralizada).
pub fn cabe_na_tela(e: &Estado, monitores: &[Area]) -> bool {
    if e.largura < MIN_LARGURA || e.altura < MIN_ALTURA {
        return false;
    }
    // Parte da barra de título precisa ficar visível: ponto 100 px à direita e 20 px abaixo do canto.
    let (px, py) = (e.x as i64 + 100, e.y as i64 + 20);
    monitores.iter().any(|&(mx, my, mw, mh)| {
        px >= mx as i64
            && px < mx as i64 + mw as i64
            && py >= my as i64
            && py < my as i64 + mh as i64
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn e(x: i32, y: i32, maximizada: bool) -> Estado {
        Estado {
            x,
            y,
            largura: 1360,
            altura: 860,
            maximizada,
        }
    }

    #[test]
    fn grava_e_le() {
        let d = std::env::temp_dir().join(format!("_prova_janela_{}", std::process::id()));
        assert_eq!(ler(&d), None);
        gravar(&d, &e(10, 20, true));
        assert_eq!(ler(&d), Some(e(10, 20, true)));
        std::fs::write(d.join(NOME), "lixo").unwrap();
        assert_eq!(ler(&d), None);
        let _ = std::fs::remove_file(d.join(NOME));
        let _ = std::fs::remove_dir(&d);
    }

    #[test]
    fn maximizada_mantem_tamanho_normal_anterior() {
        let normal = e(50, 60, false);
        let r = combinar(
            Some(normal),
            Estado {
                x: 0,
                y: 0,
                largura: 1920,
                altura: 1080,
                maximizada: true,
            },
        );
        assert_eq!(r, e(50, 60, true));
        let sem_anterior = Estado {
            x: 0,
            y: 0,
            largura: 1920,
            altura: 1080,
            maximizada: true,
        };
        assert_eq!(combinar(None, sem_anterior), e(100, 100, true));
        assert_eq!(combinar(Some(normal), e(5, 5, false)), e(5, 5, false));
    }

    #[test]
    fn rejeita_fora_da_tela_ou_pequena() {
        let tela = [(0, 0, 1920, 1080)];
        assert!(cabe_na_tela(&e(100, 100, false), &tela));
        assert!(!cabe_na_tela(&e(3000, 100, false), &tela));
        assert!(!cabe_na_tela(&e(100, 2000, false), &tela));
        assert!(!cabe_na_tela(
            &Estado {
                largura: 200,
                ..e(0, 0, false)
            },
            &tela
        ));
        // segundo monitor à esquerda, que foi desligado
        assert!(!cabe_na_tela(&e(-1500, 0, false), &tela));
        assert!(cabe_na_tela(
            &e(-1500, 0, false),
            &[(-1920, 0, 1920, 1080), (0, 0, 1920, 1080)]
        ));
    }
}
