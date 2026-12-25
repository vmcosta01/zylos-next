//! Quando o PR de uma melhoria do próprio zylos pode sair de rascunho (D.10, regra O5).

use serde::{Deserialize, Serialize};

/// Revisões limpas para sair de rascunho (O5).
pub const REVISOES_LIMPAS: usize = 3;
/// Famílias de modelo diferentes entre essas revisões (O5).
pub const FAMILIAS_MINIMAS: usize = 2;

/// Uma revisão de um PR da trilha (O5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revisao {
    /// Commit revisado.
    pub sha: String,
    /// Id do modelo (a família sai de [`crate::familia::familia_do_modelo`]).
    pub modelo: String,
    /// `true` = nenhum problema apontado.
    pub limpa: bool,
}

/// O5: pode sair de rascunho no commit `sha_atual`? Só contam revisões desse commit (código
/// mudou = zera). Precisa de pelo menos [`REVISOES_LIMPAS`] limpas, de pelo menos
/// [`FAMILIAS_MINIMAS`] famílias diferentes, e nenhuma revisão desse commit com problema.
/// O mesmo modelo revisando duas vezes conta uma vez só. `Err` diz o que falta.
pub fn pode_sair_de_rascunho(revisoes: &[Revisao], sha_atual: &str) -> Result<(), String> {
    let neste_commit: Vec<&Revisao> = revisoes.iter().filter(|r| r.sha == sha_atual).collect();
    if let Some(r) = neste_commit.iter().find(|r| !r.limpa) {
        return Err(format!(
            "a revisão de {} apontou problema neste commit",
            r.modelo
        ));
    }
    let mut modelos_limpos: Vec<&str> = neste_commit
        .iter()
        .filter(|r| r.limpa)
        .map(|r| r.modelo.as_str())
        .collect();
    modelos_limpos.sort();
    modelos_limpos.dedup();
    let mut familias: Vec<String> = modelos_limpos
        .iter()
        .map(|m| crate::familia::familia_do_modelo(m))
        .collect();
    familias.sort();
    familias.dedup();
    let faltam_revisoes = REVISOES_LIMPAS.saturating_sub(modelos_limpos.len());
    let faltam_familias = FAMILIAS_MINIMAS.saturating_sub(familias.len());
    if faltam_revisoes > 0 && faltam_familias > 0 {
        Err(format!(
            "faltam {} revisão(ões) limpa(s) e {} família(s) de modelo",
            faltam_revisoes, faltam_familias
        ))
    } else if faltam_revisoes > 0 {
        Err(format!("faltam {} revisão(ões) limpa(s)", faltam_revisoes))
    } else if faltam_familias > 0 {
        Err(format!("faltam {} família(s) de modelo", faltam_familias))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn revisao(sha: &str, modelo: &str, limpa: bool) -> Revisao {
        Revisao {
            sha: sha.to_string(),
            modelo: modelo.to_string(),
            limpa,
        }
    }

    #[test]
    fn tres_limpas_de_duas_familias_passam() -> Result<(), String> {
        let sha = "abc";
        let revisoes = vec![
            revisao(sha, "claude-opus-5-5", true),
            revisao(sha, "gpt-6-astra", true),
            revisao(sha, "z-ai/glm-5.3", true),
        ];
        pode_sair_de_rascunho(&revisoes, sha)
    }

    #[test]
    fn tres_limpas_de_uma_familia_falham() {
        let sha = "abc";
        let revisoes = vec![
            revisao(sha, "claude-opus-5-5", true),
            revisao(sha, "claude-sonnet-5-5", true),
            revisao(sha, "claude-fable-5.2", true),
        ];
        let r = pode_sair_de_rascunho(&revisoes, sha);
        assert!(r.is_err(), "deveria falhar com uma família só");
    }

    #[test]
    fn revisoes_de_outro_sha_nao_contam() {
        let revisoes = vec![
            revisao("outro", "modelo-a", true),
            revisao("outro", "modelo-b", true),
            revisao("outro", "modelo-c", true),
        ];
        let r = pode_sair_de_rascunho(&revisoes, "atual");
        assert!(r.is_err(), "revisões de outro sha não deveriam contar");
    }

    #[test]
    fn revisao_com_problema_falha() {
        let sha = "abc";
        let revisoes = vec![revisao(sha, "modelo-a", false)];
        let r = pode_sair_de_rascunho(&revisoes, sha);
        assert!(
            r.unwrap_err().contains("apontou problema neste commit"),
            "mensagem esperada com o motivo do problema"
        );
    }

    #[test]
    fn mesmo_modelo_tres_vezes_conta_um() {
        let sha = "abc";
        let revisoes = vec![
            revisao(sha, "modelo-a", true),
            revisao(sha, "modelo-a", true),
            revisao(sha, "modelo-a", true),
        ];
        let r = pode_sair_de_rascunho(&revisoes, sha);
        assert!(r.is_err(), "o mesmo modelo repetido conta uma vez só");
    }
}
