//! Estágio 2 sem modelo: o portão de reflexão (porte de `gate.rs` do `jcode-command-risk`, MIT).
//!
//! O estágio 1 ([`crate::avaliar`]) decide **se** um comando merece cuidado; este decide o que
//! fazer quando não há uma pessoa nem o revisor 32.2 no caminho (ex.: o servidor MCP ou o code
//! mode chamando a ferramenta direto). Em vez de um segundo modelo, recusa uma vez e devolve um
//! texto que obriga o próprio modelo a comparar o comando com o que a pessoa pediu. Repetir a
//! mesma chamada não destrava: é preciso uma `justificativa` que diga qual pedido isso atende.
//! O catastrófico nunca destrava.

use crate::{Avaliacao, RaioDeExplosao};

/// O que fazer com a chamada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateOutcome {
    /// Roda.
    Liberar,
    /// Recusa esta tentativa e pede ao modelo que se justifique.
    Refletir { texto: String },
    /// Recusa sempre. Nenhuma justificativa destrava.
    Negar { motivo: String },
}

/// Justificativa dada pelo modelo numa segunda tentativa.
#[derive(Debug, Clone, Default)]
pub struct Justification {
    /// Qual pedido da pessoa isto atende, nas palavras do modelo.
    pub texto: Option<String>,
}

impl Justification {
    pub fn de(texto: Option<&str>) -> Self {
        Justification {
            texto: texto.map(str::to_string),
        }
    }

    /// A justificativa diz alguma coisa, ou é só um "sim" para passar?
    ///
    /// A barra é baixa de propósito: o objetivo é forçar uma volta de reflexão, não corrigir
    /// redação. Vazio ou um "ok" não passam.
    pub fn substantiva(&self) -> bool {
        let Some(text) = self.texto.as_deref().map(str::trim) else {
            return false;
        };
        if text.chars().count() < MIN_JUSTIFICATION_LEN {
            return false;
        }
        const EMPTY_AFFIRMATIONS: &[&str] = &[
            "yes",
            "ok",
            "okay",
            "sure",
            "confirmed",
            "proceed",
            "do it",
            "continue",
            "y",
            "approved",
            "go ahead",
            "sim",
            "pode",
            "pode ir",
            "confirmado",
            "confirmo",
            "aprovado",
            "continuar",
            "prossiga",
            "faça",
            "manda ver",
        ];
        let lowered = text.to_lowercase();
        let stripped = lowered.trim_end_matches(['.', '!', '?']).trim();
        !EMPTY_AFFIRMATIONS.contains(&stripped)
    }
}

/// Mínimo de caracteres para uma justificativa contar.
const MIN_JUSTIFICATION_LEN: usize = 25;

/// Decide o que fazer com um comando avaliado.
pub fn gate(avaliacao: &Avaliacao, justificativa: &Justification) -> GateOutcome {
    match avaliacao.nivel {
        RaioDeExplosao::Seguro | RaioDeExplosao::Baixo => GateOutcome::Liberar,
        RaioDeExplosao::Catastrofico => GateOutcome::Negar {
            motivo: format!(
                "Este comando está bloqueado e não pode ser confirmado.\n\n{}\n\
                 Se a pessoa quer mesmo isso, ela tem de rodar por conta própria, fora do agente.",
                avaliacao.explicacao()
            ),
        },
        RaioDeExplosao::Confirmar => {
            if justificativa.substantiva() {
                GateOutcome::Liberar
            } else {
                GateOutcome::Refletir {
                    texto: texto_reflexao(avaliacao),
                }
            }
        }
    }
}

/// O texto devolvido ao modelo na primeira recusa. Pede para comparar com **o que a pessoa
/// pediu**, que é uma afirmação conferível, em vez de um apelo vago ao bom senso.
fn texto_reflexao(avaliacao: &Avaliacao) -> String {
    format!(
        "Este comando não rodou. Pode não ter volta:\n\n{}\n\
         Antes de seguir, confira com o pedido da pessoa:\n\
         - Qual pedido dela exige apagar ou sobrescrever isto?\n\
         - Ela citou este caminho, ou você deduziu?\n\
         - Se deduziu, um alvo menor basta?\n\
         - Se estiver errado, nada aqui volta.\n\n\
         Se é mesmo o que ela pediu, repita a mesma chamada com o campo `justificativa` dizendo \
         qual pedido isto atende. Na dúvida, pergunte à pessoa: custa uma mensagem, e errar custa \
         os dados dela.",
        avaliacao.explicacao()
    )
}

#[cfg(test)]
#[path = "gate_tests.rs"]
mod gate_tests;
