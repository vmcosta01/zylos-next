//! F56.12: proxy de saída de ponta a ponta (HTTP direto, HTTPS aberto pelo proxy, túnel e
//! negado), com um destino local que conta o que recebeu.

use std::convert::Infallible;
use std::sync::{Arc, Mutex};

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use zylos_egress::mitm::Autoridade;
use zylos_egress::proxy_saida::{Config, ProxySaida};
use zylos_egress::saida::{Acao, Caso, Desfecho, GerentePolitica, Injetor, Log, Politica, Regra};

/// "MARC-1" vira "segredo-real" só nos hosts de `destinos`.
struct InjetorTeste {
    destinos: Vec<String>,
}

impl Injetor for InjetorTeste {
    fn trocar(&self, host: &str, cab: &mut [(String, String)], corpo: &mut Vec<u8>) -> Vec<String> {
        if !self.destinos.iter().any(|d| d == host) {
            return self.negados(cab, corpo);
        }
        for (_, v) in cab.iter_mut() {
            *v = v.replace("MARC-1", "segredo-real");
        }
        let t = String::from_utf8_lossy(corpo).replace("MARC-1", "segredo-real");
        *corpo = t.into_bytes();
        vec![]
    }
    fn negados(&self, cab: &[(String, String)], corpo: &[u8]) -> Vec<String> {
        let ha = cab.iter().any(|(_, v)| v.contains("MARC-1"))
            || String::from_utf8_lossy(corpo).contains("MARC-1");
        if ha {
            vec!["CHAVE".into()]
        } else {
            vec![]
        }
    }
    fn mascarar(&self, corpo: &mut Vec<u8>) {
        let t = String::from_utf8_lossy(corpo).replace("segredo-real", "MARC-1");
        *corpo = t.into_bytes();
    }
    fn segredos(&self) -> Vec<String> {
        vec!["CHAVE".into()]
    }
}

type Vistos = Arc<Mutex<Vec<String>>>;

async fn responder(
    req: Request<hyper::body::Incoming>,
    vistos: Vistos,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let auth = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let corpo = req
        .into_body()
        .collect()
        .await
        .map(|c| c.to_bytes())
        .unwrap_or_default();
    let texto = format!("{auth} | {}", String::from_utf8_lossy(&corpo));
    vistos.lock().unwrap().push(texto.clone());
    Ok(Response::new(Full::new(Bytes::from(texto))))
}

/// Destino HTTP (ou HTTPS, com `tls`) em 127.0.0.1 que ecoa Authorization e corpo.
async fn destino(tls: Option<tokio_rustls::TlsAcceptor>) -> (u16, Vistos) {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = l.local_addr().unwrap().port();
    let vistos: Vistos = Arc::default();
    let v = vistos.clone();
    tokio::spawn(async move {
        loop {
            let (s, _) = l.accept().await.unwrap();
            let (v, tls) = (v.clone(), tls.clone());
            tokio::spawn(async move {
                let svc = service_fn(move |r| responder(r, v.clone()));
                match tls {
                    Some(a) => {
                        if let Ok(t) = a.accept(s).await {
                            let _ = hyper::server::conn::http1::Builder::new()
                                .serve_connection(TokioIo::new(t), svc)
                                .await;
                        }
                    }
                    None => {
                        let _ = hyper::server::conn::http1::Builder::new()
                            .serve_connection(TokioIo::new(s), svc)
                            .await;
                    }
                }
            });
        }
    });
    (porta, vistos)
}

fn politica(regras: &[(&str, Acao)], padrao: Acao) -> (Politica, Vec<Caso>) {
    let p = Politica {
        regras: regras
            .iter()
            .map(|(h, a)| Regra {
                host: h.to_string(),
                acao: *a,
            })
            .collect(),
        padrao,
    };
    let casos = vec![Caso {
        host: "nada.invalid".into(),
        esperado: padrao,
    }];
    (p, casos)
}

async fn proxy(regras: &[(&str, Acao)], destinos: &[&str], raizes: Vec<String>) -> ProxySaida {
    let (p, casos) = politica(regras, Acao::Negar);
    ProxySaida::iniciar(Config {
        politica: GerentePolitica::nova(p, &casos).unwrap(),
        injetor: Arc::new(InjetorTeste {
            destinos: destinos.iter().map(|s| s.to_string()).collect(),
        }),
        log: Log::novo(100),
        raizes_destino_pem: raizes,
        max_corpo: 1024 * 1024,
    })
    .await
    .unwrap()
}

fn cliente(p: &ProxySaida, ca: Option<&str>) -> reqwest::Client {
    let mut b = reqwest::Client::builder()
        .use_rustls_tls()
        .proxy(reqwest::Proxy::all(p.url()).unwrap());
    if let Some(ca) = ca {
        b = b.add_root_certificate(reqwest::Certificate::from_pem(ca.as_bytes()).unwrap());
    }
    b.build().unwrap()
}

#[tokio::test]
async fn injetar_por_http_troca_marcador_e_mascara_a_resposta() {
    let (porta, vistos) = destino(None).await;
    let p = proxy(&[("127.0.0.1", Acao::Injetar)], &["127.0.0.1"], vec![]).await;
    let r = cliente(&p, None)
        .post(format!("http://127.0.0.1:{porta}/x"))
        .header("Authorization", "Bearer MARC-1")
        .body("x MARC-1")
        .send()
        .await
        .unwrap();
    assert_eq!(r.text().await.unwrap(), "Bearer MARC-1 | x MARC-1");
    assert_eq!(
        vistos.lock().unwrap()[0],
        "Bearer segredo-real | x segredo-real"
    );
    let reg = p.registros(10).await;
    assert_eq!(reg.last().unwrap().desfecho, Desfecho::Injetado);
}

#[tokio::test]
async fn permitir_sai_sem_a_chave_e_fica_no_log() {
    let (porta, vistos) = destino(None).await;
    let p = proxy(&[("127.0.0.1", Acao::Permitir)], &["outro.exemplo"], vec![]).await;
    let r = cliente(&p, None)
        .get(format!("http://127.0.0.1:{porta}/"))
        .header("Authorization", "Bearer MARC-1")
        .send()
        .await
        .unwrap();
    assert!(r.status().is_success());
    assert_eq!(vistos.lock().unwrap()[0], "Bearer MARC-1 | ");
    let reg = p.registros(10).await;
    let ult = reg.last().unwrap();
    assert_eq!(ult.desfecho, Desfecho::Permitido);
    assert_eq!(ult.segredos_negados, vec!["CHAVE".to_string()]);
}

#[tokio::test]
async fn negado_responde_403_com_a_versao() {
    let (porta, vistos) = destino(None).await;
    // 127.0.0.1 sem regra exata é interno: o padrão não abre.
    let p = proxy(&[("*.exemplo", Acao::Permitir)], &[], vec![]).await;
    let versao = p.registros(0).await.len(); // só para usar a API
    assert_eq!(versao, 0);
    let r = cliente(&p, None)
        .get(format!("http://127.0.0.1:{porta}/"))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 403);
    let corpo = r.text().await.unwrap();
    assert!(corpo.contains("negada pela política"), "{corpo}");
    assert!(vistos.lock().unwrap().is_empty());
    let reg = p.registros(10).await;
    assert_eq!(reg[0].desfecho, Desfecho::Negado);
    assert!(corpo.contains(&reg[0].versao_politica));
}

#[tokio::test]
async fn politica_que_falha_no_teste_nao_entra() {
    let (porta, _) = destino(None).await;
    let p = proxy(&[("127.0.0.1", Acao::Permitir)], &[], vec![]).await;
    let (nova, _) = politica(&[("127.0.0.1", Acao::Negar)], Acao::Negar);
    let falha = p
        .trocar_politica(
            nova.clone(),
            &[Caso {
                host: "127.0.0.1".into(),
                esperado: Acao::Permitir,
            }],
        )
        .await;
    assert!(falha.is_err());
    cliente(&p, None)
        .get(format!("http://127.0.0.1:{porta}/"))
        .send()
        .await
        .unwrap();
    let antes = p.registros(1).await[0].versao_politica.clone();
    let v = p
        .trocar_politica(
            nova,
            &[Caso {
                host: "127.0.0.1".into(),
                esperado: Acao::Negar,
            }],
        )
        .await
        .unwrap();
    assert_ne!(v, antes);
    let r = cliente(&p, None)
        .get(format!("http://127.0.0.1:{porta}/"))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 403);
    assert_eq!(p.registros(1).await[0].versao_politica, v);
}

#[tokio::test]
async fn https_aberto_pelo_proxy_recebe_a_chave() {
    // O destino usa um certificado de outra CA; o proxy confia nela por `raizes_destino_pem`.
    let ca_destino = Autoridade::nova().unwrap();
    let (porta, vistos) = destino(Some(ca_destino.aceitador("localhost").unwrap())).await;
    let p = proxy(
        &[("localhost", Acao::Injetar)],
        &["localhost"],
        vec![ca_destino.ca_pem()],
    )
    .await;
    let ca_proxy = p.ca_pem().to_string();
    let r = cliente(&p, Some(&ca_proxy))
        .post(format!("https://localhost:{porta}/"))
        .header("Authorization", "Bearer MARC-1")
        .body("y")
        .send()
        .await
        .unwrap();
    assert_eq!(r.text().await.unwrap(), "Bearer MARC-1 | y");
    assert_eq!(vistos.lock().unwrap()[0], "Bearer segredo-real | y");
    let reg = p.registros(10).await;
    assert!(reg
        .iter()
        .any(|r| r.desfecho == Desfecho::Injetado && r.metodo == "POST"));
}

#[tokio::test]
async fn tunel_sem_inspecao_avisa() {
    let ca_destino = Autoridade::nova().unwrap();
    let (porta, vistos) = destino(Some(ca_destino.aceitador("localhost").unwrap())).await;
    let p = proxy(&[("localhost", Acao::Permitir)], &[], vec![]).await;
    let r = cliente(&p, Some(&ca_destino.ca_pem()))
        .get(format!("https://localhost:{porta}/"))
        .header("Authorization", "Bearer MARC-1")
        .send()
        .await
        .unwrap();
    assert!(r.status().is_success());
    assert_eq!(vistos.lock().unwrap()[0], "Bearer MARC-1 | ");
    let reg = p.registros(10).await;
    let t = reg.iter().find(|r| r.desfecho == Desfecho::Tunel).unwrap();
    assert!(!t.inspecionado);
    assert!(t.aviso.as_deref().unwrap().contains("CHAVE"));
}
