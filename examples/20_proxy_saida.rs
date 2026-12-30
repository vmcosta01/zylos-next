//! F56.12: proxy de saída que põe a chave real. Um programa filho (Python) recebe só o
//! MARCADOR da chave e as variáveis do proxy; o proxy troca o marcador pela chave real só a
//! caminho do host liberado, nega o resto e registra tudo com a versão da política.
//!
//! Sem variáveis, roda local (um destino em 127.0.0.1 que conta o que recebeu), como no CI.
//! Teste real (no PC em que a chave funciona):
//!
//! ```text
//! ZYLOS_PROXY_REAL=1 cargo run -p zylos-exemplos --example 20_proxy_saida
//! ```
//!
//! usa `GHOSTCLI_API_KEY` com `ghostcli.cloud` liberado (injetar), `api.github.com` só em
//! túnel (permitir, sem chave) e qualquer outro host negado. A chave nunca é impressa.

use std::sync::{Arc, Mutex};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use zylos_egress::proxy_saida::{Config, ProxySaida};
use zylos_egress::saida::{Acao, Caso, GerentePolitica, Log, Politica, Regra};
use zylos_sandbox::segredos::{Cofre, Segredo};

const PROGRAMA: &str = r#"
import json, os, ssl, sys, urllib.request
ctx = ssl.create_default_context(cafile=os.environ["SSL_CERT_FILE"])
m = os.environ["CHAVE_API"]
print("so_o_marcador", m.startswith("zylos-seg-"))
print("AMBIENTE " + json.dumps(dict(os.environ)))
def pedir(nome, url):
    # User-Agent próprio: o Cloudflare da GhostCLI recusa o do urllib (erro 1010). O túnel
    # não leva Authorization (o marcador não vale nada lá fora).
    h = {"User-Agent": "zylos-exemplo-20/1.0"}
    if nome != "tunel":
        h["Authorization"] = "Bearer " + m
    r = urllib.request.Request(url, headers=h)
    try:
        with urllib.request.urlopen(r, timeout=30, context=ctx) as resp:
            corpo = resp.read().decode("utf-8", "replace")
            return resp.status, corpo
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode("utf-8", "replace")
    except Exception as e:
        return "erro", str(e)[:200]
for nome, url in json.loads(sys.argv[1]):
    st, corpo = pedir(nome, url)
    print(nome, st, "(marcador na resposta)" if m in corpo else "", corpo[:160] if st == "erro" else "")
"#;

#[tokio::main]
async fn main() {
    let real = std::env::var("ZYLOS_PROXY_REAL").as_deref() == Ok("1");
    let python = ["python3", "python"].into_iter().find(|p| {
        std::process::Command::new(p)
            .arg("-V")
            .output()
            .is_ok_and(|o| o.status.success())
    });
    let Some(python) = python else {
        println!("sem Python no PATH: nada a medir");
        return;
    };

    let (chave, regras, urls, vistos) = if real {
        let chave = std::env::var("GHOSTCLI_API_KEY").expect("GHOSTCLI_API_KEY");
        let regras = vec![
            ("ghostcli.cloud", Acao::Injetar),
            ("api.github.com", Acao::Permitir),
        ];
        let urls = vec![
            ("liberado", "https://ghostcli.cloud/v1/models".to_string()),
            ("tunel", "https://api.github.com/zen".to_string()),
            ("negado", "https://example.com/".to_string()),
        ];
        (chave, regras, urls, None)
    } else {
        let (porta, vistos) = destino_local().await;
        let urls = vec![
            ("liberado", format!("http://127.0.0.1:{porta}/")),
            ("negado", "http://outro.invalid/".to_string()),
        ];
        (
            "chave-local-de-teste-123".to_string(),
            vec![("127.0.0.1", Acao::Injetar)],
            urls,
            Some(vistos),
        )
    };

    let hosts_injetar: Vec<String> = regras
        .iter()
        .filter(|(_, a)| *a == Acao::Injetar)
        .map(|(h, _)| h.to_string())
        .collect();
    let mut cofre = Cofre::novo();
    cofre.guardar(
        Segredo {
            nome: "CHAVE_API".into(),
            hosts: hosts_injetar,
        },
        chave.clone(),
    );
    let marcadores = cofre.ambiente_do_sandbox();
    let politica = Politica {
        regras: regras
            .iter()
            .map(|(h, a)| Regra {
                host: h.to_string(),
                acao: *a,
            })
            .collect(),
        padrao: Acao::Negar,
    };
    let mut casos: Vec<Caso> = regras
        .iter()
        .map(|(h, a)| Caso {
            host: h.to_string(),
            esperado: *a,
        })
        .collect();
    casos.push(Caso {
        host: "fora.invalid".into(),
        esperado: Acao::Negar,
    });
    let proxy = ProxySaida::iniciar(Config {
        politica: GerentePolitica::nova(politica, &casos).expect("política"),
        injetor: Arc::new(cofre),
        log: Log::novo(100),
        raizes_destino_pem: vec![],
        max_corpo: 8 * 1024 * 1024,
        max_resposta: 8 * 1024 * 1024,
    })
    .await
    .expect("proxy");

    let pasta = tempfile::tempdir().expect("pasta");
    let ca = pasta.path().join("ca.pem");
    std::fs::write(&ca, proxy.pacote_ca_pem()).expect("ca");
    let script = pasta.path().join("p.py");
    std::fs::write(&script, PROGRAMA).expect("script");

    // Ambiente limpo: só o proxy, o certificado e o marcador (e o mínimo do sistema).
    let mut cmd = tokio::process::Command::new(python);
    cmd.env_clear();
    for k in ["SystemRoot", "windir", "PATH", "TEMP", "TMP"] {
        if let Ok(v) = std::env::var(k) {
            cmd.env(k, v);
        }
    }
    cmd.envs(proxy.ambiente(&ca));
    cmd.envs(marcadores);
    let lista = serde_json::to_string(&urls).expect("json");
    let saida = cmd.arg(&script).arg(lista).output().await.expect("python");
    let texto = String::from_utf8_lossy(&saida.stdout);
    let erros = String::from_utf8_lossy(&saida.stderr);
    // O programa imprime o próprio ambiente (linha AMBIENTE): a chave real não pode estar lá
    // nem em nenhuma resposta que ele leu.
    assert!(!texto.contains(&chave), "a chave real apareceu no programa");
    let ambiente = texto
        .lines()
        .find(|l| l.starts_with("AMBIENTE "))
        .unwrap_or("");
    println!(
        "ambiente do programa: {} variáveis, chave real ausente",
        ambiente.matches("\": ").count()
    );
    let mostrar: Vec<&str> = texto
        .lines()
        .filter(|l| !l.starts_with("AMBIENTE "))
        .collect();
    println!("--- programa ---\n{}", mostrar.join("\n"));
    if !erros.trim().is_empty() {
        println!("--- erros do programa ---\n{}", erros.trim());
    }
    println!("--- log do proxy ---");
    for r in proxy.registros(50).await {
        println!(
            "{} {} {:?} política {} inspecionado={} negados={:?} aviso={}",
            r.metodo,
            r.host,
            r.desfecho,
            r.versao_politica,
            r.inspecionado,
            r.segredos_negados,
            r.aviso.as_deref().unwrap_or("-")
        );
    }
    if let Some(v) = vistos {
        let v = v.lock().expect("vistos");
        println!("--- destino local viu ---");
        for a in v.iter() {
            println!("{}", a.replace(&chave, "<chave real>"));
        }
        assert!(
            v.iter().any(|a| a.contains(&chave)),
            "o destino liberado não recebeu a chave"
        );
        assert!(texto.contains("so_o_marcador True"), "{texto}");
        assert!(texto.contains("negado 403"), "{texto}");
    }
    proxy.parar();
}

/// Destino HTTP em 127.0.0.1 que guarda o Authorization recebido.
async fn destino_local() -> (u16, Arc<Mutex<Vec<String>>>) {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let porta = l.local_addr().expect("addr").port();
    let vistos: Arc<Mutex<Vec<String>>> = Arc::default();
    let v = vistos.clone();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            let mut b = vec![0u8; 8192];
            let n = s.read(&mut b).await.unwrap_or(0);
            let pedido = String::from_utf8_lossy(&b[..n]).to_string();
            let auth = pedido
                .lines()
                .find(|x| x.to_ascii_lowercase().starts_with("authorization:"))
                .unwrap_or("")
                .to_string();
            v.lock().expect("vistos").push(auth);
            let corpo = "ok";
            let _ = s
                .write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                        corpo.len()
                    )
                    .as_bytes(),
                )
                .await;
        }
    });
    (porta, vistos)
}
