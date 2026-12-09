//! Investigador de CI vermelho da fila de PRs no gateway, apoiado no classificador
//! de logs do F34.5 (`crate::ci_repair`). Sem modelo e sem custo. Sem log, delega
//! ao investigador básico da fila.

use zylos_prs::ciclo::{Investigador, InvestigadorBasico};
use zylos_prs::Pr;

use crate::ci_repair::{classificar, JobVermelho, TipoFalha};

/// Investigador que classifica o log do check vermelho (código ou instabilidade)
/// e diz onde está o erro e o que fazer.
pub struct InvestigadorCi;

#[async_trait::async_trait]
impl Investigador for InvestigadorCi {
    async fn investigar(
        &self,
        pr: &Pr,
        check: &str,
        motivo: &str,
        log: Option<&str>,
    ) -> (String, f64) {
        let log = match log {
            Some(l) if !l.trim().is_empty() => l,
            _ => return InvestigadorBasico.investigar(pr, check, motivo, log).await,
        };
        let diag = classificar(&JobVermelho {
            run_id: 0,
            job: check.into(),
            commit: pr.sha.clone(),
            log: log.into(),
            conclusao: "failure".into(),
        });
        let tipo = match diag.tipo {
            TipoFalha::Codigo => "código",
            TipoFalha::Confiabilidade => "instabilidade",
            TipoFalha::Desconhecida => "não reconhecido",
        };
        let mut texto = format!(
            "O check **{check}** falhou ({motivo}).\nTipo: {tipo}\nMotivo: {}\n",
            diag.motivo
        );
        if let Some(arquivo) = &diag.arquivo {
            match diag.linha {
                Some(linha) => texto.push_str(&format!("Onde: `{arquivo}:{linha}`\n")),
                None => texto.push_str(&format!("Onde: `{arquivo}`\n")),
            }
        }
        texto.push_str(&format!("O que fazer: {}", diag.sugestao));
        // O log já chega mascarado da forja; mascara de novo porque o comentário é público.
        let trecho = zylos_prs::seguranca::mascarar(diag.trecho.trim(), &[]);
        if !trecho.is_empty() {
            texto.push_str(&format!(
                "\n```\n{}\n```",
                zylos_prs::seguranca::cortar_fim(&trecho, 1200)
            ));
        }
        (texto, 0.0)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pr() -> Pr {
        Pr {
            numero: 1,
            titulo: "teste".into(),
            ramo: "ramo".into(),
            base: "master".into(),
            sha: "abc".into(),
            autor: "alguem".into(),
            rascunho: false,
            de_fork: false,
            criado_em: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[tokio::test]
    async fn prs_investigador_erro_de_codigo() {
        let log = "error[E0308]: mismatched types\n  --> src/x.rs:10:5";
        let (texto, custo) = InvestigadorCi
            .investigar(&pr(), "build", "vermelho", Some(log))
            .await;
        assert!(texto.contains("Tipo: código"), "{texto}");
        assert!(texto.contains("`src/x.rs:10`"), "{texto}");
        assert_eq!(custo, 0.0);
    }

    #[tokio::test]
    async fn prs_investigador_instabilidade() {
        let log = "compilando\nerror: No space left on device (os error 28)";
        let (texto, custo) = InvestigadorCi
            .investigar(&pr(), "test", "vermelho", Some(log))
            .await;
        assert!(texto.contains("Tipo: instabilidade"), "{texto}");
        assert!(!texto.contains("Onde:"), "{texto}");
        assert_eq!(custo, 0.0);
    }

    #[tokio::test]
    async fn prs_investigador_mascara_chave_no_trecho() {
        // Montada em tempo de execução para não ter cara de chave no código.
        let chave = format!("gh{}_{}", "p", "a1".repeat(18));
        let log = format!("error[E0308]: mismatched types\n  --> src/x.rs:10:5\nchave {chave}");
        let (texto, _) = InvestigadorCi
            .investigar(&pr(), "build", "vermelho", Some(&log))
            .await;
        assert!(
            texto.contains("chave "),
            "a linha precisa estar no trecho: {texto}"
        );
        assert!(!texto.contains(&chave), "{texto}");
    }

    #[tokio::test]
    async fn prs_investigador_sem_log_usa_o_basico() {
        for log in [None, Some("  \n")] {
            let (texto, custo) = InvestigadorCi
                .investigar(&pr(), "build", "vermelho", log)
                .await;
            let esperado = InvestigadorBasico
                .investigar(&pr(), "build", "vermelho", log)
                .await;
            assert_eq!((texto, custo), esperado);
        }
    }
}
