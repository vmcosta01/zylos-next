//! Prova de uma persona nova: começa em prova e sai com 3 aprovações.

use std::path::Path;

use serde::Serialize;

/// Quantas aprovações tiram a persona da prova.
pub const APROVACOES: u32 = 3;

const ARQUIVO: &str = "prova.json";

/// Marca o começo da prova do bot. Falha só avisa: a instalação já deu certo.
pub fn comecar(pasta_bots: &Path, bot: &str) {
    let pasta = pasta_bots.join(bot);
    if let Err(e) = std::fs::create_dir_all(&pasta) {
        tracing::warn!(bot, erro = %e, "não criou a pasta do bot para a prova");
        return;
    }
    let conteudo = serde_json::json!({"desde": chrono::Utc::now().to_rfc3339()});
    if let Err(e) = std::fs::write(pasta.join(ARQUIVO), conteudo.to_string()) {
        tracing::warn!(bot, erro = %e, "não gravou a prova do bot");
    }
}

/// Quando a prova começou. `None` se o bot não tem marca (instalado antes, ou não é persona).
pub fn desde(pasta_bots: &Path, bot: &str) -> Option<String> {
    let texto = std::fs::read_to_string(pasta_bots.join(bot).join(ARQUIVO)).ok()?;
    let valor: serde_json::Value = serde_json::from_str(&texto).ok()?;
    let desde = valor.get("desde")?.as_str()?.to_string();
    // Só aceita data válida no formato gravado por `comecar`.
    chrono::DateTime::parse_from_rfc3339(&desde).ok()?;
    Some(desde)
}

/// Estado da prova de uma persona: quantas aprovações já tem e quantas faltam.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Prova {
    pub aprovacoes: u32,
    pub faltam: u32,
}

/// A prova com `aprovacoes` aprovações, ou `None` quando já chegou a 3.
pub fn prova(aprovacoes: u32) -> Option<Prova> {
    if aprovacoes >= APROVACOES {
        return None;
    }
    Some(Prova {
        aprovacoes,
        faltam: APROVACOES - aprovacoes,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn comecar_e_desde_guardam_a_data() {
        let pasta = std::env::temp_dir().join(format!("zylos-prova-{}", uuid::Uuid::new_v4()));
        comecar(&pasta, "vigia");
        assert!(desde(&pasta, "vigia").is_some());
        assert_eq!(desde(&pasta, "outro"), None);
        let _ = std::fs::remove_dir_all(&pasta);
    }

    #[test]
    fn desde_sem_arquivo_ou_data_ruim_e_none() {
        let pasta = std::env::temp_dir().join(format!("zylos-prova-{}", uuid::Uuid::new_v4()));
        assert_eq!(desde(&pasta, "vigia"), None);
        let dir = pasta.join("vigia");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(ARQUIVO), r#"{"desde": "ontem"}"#).unwrap();
        assert_eq!(desde(&pasta, "vigia"), None);
        let _ = std::fs::remove_dir_all(&pasta);
    }

    #[test]
    fn prova_conta_aprovacoes_e_faltam() {
        assert_eq!(
            prova(0),
            Some(Prova {
                aprovacoes: 0,
                faltam: 3
            })
        );
        assert_eq!(
            prova(2),
            Some(Prova {
                aprovacoes: 2,
                faltam: 1
            })
        );
        assert_eq!(prova(3), None);
        assert_eq!(prova(9), None);
    }
}
