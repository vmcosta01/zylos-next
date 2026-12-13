//! F56.1 com navegador de verdade e dois sites simulados aqui mesmo: a pessoa faz a busca
//! uma vez, as chamadas de API viram conector, e o conector repete a busca com outro valor
//! sem navegador. Pula quando não há Chrome/Chromium/Edge.

use std::time::Duration;

use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use zylos_browser::cdp::{achar_executavel, Navegador, OpcoesNavegador};
use zylos_browser::conector::{
    aceito, aprovar, argumentos_de_texto, gerar, preencher, verificar, TipoParametro,
};
use zylos_browser::gravador::Gravador;
use zylos_browser::rede::{digitados_dos_passos, CapturaRede};
use zylos_egress::varredura::Segredos;

/// Site 1: busca por GET `?q=`. Site 2: pedido por POST JSON com cabeçalho de CSRF.
const PAGINA: &str = r#"<html><head><title>Loja</title></head><body>
<label for="termo">Produto</label><input id="termo">
<button id="buscar" onclick="fetch('/api/busca?q=' + encodeURIComponent(document.getElementById('termo').value)).then(r => r.json()).then(j => document.title = 'achou ' + j.itens.length)">Buscar</button>
<label for="cep">CEP</label><input id="cep">
<label for="qtd">Quantidade</label><input id="qtd">
<button id="pedir" onclick="fetch('/api/pedido', {method: 'POST', headers: {'Content-Type': 'application/json', 'X-CSRF-Token': 'tok-123'}, body: JSON.stringify({cep: document.getElementById('cep').value, quantidade: Number(document.getElementById('qtd').value)})}).then(r => r.json()).then(j => document.title = 'pedido ' + j.id)">Pedir</button>
</body></html>"#;

fn responder(status: &str, tipo: &str, corpo: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
}

async fn atender(mut s: TcpStream) {
    let mut buf = Vec::new();
    let mut parte = [0u8; 4096];
    loop {
        let Ok(n) = s.read(&mut parte).await else {
            return;
        };
        if n == 0 {
            return;
        }
        buf.extend_from_slice(&parte[..n]);
        let texto = String::from_utf8_lossy(&buf).to_string();
        if let Some(fim) = texto.find("\r\n\r\n") {
            let tam = texto[..fim]
                .lines()
                .find_map(|l| {
                    l.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                })
                .unwrap_or(0);
            if buf.len() >= fim + 4 + tam {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&buf).to_string();
    let primeira = texto.lines().next().unwrap_or_default().to_string();
    let corpo_pedido = texto.split("\r\n\r\n").nth(1).unwrap_or_default();
    let csrf_ok = texto.to_ascii_lowercase().contains("x-csrf-token: tok-123");
    let resposta = if primeira.starts_with("GET / ") {
        responder("200 OK", "text/html; charset=utf-8", PAGINA)
    } else if primeira.starts_with("GET /api/busca?q=") {
        let termo = primeira
            .split("q=")
            .nth(1)
            .and_then(|r| r.split(' ').next())
            .unwrap_or_default();
        let n = if termo.is_empty() {
            0
        } else {
            termo.len() % 3 + 1
        };
        let itens: Vec<_> = (0..n).map(|i| json!({"id": i, "nome": termo})).collect();
        responder(
            "200 OK",
            "application/json",
            &json!({"itens": itens, "total": n}).to_string(),
        )
    } else if primeira.starts_with("POST /api/pedido") {
        if !csrf_ok {
            responder("403 Forbidden", "application/json", r#"{"erro":"csrf"}"#)
        } else {
            let v: serde_json::Value = serde_json::from_str(corpo_pedido).unwrap_or_default();
            responder(
                "201 Created",
                "application/json",
                &json!({"id": 42, "cep": v["cep"], "quantidade": v["quantidade"]}).to_string(),
            )
        }
    } else {
        responder("404 Not Found", "text/plain", "nada")
    };
    let _ = s.write_all(resposta.as_bytes()).await;
    let _ = s.shutdown().await;
}

async fn subir_site() -> String {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = l.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((s, _)) = l.accept().await {
            tokio::spawn(atender(s));
        }
    });
    format!("http://{end}")
}

/// Cliente HTTP mínimo para repetir o pedido sem navegador.
async fn enviar(
    metodo: &str,
    url: &str,
    cabecalhos: &[(String, String)],
    corpo: Option<&str>,
) -> (u16, String) {
    let resto = url.strip_prefix("http://").unwrap();
    let (host, caminho) = resto.split_at(resto.find('/').unwrap_or(resto.len()));
    let caminho = if caminho.is_empty() { "/" } else { caminho };
    let mut s = TcpStream::connect(host).await.unwrap();
    let corpo = corpo.unwrap_or_default();
    let mut pedido =
        format!("{metodo} {caminho} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n");
    for (k, v) in cabecalhos {
        pedido.push_str(&format!("{k}: {v}\r\n"));
    }
    pedido.push_str(&format!("Content-Length: {}\r\n\r\n{corpo}", corpo.len()));
    s.write_all(pedido.as_bytes()).await.unwrap();
    let mut resp = String::new();
    s.read_to_string(&mut resp).await.unwrap();
    let status = resp
        .split(' ')
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    let corpo = resp
        .split("\r\n\r\n")
        .nth(1)
        .unwrap_or_default()
        .to_string();
    (status, corpo)
}

async fn esperar_titulo(aba: &zylos_browser::cdp::Aba, comeco: &str) -> String {
    for _ in 0..50 {
        let t = aba.titulo().await.unwrap_or_default();
        if t.starts_with(comeco) {
            return t;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("título não chegou em {comeco:?}");
}

#[tokio::test]
async fn busca_e_pedido_viram_conectores_que_repetem_sem_navegador() {
    if achar_executavel().is_none() {
        eprintln!("sem navegador; pulando");
        return;
    }
    let site = subir_site().await;
    let nav = Navegador::abrir(&OpcoesNavegador::default()).await.unwrap();
    let aba = nav.nova_aba().await.unwrap();
    aba.navegar(&format!("{site}/")).await.unwrap();

    let g = Gravador::comecar(&aba, Segredos::novo()).await.unwrap();
    let rede = CapturaRede::comecar(&aba).await.unwrap();

    let termo = aba.localizar(Some("#termo"), None).await.unwrap();
    aba.digitar(&termo, "cadeira", true).await.unwrap();
    let b = aba.localizar(Some("#buscar"), None).await.unwrap();
    aba.clicar(&b).await.unwrap();
    esperar_titulo(&aba, "achou").await;

    let cep = aba.localizar(Some("#cep"), None).await.unwrap();
    aba.digitar(&cep, "01001000", true).await.unwrap();
    let qtd = aba.localizar(Some("#qtd"), None).await.unwrap();
    aba.digitar(&qtd, "2", true).await.unwrap();
    let p = aba.localizar(Some("#pedir"), None).await.unwrap();
    aba.clicar(&p).await.unwrap();
    esperar_titulo(&aba, "pedido").await;

    let passos = g.parar().await;
    let trocas = rede.parar(&aba).await;
    let digitados = digitados_dos_passos(&passos);
    let mut conectores = gerar(&trocas, &digitados);
    assert_eq!(
        conectores.len(),
        2,
        "trocas: {trocas:#?}\nconectores: {conectores:#?}"
    );

    // Site 1: a busca virou GET com o termo como parâmetro de texto.
    let busca = conectores
        .iter_mut()
        .find(|c| c.metodo == "GET")
        .expect("conector da busca");
    assert!(
        busca.url_modelo.contains("q={{produto}}"),
        "{}",
        busca.url_modelo
    );
    let args = argumentos_de_texto(busca, &[("produto".into(), "mesa".into())]).unwrap();
    let (m, url, cab, corpo) = preencher(busca, &args).unwrap();
    let (status, resposta) = enviar(&m, &url, &cab, corpo.as_deref()).await;
    assert!(resposta.contains("\"mesa\""), "{resposta}");
    assert!(!aceito(busca));
    verificar(busca, "agora", status, &resposta);
    aprovar(busca, "teste").unwrap();
    assert!(aceito(busca));

    // Site 2: o pedido virou POST JSON; o token de CSRF virou credencial, fora do arquivo.
    let pedido = conectores
        .iter_mut()
        .find(|c| c.metodo == "POST")
        .expect("conector do pedido");
    assert!(pedido.credenciais.contains(&"x-csrf-token".to_string()));
    let salvo = serde_json::to_string(pedido).unwrap();
    assert!(
        !salvo.contains("tok-123"),
        "token vazou para o arquivo: {salvo}"
    );
    let tipos: Vec<_> = pedido
        .parametros
        .iter()
        .map(|p| (p.nome.as_str(), p.tipo))
        .collect();
    assert!(tipos.contains(&("cep", TipoParametro::Texto)), "{tipos:?}");
    assert!(
        tipos.contains(&("quantidade", TipoParametro::Numero)),
        "{tipos:?}"
    );
    let args = argumentos_de_texto(
        pedido,
        &[
            ("cep".into(), "02002000".into()),
            ("quantidade".into(), "5".into()),
        ],
    )
    .unwrap();
    let (m, url, mut cab, corpo) = preencher(pedido, &args).unwrap();
    // Sem a credencial o site recusa e a verificação falha...
    let (status, resposta) = enviar(&m, &url, &cab, corpo.as_deref()).await;
    assert_eq!(status, 403);
    assert!(!verificar(pedido, "sem token", status, &resposta)
        .diferencas
        .is_empty());
    assert!(aprovar(pedido, "teste").is_err());
    // ...com a credencial (vinda do cofre) passa.
    cab.push(("X-CSRF-Token".into(), "tok-123".into()));
    let (status, resposta) = enviar(&m, &url, &cab, corpo.as_deref()).await;
    assert_eq!(status, 201, "{resposta}");
    assert!(
        resposta.contains("\"02002000\"") && resposta.contains("5"),
        "{resposta}"
    );
    assert!(verificar(pedido, "com token", status, &resposta)
        .diferencas
        .is_empty());
    aprovar(pedido, "teste").unwrap();
    assert!(aceito(pedido));
}
