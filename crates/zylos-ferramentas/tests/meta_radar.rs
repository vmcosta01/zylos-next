//! `meta.radar` e `meta.balanco` (93.21, 93.24), contra uma Graph API imitada.

use axum::http::{HeaderMap, StatusCode, Uri};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::net::TcpListener;
use zylos_ferramentas::http::{OpcoesHttp, Segredos};
use zylos_ferramentas::meta::{
    self,
    graph::Meta,
    radar::{ordenar, Post},
};
use zylos_ferramentas::{Contexto, Saida};

async fn responder(uri: Uri, h: HeaderMap) -> (StatusCode, Json<Value>) {
    let q: std::collections::HashMap<String, String> =
        url::form_urlencoded::parse(uri.query().unwrap_or_default().as_bytes())
            .into_owned()
            .collect();
    let campos = q.get("fields").cloned().unwrap_or_default();
    let ok = |v: Value| (StatusCode::OK, Json(v));
    let erro = |codigo: i64| {
        let e = json!({ "error": { "message": "motivo da Meta", "code": codigo } });
        (StatusCode::BAD_REQUEST, Json(e))
    };
    let token = h["authorization"].to_str().unwrap();
    let rede = &uri.path()[..3];
    assert_eq!(
        token,
        if rede == "/ig" {
            "Bearer ig-segredo"
        } else {
            "Bearer fb-segredo"
        }
    );
    let pagina = json!({ "next": "https://x/?access_token=fb-segredo" });
    match uri.path() {
        "/fb/me" => ok(json!({ "instagram_business_account": { "id": "17" } })),
        "/fb/17" if campos.contains("username(pessoal)") => erro(110),
        "/fb/17" if campos.contains("username(limite)") => erro(4),
        "/fb/17" => {
            assert!(
                campos.starts_with("business_discovery.username(padaria.boa){"),
                "{campos}"
            );
            assert!(campos.contains("media.limit(8){"), "{campos}");
            ok(
                json!({ "business_discovery": { "media": { "paging": pagina, "data": [
                { "caption": "Pão de fermentação\nmais", "permalink": "https://i/1", "view_count": 300 },
                { "caption": "Bolo", "permalink": "https://i/2", "view_count": 100 },
                { "caption": "Café", "permalink": "https://i/3", "view_count": 50, "like_count": 7 },
                { "caption": "Foto", "permalink": "https://i/4" },
            ] } } }),
            )
        }
        "/semig/me" => ok(json!({ "id": "1" })),
        "/ig/me" => ok(json!({ "username": "minha", "account_type": "Business" })),
        "/ig/me/media" => ok(json!({ "paging": pagina, "data": [
            { "id": "r1", "caption": "Reel", "permalink": "https://i/r1", "media_product_type": "REELS" },
            { "id": "f1", "caption": "Foto", "permalink": "https://i/f1", "media_product_type": "FEED" },
            { "id": "ruim", "caption": "Antigo", "media_product_type": "FEED" },
        ] })),
        "/ig/r1/insights" => {
            assert!(q["metric"].contains("ig_reels_avg_watch_time"));
            ok(json!({ "data": [
                { "name": "views", "values": [{ "value": 900 }] },
                { "name": "reach", "values": [{ "value": 500 }] },
                { "name": "shares", "values": [{ "value": 10 }] },
            ] }))
        }
        "/ig/f1/insights" => {
            assert_eq!(q["metric"], "views,reach,shares,saved");
            ok(json!({ "data": [{ "name": "views", "values": [{ "value": 100 }] }] }))
        }
        _ => erro(100),
    }
}

async fn rodar(nome: &str, facebook: &str, a: Value) -> Result<Saida, String> {
    let porta = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", porta.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(porta, Router::new().fallback(responder)).await });
    let f = meta::ferramentas(Meta {
        instagram: format!("{url}/ig"),
        facebook: format!("{url}/{facebook}"),
        rede: OpcoesHttp {
            permitir_privados: true,
            ..Default::default()
        },
    });
    let ctx = Contexto {
        segredos: Segredos::de_pares(&[
            ("INSTAGRAM_TOKEN", "ig-segredo"),
            ("FACEBOOK_PAGINA_TOKEN", "fb-segredo"),
        ]),
        ..Default::default()
    };
    let f = f.iter().find(|f| f.perfil().nome == nome).unwrap();
    assert!(f.perfil().capacidades.conteudo_externo);
    let r = f.executar(a, &ctx).await.map_err(|e| e.to_string());
    assert!(!format!("{r:?}").contains("segredo"), "{r:?}");
    r
}

fn post(conta: &str, link: &str, n: Option<u64>) -> Post {
    Post {
        conta: conta.into(),
        link: link.into(),
        visualizacoes: n,
        ..Default::default()
    }
}

#[test]
fn a_ordem_e_pela_mediana_de_cada_conta() {
    let r = ordenar(vec![
        post("grande", "g1", Some(10_000)),
        post("grande", "g2", Some(30_000)),
        post("pequena", "p1", Some(10)),
        post("pequena", "p2", Some(20)),
        post("pequena", "p3", Some(100)),
        post("pequena", "p4", None),
        post("parada", "z", Some(0)),
    ]);
    let ordem: Vec<_> = r
        .itens
        .iter()
        .map(|i| (i.post.link.as_str(), i.vezes))
        .collect();
    assert_eq!(
        ordem,
        [
            ("p3", 5.0),
            ("g2", 1.5),
            ("p2", 1.0),
            ("g1", 0.5),
            ("p1", 0.5)
        ]
    );
    assert_eq!(r.sem_numero, 1);
    assert!(r
        .avisos
        .iter()
        .any(|a| a.contains("@parada tem mediana zero")));
    let oito = (0..8).map(|i| post("a", "l", Some(i + 1))).collect();
    assert!(ordenar(oito).avisos.is_empty());
}

#[tokio::test]
async fn radar_segue_sem_a_conta_recusada() {
    let a = json!({ "contas": ["pessoal", "padaria.boa"], "por_conta": 8 });
    let s = rodar("meta.radar", "fb", a).await.unwrap();
    let texto = format!("{:?}", s.partes);
    for t in [
        "3.0x, 300 visualizações, @padaria.boa: Pão de fermentação https://i/1",
        "sem o número de visualizações: 1",
        "@pessoal não pôde ser lida",
        "amostra pequena para falar do nicho",
        "anúncio pago",
    ] {
        assert!(texto.contains(t), "{t}: {texto}");
    }
    let d = s.dados.unwrap();
    assert_eq!(d["itens"][2]["numeros"], json!({ "like_count": 7 }));
    assert!(d["recusadas"]["pessoal"].is_string());
}

#[tokio::test]
async fn radar_para_no_limite_e_sem_instagram() {
    let com = |c: &str| json!({ "contas": [c], "por_conta": 8 });
    let e = rodar("meta.radar", "fb", com("limite")).await.unwrap_err();
    assert!(e.contains("limite de uso"), "{e}");
    let e = rodar("meta.radar", "semig", com("padaria.boa"))
        .await
        .unwrap_err();
    assert!(e.contains("não está ligada"), "{e}");
    let e = rodar("meta.radar", "fb", com("a){id}")).await.unwrap_err();
    assert!(e.contains("nome de usuário"), "{e}");
}

#[tokio::test]
async fn balanco_da_propria_conta() {
    let s = rodar("meta.balanco", "fb", json!({ "quantos": 8 }))
        .await
        .unwrap();
    let texto = format!("{:?}", s.partes);
    assert!(
        texto.contains("1.8x, 900 visualizações, @minha: Reel (20.0 compartilhamentos por mil"),
        "{texto}"
    );
    assert!(texto.contains("não deu os números de 1 posts"), "{texto}");
    // O que a Meta não deu não vira zero.
    assert_eq!(s.dados.unwrap()["itens"][1]["numeros"], json!({}));
}
