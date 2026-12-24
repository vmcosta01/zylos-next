use crate::leitura::Tempos;
use crate::medicao::{contexto_de_agente, enviar_corpo, Alvo};
use serde::{Deserialize, Serialize};
use std::fs;

/// Mensagem de uma conversa com o modelo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mensagem {
    /// Papel da mensagem: "system", "user" ou "assistant".
    pub papel: String,
    /// Conteúdo da mensagem.
    pub conteudo: String,
    /// Raciocínio da resposta, quando houver.
    pub raciocinio: Option<String>,
}

impl Mensagem {
    /// Cria uma mensagem de sistema.
    pub fn sistema(t: &str) -> Self {
        Self {
            papel: "system".to_string(),
            conteudo: t.to_string(),
            raciocinio: None,
        }
    }

    /// Cria uma mensagem de usuário.
    pub fn usuario(t: &str) -> Self {
        Self {
            papel: "user".to_string(),
            conteudo: t.to_string(),
            raciocinio: None,
        }
    }

    /// Cria uma mensagem de assistente, com raciocínio opcional.
    pub fn assistente(conteudo: &str, raciocinio: Option<String>) -> Self {
        Self {
            papel: "assistant".to_string(),
            conteudo: conteudo.to_string(),
            raciocinio,
        }
    }
}

/// Monta o corpo JSON de uma conversa no formato do chat.
pub fn corpo_conversa(
    alvo: &Alvo,
    mensagens: &[Mensagem],
    max_tokens: u32,
    slot: Option<u32>,
) -> serde_json::Value {
    let mut mensagens_json: Vec<serde_json::Value> = Vec::with_capacity(mensagens.len());
    for mensagem in mensagens {
        let mut objeto = serde_json::json!({
         "role": mensagem.papel,
         "content": mensagem.conteudo,
        });
        if let Some(raciocinio) = &mensagem.raciocinio {
            if !raciocinio.is_empty() {
                objeto["reasoning_content"] = serde_json::Value::String(raciocinio.clone());
            }
        }
        mensagens_json.push(objeto);
    }
    let mut corpo = serde_json::json!({
     "model": alvo.modelo,
    "messages": mensagens_json,
    "stream": true,
     "stream_options": { "include_usage": true },
    "temperature": 0,
    "seed": 7,
    "max_tokens": max_tokens,
    "cache_prompt": true,
    });
    if let Some(slot) = slot {
        corpo["id_slot"] = serde_json::Value::Number(slot.into());
    }
    corpo
}

/// Cenário de medição da segunda pergunta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cenario {
    /// Segunda pergunta reenviando o raciocínio da resposta anterior.
    A,
    /// Segunda pergunta sem o raciocínio da resposta anterior.
    B,
    /// Duas conversas alternando no mesmo motor: X1, Y1, X2, Y2.
    C,
    /// Salva o estado do slot em disco para restaurar depois.
    DSalvar,
    /// Restaura o estado do slot salvo e envia a segunda pergunta.
    DRestaurar,
}

impl Cenario {
    /// Converte o texto de um cenário ("A", "B", "C", "D-salvar", "D-restaurar").
    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto {
            "A" => Some(Self::A),
            "B" => Some(Self::B),
            "C" => Some(Self::C),
            "D-salvar" => Some(Self::DSalvar),
            "D-restaurar" => Some(Self::DRestaurar),
            _ => None,
        }
    }
}

/// Registro de um passo de medição.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Passo {
    /// Cenário do passo.
    pub cenario: Cenario,
    /// Conversa do passo: "X" ou "Y".
    pub conversa: String,
    /// Número da pergunta: 1 ou 2.
    pub pergunta: u32,
    /// Tamanho aproximado do contexto, em tokens.
    pub contexto_tokens: usize,
    /// Tokens relidos na entrada (timings.prompt_n).
    pub tokens_relidos: Option<u64>,
    /// Tokens vindos do cache (timings.cache_n).
    pub tokens_cache: Option<u64>,
    /// Tempo até a primeira palavra, em milissegundos.
    pub ttft_ms: Option<f64>,
    /// Tempo total da resposta, em milissegundos.
    pub total_ms: f64,
    /// Erro do passo, se houver.
    pub erro: Option<String>,
}

/// Constrói o histórico da primeira pergunta de uma conversa.
fn primeira(contexto_tokens: usize, semente: &str) -> Vec<Mensagem> {
    vec![
        Mensagem::sistema(&format!(
            "{}\n\nConversa {}",
            contexto_de_agente(contexto_tokens),
            semente
        )),
        Mensagem::usuario("Resuma em duas frases o que a ferramenta_001 faz."),
    ]
}

/// Segunda pergunta fixa, enviada após a primeira resposta.
fn segunda_pergunta() -> Mensagem {
    Mensagem::usuario("Agora diga em uma frase qual ferramenta vem depois da ferramenta_002.")
}

/// Remove a barra final e um sufixo "/v1" do endereço, deixando a raiz do servidor.
pub fn raiz_do_servidor(endereco: &str) -> String {
    let sem_barra = endereco.trim_end_matches('/');
    sem_barra
        .strip_suffix("/v1")
        .unwrap_or(sem_barra)
        .to_string()
}

/// Envia uma conversa e registra o passo correspondente.
#[allow(
    clippy::too_many_arguments,
    reason = "função interna de passo; cada campo vai para o Passo"
)]
async fn enviar_e_registrar(
    cliente: &zylos_pensar::reqwest::Client,
    alvo: &Alvo,
    cenario: Cenario,
    conversa: &str,
    pergunta: u32,
    contexto_tokens: usize,
    mensagens: &[Mensagem],
    slot: Option<u32>,
) -> (Passo, Option<Tempos>) {
    let corpo = corpo_conversa(alvo, mensagens, 256, slot);
    match enviar_corpo(cliente, alvo, &corpo).await {
        Ok((tempos, erro_fluxo)) => {
            let passo = Passo {
                cenario,
                conversa: conversa.to_string(),
                pergunta,
                contexto_tokens,
                tokens_relidos: tempos.tokens_entrada,
                tokens_cache: tempos.tokens_cache,
                ttft_ms: tempos.ttft_ms,
                total_ms: tempos.total_ms,
                erro: erro_fluxo,
            };
            (passo, Some(tempos))
        }
        Err(erro) => (
            Passo {
                cenario,
                conversa: conversa.to_string(),
                pergunta,
                contexto_tokens,
                tokens_relidos: None,
                tokens_cache: None,
                ttft_ms: None,
                total_ms: 0.0,
                erro: Some(erro),
            },
            None,
        ),
    }
}

/// Faz uma requisição POST simples e devolve o erro, se houver.
async fn post_simples(
    cliente: &zylos_pensar::reqwest::Client,
    url: &str,
    alvo: &Alvo,
    corpo: &serde_json::Value,
) -> Option<String> {
    let mut requisicao = cliente.post(url).json(corpo);
    if let Some(chave) = &alvo.chave {
        requisicao = requisicao.bearer_auth(chave);
    }
    match requisicao.send().await {
        Ok(resposta) => {
            if resposta.status().is_success() {
                None
            } else {
                Some(format!("HTTP {}", resposta.status()))
            }
        }
        Err(erro) => Some(erro.to_string()),
    }
}

/// Roda um cenário e devolve os passos registrados.
pub async fn rodar(
    cliente: &zylos_pensar::reqwest::Client,
    alvo: &Alvo,
    cenario: Cenario,
    contexto_tokens: usize,
    arquivo_slot: &str,
) -> Vec<Passo> {
    match cenario {
        Cenario::A | Cenario::B => rodar_a_b(cliente, alvo, cenario, contexto_tokens).await,
        Cenario::C => rodar_c(cliente, alvo, contexto_tokens).await,
        Cenario::DSalvar => rodar_d_salvar(cliente, alvo, contexto_tokens, arquivo_slot).await,
        Cenario::DRestaurar => {
            rodar_d_restaurar(cliente, alvo, contexto_tokens, arquivo_slot).await
        }
    }
}

/// Roda os cenários A e B: primeira pergunta, depois a segunda com ou sem raciocínio.
async fn rodar_a_b(
    cliente: &zylos_pensar::reqwest::Client,
    alvo: &Alvo,
    cenario: Cenario,
    contexto_tokens: usize,
) -> Vec<Passo> {
    let mut passos = Vec::new();
    let historico = primeira(contexto_tokens, "A");
    let (passo1, primeira_resposta) = enviar_e_registrar(
        cliente,
        alvo,
        cenario,
        "X",
        1,
        contexto_tokens,
        &historico,
        None,
    )
    .await;
    passos.push(passo1);
    match primeira_resposta {
        Some(tempos) => {
            let mut historico2 = historico;
            let raciocinio = if cenario == Cenario::A && !tempos.raciocinio.is_empty() {
                Some(tempos.raciocinio.clone())
            } else {
                None
            };
            historico2.push(Mensagem::assistente(&tempos.texto, raciocinio));
            historico2.push(segunda_pergunta());
            let (passo2, _) = enviar_e_registrar(
                cliente,
                alvo,
                cenario,
                "X",
                2,
                contexto_tokens,
                &historico2,
                None,
            )
            .await;
            passos.push(passo2);
        }
        None => passos.push(Passo {
            cenario,
            conversa: "X".to_string(),
            pergunta: 2,
            contexto_tokens,
            tokens_relidos: None,
            tokens_cache: None,
            ttft_ms: None,
            total_ms: 0.0,
            erro: Some("sem primeira resposta".to_string()),
        }),
    }
    passos
}

/// Roda o cenário C: conversas X e Y alternando no mesmo motor.
async fn rodar_c(
    cliente: &zylos_pensar::reqwest::Client,
    alvo: &Alvo,
    contexto_tokens: usize,
) -> Vec<Passo> {
    let mut passos = Vec::new();
    let mut historicos: std::collections::HashMap<&str, Vec<Mensagem>> =
        std::collections::HashMap::new();
    let mut respostas: std::collections::HashMap<&str, Option<Tempos>> =
        std::collections::HashMap::new();
    for (conversa, semente) in [("X", "X"), ("Y", "Y")] {
        let historico = primeira(contexto_tokens, semente);
        let (passo, resposta) = enviar_e_registrar(
            cliente,
            alvo,
            Cenario::C,
            conversa,
            1,
            contexto_tokens,
            &historico,
            None,
        )
        .await;
        historicos.insert(conversa, historico);
        respostas.insert(conversa, resposta);
        passos.push(passo);
    }
    for (conversa, semente) in [("X", "X"), ("Y", "Y")] {
        match respostas.get(conversa).cloned().flatten() {
            Some(tempos) => {
                let mut historico2 = historicos
                    .get(conversa)
                    .cloned()
                    .unwrap_or_else(|| primeira(contexto_tokens, semente));
                historico2.push(Mensagem::assistente(&tempos.texto, None));
                historico2.push(segunda_pergunta());
                let (passo, _) = enviar_e_registrar(
                    cliente,
                    alvo,
                    Cenario::C,
                    conversa,
                    2,
                    contexto_tokens,
                    &historico2,
                    None,
                )
                .await;
                passos.push(passo);
            }
            None => passos.push(Passo {
                cenario: Cenario::C,
                conversa: conversa.to_string(),
                pergunta: 2,
                contexto_tokens,
                tokens_relidos: None,
                tokens_cache: None,
                ttft_ms: None,
                total_ms: 0.0,
                erro: Some("sem primeira resposta".to_string()),
            }),
        }
    }
    passos
}

/// Roda o cenário D-salvar: envia a primeira pergunta e salva o slot.
async fn rodar_d_salvar(
    cliente: &zylos_pensar::reqwest::Client,
    alvo: &Alvo,
    contexto_tokens: usize,
    arquivo_slot: &str,
) -> Vec<Passo> {
    let mut passos = Vec::new();
    let historico = primeira(contexto_tokens, "X");
    let (mut passo, resposta) = enviar_e_registrar(
        cliente,
        alvo,
        Cenario::DSalvar,
        "X",
        1,
        contexto_tokens,
        &historico,
        Some(0),
    )
    .await;
    if let Some(tempos) = resposta {
        let mut historico_completo = historico;
        historico_completo.push(Mensagem::assistente(&tempos.texto, None));
        let caminho = format!("{}.historico.json", arquivo_slot);
        let erro_disco = match serde_json::to_string_pretty(&historico_completo) {
            Ok(texto) => fs::write(&caminho, texto).err().map(|e| e.to_string()),
            Err(e) => Some(e.to_string()),
        };
        let raiz = raiz_do_servidor(&alvo.endereco);
        let url = format!("{}/slots/0?action=save", raiz);
        let erro_post = post_simples(
            cliente,
            &url,
            alvo,
            &serde_json::json!({ "filename": arquivo_slot }),
        )
        .await;
        passo.erro = match (erro_post, erro_disco) {
            (Some(e), Some(d)) => Some(format!("{}; {}", e, d)),
            (Some(e), None) => Some(e),
            (None, Some(d)) => Some(d),
            (None, None) => None,
        };
    }
    passos.push(passo);
    passos
}

/// Roda o cenário D-restaurar: restaura o slot salvo e envia a segunda pergunta.
async fn rodar_d_restaurar(
    cliente: &zylos_pensar::reqwest::Client,
    alvo: &Alvo,
    contexto_tokens: usize,
    arquivo_slot: &str,
) -> Vec<Passo> {
    let mut passos = Vec::new();
    let caminho = format!("{}.historico.json", arquivo_slot);
    let historico = match fs::read_to_string(&caminho) {
        Ok(texto) => match serde_json::from_str::<Vec<Mensagem>>(&texto) {
            Ok(historico) => historico,
            Err(e) => {
                passos.push(Passo {
                    cenario: Cenario::DRestaurar,
                    conversa: "X".to_string(),
                    pergunta: 2,
                    contexto_tokens,
                    tokens_relidos: None,
                    tokens_cache: None,
                    ttft_ms: None,
                    total_ms: 0.0,
                    erro: Some(format!("histórico inválido: {}", e)),
                });
                return passos;
            }
        },
        Err(e) => {
            passos.push(Passo {
                cenario: Cenario::DRestaurar,
                conversa: "X".to_string(),
                pergunta: 2,
                contexto_tokens,
                tokens_relidos: None,
                tokens_cache: None,
                ttft_ms: None,
                total_ms: 0.0,
                erro: Some(format!("histórico não encontrado: {}", e)),
            });
            return passos;
        }
    };
    let raiz = raiz_do_servidor(&alvo.endereco);
    let url = format!("{}/slots/0?action=restore", raiz);
    let erro_restore = post_simples(
        cliente,
        &url,
        alvo,
        &serde_json::json!({ "filename": arquivo_slot }),
    )
    .await;
    let mut historico2 = historico;
    historico2.push(segunda_pergunta());
    let (mut passo, _) = enviar_e_registrar(
        cliente,
        alvo,
        Cenario::DRestaurar,
        "X",
        2,
        contexto_tokens,
        &historico2,
        Some(0),
    )
    .await;
    if let Some(erro) = erro_restore {
        passo.erro = Some(match passo.erro {
            Some(antigo) => format!("{}; {}", antigo, erro),
            None => erro,
        });
    }
    passos.push(passo);
    passos
}

/// Formata um valor opcional de tokens para a tabela.
fn texto_tokens(valor: Option<u64>) -> String {
    match valor {
        Some(v) => v.to_string(),
        None => "-".to_string(),
    }
}

/// Formata um tempo opcional em segundos para a tabela.
fn texto_segundos(valor: Option<f64>) -> String {
    match valor {
        Some(v) => format!("{:.3}", v / 1000.0),
        None => "-".to_string(),
    }
}

/// Gera o resumo em Markdown dos passos medidos.
pub fn resumo_markdown(passos: &[Passo]) -> String {
    let mut saida = String::from(
"| cenário | conversa | pergunta | contexto | relidos | do cache | 1ª palavra (s) | erro |\n\
|---|---|---|---|---|---|---|---|\n",
);
    for passo in passos {
        let cenario = match passo.cenario {
            Cenario::A => "A",
            Cenario::B => "B",
            Cenario::C => "C",
            Cenario::DSalvar => "D-salvar",
            Cenario::DRestaurar => "D-restaurar",
        };
        saida.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
            cenario,
            passo.conversa,
            passo.pergunta,
            passo.contexto_tokens,
            texto_tokens(passo.tokens_relidos),
            texto_tokens(passo.tokens_cache),
            texto_segundos(passo.ttft_ms),
            passo.erro.as_deref().unwrap_or("-"),
        ));
    }
    for cenario in [Cenario::A, Cenario::B, Cenario::C] {
        let nome = match cenario {
            Cenario::A => "A",
            Cenario::B => "B",
            Cenario::C => "C",
            _ => continue,
        };
        let passo2 = passos
            .iter()
            .find(|p| p.cenario == cenario && p.pergunta == 2);
        let conclusao = match passo2.and_then(|p| p.tokens_relidos) {
            Some(relidos) => {
                let contexto = passo2.map(|p| p.contexto_tokens).unwrap_or(0);
                if relidos <= 1000 {
                    "relê só o fim"
                } else if contexto > 0 && relidos >= (contexto as u64) / 2 {
                    "relê tudo"
                } else {
                    "relê parte"
                }
            }
            None => "sem dados",
        };
        saida.push_str(&format!("- Cenário {}: {}\n", nome, conclusao));
    }
    saida
}
