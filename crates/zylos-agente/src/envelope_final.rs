//! F71 — envelope final do subagente: o pai lê o último objeto JSON com `content`/`ready` e só conclui quando `ready` é verdadeiro.

use serde_json::Value;

/// Instrução curta em português que entra no fim da tarefa da filha.
pub const INSTRUCAO: &str = "Termine com UM objeto JSON: {\"content\": \"a resposta inteira\", \"ready\": true}. Use \"ready\": true só se o trabalho pedido está feito; use false se for plano, parcial ou faltar algo.";

/// Falhas ao ler o envelope final.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Falta {
    /// Nenhum objeto JSON com `content` ou `ready` foi encontrado.
    #[error("envelope final não encontrado")]
    SemEnvelope,
    /// O objeto não tem `ready` booleano.
    #[error("envelope sem \"ready\" booleano")]
    SemReady,
    /// O objeto não tem `content` textual não vazio.
    #[error("envelope sem \"content\" textual não vazio")]
    SemConteudo,
    /// O envelope veio com `ready` falso.
    #[error("envelope ainda não pronto")]
    NaoPronto {
        /// Conteúdo parcial devolvido.
        content: String,
    },
}

/// Acrescenta a instrução ao fim da tarefa, sem duplicar se já estiver lá.
pub fn pedir(tarefa: &str) -> String {
    if tarefa.contains(INSTRUCAO) {
        return tarefa.to_string();
    }
    format!("{tarefa}\n\n{INSTRUCAO}")
}

/// O último objeto JSON de nível de topo com `content` ou `ready`.
fn ultimo_envelope(resposta: &str) -> Option<Value> {
    let mut achado = None;
    let mut fim = 0;
    for (pos, _) in resposta.match_indices('{') {
        if pos < fim {
            continue;
        }
        let mut leitor = serde_json::Deserializer::from_str(&resposta[pos..]).into_iter::<Value>();
        let Some(Ok(valor)) = leitor.next() else {
            continue;
        };
        fim = pos + leitor.byte_offset();
        if valor.get("content").is_some() || valor.get("ready").is_some() {
            achado = Some(valor);
        }
    }
    achado
}

/// O conteúdo do envelope, só quando o subagente diz que terminou.
pub fn ler(resposta: &str) -> Result<String, Falta> {
    let envelope = ultimo_envelope(resposta).ok_or(Falta::SemEnvelope)?;
    let ready = envelope["ready"].as_bool().ok_or(Falta::SemReady)?;
    let content = envelope["content"]
        .as_str()
        .filter(|c| !c.trim().is_empty())
        .ok_or(Falta::SemConteudo)?
        .to_string();
    if !ready {
        return Err(Falta::NaoPronto { content });
    }
    Ok(content)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pedir_acrescenta_instrucao() {
        let saida = pedir("faça a tarefa");
        assert_eq!(saida, format!("faça a tarefa\n\n{INSTRUCAO}"));
    }

    #[test]
    fn pedir_duas_vezes_nao_duplica() {
        let uma = pedir("faça a tarefa");
        let duas = pedir(&uma);
        assert_eq!(duas, uma);
    }

    #[test]
    fn ler_envelope_simples() {
        let resposta = r#"{"content": "feito", "ready": true}"#;
        assert_eq!(ler(resposta), Ok("feito".to_string()));
    }

    #[test]
    fn ler_envelope_em_cerca_json() {
        let resposta = "```json\n{\"content\": \"feito\", \"ready\": true}\n```";
        assert_eq!(ler(resposta), Ok("feito".to_string()));
    }

    #[test]
    fn ler_envelope_depois_de_prosa() {
        let resposta = "Aqui está o resultado:\n{\"content\": \"feito\", \"ready\": true}";
        assert_eq!(ler(resposta), Ok("feito".to_string()));
    }

    #[test]
    fn ler_usa_o_ultimo_envelope() {
        let resposta = r#"Exemplo: {"content": "rascunho", "ready": false}
Final: {"content": "feito", "ready": true}"#;
        assert_eq!(ler(resposta), Ok("feito".to_string()));
    }

    #[test]
    fn ler_ignora_objeto_alheio_sem_chaves() {
        let resposta = r#"{"foo": 1} {"content": "feito", "ready": true}"#;
        assert_eq!(ler(resposta), Ok("feito".to_string()));
    }

    #[test]
    fn ler_sem_envelope() {
        assert_eq!(ler("só prosa, nada de JSON"), Err(Falta::SemEnvelope));
    }

    #[test]
    fn ler_sem_ready() {
        let resposta = r#"{"content": "feito"}"#;
        assert_eq!(ler(resposta), Err(Falta::SemReady));
    }

    #[test]
    fn ler_ready_nao_booleano() {
        let resposta = r#"{"content": "feito", "ready": "sim"}"#;
        assert_eq!(ler(resposta), Err(Falta::SemReady));
    }

    #[test]
    fn ler_sem_conteudo() {
        let resposta = r#"{"ready": true}"#;
        assert_eq!(ler(resposta), Err(Falta::SemConteudo));
    }

    #[test]
    fn ler_conteudo_nao_texto() {
        let resposta = r#"{"content": 42, "ready": true}"#;
        assert_eq!(ler(resposta), Err(Falta::SemConteudo));
    }

    #[test]
    fn ler_conteudo_vazio() {
        let resposta = r#"{"content": "", "ready": true}"#;
        assert_eq!(ler(resposta), Err(Falta::SemConteudo));
    }

    #[test]
    fn ler_nao_pronto() {
        let resposta = r#"{"content": "plano parcial", "ready": false}"#;
        assert_eq!(
            ler(resposta),
            Err(Falta::NaoPronto {
                content: "plano parcial".to_string()
            })
        );
    }

    #[test]
    fn ler_conteudo_completo_com_quebras_e_chaves() {
        let resposta = r#"{"content": "linha 1\nlinha 2 \"aspas\" {chave}", "ready": true}"#;
        assert_eq!(
            ler(resposta),
            Ok("linha 1\nlinha 2 \"aspas\" {chave}".to_string())
        );
    }

    #[test]
    fn ler_ignora_campos_extras() {
        let resposta = r#"{"content": "feito", "ready": true, "extra": 1}"#;
        assert_eq!(ler(resposta), Ok("feito".to_string()));
    }

    #[test]
    fn ler_envelope_aninhado_e_ignorado() {
        let resposta = r#"{"outer": {"content": "interno", "ready": true}} {"content": "feito", "ready": true}"#;
        assert_eq!(ler(resposta), Ok("feito".to_string()));
    }
}
