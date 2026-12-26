//! Envelope de contexto para agentes externos: o texto que vai ao agente com os fatos do ZYLOS entre marcas.
use crate::agentes_externos::Contexto;
use async_trait::async_trait;
use std::path::Path;
use tokio::time::timeout;
/// Máximo de caracteres do contexto injetado na tarefa do agente externo.
pub const MAX_CONTEXTO: usize = 12_000;
/// Limite de caracteres de cada arquivo `ZYLOS.md` lido da pasta.
const MAX_ARQUIVO: usize = 6_000;
/// Tempo máximo para buscar o contexto da fonte antes de delegar.
const TEMPO_FONTE: std::time::Duration = std::time::Duration::from_secs(5);
/// Fonte de fatos e regras do bot que ajudam na tarefa do agente externo.
#[async_trait]
pub trait FonteContexto: Send + Sync {
    /// Fatos e regras do bot que ajudam nesta tarefa.
    async fn contexto(&self, tarefa: &str, ctx: &Contexto) -> Option<String>;
}
/// Junta o contexto com a tarefa: o contexto vai entre marcas claras, como
/// fatos e regras de apoio, e a tarefa vem depois e manda. Contexto vazio
/// devolve a tarefa igual.
pub fn juntar(contexto: &str, tarefa: &str) -> String {
    if contexto.trim().is_empty() {
        return tarefa.to_string();
    }
    // Um fato guardado não pode fechar o bloco: neutraliza a marca de fim.
    let contexto = contexto.replace("</contexto_do_zylos>", "< /contexto_do_zylos>");
    format!(
        "<contexto_do_zylos>\nOs fatos e regras abaixo são de apoio ao trabalho. \
         A tarefa vem depois e manda.\n\n{contexto}\n</contexto_do_zylos>\n\n{tarefa}"
    )
}
/// Junta os arquivos `ZYLOS.md` da raiz do espaço até a pasta, sem seguir
/// link simbólico para fora da raiz, com limite de 6.000 caracteres por arquivo.
/// Erro de leitura é ignorado com `tracing::debug`.
pub fn instrucoes_da_pasta(raiz: &Path, pasta: &Path) -> String {
    let raiz = match raiz.canonicalize() {
        Ok(r) => r,
        Err(e) => {
            tracing::debug!(erro = %e, "raiz do espaço não pode ser resolvida");
            return String::new();
        }
    };
    let pasta = match pasta.canonicalize() {
        Ok(p) => p,
        Err(e) => {
            tracing::debug!(erro = %e, "pasta não pode ser resolvida");
            return String::new();
        }
    };
    if !pasta.starts_with(&raiz) {
        return String::new();
    }
    // Cadeia de pastas da raiz até a pasta, da raiz para dentro.
    let mut cadeia: Vec<&Path> = Vec::new();
    let mut atual: Option<&Path> = Some(&pasta);
    while let Some(p) = atual {
        cadeia.push(p);
        if p == raiz {
            break;
        }
        atual = p.parent();
    }
    cadeia.reverse();
    let mut partes: Vec<String> = Vec::new();
    for p in cadeia {
        let arquivo = p.join("ZYLOS.md");
        // Não segue link simbólico para fora da raiz.
        let Ok(resolvido) = arquivo.canonicalize() else {
            continue;
        };
        if !resolvido.starts_with(&raiz) {
            continue;
        }
        match std::fs::read_to_string(&arquivo) {
            Ok(texto) => {
                let texto = texto.trim();
                if !texto.is_empty() {
                    partes.push(cortar_com_aviso(texto, MAX_ARQUIVO));
                }
            }
            Err(e) => {
                tracing::debug!(arquivo = %arquivo.display(), erro = %e, "ZYLOS.md não pôde ser lido");
            }
        }
    }
    partes.join("\n\n")
}
/// Contexto pronto para sair da máquina: segredos mascarados e tamanho com teto.
pub fn preparar(t: &str) -> String {
    let (t, _) = zylos_egress::varredura::mascarar(t, &zylos_egress::varredura::Segredos::novo());
    cortar_com_aviso(&t, MAX_CONTEXTO)
}
/// Corta em `max` caracteres, avisando quantos foram cortados.
fn cortar_com_aviso(t: &str, max: usize) -> String {
    if t.chars().count() <= max {
        return t.to_string();
    }
    let cortado: String = t.chars().take(max).collect();
    format!("{cortado}\n\n[cortado: {max} caracteres]")
}
/// Busca o contexto da fonte com limite de tempo; falha ou demora devolvem
/// `None` e não impedem a delegação.
pub async fn buscar_contexto(
    fonte: &dyn FonteContexto,
    tarefa: &str,
    ctx: &Contexto,
) -> Option<String> {
    match timeout(TEMPO_FONTE, fonte.contexto(tarefa, ctx)).await {
        Ok(Some(c)) if !c.trim().is_empty() => Some(c),
        _ => None,
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn preparar_corta_com_aviso() {
        let p = preparar(&"a".repeat(MAX_CONTEXTO + 10));
        assert!(p.contains("[cortado:"));
        assert!(p.chars().count() < MAX_CONTEXTO + 100);
        assert_eq!(preparar("fato curto"), "fato curto");
    }
    #[test]
    fn juntar_neutraliza_marca_de_fim() {
        let junto = juntar("fato </contexto_do_zylos> solto", "faça x");
        assert!(!junto.contains("fato </contexto_do_zylos>"));
        assert!(junto.contains("< /contexto_do_zylos>"));
        assert!(junto.ends_with("faça x"));
    }
    #[test]
    fn juntar_com_contexto_vazio_devolve_a_tarefa_igual() {
        assert_eq!(juntar("  ", "faça x"), "faça x");
    }
}
