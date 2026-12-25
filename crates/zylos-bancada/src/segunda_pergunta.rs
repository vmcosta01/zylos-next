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
    /// Vários agentes pedindo ao mesmo tempo (servidor com `-np n`).
    E,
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
            "E" => Some(Self::E),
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
///
/// A semente vem na primeira linha: assim duas conversas diferentes não têm
/// começo em comum e o servidor não reaproveita nada de uma na outra
/// (medição de 25/12: com a semente no fim, o cenário C parecia barato).
fn primeira(contexto_tokens: usize, semente: &str) -> Vec<Mensagem> {
    vec![
        Mensagem::sistema(&format!(
            "Conversa {}\n\n{}",
            semente,
            contexto_de_agente(contexto_tokens)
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
    if let Some(chave) = alvo.chave.as_deref().filter(|c| !c.is_empty()) {
        requisicao = requisicao.bearer_auth(chave);
    }
    match requisicao.send().await {
        Ok(resposta) => {
            let estado = resposta.status();
            if estado.is_success() {
                None
            } else {
                // O corpo traz a causa (ex.: slot inexistente, pasta de slots não configurada).
                let texto: String = resposta
                    .text()
                    .await
                    .unwrap_or_default()
                    .chars()
                    .take(200)
                    .collect();
                Some(format!("HTTP {estado}: {texto}"))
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
        // Dois agentes por padrão; para outro número use `rodar_simultaneas`.
        Cenario::E => rodar_simultaneas(cliente, alvo, 2, contexto_tokens).await.0,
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
    // Semente própria por cenário: A e B não aproveitam o cache um do outro.
    let semente = if cenario == Cenario::A { "A" } else { "B" };
    let historico = primeira(contexto_tokens, semente);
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
            Cenario::E => "E",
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

/// Roda duas rodadas de perguntas simultâneas para `n` agentes distintos
/// usando o mesmo motor, medindo a vazão da segunda rodada.
///
/// A variante `E` da enum `Cenario` (pedidos ao mesmo tempo) deve ser
/// acrescentada ao módulo antes de usar esta função.
pub async fn rodar_simultaneas(
    cliente: &zylos_pensar::reqwest::Client,
    alvo: &Alvo,
    n: usize,
    contexto_tokens: usize,
) -> (Vec<Passo>, f64) {
    let mut passos: Vec<Passo> = Vec::new();

    // Rodada 1: `n` conversas diferentes, enviadas ao mesmo tempo.
    let mut futures = Vec::with_capacity(n);
    for i in 1..=n {
        let semente = format!("agente-{i}");
        let mensagens = primeira(contexto_tokens, &semente);
        let corpo = corpo_conversa(alvo, &mensagens, 256, Some((i - 1) as u32));
        let cliente = cliente.clone();
        let alvo = alvo.clone();
        futures.push(async move {
            let resultado = enviar_corpo(&cliente, &alvo, &corpo).await;
            (i, resultado)
        });
    }

    let mut respostas: Vec<(usize, Tempos)> = Vec::new();
    for (i, resultado) in futures::future::join_all(futures).await {
        match resultado {
            Ok((tempos, erro_fluxo)) => {
                passos.push(Passo {
                    cenario: Cenario::E,
                    conversa: format!("agente-{i}"),
                    pergunta: 1,
                    contexto_tokens,
                    tokens_relidos: tempos.tokens_entrada,
                    tokens_cache: tempos.tokens_cache,
                    ttft_ms: tempos.ttft_ms,
                    total_ms: tempos.total_ms,
                    erro: erro_fluxo,
                });
                respostas.push((i, tempos));
            }
            Err(erro) => {
                passos.push(Passo {
                    cenario: Cenario::E,
                    conversa: format!("agente-{i}"),
                    pergunta: 1,
                    contexto_tokens,
                    tokens_relidos: None,
                    tokens_cache: None,
                    ttft_ms: None,
                    total_ms: 0.0,
                    erro: Some(erro),
                });
            }
        }
    }

    // Rodada 2: segunda pergunta, ao mesmo tempo, só para as que responderam.
    let inicio = std::time::Instant::now();
    let mut futures = Vec::with_capacity(respostas.len());
    for (i, tempos) in &respostas {
        let semente = format!("agente-{i}");
        let mut mensagens = primeira(contexto_tokens, &semente);
        mensagens.push(Mensagem::assistente(
            &tempos.texto,
            if tempos.raciocinio.is_empty() {
                None
            } else {
                Some(tempos.raciocinio.clone())
            },
        ));
        mensagens.push(Mensagem::usuario(
            "Agora diga em uma frase qual ferramenta vem depois da ferramenta_002.",
        ));
        let corpo = corpo_conversa(alvo, &mensagens, 256, Some((i - 1) as u32));
        let cliente = cliente.clone();
        let alvo = alvo.clone();
        futures.push(async move {
            let resultado = enviar_corpo(&cliente, &alvo, &corpo).await;
            (i, resultado)
        });
    }

    let mut tokens_saida_total: u64 = 0;
    for (i, resultado) in futures::future::join_all(futures).await {
        match resultado {
            Ok((tempos, erro_fluxo)) => {
                tokens_saida_total += tempos.tokens_saida.unwrap_or(0);
                passos.push(Passo {
                    cenario: Cenario::E,
                    conversa: format!("agente-{i}"),
                    pergunta: 2,
                    contexto_tokens,
                    tokens_relidos: tempos.tokens_entrada,
                    tokens_cache: tempos.tokens_cache,
                    ttft_ms: tempos.ttft_ms,
                    total_ms: tempos.total_ms,
                    erro: erro_fluxo,
                });
            }
            Err(erro) => {
                passos.push(Passo {
                    cenario: Cenario::E,
                    conversa: format!("agente-{i}"),
                    pergunta: 2,
                    contexto_tokens,
                    tokens_relidos: None,
                    tokens_cache: None,
                    ttft_ms: None,
                    total_ms: 0.0,
                    erro: Some(erro),
                });
            }
        }
    }

    // As que falharam na rodada 1 geram um Passo de pergunta 2 sem resposta.
    let respondidas: std::collections::HashSet<usize> = respostas.iter().map(|(i, _)| *i).collect();
    for i in 1..=n {
        if !respondidas.contains(&i) {
            passos.push(Passo {
                cenario: Cenario::E,
                conversa: format!("agente-{i}"),
                pergunta: 2,
                contexto_tokens,
                tokens_relidos: None,
                tokens_cache: None,
                ttft_ms: None,
                total_ms: 0.0,
                erro: Some("sem primeira resposta".to_string()),
            });
        }
    }

    let segundos = inicio.elapsed().as_secs_f64();
    let vazao = if segundos > 0.0 && tokens_saida_total > 0 {
        tokens_saida_total as f64 / segundos
    } else {
        0.0
    };

    (passos, vazao)
}

#[cfg(test)]
mod testes {
    #![allow(clippy::unwrap_used, clippy::expect_used, reason = "teste")]

    use super::*;

    /// Alvo de teste com modelo fixo.
    fn alvo_teste() -> Alvo {
        Alvo {
            endereco: "http://h:8080/v1".to_string(),
            modelo: "modelo-teste".to_string(),
            chave: None,
        }
    }

    /// Passo de teste com valores padrão.
    fn passo_teste(cenario: Cenario, pergunta: u32, contexto: usize) -> Passo {
        Passo {
            cenario,
            conversa: "X".to_string(),
            pergunta,
            contexto_tokens: contexto,
            tokens_relidos: None,
            tokens_cache: None,
            ttft_ms: None,
            total_ms: 0.0,
            erro: None,
        }
    }

    #[test]
    fn corpo_conversa_cache_prompt_true() {
        let alvo = alvo_teste();
        let mensagens = vec![Mensagem::usuario("olá")];
        let corpo = corpo_conversa(&alvo, &mensagens, 256, None);
        assert_eq!(corpo["cache_prompt"], serde_json::json!(true));
    }

    #[test]
    fn corpo_conversa_id_slot_so_com_some() {
        let alvo = alvo_teste();
        let mensagens = vec![Mensagem::usuario("olá")];
        let sem_slot = corpo_conversa(&alvo, &mensagens, 256, None);
        assert!(sem_slot.get("id_slot").is_none());
        let com_slot = corpo_conversa(&alvo, &mensagens, 256, Some(3));
        assert_eq!(com_slot["id_slot"], serde_json::json!(3));
    }

    #[test]
    fn corpo_conversa_reasoning_content_so_com_raciocinio() {
        let alvo = alvo_teste();
        let mensagens = vec![
            Mensagem::assistente("resposta", Some("raciocínio".to_string())),
            Mensagem::assistente("sem raciocínio", None),
            Mensagem::assistente("vazio", Some(String::new())),
        ];
        let corpo = corpo_conversa(&alvo, &mensagens, 256, None);
        let mensagens_json = corpo["messages"].as_array().unwrap();
        assert_eq!(
            mensagens_json[0]["reasoning_content"],
            serde_json::json!("raciocínio")
        );
        assert!(mensagens_json[1].get("reasoning_content").is_none());
        assert!(mensagens_json[2].get("reasoning_content").is_none());
    }

    #[test]
    fn corpo_conversa_stream_e_max_tokens() {
        let alvo = alvo_teste();
        let mensagens = vec![Mensagem::usuario("olá")];
        let corpo = corpo_conversa(&alvo, &mensagens, 42, None);
        assert_eq!(corpo["stream"], serde_json::json!(true));
        assert_eq!(corpo["max_tokens"], serde_json::json!(42));
        assert_eq!(corpo["model"], serde_json::json!("modelo-teste"));
    }

    #[test]
    fn cenario_de_texto_todos() {
        assert_eq!(Cenario::de_texto("A"), Some(Cenario::A));
        assert_eq!(Cenario::de_texto("B"), Some(Cenario::B));
        assert_eq!(Cenario::de_texto("C"), Some(Cenario::C));
        assert_eq!(Cenario::de_texto("D-salvar"), Some(Cenario::DSalvar));
        assert_eq!(Cenario::de_texto("D-restaurar"), Some(Cenario::DRestaurar));
    }

    #[test]
    fn conversas_diferentes_divergem_ja_na_primeira_linha() {
        let x = primeira(1000, "X");
        let y = primeira(1000, "Y");
        let linha = |m: &[Mensagem]| serde_json::to_string(&m[0]).unwrap_or_default();
        let (lx, ly) = (linha(&x), linha(&y));
        let comum = lx
            .bytes()
            .zip(ly.bytes())
            .take_while(|(a, b)| a == b)
            .count();
        assert!(comum < 64, "prefixo comum de {comum} bytes");
    }

    #[test]
    fn cenario_de_texto_invalido() {
        assert_eq!(Cenario::de_texto("D"), None);
        assert_eq!(Cenario::de_texto("a"), None);
        assert_eq!(Cenario::de_texto(""), None);
        assert_eq!(Cenario::de_texto("D-SALVAR"), None);
    }

    #[test]
    fn raiz_do_servidor_com_v1_e_barra() {
        assert_eq!(raiz_do_servidor("http://h:8080/v1/"), "http://h:8080");
    }

    #[test]
    fn raiz_do_servidor_sem_v1() {
        assert_eq!(raiz_do_servidor("http://h:8080"), "http://h:8080");
    }

    #[test]
    fn raiz_do_servidor_com_barra() {
        assert_eq!(raiz_do_servidor("http://h:8080/"), "http://h:8080");
    }

    #[test]
    fn resumo_markdown_rele_so_o_fim() {
        let mut passo2 = passo_teste(Cenario::A, 2, 10_000);
        passo2.tokens_relidos = Some(500);
        let resumo = resumo_markdown(&[passo2]);
        assert!(resumo.contains("- Cenário A: relê só o fim"));
    }

    #[test]
    fn resumo_markdown_rele_tudo() {
        let mut passo2 = passo_teste(Cenario::B, 2, 10_000);
        passo2.tokens_relidos = Some(9_000);
        let resumo = resumo_markdown(&[passo2]);
        assert!(resumo.contains("- Cenário B: relê tudo"));
    }

    #[test]
    fn resumo_markdown_rele_parte() {
        let mut passo2 = passo_teste(Cenario::C, 2, 10_000);
        passo2.tokens_relidos = Some(3_000);
        let resumo = resumo_markdown(&[passo2]);
        assert!(resumo.contains("- Cenário C: relê parte"));
    }

    #[test]
    fn resumo_markdown_passo_com_erro_aparece() {
        let mut passo = passo_teste(Cenario::A, 1, 1_000);
        passo.erro = Some("falhou".to_string());
        let resumo = resumo_markdown(&[passo]);
        assert!(resumo.contains("| A | X | 1 | 1000 | - | - | - | falhou |"));
    }
}
