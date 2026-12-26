//! A extensão do navegador contra o gateway inteiro: a ponte de verdade fala com a porta da
//! extensão, com login e token de processo ligados, e um provedor falso anota o que recebeu.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::http::Request;
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::io::DuplexStream;
use tokio::sync::RwLock;
use tower::ServiceExt;

use zylos_agent_shield::{AgentShield, ShieldConfig};
use zylos_browser_takeover::TakeoverStore;
use zylos_extensao_nucleo::mensagem::{DaPonte, DoPainel, Metodo, Situacao};
use zylos_extensao_ponte::integridade::registrar;
use zylos_extensao_ponte::quadro::{escrever, ler};
use zylos_extensao_ponte::repasse::{atender, Pastas};
use zylos_gateway::identidade::{Identidade, Papel};
use zylos_gateway::{
    goals_api::GoalsHandleInner, memory_api::MemoryHandleInner,
    personalities_api::PersonalitiesHandleInner, sentinel_api::SentinelHandleInner, ApiHandles,
    AppState,
};
use zylos_goals::GoalStore;
use zylos_live_comm::{skills_api::SkillsApiState, EventBus};
use zylos_memory_sync::MemoryStore;
use zylos_personalities::PersonalityRegistry;
use zylos_skills::{EvalFlywheel, SkillRegistry, SkillValidator};
use zylos_swarm_orchestrator::SwarmOrchestrator;

async fn roteadores() -> zylos_gateway::Roteadores {
    let event_bus = EventBus::new(64, None);
    let state = AppState {
        event_bus,
        skills_state: SkillsApiState {
            registry: Arc::new(RwLock::new(SkillRegistry::empty(std::path::Path::new(".")))),
            validator: Arc::new(SkillValidator::default_schema().unwrap()),
            eval_flywheel: Arc::new(RwLock::new(EvalFlywheel::empty())),
        },
        swarm: Arc::new(
            SwarmOrchestrator::open(":memory:")
                .await
                .expect("swarm em memória"),
        ),
        ready: Arc::new(AtomicBool::new(true)),
    };
    let goals_store = GoalStore::in_memory().expect("goals in-memory");
    let memory_store = MemoryStore::open(":memory:")
        .await
        .expect("memory in-memory");
    let personalities_registry = PersonalityRegistry::open(":memory:")
        .await
        .expect("personalities in-memory");
    let shield = AgentShield::new(ShieldConfig::default(), None)
        .await
        .expect("shield in-memory");
    let takeover_store =
        TakeoverStore::open(std::path::Path::new(":memory:")).expect("takeover in-memory");
    let handles = ApiHandles {
        goals: Arc::new(GoalsHandleInner { store: goals_store }),
        memory: Arc::new(MemoryHandleInner {
            store: memory_store,
        }),
        personalities: Arc::new(PersonalitiesHandleInner {
            registry: personalities_registry,
        }),
        sentinel: Arc::new(SentinelHandleInner {
            shield,
            takeover: takeover_store,
        }),
        evidence: Arc::new(zylos_gateway::livro::LivroGateway::em_memoria().await),
    };
    zylos_gateway::build_roteadores(state, handles)
}

type Vistos = Arc<Mutex<Vec<Value>>>;

/// Provedor que sempre responde "Pronto." e guarda cada pedido.
async fn subir_provedor() -> (String, Vistos) {
    let vistos = Vistos::default();
    let anotar = vistos.clone();
    let app = Router::new().fallback(move |Json(pedido): Json<Value>| {
        anotar.lock().unwrap().push(pedido);
        async {
            Json(json!({
                "choices": [{"message": {"content": "Pronto."}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 1, "completion_tokens": 1}
            }))
        }
    });
    let escuta = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = format!("http://{}/v1", escuta.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(escuta, app).await.unwrap() });
    (endereco, vistos)
}

fn montar_dados(dados: &Path, provedor: &str) {
    let bot = dados.join("bots").join("leitor");
    std::fs::create_dir_all(&bot).unwrap();
    let toml = "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"*\"]\n";
    std::fs::write(bot.join("bot.toml"), toml).unwrap();
    std::fs::write(bot.join("ALMA.md"), "Você lê páginas.").unwrap();
    let provedores = format!(
        "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{provedor}\"\n\
         nome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"
    );
    std::fs::write(dados.join("provedores.toml"), provedores).unwrap();
    std::fs::write(dados.join(".env"), "FALSA_KEY=chave-de-teste\n").unwrap();
}

struct Painel {
    entrada: DuplexStream,
    saida: DuplexStream,
    id: u64,
}

impl Painel {
    fn abrir(pastas: Pastas) -> Self {
        let (entrada, da_ponte) = tokio::io::duplex(1 << 21);
        let (saida, para_o_painel) = tokio::io::duplex(1 << 21);
        tokio::spawn(atender(da_ponte, para_o_painel, pastas));
        Self {
            entrada,
            saida,
            id: 0,
        }
    }

    async fn mandar(&mut self, m: DoPainel) {
        let json = serde_json::to_vec(&m).unwrap();
        escrever(&mut self.entrada, &json).await.unwrap();
    }

    async fn proxima(&mut self) -> DaPonte {
        let quadro = tokio::time::timeout(Duration::from_secs(30), ler(&mut self.saida)).await;
        serde_json::from_slice(&quadro.expect("sem resposta").unwrap().unwrap()).unwrap()
    }

    async fn situacao(&mut self) -> Situacao {
        let versao = "1".to_string();
        self.mandar(DoPainel::Ola { versao }).await;
        match self.proxima().await {
            DaPonte::Situacao { situacao } => situacao,
            outra => panic!("esperava a situação: {outra:?}"),
        }
    }

    /// Status e corpo inteiro da resposta.
    async fn pedir(&mut self, metodo: Metodo, rota: &str, corpo: Option<Value>) -> (u16, String) {
        self.id += 1;
        let (id, rota) = (self.id, format!("/api/v1/{rota}"));
        self.mandar(DoPainel::Pedir {
            id,
            metodo,
            rota,
            corpo,
        })
        .await;
        let DaPonte::Inicio { status, .. } = self.proxima().await else {
            panic!("a resposta não começou");
        };
        let mut texto = String::new();
        while let DaPonte::Parte { texto: t, .. } = self.proxima().await {
            texto.push_str(&t);
        }
        (status, texto)
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn do_primeiro_sim_a_resposta_e_a_pagina_guardada() {
    let pasta = tempfile::tempdir().unwrap();
    let dados = pasta.path();
    let (provedor, vistos) = subir_provedor().await;
    montar_dados(dados, &provedor);
    for (nome, valor) in [
        ("ZYLOS_DADOS", dados.to_str().unwrap()),
        ("HERMES_HOME", dados.to_str().unwrap()),
        ("ZYLOS_BOTS_DIR", dados.join("bots").to_str().unwrap()),
        ("ZYLOS_TENANT_INSTALACAO", "acme"),
        ("ZYLOS_AUTH_SECRET", &"s".repeat(40)),
        ("ZYLOS_TOKEN_PROCESSO", &"t".repeat(40)),
    ] {
        std::env::set_var(nome, valor);
    }
    let r = roteadores().await;
    let st = r.extensao_estado;
    let parar = tokio_util::sync::CancellationToken::new();
    tokio::spawn(zylos_gateway::extensao::porta::abrir(
        r.extensao,
        st.clone(),
        parar.clone(),
    ));
    let pastas = Pastas::em(dados.to_path_buf());
    while !pastas.ponte.exists() {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    std::fs::create_dir_all(&pastas.arquivos).unwrap();
    std::fs::write(pastas.arquivos.join("painel.js"), "x").unwrap();
    registrar(&pastas.arquivos, &pastas.registro).unwrap();
    let mut painel = Painel::abrir(pastas);

    // Sem o sim, nada passa; e o token da extensão não abre a porta principal.
    assert_eq!(painel.situacao().await, Situacao::EsperandoSim);
    assert_eq!(painel.pedir(Metodo::Get, "bots", None).await.0, 409);
    let na_principal = Request::get("/api/v1/bots")
        .header("host", "127.0.0.1")
        .header("authorization", format!("Bearer {}", st.token()))
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        r.principal.oneshot(na_principal).await.unwrap().status(),
        401
    );

    st.aceitar(Identidade {
        tenant: "acme".to_string(),
        dono: "acme:ana".to_string(),
        papeis: vec![Papel::Admin],
    })
    .unwrap();
    assert_eq!(painel.situacao().await, Situacao::Ligada);

    // A conversa criada no painel existe para a mesma pessoa.
    let nova = Some(json!({"name": "Do navegador"}));
    let (status, texto) = painel.pedir(Metodo::Post, "threads", nova).await;
    assert!(status < 300, "{status}: {texto}");
    let (_, conversas) = painel.pedir(Metodo::Get, "threads", None).await;
    assert!(conversas.contains("Do navegador"));

    // Site não liberado: a página não chega ao modelo.
    let pagina = json!({
        "url": "https://a.com/contrato", "titulo": "Contrato", "retirados": 0, "ocultos": 0,
        "cortada": false, "texto": "/revisao A multa é de dez por cento."
    });
    let pergunta = json!({"bot": "leitor", "pergunta": "Qual é a multa?", "paginas": [pagina]});
    let (status, _) = painel
        .pedir(Metodo::Post, "extensao/perguntar", Some(pergunta.clone()))
        .await;
    assert_eq!(status, 422);
    assert!(vistos.lock().unwrap().is_empty());

    st.liberar_site("a.com").unwrap();
    let (status, texto) = painel
        .pedir(Metodo::Post, "extensao/perguntar", Some(pergunta))
        .await;
    assert_eq!(status, 202, "{texto}");
    let inicio: Value = serde_json::from_str(&texto).unwrap();
    let eventos = format!(
        "execucoes/{}/eventos",
        inicio["execucao_id"].as_str().unwrap()
    );
    let (_, eventos) = painel.pedir(Metodo::Get, &eventos, None).await;
    assert!(eventos.contains("Pronto."), "{eventos}");

    let pedidos = vistos.lock().unwrap().clone();
    let com_pagina = pedidos
        .iter()
        .find(|p| p.to_string().contains("A multa é de dez por cento."))
        .expect("a página não chegou ao modelo");
    let mensagem = com_pagina["messages"].to_string();
    assert!(mensagem.contains("Qual é a multa?"));
    assert!(mensagem.contains("<conteudo_externo_"));
    // Nem o texto hostil nem o modelo têm ferramenta para agir ou mandar algo para fora.
    let ferramentas = com_pagina["tools"].as_array().map_or(0, Vec::len);
    assert_eq!(ferramentas, 0, "{}", com_pagina["tools"]);

    // Guardar duas vezes não duplica.
    let guardar = json!({"colecao": "caso", "pagina": pagina});
    for esperado in [201, 200] {
        let corpo = Some(guardar.clone());
        let (status, texto) = painel.pedir(Metodo::Post, "extensao/guardar", corpo).await;
        assert_eq!(status, esperado, "{texto}");
    }

    st.desligar().unwrap();
    assert_eq!(painel.situacao().await, Situacao::Recusada);
    parar.cancel();
}
