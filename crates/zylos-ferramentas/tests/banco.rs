//! 93.6: contas e extrato contra uma Pluggy simulada.

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{Method, StatusCode, Uri};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::net::TcpListener;
use zylos_ferramentas::banco::{ferramenta, Pluggy};
use zylos_ferramentas::http::{OpcoesHttp, Segredos};
use zylos_ferramentas::{Contexto, Ferramenta};

#[derive(Clone)]
struct Servidor {
    pedidos: Arc<Mutex<Vec<String>>>,
    situacao: &'static str,
}

async fn responder(
    State(s): State<Servidor>,
    metodo: Method,
    uri: Uri,
    corpo: String,
) -> (StatusCode, Json<Value>) {
    s.pedidos.lock().unwrap().push(format!("{metodo} {uri}"));
    let v = match uri.path() {
        "/auth" => {
            let v: Value = serde_json::from_str(&corpo).unwrap();
            assert_eq!(
                v,
                json!({ "clientId": "cliente", "clientSecret": "segredo" })
            );
            json!({ "apiKey": "chave" })
        }
        "/items/item-1" => json!({
            "status": s.situacao, "lastUpdatedAt": "2026-12-20T10:00:00Z",
            "connector": { "name": "Banco Simulado" },
        }),
        "/accounts" => json!({ "results": [
            { "id": "c1", "type": "BANK", "number": "0001/12345-0", "name": "Conta corrente",
              "balance": 1209.5, "taxNumber": "333.333.333-33", "owner": "Maria da Silva", "currencyCode": "BRL" },
            { "id": "c2", "type": "CREDIT", "number": "2345", "name": "Cartão",
              "balance": 300.1, "owner": "Maria da Silva", "currencyCode": "BRL" },
        ] }),
        "/v2/transactions" if uri.query().unwrap().contains("after=2") => json!({ "results": [
            { "date": "2026-12-02T03:00:00Z", "description": "TED de MARIA DA SILVA", "amount": 0.2, "currencyCode": "BRL" },
        ], "next": null }),
        "/v2/transactions" if uri.query().unwrap().contains("accountId=c2") => json!({ "results": [
            { "date": "2026-12-01", "description": "Livraria", "amount": 59.9, "currencyCode": "BRL", "category": "Livros" },
        ], "next": null }),
        "/v2/transactions" => json!({ "results": [
            { "date": "2026-12-01", "description": "Pix 33333333333 Mercado", "amount": -212.45, "currencyCode": "BRL", "category": "Mercado" },
            { "date": "2026-12-01", "description": "Rendimento", "amount": 0.1, "currencyCode": "BRL" },
        ], "next": "https://api.pluggy.ai/v2/transactions?accountId=c1&after=2" }),
        _ => return (StatusCode::NOT_FOUND, Json(json!({}))),
    };
    (StatusCode::OK, Json(v))
}

struct Mesa {
    servidor: Servidor,
    banco: Arc<dyn Ferramenta>,
}

impl Mesa {
    async fn nova(situacao: &'static str) -> Self {
        let porta = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let api = format!("http://{}", porta.local_addr().unwrap());
        let servidor = Servidor {
            pedidos: Arc::default(),
            situacao,
        };
        let app = Router::new()
            .fallback(responder)
            .with_state(servidor.clone());
        tokio::spawn(async move { axum::serve(porta, app).await });
        let rede = OpcoesHttp {
            permitir_privados: true,
            ..Default::default()
        };
        Mesa {
            servidor,
            banco: ferramenta(Pluggy { api, rede }),
        }
    }

    /// O que vai ao modelo e o que vai à tela.
    async fn rodar(&self, a: Value) -> (String, String) {
        let ctx = Contexto {
            segredos: Segredos::de_pares(&[
                ("PLUGGY_CLIENT_ID", "cliente"),
                ("PLUGGY_CLIENT_SECRET", "segredo"),
                ("PLUGGY_CONEXOES", "item-1"),
            ]),
            ..Default::default()
        };
        let s = self.banco.executar(a, &ctx).await.unwrap();
        (format!("{:?}", s.partes), s.dados.unwrap().to_string())
    }
}

#[tokio::test]
async fn modelo_recebe_mascarado_e_a_tela_inteiro() {
    let m = Mesa::nova("UPDATED").await;
    let (contas, tela) = m.rodar(json!({ "o_que": "contas" })).await;
    assert!(
        contas.contains("Banco Simulado, Conta corrente final 3450: saldo R$ 1.209,50"),
        "{contas}"
    );
    assert!(
        tela.contains("0001/12345-0") && tela.contains("333.333.333-33"),
        "{tela}"
    );
    let (extrato, tela) = m.rodar(json!({ "o_que": "extrato", "conta": 1 })).await;
    assert!(
        extrato.contains("2026-12-01 -R$ 212,45 Pix ***.***.***-33 Mercado"),
        "{extrato}"
    );
    assert!(
        tela.contains("33333333333") && tela.contains("MARIA DA SILVA"),
        "{tela}"
    );
    for texto in [contas, extrato] {
        let t = texto.to_lowercase();
        assert!(
            !t.contains("maria") && !t.contains("12345") && !t.contains("33333"),
            "{t}"
        );
    }
}

#[tokio::test]
async fn resumo_bate_em_centavos_nas_duas_pontas() {
    let m = Mesa::nova("UPDATED").await;
    let (conta, _) = m.rodar(json!({ "o_que": "resumo", "conta": 1 })).await;
    assert!(conta.contains("Entrou R$ 0,30. Saiu R$ 212,45."), "{conta}");
    // No cartão, a compra vem positiva.
    let (cartao, _) = m.rodar(json!({ "o_que": "resumo", "conta": 2 })).await;
    assert!(
        cartao.contains("Entrou R$ 0,00. Saiu R$ 59,90."),
        "{cartao}"
    );
    assert!(cartao.contains("Livros: R$ 59,90"), "{cartao}");
}

#[tokio::test]
async fn o_unico_post_e_a_troca_da_chave() {
    let m = Mesa::nova("UPDATED").await;
    m.rodar(json!({ "o_que": "contas" })).await;
    m.rodar(json!({ "o_que": "extrato", "conta": 1 })).await;
    let pedidos = m.servidor.pedidos.lock().unwrap().clone();
    let posts: Vec<_> = pedidos.iter().filter(|p| !p.starts_with("GET")).collect();
    assert_eq!(posts, ["POST /auth"]);
    let codigo = include_str!("../src/banco.rs");
    assert_eq!(codigo.matches("Method::POST").count(), 1);
    assert!(!codigo.contains(".mudar(") && !codigo.contains("payment"));
}

#[tokio::test]
async fn ligacao_vencida_avisa() {
    let m = Mesa::nova("LOGIN_ERROR").await;
    let (t, _) = m.rodar(json!({ "o_que": "contas" })).await;
    assert!(
        t.contains("parou de atualizar") && t.contains("meu.pluggy.ai"),
        "{t}"
    );
}
