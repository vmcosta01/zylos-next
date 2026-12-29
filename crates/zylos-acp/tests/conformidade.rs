//! Conformidade ACP (27.28): o lado cliente do zylos conversa com o lado agente do zylos
//! (ida e volta zylos → zylos) por um par de canais em memória, com um motor de roteiro.
//! Cada mensagem que passa pelo fio é lida com os tipos oficiais do protocolo
//! (`agent-client-protocol-schema` 1.22, versão 1): pedido, notificação e resposta, nos dois
//! sentidos.

use std::collections::HashMap;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

use agent_client_protocol_schema::v1 as acp;
use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::io::AsyncWrite;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use zylos_acp::agente::{servir, Motor, Permissao, Sessao};
use zylos_acp::cliente::{AnfitriaoPasta, ClienteAcp, Decisor, Recebido};
use zylos_acp::MotivoFim;

/// Copia tudo o que passa para uma lista, linha por linha, marcando o sentido.
struct Espiao<W> {
    dentro: W,
    sentido: &'static str,
    fio: Arc<Mutex<Vec<(&'static str, String)>>>,
    resto: Vec<u8>,
}

impl<W: AsyncWrite + Unpin> AsyncWrite for Espiao<W> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        let r = Pin::new(&mut self.dentro).poll_write(cx, buf);
        if let Poll::Ready(Ok(n)) = &r {
            let n = *n;
            self.resto.extend_from_slice(&buf[..n]);
            while let Some(i) = self.resto.iter().position(|b| *b == b'\n') {
                let linha: Vec<u8> = self.resto.drain(..=i).collect();
                let s = String::from_utf8_lossy(&linha).trim().to_string();
                if !s.is_empty() {
                    let sentido = self.sentido;
                    self.fio.lock().unwrap().push((sentido, s));
                }
            }
        }
        r
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.dentro).poll_flush(cx)
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.dentro).poll_shutdown(cx)
    }
}

/// Motor de roteiro: fala, planeja, pede permissão, edita pelo editor e roda um comando no
/// terminal do editor.
struct Roteiro {
    blocos: Mutex<Vec<Value>>,
    mcp: Mutex<Vec<Value>>,
}

#[async_trait]
impl Motor for Roteiro {
    fn carrega_sessoes(&self) -> bool {
        true
    }
    async fn nova_sessao(&self, _s: &Sessao, mcp: Vec<Value>) -> Result<(), String> {
        *self.mcp.lock().unwrap() = mcp;
        Ok(())
    }
    async fn carregar_sessao(&self, s: &Sessao, _mcp: Vec<Value>) -> Result<(), String> {
        s.fala_do_usuario("pergunta antiga");
        s.texto("resposta antiga");
        Ok(())
    }
    async fn prompt(
        &self,
        s: &Sessao,
        blocos: Vec<Value>,
        cancelar: CancellationToken,
    ) -> Result<MotivoFim, String> {
        *self.blocos.lock().unwrap() = blocos.clone();
        let texto = zylos_acp::texto_dos_blocos(&blocos);
        if texto.contains("durma") {
            s.texto("esperando…");
            cancelar.cancelled().await;
            return Ok(MotivoFim::Cancelado);
        }
        s.pensamento("vou editar o arquivo");
        s.plano(&[
            ("Editar nota.txt".into(), "in_progress".into()),
            ("Rodar git".into(), "pending".into()),
        ]);
        let alvo = s.cwd.join("nota.txt").to_string_lossy().into_owned();
        s.ferramenta(
            "t1",
            "Editar nota.txt",
            "edit",
            &json!({"caminho": alvo}),
            std::slice::from_ref(&alvo),
        );
        let tool_call = json!({
            "toolCallId": "t1", "title": "Editar nota.txt", "kind": "edit", "status": "pending",
            "content": [{"type": "diff", "path": alvo, "oldText": null, "newText": "olá do zylos\n"}],
        });
        match s.pedir_permissao(tool_call).await {
            Permissao::UmaVez | Permissao::Sempre => {}
            _ => {
                s.ferramenta_atualizada("t1", "failed", vec![]);
                s.texto("Não editei: a permissão foi recusada.");
                return Ok(MotivoFim::Fim);
            }
        }
        s.escrever_arquivo(&alvo, "olá do zylos\n")
            .await
            .map_err(|e| e.to_string())?;
        let lido = s
            .ler_arquivo(&alvo, Some(1), Some(1))
            .await
            .map_err(|e| e.to_string())?;
        s.ferramenta_atualizada(
            "t1",
            "completed",
            vec![json!({"type": "diff", "path": alvo, "oldText": null, "newText": lido})],
        );
        s.ferramenta("t2", "git --version", "execute", &json!({}), &[]);
        let saida = s
            .rodar_no_terminal("git", &["--version".into()], None, 4096, &cancelar, &|_| {})
            .await
            .map_err(|e| e.to_string())?;
        s.ferramenta_atualizada(
            "t2",
            if saida.codigo == Some(0) {
                "completed"
            } else {
                "failed"
            },
            vec![json!({"type": "content", "content": {"type": "text", "text": saida.saida}})],
        );
        s.plano(&[
            ("Editar nota.txt".into(), "completed".into()),
            ("Rodar git".into(), "completed".into()),
        ]);
        s.texto("Pronto.");
        Ok(MotivoFim::Fim)
    }
}

struct Fixo(Option<bool>);
#[async_trait]
impl Decisor for Fixo {
    async fn decidir(&self, _s: &str, _t: &Value) -> Option<bool> {
        self.0
    }
}

struct Cena {
    cliente: ClienteAcp,
    eventos: mpsc::UnboundedReceiver<Recebido>,
    fio: Arc<Mutex<Vec<(&'static str, String)>>>,
    motor: Arc<Roteiro>,
    pasta: tempfile::TempDir,
}

async fn cena(permite: Option<bool>) -> Cena {
    let pasta = tempfile::tempdir().unwrap();
    let (a_cliente, a_agente) = tokio::io::duplex(1 << 20);
    let (le_agente, escreve_agente) = tokio::io::split(a_agente);
    let (le_cliente, escreve_cliente) = tokio::io::split(a_cliente);
    let fio = Arc::new(Mutex::new(Vec::new()));
    let motor = Arc::new(Roteiro {
        blocos: Mutex::new(vec![]),
        mcp: Mutex::new(vec![]),
    });
    let esp_agente = Espiao {
        dentro: escreve_agente,
        sentido: "agente→cliente",
        fio: fio.clone(),
        resto: vec![],
    };
    tokio::spawn(servir(motor.clone(), le_agente, esp_agente));
    let (tx, rx) = mpsc::unbounded_channel();
    let anf = AnfitriaoPasta::novo(pasta.path(), true, true, Arc::new(Fixo(permite)), tx).unwrap();
    let esp_cliente = Espiao {
        dentro: escreve_cliente,
        sentido: "cliente→agente",
        fio: fio.clone(),
        resto: vec![],
    };
    let cliente = ClienteAcp::conectar(le_cliente, esp_cliente, Arc::new(anf))
        .await
        .unwrap();
    Cena {
        cliente,
        eventos: rx,
        fio,
        motor,
        pasta,
    }
}

fn atualizacoes(rx: &mut mpsc::UnboundedReceiver<Recebido>) -> Vec<Recebido> {
    let mut v = Vec::new();
    while let Ok(e) = rx.try_recv() {
        v.push(e);
    }
    v
}

fn tipos(evs: &[Recebido]) -> Vec<String> {
    evs.iter()
        .filter_map(|e| match e {
            Recebido::Atualizacao { update, .. } => {
                update["sessionUpdate"].as_str().map(str::to_string)
            }
            _ => None,
        })
        .collect()
}

/// Lê cada mensagem do fio com os tipos oficiais.
fn conferir_fio(fio: &[(&'static str, String)]) {
    let mut metodos: HashMap<(&str, i64), String> = HashMap::new();
    for (sentido, linha) in fio {
        let m: Value = serde_json::from_str(linha).unwrap();
        assert_eq!(m["jsonrpc"], "2.0", "{linha}");
        let do_cliente = *sentido == "cliente→agente";
        match (m["method"].as_str(), m.get("id")) {
            (Some(metodo), Some(id)) => {
                metodos.insert((sentido, id.as_i64().unwrap()), metodo.to_string());
                let r = if do_cliente {
                    acp::ClientRequest::from_method_and_params(metodo, &m["params"]).map(|_| ())
                } else {
                    acp::AgentRequest::from_method_and_params(metodo, &m["params"]).map(|_| ())
                };
                r.unwrap_or_else(|e| panic!("pedido fora da especificação: {e}\n{linha}"));
            }
            (Some(metodo), None) => {
                let r = if do_cliente {
                    acp::ClientNotification::from_method_and_params(metodo, &m["params"])
                        .map(|_| ())
                } else {
                    acp::AgentNotification::from_method_and_params(metodo, &m["params"]).map(|_| ())
                };
                r.unwrap_or_else(|e| panic!("notificação fora da especificação: {e}\n{linha}"));
            }
            (None, Some(id)) => {
                if m.get("error").is_some() {
                    continue;
                }
                let origem = if do_cliente {
                    "agente→cliente"
                } else {
                    "cliente→agente"
                };
                let metodo = metodos
                    .get(&(origem, id.as_i64().unwrap()))
                    .unwrap_or_else(|| panic!("resposta sem pedido: {linha}"));
                let r = if do_cliente {
                    acp::ClientResponse::from_method_and_result(metodo, m["result"].clone())
                        .map(|_| ())
                } else {
                    acp::AgentResponse::from_method_and_result(metodo, m["result"].clone())
                        .map(|_| ())
                };
                r.unwrap_or_else(|e| {
                    panic!("resposta a {metodo} fora da especificação: {e}\n{linha}")
                });
            }
            _ => panic!("mensagem estranha: {linha}"),
        }
    }
}

#[tokio::test]
async fn ida_e_volta_completa_com_permissao_arquivo_e_terminal() {
    let mut c = cena(Some(true)).await;
    assert_eq!(c.cliente.info["protocolVersion"], 1);
    assert_eq!(
        c.cliente.info["agentCapabilities"]["promptCapabilities"]["image"],
        false
    );
    assert_eq!(
        c.cliente.info["agentCapabilities"]["mcpCapabilities"]["http"],
        false
    );
    assert!(c.cliente.carrega_sessoes());
    let mcp = vec![json!({"name": "fs", "command": "/bin/mcp-fs", "args": [], "env": []})];
    let (sid, r) = c
        .cliente
        .nova_sessao(c.pasta.path(), mcp.clone())
        .await
        .unwrap();
    assert_eq!(r["modes"]["currentModeId"], "editar");
    assert_eq!(r["modes"]["availableModes"].as_array().unwrap().len(), 3);
    assert_eq!(*c.motor.mcp.lock().unwrap(), mcp);

    let blocos = vec![
        json!({"type": "text", "text": "edite a nota"}),
        json!({"type": "image", "mimeType": "image/png", "data": "iVBORw0KGgo="}),
        json!({"type": "resource", "resource": {"uri": "file:///x/a.rs", "text": "fn main(){}", "mimeType": "text/x-rust"}}),
        json!({"type": "resource_link", "uri": "file:///x/b.rs", "name": "b.rs"}),
    ];
    let fim = c.cliente.prompt(&sid, blocos.clone()).await.unwrap();
    assert_eq!(fim, MotivoFim::Fim);
    assert_eq!(*c.motor.blocos.lock().unwrap(), blocos);
    let t = zylos_acp::texto_dos_blocos(&blocos);
    assert!(
        t.contains("fn main(){}") && t.contains("[imagem]") && t.contains("b.rs"),
        "{t}"
    );

    assert_eq!(
        std::fs::read_to_string(c.pasta.path().join("nota.txt")).unwrap(),
        "olá do zylos\n"
    );
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    let evs = atualizacoes(&mut c.eventos);
    let ts = tipos(&evs);
    for esperado in [
        "agent_thought_chunk",
        "plan",
        "tool_call",
        "tool_call_update",
        "agent_message_chunk",
    ] {
        assert!(
            ts.iter().any(|t| t == esperado),
            "faltou {esperado}: {ts:?}"
        );
    }
    assert!(evs.iter().any(|e| matches!(
        e,
        Recebido::Permissao {
            permitida: Some(true),
            ..
        }
    )));
    assert!(evs
        .iter()
        .any(|e| matches!(e, Recebido::Arquivo { escrita: true, .. })));
    assert!(evs
        .iter()
        .any(|e| matches!(e, Recebido::Comando { comando } if comando == "git --version")));
    let saida_git = evs.iter().find_map(|e| match e {
        Recebido::Atualizacao { update, .. }
            if update["toolCallId"] == "t2" && update["status"] == "completed" =>
        {
            update["content"][0]["content"]["text"]
                .as_str()
                .map(str::to_string)
        }
        _ => None,
    });
    assert!(saida_git.unwrap_or_default().contains("git version"));

    // Modo e reabertura.
    c.cliente.trocar_modo(&sid, "perguntar").await.unwrap();
    assert!(c.cliente.trocar_modo(&sid, "nao-existe").await.is_err());
    c.cliente
        .carregar_sessao("antiga-1", c.pasta.path(), vec![])
        .await
        .unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    let ts = tipos(&atualizacoes(&mut c.eventos));
    assert!(ts.contains(&"current_mode_update".to_string()), "{ts:?}");
    assert!(ts.contains(&"user_message_chunk".to_string()), "{ts:?}");

    conferir_fio(&c.fio.lock().unwrap());
}

#[tokio::test]
async fn permissao_recusada_nao_edita() {
    let mut c = cena(Some(false)).await;
    let (sid, _) = c.cliente.nova_sessao(c.pasta.path(), vec![]).await.unwrap();
    let fim = c
        .cliente
        .prompt(&sid, vec![json!({"type": "text", "text": "edite"})])
        .await
        .unwrap();
    assert_eq!(fim, MotivoFim::Fim);
    assert!(!c.pasta.path().join("nota.txt").exists());
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let evs = atualizacoes(&mut c.eventos);
    assert!(evs.iter().any(|e| matches!(
        e,
        Recebido::Permissao {
            permitida: Some(false),
            ..
        }
    )));
    assert!(evs.iter().any(
        |e| matches!(e, Recebido::Atualizacao { update, .. } if update["status"] == "failed")
    ));
    conferir_fio(&c.fio.lock().unwrap());
}

#[tokio::test]
async fn cancelamento_termina_o_turno_com_cancelled() {
    let c = cena(Some(true)).await;
    let (sid, _) = c.cliente.nova_sessao(c.pasta.path(), vec![]).await.unwrap();
    let cli = Arc::new(c.cliente);
    let c2 = cli.clone();
    let s2 = sid.clone();
    let turno = tokio::spawn(async move {
        c2.prompt(&s2, vec![json!({"type": "text", "text": "durma"})])
            .await
    });
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    cli.cancelar(&sid);
    let fim = tokio::time::timeout(std::time::Duration::from_secs(5), turno)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(fim, MotivoFim::Cancelado);
    conferir_fio(&c.fio.lock().unwrap());
}

#[tokio::test]
async fn erros_do_protocolo() {
    let c = cena(Some(true)).await;
    // cwd relativo é recusado; sessão que não existe também.
    let e = c
        .cliente
        .nova_sessao(std::path::Path::new("relativo"), vec![])
        .await
        .unwrap_err();
    assert_eq!(e.codigo, -32602);
    let e = c.cliente.prompt("nao-existe", vec![]).await.unwrap_err();
    assert_eq!(e.codigo, -32602);
    let e = c
        .cliente
        .conexao()
        .pedir("metodo/inventado", json!({}))
        .await
        .unwrap_err();
    assert_eq!(e.codigo, -32601);
}

#[tokio::test]
async fn anfitriao_nao_deixa_sair_da_pasta() {
    let pasta = tempfile::tempdir().unwrap();
    let (tx, _rx) = mpsc::unbounded_channel();
    let a = AnfitriaoPasta::novo(pasta.path(), true, false, Arc::new(Fixo(None)), tx).unwrap();
    assert!(a.dentro("/etc/passwd").is_err());
    let fuga = pasta.path().join("../fora.txt");
    assert!(a.dentro(&fuga.to_string_lossy()).is_err());
    assert!(a.dentro("relativo.txt").is_err());
    let dentro = pasta.path().join("sub/novo.txt");
    assert!(a.dentro(&dentro.to_string_lossy()).is_ok());
    use zylos_acp::cliente::Anfitriao;
    let e = a
        .terminal(
            "terminal/create",
            &json!({"sessionId": "s", "command": "git"}),
        )
        .await
        .unwrap_err();
    assert!(e.mensagem.contains("não permitidos"));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/etc", pasta.path().join("link")).unwrap();
        assert!(a
            .dentro(&pasta.path().join("link/passwd").to_string_lossy())
            .is_err());
        // Link quebrado: escrever por ele criaria o arquivo fora da pasta.
        let alvo = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(
            alvo.path().join("nao-existe.txt"),
            pasta.path().join("quebrado"),
        )
        .unwrap();
        assert!(a
            .dentro(&pasta.path().join("quebrado").to_string_lossy())
            .is_err());
    }
}
