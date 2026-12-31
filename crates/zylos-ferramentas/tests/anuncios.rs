//! 93.20: campanhas contra uma Graph API simulada.

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::{Json, Router};
use serde_json::{json, Value};
use zylos_ferramentas::anuncios::{ferramentas, Enderecos};
use zylos_ferramentas::http::{OpcoesHttp, Segredos};
use zylos_ferramentas::{Contexto, Ferramenta};

type Campos = Vec<(String, String)>;

#[derive(Clone, Default)]
struct Servidor {
    pedidos: Arc<Mutex<Vec<(String, Campos)>>>,
    recusa: &'static str,
}

async fn responder(
    State(s): State<Servidor>,
    metodo: Method,
    uri: Uri,
    h: HeaderMap,
    corpo: String,
) -> (StatusCode, Json<Value>) {
    assert_eq!(h["authorization"], "Bearer token");
    let campos = url::form_urlencoded::parse(corpo.as_bytes())
        .into_owned()
        .collect();
    let caminho = uri.path().trim_start_matches('/').to_string();
    s.pedidos
        .lock()
        .unwrap()
        .push((format!("{metodo} {caminho}"), campos));
    if !s.recusa.is_empty() && caminho.ends_with(s.recusa) {
        let e = json!({ "error": { "code": 190, "message": "expirou" } });
        return (StatusCode::BAD_REQUEST, Json(e));
    }
    let v = match (metodo.as_str(), caminho.as_str()) {
        ("GET", "me/adaccounts") => json!({
            "data": [{ "id": "act_1", "currency": "BRL" }],
            "paging": { "next": "https://x/?access_token=token" },
        }),
        ("GET", "act_1") => json!({ "currency": "BRL" }),
        ("GET", "55") => {
            json!({ "name": "Verão", "daily_budget": "2500", "account_id": "1" })
        }
        ("POST", "55") => json!({ "success": true }),
        ("POST", "act_1/campaigns") => json!({ "id": "55" }),
        ("POST", _) => json!({ "id": "9" }),
        _ => return (StatusCode::NOT_FOUND, Json(json!({}))),
    };
    (StatusCode::OK, Json(v))
}

struct Mesa {
    servidor: Servidor,
    f: Vec<Arc<dyn Ferramenta>>,
}

impl Mesa {
    async fn nova(recusa: &'static str) -> Self {
        let servidor = Servidor {
            recusa,
            ..Default::default()
        };
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let api = format!("http://{}", l.local_addr().unwrap());
        let app = Router::new()
            .fallback(responder)
            .with_state(servidor.clone());
        tokio::spawn(async move { axum::serve(l, app).await });
        let rede = OpcoesHttp {
            permitir_privados: true,
            ..Default::default()
        };
        Mesa {
            servidor,
            f: ferramentas(Enderecos { api, rede }),
        }
    }

    fn ferramenta(&self, nome: &str) -> &Arc<dyn Ferramenta> {
        self.f.iter().find(|f| f.perfil().nome == nome).unwrap()
    }

    async fn rodar(&self, nome: &str, a: Value) -> Result<String, String> {
        let ctx = Contexto {
            segredos: Segredos::de_pares(&[("META_ANUNCIOS", "token")]),
            ..Default::default()
        };
        match self.ferramenta(nome).executar(a, &ctx).await {
            Ok(s) => Ok(format!("{:?} {:?}", s.partes, s.dados)),
            Err(e) => Err(e.to_string()),
        }
    }

    fn posts(&self) -> Vec<(String, Campos)> {
        let p = self.servidor.pedidos.lock().unwrap();
        p.iter()
            .filter(|p| p.0.starts_with("POST"))
            .cloned()
            .collect()
    }
}

fn nova_campanha() -> Value {
    json!({
        "conta": "act_1", "nome": "Verão", "objetivo": "alcance", "publicacao": "77_88",
        "verba_por_dia_centavos": 2500, "moeda": "BRL", "categoria": "nenhuma",
        "cidades": ["123"], "idade_de": 30,
    })
}

fn mudanca(acao: &str, verba: u64) -> Value {
    json!({ "campanha": "55", "nome": "Verão", "acao": acao, "verba_por_dia_centavos": verba, "moeda": "BRL" })
}

#[tokio::test]
async fn campanha_nasce_pausada_com_a_verba_e_o_publico() {
    let m = Mesa::nova("").await;
    let r = m
        .rodar("meta.criar_campanha", nova_campanha())
        .await
        .unwrap();
    assert!(
        r.contains("pausada (id 55)") && r.contains("R$ 25,00"),
        "{r}"
    );
    let posts = m.posts();
    let valor = |onde: &str, c: &str| {
        let (_, campos) = posts.iter().find(|p| p.0.ends_with(onde)).unwrap();
        campos.iter().find(|x| x.0 == c).unwrap().1.clone()
    };
    assert_eq!(valor("/campaigns", "status"), "PAUSED");
    assert_eq!(valor("/campaigns", "daily_budget"), "2500");
    assert_eq!(valor("/campaigns", "special_ad_categories"), "[]");
    assert_eq!(valor("/adsets", "campaign_id"), "55");
    assert_eq!(valor("/adsets", "promoted_object"), r#"{"page_id":"77"}"#);
    let publico: Value = serde_json::from_str(&valor("/adsets", "targeting")).unwrap();
    assert_eq!(
        publico,
        json!({
            "geo_locations": { "cities": [{ "key": "123" }] },
            "targeting_automation": { "advantage_audience": 0 },
            "age_min": 30, "age_max": 65,
        })
    );
    assert_eq!(valor("/adcreatives", "object_story_id"), "77_88");
}

#[tokio::test]
async fn o_que_a_meta_nao_aceita_nem_sai_do_computador() {
    let m = Mesa::nova("").await;
    for (campo, valor) in [
        ("categoria", json!("politica")),
        ("categoria", json!("emprego")), // com idade
        ("termina_em", json!("amanhã")),
        ("termina_em", json!("2020-01-01T00:00:00Z")),
        ("idade_ate", json!(20)),
    ] {
        let mut a = nova_campanha();
        a[campo] = valor;
        m.rodar("meta.criar_campanha", a).await.unwrap_err();
    }
    assert!(m.servidor.pedidos.lock().unwrap().is_empty());
}

#[tokio::test]
async fn falha_no_meio_diz_a_campanha_que_ficou() {
    let m = Mesa::nova("/adsets").await;
    let e = m
        .rodar("meta.criar_campanha", nova_campanha())
        .await
        .unwrap_err();
    assert!(
        e.contains("campanha 55 foi criada, pausada") && e.contains("META_ANUNCIOS venceu"),
        "{e}"
    );
}

#[tokio::test]
async fn ligar_e_mudar_a_verba_pedem_o_sim_com_o_valor() {
    let m = Mesa::nova("").await;
    let f = m.ferramenta("meta.mudar_campanha");
    assert!(f.perfil().aprovacao_obrigatoria);
    for (acao, verba, trecho) in [
        (
            "ligar",
            2500,
            "Ligar a campanha \"Verão\": passa a gastar até R$ 25,00",
        ),
        (
            "verba",
            10_005,
            "Mudar a verba da campanha \"Verão\" para R$ 100,05",
        ),
    ] {
        let a = mudanca(acao, verba);
        let pedido = f
            .aprovacao_pelo_alvo(&a, &Default::default())
            .await
            .unwrap();
        assert!(pedido.contains(trecho), "{pedido}");
        m.rodar("meta.mudar_campanha", a).await.unwrap();
    }
    m.rodar(
        "meta.mudar_campanha",
        json!({ "campanha": "55", "nome": "Verão", "acao": "pausar" }),
    )
    .await
    .unwrap();
    let campos: Vec<_> = m.posts().into_iter().map(|p| p.1[0].clone()).collect();
    let esperado = [
        ("status", "ACTIVE"),
        ("daily_budget", "10005"),
        ("status", "PAUSED"),
    ];
    assert_eq!(campos, esperado.map(|(k, v)| (k.into(), v.into())));
}

#[tokio::test]
async fn sim_dado_a_outro_valor_moeda_ou_nome_nao_vale() {
    let m = Mesa::nova("").await;
    let mut outra_moeda = mudanca("verba", 5000);
    outra_moeda["moeda"] = json!("USD");
    let mut outro_nome = mudanca("ligar", 2500);
    outro_nome["nome"] = json!("Inverno");
    for a in [mudanca("ligar", 1000), outra_moeda, outro_nome] {
        let e = m.rodar("meta.mudar_campanha", a).await.unwrap_err();
        assert!(e.contains("nada foi feito"), "{e}");
    }
    assert!(m.posts().is_empty());
}

#[tokio::test]
async fn ler_nao_mostra_o_token_da_pagina_seguinte() {
    let m = Mesa::nova("").await;
    let r = m
        .rodar("meta.anuncios", json!({ "o_que": "contas" }))
        .await
        .unwrap();
    assert!(r.contains("act_1") && r.contains("tem_mais"), "{r}");
    assert!(!r.contains("access_token"), "{r}");
}
