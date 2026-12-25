//! Ponta a ponta contra um provedor falso nesta máquina: bot no disco, chave
//! num `.env` falso, fichas extras apontando para o servidor de teste.

use std::path::Path;
use std::time::Duration;

use axum::{extract::Json, http::HeaderMap, routing::post, Router};
use serde_json::{json, Value};
use zylos_pensar::{listar_modelos, listar_provedores, perguntar, Config, ErroPensar};

const CHAVE: &str = "sk-falsa-0123456789";

async fn openai(cab: HeaderMap, Json(c): Json<Value>) -> Json<Value> {
    let auth = cab
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let msgs = c["messages"].as_array().cloned().unwrap_or_default();
    let sys = msgs
        .iter()
        .find(|m| m["role"] == "system")
        .map(|m| m["content"].clone())
        .unwrap_or(json!(null));
    // `veio_do_arquivo` diz qual chave chegou sem repetir o valor (o zylos apaga o valor da resposta).
    let veio_do_arquivo = auth == format!("Bearer {CHAVE}");
    let txt = format!(
        "auth={auth}|veio_do_arquivo={veio_do_arquivo}|sys={sys}|user={}|model={}",
        msgs.last().unwrap()["content"],
        c["model"]
    );
    Json(json!({"choices": [{"message": {"role": "assistant", "content": txt}}]}))
}

async fn anthropic(cab: HeaderMap, Json(c): Json<Value>) -> Json<Value> {
    let h = |n: &str| {
        cab.get(n)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string()
    };
    let txt = format!(
        "key={}|ver={}|sys={}|model={}",
        h("x-api-key"),
        h("anthropic-version"),
        c["system"],
        c["model"]
    );
    Json(json!({"content": [{"type": "text", "text": txt}]}))
}

async fn recusa(cab: HeaderMap) -> (axum::http::StatusCode, String) {
    let auth = cab
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    (
        axum::http::StatusCode::UNAUTHORIZED,
        format!("chave invalida: {auth}"),
    )
}

async fn lento() -> Json<Value> {
    tokio::time::sleep(Duration::from_secs(5)).await;
    Json(json!({}))
}

/// `/v1/models` das duas línguas: só lista se a chave certa veio no cabeçalho certo.
async fn modelos(
    cab: HeaderMap,
    q: axum::extract::RawQuery,
) -> (axum::http::StatusCode, Json<Value>) {
    let h = |n: &str| {
        cab.get(n)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string()
    };
    if h("x-api-key") == CHAVE
        && h("anthropic-version") == "2023-06-01"
        && q.0.as_deref() == Some("limit=1000")
    {
        return (
            axum::http::StatusCode::OK,
            Json(json!({"data": [{"id": "claude-b"}, {"id": "claude-a"}], "has_more": false})),
        );
    }
    if h("authorization") == format!("Bearer {CHAVE}") {
        return (
            axum::http::StatusCode::OK,
            Json(json!({"object": "list", "data": [{"id": "gpt-z"}, {"id": "gpt-y"}]})),
        );
    }
    (
        axum::http::StatusCode::UNAUTHORIZED,
        Json(json!({"erro": "cabecalho errado"})),
    )
}

async fn subir() -> String {
    let app = Router::new()
        .route("/v1/models", axum::routing::get(modelos))
        .route("/v1/chat/completions", post(openai))
        .route("/v1/messages", post(anthropic))
        .route("/recusa/chat/completions", post(recusa))
        .route("/lento/chat/completions", post(lento));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

fn ficha(nome: &str, lingua: &str, endereco: &str, chave: &str) -> String {
    format!("[[provedor]]\nnome = \"{nome}\"\nlingua = \"{lingua}\"\nendereco = \"{endereco}\"\nnome_chave = \"{chave}\"\n")
}

fn bot(pasta: &Path, nome: &str, provedor: &str, modelo: Option<&str>, alma: &str) {
    let d = pasta.join(nome);
    std::fs::create_dir_all(&d).unwrap();
    let m = modelo
        .map(|m| format!("modelo = \"{m}\"\n"))
        .unwrap_or_default();
    std::fs::write(
        d.join("bot.toml"),
        format!("provedor = \"{provedor}\"\n{m}"),
    )
    .unwrap();
    std::fs::write(d.join("ALMA.md"), alma).unwrap();
}

struct Cena {
    _dir: tempfile::TempDir,
    cfg: Config,
}

async fn cena() -> Cena {
    let end = subir().await;
    let dir = tempfile::tempdir().unwrap();
    let bots = dir.path().join("bots");
    std::fs::create_dir_all(&bots).unwrap();
    let extra = [
        ficha(
            "falso-openai",
            "openai_chat",
            &format!("{end}/v1"),
            "FALSA_KEY",
        ),
        ficha(
            "falso-anthropic",
            "anthropic_messages",
            &format!("{end}/v1"),
            "FALSA_KEY",
        ),
        ficha(
            "falso-recusa",
            "openai_chat",
            &format!("{end}/recusa"),
            "FALSA_KEY",
        ),
        ficha(
            "falso-lento",
            "openai_chat",
            &format!("{end}/lento"),
            "FALSA_KEY",
        ),
        ficha(
            "falso-sem-chave",
            "openai_chat",
            &format!("{end}/v1"),
            "NAO_EXISTE_KEY",
        ),
        ficha(
            "falso-oat",
            "anthropic_messages",
            &format!("{end}/v1"),
            "OAT_KEY",
        ),
    ]
    .join("\n");
    std::fs::write(dir.path().join("provedores.toml"), extra).unwrap();
    std::fs::write(
        dir.path().join(".env"),
        format!("FALSA_KEY={CHAVE}\r\nOAT_KEY=sk-ant-oat01-xyz\r\n"),
    )
    .unwrap();
    bot(
        &bots,
        "vigia",
        "falso-openai",
        Some("m-openai"),
        "Você é o Vigia.",
    );
    bot(
        &bots,
        "poeta",
        "falso-anthropic",
        Some("m-claude"),
        "Você é o Poeta.",
    );
    bot(&bots, "recusado", "falso-recusa", Some("m"), "a");
    bot(&bots, "lerdo", "falso-lento", Some("m"), "a");
    bot(&bots, "sem-chave", "falso-sem-chave", Some("m"), "a");
    bot(&bots, "oat", "falso-oat", Some("m"), "a");
    bot(&bots, "sem-modelo", "falso-openai", None, "a");
    bot(&bots, "fantasma", "nao-existe", Some("m"), "a");
    bot(&bots, "antigo", "nvidia", Some("m"), "a");
    let cfg = Config {
        pasta_bots: bots,
        arquivo_chaves: dir.path().join(".env"),
        provedores_extra: Some(dir.path().join("provedores.toml")),
        tempo_limite: Duration::from_secs(1),
    };
    Cena { _dir: dir, cfg }
}

fn sem_ambiente(_: &str) -> Option<String> {
    None
}

#[tokio::test]
async fn openai_responde_com_personalidade_e_chave_do_arquivo() {
    let c = cena().await;
    let r = perguntar(
        &c.cfg,
        &reqwest::Client::new(),
        &sem_ambiente,
        "vigia",
        "tudo bem?",
    )
    .await
    .unwrap();
    assert_eq!(r.bot, "vigia");
    assert_eq!(r.provedor, "falso-openai");
    assert_eq!(r.modelo, "m-openai");
    assert!(
        r.resposta.contains("sys=\"Você é o Vigia.\""),
        "{}",
        r.resposta
    );
    assert!(r.resposta.contains("user=\"tudo bem?\""), "{}", r.resposta);
    assert!(r.resposta.contains("model=\"m-openai\""), "{}", r.resposta);
    // A chave foi enviada (auth=Bearer ...), mas não volta na resposta.
    assert!(r.resposta.contains("auth=Bearer ***"), "{}", r.resposta);
    assert!(
        r.resposta.contains("veio_do_arquivo=true"),
        "{}",
        r.resposta
    );
    assert!(!r.resposta.contains(CHAVE));
}

#[tokio::test]
async fn anthropic_responde_com_x_api_key_versao_e_system() {
    let c = cena().await;
    let r = perguntar(
        &c.cfg,
        &reqwest::Client::new(),
        &sem_ambiente,
        "poeta",
        "um verso",
    )
    .await
    .unwrap();
    assert!(r.resposta.contains("key=***"), "{}", r.resposta);
    assert!(r.resposta.contains("ver=2023-06-01"), "{}", r.resposta);
    assert!(
        r.resposta.contains("sys=\"Você é o Poeta.\""),
        "{}",
        r.resposta
    );
    assert!(r.resposta.contains("model=\"m-claude\""), "{}", r.resposta);
}

#[tokio::test]
async fn arquivo_do_hermes_vence_o_ambiente() {
    let c = cena().await;
    let ambiente = |n: &str| (n == "FALSA_KEY").then(|| "do-ambiente".to_string());
    let r = perguntar(&c.cfg, &reqwest::Client::new(), &ambiente, "vigia", "x")
        .await
        .unwrap();
    assert!(
        r.resposta.contains("veio_do_arquivo=true"),
        "tinha de usar a do arquivo: {}",
        r.resposta
    );
}

#[tokio::test]
async fn recusa_do_provedor_nao_vaza_a_chave() {
    let c = cena().await;
    let e = perguntar(
        &c.cfg,
        &reqwest::Client::new(),
        &sem_ambiente,
        "recusado",
        "x",
    )
    .await
    .unwrap_err();
    match &e {
        ErroPensar::ProvedorRecusou { status, trecho } => {
            assert_eq!(*status, 401);
            assert!(trecho.contains("chave invalida: Bearer ***"), "{trecho}");
        }
        outro => panic!("esperava ProvedorRecusou, veio {outro:?}"),
    }
    assert!(!e.to_string().contains(CHAVE));
    assert!(!format!("{e:?}").contains(CHAVE));
}

#[tokio::test]
async fn tempo_esgotado() {
    let c = cena().await;
    let e = perguntar(&c.cfg, &reqwest::Client::new(), &sem_ambiente, "lerdo", "x")
        .await
        .unwrap_err();
    assert_eq!(e, ErroPensar::TempoEsgotado(1));
}

#[tokio::test]
async fn erros_de_configuracao() {
    let c = cena().await;
    let cl = reqwest::Client::new();
    let e = perguntar(&c.cfg, &cl, &sem_ambiente, "sem-chave", "x")
        .await
        .unwrap_err();
    assert!(
        matches!(&e, ErroPensar::ChaveFaltando { nome, .. } if nome == "NAO_EXISTE_KEY"),
        "{e:?}"
    );
    let e = perguntar(&c.cfg, &cl, &sem_ambiente, "oat", "x")
        .await
        .unwrap_err();
    assert!(
        matches!(&e, ErroPensar::ChaveInvalida { motivo, .. } if motivo.contains("assinatura")),
        "{e:?}"
    );
    assert!(!e.to_string().contains("sk-ant-oat01-xyz"));
    let e = perguntar(&c.cfg, &cl, &sem_ambiente, "sem-modelo", "x")
        .await
        .unwrap_err();
    assert_eq!(e, ErroPensar::SemModelo("falso-openai".into()));
    let e = perguntar(&c.cfg, &cl, &sem_ambiente, "fantasma", "x")
        .await
        .unwrap_err();
    assert!(
        matches!(&e, ErroPensar::ProvedorDesconhecido { provedor, existentes } if provedor == "nao-existe" && existentes.contains("groq"))
    );
    // Bot antigo da NVIDIA: segue na lista, sem problema, e ao usar diz o que fazer.
    assert!(zylos_pensar::bots::listar(&c.cfg.pasta_bots)
        .iter()
        .any(|b| b.nome == "antigo" && b.problema.is_none()));
    let e = perguntar(&c.cfg, &cl, &sem_ambiente, "antigo", "x")
        .await
        .unwrap_err();
    assert_eq!(e, ErroPensar::ProvedorRetirado("nvidia".into()));
    let aviso = e.to_string();
    assert!(aviso.contains("escolha outro"), "{aviso}");
    assert!(
        aviso.chars().count() <= 120,
        "acima disso o cockpit troca o aviso por uma frase genérica"
    );
    let e = listar_modelos(&c.cfg, &cl, &sem_ambiente, "nvidia")
        .await
        .unwrap_err();
    assert_eq!(e, ErroPensar::ProvedorRetirado("nvidia".into()));
    assert_eq!(
        perguntar(&c.cfg, &cl, &sem_ambiente, "ninguem", "x")
            .await
            .unwrap_err(),
        ErroPensar::BotInexistente("ninguem".into())
    );
    assert_eq!(
        perguntar(&c.cfg, &cl, &sem_ambiente, "..", "x")
            .await
            .unwrap_err(),
        ErroPensar::NomeInvalido
    );
    assert_eq!(
        perguntar(&c.cfg, &cl, &sem_ambiente, "vigia", "  ")
            .await
            .unwrap_err(),
        ErroPensar::PerguntaVazia
    );
}

#[tokio::test]
async fn lista_modelos_nas_duas_linguas() {
    let c = cena().await;
    let cl = reqwest::Client::new();
    assert_eq!(
        listar_modelos(&c.cfg, &cl, &sem_ambiente, "falso-openai")
            .await
            .unwrap(),
        vec!["gpt-y", "gpt-z"]
    );
    assert_eq!(
        listar_modelos(&c.cfg, &cl, &sem_ambiente, "falso-anthropic")
            .await
            .unwrap(),
        vec!["claude-a", "claude-b"]
    );
    let e = listar_modelos(&c.cfg, &cl, &sem_ambiente, "nao-ha")
        .await
        .unwrap_err();
    assert!(
        matches!(&e, ErroPensar::ProvedorNaoExiste { provedor, .. } if provedor == "nao-ha"),
        "{e:?}"
    );
    let e = listar_modelos(&c.cfg, &cl, &sem_ambiente, "falso-sem-chave")
        .await
        .unwrap_err();
    assert!(matches!(&e, ErroPensar::ChaveFaltando { .. }), "{e:?}");
}

#[tokio::test]
async fn lista_provedores_com_estado_da_chave_sem_valor() {
    let c = cena().await;
    let lista = listar_provedores(&c.cfg, &sem_ambiente).unwrap();
    let achar = |n: &str| lista.iter().find(|p| p.nome == n).unwrap().clone();
    assert!(achar("falso-openai").chave_pronta);
    assert!(achar("falso-openai").problema_da_chave.is_none());
    let sem = achar("falso-sem-chave");
    assert!(!sem.chave_pronta);
    assert!(sem.problema_da_chave.unwrap().contains("NAO_EXISTE_KEY"));
    let oat = achar("falso-oat");
    assert!(
        !oat.chave_pronta,
        "token de assinatura não conta como chave pronta"
    );
    assert!(
        lista.iter().any(|p| p.nome == "groq"),
        "as de fábrica aparecem"
    );
    let json = serde_json::to_string(&lista).unwrap();
    assert!(
        !json.contains(CHAVE) && !json.contains("sk-ant-oat01-xyz"),
        "a lista nunca traz valor de chave"
    );
}

#[test]
fn config_do_ambiente() {
    let amb = |n: &str| match n {
        "USERPROFILE" => Some("C:\\U".to_string()),
        "LOCALAPPDATA" => Some("C:\\L".to_string()),
        "ZYLOS_PENSAR_TEMPO_LIMITE_S" => Some("7".to_string()),
        _ => None,
    };
    let c = Config::de(&amb);
    assert_eq!(c.pasta_bots, Path::new("C:\\U").join(".zylos").join("bots"));
    assert_eq!(
        c.arquivo_chaves,
        Path::new("C:\\L").join("hermes").join(".env")
    );
    assert_eq!(c.tempo_limite, Duration::from_secs(7));
    let ruim = |n: &str| (n == "ZYLOS_PENSAR_TEMPO_LIMITE_S").then(|| "9999".to_string());
    assert_eq!(
        Config::de(&ruim).tempo_limite,
        zylos_pensar::TEMPO_LIMITE_PADRAO
    );
}

/// F28.1: ficha sem `nome_chave` (servidor local) fala sem `Authorization` e sem precisar de
/// nenhuma chave no `.env` (acabou a gambiarra `OLLAMA_KEY=x`).
#[tokio::test]
async fn ficha_sem_chave_vai_sem_authorization() {
    let end = subir().await;
    let dir = tempfile::tempdir().unwrap();
    let bots = dir.path().join("bots");
    std::fs::create_dir_all(&bots).unwrap();
    std::fs::write(
        dir.path().join("provedores.toml"),
        format!(
            "[[provedor]]\nnome = \"local\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\n"
        ),
    )
    .unwrap();
    bot(
        &bots,
        "caseiro",
        "local",
        Some("llama3.2"),
        "Você é caseiro.",
    );
    let cfg = Config {
        pasta_bots: bots,
        arquivo_chaves: dir.path().join(".env-que-nao-existe"),
        provedores_extra: Some(dir.path().join("provedores.toml")),
        tempo_limite: Duration::from_secs(5),
    };
    let sem_ambiente = |_: &str| None;
    let r = perguntar(
        &cfg,
        &reqwest::Client::new(),
        &sem_ambiente,
        "caseiro",
        "oi",
    )
    .await
    .unwrap();
    assert!(r.resposta.starts_with("auth=|"), "{}", r.resposta);
    let lista = listar_provedores(&cfg, &sem_ambiente).unwrap();
    let local = lista.iter().find(|p| p.nome == "local").unwrap();
    assert!(local.chave_pronta && local.nome_chave.is_none());
    let ollama = lista.iter().find(|p| p.nome == "ollama").unwrap();
    assert!(ollama.chave_pronta, "ollama de fábrica não pede chave");
}

/// F28.5: a descoberta acha um "Ollama" nesta máquina e outro "na rede" (127.0.0.2, que o
/// Linux entrega ao mesmo servidor) e devolve as fichas prontas, a da rede com
/// `rede_interna = true`.
#[tokio::test]
async fn descoberta_acha_servidor_local_e_da_rede() {
    use zylos_pensar::descoberta::{descobrir, Opcoes};
    let app = Router::new().route(
        "/v1/models",
        axum::routing::get(|| async {
            Json(json!({"data": [{"id": "llama3.2"}, {"id": "qwen3"}]}))
        }),
    );
    let l = tokio::net::TcpListener::bind("0.0.0.0:0").await.unwrap();
    let porta = l.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let op = Opcoes {
        rede: true,
        portas: vec![("ollama".into(), porta)],
        hosts_rede: vec!["127.0.0.2".parse().unwrap(), "8.8.8.8".parse().unwrap()],
        ..Opcoes::default()
    };
    let achados = descobrir(&op).await;
    assert_eq!(achados.len(), 2, "{achados:#?}");
    let local = &achados[0];
    assert!(local.local);
    assert_eq!(local.endereco, format!("http://localhost:{porta}/v1"));
    assert_eq!(local.modelos, vec!["llama3.2", "qwen3"]);
    assert_eq!(local.ficha.nome, "ollama");
    assert!(local.ficha.nome_chave.is_none());
    let rede = &achados[1];
    assert!(!rede.local && rede.ficha.rede_interna);
    assert_eq!(rede.ficha.nome, "ollama-127-0-0-2");
    assert_eq!(rede.ficha.modelo_padrao.as_deref(), Some("llama3.2"));
    // Sem `rede`, só esta máquina.
    let so_local = descobrir(&Opcoes {
        rede: false,
        ..op.clone()
    })
    .await;
    assert_eq!(so_local.len(), 1);
}

#[tokio::test]
async fn bot_no_modelo_padrao_segue_o_padrao_global() {
    let c = cena().await;
    let cl = reqwest::Client::new();
    let bots = c.cfg.pasta_bots.clone();
    bot(&bots, "geral", "padrao", None, "Você é o Geral.");
    bot(&bots, "geral-fixo", "padrao", Some("m-fixo"), "a");

    // Sem padrão escolhido, o erro diz onde escolher.
    let e = perguntar(&c.cfg, &cl, &sem_ambiente, "geral", "oi")
        .await
        .unwrap_err();
    assert_eq!(e, ErroPensar::SemModeloPadrao);
    assert!(e.to_string().contains("Preferências"), "{e}");
    assert_eq!(zylos_pensar::modelo_padrao(&c.cfg).unwrap(), None);

    // Escolhido: o bot usa o provedor e o modelo do padrão.
    let antes = std::fs::read_to_string(c.cfg.provedores_extra.as_ref().unwrap()).unwrap();
    zylos_pensar::definir_modelo_padrao(&c.cfg, Some("falso-openai/m-global")).unwrap();
    let depois = std::fs::read_to_string(c.cfg.provedores_extra.as_ref().unwrap()).unwrap();
    assert!(
        depois.starts_with("padrao = \"falso-openai/m-global\""),
        "{depois}"
    );
    assert!(
        depois.contains(antes.trim()),
        "as fichas ficam como estavam"
    );
    let r = perguntar(&c.cfg, &cl, &sem_ambiente, "geral", "oi")
        .await
        .unwrap();
    assert_eq!(
        (r.provedor.as_str(), r.modelo.as_str()),
        ("falso-openai", "m-global")
    );
    // O modelo do bot vence o do padrão.
    let r = perguntar(&c.cfg, &cl, &sem_ambiente, "geral-fixo", "oi")
        .await
        .unwrap();
    assert_eq!(r.modelo, "m-fixo");

    // Trocar o padrão muda todos os bots que o seguem, sem mexer neles.
    zylos_pensar::definir_modelo_padrao(&c.cfg, Some("falso-anthropic/m-outro")).unwrap();
    let r = perguntar(&c.cfg, &cl, &sem_ambiente, "geral", "oi")
        .await
        .unwrap();
    assert_eq!(
        (r.provedor.as_str(), r.modelo.as_str()),
        ("falso-anthropic", "m-outro")
    );
    assert_eq!(
        zylos_pensar::modelo_padrao(&c.cfg).unwrap().as_deref(),
        Some("falso-anthropic/m-outro")
    );

    // Provedor que não existe (ou o próprio "padrao") não é aceito e o arquivo não muda.
    let guardado = std::fs::read_to_string(c.cfg.provedores_extra.as_ref().unwrap()).unwrap();
    for ruim in ["nao-existe/m", "padrao", "padrao/x"] {
        let e = zylos_pensar::definir_modelo_padrao(&c.cfg, Some(ruim)).unwrap_err();
        assert!(matches!(e, ErroPensar::Catalogo(_)), "{ruim}: {e:?}");
    }
    assert_eq!(
        std::fs::read_to_string(c.cfg.provedores_extra.as_ref().unwrap()).unwrap(),
        guardado
    );

    // Tirar o padrão volta ao erro claro.
    zylos_pensar::definir_modelo_padrao(&c.cfg, None).unwrap();
    assert_eq!(
        perguntar(&c.cfg, &cl, &sem_ambiente, "geral", "oi")
            .await
            .unwrap_err(),
        ErroPensar::SemModeloPadrao
    );
}

#[test]
fn ficha_chamada_padrao_e_recusada() {
    let txt = "[[provedor]]\nnome = \"padrao\"\nlingua = \"openai_chat\"\nendereco = \"http://127.0.0.1:9/v1\"\n";
    let e = zylos_pensar::provedores::Catalogo::carregar(Some(txt)).unwrap_err();
    assert!(e.contains("reservado"), "{e}");
}

/// F16 16.5: a chave do cofre do tenant vence a da instalação; sem ela no cofre, vale a da
/// instalação; e o cofre também passa pelas mesmas recusas.
#[tokio::test]
async fn cofre_do_tenant_vence_a_chave_da_instalacao() {
    use zylos_pensar::preparar_com_cofre;
    let c = cena().await;
    let cofre = |n: &str| (n == "FALSA_KEY").then(|| " do-cofre \n".to_string());
    let p = preparar_com_cofre(&c.cfg, &sem_ambiente, &cofre, "vigia").unwrap();
    assert_eq!(p.chave.expor(), "do-cofre");
    let vazio = |_: &str| None;
    let p = preparar_com_cofre(&c.cfg, &sem_ambiente, &vazio, "vigia").unwrap();
    assert_eq!(p.chave.expor(), CHAVE);
    // Chave que falta na instalação pode vir só do cofre.
    let so_no_cofre = |n: &str| (n == "NAO_EXISTE_KEY").then(|| "k".to_string());
    assert!(preparar_com_cofre(&c.cfg, &sem_ambiente, &so_no_cofre, "sem-chave").is_ok());
    let expansao = |n: &str| (n == "FALSA_KEY").then(|| "${OUTRA}".to_string());
    assert!(matches!(
        preparar_com_cofre(&c.cfg, &sem_ambiente, &expansao, "vigia"),
        Err(ErroPensar::ChaveInvalida { .. })
    ));
}

/// F56.9: as reservas `{nome}_2..` vêm junto da principal, na ordem, sem repetir; sem reserva,
/// a lista fica vazia.
#[tokio::test]
async fn reservas_da_chave_vem_na_ordem_sem_repetir() {
    use zylos_pensar::preparar_com_cofre;
    let c = cena().await;
    let ambiente = |n: &str| match n {
        "FALSA_KEY_2" => Some("reserva-2".to_string()),
        "FALSA_KEY_3" => Some(CHAVE.to_string()),
        "FALSA_KEY_4" => Some("reserva-2".to_string()),
        _ => None,
    };
    let cofre = |n: &str| (n == "FALSA_KEY_5").then(|| "do-cofre-5".to_string());
    let p = preparar_com_cofre(&c.cfg, &ambiente, &cofre, "vigia").unwrap();
    let reservas: Vec<&str> = p.chaves_extra.iter().map(|s| s.expor()).collect();
    assert_eq!(reservas, ["reserva-2", "do-cofre-5"]);
    let p = preparar_com_cofre(&c.cfg, &sem_ambiente, &|_| None, "vigia").unwrap();
    assert!(p.chaves_extra.is_empty());
}
