//! O `zylos-cli acp` emprestando o editor às ferramentas do bot (27.23 e 27.24): o binário de
//! verdade entre um editor falso (cliente ACP, com texto ainda não salvo e terminal) e um
//! gateway falso, que faz os pedidos das ferramentas.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::extract::{Path as Rota, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::process::Command;
use tokio::sync::mpsc;
use zylos_acp::cliente::{Anfitriao, ClienteAcp};
use zylos_acp::fichas::FichaAgente;
use zylos_acp::rpc::ErroRpc;
use zylos_ferramentas::editor::{Anuncio, Pedido, Resposta};
use zylos_ferramentas::{ErroFerramenta, Saida};

const PRAZO: Duration = Duration::from_secs(20);

fn proximo() -> u64 {
    static N: AtomicU64 = AtomicU64::new(1);
    N.fetch_add(1, Ordering::SeqCst)
}

#[derive(Default)]
struct EditorFalso {
    /// O texto aberto, salvo ou não, pelo caminho absoluto.
    abertos: Mutex<HashMap<PathBuf, String>>,
    lidos: Mutex<Vec<PathBuf>>,
    /// Saída e código de cada comando.
    terminais: Mutex<HashMap<String, (String, Option<i32>)>>,
    atualizacoes: Mutex<Vec<Value>>,
}

impl EditorFalso {
    fn abrir(&self, caminho: &Path, texto: &str) {
        let mut abertos = self.abertos.lock().unwrap();
        abertos.insert(caminho.to_path_buf(), texto.to_string());
    }

    fn aberto(&self, caminho: &Path) -> Option<String> {
        self.abertos.lock().unwrap().get(caminho).cloned()
    }
}

#[async_trait]
impl Anfitriao for EditorFalso {
    fn capacidades(&self) -> Value {
        json!({"fs": {"readTextFile": true, "writeTextFile": true}, "terminal": true})
    }

    fn atualizacao(&self, _sessao: &str, update: &Value) {
        self.atualizacoes.lock().unwrap().push(update.clone());
    }

    async fn permissao(&self, _s: &str, _t: &Value, _o: &[Value]) -> Option<String> {
        None
    }

    async fn ler_arquivo(&self, p: &Value) -> Result<Value, ErroRpc> {
        let caminho = PathBuf::from(p["path"].as_str().unwrap());
        self.lidos.lock().unwrap().push(caminho.clone());
        let texto = match self.aberto(&caminho) {
            Some(t) => t,
            None => {
                std::fs::read_to_string(&caminho).map_err(|e| ErroRpc::interno(e.to_string()))?
            }
        };
        Ok(json!({"content": texto}))
    }

    async fn escrever_arquivo(&self, p: &Value) -> Result<Value, ErroRpc> {
        let caminho = PathBuf::from(p["path"].as_str().unwrap());
        let texto = p["content"].as_str().unwrap();
        std::fs::write(&caminho, texto).map_err(|e| ErroRpc::interno(e.to_string()))?;
        self.abrir(&caminho, texto);
        Ok(Value::Null)
    }

    async fn terminal(&self, metodo: &str, p: &Value) -> Result<Value, ErroRpc> {
        if metodo == "terminal/create" {
            let args = p["args"].as_array().unwrap();
            let saida = Command::new(p["command"].as_str().unwrap())
                .args(args.iter().filter_map(Value::as_str))
                .current_dir(p["cwd"].as_str().unwrap())
                .output()
                .await
                .map_err(|e| ErroRpc::interno(e.to_string()))?;
            let id = format!("term-{}", proximo());
            let texto = String::from_utf8_lossy(&saida.stdout).into_owned();
            let mut terminais = self.terminais.lock().unwrap();
            terminais.insert(id.clone(), (texto, saida.status.code()));
            return Ok(json!({"terminalId": id}));
        }
        let (texto, codigo) =
            self.terminais.lock().unwrap()[p["terminalId"].as_str().unwrap()].clone();
        Ok(match metodo {
            "terminal/output" => {
                json!({"output": texto, "truncated": false, "exitStatus": {"exitCode": codigo}})
            }
            "terminal/wait_for_exit" => json!({"exitCode": codigo}),
            _ => Value::Null,
        })
    }
}

struct Gateway {
    /// Um gateway de antes do 27.23 não tem a rota da ponte.
    antigo: bool,
    ponte: Mutex<Option<(String, Anuncio)>>,
    pedidos: tokio::sync::Mutex<mpsc::UnboundedReceiver<Pedido>>,
    respostas: mpsc::UnboundedSender<Resposta>,
    executar: Mutex<Option<Value>>,
}

type G = State<Arc<Gateway>>;

async fn anunciar(State(g): G, Rota(id): Rota<String>, Json(a): Json<Anuncio>) -> StatusCode {
    if g.antigo {
        return StatusCode::NOT_FOUND;
    }
    *g.ponte.lock().unwrap() = Some((id, a));
    StatusCode::NO_CONTENT
}

async fn buscar(State(g): G) -> Json<Value> {
    let mut fila = g.pedidos.lock().await;
    let pedido = tokio::time::timeout(Duration::from_secs(1), fila.recv()).await;
    Json(json!({"pedidos": pedido.ok().flatten().into_iter().collect::<Vec<_>>()}))
}

async fn responder(State(g): G, Json(r): Json<Resposta>) -> StatusCode {
    g.respostas.send(r).unwrap();
    StatusCode::NO_CONTENT
}

async fn executar(State(g): G, Json(corpo): Json<Value>) -> Json<Value> {
    *g.executar.lock().unwrap() = Some(corpo);
    Json(json!({"execucao_id": "e1"}))
}

/// Um servidor MCP por HTTP com a ferramenta `ecoar`.
async fn mcp(Json(p): Json<Value>) -> Response {
    let resultado = match p["method"].as_str().unwrap() {
        "initialize" => json!({
            "protocolVersion": p["params"]["protocolVersion"],
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "eco", "version": "1"}
        }),
        "tools/list" => json!({"tools": [{
            "name": "ecoar",
            "description": "Devolve o texto.",
            "inputSchema": {"type": "object", "properties": {"texto": {"type": "string"}}}
        }]}),
        "tools/call" => {
            json!({"content": [{"type": "text", "text": p["params"]["arguments"]["texto"]}]})
        }
        _ => return StatusCode::ACCEPTED.into_response(),
    };
    Json(json!({"jsonrpc": "2.0", "id": p["id"], "result": resultado})).into_response()
}

struct Cena {
    _tmp: tempfile::TempDir,
    raiz: PathBuf,
    editor: Arc<EditorFalso>,
    gateway: Arc<Gateway>,
    pedidos: mpsc::UnboundedSender<Pedido>,
    respostas: mpsc::UnboundedReceiver<Resposta>,
    cliente: ClienteAcp,
    sessao: String,
}

/// `mcp`: a sessão abre com o servidor "Meu Eco".
async fn abrir_cena(com_mcp: bool, antigo: bool) -> Cena {
    let tmp = tempfile::tempdir().unwrap();
    let raiz = tmp.path().join("projeto");
    std::fs::create_dir_all(&raiz).unwrap();
    let (pedidos, fila) = mpsc::unbounded_channel();
    let (envio, respostas) = mpsc::unbounded_channel();
    let gateway = Arc::new(Gateway {
        antigo,
        ponte: Mutex::default(),
        pedidos: tokio::sync::Mutex::new(fila),
        respostas: envio,
        executar: Mutex::default(),
    });
    let concluida = json!({"id": "e1", "estado": "concluida", "resposta": "ok",
        "mensagens": [], "pendentes": [], "atualizada_em": "t"});
    let app = Router::new()
        .route(
            "/api/v1/bots",
            get(|| async { Json(json!({"bots": [{"nome": "calc"}]})) }),
        )
        .route("/api/v1/editor/pontes/:id", put(anunciar))
        .route("/api/v1/editor/pontes/:id/pedidos", get(buscar))
        .route("/api/v1/editor/pontes/:id/respostas", post(responder))
        .route("/api/v1/bots/:nome/executar", post(executar))
        .route("/api/v1/execucoes/:id", get(|| async { Json(concluida) }))
        .route(
            "/api/v1/aprovacoes",
            get(|| async { Json(json!({"aprovacoes": []})) }),
        )
        .route("/mcp", post(mcp))
        .with_state(gateway.clone());
    let porta = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", porta.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(porta, app).await.unwrap() });

    let ficha = FichaAgente {
        nome: "zylos".into(),
        comando: env!("CARGO_BIN_EXE_zylos-cli").into(),
        args: ["--gateway-url", &base, "acp", "--bot", "calc"]
            .map(String::from)
            .into(),
        env: [("HOME".to_string(), tmp.path().display().to_string())].into(),
        pasta: None,
        titulo: None,
        herdar_env: vec![],
    };
    let editor = Arc::new(EditorFalso::default());
    let cliente = ClienteAcp::abrir(&ficha, &raiz, editor.clone())
        .await
        .unwrap();
    let mcp = if com_mcp {
        vec![
            json!({"type": "http", "name": "Meu Eco", "url": format!("{base}/mcp"), "headers": []}),
        ]
    } else {
        vec![]
    };
    let (sessao, _) = cliente.nova_sessao(&raiz, mcp).await.unwrap();
    Cena {
        _tmp: tmp,
        raiz,
        editor,
        gateway,
        pedidos,
        respostas,
        cliente,
        sessao,
    }
}

/// O bot, no gateway, chama uma ferramenta.
async fn chamar(
    cena: &mut Cena,
    ferramenta: &str,
    argumentos: Value,
) -> Result<Saida, ErroFerramenta> {
    let id = format!("pedido-{}", proximo());
    cena.pedidos
        .send(Pedido::Chamar {
            id: id.clone(),
            ferramenta: ferramenta.into(),
            argumentos,
        })
        .unwrap();
    let r = tokio::time::timeout(PRAZO, cena.respostas.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(r.id, id);
    r.resultado.into()
}

fn texto(s: &Saida) -> String {
    json!(s)["partes"].to_string()
}

/// O corpo que chegou ao `/executar` depois de uma pergunta.
async fn perguntar(cena: &Cena) -> Value {
    let fala = vec![json!({"type": "text", "text": "oi"})];
    cena.cliente.prompt(&cena.sessao, fala).await.unwrap();
    cena.gateway.executar.lock().unwrap().clone().unwrap()
}

#[tokio::test]
async fn o_bot_le_o_que_ainda_nao_foi_salvo() {
    let mut cena = abrir_cena(false, false).await;
    let nota = cena.raiz.join("nota.txt");
    std::fs::write(&nota, "velho").unwrap();
    cena.editor.abrir(&nota, "novo");
    let lido = chamar(&mut cena, "arquivos.ler", json!({"caminho": "nota.txt"}))
        .await
        .unwrap();
    let dito = texto(&lido);
    assert!(dito.contains("novo") && !dito.contains("velho"), "{dito}");
}

#[tokio::test]
async fn a_escrita_passa_pelo_editor() {
    let mut cena = abrir_cena(false, false).await;
    let novo = cena.raiz.join("src/novo.txt");
    let pedido = json!({"caminho": "src/novo.txt", "conteudo": "olá"});
    chamar(&mut cena, "arquivos.escrever", pedido)
        .await
        .unwrap();
    assert_eq!(cena.editor.aberto(&novo).as_deref(), Some("olá"));

    // A edição parte do texto que a pessoa ainda não salvou.
    let rascunho = cena.raiz.join("rascunho.txt");
    std::fs::write(&rascunho, "antigo").unwrap();
    cena.editor.abrir(&rascunho, "antes, sem salvar");
    let pedido = json!({"caminho": "rascunho.txt", "antigo": "antes", "novo": "depois"});
    chamar(&mut cena, "arquivos.editar", pedido).await.unwrap();
    assert_eq!(
        cena.editor.aberto(&rascunho).as_deref(),
        Some("depois, sem salvar")
    );
}

#[tokio::test]
async fn caminho_fora_da_pasta_nao_chega_ao_editor() {
    let mut cena = abrir_cena(false, false).await;
    std::fs::write(cena.raiz.join("../fora.txt"), "segredo").unwrap();
    let lido = chamar(&mut cena, "arquivos.ler", json!({"caminho": "../fora.txt"})).await;
    assert!(lido.is_err(), "{lido:?}");
    assert!(cena.editor.lidos.lock().unwrap().is_empty());
}

#[cfg(unix)]
#[tokio::test]
async fn o_comando_roda_no_terminal_do_editor() {
    let mut cena = abrir_cena(false, false).await;
    let pedido = json!({"linguagem": "bash", "codigo": "pwd; exit 3"});
    let saida = chamar(&mut cena, "codigo.executar", pedido).await.unwrap();
    let dito = texto(&saida);
    assert!(dito.contains("/projeto"), "{dito}");
    assert!(dito.contains("código de saída: 3"), "{dito}");
    assert_eq!(saida.dados.unwrap()["falhou"], true);
    // A pessoa vê o terminal na conversa.
    let vistas = cena.editor.atualizacoes.lock().unwrap().clone();
    let terminal = |u: &Value| u["content"][0]["type"] == "terminal";
    assert!(vistas.iter().any(terminal), "{vistas:?}");
}

#[tokio::test]
async fn o_modo_perguntar_nao_muda_nada() {
    let mut cena = abrir_cena(true, false).await;
    cena.cliente
        .trocar_modo(&cena.sessao, "perguntar")
        .await
        .unwrap();
    for (ferramenta, pedido) in [
        (
            "arquivos.escrever",
            json!({"caminho": "a.txt", "conteudo": "não"}),
        ),
        (
            "codigo.executar",
            json!({"linguagem": "bash", "codigo": "touch a.txt"}),
        ),
        ("mcp.editor_meu_eco.ecoar", json!({"texto": "não"})),
    ] {
        let r = chamar(&mut cena, ferramenta, pedido).await;
        assert!(
            matches!(r, Err(ErroFerramenta::Negada(_))),
            "{ferramenta}: {r:?}"
        );
    }
    assert!(!cena.raiz.join("a.txt").exists());
    std::fs::write(cena.raiz.join("b.txt"), "lê bem").unwrap();
    let lido = chamar(&mut cena, "arquivos.ler", json!({"caminho": "b.txt"}))
        .await
        .unwrap();
    assert!(texto(&lido).contains("lê bem"));
}

#[tokio::test]
async fn o_mcp_do_editor_vira_ferramenta() {
    let mut cena = abrir_cena(true, false).await;
    let (_, anuncio) = cena.gateway.ponte.lock().unwrap().clone().unwrap();
    let nomes: Vec<_> = anuncio.mcp.iter().map(|f| f.nome.as_str()).collect();
    assert_eq!(nomes, ["mcp.editor_meu_eco.ecoar"]);
    let eco = chamar(
        &mut cena,
        "mcp.editor_meu_eco.ecoar",
        json!({"texto": "olá"}),
    )
    .await
    .unwrap();
    assert!(texto(&eco).contains("olá"));
}

#[tokio::test]
async fn a_pergunta_leva_a_ponte() {
    let cena = abrir_cena(false, false).await;
    let corpo = perguntar(&cena).await;
    let (id, anuncio) = cena.gateway.ponte.lock().unwrap().clone().unwrap();
    assert_eq!(corpo["editor"], id.as_str());
    assert!(anuncio.arquivos && anuncio.terminal && anuncio.mesma_maquina);
    assert_eq!(Path::new(&anuncio.pasta), cena.raiz);
}

#[tokio::test]
async fn com_gateway_antigo_a_conversa_segue_sem_a_ponte() {
    let cena = abrir_cena(true, true).await;
    let corpo = perguntar(&cena).await;
    assert!(corpo.get("editor").is_none(), "{corpo}");
}
