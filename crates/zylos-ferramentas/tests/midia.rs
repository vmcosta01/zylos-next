//! 93.1: criação de mídia contra um fal.ai simulado.

use std::sync::{Arc, Mutex};

use axum::extract::{Path as Rota, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::net::TcpListener;
use zylos_ferramentas::http::{OpcoesHttp, Segredos};
use zylos_ferramentas::midia::{self, fal::Fal, livro};
use zylos_ferramentas::{Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Saida};

#[derive(Clone)]
struct Servico {
    url: String,
    /// Onde o serviço diz que o estado do pedido está.
    estado_em: String,
    /// (rota, cabeçalho Authorization) de cada chamada, em ordem.
    chamadas: Arc<Mutex<Vec<(String, String)>>>,
}

impl Servico {
    fn anotar(&self, rota: &str, h: &HeaderMap) {
        let chave = h.get("authorization").and_then(|v| v.to_str().ok());
        self.chamadas
            .lock()
            .unwrap()
            .push((rota.into(), chave.unwrap_or_default().into()));
    }

    fn chaves(&self, rota: &str) -> Vec<String> {
        let c = self.chamadas.lock().unwrap();
        c.iter()
            .filter(|(r, _)| r == rota)
            .map(|(_, k)| k.clone())
            .collect()
    }
}

async fn preco(State(s): State<Servico>, h: HeaderMap, Json(p): Json<Value>) -> Json<Value> {
    s.anotar("preco", &h);
    let por_pedido = match p["items"][0]["endpoint_id"].as_str().unwrap() {
        "teste/incerto" => {
            json!({ "cost_subtotal": "0.300000000", "confidence": "approximate", "maximum": "1.200000000" })
        }
        "teste/sem-preco" => json!({ "cost_subtotal": null, "confidence": "unavailable" }),
        _ => json!({ "cost_subtotal": "0.400000000", "confidence": "exact" }),
    };
    Json(json!({
        "currency": "USD",
        "status": "complete",
        "items": [{ "status": "complete", "error": null, "per_request": por_pedido }]
    }))
}

async fn criar(
    State(s): State<Servico>,
    Rota(nome): Rota<String>,
    h: HeaderMap,
) -> (StatusCode, Json<Value>) {
    s.anotar("criar", &h);
    if nome == "recusado" {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "detail": "campo prompt" })),
        );
    }
    let Servico { url, estado_em, .. } = &s;
    let resposta = json!({
        "request_id": "req-1",
        "status_url": format!("{estado_em}/estado"),
        "response_url": format!("{url}/resultado"),
        "cancel_url": format!("{url}/cancelar"),
    });
    (StatusCode::OK, Json(resposta))
}

async fn estado(State(s): State<Servico>, h: HeaderMap) -> (StatusCode, Json<Value>) {
    s.anotar("estado", &h);
    match s.chaves("estado").len() {
        1 => (StatusCode::ACCEPTED, Json(json!({ "status": "IN_QUEUE" }))),
        _ => (StatusCode::OK, Json(json!({ "status": "COMPLETED" }))),
    }
}

async fn resultado(State(s): State<Servico>) -> Json<Value> {
    Json(json!({ "images": [
        { "url": format!("{}/arquivo", s.url) },
        { "url": format!("{}/sumiu.png", s.url) },
    ] }))
}

async fn arquivo(
    State(s): State<Servico>,
    h: HeaderMap,
) -> ([(&'static str, &'static str); 1], &'static str) {
    s.anotar("arquivo", &h);
    ([("content-type", "image/png")], "bytes")
}

async fn subir(estado_em: Option<&Servico>) -> Servico {
    let porta = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", porta.local_addr().unwrap());
    let s = Servico {
        estado_em: estado_em.map_or(url.clone(), |o| o.url.clone()),
        url,
        chamadas: Arc::default(),
    };
    let app = Router::new()
        .route("/v1/models/pricing/estimate", post(preco))
        .route("/teste/:nome", post(criar))
        .route("/estado", get(estado))
        .route("/resultado", get(resultado))
        .route("/arquivo", get(arquivo))
        .with_state(s.clone());
    tokio::spawn(async move { axum::serve(porta, app).await });
    s
}

struct Mesa {
    casa: tempfile::TempDir,
    servico: Servico,
    ferramentas: Vec<Arc<dyn Ferramenta>>,
}

impl Mesa {
    async fn nova() -> Self {
        Self::com(subir(None).await)
    }

    fn com(servico: Servico) -> Self {
        let casa = tempfile::tempdir().unwrap();
        let fal = Fal {
            api: servico.url.clone(),
            fila: servico.url.clone(),
            rede: OpcoesHttp {
                permitir_privados: true,
                ..Default::default()
            },
        };
        let ferramentas = midia::ferramentas(casa.path(), fal);
        Mesa {
            casa,
            servico,
            ferramentas,
        }
    }

    fn ctx(&self, bot: &str) -> Contexto {
        Contexto {
            pasta_trabalho: Some(self.casa.path().to_path_buf()),
            bot: Some(bot.into()),
            segredos: Segredos::de_pares(&[("FAL_KEY", "chave-de-teste")]),
            ..Default::default()
        }
    }

    fn achar(&self, nome: &str) -> &Arc<dyn Ferramenta> {
        self.ferramentas
            .iter()
            .find(|f| f.perfil().nome == nome)
            .unwrap()
    }

    async fn cotar(&self, ctx: &Contexto, modelo: &str) -> Saida {
        let a = json!({ "tipo": "imagem", "modelo": modelo, "entrada": { "prompt": "um gato" } });
        self.achar("midia.preco").executar(a, ctx).await.unwrap()
    }

    async fn criar(&self, ctx: &Contexto, cotacao: &Value) -> Result<Saida, ErroFerramenta> {
        let a = json!({ "cotacao": cotacao, "nome": "gato" });
        self.achar("midia.criar").executar(a, ctx).await
    }

    async fn cotar_e_criar(&self, bot: &str, modelo: &str) -> Result<Saida, ErroFerramenta> {
        let ctx = self.ctx(bot);
        let s = self.cotar(&ctx, modelo).await;
        self.criar(&ctx, &s.dados.unwrap()["cotacao"]).await
    }

    fn ler(&self, relativo: &str) -> Vec<u8> {
        std::fs::read(self.casa.path().join(relativo)).unwrap()
    }

    fn hoje(&self) -> livro::Dia {
        let l = livro::Livro::abrir(self.casa.path()).unwrap();
        l.dia("local", &livro::hoje()).unwrap()
    }
}

#[tokio::test]
async fn pedido_que_passaria_do_teto_nao_sai() {
    let m = Mesa::nova().await;
    // O teto de fábrica é US$ 1,00 e cada criação custa US$ 0,40, seja de que bot for.
    m.cotar_e_criar("bot-a", "teste/barato").await.unwrap();
    m.cotar_e_criar("bot-b", "teste/barato").await.unwrap();
    let e = m.cotar_e_criar("bot-c", "teste/barato").await.unwrap_err();
    assert!(
        matches!(&e, ErroFerramenta::Negada(t) if t.contains("US$ 0,80 de US$ 1,00")),
        "{e}"
    );
    assert_eq!(m.servico.chaves("criar").len(), 2);
}

#[tokio::test]
async fn preco_aproximado_conta_pelo_maximo() {
    let m = Mesa::nova().await;
    let e = m.cotar_e_criar("bot", "teste/incerto").await.unwrap_err();
    assert!(matches!(e, ErroFerramenta::Negada(_)));
    assert!(m.servico.chaves("criar").is_empty());
}

#[tokio::test]
async fn arquivo_fica_na_pasta_com_servico_pedido_e_custo() {
    let m = Mesa::nova().await;
    let s = m.cotar_e_criar("bot", "teste/barato").await.unwrap();
    let texto = format!("{:?}", s.partes);
    let salvos = s.dados.unwrap()["arquivos"].clone();
    assert_eq!(salvos.as_array().unwrap().len(), 1);
    let nome = salvos[0].as_str().unwrap();
    assert!(
        nome.starts_with("midia/gato-") && nome.ends_with(".png"),
        "{nome}"
    );
    assert_eq!(m.ler(nome), b"bytes");
    let ficha: Value = serde_json::from_slice(&m.ler(&format!("{nome}.json"))).unwrap();
    assert_eq!(ficha["servico"], "fal.ai");
    assert_eq!(ficha["modelo"], "teste/barato");
    assert_eq!(ficha["pedido"]["prompt"], "um gato");
    assert_eq!(ficha["custo_previsto_usd"], 0.4);
    // O que não baixou volta com o endereço: a pessoa já pagou por ele.
    assert!(texto.contains("/sumiu.png"), "{texto}");
}

#[tokio::test]
async fn sem_conseguir_gravar_o_endereco_volta() {
    let m = Mesa::nova().await;
    // Um arquivo no lugar da pasta "midia" impede qualquer gravação.
    std::fs::write(m.casa.path().join("midia"), "").unwrap();
    let s = m.cotar_e_criar("bot", "teste/barato").await.unwrap();
    let texto = format!("{:?}", s.partes);
    assert!(
        texto.contains(&format!("{}/arquivo", m.servico.url)),
        "{texto}"
    );
    assert_eq!(s.dados.unwrap()["arquivos"], json!([]));
}

#[tokio::test]
async fn sem_preco_sempre_pergunta_e_avisa() {
    let m = Mesa::nova().await;
    let p = m.achar("midia.criar").perfil();
    assert!(p.aprovacao_obrigatoria);
    // Só ação sem volta não aceita o sim que vale para a conversa toda.
    assert_eq!(p.efeito, Efeito::Irreversivel);
    let s = m.cotar(&m.ctx("bot"), "teste/sem-preco").await;
    let a = json!({ "cotacao": s.dados.unwrap()["cotacao"] });
    let motivo = m
        .achar("midia.criar")
        .aprovacao_pelo_alvo(&a, &Cancelamento::default())
        .await
        .unwrap();
    assert!(
        motivo.contains("preço desconhecido") && motivo.contains("qualquer valor"),
        "{motivo}"
    );
    assert!(motivo.contains("um gato"), "{motivo}");
}

#[tokio::test]
async fn recusa_do_servico_devolve_o_valor() {
    let m = Mesa::nova().await;
    let e = m.cotar_e_criar("bot", "teste/recusado").await.unwrap_err();
    assert!(e.to_string().contains("campo prompt"), "{e}");
    assert_eq!(m.hoje().gasto_usd, 0.0);
}

#[tokio::test]
async fn cotacao_vale_uma_vez_e_so_para_o_dono() {
    let m = Mesa::nova().await;
    let ctx = m.ctx("bot");
    let id = m.cotar(&ctx, "teste/barato").await.dados.unwrap()["cotacao"].clone();
    let outro = Contexto {
        tenant: Some("outro".into()),
        ..m.ctx("bot")
    };
    assert!(m.criar(&outro, &id).await.is_err());
    m.criar(&ctx, &id).await.unwrap();
    assert!(m.criar(&ctx, &id).await.is_err());
    assert_eq!(m.servico.chaves("criar").len(), 1);
}

#[tokio::test]
async fn chave_so_vai_ao_servico() {
    let m = Mesa::nova().await;
    m.cotar_e_criar("bot", "teste/barato").await.unwrap();
    for rota in ["preco", "criar", "estado"] {
        let chaves = m.servico.chaves(rota);
        assert!(
            !chaves.is_empty() && chaves.iter().all(|c| c == "Key chave-de-teste"),
            "{rota}"
        );
    }
    assert_eq!(m.servico.chaves("arquivo"), [""]);
}

/// O serviço manda consultar o estado em outro endereço: a chave não vai junto.
#[tokio::test(start_paused = true)]
async fn endereco_de_fora_nao_recebe_a_chave() {
    let fora = subir(None).await;
    let m = Mesa::com(subir(Some(&fora)).await);
    let e = m.cotar_e_criar("bot", "teste/barato").await.unwrap_err();
    assert!(e.to_string().contains("já pode ter sido cobrado"), "{e}");
    assert!(fora.chamadas.lock().unwrap().is_empty());
}
