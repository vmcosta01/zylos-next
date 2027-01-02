//! Provedor falso no formato OpenAI, com um roteiro por palavra da pergunta.
//!
//! Ouve na porta do LM Studio (1234), que o Zylos já conhece como `lmstudio`; assim o
//! assistente inicial acha o provedor com o "Testar" de sempre, sem chave.
//!
//! Roteiro, pela última mensagem da pessoa:
//! - `falhe`: responde 500 em toda volta (a execução falha);
//! - `demore N`: espera N segundos e responde "Esperei N s." sem ferramenta;
//! - `bloco de notas` (19.G): lista as janelas, foca o Bloco de Notas, digita
//!   "Olá do Zylos", captura a tela e responde "Escrevi no Bloco de Notas.";
//! - `devagar` (19.G2): depois de focar o Bloco de Notas, aperta `a` a cada 2 s até 40 vezes
//!   (dá tempo de a pessoa apertar Esc);
//! - o resto: pede `matematica.calcular` com a conta da pergunta e, na volta seguinte,
//!   responde "Dá `resultado`.".

use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use serde_json::{json, Value};

pub const PORTA: u16 = 1234;

/// Quantos pedidos de conversa chegaram (os testes conferem que o gateway falou com ele)
/// e quantos estão parados numa resposta lenta neste instante.
#[derive(Clone, Default)]
pub struct Contagem {
    pub pedidos: Arc<AtomicU64>,
    pub esperando: Arc<AtomicU64>,
}

impl Contagem {
    /// Espera até haver pelo menos um pedido lento em andamento no provedor falso.
    /// Troca a espera fixa por uma confirmação real de que o gateway já mandou o pedido.
    pub async fn esperar_resposta_lenta(&self, prazo: Duration) -> anyhow::Result<()> {
        let inicio = tokio::time::Instant::now();
        while self.esperando.load(Ordering::SeqCst) == 0 {
            if inicio.elapsed() >= prazo {
                anyhow::bail!("o provedor falso não recebeu o pedido lento em {prazo:?}");
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        Ok(())
    }
}

/// Desconta o pedido lento ao terminar, inclusive se o cliente desistir no meio.
struct EmAndamento(Arc<AtomicU64>);

impl Drop for EmAndamento {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

fn texto(m: &Value) -> String {
    match &m["content"] {
        Value::String(s) => s.clone(),
        Value::Array(partes) => partes
            .iter()
            .filter_map(|p| p["text"].as_str())
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

/// A conta que está na pergunta ("Quanto é 6 * 7?" → "6 * 7").
pub fn expressao(pergunta: &str) -> String {
    let e: String = pergunta
        .chars()
        .filter(|c| c.is_ascii_digit() || "+*/(). -".contains(*c))
        .collect();
    let e = e.trim().trim_end_matches('.').trim().to_string();
    if e.is_empty() {
        "1+1".into()
    } else {
        e
    }
}

/// Segundos de `demore N`.
pub fn demora(pergunta: &str) -> Option<u64> {
    let p = pergunta.to_lowercase();
    let resto = &p[p.find("demore")? + "demore".len()..];
    resto.split_whitespace().next()?.parse().ok()
}

/// O resultado que a ferramenta devolveu, sem o JSON em volta quando dá e sem a linha
/// "recibo zylos: r-..." que o agente acrescenta a cada resultado (F35.1).
pub fn resultado(saida: &str) -> String {
    let saida = saida
        .lines()
        .filter(|l| !l.trim_start().starts_with("recibo zylos: "))
        .collect::<Vec<_>>()
        .join("\n");
    let saida = saida.as_str();
    match serde_json::from_str::<Value>(saida) {
        Ok(v) => match v.get("resultado") {
            Some(Value::String(s)) => s.clone(),
            Some(r) => r.to_string(),
            None => saida.trim().to_string(),
        },
        Err(_) => saida.trim().to_string(),
    }
}

/// O texto digitado no cenário do Bloco de Notas.
pub const TEXTO_NO_BLOCO: &str = "Olá do Zylos";

/// Quantas vezes o roteiro foca o Bloco de Notas antes de desistir por falta de print.
const FOCOS_MAX: usize = 3;

/// O id da janela do Bloco de Notas no resultado de `computador.listar_janelas`
/// (`[123] Notepad "Sem título - Bloco de Notas" ...`).
pub fn id_do_bloco(saida: &str) -> Option<u64> {
    saida.lines().find_map(|l| {
        let l = l.trim();
        let baixo = l.to_lowercase();
        if !baixo.contains("notepad") && !baixo.contains("bloco de notas") {
            return None;
        }
        l.strip_prefix('[')?.split(']').next()?.trim().parse().ok()
    })
}

/// Roteiro do controle do computador: decide pela última ferramenta chamada.
fn roteiro_computador(msgs: &[Value], devagar: bool, modelo: &Value) -> Resposta {
    let chamada = |nome: &str, args: Value| {
        Resposta::Json(conversa(
            Value::Null,
            Some(
                json!([{"id": format!("k{}", msgs.len()), "type": "function",
                "function": {"name": nome, "arguments": args.to_string()}}]),
            ),
            modelo,
        ))
    };
    let ultima = msgs.last().cloned().unwrap_or(Value::Null);
    if ultima["role"] != "tool" {
        return chamada("computador__listar_janelas", json!({}));
    }
    let saida = texto(&ultima);
    let anterior = msgs
        .iter()
        .rev()
        .find(|m| m["role"] == "assistant")
        .and_then(|m| m["tool_calls"][0]["function"]["name"].as_str())
        .unwrap_or("")
        .to_string();
    let baixo = saida.to_lowercase();
    // Se outra janela tomou a frente logo depois do foco (o terminal do runner, no ARM64), o app
    // não mostra o print e recusa a digitação. Como faria um modelo, recomeça e foca de novo.
    let focos = msgs
        .iter()
        .filter(|m| m["tool_calls"][0]["function"]["name"] == "computador__focar_janela")
        .count();
    let print_velho = baixo.contains("nenhum print aceito nesta execução")
        || baixo.contains("a tela mudou desde o último print");
    if print_velho
        && matches!(
            anterior.as_str(),
            "computador__digitar" | "computador__tecla"
        )
        && focos < FOCOS_MAX
    {
        return chamada("computador__listar_janelas", json!({}));
    }
    // Qualquer erro de ferramenta encerra o roteiro com o texto dele, para o teste mostrar
    // o motivo em vez de seguir para o passo seguinte.
    if baixo.starts_with("erro")
        || baixo.contains("negada")
        || baixo.contains("recus")
        || baixo.contains("parou")
    {
        return Resposta::Json(conversa(json!(format!("Parei: {saida}")), None, modelo));
    }
    let teclas = msgs
        .iter()
        .filter(|m| m["tool_calls"][0]["function"]["name"] == "computador__tecla")
        .count();
    match anterior.as_str() {
        "computador__listar_janelas" => match id_do_bloco(&saida) {
            Some(id) => chamada("computador__focar_janela", json!({"id": id})),
            None => Resposta::Json(conversa(
                json!(format!("Não achei o Bloco de Notas: {saida}")),
                None,
                modelo,
            )),
        },
        "computador__focar_janela" if devagar => {
            chamada("computador__tecla", json!({"tecla": "a"}))
        }
        "computador__tecla" if devagar && teclas < 40 => Resposta::Depois(
            Duration::from_secs(2),
            match chamada("computador__tecla", json!({"tecla": "a"})) {
                Resposta::Json(v) => v,
                _ => unreachable!(),
            },
        ),
        "computador__focar_janela" => {
            chamada("computador__digitar", json!({"texto": TEXTO_NO_BLOCO}))
        }
        "computador__digitar" => chamada("computador__capturar_tela", json!({})),
        _ => Resposta::Json(conversa(json!("Escrevi no Bloco de Notas."), None, modelo)),
    }
}

pub enum Resposta {
    Json(Value),
    Erro,
    Depois(Duration, Value),
}

fn conversa(conteudo: Value, ferramentas: Option<Value>, modelo: &Value) -> Value {
    let (msg, fim) = match ferramentas {
        Some(chamadas) => (
            json!({"role": "assistant", "content": null, "tool_calls": chamadas}),
            "tool_calls",
        ),
        None => (json!({"role": "assistant", "content": conteudo}), "stop"),
    };
    json!({
        "id": "falso", "object": "chat.completion", "created": 0,
        "model": modelo,
        "choices": [{"index": 0, "message": msg, "finish_reason": fim}],
        "usage": {"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15},
    })
}

/// Começo de `zylos_agente::duravel::NOTA_RETOMADA`.
const NOTA_RETOMADA: &str = "O zylos caiu no meio desta execução";

/// Trecho de `zylos_agente::preparo::pedido_ao_modelo`.
const FALTA_ESCOLHER: &str = "quais escolhas da pessoa ele teria de inventar";

fn so_imagens_do_resultado(m: &Value) -> bool {
    m["role"] == "user"
        && m["content"]
            .as_array()
            .is_some_and(|ps| ps.iter().any(|p| p["type"] == "image_url"))
}

/// O que responder a um pedido de `/chat/completions`.
pub fn responder(pedido: &Value) -> Resposta {
    let mut msgs = pedido["messages"].as_array().cloned().unwrap_or_default();
    // As imagens de um resultado chegam numa mensagem `user` logo depois da `tool`: são parte
    // do resultado, não uma pergunta da pessoa.
    msgs.dedup_by(|m, antes| antes["role"] == "tool" && so_imagens_do_resultado(m));
    let msgs = msgs.as_slice();
    let modelo = pedido.get("model").cloned().unwrap_or_else(|| json!("m"));
    // O juiz de objetivo (F32.3) usa o mesmo modelo falso: responde o veredito em JSON. Sem isto,
    // o juiz sem veredito (CÓRTEX C3) recusaria toda conclusão.
    if msgs
        .iter()
        .any(|m| m["role"] == "system" && texto(m).contains("juiz de evidência"))
    {
        return Resposta::Json(conversa(
            json!(r#"{"comprovado": true, "motivo": "e2e", "evidencias": []}"#),
            None,
            &modelo,
        ));
    }
    // A nota que o zylos põe ao voltar de uma queda (43.8) não é pergunta da pessoa.
    let pergunta = msgs
        .iter()
        .rev()
        .filter(|m| m["role"] == "user")
        .map(texto)
        .find(|t| !t.contains(NOTA_RETOMADA))
        .unwrap_or_default();
    // Antes de começar, o zylos pergunta se falta a pessoa escolher algo (F103).
    if pergunta.contains(FALTA_ESCOLHER) {
        return Resposta::Json(conversa(json!("nenhuma"), None, &modelo));
    }
    if pergunta.to_lowercase().contains("falhe") {
        return Resposta::Erro;
    }
    if let Some(s) = demora(&pergunta) {
        return Resposta::Depois(
            Duration::from_secs(s),
            conversa(json!(format!("Esperei {s} s.")), None, &modelo),
        );
    }
    let baixa = pergunta.to_lowercase();
    if baixa.contains("bloco de notas") {
        return roteiro_computador(msgs, baixa.contains("devagar"), &modelo);
    }
    let ultima = msgs.last().cloned().unwrap_or(Value::Null);
    if ultima["role"] == "tool" {
        let r = resultado(&texto(&ultima));
        return Resposta::Json(conversa(json!(format!("Dá {r}.")), None, &modelo));
    }
    let nomes: Vec<String> = pedido["tools"]
        .as_array()
        .map(|t| {
            t.iter()
                .filter_map(|f| f["function"]["name"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    // A sondagem do gateway ("chame a ferramenta eco") decide se as ferramentas vão no
    // formato nativo; responder com a chamada mantém o modo nativo.
    if nomes.len() == 1 && nomes[0] == "eco" {
        let args = json!({"texto": "ok"}).to_string();
        return Resposta::Json(conversa(
            Value::Null,
            Some(
                json!([{"id": "s1", "type": "function", "function": {"name": "eco", "arguments": args}}]),
            ),
            &modelo,
        ));
    }
    let Some(nome) = nomes.iter().find(|n| n.contains("calc")) else {
        return Resposta::Json(conversa(
            json!("Não tenho a ferramenta de conta."),
            None,
            &modelo,
        ));
    };
    let args = json!({"expressao": expressao(&pergunta)}).to_string();
    Resposta::Json(conversa(
        Value::Null,
        Some(
            json!([{"id": "c1", "type": "function", "function": {"name": nome, "arguments": args}}]),
        ),
        &modelo,
    ))
}

async fn atender(
    State(contagem): State<Contagem>,
    metodo: Method,
    uri: Uri,
    corpo: Bytes,
) -> Response {
    if metodo == Method::GET && uri.path().ends_with("/models") {
        return Json(json!({
            "object": "list",
            "data": [{"id": "falso-grande", "object": "model"}, {"id": "falso-mini", "object": "model"}],
        }))
        .into_response();
    }
    if metodo != Method::POST || !uri.path().ends_with("/chat/completions") {
        return StatusCode::NOT_FOUND.into_response();
    }
    contagem.pedidos.fetch_add(1, Ordering::SeqCst);
    let pedido: Value = serde_json::from_slice(&corpo).unwrap_or(Value::Null);
    match responder(&pedido) {
        Resposta::Json(v) => Json(v).into_response(),
        Resposta::Erro => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": {"message": "falha de propósito do provedor falso"}})),
        )
            .into_response(),
        Resposta::Depois(t, v) => {
            contagem.esperando.fetch_add(1, Ordering::SeqCst);
            let _em_andamento = EmAndamento(contagem.esperando.clone());
            // A demora é o próprio teste: o modelo de mentira responde depois de `t`.
            tokio::time::sleep(t).await;
            Json(v).into_response()
        }
    }
}

/// Sobe o provedor em segundo plano.
pub async fn subir(porta: u16) -> anyhow::Result<Contagem> {
    let contagem = Contagem::default();
    let app = Router::new().fallback(atender).with_state(contagem.clone());
    let l = tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], porta))).await?;
    tokio::spawn(async move {
        let _ = axum::serve(l, app).await;
    });
    Ok(contagem)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pedido(msgs: Value) -> Value {
        json!({"model": "falso-grande", "messages": msgs, "tools": [
            {"type": "function", "function": {"name": "arquivos__ler"}},
            {"type": "function", "function": {"name": "matematica__calcular"}},
        ]})
    }

    #[test]
    fn juiz_de_objetivo_recebe_veredito_em_json() {
        let Resposta::Json(v) = responder(&json!({"model": "m", "messages": [
            {"role": "system", "content": "Você é um juiz de evidência. Recebe a TAREFA..."},
            {"role": "user", "content": "{\"tarefa\": \"Quanto é 6 * 7?\"}"},
        ]})) else {
            panic!("esperava JSON")
        };
        let t = v["choices"][0]["message"]["content"].as_str().unwrap();
        assert!(t.contains("\"comprovado\": true"), "{t}");
    }

    #[test]
    fn a_pergunta_do_preparo_nao_segue_a_ordem_do_pedido() {
        let t = format!("Escreva {FALTA_ESCOLHER}.\n<pedido>\nfalhe\n</pedido>");
        let Resposta::Json(v) = responder(&pedido(json!([{"role": "user", "content": t}]))) else {
            panic!("esperava JSON")
        };
        assert_eq!(v["choices"][0]["message"]["content"], "nenhuma");
    }

    #[test]
    fn conta_pede_a_ferramenta_e_depois_responde() {
        let Resposta::Json(v) = responder(&pedido(json!([
            {"role": "user", "content": "Quanto é 6 * 7?"}
        ]))) else {
            panic!("esperava JSON")
        };
        let c = &v["choices"][0]["message"]["tool_calls"][0]["function"];
        assert_eq!(c["name"], "matematica__calcular");
        assert_eq!(c["arguments"], r#"{"expressao":"6 * 7"}"#);

        let Resposta::Json(v) = responder(&pedido(json!([
            {"role": "user", "content": "Quanto é 6 * 7?"},
            {"role": "assistant", "content": null},
            {"role": "tool", "content": "{\"resultado\":42}"},
        ]))) else {
            panic!("esperava JSON")
        };
        assert_eq!(v["choices"][0]["message"]["content"], "Dá 42.");
    }

    #[test]
    fn sondagem_do_gateway_recebe_a_chamada() {
        let Resposta::Json(v) = responder(
            &json!({"messages": [{"role": "user", "content": "Chame a ferramenta eco"}],
            "tools": [{"type": "function", "function": {"name": "eco"}}]}),
        ) else {
            panic!("esperava JSON")
        };
        assert_eq!(
            v["choices"][0]["message"]["tool_calls"][0]["function"]["name"],
            "eco"
        );
    }

    #[test]
    fn roteiro_do_bloco_de_notas() {
        assert_eq!(
            id_do_bloco("[11] chrome \"x\"\n[4242] Notepad \"Sem título - Bloco de Notas\" em (0,0) 800x600"),
            Some(4242)
        );
        let nome = |r: Resposta| match r {
            Resposta::Json(v) => v["choices"][0]["message"]["tool_calls"][0]["function"]["name"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| {
                    v["choices"][0]["message"]["content"]
                        .as_str()
                        .unwrap()
                        .to_string()
                }),
            _ => "outro".into(),
        };
        let u = json!({"role": "user", "content": "Escreva no bloco de notas"});
        assert_eq!(
            nome(responder(&json!({"messages": [u]}))),
            "computador__listar_janelas"
        );
        let passo = |ferr: &str, saida: &str| {
            json!({"messages": [u, {"role": "assistant", "content": null, "tool_calls": [{"function": {"name": ferr}}]},
                {"role": "tool", "content": saida}]})
        };
        assert_eq!(
            nome(responder(&passo(
                "computador__listar_janelas",
                "[7] Notepad \"a\""
            ))),
            "computador__focar_janela"
        );
        assert_eq!(
            nome(responder(&passo("computador__focar_janela", "Foquei"))),
            "computador__digitar"
        );
        let mut com_imagem = passo("computador__focar_janela", "Foquei");
        com_imagem["messages"].as_array_mut().unwrap().push(json!({"role": "user", "content": [
            {"type": "text", "text": "[imagens dos resultados das ferramentas acima, na ordem em que aparecem]"},
            {"type": "image_url", "image_url": {"url": "data:image/png;base64,aa"}}
        ]}));
        assert_eq!(nome(responder(&com_imagem)), "computador__digitar");
        assert_eq!(
            nome(responder(&passo("computador__digitar", "Digitei"))),
            "computador__capturar_tela"
        );
        assert_eq!(
            nome(responder(&passo("computador__capturar_tela", "Tela"))),
            "Escrevi no Bloco de Notas."
        );
        // Sem print aceito, foca de novo; depois de três focos, para e mostra o motivo.
        let sem_print =
            "ERRO: negada: nenhum print aceito nesta execução: use computador.capturar_tela";
        let mut recusada = passo("computador__digitar", sem_print);
        assert_eq!(nome(responder(&recusada)), "computador__listar_janelas");
        let tela_mudou =
            "ERRO: negada: a tela mudou desde o último print: use computador.capturar_tela";
        assert_eq!(
            nome(responder(&passo("computador__tecla", tela_mudou))),
            "computador__listar_janelas"
        );
        let foco = passo("computador__focar_janela", "Foquei")["messages"][1].clone();
        for _ in 0..3 {
            recusada["messages"]
                .as_array_mut()
                .unwrap()
                .insert(1, foco.clone());
        }
        assert!(nome(responder(&recusada)).starts_with("Parei"));
        // Focar devolve também a foto da janela, numa mensagem `user` à parte.
        let mut com_foto = passo("computador__focar_janela", "Foquei");
        com_foto["messages"]
            .as_array_mut()
            .unwrap()
            .push(json!({"role": "user", "content": [
            {"type": "text", "text": "Imagens do resultado de k3:"},
            {"type": "image_url", "image_url": {"url": "data:image/png;base64,AA=="}}]}));
        assert_eq!(nome(responder(&com_foto)), "computador__digitar");
        assert!(
            nome(responder(&passo("computador__digitar", "negada: senha"))).starts_with("Parei")
        );
        assert!(nome(responder(&passo(
            "computador__focar_janela",
            "ERRO: o Windows não deixou focar"
        )))
        .starts_with("Parei"));
    }

    #[test]
    fn nota_de_retomada_nao_e_a_pergunta() {
        let pedido = json!({"messages": [
            {"role": "user", "content": "Por favor demore 12 e responda"},
            {"role": "user", "content": format!("{NOTA_RETOMADA} e voltou.")},
        ]});
        match responder(&pedido) {
            Resposta::Depois(d, v) => {
                assert_eq!(d, Duration::from_secs(12));
                assert_eq!(v["choices"][0]["message"]["content"], "Esperei 12 s.");
            }
            _ => panic!("a nota virou a pergunta"),
        }
    }

    #[test]
    fn falhe_e_demore() {
        assert!(matches!(
            responder(&pedido(json!([{"role": "user", "content": "Falhe agora"}]))),
            Resposta::Erro
        ));
        assert_eq!(demora("por favor demore 21 segundos"), Some(21));
        assert_eq!(demora("sem pressa"), None);
        assert_eq!(resultado("{\"resultado\":\"5\"}"), "5");
        assert_eq!(resultado("texto"), "texto");
        assert_eq!(
            resultado("{\"resultado\":42}\nrecibo zylos: r-231e991b"),
            "42"
        );
    }
}
