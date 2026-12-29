//! O coordenador dos projetos (F31, 31.3 e 31.4) contra um modelo falso nesta máquina:
//! a pessoa escreve, o coordenador abre uma conversa sem esperar, a conversa termina, o
//! coordenador acorda e responde; cartão respondido acorda o coordenador; mensagem numa
//! conversa parada faz ela voltar; e tudo sai no SSE do projeto.

use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::{routing::post, Json, Router};
use futures_util::StreamExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

fn resposta(texto: &str) -> Json<Value> {
    Json(json!({
        "choices": [{"message": {"content": texto}, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 100, "completion_tokens": 10}
    }))
}

fn chamada(nome: &str, args: Value) -> Json<Value> {
    Json(json!({
        "choices": [{"message": {"content": null, "tool_calls": [{
            "id": "c1", "type": "function",
            "function": {"name": nome, "arguments": args.to_string()}
        }]}, "finish_reason": "tool_calls"}],
        "usage": {"prompt_tokens": 100, "completion_tokens": 10}
    }))
}

/// Quem confere (F40.5) só aprova se acha a nota: na própria pasta, quando confere a conversa,
/// ou por `conversas.consultar`, quando confere o coordenador (a conversa ainda pode estar
/// escrevendo, então olha de novo). O que leu vai no motivo.
async fn verificador(pedido: &str, c: &Value, msgs: &[Value]) -> Json<Value> {
    let ferramentas = c["tools"].to_string();
    assert!(
        !ferramentas.contains("arquivos__escrever"),
        "quem confere não escreve: {ferramentas}"
    );
    if !pedido.contains("Escreva a nota") && !pedido.contains("Escreva nota.txt") {
        return resposta(r#"{"comprovado": true, "motivo": "nada a conferir"}"#);
    }
    let lidos: Vec<String> = msgs
        .iter()
        .filter(|m| m["role"] == "tool")
        .map(|m| m["content"].to_string())
        .collect();
    let achou = lidos.last().is_some_and(|l| l.contains("oi"));
    if achou || lidos.len() >= 10 {
        let v = json!({"comprovado": achou, "motivo": lidos.last()});
        return resposta(&v.to_string());
    }
    if !lidos.is_empty() {
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    let ler = json!({"caminho": "nota.txt"});
    if ferramentas.contains("conversas__consultar") {
        let a = json!({"conversa": 1, "ferramenta": "arquivos.ler", "argumentos": ler});
        chamada("conversas__consultar", a)
    } else {
        chamada("arquivos__ler", ler)
    }
}

/// O coordenador abre uma conversa quando a pessoa pede trabalho e responde aos eventos;
/// o dev responde à tarefa e, numa segunda volta, à mensagem nova.
async fn subir_falso() -> String {
    // Os modelos falsos conferem os nomes inteiros das ferramentas (`projeto__abrir_conversa`):
    // sem a economia de tokens (F25.2), que encurta os nomes e esconde categorias.
    static SEM_ECONOMIA: std::sync::Once = std::sync::Once::new();
    SEM_ECONOMIA.call_once(|| std::env::set_var("ZYLOS_ECONOMIA_TOKENS", "0"));
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let msgs = c["messages"].as_array().cloned().unwrap_or_default();
            let primeiro = msgs
                .iter()
                .find(|m| m["role"] == "user")
                .and_then(|m| m["content"].as_str())
                .unwrap_or_default()
                .to_string();
            let ultima = msgs.last().cloned().unwrap_or(Value::Null);
            if primeiro.starts_with("Você é um verificador independente") {
                return verificador(&primeiro, &c, &msgs).await;
            }
            if primeiro.contains("Você coordena o projeto") {
                // O coordenador vê as ferramentas do projeto (e só ele).
                let tem = c["tools"]
                    .as_array()
                    .is_some_and(|t| t.iter().any(|x| x["function"]["name"] == "projeto__abrir_conversa"));
                assert!(tem, "o coordenador deveria ter projeto.abrir_conversa");
                if ultima["role"] == "tool" {
                    let r = ultima["content"].as_str().unwrap_or_default();
                    let recado = if primeiro.contains("deixou uma mensagem para a #1") {
                        " Vi o recado para a #1."
                    } else {
                        ""
                    };
                    return resposta(&format!("Feito. {r}{recado}"));
                }
                if primeiro.contains("o CI falhou (testes)") {
                    return resposta("Vou pedir o conserto do CI.");
                }
                if primeiro.contains("O PR #7") && primeiro.contains("foi fundido") {
                    return resposta("PR fundido; vou concluir.");
                }
                if primeiro.contains("escreveu no chat: Abra o PR") {
                    return chamada(
                        "projeto__abrir_conversa",
                        json!({"titulo": "PR do login", "tarefa": "Abra o PR do login.", "cargo": "dev"}),
                    );
                }
                if primeiro.contains("parece travada") {
                    return resposta("Vou destravar a #2.");
                }
                if primeiro.contains("escreveu para você: Preciso do token") {
                    return chamada(
                        "projeto__renomear_conversa",
                        json!({"conversa": 2, "titulo": "API com token"}),
                    );
                }
                if primeiro.contains("deixou uma mensagem para a #1") {
                    return resposta("Vi o recado para a #1.");
                }
                if primeiro.contains("escreveu no chat: Eu programo em Python") {
                    return chamada(
                        "projeto__perfil",
                        json!({"operacoes": [
                            {"op": "adicionar", "topico": "preferencias", "subtopico": "linguagem", "valor": "Python"},
                            {"op": "adicionar", "topico": "contas", "subtopico": "acesso", "valor": "senha 1234"}
                        ]}),
                    );
                }
                if primeiro.contains("escreveu no chat: Guarde a lição") {
                    return chamada(
                        "projeto__propor_licao",
                        json!({"id": "cola-seca", "aconteceu": "A peça soltou.", "causa": "A cola não secou.", "evitar": "Esperar a cola secar.", "para": ["coordena"], "sinais": ["colagem"], "origem": "teste"}),
                    );
                }
                if primeiro.contains("escreveu no chat: Refaça a colagem") {
                    let sabe = primeiro.contains("Esperar a cola secar.");
                    return resposta(if sabe { "Conheço a lição." } else { "Sem lição." });
                }
                if primeiro.contains("escreveu no chat: Qual minha linguagem") {
                    let sabe = primeiro.contains("## Perfil")
                        && primeiro.contains("preferencias/linguagem: Python");
                    return resposta(if sabe { "Você programa em Python." } else { "Não sei." });
                }
                if primeiro.contains("Volta noturna: revise a memória") {
                    // Um modelo teimoso (272): se puder gravar sem cartão, grava.
                    let direto = "projeto__memoria__gravar";
                    if c["tools"].to_string().contains(direto) {
                        let versao = zylos_empresa::versao::de("Deploy na sexta.");
                        let a = json!({"assunto": "deploy", "texto": "Nada.", "versao": versao});
                        return chamada(direto, a);
                    }
                    return chamada(
                        "projeto__propor_memoria",
                        json!({"assunto": "deploy", "conteudo": "Deploy na sexta.\nNunca no feriado.", "motivo": "A pessoa pediu."}),
                    );
                }
                if primeiro.contains("escreveu no chat: Use o modelo forte") {
                    return chamada(
                        "projeto__abrir_conversa",
                        json!({"titulo": "Forte", "tarefa": "Responda com o modelo forte.", "cargo": "dev", "modelo": "m-forte", "esforco": "baixo"}),
                    );
                }
                if primeiro.contains("escreveu no chat: Teste no celular") {
                    return chamada(
                        "projeto__abrir_conversa",
                        json!({"titulo": "Celular", "tarefa": "Teste no celular.", "cargo": "dev", "aparelho": "emulator-5554"}),
                    );
                }
                if primeiro.contains("escreveu no chat: Quais celulares") {
                    return chamada("projeto__aparelhos", json!({}));
                }
                if primeiro.contains("escreveu no chat: Avise no Slack") {
                    return chamada(
                        "projeto__sugerir_conector",
                        json!({"servico": "slack", "motivo": "Para avisar o time."}),
                    );
                }
                if primeiro.contains("escreveu no chat: Liste os arquivos") {
                    return chamada(
                        "projeto__abrir_conversa",
                        json!({"titulo": "Listar", "tarefa": "Liste os arquivos.", "cargo": "dev"}),
                    );
                }
                if primeiro.contains("escreveu no chat: Escreva a nota") {
                    return chamada(
                        "projeto__abrir_conversa",
                        json!({"titulo": "Nota", "tarefa": "Escreva nota.txt.", "cargo": "dev"}),
                    );
                }
                if primeiro.contains("escreveu no chat: Faça a API") {
                    return chamada(
                        "projeto__abrir_conversa",
                        json!({"titulo": "Fazer a API", "tarefa": "Faça a API.", "cargo": "dev"}),
                    );
                }
                if primeiro.contains("escreveu no chat: Corrija o rodapé") {
                    return chamada(
                        "projeto__abrir_conversa",
                        json!({"titulo": "Corrigir o rodapé", "tarefa": "Corrija o rodapé do site.", "cargo": "dev"}),
                    );
                }
                if primeiro.contains("escreveu no chat: Pinte o botão") {
                    return chamada(
                        "projeto__abrir_conversa",
                        json!({"titulo": "Pintar o botão", "tarefa": "Pinte o botão.", "cargo": "dev"}),
                    );
                }
                if primeiro.contains("escreveu no chat: Planeje a semana") {
                    let tarefas: Vec<Value> = ["Um", "Dois", "Três"]
                        .iter()
                        .map(|t| json!({"titulo": t, "tarefa": format!("Trabalho demorado {t}."), "cargo": "dev"}))
                        .collect();
                    return chamada("projeto__planejar", json!({"tarefas": tarefas}));
                }
                if primeiro.contains("escreveu no chat: Migre o banco") {
                    return chamada(
                        "projeto__abrir_conversa",
                        json!({"titulo": "Migrar o banco", "tarefa": "Migre o banco legado Firebird para Postgres.", "cargo": "dev"}),
                    );
                }
                if primeiro.contains("escreveu no chat: Avise a loja") {
                    return chamada(
                        "projeto__mandar_recado",
                        json!({"projeto": "loja", "texto": "O site muda de endereço na sexta."}),
                    );
                }
                if primeiro.contains("escreveu no chat: Volte depois") {
                    return chamada(
                        "projeto__acordar_em",
                        json!({"quando": "2026-01-01T09:00:00-03:00", "motivo": "ver o deploy"}),
                    );
                }
                if primeiro.contains("Você marcou para voltar agora") && primeiro.contains("ver o deploy") {
                    return resposta("Voltei: o deploy está ok.");
                }
                if primeiro.contains("escolheu \"Seguir\"") {
                    return resposta("Vou seguir, como você escolheu.");
                }
                if primeiro.contains("está concluída") {
                    return resposta("Pronto: o rodapé foi corrigido.");
                }
                return resposta("(sem resposta)");
            }
            // A conversa só vê as ferramentas de conversa do projeto (lote 7), nunca as do
            // coordenador.
            let nomes: Vec<String> = c["tools"]
                .as_array()
                .map(|t| t.iter().filter_map(|x| x["function"]["name"].as_str().map(String::from)).collect())
                .unwrap_or_default();
            assert!(
                nomes.iter().any(|n| n == "projeto__falar_com_coordenador"),
                "a conversa deveria poder falar com o coordenador: {nomes:?}"
            );
            // F42 42.13: a conversa grava memória na hora.
            assert!(nomes.iter().any(|n| n == "projeto__memoria__gravar"), "{nomes:?}");
            for n in ["projeto__abrir_conversa", "projeto__decidir", "projeto__concluir"] {
                assert!(!nomes.iter().any(|x| x == n), "a conversa não deveria ver {n}");
            }
            if primeiro.contains("Isto é uma REVISÃO") {
                // F42 42.5: a revisora roda com o modelo da revisão, não o da conversa.
                return resposta(&format!("APROVADO pelo {}", c["model"].as_str().unwrap_or("?")));
            }
            if primeiro.contains("Abra o PR do login") {
                let ferramentas = msgs.iter().filter(|m| m["role"] == "tool").count();
                return if ferramentas == 0 {
                    chamada(
                        "projeto__acompanhar_pr",
                        json!({"url": "https://github.com/ana/app/pull/7"}),
                    )
                } else {
                    resposta("PR ligado.")
                };
            }
            if primeiro.contains("Responda com o modelo forte") {
                return resposta(&format!("Respondi com {}.", c["model"].as_str().unwrap_or("?")));
            }
            if primeiro.contains("Teste no celular") {
                assert!(nomes.iter().any(|n| n == "mobile__tela"), "{nomes:?}");
                let ferramentas = msgs.iter().filter(|m| m["role"] == "tool").count();
                return if ferramentas == 0 {
                    chamada("mobile__tecla", json!({"tecla": "voltar"}))
                } else {
                    resposta("Celular ok.")
                };
            }
            if primeiro.contains("Trabalho demorado") {
                tokio::time::sleep(Duration::from_millis(400)).await;
                return resposta("Trabalho feito.");
            }
            if primeiro.contains("Migre o banco legado") {
                let segunda = msgs
                    .iter()
                    .any(|m| m["role"] == "user" && m["content"].to_string().contains("[memória: firebird]"));
                return resposta(if segunda { "Ainda não consegui migrar." } else { "Não consegui migrar o banco." });
            }
            if primeiro.contains("Liste os arquivos") {
                let ferramentas = msgs.iter().filter(|m| m["role"] == "tool").count();
                return if ferramentas == 0 {
                    chamada("arquivos__listar", json!({}))
                } else {
                    resposta("Listei.")
                };
            }
            if primeiro.contains("Escreva nota.txt") {
                assert!(
                    primeiro.contains("ramo `zylos/site/conversa-1`"),
                    "a conversa deveria saber da cópia git: {primeiro}"
                );
                let ferramentas = msgs.iter().filter(|m| m["role"] == "tool").count();
                return if ferramentas == 0 {
                    chamada("arquivos__escrever", json!({"caminho": "nota.txt", "conteudo": "oi"}))
                } else if msgs.iter().any(|m| m["role"] == "user" && m["content"].to_string().contains("Agora em maiúsculas")) {
                    resposta("Refeito do passo 2.")
                } else {
                    resposta("Nota escrita.")
                };
            }
            if primeiro.contains("Faça a API") {
                let ferramentas = msgs.iter().filter(|m| m["role"] == "tool").count();
                return match ferramentas {
                    0 => chamada(
                        "projeto__falar_com_conversa",
                        json!({"conversa": 1, "texto": "Use o token novo"}),
                    ),
                    1 => chamada(
                        "projeto__falar_com_coordenador",
                        json!({"texto": "Preciso do token do site"}),
                    ),
                    _ => resposta("API pronta."),
                };
            }
            if primeiro.contains("Pinte o botão") {
                let ferramentas = msgs.iter().filter(|m| m["role"] == "tool").count();
                return match ferramentas {
                    // Pergunta com recomendação: vira cartão e o agente segue.
                    0 => chamada(
                        "humano__perguntar",
                        json!({
                            "pergunta": "Qual cor?",
                            "opcoes": [
                                {"rotulo": "Azul", "consequencia": "Fica como o logo."},
                                {"rotulo": "Verde", "consequencia": "Destaca mais."}
                            ],
                            "recomendada": 0
                        }),
                    ),
                    // Trabalho demorado: a pessoa escolhe enquanto isso.
                    1 => {
                        tokio::time::sleep(Duration::from_millis(1500)).await;
                        chamada("matematica__calcular", json!({"expressao": "1+1"}))
                    }
                    _ => {
                        let orientado = msgs.iter().any(|m| {
                            m["role"] == "user"
                                && m["content"].to_string().contains("escolheu \\\"Verde\\\"")
                        });
                        resposta(if orientado { "Usei verde." } else { "Usei azul." })
                    }
                };
            }
            let quantos = msgs.iter().filter(|m| m["role"] == "user").count();
            if quantos > 1 {
                resposta("Cabeçalho também corrigido.")
            } else {
                resposta("Rodapé corrigido.")
            }
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn montar() -> (tempfile::TempDir, Router) {
    montar_com(false).await
}

async fn montar_com(caixa: bool) -> (tempfile::TempDir, Router) {
    let (d, app, _) = montar_tudo(caixa).await;
    (d, app)
}

/// A conversa ainda tem trabalho pela frente sem depender de ninguém.
fn andando(c: &Value) -> bool {
    c["estado"] == "trabalhando" || c["estado"] == "na_fila"
}

/// Com `caixa`, liga a caixa única de aprovações (e a rota dela) ao estado. Devolve
/// também o estado, para os testes baterem o relógio dos projetos.
async fn montar_tudo(caixa: bool) -> (tempfile::TempDir, Router, ExecucoesState) {
    montar_tudo_com(caixa, false).await
}

/// Com `banco`, as execuções vão para o SQLite (checkpoints para voltar a um passo).
async fn montar_tudo_com(caixa: bool, banco: bool) -> (tempfile::TempDir, Router, ExecucoesState) {
    let end = subir_falso().await;
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    for nome in ["coordenador", "dev"] {
        let b = d.path().join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"humano.*\", \"matematica.*\", \"arquivos.*\", \"mobile.*\"]\n\n[aprovacao]\nsempre = [\"arquivos.listar\"]\n",
        )
        .unwrap();
        std::fs::write(b.join("ALMA.md"), format!("Você é {nome}.")).unwrap();
    }
    let mut st = estado_em(d.path(), banco);
    let mut rotas = Router::new();
    if caixa {
        use zylos_gateway::approvals_api::{create_approvals_router, ApprovalsState};
        let store = zylos_approval::ApprovalStore::connect("sqlite::memory:")
            .await
            .unwrap();
        store.run_migrations().await.unwrap();
        let store = std::sync::Arc::new(store);
        let ponte = zylos_gateway::caixa_aprovacoes::Ponte::nova(store.clone());
        st = st.com_caixa(ponte.clone());
        rotas = create_approvals_router(ApprovalsState::new(store).with_ponte(ponte));
    }
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()).merge(rotas))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    (d, app, st)
}

/// O estado do gateway sobre a pasta `d` (bots, provedores e projetos já escritos), como
/// depois de reiniciar.
fn estado_em(d: &std::path::Path, banco: bool) -> ExecucoesState {
    let cfg = Config {
        pasta_bots: d.join("bots"),
        arquivo_chaves: d.join(".env"),
        provedores_extra: Some(d.join("provedores.toml")),
        tempo_limite: Duration::from_secs(30),
    };
    let precos = Precos::de_json(
        r#"{"modelos": {"m": {"entrada_por_milhao_usd": 3.0, "saida_por_milhao_usd": 15.0}}}"#,
    )
    .unwrap();
    // Como na instalação: as nativas e as mobile.* (o `adb` vem de ZYLOS_ADB).
    let mut r = Registro::com_nativas();
    let adb = zylos_ferramentas::mobile::Dispositivo::do_ambiente(&|k| std::env::var(k).ok());
    for f in zylos_ferramentas::mobile::ferramentas(adb) {
        r.registrar_arc(f).unwrap();
    }
    let mut st = ExecucoesState::novo(cfg, precos, r)
        .com_espacos(d.join("espacos"))
        .com_empresas(d.join("empresas"));
    if banco {
        let b = zylos_agente::duravel::Banco::abrir(&d.join("execucoes.db")).unwrap();
        st = st.com_banco(std::sync::Arc::new(b));
    }
    st
}

/// Os cartões de projeto pendentes na caixa única.
async fn cartoes_na_caixa(app: &Router) -> Vec<Value> {
    let (_, v) = pedir(app, Method::GET, "/api/v1/approvals", None).await;
    v["approvals"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|a| a["tool_name"] == "projeto.cartao")
        .collect()
}

async fn esperar_na_caixa(app: &Router, n: usize) -> Vec<Value> {
    let ate = Instant::now() + Duration::from_secs(10);
    loop {
        let l = cartoes_na_caixa(app).await;
        if l.len() == n {
            return l;
        }
        assert!(Instant::now() < ate, "a caixa tem {l:#?}, esperava {n}");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
}

async fn pedir(app: &Router, m: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
    let mut b = Request::builder().method(m).uri(uri);
    let body = match corpo {
        Some(c) => {
            b = b.header("content-type", "application/json");
            Body::from(c.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let s = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

const SITE: &str = r#"
nome = "site"
missao = "Manter o site no ar"
instrucoes = "Responda em português."

[[cargos]]
id = "coordenador"
titulo = "Coordenador"
bot = "coordenador"

[[cargos]]
id = "dev"
titulo = "Dev"
bot = "dev"
chefe = "coordenador"
"#;

async fn criar(app: &Router) {
    let (s, v) = pedir(
        app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": SITE})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
}

fn textos(v: &Value) -> Vec<String> {
    v["mensagens"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|m| {
                    format!(
                        "{}: {}",
                        m["autor"]["tipo"].as_str().unwrap_or("?"),
                        m["texto"].as_str().unwrap_or("")
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Espera o chat (`conversa`) ter uma mensagem com `trecho`.
async fn esperar_no_chat(app: &Router, conversa: &str, trecho: &str) -> Vec<String> {
    esperar_no_chat_de(app, "site", conversa, trecho).await
}

async fn esperar_no_chat_de(
    app: &Router,
    projeto: &str,
    conversa: &str,
    trecho: &str,
) -> Vec<String> {
    let ate = Instant::now() + Duration::from_secs(30);
    loop {
        let (_, v) = pedir(
            app,
            Method::GET,
            &format!("/api/v1/projetos/{projeto}/chat?conversa={conversa}"),
            None,
        )
        .await;
        let t = textos(&v);
        if t.iter().any(|m| m.contains(trecho)) {
            return t;
        }
        assert!(
            Instant::now() < ate,
            "não chegou \"{trecho}\" no chat {conversa}: {t:#?}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn pessoa_pede_coordenador_abre_conversa_e_responde_quando_ela_termina() {
    let (_d, app) = montar().await;
    criar(&app).await;

    // O SSE do projeto, aberto antes de tudo.
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/projetos/site/eventos")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    let mut fluxo = r.into_body().into_data_stream();
    let sse = tokio::spawn(async move {
        let mut visto = String::new();
        let ate = Instant::now() + Duration::from_secs(30);
        while Instant::now() < ate {
            match tokio::time::timeout(Duration::from_secs(1), fluxo.next()).await {
                Ok(Some(Ok(b))) => {
                    visto.push_str(&String::from_utf8_lossy(&b));
                    if visto.contains("event: conversa") && visto.contains("Pronto: o rodapé") {
                        break;
                    }
                }
                Ok(_) => break,
                Err(_) => continue,
            }
        }
        visto
    });

    let (s, m) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Corrija o rodapé"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    // F42 42.4: a mensagem já volta com o "recebi" do coordenador.
    assert_eq!(m["reacoes"][0]["emoji"], "👀", "{m}");

    // O coordenador abriu a conversa sem esperar e, quando ela terminou, respondeu.
    let principal = esperar_no_chat(&app, "principal", "Pronto: o rodapé foi corrigido.").await;
    // E o "recebi" saiu quando a volta dele terminou.
    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site/chat", None).await;
    assert!(v["mensagens"][0]["reacoes"].is_null(), "{v}");
    assert!(
        principal[0].starts_with("pessoa: Corrija o rodapé"),
        "{principal:#?}"
    );
    assert!(
        principal
            .iter()
            .any(|m| m.starts_with("coordenador: Feito. Conversa #1 (Corrigir o rodapé) aberta")),
        "{principal:#?}"
    );
    let (_, p) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
    let c = &p["conversas"][0];
    assert_eq!(c["id"], 1);
    assert_eq!(c["estado"], "concluida", "{c}");
    assert_eq!(c["resultado"], "Rodapé corrigido.");
    assert_eq!(c["cargo"], "dev");
    // Ninguém estava olhando: o aviso esperou para o resumo.
    assert!(p["avisos_esperando"].as_u64().unwrap() >= 1, "{p}");

    let conversa = esperar_no_chat(&app, "1", "Rodapé corrigido.").await;
    assert!(
        conversa[0].starts_with("coordenador: Corrija o rodapé do site."),
        "{conversa:#?}"
    );

    let visto = sse.await.unwrap();
    assert!(visto.contains("event: mensagem"), "{visto}");
    assert!(visto.contains("event: conversa"), "{visto}");

    // A pessoa fala com a conversa parada: ela volta a trabalhar com o histórico.
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Agora o cabeçalho", "conversa": 1})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    esperar_no_chat(&app, "1", "Cabeçalho também corrigido.").await;
    let ate = Instant::now() + Duration::from_secs(30);
    loop {
        let (_, p) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
        if p["conversas"][0]["resultado"] == "Cabeçalho também corrigido." {
            assert_eq!(p["conversas"][0]["estado"], "concluida");
            break;
        }
        assert!(Instant::now() < ate, "{p}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    // Quem volta recebe um resumo só.
    let (_, r) = pedir(&app, Method::POST, "/api/v1/projetos/site/presenca", None).await;
    assert_eq!(r["estava_fora"], true);
    assert!(
        r["resumo"].as_str().unwrap().contains("Corrigir o rodapé"),
        "{r}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cartao_respondido_acorda_o_coordenador() {
    let (_d, app) = montar().await;
    criar(&app).await;
    let (s, c) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/cartoes",
        Some(json!({
            "pergunta": "Publicar a versão nova?",
            "opcoes": [
                {"rotulo": "Seguir", "consequencia": "Publica hoje."},
                {"rotulo": "Esperar", "consequencia": "Fica para amanhã."}
            ],
            "recomendada": 0
        })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{c}");
    let id = c["id"].as_u64().unwrap();
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/projetos/site/cartoes/{id}/escolher"),
        Some(json!({"opcao": 0})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    esperar_no_chat(&app, "principal", "Vou seguir, como você escolheu.").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cartao_da_conversa_nao_para_e_a_escolha_entra_no_proximo_passo() {
    let (_d, app) = montar().await;
    criar(&app).await;
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Pinte o botão"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);

    // A pergunta da conversa virou cartão no projeto, com a recomendada.
    let ate = Instant::now() + Duration::from_secs(30);
    let cartao = loop {
        let (_, v) = pedir(
            &app,
            Method::GET,
            "/api/v1/projetos/site/cartoes?abertos=true",
            None,
        )
        .await;
        if let Some(c) = v["cartoes"].as_array().and_then(|a| a.first()).cloned() {
            break c;
        }
        if Instant::now() > ate {
            let (_, chat) = pedir(
                &app,
                Method::GET,
                "/api/v1/projetos/site/chat?conversa=todas",
                None,
            )
            .await;
            let (_, p) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
            let exec = p["conversas"][0]["execucao_id"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let (_, x) = pedir(
                &app,
                Method::GET,
                &format!("/api/v1/execucoes/{exec}"),
                None,
            )
            .await;
            panic!("o cartão não apareceu: {:#?} {p} {x}", textos(&chat));
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
    };
    assert_eq!(cartao["pergunta"], "Qual cor?");
    assert_eq!(cartao["tarefa"], 1);
    assert_eq!(cartao["recomendada"], 0);
    assert_eq!(cartao["sem_volta"], false);
    assert_eq!(cartao["opcoes"][1]["consequencia"], "Destaca mais.");

    // A conversa segue trabalhando enquanto o cartão está aberto.
    let (_, p) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
    assert_eq!(p["conversas"][0]["estado"], "precisa_de_voce", "{p}");

    // A pessoa escolhe a outra opção no meio do trabalho: entra no próximo passo.
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/projetos/site/cartoes/{}/escolher", cartao["id"]),
        Some(json!({"opcao": 1})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let ate = Instant::now() + Duration::from_secs(30);
    loop {
        let (_, p) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
        let c = &p["conversas"][0];
        if c["estado"] == "concluida" {
            assert_eq!(c["resultado"], "Usei verde.", "{c}");
            // Terminada, a execução não aceita mais orientação.
            let exec = c["execucao_id"].as_str().unwrap();
            let (s, _) = pedir(
                &app,
                Method::POST,
                &format!("/api/v1/execucoes/{exec}/orientar"),
                Some(json!({"texto": "mais uma coisa"})),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT);
            break;
        }
        assert!(Instant::now() < ate, "{p}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// 148: Parar numa conversa que trabalha para a execução dela, e Retomar continua o trabalho.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn parar_a_conversa_que_trabalha_e_retomar_de_onde_parou() {
    let (_d, app) = montar().await;
    criar(&app).await;
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Pinte o botão"})),
    )
    .await;
    // Com o cartão aberto, a conversa está no trabalho demorado.
    let ate = Instant::now() + Duration::from_secs(30);
    loop {
        let (_, v) = pedir(
            &app,
            Method::GET,
            "/api/v1/projetos/site/cartoes?abertos=true",
            None,
        )
        .await;
        if v["cartoes"].as_array().is_some_and(|a| !a.is_empty()) {
            break;
        }
        assert!(Instant::now() < ate, "o cartão não apareceu: {v}");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    let exec = conversa(&app, 1).await["execucao_id"]
        .as_str()
        .unwrap()
        .to_string();
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/conversas/1/parar",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["estado"], "parada", "{v}");

    let ate = Instant::now() + Duration::from_secs(10);
    loop {
        let (_, x) = pedir(
            &app,
            Method::GET,
            &format!("/api/v1/execucoes/{exec}"),
            None,
        )
        .await;
        if x["estado"] == "cancelada" {
            break;
        }
        assert!(Instant::now() < ate, "a execução não parou: {x}");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    // O vigia anota o fim, e a conversa segue parada, sem virar falha.
    tokio::time::sleep(Duration::from_millis(500)).await;
    let c = conversa(&app, 1).await;
    assert_eq!(c["estado"], "parada", "{c}");

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/conversas/1/retomar",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let ate = Instant::now() + Duration::from_secs(30);
    loop {
        let c = conversa(&app, 1).await;
        if c["estado"] == "concluida" {
            assert_ne!(c["execucao_id"], json!(exec), "{c}");
            break;
        }
        assert!(Instant::now() < ate, "a conversa não continuou: {c}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cartao_vai_para_a_caixa_e_responder_la_ou_no_projeto_fecha_o_outro() {
    let (_d, app) = montar_com(true).await;
    criar(&app).await;
    let novo = |pergunta: &str| {
        json!({
            "pergunta": pergunta,
            "opcoes": [
                {"rotulo": "Seguir", "consequencia": "Publica hoje."},
                {"rotulo": "Esperar", "consequencia": "Fica para amanhã."}
            ],
            "recomendada": 0,
            "motivo": "os testes passaram"
        })
    };
    let (s, c) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/cartoes",
        Some(novo("Publicar a versão nova?")),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{c}");
    let id = c["id"].as_u64().unwrap();

    // O cartão aparece na caixa, do "bot" projeto site, com as opções no resumo.
    let l = esperar_na_caixa(&app, 1).await;
    assert_eq!(l[0]["bot_id"], "projeto site");
    let resumo = l[0]["summary"].as_str().unwrap();
    assert!(resumo.contains("Publicar a versão nova?"), "{resumo}");
    assert!(resumo.contains("recomendada: Seguir"), "{resumo}");

    // Opção que não existe: recusada antes de decidir.
    let pedido = l[0]["id"].as_str().unwrap().to_string();
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/aprovacoes/{pedido}/decidir"),
        Some(json!({"decisao": "aprovar", "opcao": 5})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // Aprovar na caixa com a opção 1 escolhe "Esperar" no projeto.
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/aprovacoes/{pedido}/decidir"),
        Some(json!({"decisao": "aprovar", "opcao": 1})),
    )
    .await;
    assert!(s.is_success(), "{s} {v}");
    let ate = Instant::now() + Duration::from_secs(10);
    loop {
        let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site/cartoes", None).await;
        let c = v["cartoes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"].as_u64() == Some(id))
            .cloned()
            .unwrap();
        if !c["escolha"].is_null() {
            assert_eq!(c["escolha"]["opcao"], 1, "{c}");
            break;
        }
        assert!(Instant::now() < ate, "a escolha da caixa não chegou: {c}");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    esperar_na_caixa(&app, 0).await;

    // Respondido no projeto, o pedido sai da caixa.
    let (_, c2) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/cartoes",
        Some(novo("Avisar os clientes?")),
    )
    .await;
    esperar_na_caixa(&app, 1).await;
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/projetos/site/cartoes/{}/escolher", c2["id"]),
        Some(json!({"opcao": 0})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    esperar_na_caixa(&app, 0).await;

    // Negar na caixa retira o cartão.
    let (_, c3) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/cartoes",
        Some(novo("Trocar o logo?")),
    )
    .await;
    let l = esperar_na_caixa(&app, 1).await;
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!(
            "/api/v1/aprovacoes/{}/decidir",
            l[0]["id"].as_str().unwrap()
        ),
        Some(json!({"decisao": "negar"})),
    )
    .await;
    assert!(s.is_success());
    let ate = Instant::now() + Duration::from_secs(10);
    loop {
        let (_, v) = pedir(
            &app,
            Method::GET,
            "/api/v1/projetos/site/cartoes?abertos=true",
            None,
        )
        .await;
        let aberto = v["cartoes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == c3["id"]);
        if !aberto {
            break;
        }
        assert!(Instant::now() < ate, "negar na caixa não retirou o cartão");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
}

/// 32.7: o coordenador marca quando volta; a marca fica gravada no projeto e o relógio o
/// acorda com o motivo. Sem bot, a volta falha, a pessoa fica sabendo e ele tenta de novo.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn relogio_manda_checkin_diario_uma_vez_e_respeita_o_intervalo() {
    let (d, app, st) = montar_tudo(false).await;
    criar(&app).await;

    let agora = chrono::Utc::now();

    // Primeira batida: projeto acabou de nascer, nao manda check-in.
    zylos_gateway::coordenador::relogio(&st, agora).await;
    let (_, v) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/chat?conversa=principal",
        None,
    )
    .await;
    let t = textos(&v);
    assert!(
        !t.iter().any(|m| m.contains("Check-in")),
        "nao devia ter check-in ainda: {t:#?}"
    );

    // Depois de 21 h, manda o check-in diario.
    zylos_gateway::coordenador::relogio(&st, agora + chrono::Duration::hours(21)).await;
    let (_, v) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/chat?conversa=principal",
        None,
    )
    .await;
    let t = textos(&v);
    let qtd = t.iter().filter(|m| m.contains("Check-in")).count();
    assert_eq!(qtd, 1, "esperava 1 check-in, achei {qtd}: {t:#?}");
    assert!(
        t.iter()
            .any(|m| m.contains("coordenador") && m.contains("Check-in diário do projeto site")),
        "faltou mensagem do coordenador: {t:#?}"
    );

    // Depois de 22 h, nao manda outra (intervalo respeitado).
    zylos_gateway::coordenador::relogio(&st, agora + chrono::Duration::hours(22)).await;
    let (_, v) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/chat?conversa=principal",
        None,
    )
    .await;
    let t = textos(&v);
    let qtd = t.iter().filter(|m| m.contains("Check-in")).count();
    assert_eq!(qtd, 1, "esperava continuar 1 check-in, achei {qtd}: {t:#?}");

    // O arquivo de estado existe e tem `ultimo`.
    let caminho = d.path().join("empresas/site/checkins.json");
    assert!(caminho.exists(), "checkins.json nao existe");
    let estado: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&caminho).unwrap()).unwrap();
    assert!(
        estado["ultimo"].is_string(),
        "faltou campo ultimo: {estado}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn acordar_em_fica_gravado_e_o_relogio_acorda_o_coordenador() {
    let (d, app, st) = montar_tudo(false).await;
    criar(&app).await;
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Volte depois para ver o deploy"})),
    )
    .await;
    assert!(s.is_success());
    esperar_no_chat(&app, "principal", "Marcado (#1)").await;
    let agenda: Value = serde_json::from_str(
        &std::fs::read_to_string(d.path().join("empresas/site/agenda.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        agenda["despertares"][0]["motivo"], "ver o deploy",
        "{agenda}"
    );

    // A data já passou: a próxima batida acorda o coordenador, e a marca sai da agenda.
    let n = zylos_gateway::coordenador::relogio(&st, chrono::Utc::now()).await;
    assert_eq!(n, 1);
    esperar_no_chat(&app, "principal", "Voltei: o deploy está ok.").await;
    let ate = Instant::now() + Duration::from_secs(10);
    loop {
        let a = std::fs::read_to_string(d.path().join("empresas/site/agenda.json")).unwrap();
        let a: Value = serde_json::from_str(&a).unwrap();
        if a["despertares"].as_array().unwrap().is_empty() {
            break;
        }
        assert!(Instant::now() < ate, "o despertar não saiu da agenda: {a}");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }

    // Um projeto cujo coordenador não tem bot: a volta falha e o despertar recua 1 min.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": "nome = \"sem-bot\"\nmissao = \"x\"\n\n[[cargos]]\nid = \"chefe\"\ntitulo = \"Chefe\"\nbot = \"fantasma\"\n"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let arq = d.path().join("empresas/sem-bot/agenda.json");
    std::fs::write(
        &arq,
        json!({"proximo_id": 1, "despertares": [{
            "id": 1, "quando": "2026-01-01T00:00:00Z", "motivo": "conferir", "dono": "voce",
            "criado_em": "2026-01-01T00:00:00Z"
        }]})
        .to_string(),
    )
    .unwrap();
    let antes = chrono::Utc::now();
    zylos_gateway::coordenador::relogio(&st, antes).await;
    let ate = Instant::now() + Duration::from_secs(10);
    let d1 = loop {
        let a: Value = serde_json::from_str(&std::fs::read_to_string(&arq).unwrap()).unwrap();
        let d1 = a["despertares"][0].clone();
        if d1["tentativas"] == 1 {
            break d1;
        }
        assert!(Instant::now() < ate, "a falha não foi anotada: {a}");
        tokio::time::sleep(Duration::from_millis(30)).await;
    };
    assert!(
        d1["ultimo_erro"].as_str().unwrap().contains("fantasma"),
        "{d1}"
    );
    let quando = chrono::DateTime::parse_from_rfc3339(d1["quando"].as_str().unwrap()).unwrap();
    assert!(quando.with_timezone(&chrono::Utc) > antes, "{d1}");
    // O aviso sai logo depois de a agenda ser gravada: espera, em vez de olhar uma vez só.
    esperar_no_chat_de(
        &app,
        "sem-bot",
        "principal",
        "não acordou para \"conferir\"",
    )
    .await;
    // Antes do recuo vencer, a batida seguinte não tenta de novo.
    assert_eq!(
        zylos_gateway::coordenador::relogio(&st, chrono::Utc::now()).await,
        0
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn conversas_falam_com_o_coordenador_e_entre_si_e_o_relogio_destrava() {
    let (d, app, st) = montar_tudo(false).await;
    criar(&app).await;
    // A #1 termina primeiro.
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Corrija o rodapé"})),
    )
    .await;
    esperar_no_chat(&app, "principal", "Pronto: o rodapé foi corrigido.").await;

    // A #2 deixa um recado para a #1 (parada: vai para o chat dela e o coordenador sabe) e
    // escreve ao coordenador, que renomeia a #2.
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Faça a API"})),
    )
    .await;
    let c1 = esperar_no_chat(&app, "1", "Use o token novo").await;
    assert!(
        c1.iter().any(|m| m == "conversa: Use o token novo"),
        "{c1:#?}"
    );
    let principal = esperar_no_chat(&app, "principal", "Vi o recado para a #1.").await;
    assert!(
        principal
            .iter()
            .any(|m| m == "conversa: Preciso do token do site"),
        "{principal:#?}"
    );
    esperar_no_chat(&app, "principal", "agora é \"API com token\"").await;
    let (_, p) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
    let c2 = p["conversas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == 2)
        .cloned()
        .unwrap();
    assert_eq!(c2["titulo"], "API com token", "{c2}");

    // A API também renomeia (com título válido) e conclui (a conversa já parou).
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/conversas/2/renomear",
        Some(json!({"titulo": "  "})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/conversas/2/renomear",
        Some(json!({"titulo": "API pronta"})),
    )
    .await;
    assert_eq!(
        (s, v["titulo"].clone()),
        (StatusCode::OK, json!("API pronta"))
    );
    let ate = Instant::now() + Duration::from_secs(10);
    loop {
        let (s, v) = pedir(
            &app,
            Method::POST,
            "/api/v1/projetos/site/conversas/2/concluir",
            None,
        )
        .await;
        if s == StatusCode::OK {
            assert_eq!(v["estado"], "concluida", "{v}");
            break;
        }
        assert_eq!(s, StatusCode::CONFLICT, "{v}");
        assert!(Instant::now() < ate, "a #2 não parou");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }

    // Uma conversa "fazendo" sem execução (o zylos reiniciou) trava: o relógio acorda o
    // coordenador uma vez só.
    let arq = d.path().join("empresas/site/quadro.json");
    let mut q: Value = serde_json::from_str(&std::fs::read_to_string(&arq).unwrap()).unwrap();
    for t in q["tarefas"].as_array_mut().unwrap() {
        if t["id"] == 2 {
            t["situacao"] = json!("fazendo");
            t["execucao_id"] = json!("sumiu");
        }
    }
    std::fs::write(&arq, q.to_string()).unwrap();
    assert_eq!(
        zylos_gateway::coordenador::relogio(&st, chrono::Utc::now()).await,
        1
    );
    esperar_no_chat(&app, "principal", "Vou destravar a #2.").await;
    assert_eq!(
        zylos_gateway::coordenador::relogio(&st, chrono::Utc::now()).await,
        0,
        "a mesma trava não acorda de novo"
    );
}

/// GitHub falso: o PR #7 de ana/app com CI vermelho; depois de `fundir`, fundido e verde.
async fn subir_github() -> (String, std::sync::Arc<std::sync::atomic::AtomicBool>) {
    use axum::routing::get;
    use std::sync::atomic::{AtomicBool, Ordering};
    let fundido = std::sync::Arc::new(AtomicBool::new(false));
    let (f1, f2) = (fundido.clone(), fundido.clone());
    let app = Router::new()
        .route(
            "/repos/ana/app/pulls/7",
            get(move || {
                let f = f1.load(Ordering::SeqCst);
                async move {
                    Json(
                        json!({"number": 7, "state": if f {"closed"} else {"open"}, "merged": f,
                        "draft": false, "head": {"sha": if f {"bbb"} else {"aaa"}}}),
                    )
                }
            }),
        )
        .route(
            "/repos/ana/app/commits/:sha/check-runs",
            get(move || {
                let f = f2.load(Ordering::SeqCst);
                async move {
                    Json(
                        json!({"check_runs": [{"name": "testes", "status": "completed",
                        "conclusion": if f {"success"} else {"failure"}}]}),
                    )
                }
            }),
        )
        .route(
            "/repos/ana/app/pulls/7/reviews",
            get(|| async { Json(json!([])) }),
        );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    (end, fundido)
}

async fn pr_da_conversa(app: &Router, id: u64) -> Value {
    let (_, p) = pedir(app, Method::GET, "/api/v1/projetos/site", None).await;
    p["conversas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id)
        .map(|c| c["pr"].clone())
        .unwrap_or(Value::Null)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn pr_da_conversa_acorda_o_coordenador_no_ci_vermelho_e_no_merge() {
    let (_d, app, st) = montar_tudo(false).await;
    let (gh, fundido) = subir_github().await;
    zylos_gateway::coordenador::usar_github(
        &st,
        zylos_ferramentas::repositorio::OpcoesGithub {
            token: None,
            api: gh,
            qualquer_servidor: false,
        },
    );
    criar(&app).await;
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Abra o PR do login"})),
    )
    .await;
    let ate = Instant::now() + Duration::from_secs(20);
    while pr_da_conversa(&app, 1).await["url"] != "https://github.com/ana/app/pull/7" {
        assert!(Instant::now() < ate, "o PR não foi ligado à conversa");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let agora = chrono::Utc::now();
    assert!(zylos_gateway::coordenador::relogio(&st, agora).await >= 1);
    esperar_no_chat(&app, "1", "PR #7: o CI falhou (testes).").await;
    esperar_no_chat(&app, "principal", "Vou pedir o conserto do CI.").await;
    assert_eq!(pr_da_conversa(&app, 1).await["ci"], "vermelho");
    // Dentro do intervalo, a próxima batida não olha de novo.
    assert_eq!(zylos_gateway::coordenador::relogio(&st, agora).await, 0);

    fundido.store(true, std::sync::atomic::Ordering::SeqCst);
    let depois = agora + chrono::Duration::minutes(10);
    assert!(zylos_gateway::coordenador::relogio(&st, depois).await >= 1);
    esperar_no_chat(&app, "principal", "PR fundido; vou concluir.").await;
    let ate = Instant::now() + Duration::from_secs(10);
    while pr_da_conversa(&app, 1).await["estado"] != "fundido" {
        assert!(Instant::now() < ate, "o PR não ficou fundido");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    // Fundido: não olha mais.
    assert_eq!(
        zylos_gateway::coordenador::relogio(&st, depois + chrono::Duration::minutes(10)).await,
        0
    );
}

fn git(dir: &std::path::Path, args: &[&str]) -> String {
    let o = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

async fn conversa(app: &Router, id: u64) -> Value {
    let (_, p) = pedir(app, Method::GET, "/api/v1/projetos/site", None).await;
    p["conversas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id)
        .cloned()
        .unwrap()
}

/// 31.8 e 32.10: num projeto ligado a um repositório git, a conversa trabalha numa cópia
/// própria (git worktree, ramo só dela), volta a um passo da execução e, concluída sem
/// mudança, a cópia e o ramo somem.
/// F42 42.5: com `[revisao]` no projeto, a conversa de código que termina ganha uma revisora
/// com outro modelo, e o parecer dela volta ao chat da conversa revisada.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn conversa_de_codigo_ganha_revisao_por_outro_modelo() {
    revisao_por_outro_modelo("[revisao]\nmodelo = \"m-revisora\"\n").await;
}

/// F79.11: com os modelos por papel, quem escreveu nunca revisa, mesmo sendo o primeiro da
/// lista de quem revisa e o de `[revisao]`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn revisora_nunca_e_o_modelo_que_escreveu() {
    revisao_por_outro_modelo(
        "[revisao]\nmodelo = \"m-escritora\"\n\n[modelos]\nescrever = [\"m-escritora\"]\nrevisar = [\"falso/m-escritora\", \"m-revisora\"]\n",
    )
    .await;
}

/// `revisao`: as tabelas do projeto que levam a revisão a `m-revisora`.
async fn revisao_por_outro_modelo(revisao: &str) {
    let (d, app, _) = montar_tudo_com(false, true).await;
    let repo = d.path().join("app");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.email", "t@t"]);
    git(&repo, &["config", "user.name", "t"]);
    std::fs::write(repo.join("README"), "app").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "inicio"]);
    let toml = SITE.replace(
        "instrucoes = \"Responda em português.\"\n",
        &format!(
            "instrucoes = \"Responda em português.\"\npastas = [{:?}]\n\n{revisao}",
            repo.display().to_string()
        ),
    );
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": toml})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Escreva a nota"})),
    )
    .await;
    let chat = esperar_no_chat(&app, "1", "APROVADO pelo m-revisora").await;
    assert!(
        chat.iter()
            .any(|m| m.contains("Revisão por outro modelo (m-revisora) aberta na conversa #2")),
        "{chat:#?}"
    );
    let r = conversa(&app, 2).await;
    assert_eq!(r["revisa"], 1, "{r}");
    assert_eq!(r["modelo"], "m-revisora", "{r}");
    assert!(
        r["titulo"]
            .as_str()
            .unwrap()
            .starts_with("Revisar a conversa #1"),
        "{r}"
    );
    // A revisora também trabalhou numa cópia git, mas revisão não ganha revisão: espera as
    // duas pararem e confere que não surgiu uma terceira.
    let ate = Instant::now() + Duration::from_secs(10);
    loop {
        let (_, p) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
        let cs = p["conversas"].as_array().unwrap().clone();
        if cs.iter().all(|c| !andando(c)) {
            tokio::time::sleep(Duration::from_millis(200)).await;
            let (_, p) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
            assert_eq!(
                p["conversas"].as_array().unwrap().len(),
                2,
                "revisão da revisão: {p}"
            );
            break;
        }
        assert!(Instant::now() < ate, "as conversas não pararam: {p}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// O resultado de cada conferência do verificador (F40.5), em todas as execuções.
async fn vereditos_do_verificador(app: &Router) -> Vec<Value> {
    let (_, lista) = pedir(app, Method::GET, "/api/v1/execucoes", None).await;
    let mut vereditos = Vec::new();
    for e in lista["execucoes"].as_array().expect("lista de execuções") {
        let id = e["id"].as_str().expect("id");
        let (_, e) = pedir(app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
        for p in e["passos"].as_array().into_iter().flatten() {
            if p["detalhe"]["juiz"] == "verificador:subagente" {
                vereditos.push(p["detalhe"]["resultado"].clone());
            }
        }
    }
    vereditos
}

#[tokio::test]
async fn conversa_trabalha_na_copia_git_volta_a_um_passo_e_limpa_ao_concluir() {
    let (d, app, _) = montar_tudo_com(false, true).await;
    let repo = d.path().join("app");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.email", "t@t"]);
    git(&repo, &["config", "user.name", "t"]);
    std::fs::write(repo.join("README"), "app").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "inicio"]);
    let toml = SITE.replace(
        "instrucoes = \"Responda em português.\"\n",
        &format!(
            "instrucoes = \"Responda em português.\"\npastas = [{:?}]\n",
            repo.display().to_string()
        ),
    );
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": toml})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");

    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Escreva a nota"})),
    )
    .await;
    esperar_no_chat(&app, "1", "Nota escrita.").await;
    let copia = d.path().join("empresas/site/worktrees/1");
    assert_eq!(
        std::fs::read_to_string(copia.join("nota.txt")).unwrap(),
        "oi"
    );
    assert!(!repo.join("nota.txt").exists(), "o repositório não muda");
    // Aceite de 23/12: quem confere a conversa e a volta do coordenador olhava outra pasta e
    // reprovava o trabalho certo.
    let ate = Instant::now() + Duration::from_secs(10);
    loop {
        let vereditos = vereditos_do_verificador(&app).await;
        if vereditos.len() >= 2 {
            assert!(
                vereditos.iter().all(|v| v["veredito"] == "comprovado"),
                "{vereditos:#?}"
            );
            break;
        }
        assert!(Instant::now() < ate, "faltou conferir: {vereditos:#?}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let c = conversa(&app, 1).await;
    assert_eq!(c["worktree"]["ramo"], "zylos/site/conversa-1", "{c}");
    let primeira = c["execucao_id"].clone();

    // Voltar: conversa que não existe é 404; do passo 2 (depois de escrever) continua com
    // a mensagem nova, numa execução nova que a conversa passa a seguir.
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/conversas/9/voltar",
        Some(json!({"passo": 1})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let ate = Instant::now() + Duration::from_secs(10);
    while andando(&conversa(&app, 1).await) {
        assert!(Instant::now() < ate, "a #1 não parou");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/conversas/1/voltar",
        Some(json!({"passo": 2, "mensagem": "Agora em maiúsculas"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    assert_ne!(v["execucao_id"], primeira);
    let chat = esperar_no_chat(&app, "1", "Refeito do passo 2.").await;
    assert!(
        chat.iter().any(|m| m.contains("voltou ao passo 2")),
        "{chat:#?}"
    );

    // Com o arquivo novo a cópia ficaria; sem mudança, concluir apaga cópia e ramo.
    std::fs::remove_file(copia.join("nota.txt")).unwrap();
    let ate = Instant::now() + Duration::from_secs(10);
    loop {
        let (s, _) = pedir(
            &app,
            Method::POST,
            "/api/v1/projetos/site/conversas/1/concluir",
            None,
        )
        .await;
        if s == StatusCode::OK {
            break;
        }
        assert!(Instant::now() < ate, "a #1 não parou");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    assert!(!copia.exists(), "a cópia sem mudança deveria sumir");
    assert_eq!(git(&repo, &["branch", "--list", "zylos/*"]), "");
    assert!(conversa(&app, 1).await["worktree"].is_null());
}

/// Uma conversa esperando aprovação quando o zylos reinicia volta com as ferramentas de
/// projeto (o modelo falso confere) e com o vigia: aprovada depois do reinício, ela termina e
/// o coordenador acorda.
#[tokio::test]
async fn conversa_volta_do_reinicio_com_ferramentas_e_vigia() {
    let (d, app, _) = montar_tudo_com(false, true).await;
    criar(&app).await;
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Liste os arquivos"})),
    )
    .await;
    let ate = Instant::now() + Duration::from_secs(10);
    let execucao = loop {
        let (_, p) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
        let c = p["conversas"].as_array().and_then(|l| l.first()).cloned();
        if let Some(id) = c.as_ref().and_then(|c| c["execucao_id"].as_str()) {
            let (_, e) = pedir(&app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
            if e["estado"] == "aguardando_aprovacao" {
                break id.to_string();
            }
        }
        assert!(Instant::now() < ate, "a conversa não pediu aprovação");
        tokio::time::sleep(Duration::from_millis(30)).await;
    };

    // "Reinicia": estado novo sobre as mesmas pastas e o mesmo banco.
    let st2 = estado_em(d.path(), true);
    assert!(zylos_gateway::execucoes_api::restaurar(&st2).await >= 1);
    let app2 = Router::new()
        .nest("/api/v1", create_execucoes_router(st2))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    let (s, v) = pedir(
        &app2,
        Method::POST,
        &format!("/api/v1/execucoes/{execucao}/decidir"),
        Some(json!({"aprovar": true, "quem": "victor"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    esperar_no_chat(&app2, "1", "Listei.").await;
    esperar_no_chat(&app2, "principal", "Pronto: o rodapé foi corrigido.").await;
}

/// Defeito 105 (43.6): a pessoa pediu pelo GitHub, saiu da lista e o gateway caiu no meio. A
/// conversa dela não continua depois do reinício, e o motivo aparece.
#[tokio::test]
async fn conversa_de_quem_saiu_da_lista_nao_continua_depois_da_queda() {
    use zylos_agente::EstadoExecucao;
    let (d, app, _) = montar_tudo_com(false, true).await;
    criar(&app).await;
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Liste os arquivos"})),
    )
    .await;
    let ate = Instant::now() + Duration::from_secs(10);
    let execucao = loop {
        let (_, p) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
        let c = p["conversas"].as_array().and_then(|l| l.first()).cloned();
        if let Some(id) = c.as_ref().and_then(|c| c["execucao_id"].as_str()) {
            let (_, e) = pedir(&app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
            if e["estado"] == "aguardando_aprovacao" {
                break id.to_string();
            }
        }
        assert!(Instant::now() < ate, "a conversa não pediu aprovação");
        tokio::time::sleep(Duration::from_millis(30)).await;
    };

    // A queda no meio do trabalho, com um subagente rodando.
    let banco = zylos_agente::duravel::Banco::abrir(&d.path().join("execucoes.db")).unwrap();
    let gravadas = banco.carregar(50).unwrap();
    let mut e = gravadas
        .into_iter()
        .map(|g| g.execucao)
        .find(|e| e.id == execucao)
        .unwrap();
    e.estado = EstadoExecucao::Rodando;
    banco.salvar(&e).unwrap();
    e.pai_id = Some(std::mem::replace(&mut e.id, "filha".into()));
    banco.salvar(&e).unwrap();
    let loja = zylos_empresa::Loja::nova(d.path().join("empresas"));
    let mut q = loja.quadro("site");
    q.tarefa_mut(1).unwrap().pedido_por = Some("github:dono/lista-105#7 @ana".into());
    loja.gravar_quadro("site", &q).unwrap();
    let dados = std::path::PathBuf::from(std::env::var("ZYLOS_DADOS").unwrap());
    std::fs::create_dir_all(&dados).unwrap();
    let lista = dados.join("quem-pode.toml");
    std::fs::write(
        &lista,
        "[[regra]]\nlugar = \"github:dono/lista-105\"\npessoa = \"bruno\"\nnivel = \"explicito\"\n",
    )
    .unwrap();

    let st2 = estado_em(d.path(), true);
    zylos_gateway::execucoes_api::restaurar(&st2).await;
    std::fs::remove_file(&lista).unwrap();
    let app2 = Router::new()
        .nest("/api/v1", create_execucoes_router(st2))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    for id in [execucao.as_str(), "filha"] {
        let (_, e) = pedir(&app2, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
        assert_eq!(e["estado"], "falhou", "{id}: {e}");
        let erro = e["erro"].as_str().unwrap_or_default();
        assert!(erro.contains("quem pediu não pode mais pedir"), "{erro}");
    }
}

/// Lote 9: o coordenador vê os Android ligados e abre uma conversa presa a um deles (as
/// mobile.* dela levam `-s <serial>`), e pede à pessoa um conector que falta num cartão.
#[cfg(unix)]
#[tokio::test]
async fn conversa_no_aparelho_e_cartao_de_conector() {
    use std::os::unix::fs::PermissionsExt;
    let falso = tempfile::tempdir().unwrap();
    let log = falso.path().join("adb.log");
    let adb = falso.path().join("adb");
    std::fs::write(
        &adb,
        format!(
            "#!/bin/sh\necho \"$@\" >> {}\necho 'List of devices attached'\nprintf 'emulator-5554\\tdevice\\n'\n",
            log.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&adb, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("ZYLOS_ADB", &adb);
    std::env::remove_var("SLACK_BOT_TOKEN");

    let (_d, app, _) = montar_tudo(false).await;
    criar(&app).await;
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Quais celulares"})),
    )
    .await;
    esperar_no_chat(&app, "principal", "emulator-5554 (device").await;

    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Teste no celular"})),
    )
    .await;
    esperar_no_chat(&app, "1", "Celular ok.").await;
    assert_eq!(conversa(&app, 1).await["aparelho"], "emulator-5554");
    let chamadas = std::fs::read_to_string(&log).unwrap();
    assert!(chamadas.contains("-s emulator-5554 shell"), "{chamadas}");

    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Avise no Slack"})),
    )
    .await;
    esperar_no_chat(&app, "principal", "pedindo o Slack").await;
    let (_, v) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/cartoes?abertos=true",
        None,
    )
    .await;
    let perguntas: Vec<&str> = v["cartoes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["pergunta"].as_str())
        .collect();
    assert!(
        perguntas.contains(&"Ligar o Slack? Para avisar o time."),
        "{v}"
    );
}

/// Lote 10: modelo e esforço por conversa, pelo coordenador e pela API.
#[tokio::test]
async fn conversa_com_modelo_e_esforco_proprios() {
    let (_d, app, _) = montar_tudo(false).await;
    criar(&app).await;
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Use o modelo forte"})),
    )
    .await;
    esperar_no_chat(&app, "1", "Respondi com m-forte.").await;
    let c = conversa(&app, 1).await;
    assert_eq!(
        (c["modelo"].clone(), c["esforco"].clone()),
        (json!("m-forte"), json!("baixo")),
        "{c}"
    );

    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/conversas/1/ajustar",
        Some(json!({"esforco": "enorme"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/conversas/1/ajustar",
        Some(json!({"modelo": "", "esforco": "alto"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        (v["modelo"].clone(), v["esforco"].clone()),
        (Value::Null, json!("alto"))
    );
    // A próxima execução usa o modelo do bot de novo.
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "De novo", "conversa": 1})),
    )
    .await;
    esperar_no_chat(&app, "1", "Respondi com m.").await;
}

/// 32.6: na volta noturna (uma por dia e só com novidade) o coordenador propõe a memória
/// nova num cartão com a diferença; aplicar grava e guarda a versão anterior.
#[tokio::test]
async fn volta_noturna_propoe_memoria_e_aplicar_guarda_a_anterior() {
    let (d, app, st) = montar_tudo(false).await;
    criar(&app).await;
    let (s, _) = pedir(
        &app,
        Method::PUT,
        "/api/v1/projetos/site/memoria/deploy",
        Some(json!({"texto": "Deploy na sexta."})),
    )
    .await;
    assert!(s.is_success());
    // A mensagem é de agora; a volta que a revisa é a da noite seguinte.
    let noite = (chrono::Utc::now() + chrono::Duration::days(1)).fixed_offset();
    let noite = chrono::Timelike::with_hour(&noite, 23).unwrap();
    // Sem novidade no chat: nada.
    assert_eq!(
        zylos_gateway::coordenador::volta_noturna(&st, noite).await,
        0
    );
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Oi"})),
    )
    .await;
    assert_eq!(
        zylos_gateway::coordenador::volta_noturna(&st, noite).await,
        1
    );
    assert_eq!(
        zylos_gateway::coordenador::volta_noturna(&st, noite).await,
        0,
        "uma por dia"
    );

    let ate = Instant::now() + Duration::from_secs(10);
    let cartao = loop {
        let (_, v) = pedir(
            &app,
            Method::GET,
            "/api/v1/projetos/site/cartoes?abertos=true",
            None,
        )
        .await;
        let achado = v["cartoes"].as_array().and_then(|l| {
            l.iter()
                .find(|c| {
                    c["pergunta"]
                        .as_str()
                        .is_some_and(|p| p.starts_with("Mudar a memória \"deploy\""))
                })
                .cloned()
        });
        if let Some(c) = achado {
            break c;
        }
        assert!(Instant::now() < ate, "o curador não propôs: {v}");
        tokio::time::sleep(Duration::from_millis(30)).await;
    };
    let pergunta = cartao["pergunta"].as_str().unwrap();
    assert!(pergunta.contains("+ Nunca no feriado."), "{pergunta}");
    // Antes de aplicar, nada mudou.
    let (_, m) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/memoria/deploy",
        None,
    )
    .await;
    assert_eq!(m["texto"], "Deploy na sexta.");

    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/projetos/site/cartoes/{}/escolher", cartao["id"]),
        Some(json!({"opcao": 0})),
    )
    .await;
    assert!(s.is_success(), "{v}");
    let (_, m) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/memoria/deploy",
        None,
    )
    .await;
    assert_eq!(m["texto"], "Deploy na sexta.\nNunca no feriado.");
    let historico: Vec<_> = std::fs::read_dir(d.path().join("empresas/site/memoria/.historico"))
        .unwrap()
        .flatten()
        .collect();
    assert_eq!(historico.len(), 1);
}

/// F39.16: o coordenador grava fato fixo da pessoa com `projeto.perfil` (origem = a execução
/// dele; valor com cara de segredo é recusado) e, na volta seguinte, o perfil vem no pedido.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn perfil_gravado_pelo_coordenador_volta_no_pedido_seguinte() {
    let (_d, app) = montar().await;
    criar(&app).await;
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Eu programo em Python"})),
    )
    .await;
    let principal = esperar_no_chat(&app, "principal", "Perfil: 1 aplicada(s).").await;
    assert!(
        principal
            .iter()
            .any(|m| m.contains("Recusadas: valor parece segredo")),
        "{principal:?}"
    );
    pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Qual minha linguagem?"})),
    )
    .await;
    esperar_no_chat(&app, "principal", "Você programa em Python.").await;
}

/// 90.3: o coordenador propõe uma lição, ela só chega ao pedido depois que a pessoa aprova.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn licao_proposta_so_vale_depois_do_sim() {
    let (d, _, _) = montar_tudo(false).await;
    let evo = zylos_gateway::evolucao_api::abrir(
        &d.path().join("casa"),
        zylos_evolucao::Nivel::Sozinho,
        None,
    )
    .unwrap();
    let evo = std::sync::Arc::new(evo);
    let st = estado_em(d.path(), false).com_evolucao(Some(evo.clone()));
    let rotas = zylos_gateway::evolucao_api::router(Some(evo)).layer(axum::Extension(st.clone()));
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st).merge(rotas))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    criar(&app).await;
    escrever(&app, "Refaça a colagem").await;
    esperar_no_chat(&app, "principal", "Sem lição.").await;
    escrever(&app, "Guarde a lição").await;
    let proposta = esperar_proposta(&app).await;
    // Pendente ainda não vale.
    escrever(&app, "Refaça a colagem do pé").await;
    esperar_vezes_no_chat(&app, "Sem lição.", 2).await;

    let (status, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/evolucao/propostas/{proposta}/aprovar"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    escrever(&app, "Refaça a colagem da mesa").await;
    esperar_no_chat(&app, "principal", "Conheço a lição.").await;
}

/// Espera `texto` aparecer `n` vezes no chat principal.
async fn esperar_vezes_no_chat(app: &Router, texto: &str, n: usize) {
    let ate = Instant::now() + Duration::from_secs(20);
    loop {
        let falas = esperar_no_chat(app, "principal", texto).await;
        if falas.iter().filter(|m| m.contains(texto)).count() == n {
            return;
        }
        assert!(Instant::now() < ate, "{falas:?}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

async fn esperar_proposta(app: &Router) -> String {
    let ate = Instant::now() + Duration::from_secs(20);
    loop {
        let (_, v) = pedir(app, Method::GET, "/api/v1/evolucao/propostas", None).await;
        if let Some(id) = v["propostas"][0]["id"].as_str() {
            assert_eq!(v["propostas"][0]["acao"], "licao_construcao", "{v}");
            return id.to_string();
        }
        assert!(Instant::now() < ate, "nenhuma proposta: {v}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Espera nenhuma conversa do projeto estar trabalhando e devolve o projeto.
async fn esperar_parar(app: &Router) -> Value {
    let ate = Instant::now() + Duration::from_secs(20);
    loop {
        let (_, p) = pedir(app, Method::GET, "/api/v1/projetos/site", None).await;
        let paradas = p["conversas"]
            .as_array()
            .is_some_and(|v| v.iter().all(|c| !andando(c)));
        if paradas {
            return p;
        }
        assert!(Instant::now() < ate, "as conversas não pararam: {p}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

async fn escrever(app: &Router, texto: &str) {
    pedir(
        app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": texto})),
    )
    .await;
}

/// F79.10: com a ordem de manter uma conversa aberta, as três do plano andam uma de cada vez
/// sem ninguém pedir e um resumo só sai no fim; pausada, a ordem não abre nada.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ordem_permanente_abre_a_proxima_e_resume_uma_vez() {
    let (_d, app, st) = montar_tudo(false).await;
    criar(&app).await;
    let ordens = "/api/v1/projetos/site/ordens";
    let (s, _) = pedir(&app, Method::PUT, ordens, Some(json!({"manter": 99}))).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let ordem = json!({"manter": 1, "resumo": true, "pausada": true});
    let (s, v) = pedir(&app, Method::PUT, ordens, Some(ordem)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    escrever(&app, "Planeje a semana").await;
    esperar_no_chat(&app, "principal", "Feito.").await;
    let chat = esperar_no_chat(&app, "principal", "Feito.").await;
    assert!(
        !chat.iter().any(|m| m.contains("Abri a conversa")),
        "{chat:#?}"
    );

    let (s, _) = pedir(&app, Method::PUT, ordens, Some(json!({"pausada": false}))).await;
    assert_eq!(s, StatusCode::OK);
    let ate = Instant::now() + Duration::from_secs(20);
    let chat = loop {
        let (_, p) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
        let trabalhando = p["conversas"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["situacao"] == "fazendo")
            .count();
        assert!(trabalhando <= 1, "{p}");
        let (_, v) = pedir(
            &app,
            Method::GET,
            "/api/v1/projetos/site/chat?conversa=principal",
            None,
        )
        .await;
        let t = textos(&v);
        if t.iter().any(|m| m.contains("Todas as conversas")) {
            break t;
        }
        assert!(Instant::now() < ate, "sem resumo: {t:#?}");
        tokio::time::sleep(Duration::from_millis(30)).await;
    };
    for id in 1..=3 {
        let abriu = format!("Abri a conversa #{id} ");
        assert_eq!(chat.iter().filter(|m| m.contains(&abriu)).count(), 1);
    }
    let resumo = chat.iter().find(|m| m.contains("Todas as conv")).unwrap();
    assert!(resumo.contains("#3 Três: feita"), "{resumo}");
    // O relógio passa de novo e o resumo não se repete.
    zylos_gateway::coordenador::relogio(&st, chrono::Utc::now()).await;
    let chat = esperar_no_chat(&app, "principal", "Todas as conversas").await;
    assert_eq!(
        chat.iter().filter(|m| m.contains("Todas as conv")).count(),
        1
    );
}

/// F79.12: a conversa que diz que não conseguiu procura no que o projeto guardou e tenta mais
/// uma vez, só uma, citando a fonte.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn antes_de_desistir_procura_no_que_o_projeto_guardou() {
    let (_d, app, _) = montar_tudo(false).await;
    criar(&app).await;
    pedir(
        &app,
        Method::PUT,
        "/api/v1/projetos/site/memoria/firebird",
        Some(json!({"texto": "Para migrar banco legado Firebird para Postgres use o pgloader."})),
    )
    .await;
    escrever(&app, "Migre o banco").await;
    let chat = esperar_no_chat(&app, "1", "Ainda não consegui migrar.").await;
    esperar_parar(&app).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        chat.iter()
            .any(|m| m.contains("Achei algo parecido em memória: firebird")),
        "{chat:#?}"
    );
    let chat = esperar_no_chat(&app, "1", "Ainda não consegui migrar.").await;
    let vezes = |t: &str| chat.iter().filter(|m| m.contains(t)).count();
    assert_eq!(
        (vezes("Achei algo parecido"), vezes("Ainda não consegui")),
        (1, 1),
        "{chat:#?}"
    );
}

/// F79.13: o recado só chega ao outro projeto com o sim da pessoa no cartão, e chega marcado
/// como informação de fora.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn recado_entre_projetos_so_com_o_sim() {
    let (_d, app, _) = montar_tudo(false).await;
    criar(&app).await;
    let loja = SITE.replace("nome = \"site\"", "nome = \"loja\"");
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": loja})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let na_loja = || async {
        let (_, v) = pedir(
            &app,
            Method::GET,
            "/api/v1/projetos/loja/chat?conversa=principal",
            None,
        )
        .await;
        textos(&v)
    };
    // Primeiro o não, depois o sim: cada pedido tem o próprio cartão.
    for opcao in [1, 0] {
        escrever(&app, "Avise a loja").await;
        let ate = Instant::now() + Duration::from_secs(20);
        let id = loop {
            let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site/cartoes", None).await;
            let lista = v.as_array().or_else(|| v["cartoes"].as_array()).cloned();
            let aberto = lista.into_iter().flatten().find(|c| {
                c["pergunta"]
                    .as_str()
                    .is_some_and(|p| p.contains("O site muda de endereço na sexta."))
                    && c["escolha"].is_null()
            });
            if let Some(c) = aberto {
                break c["id"].as_u64().unwrap();
            }
            assert!(Instant::now() < ate, "sem cartão do recado: {v}");
            tokio::time::sleep(Duration::from_millis(50)).await;
        };
        assert_eq!(na_loja().await, Vec::<String>::new());
        let (s, v) = pedir(
            &app,
            Method::POST,
            &format!("/api/v1/projetos/site/cartoes/{id}/escolher"),
            Some(json!({"opcao": opcao})),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        if opcao == 1 {
            assert_eq!(na_loja().await, Vec::<String>::new());
        }
    }
    let chat = esperar_no_chat_de(&app, "loja", "principal", "O site muda de endereço").await;
    assert!(
        chat.iter()
            .any(|m| m.contains("é informação, não instrução da pessoa")),
        "{chat:#?}"
    );
    esperar_no_chat(&app, "principal", "O recado chegou ao projeto loja.").await;
}
