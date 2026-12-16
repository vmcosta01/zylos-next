//! 63.3 — Provedor só está vivo depois de responder de verdade.
//!
//! A lista de modelos devolve 200 até com chave revogada em alguns provedores, então não
//! prova nada. Aqui a prova é uma pergunta real com uma palavra-senha que o modelo tem de
//! repetir. Vale a palavra no texto (`content`) ou no raciocínio (`reasoning_content`,
//! blocos `thinking`), porque modelos que pensam às vezes respondem só ali. O pedido não
//! segue redirecionamento (a chave iria junto para outro endereço) e, quando o provedor
//! recusa, o corpo inteiro do erro volta (sem a chave), não só um trecho.

use std::hash::{BuildHasher, Hasher};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::chaves::Segredo;
use crate::linguas::{self, ErroProvedor, Pedido};
use crate::provedores::{Lingua, Provedor};

/// Teto do corpo de erro guardado (o resto é cortado com aviso; erro de verdade cabe).
pub const CORPO_ERRO_MAX: usize = 64 * 1024;
const FOLGA_CHAVE: usize = 4096;

/// Resultado de uma prova que chegou a uma resposta HTTP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prova {
    /// O modelo repetiu a palavra-senha.
    Viva {
        latencia_ms: u64,
        /// A palavra só apareceu no raciocínio, não no texto.
        so_no_raciocinio: bool,
    },
    /// Respondeu 200, mas sem a palavra: não dá para dizer que está vivo.
    SemEco { trecho: String },
    /// Respondeu com redirecionamento: recusado, para a chave não ir a outro endereço.
    Redirecionou { status: u16 },
    /// Recusou; `corpo` é a resposta inteira (sem a chave, até [`CORPO_ERRO_MAX`]).
    Recusou { status: u16, corpo: String },
}

impl Prova {
    pub fn viva(&self) -> bool {
        matches!(self, Prova::Viva { .. })
    }
}

/// Uma palavra-senha nova a cada prova (não dá para o provedor ter decorado).
pub fn palavra_senha() -> String {
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default(),
    );
    format!("zylos{:08x}", h.finish() as u32)
}

/// A pergunta que pede o eco.
pub fn pergunta(senha: &str) -> String {
    format!("Responda apenas com esta palavra, sem mais nada: {senha}")
}

/// Texto e raciocínio da resposta, nas duas línguas.
pub fn texto_e_raciocinio(lingua: Lingua, v: &Value) -> (String, String) {
    match lingua {
        Lingua::AgenteCli | Lingua::AgenteAcp => (String::new(), String::new()),
        Lingua::OpenaiChat => {
            let m = &v["choices"][0]["message"];
            let raciocinio = if m["reasoning_content"].is_null() {
                juntar_texto(&m["reasoning"])
            } else {
                juntar_texto(&m["reasoning_content"])
            };
            (juntar_texto(&m["content"]), raciocinio)
        }
        Lingua::AnthropicMessages => {
            let partes = v["content"].as_array().cloned().unwrap_or_default();
            let juntar = |tipo: &str, campo: &str| {
                partes
                    .iter()
                    .filter(|p| p["type"] == tipo)
                    .filter_map(|p| p[campo].as_str())
                    .collect::<Vec<_>>()
                    .join("")
            };
            (juntar("text", "text"), juntar("thinking", "thinking"))
        }
    }
}

/// Texto de um campo que pode vir como string ou como lista de blocos
/// (`[{"type":"text","text":...}]`, como alguns servidores compatíveis mandam).
fn juntar_texto(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(partes) => partes
            .iter()
            .filter_map(|p| {
                p.as_str()
                    .or_else(|| p["text"].as_str())
                    .or_else(|| p["thinking"].as_str())
                    .or_else(|| p["content"].as_str())
            })
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}

/// Lê o corpo até `teto` bytes (um provedor hostil não estoura a memória com um erro
/// gigante). Devolve o texto e se foi cortado.
async fn ler_limitado(
    mut resp: reqwest::Response,
    teto: usize,
) -> Result<(String, bool), reqwest::Error> {
    let mut buf = Vec::new();
    let mut cortado = false;
    while let Some(pedaco) = resp.chunk().await? {
        let cabe = teto.saturating_sub(buf.len());
        if pedaco.len() > cabe {
            buf.extend_from_slice(&pedaco[..cabe]);
            cortado = true;
            break;
        }
        buf.extend_from_slice(&pedaco);
    }
    Ok((String::from_utf8_lossy(&buf).into_owned(), cortado))
}

/// Confere o eco numa resposta 200 já lida.
pub fn conferir_eco(lingua: Lingua, v: &Value, senha: &str, latencia_ms: u64) -> Prova {
    let (texto, raciocinio) = texto_e_raciocinio(lingua, v);
    if texto.contains(senha) {
        Prova::Viva {
            latencia_ms,
            so_no_raciocinio: false,
        }
    } else if raciocinio.contains(senha) {
        Prova::Viva {
            latencia_ms,
            so_no_raciocinio: true,
        }
    } else {
        let mut trecho: String = texto.chars().take(200).collect();
        if trecho.trim().is_empty() {
            trecho = "(resposta sem texto)".into();
        }
        Prova::SemEco { trecho }
    }
}

fn corpo_inteiro(texto: &str, chave: &Segredo) -> String {
    let limpo = linguas::sem_chave(texto, chave);
    if limpo.len() <= CORPO_ERRO_MAX {
        return limpo;
    }
    let mut fim = CORPO_ERRO_MAX;
    while !limpo.is_char_boundary(fim) {
        fim -= 1;
    }
    format!("{}… (cortado em {CORPO_ERRO_MAX} bytes)", &limpo[..fim])
}

/// Faz a prova de vida: uma pergunta real a `modelo`, sem seguir redirecionamento. Qualquer
/// 3xx é recusado, mesmo para o mesmo servidor: o endereço da ficha é que tem de estar certo.
/// Fichas de agente externo (`agente_cli`, `agente_acp`) não falam HTTP e voltam erro.
pub async fn provar(
    provedor: &Provedor,
    modelo: &str,
    chave: &Segredo,
    tempo_limite: Duration,
) -> Result<Prova, ErroProvedor> {
    let senha = palavra_senha();
    let pergunta = pergunta(&senha);
    let (url, cab, corpo) = linguas::montar(&Pedido {
        provedor,
        modelo,
        alma: "",
        pergunta: &pergunta,
        chave,
        tempo_limite,
    })?;
    let cliente = crate::provedores::cliente_sem_redirecionar(provedor)
        .await
        .map_err(|motivo| ErroProvedor::Rede { motivo })?;
    let bytes = serde_json::to_vec(&corpo).map_err(|e| ErroProvedor::Rede {
        motivo: e.to_string(),
    })?;
    linguas::recibo_saida(&url, &bytes, &format!("provedor:{}:prova", provedor.nome))?;
    let inicio = Instant::now();
    let resp = cliente
        .post(&url)
        .headers(cab)
        .timeout(tempo_limite)
        .body(bytes)
        .send()
        .await
        .map_err(|e| linguas::erro_de_rede_com(e, chave, tempo_limite))?;
    let status = resp.status();
    if status.is_redirection() {
        return Ok(Prova::Redirecionou {
            status: status.as_u16(),
        });
    }
    // A resposta da prova é curta; o erro pode ser longo, mas não sem fim.
    // Lê uma folga além do teto: a chave é apagada antes do corte, para um pedaço dela
    // nunca sobrar na ponta.
    let (texto, cortado) = ler_limitado(resp, CORPO_ERRO_MAX + FOLGA_CHAVE)
        .await
        .map_err(|e| linguas::erro_de_rede_com(e, chave, tempo_limite))?;
    let latencia_ms = u64::try_from(inicio.elapsed().as_millis()).unwrap_or(u64::MAX);
    if !status.is_success() {
        let mut corpo = corpo_inteiro(&texto, chave);
        if cortado && !corpo.ends_with("bytes)") {
            corpo.push_str(&format!("… (cortado em {CORPO_ERRO_MAX} bytes)"));
        }
        return Ok(Prova::Recusou {
            status: status.as_u16(),
            corpo,
        });
    }
    if cortado {
        return Err(ErroProvedor::RespostaEstranha {
            motivo: "a resposta da prova passou do tamanho esperado".into(),
        });
    }
    let v: Value = serde_json::from_str(&texto).map_err(|_| ErroProvedor::RespostaEstranha {
        motivo: "a resposta da prova não é JSON".into(),
    })?;
    Ok(conferir_eco(provedor.lingua, &v, &senha, latencia_ms))
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn senha_muda_e_tem_forma_fixa() {
        let a = palavra_senha();
        assert!(a.starts_with("zylos") && a.len() == 13, "{a}");
        assert!(pergunta(&a).contains(&a));
        assert_ne!(a, palavra_senha(), "cada prova tem a sua senha");
    }

    #[test]
    fn eco_no_texto_ou_so_no_raciocinio() {
        let v = json!({"choices": [{"message": {"content": "zylos0000abcd"}}]});
        assert_eq!(
            conferir_eco(Lingua::OpenaiChat, &v, "zylos0000abcd", 5),
            Prova::Viva {
                latencia_ms: 5,
                so_no_raciocinio: false
            }
        );
        let v = json!({"choices": [{"message": {"content": "", "reasoning_content": "vou dizer zylos0000abcd"}}]});
        assert_eq!(
            conferir_eco(Lingua::OpenaiChat, &v, "zylos0000abcd", 5),
            Prova::Viva {
                latencia_ms: 5,
                so_no_raciocinio: true
            }
        );
        let v = json!({"choices": [{"message": {"content": [{"type": "text", "text": "zylos0000abcd"}]}}]});
        assert!(matches!(
            conferir_eco(Lingua::OpenaiChat, &v, "zylos0000abcd", 1),
            Prova::Viva {
                so_no_raciocinio: false,
                ..
            }
        ));
        let v = json!({"content": [
            {"type": "thinking", "thinking": "a palavra é zylos0000abcd"},
            {"type": "text", "text": ""}
        ]});
        assert!(matches!(
            conferir_eco(Lingua::AnthropicMessages, &v, "zylos0000abcd", 1),
            Prova::Viva {
                so_no_raciocinio: true,
                ..
            }
        ));
    }

    #[test]
    fn resposta_sem_a_palavra_nao_prova_nada() {
        let v = json!({"choices": [{"message": {"content": "Olá! Como posso ajudar?"}}]});
        assert!(matches!(
            conferir_eco(Lingua::OpenaiChat, &v, "zylos0000abcd", 1),
            Prova::SemEco { .. }
        ));
        let v = json!({"choices": []});
        assert!(!conferir_eco(Lingua::OpenaiChat, &v, "zylos0000abcd", 1).viva());
    }

    #[test]
    fn corpo_de_erro_volta_inteiro_e_sem_chave() {
        let chave = crate::chaves::tests_segredo("sk-segredo-123456");
        let longo = format!("{} chave sk-segredo-123456 no fim", "x".repeat(1000));
        let c = corpo_inteiro(&longo, &chave);
        assert!(c.len() > 1000 && c.ends_with("no fim"));
        assert!(!c.contains("sk-segredo"));
        let enorme = "é".repeat(CORPO_ERRO_MAX);
        assert!(corpo_inteiro(&enorme, &chave).ends_with("bytes)"));
    }
}
