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
use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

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
                .timeout(Duration::from_secs(60))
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

    async fn pedir(
        &self,
        acao: &str,
        argumentos: Value,
        ctx: &Contexto,
    ) -> Result<Resposta, ErroFerramenta> {
        let corpo = Pedido {
            acao,
            bot: ctx.bot.as_deref().unwrap_or(""),
            execucao: &ctx.id_execucao,
            argumentos,
        };
        let envio = self
            .http
            .post(format!("{}/acao", self.url))
            .bearer_auth(&self.token)
            .json(&corpo)
            .send();
        let r = tokio::select! {
            r = envio => r,
            _ = ctx.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
        }
        .map_err(|e| ErroFerramenta::passageiro(format!("o app desktop não respondeu: {e}")))?;
        let status = r.status();
        let v: Value = r
            .json()
            .await
            .map_err(|e| ErroFerramenta::falhou(format!("resposta inválida do desktop: {e}")))?;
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
         As coordenadas de computador.clicar são as desta imagem.",
        Efeito::Leitura,
    ),
    (
        "clicar",
        "Clica na tela, nas coordenadas da imagem de computador.capturar_tela. Devolve um print \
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
                "botao": {"type": "string", "enum": ["esquerdo", "direito", "meio"]},
                "duplo": {"type": "boolean"},
                "print": {"type": "integer", "minimum": 1},
                "espera": espera,
                "intencao": intencao
            },
            "required": ["x", "y", "espera", "intencao"],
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
        Ok(Saida {
            partes,
            dados: r.dados,
        })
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
            let tempo = if *acao == "digitar" { 60 } else { 30 };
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
                .com_tempo_limite(Duration::from_secs(tempo)),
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
        assert_eq!(nomes.len(), 6);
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
