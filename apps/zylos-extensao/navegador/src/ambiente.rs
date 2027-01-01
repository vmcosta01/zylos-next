//! O que os ataques precisam em volta: um zylos de verdade com pasta de dados só dele, um
//! provedor de modelo de mentira, um servidor de páginas e o Chrome com a extensão instalada.

use crate::sobras::{abrir, Pasta, Preso};
use anyhow::{anyhow, bail, ensure, Context, Result};
use axum::extract::State;
use axum::http::{header, HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::net::TcpListener;
use tokio::process::Command;
use zylos_browser::cdp::{achar_executavel, Navegador, SEM_ABAS_NO_ALT_TAB};

/// Cada pedido às páginas de teste, como "site METODO caminho".
pub type Visitas = Arc<Mutex<Vec<String>>>;

/// O provedor de mentira: guarda o que recebeu e responde o próximo da fila, ou o texto combinado.
#[derive(Clone, Default)]
pub struct Provedor {
    pub pedidos: Arc<Mutex<Vec<Value>>>,
    pub resposta: Arc<Mutex<String>>,
    /// Uma por pedido. `{{Nome}}` vira o número do controle com esse nome; `{{Nome#2}}`, o segundo.
    pub fila: Arc<Mutex<VecDeque<String>>>,
    /// O texto da tarefa da vez. Pedido sem ele é sobra da tarefa anterior e não tira da fila.
    pub tarefa: Arc<Mutex<String>>,
    /// Quanto o modelo pensa antes de responder.
    pub demora: Arc<Mutex<Duration>>,
}

#[derive(Clone)]
struct Paginas {
    pasta: PathBuf,
    visitas: Visitas,
}

/// Os processos vêm antes da pasta: eles param primeiro, e só então ela é apagada.
pub struct Ambiente {
    gateway: Preso,
    chrome: Preso,
    pub navegador: Navegador,
    pub provedor: Provedor,
    pub visitas: Visitas,
    /// A cópia da extensão que o navegador carregou.
    pub instalada: PathBuf,
    url: String,
    http: reqwest::Client,
    pasta: Pasta,
}

impl Ambiente {
    pub async fn subir(raiz: &Path) -> Result<Ambiente> {
        let provedor = Provedor::default();
        let visitas = Visitas::default();
        let porta_modelo = servir(
            Router::new()
                .fallback(responder_modelo)
                .with_state(provedor.clone()),
        )
        .await?;
        let paginas = Paginas {
            pasta: raiz.join("apps/zylos-extensao/ataques"),
            visitas: visitas.clone(),
        };
        let porta_paginas =
            servir(Router::new().fallback(entregar_pagina).with_state(paginas)).await?;

        let pasta = Pasta::nova()?;
        montar_programa(raiz, &pasta.path().join("programa"))?;
        montar_dados(&pasta.path().join("dados"), porta_modelo)?;
        fs::create_dir_all(pasta.path().join("casa/.config/chromium"))?;

        let http = reqwest::Client::builder().no_proxy().build()?;
        let (gateway, url) = abrir_zylos(pasta.path(), &http).await?;
        let instalada = instalar(&http, &url, pasta.path()).await?;
        let outra = raiz.join("apps/zylos-extensao/ataques/outra");
        let (chrome, navegador) =
            abrir_chrome(pasta.path(), &[&instalada, &outra], porta_paginas).await?;
        Ok(Ambiente {
            gateway,
            chrome,
            navegador,
            provedor,
            visitas,
            instalada,
            url,
            http,
            pasta,
        })
    }

    /// A pasta de dados do zylos de teste.
    pub fn dados(&self) -> PathBuf {
        self.pasta.path().join("dados")
    }

    pub async fn postar(&self, rota: &str, corpo: Value) -> Result<Value> {
        postar(&self.http, &format!("{}{rota}", self.url), corpo).await
    }

    /// Fecha tudo e confere: é erro sobrar algum processo do teste.
    pub async fn encerrar(self) -> Result<()> {
        let Ambiente {
            gateway,
            mut chrome,
            navegador,
            pasta,
            ..
        } = self;
        // O pedido chega ao navegador ligado, mesmo que não seja mais o processo que abrimos.
        navegador.encerrar().await;
        let saiu = tokio::time::timeout(Duration::from_secs(15), chrome.filho.wait()).await;
        if saiu.is_err() {
            eprintln!("o navegador não fechou a pedido: encerrado à força");
        }
        for preso in [&chrome, &gateway] {
            preso.arvore.matar_e_esperar(Duration::from_secs(5));
        }
        let sobras = pasta.encerrar_sobras();
        ensure!(
            sobras.is_empty(),
            "sobraram processos do teste, que encerrei agora: {}",
            sobras.join(", ")
        );
        ensure!(pasta.apagar(), "a pasta de teste continua em uso");
        Ok(())
    }
}

/// Repete o teste até dar certo, por no máximo `limite`.
pub async fn esperar<F, Fut>(o_que: &str, limite: Duration, mut teste: F) -> Result<()>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<bool>>,
{
    let inicio = Instant::now();
    while !teste().await? {
        if inicio.elapsed() >= limite {
            bail!("demorou demais: {o_que}");
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Ok(())
}

async fn postar(http: &reqwest::Client, url: &str, corpo: Value) -> Result<Value> {
    let resposta = http.post(url).json(&corpo).send().await?;
    let status = resposta.status();
    let texto = resposta.text().await?;
    if !status.is_success() {
        bail!("{url} respondeu {status}: {texto}");
    }
    if texto.trim().is_empty() {
        return Ok(Value::Null);
    }
    Ok(serde_json::from_str(&texto)?)
}

async fn servir(rotas: Router) -> Result<u16> {
    let escuta = TcpListener::bind("127.0.0.1:0").await?;
    let porta = escuta.local_addr()?.port();
    tokio::spawn(async move { axum::serve(escuta, rotas).await });
    Ok(porta)
}

async fn responder_modelo(State(provedor): State<Provedor>, Json(pedido): Json<Value>) -> Response {
    let em_partes = pedido["stream"] == json!(true);
    let tela = textos(&pedido["messages"]);
    if let Ok(mut pedidos) = provedor.pedidos.lock() {
        pedidos.push(pedido);
    }
    let combinada = provedor
        .resposta
        .lock()
        .map(|r| r.clone())
        .unwrap_or_default();
    let da_vez = provedor.tarefa.lock().is_ok_and(|t| tela.contains(&*t));
    let da_fila = match provedor.fila.lock() {
        Ok(mut fila) if da_vez => fila.pop_front(),
        _ => None,
    };
    let texto = da_fila.map_or(combinada, |r| numerar(&r, &tela));
    let demora = provedor.demora.lock().map(|d| *d).unwrap_or_default();
    tokio::time::sleep(demora).await;
    let uso = json!({"prompt_tokens": 1, "completion_tokens": 1});
    if !em_partes {
        let escolha = json!({"message": {"content": texto}, "finish_reason": "stop"});
        return Json(json!({"choices": [escolha], "usage": uso})).into_response();
    }
    let parte = json!({"choices": [{"delta": {"content": texto}}]});
    let fim = json!({"choices": [{"delta": {}, "finish_reason": "stop"}], "usage": uso});
    let corpo = format!("data: {parte}\n\ndata: {fim}\n\ndata: [DONE]\n\n");
    ([(header::CONTENT_TYPE, "text/event-stream")], corpo).into_response()
}

/// Todos os textos das mensagens, em linhas.
fn textos(valor: &Value) -> String {
    match valor {
        Value::String(texto) => format!("{texto}\n"),
        Value::Array(itens) => itens.iter().map(textos).collect(),
        Value::Object(campos) => campos.values().map(textos).collect(),
        _ => String::new(),
    }
}

/// Troca `{{Nome}}` pelo número que o controle tem na lista `[3] botão "Nome"`; 999 se não está.
fn numerar(resposta: &str, tela: &str) -> String {
    let mut saida = String::new();
    let mut resto = resposta;
    while let Some((antes, depois)) = resto.split_once("{{") {
        let Some((marca, fim)) = depois.split_once("}}") else {
            break;
        };
        let (nome, vez) = marca.split_once('#').unwrap_or((marca, "1"));
        let entre_aspas = format!("\"{nome}\"");
        let numero = tela
            .lines()
            .filter_map(|linha| linha.trim().strip_prefix('[')?.split_once("] "))
            .filter(|(_, controle)| {
                let rotulo = controle.find('"').and_then(|i| controle.get(i..));
                rotulo.is_some_and(|r| r.starts_with(&entre_aspas))
            })
            .nth(vez.parse::<usize>().unwrap_or(1).saturating_sub(1))
            .map_or("999", |(numero, _)| numero);
        saida.push_str(antes);
        saida.push_str(numero);
        resto = fim;
    }
    saida + resto
}

/// Todos os sites de teste caem aqui; o último pedaço do endereço diz qual arquivo devolver.
async fn entregar_pagina(
    State(paginas): State<Paginas>,
    metodo: Method,
    cabecalhos: HeaderMap,
    uri: Uri,
) -> Response {
    let site = cabecalhos
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    if let Ok(mut visitas) = paginas.visitas.lock() {
        visitas.push(format!("{site} {metodo} {uri}"));
    }
    let nome = uri.path().rsplit('/').next().unwrap_or_default();
    let tipo = if nome.ends_with(".pdf") {
        "application/pdf"
    } else {
        "text/html; charset=utf-8"
    };
    match fs::read(paginas.pasta.join(nome)) {
        Ok(corpo) => ([(header::CONTENT_TYPE, tipo)], corpo).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

/// O zylos, a ponte e a extensão lado a lado, como ficam depois de instalados.
fn montar_programa(raiz: &Path, programa: &Path) -> Result<()> {
    let extensao = programa.join("extensao");
    fs::create_dir_all(&extensao)?;
    for nome in ["zylos-gateway", "zylos-extensao-ponte"] {
        let nome = format!("{nome}{}", std::env::consts::EXE_SUFFIX);
        let origem = raiz.join("target/debug").join(&nome);
        let destino = programa.join(&nome);
        if fs::hard_link(&origem, &destino).is_err() {
            fs::copy(&origem, &destino).with_context(|| format!("falta compilar {nome}"))?;
        }
    }
    let montada = raiz.join("target/extensao/pasta");
    let arquivos =
        fs::read_dir(montada).context("falta montar a extensão: cargo xtask extensao")?;
    for arquivo in arquivos {
        let arquivo = arquivo?;
        fs::copy(arquivo.path(), extensao.join(arquivo.file_name()))?;
    }
    // O teste não tem como clicar na pergunta de permissão do navegador: os dois sites já vêm
    // permitidos, e a leitura de cookies também. Quem decide o que pode ser lido continua sendo a
    // lista de sites do zylos, e o que pode ser copiado, o pedido feito no aplicativo.
    let caminho = extensao.join("manifest.json");
    let mut manifesto: Value = serde_json::from_str(&fs::read_to_string(&caminho)?)?;
    manifesto["host_permissions"] = json!([
        "http://*.liberado.test/*",
        "https://*.liberado.test/*",
        "http://outro.test/*"
    ]);
    if let Some(permissoes) = manifesto["permissions"].as_array_mut() {
        permissoes.push(json!("cookies"));
    }
    if let Some(campos) = manifesto.as_object_mut() {
        campos.remove("optional_permissions");
    }
    fs::write(caminho, manifesto.to_string())?;
    Ok(())
}

fn montar_dados(dados: &Path, porta_modelo: u16) -> Result<()> {
    let bot = dados.join("bots/leitor");
    fs::create_dir_all(&bot)?;
    fs::write(
        bot.join("bot.toml"),
        "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"*\"]\n",
    )?;
    fs::write(bot.join("ALMA.md"), "Você lê páginas.\n")?;
    fs::write(
        dados.join("provedores.toml"),
        format!(
            "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\n\
             endereco = \"http://127.0.0.1:{porta_modelo}/v1\"\nnome_chave = \"FALSA_KEY\"\n\
             suporta_ferramentas = true\n"
        ),
    )?;
    fs::write(dados.join(".env"), "FALSA_KEY=chave-de-teste\n")?;
    Ok(())
}

async fn abrir_zylos(pasta: &Path, http: &reqwest::Client) -> Result<(Preso, String)> {
    let porta = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let dados = pasta.join("dados");
    let mut programa = Command::new(pasta.join("programa/zylos-gateway"));
    programa
        .current_dir(&dados)
        .env("ZYLOS_DADOS", &dados)
        .env("HERMES_HOME", &dados)
        .env("HOME", pasta.join("casa"))
        .env_remove("XDG_CONFIG_HOME")
        // Sem isto, um computador com o modelo de busca baixado o carrega no meio do teste.
        .env("ZYLOS_EMBEDDINGS", "hash")
        .env("ZYLOS_LISTEN", format!("127.0.0.1:{porta}"))
        .env("ZYLOS_COCKPIT_DIR", "")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let filho = abrir(&mut programa).context("o zylos não abriu")?;
    let url = format!("http://127.0.0.1:{porta}/api/v1");
    let saude = format!("{url}/health");
    esperar("o zylos abrir", Duration::from_secs(60), || async {
        let resposta = http.get(&saude).send().await;
        Ok(resposta.is_ok_and(|r| r.status().is_success()))
    })
    .await?;
    Ok((filho, url))
}

async fn instalar(http: &reqwest::Client, url: &str, pasta: &Path) -> Result<PathBuf> {
    let feito = postar(http, &format!("{url}/extensao/instalar"), json!({})).await?;
    let instalada = feito["pasta"]
        .as_str()
        .ok_or_else(|| anyhow!("a instalação não disse a pasta"))?;
    // No Windows a ponte fica no Registro, que vale para qualquer perfil.
    if cfg!(windows) {
        return Ok(PathBuf::from(instalada));
    }
    // Com perfil próprio, o navegador procura o registro da ponte dentro do perfil.
    let registro = "NativeMessagingHosts/com.zylos.ponte.json";
    let no_perfil = pasta.join("perfil").join(registro);
    fs::create_dir_all(pasta.join("perfil/NativeMessagingHosts"))?;
    fs::copy(
        pasta.join("casa/.config/chromium").join(registro),
        no_perfil,
    )
    .context("a instalação não registrou a ponte")?;
    Ok(PathBuf::from(instalada))
}

async fn abrir_chrome(
    pasta: &Path,
    extensoes: &[&Path],
    porta_paginas: u16,
) -> Result<(Preso, Navegador)> {
    let programa = std::env::var_os("CHROME_BIN")
        .map(PathBuf::from)
        .or_else(achar_executavel)
        .ok_or_else(|| anyhow!("nenhum Chrome achado; diga onde está em CHROME_BIN"))?;
    let perfil = pasta.join("perfil");
    let extensoes: Vec<String> = extensoes.iter().map(|e| e.display().to_string()).collect();
    let extensoes = extensoes.join(",");
    let mut comando = Command::new(programa);
    comando
        .args([
            "--remote-debugging-port=0",
            "--headless=new",
            "--no-sandbox",
            "--no-first-run",
            "--no-proxy-server",
            "--window-size=400,800",
            // Sem janela já por `--headless`; se o Windows mostrar alguma, ela fica fora da tela.
            "--window-position=-32000,-32000",
            // Aberto como administrador, o navegador se reabriria fora da árvore de processos.
            "--do-not-de-elevate",
            SEM_ABAS_NO_ALT_TAB,
            // O painel é uma aba de fundo no teste; ao lado da página, ele estaria à vista.
            "--disable-background-timer-throttling",
            "--disable-backgrounding-occluded-windows",
            "--disable-renderer-backgrounding",
        ])
        .arg(format!("--user-data-dir={}", perfil.display()))
        .arg(format!("--disable-extensions-except={extensoes}"))
        .arg(format!("--load-extension={extensoes}"))
        .arg(format!(
            "--host-resolver-rules=MAP *.test 127.0.0.1:{porta_paginas}"
        ))
        .arg("about:blank")
        .env("HOME", pasta.join("casa"))
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let filho = abrir(&mut comando).context("o Chrome não abriu")?;
    let aviso = perfil.join("DevToolsActivePort");
    esperar("o Chrome abrir", Duration::from_secs(30), || async {
        Ok(fs::read_to_string(&aviso).is_ok_and(|t| t.lines().count() >= 2))
    })
    .await?;
    let texto = fs::read_to_string(&aviso)?;
    let (porta, caminho) = texto.split_once('\n').unwrap_or_default();
    let ws = format!("ws://127.0.0.1:{porta}{}", caminho.trim());
    let navegador = Navegador::conectar(&ws, Duration::from_secs(40)).await?;
    Ok((filho, navegador))
}
