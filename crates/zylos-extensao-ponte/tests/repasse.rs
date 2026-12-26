//! A ponte inteira, com um gateway de mentira e o canal do navegador em memória.

use std::sync::{Arc, Mutex};

use axum::body::{Body, Bytes};
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Router;
use tokio::io::DuplexStream;
use zylos_extensao_nucleo::mensagem::{DaPonte, DoPainel, Metodo, Situacao};
use zylos_extensao_ponte::integridade::registrar;
use zylos_extensao_ponte::quadro::{escrever, ler};
use zylos_extensao_ponte::repasse::{atender, Pastas};

struct Painel {
    entrada: DuplexStream,
    saida: DuplexStream,
}

impl Painel {
    fn abrir(pastas: &Pastas) -> Self {
        let (entrada, entrada_da_ponte) = tokio::io::duplex(1 << 20);
        let (saida, saida_da_ponte) = tokio::io::duplex(1 << 20);
        tokio::spawn(atender(entrada_da_ponte, saida_da_ponte, pastas.clone()));
        Self { entrada, saida }
    }

    async fn mandar(&mut self, mensagem: DoPainel) {
        let json = serde_json::to_vec(&mensagem).unwrap();
        escrever(&mut self.entrada, &json).await.unwrap();
    }

    async fn ola(&mut self) -> DaPonte {
        let versao = "1".to_string();
        self.mandar(DoPainel::Ola { versao }).await;
        self.proxima().await
    }

    async fn pedir(&mut self, id: u64, rota: &str) {
        let (metodo, rota, corpo) = (Metodo::Get, rota.to_string(), None);
        self.mandar(DoPainel::Pedir {
            id,
            metodo,
            rota,
            corpo,
        })
        .await;
    }

    async fn proxima(&mut self) -> DaPonte {
        let prazo = std::time::Duration::from_secs(10);
        let quadro = tokio::time::timeout(prazo, ler(&mut self.saida))
            .await
            .expect("a ponte não respondeu");
        serde_json::from_slice(&quadro.unwrap().unwrap()).unwrap()
    }
}

/// Extensão instalada e registrada numa pasta temporária.
fn instalar() -> (tempfile::TempDir, Pastas) {
    let dados = tempfile::tempdir().unwrap();
    let pastas = Pastas::em(dados.path().to_path_buf());
    std::fs::create_dir_all(&pastas.arquivos).unwrap();
    std::fs::write(pastas.arquivos.join("painel.js"), "original").unwrap();
    registrar(&pastas.arquivos, &pastas.registro).unwrap();
    (dados, pastas)
}

type Pedidos = Arc<Mutex<Vec<String>>>;

struct Gateway {
    pedidos: Pedidos,
    servidor: tokio::task::JoinHandle<()>,
}

/// Sobe o gateway de mentira e grava `ponte.json`. Sem o token certo ele responde 401.
async fn subir_gateway(pastas: &Pastas, token: &str) -> Gateway {
    let pedidos = Pedidos::default();
    let (anotar, certo) = (pedidos.clone(), format!("Bearer {token}"));
    let app = Router::new().fallback(move |req: Request| {
        let caminho = req.uri().path().to_string();
        anotar.lock().unwrap().push(caminho.clone());
        let autorizado = req.headers()["authorization"] == certo.as_str();
        async move { responder(&caminho, autorizado) }
    });
    let escuta = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = escuta.local_addr().unwrap().port();
    let ligacao = serde_json::json!({"porta": porta, "token": token});
    std::fs::write(&pastas.ponte, ligacao.to_string()).unwrap();
    let servidor = tokio::spawn(async move { axum::serve(escuta, app).await.unwrap() });
    Gateway { pedidos, servidor }
}

fn responder(caminho: &str, autorizado: bool) -> Response {
    if !autorizado {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    match caminho {
        // "olá" com o "á" cortado entre dois pedaços.
        "/api/v1/bots" => {
            let pedacos = em_pedacos(vec![b"ol\xC3", b"\xA1!"]);
            Response::new(Body::from_stream(pedacos))
        }
        "/api/v1/execucoes/1/eventos" => {
            Response::new(Body::from_stream(futures_util::stream::pending::<
                Result<Bytes, std::io::Error>,
            >()))
        }
        _ => StatusCode::OK.into_response(),
    }
}

fn em_pedacos(
    pedacos: Vec<&'static [u8]>,
) -> impl futures_util::Stream<Item = Result<Bytes, std::io::Error>> {
    futures_util::stream::unfold(pedacos.into_iter(), |mut resto| async move {
        tokio::time::sleep(std::time::Duration::from_millis(30)).await;
        resto.next().map(|p| (Ok(Bytes::from_static(p)), resto))
    })
}

fn situacao(situacao: Situacao) -> DaPonte {
    DaPonte::Situacao { situacao }
}

#[tokio::test]
async fn resposta_chega_em_partes_sem_cortar_acento() {
    let (_dados, pastas) = instalar();
    let _gateway = subir_gateway(&pastas, "t1").await;
    let mut painel = Painel::abrir(&pastas);

    painel.pedir(7, "/api/v1/bots").await;
    assert_eq!(
        painel.proxima().await,
        DaPonte::Inicio { id: 7, status: 200 }
    );
    let mut texto = String::new();
    loop {
        match painel.proxima().await {
            DaPonte::Parte { id: 7, texto: t } => texto.push_str(&t),
            fim => {
                assert_eq!(fim, DaPonte::Fim { id: 7 });
                break;
            }
        }
    }
    assert_eq!(texto, "olá!");
}

#[tokio::test]
async fn zylos_fechado_aparece_desligado_e_volta_sozinho_noutra_porta() {
    let (_dados, pastas) = instalar();
    let mut painel = Painel::abrir(&pastas);
    assert_eq!(painel.ola().await, situacao(Situacao::Desligado));

    let primeiro = subir_gateway(&pastas, "t1").await;
    assert_eq!(painel.ola().await, situacao(Situacao::Ligada));

    primeiro.servidor.abort();
    let _ = primeiro.servidor.await;
    // Conexão reaproveitada pode sobreviver ao servidor; numa ponte nova ela não existe.
    let mut painel = Painel::abrir(&pastas);
    assert_eq!(painel.ola().await, situacao(Situacao::Desligado));

    let _segundo = subir_gateway(&pastas, "t2").await;
    assert_eq!(painel.ola().await, situacao(Situacao::Ligada));
}

#[tokio::test]
async fn arquivo_trocado_depois_de_ligar_corta_tudo() {
    let (_dados, pastas) = instalar();
    let gateway = subir_gateway(&pastas, "t1").await;
    let mut painel = Painel::abrir(&pastas);
    assert_eq!(painel.ola().await, situacao(Situacao::Ligada));
    gateway.pedidos.lock().unwrap().clear();

    std::fs::write(pastas.arquivos.join("painel.js"), "trocado").unwrap();
    painel.pedir(1, "/api/v1/bots").await;
    assert_eq!(painel.proxima().await, situacao(Situacao::ArquivoAlterado));
    assert!(matches!(
        painel.proxima().await,
        DaPonte::Falha { id: Some(1), .. }
    ));
    assert_eq!(painel.ola().await, situacao(Situacao::ArquivoAlterado));
    assert!(gateway.pedidos.lock().unwrap().is_empty());
}

#[tokio::test]
async fn rota_proibida_nao_chega_ao_gateway() {
    let (_dados, pastas) = instalar();
    let gateway = subir_gateway(&pastas, "t1").await;
    let mut painel = Painel::abrir(&pastas);

    painel.pedir(1, "/api/v1/provedores").await;
    assert!(matches!(
        painel.proxima().await,
        DaPonte::Falha { id: Some(1), .. }
    ));
    assert!(gateway.pedidos.lock().unwrap().is_empty());
}

#[tokio::test]
async fn limite_de_pedidos_e_cancelamento_liberam_a_vaga() {
    let (_dados, pastas) = instalar();
    let _gateway = subir_gateway(&pastas, "t1").await;
    let mut painel = Painel::abrir(&pastas);

    for id in 1..=8 {
        painel.pedir(id, "/api/v1/execucoes/1/eventos").await;
        assert_eq!(painel.proxima().await, DaPonte::Inicio { id, status: 200 });
    }
    painel.pedir(9, "/api/v1/bots").await;
    assert!(matches!(
        painel.proxima().await,
        DaPonte::Falha { id: Some(9), .. }
    ));

    painel.mandar(DoPainel::Cancelar { id: 3 }).await;
    assert_eq!(painel.proxima().await, DaPonte::Fim { id: 3 });
    painel.pedir(3, "/api/v1/bots").await;
    assert_eq!(
        painel.proxima().await,
        DaPonte::Inicio { id: 3, status: 200 }
    );
}

#[tokio::test]
async fn mensagem_estranha_nao_derruba_a_ponte() {
    let (_dados, pastas) = instalar();
    let mut painel = Painel::abrir(&pastas);
    escrever(&mut painel.entrada, b"{\"tipo\":\"apagar_tudo\"}")
        .await
        .unwrap();
    assert!(matches!(
        painel.proxima().await,
        DaPonte::Falha { id: None, .. }
    ));
    assert_eq!(painel.ola().await, situacao(Situacao::Desligado));
}
