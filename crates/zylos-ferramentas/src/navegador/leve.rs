//! Motor leve na leitura de páginas (F34.24): o Obscura, sem Chromium, quando a pessoa o liga
//! com `ZYLOS_NAVEGADOR_LEVE`. Só lê, sem login e sem ações; no que ele não der conta, quem
//! chama segue para o Chrome.

use super::*;
use crate::renderizar::{desafio_anti_robo, precisa_js};

const ABRIR: Duration = Duration::from_secs(15);

pub(super) struct Leve {
    executavel: PathBuf,
    /// O motor aberto e a trava por onde passa a rede dele.
    aberto: Mutex<Option<(Navegador, TravaNavegador)>>,
}

impl Leve {
    pub(super) fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Option<Self> {
        zylos_browser::leve::achar(ambiente).map(Self::novo)
    }

    pub(super) fn novo(executavel: PathBuf) -> Self {
        Leve {
            executavel,
            aberto: Mutex::default(),
        }
    }

    pub(super) async fn fechar(&self) {
        if let Some((n, _trava)) = self.aberto.lock().await.take() {
            n.encerrar().await;
        }
    }

    async fn aba(&self, web: &OpcoesWeb) -> Result<Aba, String> {
        let mut aberto = self.aberto.lock().await;
        let vivo = match aberto.as_ref() {
            Some((n, _)) => n.versao().await.is_ok(),
            None => false,
        };
        if !vivo {
            *aberto = None;
            let trava = TravaNavegador::iniciar(web.clone(), None)
                .await
                .map_err(|e| format!("trava de rede: {e}"))?;
            let n = Navegador::abrir_leve(&self.executavel, &trava.proxy(), ABRIR)
                .await
                .map_err(|e| e.to_string())?;
            *aberto = Some((n, trava));
        }
        match aberto.as_ref() {
            Some((n, _)) => n.nova_aba_isolada().await.map_err(|e| e.to_string()),
            None => Err("o motor leve não abriu".into()),
        }
    }

    /// O HTML desenhado, ou por que não serviu.
    pub(super) async fn html(&self, s: &Sessoes, u: &Url) -> Result<String, String> {
        let aba = self.aba(&s.web).await?;
        let lido = async {
            aba.navegar(u.as_str()).await.map_err(|e| e.to_string())?;
            assentar(&aba).await;
            s.conferir_final(&aba).await.map_err(|e| e.to_string())?;
            aba.html().await.map_err(|e| e.to_string())
        }
        .await;
        let _ = aba.fechar().await;
        let html = lido?;
        if desafio_anti_robo(200, &html) {
            return Err("o site pediu prova de que não é robô".into());
        }
        let palavras = html_para_markdown(&html, u.as_str())
            .1
            .split_whitespace()
            .count();
        if palavras == 0 || precisa_js(&html, palavras) {
            return Err("a página veio quase vazia".into());
        }
        Ok(html)
    }
}

#[cfg(all(test, unix))]
mod testes {
    use std::os::unix::fs::PermissionsExt;
    use std::sync::Mutex as Trava;

    use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
    use axum::http::HeaderMap;

    use super::*;

    /// Um motor de mentira que responde o mínimo do CDP e devolve sempre `html`.
    async fn responder(mut ws: WebSocket, html: &'static str, visto: Arc<Trava<Vec<String>>>) {
        let mut url = String::from("about:blank");
        while let Some(Ok(Message::Text(t))) = ws.recv().await {
            let m: Value = serde_json::from_str(&t).unwrap();
            let metodo = m["method"].as_str().unwrap().to_string();
            visto.lock().unwrap().push(metodo.clone());
            let r = match metodo.as_str() {
                "Browser.getVersion" => json!({"product": "Falso/1"}),
                "Target.createBrowserContext" => json!({"browserContextId": "c1"}),
                "Target.createTarget" => json!({"targetId": "t1"}),
                "Target.attachToTarget" => json!({"sessionId": "s1"}),
                "Page.navigate" => {
                    url = m["params"]["url"].as_str().unwrap().to_string();
                    json!({"frameId": "f1"})
                }
                "Runtime.evaluate" => {
                    let e = m["params"]["expression"].as_str().unwrap();
                    let v = match e {
                        "location.href" => json!(url),
                        _ if e.contains("outerHTML") => json!(html),
                        _ => json!([500, 1]),
                    };
                    json!({"result": {"value": v}})
                }
                _ => json!({}),
            };
            let resposta = json!({"id": m["id"], "result": r}).to_string();
            if ws.send(Message::Text(resposta)).await.is_err() {
                return;
            }
            if metodo == "Page.navigate" {
                let ev = json!({"method": "Page.loadEventFired", "sessionId": "s1", "params": {}});
                let _ = ws.send(Message::Text(ev.to_string())).await;
            }
        }
    }

    /// Sessões com o motor de mentira no lugar do leve e sem nenhum Chrome para onde voltar.
    async fn sessoes(
        html: &'static str,
    ) -> (Arc<Sessoes>, Arc<Trava<Vec<String>>>, tempfile::TempDir) {
        let visto = Arc::new(Trava::new(Vec::new()));
        let v = visto.clone();
        let app = axum::Router::new().route(
            "/devtools/browser",
            axum::routing::get(move |cab: HeaderMap, ws: WebSocketUpgrade| async move {
                let senha = cab["authorization"].to_str().unwrap().to_string();
                v.lock().unwrap().push(senha);
                ws.on_upgrade(move |s| responder(s, html, v))
            }),
        );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = l.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let pasta = tempfile::tempdir().unwrap();
        let exe = pasta.path().join("obscura");
        let pronto = json!({"pid": 1, "host": end.ip(), "port": end.port(),
            "websocket_path": "/devtools/browser"});
        let roteiro = format!(
            "#!/bin/sh\necho \"$@\" > '{0}/args'\necho \"$OBSCURA_CDP_TOKEN\" > '{0}/senha'\n\
             while [ $# -gt 0 ]; do [ \"$1\" = --ready-file ] && echo '{pronto}' > \"$2\"; shift; done\n\
             exec sleep 60\n",
            pasta.path().display()
        );
        // Quem grava o programa é o `cp`: aberto aqui para escrita, outro teste que abrisse um
        // processo no mesmo instante o herdaria, e o Linux recusaria rodá-lo ("Text file busy").
        let molde = pasta.path().join("molde");
        std::fs::write(&molde, roteiro).unwrap();
        std::fs::set_permissions(&molde, std::fs::Permissions::from_mode(0o755)).unwrap();
        let copia = std::process::Command::new("cp")
            .args([&molde, &exe])
            .status();
        assert!(copia.unwrap().success());
        let opcoes = OpcoesNavegador {
            executavel: Some(pasta.path().join("sem-chrome")),
            ..Default::default()
        };
        let web = OpcoesWeb {
            permitir_privados: true,
            ..Default::default()
        };
        let s = Sessoes::montar(opcoes, web, true, Some(Leve::novo(exe)), None);
        (s, visto, pasta)
    }

    #[tokio::test]
    async fn le_pelo_motor_leve_com_senha_e_trava() {
        let (s, visto, pasta) = sessoes("<html><body><p>Preço do café</p></body></html>").await;
        let html = s
            .html_com_roteiro("http://127.0.0.1:9/", &Roteiro::default())
            .await
            .unwrap();
        assert!(html.contains("Preço do café"));
        let ler = |n: &str| std::fs::read_to_string(pasta.path().join(n)).unwrap();
        assert!(ler("args").contains("--proxy http://127.0.0.1:"));
        assert_eq!(
            visto.lock().unwrap()[0],
            format!("Bearer {}", ler("senha").trim())
        );
        s.fechar_navegador_se(|| true).await;
        assert!(visto.lock().unwrap().iter().any(|m| m == "Browser.close"));
    }

    #[tokio::test]
    async fn pagina_vazia_ou_com_acao_vai_para_o_chrome() {
        let (s, visto, _p) = sessoes("<html><body><div id=root></div></body></html>").await;
        let r = s
            .html_com_roteiro("http://127.0.0.1:9/", &Roteiro::default())
            .await;
        // Não há Chrome no teste: o erro dele prova que foi tentado.
        let erro = r.unwrap_err().to_string();
        assert!(erro.contains("sem-chrome"), "{erro}");
        assert!(erro.contains("quase vazia"), "{erro}");
        assert!(visto.lock().unwrap().iter().any(|m| m == "Page.navigate"));

        let (s, visto, _p) = sessoes("<html><body><p>Texto</p></body></html>").await;
        let com_acao = Roteiro {
            acoes: vec![AcaoPagina::Tecla {
                tecla: "Enter".into(),
            }],
            ..Default::default()
        };
        assert!(s
            .html_com_roteiro("http://127.0.0.1:9/", &com_acao)
            .await
            .is_err());
        assert!(visto.lock().unwrap().is_empty());
    }
}
