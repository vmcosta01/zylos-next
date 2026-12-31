//! 93.9: buscar, tocar e montar lista contra um Spotify simulado.

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::{Json, Router};
use serde_json::{json, Value};
use zylos_ferramentas::http::OpcoesHttp;
use zylos_ferramentas::mcp_oauth::{self, Tokens};
use zylos_ferramentas::spotify::{ferramentas, Enderecos, LOGIN};
use zylos_ferramentas::{Contexto, Ferramenta};

type Pedidos = Arc<Mutex<Vec<(String, Value)>>>;

/// O lugar dos logins é uma variável do processo: um teste por vez.
static VEZ: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn spotify(
    State(pedidos): State<Pedidos>,
    metodo: Method,
    uri: Uri,
    h: HeaderMap,
    corpo: String,
) -> (StatusCode, Json<Value>) {
    let ok = |v| (StatusCode::OK, Json(v));
    if uri.path() == "/token" {
        return ok(json!({ "access_token": "novo", "expires_in": 3600 }));
    }
    if h["authorization"] != "Bearer novo" {
        return (StatusCode::UNAUTHORIZED, Json(json!({})));
    }
    let recusa = |status: StatusCode, motivo: &str| {
        let e = json!({ "status": status.as_u16(), "message": "recusado", "reason": motivo });
        (status, Json(json!({ "error": e })))
    };
    let v = serde_json::from_str(&corpo).unwrap_or(Value::Null);
    pedidos.lock().unwrap().push((format!("{metodo} {uri}"), v));
    match (metodo.as_str(), uri.path()) {
        ("GET", "/search") => ok(json!({ "tracks": { "items": [
            null,
            { "name": "Música", "uri": "spotify:track:abc123", "artists": [{ "name": "Artista" }], "album": { "name": "Álbum" } },
        ] } })),
        ("PUT", "/me/player/play") => ok(Value::Null),
        ("PUT", "/me/player/pause") => recusa(StatusCode::FORBIDDEN, "PREMIUM_REQUIRED"),
        ("POST", "/me/player/next") => recusa(StatusCode::NOT_FOUND, "NO_ACTIVE_DEVICE"),
        ("POST", "/me/playlists") => (StatusCode::CREATED, Json(json!({ "id": "criada" }))),
        ("POST", "/playlists/criada/items") => {
            (StatusCode::CREATED, Json(json!({ "snapshot_id": "s" })))
        }
        _ => recusa(StatusCode::BAD_REQUEST, ""),
    }
}

struct Cena {
    f: Vec<Arc<dyn Ferramenta>>,
    pedidos: Pedidos,
    _pasta: tempfile::TempDir,
    _vez: tokio::sync::MutexGuard<'static, ()>,
}

async fn cena() -> Cena {
    let vez = VEZ.lock().await;
    let pasta = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_MCP_OAUTH_DIR", pasta.path());
    let pedidos = Pedidos::default();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    let app = Router::new().fallback(spotify).with_state(pedidos.clone());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let tokens = Tokens {
        access_token: "velho".into(),
        refresh_token: Some("r".into()),
        expira_em: None,
        token_endpoint: format!("{base}/token"),
        client_id: "c".into(),
        client_secret: None,
        recurso: String::new(),
        escopo: None,
    };
    mcp_oauth::gravar(LOGIN, &tokens).unwrap();
    let f = ferramentas(Enderecos {
        api: base,
        rede: OpcoesHttp {
            permitir_privados: true,
            ..Default::default()
        },
    });
    Cena {
        f,
        pedidos,
        _pasta: pasta,
        _vez: vez,
    }
}

impl Cena {
    async fn rodar(&self, nome: &str, a: Value) -> Result<String, String> {
        let f = self.f.iter().find(|f| f.perfil().nome == nome).unwrap();
        match f.executar(a, &Contexto::default()).await {
            Ok(s) => Ok(format!("{:?}", s.partes)),
            Err(e) => Err(e.to_string()),
        }
    }

    fn pedidos(&self) -> Vec<(String, Value)> {
        self.pedidos.lock().unwrap().clone()
    }
}

#[tokio::test]
async fn buscar_e_tocar() {
    let c = cena().await;
    let r = c
        .rodar(
            "spotify.ler",
            json!({ "o_que": "busca", "busca": "música & cia" }),
        )
        .await
        .unwrap();
    assert!(
        r.contains("spotify:track:abc123") && r.contains("Artista"),
        "{r}"
    );
    for uri in ["spotify:track:abc123", "spotify:album:xyz"] {
        c.rodar(
            "spotify.tocar",
            json!({ "acao": "tocar", "uris": [uri], "aparelho": "sala" }),
        )
        .await
        .unwrap();
    }
    let p = c.pedidos();
    assert!(
        p[0].0.contains("m%C3%BAsica+%26+cia") && p[0].0.contains("type=track"),
        "{}",
        p[0].0
    );
    assert_eq!(p[1].0, "PUT /me/player/play?device_id=sala");
    assert_eq!(p[1].1, json!({ "uris": ["spotify:track:abc123"] }));
    assert_eq!(p[2].1, json!({ "context_uri": "spotify:album:xyz" }));
}

#[tokio::test]
async fn sem_premium_e_sem_aparelho_recebem_o_motivo() {
    let c = cena().await;
    let e = c
        .rodar("spotify.tocar", json!({ "acao": "pausar" }))
        .await
        .unwrap_err();
    assert!(e.contains("Premium"), "{e}");
    let e = c
        .rodar("spotify.tocar", json!({ "acao": "proxima" }))
        .await
        .unwrap_err();
    assert!(e.contains("abra o Spotify"), "{e}");
}

#[tokio::test]
async fn lista_nasce_privada_e_vai_em_partes_de_100() {
    let c = cena().await;
    let uris: Vec<String> = (0..150).map(|i| format!("spotify:track:{i}")).collect();
    c.rodar("spotify.lista", json!({ "nome": "Minha", "uris": uris }))
        .await
        .unwrap();
    let p = c.pedidos();
    assert_eq!(p[0].1, json!({ "name": "Minha", "public": false }));
    let lotes: Vec<_> = p[1..]
        .iter()
        .map(|x| x.1["uris"].as_array().unwrap().len())
        .collect();
    assert_eq!(lotes, [100, 50]);
    let e = c
        .rodar(
            "spotify.lista",
            json!({ "id": "outra", "uris": ["spotify:track:1"] }),
        )
        .await
        .unwrap_err();
    assert!(e.contains("a lista outra existe e recebeu 0 das 1"), "{e}");
}

#[tokio::test]
async fn mistura_que_nao_toca_nem_sai_do_computador() {
    let c = cena().await;
    for (nome, a) in [
        (
            "spotify.tocar",
            json!({ "acao": "tocar", "uris": ["spotify:track:1", "spotify:album:2"] }),
        ),
        ("spotify.tocar", json!({ "acao": "volume" })),
        (
            "spotify.lista",
            json!({ "nome": "Minha", "uris": ["spotify:album:2"] }),
        ),
    ] {
        c.rodar(nome, a).await.unwrap_err();
    }
    assert!(c.pedidos().is_empty());
}
