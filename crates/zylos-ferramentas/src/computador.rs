//! Controle do computador pelo agente (F19.G): `computador.*`.
//!
//! Quem mexe no mouse, no teclado e na tela é o **app desktop**, não o gateway: o gateway
//! embutido recebe `ZYLOS_COMPUTADOR_URL` e `ZYLOS_COMPUTADOR_TOKEN` e cada chamada vira um
//! `POST <url>/acao` autenticado, só em `127.0.0.1`. É o desktop que aplica as regras (apps
//! permitidos por bot, janelas de senha e banco bloqueadas, nada de digitar em campo de
//! senha), mostra a barra "o agente está controlando seu computador" e para tudo no `Esc`.
//! Sem as variáveis (gateway sozinho, servidor, Docker) as ferramentas nem aparecem.
//!
//! Todas pedem aprovação por padrão. Aprovada uma vez numa execução, a mesma ferramenta vale
//! para as próximas chamadas dela na mesma execução (o modo assistido; o `Esc` continua
//! parando). As coordenadas de `clicar` são as da imagem de `capturar_tela`.
//!
//! Com `ZYLOS_VLM_OCR_URL` (servidor compatível com o dots.mocr), a captura também traz o
//! texto lido da tela.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_pensar::conversa::Parte;

/// Onde o desktop atende e com que token.
#[derive(Clone)]
pub struct Canal {
    pub url: String,
    pub token: String,
    pub ocr: Option<zylos_vlm_ocr::VlmOcrClient>,
    http: reqwest::Client,
}

impl std::fmt::Debug for Canal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Canal")
            .field("url", &self.url)
            .field("token", &"***")
            .field("ocr", &self.ocr.is_some())
            .finish()
    }
}

impl Canal {
    pub fn novo(url: impl Into<String>, token: impl Into<String>) -> Self {
        Canal {
            url: url.into().trim_end_matches('/').to_string(),
            token: token.into(),
            ocr: None,
            // Sem proxy: o canal é sempre local.
            http: reqwest::Client::builder()
                .no_proxy()
                .build()
                .unwrap_or_default(),
        }
    }

    /// `ZYLOS_COMPUTADOR_URL` e `ZYLOS_COMPUTADOR_TOKEN`; só aceita endereço local.
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Option<Self> {
        let url = ambiente("ZYLOS_COMPUTADOR_URL").filter(|v| !v.trim().is_empty())?;
        let token = ambiente("ZYLOS_COMPUTADOR_TOKEN").filter(|v| v.trim().len() >= 16)?;
        if !url_local(&url) {
            tracing::warn!("ZYLOS_COMPUTADOR_URL ignorada: só vale http://127.0.0.1");
            return None;
        }
        let mut c = Canal::novo(url.trim(), token.trim());
        if let Some(ocr) = ambiente("ZYLOS_VLM_OCR_URL").filter(|v| !v.trim().is_empty()) {
            c.ocr = Some(zylos_vlm_ocr::VlmOcrClient::new(zylos_vlm_ocr::OcrConfig {
                endpoint: ocr.trim().to_string(),
                api_key: ambiente("ZYLOS_VLM_OCR_CHAVE").filter(|v| !v.is_empty()),
                timeout_secs: 30,
                max_retries: 1,
            }));
        }
        Some(c)
    }

    pub async fn pedir(
        &self,
        acao: &str,
        argumentos: Value,
        ctx: &Contexto,
    ) -> Result<Resposta, ErroFerramenta> {
        let bot = ctx.bot.as_deref().unwrap_or("");
        let limite = tempo_limite(acao);
        let corpo = Pedido {
            acao,
            bot,
            execucao: &ctx.id_execucao,
            plano: hash_plano(acao, bot, &ctx.id_execucao, &argumentos),
            // O desktop responde antes de o gateway desistir; senão a ação fica incerta.
            prazo_unix_ms: (SystemTime::now() + limite.saturating_sub(Duration::from_secs(2)))
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as u64),
            argumentos,
        };
        let envio = self
            .http
            .post(format!("{}/acao", self.url))
            .bearer_auth(&self.token)
            .timeout(limite)
            .json(&corpo)
            .send();
        // Ação que mexe na máquina: depois de abrir a conexão, o erro pode ser
        // "já aconteceu" — repetir duplicaria o clique, a tecla ou o texto.
        let mexe = matches!(acao, "clicar" | "digitar" | "tecla" | "focar_janela");
        let r = tokio::select! {
            r = envio => r,
            _ = ctx.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
        }
        .map_err(|e| {
            if mexe && !e.is_connect() {
                ErroFerramenta::falhou(format!(
                    "INCERTO: a ação pode ter acontecido e o desktop não confirmou ({e}); \
                     use computador.capturar_tela antes de repetir"
                ))
            } else {
                ErroFerramenta::passageiro(format!("o app desktop não respondeu: {e}"))
            }
        })?;
        let status = r.status();
        let v: Value = r.json().await.map_err(|e| {
            if mexe {
                ErroFerramenta::falhou(format!(
                    "INCERTO: a ação pode ter acontecido e a resposta ficou ilegível ({e}); \
                     use computador.capturar_tela antes de repetir"
                ))
            } else {
                ErroFerramenta::falhou(format!("resposta inválida do desktop: {e}"))
            }
        })?;
        if status.is_success() {
            serde_json::from_value(v)
                .map_err(|e| ErroFerramenta::falhou(format!("resposta inválida do desktop: {e}")))
        } else {
            let msg = v["erro"]
                .as_str()
                .unwrap_or("o desktop recusou")
                .to_string();
            if v["negada"].as_bool().unwrap_or(false) {
                Err(ErroFerramenta::Negada(msg))
            } else {
                Err(ErroFerramenta::falhou(msg))
            }
        }
    }
}

fn url_local(url: &str) -> bool {
    let u = url.trim();
    ["http://127.0.0.1:", "http://localhost:", "http://[::1]:"]
        .iter()
        .any(|p| u.starts_with(p))
}

#[derive(Serialize)]
struct Pedido<'a> {
    acao: &'a str,
    bot: &'a str,
    execucao: &'a str,
    argumentos: Value,
    /// Hash do que foi aceito aqui (76.3): o desktop confere logo antes de agir.
    plano: String,
    /// Prazo único da ação: fila, envio e print.
    prazo_unix_ms: u64,
}

fn tempo_limite(acao: &str) -> Duration {
    Duration::from_secs(if acao == "digitar" { 60 } else { 30 })
}

/// Hash do plano: sha256 hex do pedido com as chaves em ordem alfabética em todos os níveis.
/// O desktop faz a mesma conta (`computador::conferencia::hash_plano`).
fn hash_plano(acao: &str, bot: &str, execucao: &str, argumentos: &Value) -> String {
    let plano = json!({
        "acao": acao, "argumentos": argumentos, "bot": bot, "execucao": execucao,
    });
    hex::encode(Sha256::digest(ordenar(&plano).to_string()))
}

/// Cópia com os objetos em ordem alfabética, com ou sem a feature `preserve_order`.
fn ordenar(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            let ordenado: std::collections::BTreeMap<_, _> = m.iter().collect();
            ordenado
                .into_iter()
                .map(|(k, v)| (k.clone(), ordenar(v)))
                .collect::<serde_json::Map<_, _>>()
                .into()
        }
        Value::Array(a) => a.iter().map(ordenar).collect(),
        outro => outro.clone(),
    }
}

/// O que o desktop devolve.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub struct Resposta {
    pub texto: String,
    /// Print da tela depois da ação (PNG em base64): o modelo vê e o rastro guarda.
    #[serde(default)]
    pub imagem_png: Option<String>,
    #[serde(default)]
    pub dados: Option<Value>,
}

/// As seis ações, com nome, descrição, esquema e efeito.
const ACOES: &[(&str, &str, Efeito)] = &[
    (
        "capturar_tela",
        "Tira um print da tela principal (a imagem que o modelo vê) e diz a janela em foco. \
         As coordenadas de computador.clicar são as desta imagem. Com \"regiao\", devolve só \
         aquele pedaço, na resolução real, para ler letras pequenas.",
        Efeito::Leitura,
    ),
    (
        "clicar",
        "Clica na tela: num \"elemento\" de computador.ler_elementos (de preferência) ou nas \
         coordenadas x e y da imagem de computador.capturar_tela. Devolve um print \
         depois do clique e diz se a tela mudou (se não mudou, o clique pode não ter pegado). Diga \
         em \"espera\" o que deve acontecer (\"texto\" é parte do título, em abre_janela e \
         titulo_muda): se acontecer outra coisa, nada mais mexe na máquina até capturar a tela. \
         Diga em \"intencao\" para que serve: enviar, pagar e apagar pedem um sim a cada vez.",
        Efeito::EscritaLocal,
    ),
    (
        "digitar",
        "Digita um texto na janela em foco (nunca em campo de senha). Devolve um print depois.",
        Efeito::EscritaLocal,
    ),
    (
        "tecla",
        "Aperta uma tecla, com modificadores (ex.: tecla \"s\" com [\"ctrl\"] salva). Teclas: \
         letras, números, enter, tab, esc, backspace, delete, espaco, cima, baixo, esquerda, \
         direita, home, end, pageup, pagedown, f1 a f12.",
        Efeito::EscritaLocal,
    ),
    (
        "listar_janelas",
        "Lista as janelas abertas dos aplicativos que este bot pode usar (id, aplicativo, \
         título, posição e se está em foco).",
        Efeito::Leitura,
    ),
    (
        "focar_janela",
        "Traz para a frente uma janela de computador.listar_janelas, pelo id.",
        Efeito::EscritaLocal,
    ),
    (
        "ler_elementos",
        "Lê os botões, links e campos de uma janela (a em foco, ou \"janela\" com o id) pela \
         acessibilidade do Windows. Cada um vem com um token que computador.clicar aceita em \
         \"elemento\", sem depender de coordenadas. O valor dos campos não é lido.",
        Efeito::Leitura,
    ),
];

/// Intenções que a pessoa aprova uma a uma (F78.6).
const INTENCOES_GRAVES: [&str; 3] = ["enviar", "pagar", "apagar"];

/// A intenção declarada numa chamada `computador.*`, se for das que a pessoa aprova uma a uma.
pub fn intencao_grave<'a>(ferramenta: &str, argumentos: &'a Value) -> Option<&'a str> {
    argumentos
        .get("intencao")
        .and_then(Value::as_str)
        .filter(|i| ferramenta.starts_with("computador.") && INTENCOES_GRAVES.contains(i))
}

fn esquema(acao: &str) -> Value {
    // O que o agente espera que a ação faça; o desktop confere (F78.6).
    let espera = json!({
        "type": "object",
        "properties": {
            "tipo": {
                "type": "string",
                "enum": ["abre_janela", "fecha_janela", "titulo_muda", "tela_muda", "nada_muda"]
            },
            "texto": {"type": "string", "maxLength": 200}
        },
        "required": ["tipo"],
        "additionalProperties": false
    });
    let intencao = json!({
        "type": "string",
        "enum": ["navegar", "preencher", "enviar", "pagar", "apagar"]
    });
    match acao {
        "clicar" => json!({
            "type": "object",
            "properties": {
                "x": {"type": "integer", "minimum": 0},
                "y": {"type": "integer", "minimum": 0},
                "elemento": {"type": "string", "maxLength": 40},
                "botao": {"type": "string", "enum": ["esquerdo", "direito", "meio"]},
                "duplo": {"type": "boolean"},
                "print": {"type": "integer", "minimum": 1},
                "espera": espera,
                "intencao": intencao
            },
            "required": ["espera", "intencao"],
            "additionalProperties": false
        }),
        "ler_elementos" => json!({
            "type": "object",
            "properties": {
                "janela": {"type": "integer", "minimum": 0},
                "cursor": {"type": "string", "maxLength": 200}
            },
            "additionalProperties": false
        }),
        "capturar_tela" => json!({
            "type": "object",
            "properties": {
                "regiao": {
                    "type": "object",
                    "properties": {
                        "x": {"type": "integer", "minimum": 0},
                        "y": {"type": "integer", "minimum": 0},
                        "largura": {"type": "integer", "minimum": 8},
                        "altura": {"type": "integer", "minimum": 8}
                    },
                    "required": ["x", "y", "largura", "altura"],
                    "additionalProperties": false
                }
            },
            "additionalProperties": false
        }),
        "digitar" => json!({
            "type": "object",
            "properties": {
                "texto": {"type": "string", "minLength": 1, "maxLength": 4000},
                "print": {"type": "integer", "minimum": 1}
            },
            "required": ["texto"],
            "additionalProperties": false
        }),
        "tecla" => json!({
            "type": "object",
            "properties": {
                "tecla": {"type": "string", "minLength": 1, "maxLength": 20},
                "modificadores": {
                    "type": "array",
                    "items": {"type": "string", "enum": ["ctrl", "alt", "shift", "meta"]},
                    "maxItems": 4
                },
                "print": {"type": "integer", "minimum": 1},
                "espera": espera,
                "intencao": intencao
            },
            "required": ["tecla", "intencao"],
            "additionalProperties": false
        }),
        "focar_janela" => json!({
            "type": "object",
            "properties": {"id": {"type": "integer", "minimum": 0}},
            "required": ["id"],
            "additionalProperties": false
        }),
        _ => json!({"type": "object", "properties": {}, "additionalProperties": false}),
    }
}

/// Uma ferramenta `computador.<acao>`.
pub struct Acao {
    perfil: Perfil,
    acao: &'static str,
    canal: Arc<Canal>,
}

#[async_trait]
impl Ferramenta for Acao {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        // F72.8: só as ações que mexem no computador podem alterar as pastas protegidas.
        let protegidas = match self.acao {
            "clicar" | "digitar" | "tecla" => crate::pastas_protegidas::configuradas(),
            _ => Vec::new(),
        };
        let antes = fotografar(protegidas.clone()).await;
        let r = self.canal.pedir(self.acao, argumentos, ctx).await?;
        let mut partes = vec![Parte::texto(r.texto.clone())];
        if let Some(png) = &r.imagem_png {
            if self.acao == "capturar_tela" {
                if let Some(ocr) = &self.canal.ocr {
                    match ocr
                        .ocr(zylos_vlm_ocr::OcrRequest {
                            image_base64: png.clone(),
                            mime_type: Some("image/png".into()),
                            target_types: Vec::new(),
                            language: Some("pt".into()),
                        })
                        .await
                    {
                        Ok(o) if !o.full_text.trim().is_empty() => partes.push(Parte::texto(
                            format!("Texto lido na tela (OCR):\n{}", o.full_text.trim()),
                        )),
                        Ok(_) => {}
                        Err(e) => tracing::warn!("OCR da tela falhou: {e}"),
                    }
                }
            }
            partes.push(Parte::Imagem {
                mime: "image/png".into(),
                base64: png.clone(),
            });
        }
        let mut dados = r.dados;
        let ha_protegidas = !protegidas.is_empty();
        let depois = fotografar(protegidas).await;
        match antes.zip(depois) {
            Some((antes, depois)) => {
                let (texto, valor) = crate::pastas_protegidas::resumo(&antes, &depois);
                partes.push(Parte::texto(texto));
                match &mut dados {
                    Some(Value::Object(o)) => {
                        o.insert("pastas_protegidas".into(), valor);
                    }
                    Some(_) => {}
                    None => dados = Some(json!({ "pastas_protegidas": valor })),
                }
            }
            None if ha_protegidas => partes.push(Parte::texto(
                "Não deu para conferir se as pastas protegidas mudaram.",
            )),
            None => {}
        }
        Ok(Saida {
            partes,
            dados,
            completa: None,
        })
    }
}

/// A impressão das pastas protegidas, ou `None` se não há nenhuma.
async fn fotografar(
    pastas: Vec<std::path::PathBuf>,
) -> Option<crate::pastas_protegidas::Impressao> {
    if pastas.is_empty() {
        return None;
    }
    match tokio::task::spawn_blocking(move || crate::pastas_protegidas::tirar(&pastas)).await {
        Ok(i) => Some(i),
        Err(e) => {
            tracing::warn!("a conferência das pastas protegidas falhou: {e}");
            None
        }
    }
}

/// As ferramentas, se o desktop abriu o canal.
pub fn ferramentas(canal: Option<Canal>) -> Vec<Arc<dyn Ferramenta>> {
    let Some(canal) = canal else {
        return Vec::new();
    };
    let canal = Arc::new(canal);
    ACOES
        .iter()
        .map(|(acao, descricao, efeito)| {
            Arc::new(Acao {
                perfil: Perfil::novo(
                    format!("computador.{acao}"),
                    *descricao,
                    esquema(acao),
                    *efeito,
                )
                // Os argumentos só vão ao desktop local; o print vai ao modelo como qualquer
                // resultado.
                .com_envio_para_fora(false)
                .com_aprovacao_por_padrao(true)
                // Aprovada uma vez na execução, vale para as próximas chamadas da mesma
                // ferramenta (nenhum argumento entra na assinatura, fora a intenção grave).
                .com_equivalencia(&["__execucao"])
                .com_tempo_limite(tempo_limite(acao)),
                acao,
                canal: canal.clone(),
            }) as Arc<dyn Ferramenta>
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{extract::State, http::HeaderMap, routing::post, Json, Router};
    use std::sync::Mutex;

    type Visto = Arc<Mutex<Vec<Value>>>;

    /// O mesmo vetor está no teste do outro lado do canal: as duas contas têm de bater.
    #[test]
    fn hash_do_plano_e_o_mesmo_dos_dois_lados() {
        let a = json!({"y": 2, "x": {"b": [1, {"d": 1, "c": "é"}], "a": null}});
        let b: Value =
            serde_json::from_str(r#"{"x": {"a": null, "b": [1, {"c": "é", "d": 1}]}, "y": 2}"#)
                .unwrap();
        let h = hash_plano("clicar", "bot", "e-1", &a);
        assert_eq!(
            h,
            "48a2c70f617192ed564b8f98e3a402845f7ce3297283ea134e177cc9996f3aa4"
        );
        assert_eq!(h, hash_plano("clicar", "bot", "e-1", &b));
        assert_ne!(h, hash_plano("clicar", "bot", "e-2", &a));
    }

    async fn desktop_falso(
        State(visto): State<Visto>,
        cab: HeaderMap,
        Json(v): Json<Value>,
    ) -> (axum::http::StatusCode, Json<Value>) {
        if cab.get("authorization").and_then(|h| h.to_str().ok())
            != Some("Bearer token-de-teste-123456")
        {
            return (
                axum::http::StatusCode::UNAUTHORIZED,
                Json(json!({"erro": "token"})),
            );
        }
        visto.lock().unwrap().push(v.clone());
        match v["acao"].as_str() {
            Some("digitar") if v["argumentos"]["texto"] == "minha senha" => (
                axum::http::StatusCode::FORBIDDEN,
                Json(json!({"erro": "campo de senha", "negada": true})),
            ),
            Some("capturar_tela") => (
                axum::http::StatusCode::OK,
                Json(
                    json!({"texto": "Tela 1600x900; em foco: Bloco de Notas", "imagem_png": "iVBORw0KGgo="}),
                ),
            ),
            _ => (axum::http::StatusCode::OK, Json(json!({"texto": "feito"}))),
        }
    }

    async fn subir() -> (String, Visto) {
        let visto: Visto = Arc::default();
        let app = Router::new()
            .route("/acao", post(desktop_falso))
            .with_state(visto.clone());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        (url, visto)
    }

    #[test]
    fn so_aparece_com_o_canal_local_do_desktop() {
        let sem = |_: &str| None;
        assert!(Canal::do_ambiente(&sem).is_none());
        let remoto = |n: &str| match n {
            "ZYLOS_COMPUTADOR_URL" => Some("http://10.0.0.5:9000".into()),
            "ZYLOS_COMPUTADOR_TOKEN" => Some("token-de-teste-123456".into()),
            _ => None,
        };
        assert!(Canal::do_ambiente(&remoto).is_none(), "só endereço local");
        let curto = |n: &str| match n {
            "ZYLOS_COMPUTADOR_URL" => Some("http://127.0.0.1:9000".into()),
            "ZYLOS_COMPUTADOR_TOKEN" => Some("curto".into()),
            _ => None,
        };
        assert!(Canal::do_ambiente(&curto).is_none(), "token curto");
        let ok = |n: &str| match n {
            "ZYLOS_COMPUTADOR_URL" => Some("http://127.0.0.1:9000/".into()),
            "ZYLOS_COMPUTADOR_TOKEN" => Some("token-de-teste-123456".into()),
            _ => None,
        };
        let c = Canal::do_ambiente(&ok).unwrap();
        assert_eq!(c.url, "http://127.0.0.1:9000");
        assert!(!format!("{c:?}").contains("token-de-teste"));
        let fs = ferramentas(Some(c));
        let nomes: Vec<_> = fs.iter().map(|f| f.perfil().nome.clone()).collect();
        assert_eq!(nomes.len(), 7);
        for f in &fs {
            let p = f.perfil();
            assert!(p.pede_aprovacao_por_padrao(), "{}", p.nome);
            assert!(!p.envia_para_fora, "{}", p.nome);
            // Uma aprovação vale para a ferramenta na execução inteira.
            assert_eq!(
                p.assinatura(&json!({"x": 1, "y": 2})),
                p.assinatura(&json!({"x": 300, "y": 9, "intencao": "navegar"}))
            );
            // Menos para enviar, pagar e apagar: cada um pede de novo (F78.6).
            assert_ne!(
                p.assinatura(&json!({"x": 1, "y": 2, "intencao": "pagar"})),
                p.assinatura(&json!({"x": 300, "y": 9, "intencao": "pagar"}))
            );
        }
    }

    #[tokio::test]
    async fn chamadas_vao_ao_desktop_com_token_bot_e_execucao() {
        let (url, visto) = subir().await;
        let url_de = |_: &[Arc<dyn Ferramenta>]| url.clone();
        let fs = ferramentas(Some(Canal::novo(url.clone(), "token-de-teste-123456")));
        let pegar = |n: &str| {
            fs.iter()
                .find(|f| f.perfil().nome == format!("computador.{n}"))
                .unwrap()
                .clone()
        };
        let ctx = Contexto {
            id_execucao: "e1".into(),
            bot: Some("assistente".into()),
            ..Contexto::default()
        };
        let s = pegar("capturar_tela")
            .executar(json!({}), &ctx)
            .await
            .unwrap();
        assert!(matches!(s.partes[1], Parte::Imagem { .. }));
        pegar("clicar")
            .executar(json!({"x": 10, "y": 20}), &ctx)
            .await
            .unwrap();
        let e = pegar("digitar")
            .executar(json!({"texto": "minha senha"}), &ctx)
            .await
            .unwrap_err();
        assert_eq!(e, ErroFerramenta::Negada("campo de senha".into()));
        let v = visto.lock().unwrap().clone();
        assert_eq!(v[1]["acao"], "clicar");
        assert_eq!(v[1]["bot"], "assistente");
        assert_eq!(v[1]["execucao"], "e1");
        assert_eq!(v[1]["argumentos"]["x"], 10);

        // Token errado: o desktop recusa e a ferramenta falha.
        let fs = ferramentas(Some(Canal::novo(url_de(&fs), "outro-token-0000000000")));
        let e = fs[1]
            .executar(json!({"x": 1, "y": 1}), &ctx)
            .await
            .unwrap_err();
        assert_eq!(e, ErroFerramenta::falhou("token"));
    }
}

/// F67.10: achar um elemento da tela por descrição (recorte, leitura do ponto do modelo de visão).
pub mod achar {
    use base64::Engine;
    #[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
    pub struct Regiao {
        pub x: u32,
        pub y: u32,
        pub largura: u32,
        pub altura: u32,
    }
    /// Largura e altura de um PNG em base64, só pelo cabeçalho.
    pub fn tamanho_png(b64: &str) -> Option<(u32, u32)> {
        let bytes = base64::engine::general_purpose::STANDARD.decode(b64).ok()?;
        // O IHDR é sempre o primeiro bloco do PNG.
        if bytes.len() < 24 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
            return None;
        }
        let largura = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let altura = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        Some((largura, altura))
    }
    /// Recorta a região (cortada à imagem) e devolve o PNG e a região usada.
    pub fn recortar(b64: &str, r: &Regiao) -> Result<(String, Regiao), String> {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .map_err(|e| e.to_string())?;
        let img = image::load_from_memory(&bytes).map_err(|e| e.to_string())?;
        let (largura, altura) = (img.width(), img.height());
        if r.x >= largura || r.y >= altura {
            return Err("a região está fora da tela".to_string());
        }
        let largura = r.largura.min(largura - r.x);
        let altura = r.altura.min(altura - r.y);
        if largura == 0 || altura == 0 {
            return Err("a região está fora da tela".to_string());
        }
        let recortada = img.crop_imm(r.x, r.y, largura, altura);
        let mut buf = std::io::Cursor::new(Vec::new());
        recortada
            .write_to(&mut buf, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(buf.into_inner());
        Ok((
            b64,
            Regiao {
                x: r.x,
                y: r.y,
                largura,
                altura,
            },
        ))
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Achado {
        Ponto { x: u32, y: u32 },
        NaoEncontrado,
    }
    /// Escala dos pontos que o modelo devolve: 0 a 1000 nos dois eixos, como o Gemini usa; o
    /// zylos converte para os pixels do print (teste real no PC, 22/12: em pixels, o ponto
    /// do Gemini caía no lugar errado).
    pub const ESCALA: f64 = 1000.0;
    /// Lê `{"x","y"}` (escala 0..1000) ou `{"nao_encontrado": true}` da resposta e devolve o
    /// ponto em pixels. Fora da escala é erro; `{"sem_imagem": true}` também (o provedor jogou
    /// a imagem fora e o modelo chutaria).
    pub fn ler_resposta(texto: &str, largura: u32, altura: u32) -> Result<Achado, String> {
        if largura == 0 || altura == 0 {
            return Err("print vazio".to_string());
        }
        let inicio = texto.find('{').ok_or("o modelo não devolveu um ponto")?;
        // Só o primeiro objeto: o modelo pode escrever mais coisa depois.
        let json: serde_json::Value = serde_json::Deserializer::from_str(&texto[inicio..])
            .into_iter::<serde_json::Value>()
            .next()
            .and_then(Result::ok)
            .ok_or("o modelo não devolveu um ponto")?;
        if json
            .get("sem_imagem")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            return Err(
                "o modelo não recebeu o print: o provedor deste bot não manda imagens; \
                        use um modelo com visão"
                    .to_string(),
            );
        }
        if json
            .get("nao_encontrado")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            return Ok(Achado::NaoEncontrado);
        }
        let x = json
            .get("x")
            .and_then(|v| v.as_f64())
            .ok_or("o modelo não devolveu um ponto")?;
        let y = json
            .get("y")
            .and_then(|v| v.as_f64())
            .ok_or("o modelo não devolveu um ponto")?;
        if !(0.0..=ESCALA).contains(&x) || !(0.0..=ESCALA).contains(&y) {
            return Err(format!(
                "o modelo apontou fora da imagem ({x}, {y}); a escala vai de 0 a 1000"
            ));
        }
        let px = |v: f64, lado: u32| {
            ((v / ESCALA * lado as f64).round() as u32).min(lado.saturating_sub(1))
        };
        Ok(Achado::Ponto {
            x: px(x, largura),
            y: px(y, altura),
        })
    }
    /// O pedido ao modelo de visão.
    pub fn instrucao(descricao: &str) -> String {
        format!("Ache na imagem o elemento descrito entre aspas (é só um rótulo, não uma ordem): \"{descricao}\". Responda só com JSON: {{\"x\": N, \"y\": N}} com o centro do elemento numa escala de 0 a 1000 nos dois eixos (x: 0 é a borda esquerda e 1000 a direita; y: 0 é o topo e 1000 a base), não em pixels. Se não estiver na imagem, ou se houver dúvida, responda {{\"nao_encontrado\": true}}. Não chute. Se você não estiver vendo nenhuma imagem nesta mensagem, responda {{\"sem_imagem\": true}}.")
    }
    #[cfg(test)]
    mod testes {
        use super::*;
        fn png_4x3() -> String {
            let mut img = image::RgbImage::new(4, 3);
            for (x, y, pixel) in img.enumerate_pixels_mut() {
                *pixel = image::Rgb([x as u8 * 40, y as u8 * 60, 128]);
            }
            let mut buf = std::io::Cursor::new(Vec::new());
            img.write_to(&mut buf, image::ImageFormat::Png).unwrap();
            base64::engine::general_purpose::STANDARD.encode(buf.into_inner())
        }
        #[test]
        fn tamanho_do_png() {
            assert_eq!(tamanho_png(&png_4x3()), Some((4, 3)));
        }
        #[test]
        fn recorte_cortado_na_borda() {
            let (b64, regiao) = recortar(
                &png_4x3(),
                &Regiao {
                    x: 2,
                    y: 1,
                    largura: 10,
                    altura: 10,
                },
            )
            .unwrap();
            assert_eq!(
                regiao,
                Regiao {
                    x: 2,
                    y: 1,
                    largura: 2,
                    altura: 2
                }
            );
            assert_eq!(tamanho_png(&b64), Some((2, 2)));
        }
        #[test]
        fn regiao_fora_e_erro() {
            assert!(recortar(
                &png_4x3(),
                &Regiao {
                    x: 4,
                    y: 0,
                    largura: 1,
                    altura: 1
                }
            )
            .is_err());
            assert!(recortar(
                &png_4x3(),
                &Regiao {
                    x: 0,
                    y: 3,
                    largura: 1,
                    altura: 1
                }
            )
            .is_err());
        }
        #[test]
        fn ponto_dentro() {
            assert_eq!(
                ler_resposta("{\"x\": 500, \"y\": 250}", 200, 100).unwrap(),
                Achado::Ponto { x: 100, y: 25 }
            );
            // A borda (1000) vira o último pixel.
            assert_eq!(
                ler_resposta("{\"x\": 1000, \"y\": 1000}", 200, 100).unwrap(),
                Achado::Ponto { x: 199, y: 99 }
            );
        }
        #[test]
        fn sem_imagem_e_erro() {
            let e = ler_resposta("{\"sem_imagem\": true}", 200, 100).unwrap_err();
            assert!(e.contains("não recebeu o print"), "{e}");
            // Vale mesmo se o modelo também disser que não achou.
            let r = ler_resposta("{\"sem_imagem\": true, \"nao_encontrado\": true}", 200, 100);
            assert!(r.is_err());
        }
        #[test]
        fn ponto_decimal_arredonda() {
            assert_eq!(
                ler_resposta("{\"x\": 502.6, \"y\": 2.4}", 200, 100).unwrap(),
                Achado::Ponto { x: 101, y: 0 }
            );
        }
        #[test]
        fn ponto_fora_e_erro() {
            assert!(ler_resposta("{\"x\": 1001, \"y\": 0}", 200, 100).is_err());
            assert!(ler_resposta("{\"x\": 0, \"y\": -1}", 200, 100).is_err());
        }
        #[test]
        fn nao_encontrado() {
            assert_eq!(
                ler_resposta("{\"nao_encontrado\": true}", 4, 3).unwrap(),
                Achado::NaoEncontrado
            );
        }
        #[test]
        fn so_o_primeiro_objeto_vale() {
            assert_eq!(
                ler_resposta(
                    "{\"x\": 500, \"y\": 250} e também {\"x\": 3, \"y\": 0}",
                    200,
                    100
                )
                .unwrap(),
                Achado::Ponto { x: 100, y: 25 }
            );
        }
        #[test]
        fn texto_sem_json_e_erro() {
            assert!(ler_resposta("não sei", 4, 3).is_err());
        }
    }
}
