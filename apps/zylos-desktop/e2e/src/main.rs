//! E2E do app desktop instalado (19.F2, 19.F3, 19.F4, 19.B4 e as medidas do 19.F5).
//!
//! Roda o app de verdade pelo `tauri-driver` (WebView2 no Windows, WebKitGTK no Linux), com o
//! provedor falso na porta do LM Studio e as pastas de dados, bots e provedores num diretório
//! temporário. Cada cenário usa o que o anterior deixou (o assistente inicial só aparece na
//! primeira vez), então a ordem é fixa:
//!
//! 1. `instalar`: NSIS em modo silencioso (`/S`), só com `--instalador`;
//! 2. `primeira-vez`: assistente inicial com o provedor falso, conta com ferramenta, ferramenta
//!    com aprovação aprovada pelo cartão, X da janela esconde na bandeja com o gateway vivo,
//!    sair pelo app sem sobrar nenhum `zylos-gateway`;
//! 3. `queda`: mata o gateway no meio de uma execução; o app sobe outro e a execução termina;
//! 4. `notificacoes`: falha e execução longa concluída com a janela escondida viram notificação;
//! 5. `controle-do-computador` (só no Windows): o agente escreve no Bloco de Notas pelas
//!    ferramentas `computador.*` e o Esc para uma execução no meio, com a barra sumindo;
//! 6. `atualizacao`: só com `--atualizacao`; serve um `latest.json` local com a versão nova
//!    assinada com a chave de teste, o app baixa, reinicia na versão nova e os dados ficam;
//! 7. `desinstalar`: só com `--instalador`.
//!
//! No fim escreve o relatório (`--relatorio`) com o resultado e as medidas.
//!
//! ```text
//! zylos-desktop-e2e --app <exe> [--instalador <nsis.exe>] [--atualizacao <pasta>]
//!     [--versao-nova <x.y.z>] [--driver-nativo <msedgedriver>] [--pasta <dir>] [--relatorio <md>]
//! ```

mod celular;
mod driver;
mod janela;
mod modelo;
mod nativo;
#[allow(dead_code, reason = "o E2E só lê o nonce; inserir é do app")]
#[path = "../../src-tauri/src/computador/nonce_captura.rs"]
mod nonce_captura;
mod processos;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Context, Result};
use driver::Client;

use driver::{botao, esperar, esperar_texto, existe, invocar, js, perguntar};

const PERSONA: &str = "analista-dados";

#[derive(Debug, Default)]
struct Opcoes {
    app: Option<PathBuf>,
    instalador: Option<PathBuf>,
    atualizacao: Option<PathBuf>,
    versao_nova: Option<String>,
    nativo: Option<PathBuf>,
    pasta: Option<PathBuf>,
    relatorio: Option<PathBuf>,
}

fn ler_opcoes() -> Result<Opcoes> {
    let mut o = Opcoes::default();
    let mut a = std::env::args().skip(1);
    while let Some(k) = a.next() {
        let mut v = || a.next().with_context(|| format!("falta o valor de {k}"));
        match k.as_str() {
            "--app" => o.app = Some(v()?.into()),
            "--instalador" => o.instalador = Some(v()?.into()),
            "--atualizacao" => o.atualizacao = Some(v()?.into()),
            "--versao-nova" => o.versao_nova = Some(v()?),
            "--driver-nativo" => o.nativo = Some(v()?.into()),
            "--pasta" => o.pasta = Some(v()?.into()),
            "--relatorio" => o.relatorio = Some(v()?.into()),
            outro => bail!("opção desconhecida: {outro}"),
        }
    }
    Ok(o)
}

/// Onde o app guarda as coisas neste teste.
struct Pastas {
    raiz: PathBuf,
    dados: PathBuf,
    bots: PathBuf,
    /// CÓRTEX C20: nonce desta corrida; o app grava nos prints e o teste só aceita estes.
    nonce: String,
}

impl Pastas {
    fn em(raiz: PathBuf) -> Result<Self> {
        let p = Self {
            dados: raiz.join("dados"),
            bots: raiz.join("bots"),
            raiz,
            nonce: nonce_captura::gerar(),
        };
        std::fs::create_dir_all(&p.dados)?;
        std::fs::create_dir_all(&p.bots)?;
        Ok(p)
    }

    fn ambiente(&self, extra: &[(&str, String)]) -> Vec<(String, String)> {
        let mut v = vec![
            ("ZYLOS_DESKTOP_DADOS".to_string(), texto(&self.dados)),
            ("ZYLOS_BOTS_DIR".to_string(), texto(&self.bots)),
            (
                "ZYLOS_PROVEDORES".to_string(),
                texto(&self.raiz.join("provedores.toml")),
            ),
            ("RUST_LOG".to_string(), "info".to_string()),
            (nonce_captura::VARIAVEL.to_string(), self.nonce.clone()),
            // Pasta própria para o perfil da WebView2: a WebView2 (como o Chromium desde a
            // 136) ignora `--remote-debugging-port` no perfil padrão, e sem a porta o
            // msedgedriver não acha a página. No Linux a variável não faz nada.
            (
                "WEBVIEW2_USER_DATA_FOLDER".to_string(),
                texto(&self.raiz.join("webview2")),
            ),
            // 29.B6: a porta do celular (desligada até a chave) só no loopback e com o
            // certificado na pasta do teste.
            (
                "ZYLOS_CELULAR_ENDERECO".to_string(),
                PORTA_CELULAR.to_string(),
            ),
            (
                "ZYLOS_CELULAR_ENDERECOS".to_string(),
                "127.0.0.1".to_string(),
            ),
            (
                "ZYLOS_CELULAR_DIR".to_string(),
                texto(&self.raiz.join("celular")),
            ),
        ];
        v.extend(extra.iter().map(|(k, x)| (k.to_string(), x.clone())));
        v
    }

    /// O bot que o assistente inicial criou (o nome muda com o modelo escolhido).
    fn bot(&self) -> Result<String> {
        std::fs::read_dir(&self.bots)?
            .filter_map(Result::ok)
            .find(|e| e.path().join("bot.toml").exists())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .context("nenhum bot na pasta de bots")
    }

    /// Todo o log do app até agora.
    fn log_do_app(&self) -> String {
        Self::log_em(&self.dados)
    }

    /// O log do app guardado em `<dados>/logs`.
    fn log_em(dados: &Path) -> String {
        let Ok(it) = std::fs::read_dir(dados.join("logs")) else {
            return String::new();
        };
        let mut nomes: Vec<PathBuf> = it
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("desktop-"))
            })
            .collect();
        nomes.sort();
        nomes
            .iter()
            .filter_map(|p| std::fs::read_to_string(p).ok())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn texto(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// Resultado de um cenário, para o relatório.
struct Cenario {
    nome: &'static str,
    ok: bool,
    detalhe: String,
}

#[derive(Default)]
struct Medidas {
    instalador_bytes: Option<u64>,
    partida_ate_assistente: Option<Duration>,
    partida_ate_chat: Option<Duration>,
    memoria_parada: Option<processos::Arvore>,
}

/// O app em execução (o processo que o `tauri-driver` abriu).
fn pid_do_app(app: &Path) -> Option<u32> {
    let nome = app.file_stem()?.to_string_lossy().into_owned();
    processos::com_nome(&nome).into_iter().next()
}

// ---------------------------------------------------------------- cenários

async fn primeira_vez(
    c: &Client,
    app: &Path,
    pastas: &Pastas,
    medidas: &mut Medidas,
    t0: Instant,
) -> Result<String> {
    esperar(c, "[data-teste=assistente]", Duration::from_secs(90)).await?;
    medidas.partida_ate_assistente = Some(t0.elapsed());
    let mut testado = false;
    let mut criado = false;
    for _ in 0..20 {
        if existe(c, "[data-teste=perguntar]").await {
            break;
        }
        if !testado && existe(c, "[data-provedor=lmstudio] [data-teste=testar]").await {
            esperar(
                c,
                "[data-provedor=lmstudio] [data-teste=testar]",
                Duration::from_secs(5),
            )
            .await?
            .click()
            .await?;
            esperar_texto(
                c,
                "[data-provedor=lmstudio]",
                "funciona",
                Duration::from_secs(30),
            )
            .await?;
            testado = true;
        }
        if !criado && existe(c, "[data-teste=criar-bot]").await {
            esperar(
                c,
                &format!("[data-persona={PERSONA}]"),
                Duration::from_secs(10),
            )
            .await?
            .click()
            .await?;
            esperar(c, "[data-teste=criar-bot]", Duration::from_secs(5))
                .await?
                .click()
                .await?;
            esperar_texto(
                c,
                "[data-teste=criar-bot]",
                "criado",
                Duration::from_secs(30),
            )
            .await?;
            criado = true;
        }
        let passo = esperar(c, "[data-teste=passo]", Duration::from_secs(5))
            .await?
            .text()
            .await?;
        esperar(c, "[data-teste=avancar]", Duration::from_secs(5))
            .await?
            .click()
            .await?;
        // Espera o número do passo mudar (ou o último passo aparecer).
        let fim = Instant::now() + Duration::from_secs(10);
        while Instant::now() < fim {
            let agora = c.find("[data-teste=passo]").await?.text().await?;
            if agora != passo || existe(c, "[data-teste=perguntar]").await {
                break;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }
    if !(testado && criado) {
        bail!("o assistente terminou sem testar o provedor ({testado}) ou criar o bot ({criado})");
    }
    esperar(c, "[data-teste=perguntar]", Duration::from_secs(5))
        .await?
        .click()
        .await?;
    medidas.partida_ate_chat = medidas.partida_ate_chat.or(Some(t0.elapsed()));
    // O assistente põe a pergunta de exemplo no campo; espera isso acontecer antes de trocar.
    let fim = Instant::now() + Duration::from_secs(10);
    while Instant::now() < fim {
        let v = driver::js(
            c,
            "const t = document.querySelector('.chat-textarea'); return t ? t.value : '';",
        )
        .await?;
        if v.as_str().is_some_and(|s| !s.is_empty()) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }

    // Pergunta com ferramenta.
    perguntar(c, "Quanto é 6 * 7?").await?;
    esperar_texto(c, ".chat-messages", "Dá 42.", Duration::from_secs(60)).await?;

    // Janela aberta e parada: a memória da árvore toda.
    tokio::time::sleep(Duration::from_secs(5)).await;
    if let Some(pid) = pid_do_app(app) {
        medidas.memoria_parada = Some(processos::memoria_da_arvore(pid));
    }

    // Ferramenta que pede aprovação, aprovada pelo cartão.
    exigir_aprovacao(&pastas.bots.join(pastas.bot()?).join("bot.toml"))?;
    perguntar(c, "Agora quanto é 2 + 3?").await?;
    esperar(c, ".approval-card", Duration::from_secs(60)).await?;
    // Pela página: a barra fixa do chat (com o seletor de modelo do F37.23) pode ficar por
    // cima do cartão, e aí o clique do WebDriver é recusado.
    clicar(c, ".approval-card .btn-primary", Duration::from_secs(5)).await?;
    esperar_texto(c, ".chat-messages", "Dá 5.", Duration::from_secs(60)).await?;

    // O X esconde na bandeja e o gateway continua.
    let app_pid = pid_do_app(app).context("o processo do app sumiu")?;
    let gateways = processos::com_nome(processos::GATEWAY);
    if gateways.is_empty() {
        bail!("nenhum zylos-gateway rodando com o app aberto");
    }
    let bandeja = if janela::SUPORTADO {
        janela::fechar(app_pid)?;
        esperar_ate(
            "a janela continuou na tela depois do X",
            Duration::from_secs(10),
            Duration::from_millis(100),
            || janela::visivel(app_pid) == Some(false),
        )
        .await?;
        if !processos::vivo(app_pid) || !gateways.iter().all(|p| processos::vivo(*p)) {
            bail!("fechar a janela derrubou o app ou o gateway");
        }
        reabrir_depois_de_fechar_por_fora(app, app_pid, pastas).await?;
        "X escondeu a janela; app e gateway vivos; depois de um pedido de fechar vindo de fora, abrir de novo trouxe a janela"
    } else {
        "X da janela não conferido (só no Windows)"
    };

    // Sair pelo app: nada de gateway sobrando.
    invocar(c, "sair").await?;
    processos::esperar_sumir(
        &app.file_stem().unwrap_or_default().to_string_lossy(),
        Duration::from_secs(30),
    )
    .await?;
    processos::esperar_sumir(processos::GATEWAY, Duration::from_secs(15)).await?;
    Ok(format!(
        "assistente com o provedor falso, \"Dá 42.\" com matematica.calcular, aprovação pelo cartão, {bandeja}, sair sem gateway sobrando"
    ))
}

/// Defeito 211: um `taskkill` sem `/F` pede para fechar todas as janelas do app, também as
/// internas. O app continua vivo, e abri-lo de novo (o atalho do menu Iniciar) traz a janela.
async fn reabrir_depois_de_fechar_por_fora(app: &Path, pid: u32, pastas: &Pastas) -> Result<()> {
    let saida = tokio::process::Command::new("taskkill")
        .args(["/PID", &pid.to_string()])
        .output()
        .await
        .context("taskkill não rodou")?;
    if !saida.status.success() {
        bail!(
            "taskkill recusou: {}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    // O pedido vai para a fila de cada janela: dá tempo de ele ser atendido.
    tokio::time::sleep(Duration::from_secs(2)).await;
    if !processos::vivo(pid) {
        bail!("o pedido de fechar vindo de fora derrubou o app");
    }
    let mut segunda = tokio::process::Command::new(app)
        .envs(pastas.ambiente(&[]))
        .kill_on_drop(true)
        .spawn()
        .context("abrir o app de novo")?;
    tokio::time::timeout(Duration::from_secs(30), segunda.wait())
        .await
        .context("a segunda abertura não terminou")??;
    esperar_ate(
        "abrir de novo não trouxe a janela depois de um pedido de fechar vindo de fora",
        Duration::from_secs(10),
        Duration::from_millis(100),
        || janela::visivel(pid) == Some(true),
    )
    .await
}

/// `[aprovacao] sempre = ["matematica.*"]` no `bot.toml`, mantendo o resto.
fn exigir_aprovacao(arquivo: &Path) -> Result<()> {
    let txt = std::fs::read_to_string(arquivo)
        .with_context(|| format!("o bot criado não tem {}", arquivo.display()))?;
    let mut doc: toml_edit::DocumentMut = txt.parse()?;
    let sec = doc
        .entry("aprovacao")
        .or_insert(toml_edit::table())
        .as_table_mut()
        .context("[aprovacao] não é tabela")?;
    let mut lista = toml_edit::Array::new();
    lista.push("matematica.*");
    sec["sempre"] = toml_edit::value(lista);
    std::fs::write(arquivo, doc.to_string())?;
    Ok(())
}

/// Espera `cond()` virar verdade (consulta a cada `passo`); `Err` com `o_que` depois do prazo.
async fn esperar_ate(
    o_que: &str,
    prazo: Duration,
    passo: Duration,
    mut cond: impl FnMut() -> bool,
) -> Result<()> {
    let inicio = Instant::now();
    while !cond() {
        if inicio.elapsed() >= prazo {
            bail!("{o_que}");
        }
        tokio::time::sleep(passo).await;
    }
    Ok(())
}

async fn queda(
    c: &Client,
    medidas: &mut Medidas,
    modelo: &modelo::Contagem,
    t0: Instant,
) -> Result<String> {
    esperar(c, ".chat-textarea", Duration::from_secs(90)).await?;
    medidas.partida_ate_chat = Some(t0.elapsed());
    if existe(c, "[data-teste=assistente]").await {
        bail!("o assistente inicial abriu de novo com um bot já criado");
    }
    let antes = processos::esperar_novo(processos::GATEWAY, &[], Duration::from_secs(30)).await?;
    perguntar(c, "Por favor demore 12 e responda").await?;
    // Só derruba o gateway quando o pedido lento já chegou ao provedor (antes: espera fixa de 4 s).
    modelo
        .esperar_resposta_lenta(Duration::from_secs(30))
        .await?;
    if !processos::matar(antes) {
        bail!("não deu para matar o gateway {antes}");
    }
    let t_queda = Instant::now();
    let depois =
        processos::esperar_novo(processos::GATEWAY, &[antes], Duration::from_secs(60)).await?;
    let subiu = t_queda.elapsed();
    esperar_texto(
        c,
        ".chat-messages",
        "Esperei 12 s.",
        Duration::from_secs(120),
    )
    .await?;
    Ok(format!(
        "gateway {antes} morto no meio da execução; o {depois} subiu em {:.1} s e a execução terminou",
        subiu.as_secs_f64()
    ))
}

async fn notificacoes(c: &Client, app: &Path, pastas: &Pastas) -> Result<String> {
    esperar(c, ".chat-textarea", Duration::from_secs(90)).await?;
    perguntar(c, "Falhe agora, por favor").await?;
    let bot = pastas.bot()?;
    let falhou = format!("notificação mostrada: {bot} falhou");
    esperar_log(pastas, &falhou, Duration::from_secs(120)).await?;

    // Concluída: só com a janela fora de foco e 20 s ou mais.
    perguntar(c, "Agora demore 22 e responda").await?;
    let app_pid = pid_do_app(app).context("o processo do app sumiu")?;
    if janela::SUPORTADO {
        janela::fechar(app_pid)?;
    }
    let terminou = format!("notificação mostrada: {bot} terminou");
    esperar_log(pastas, &terminou, Duration::from_secs(90)).await?;
    invocar(c, "sair").await?;
    processos::esperar_sumir(processos::GATEWAY, Duration::from_secs(30)).await?;
    Ok("falha e conclusão com a janela escondida viraram notificação (log do app)".into())
}

/// Abre Preferências e confere onde a tela diz que os dados estão.
async fn conferir_pasta_na_tela(c: &Client, pasta: &Path) -> Result<()> {
    esperar(c, ".chat-textarea", Duration::from_secs(90)).await?;
    esperar(c, "body", Duration::from_secs(5))
        .await?
        .send_keys("\u{E009},\u{E000}")
        .await?;
    esperar_texto(
        c,
        "[data-teste=pasta-dados]",
        &texto(pasta),
        Duration::from_secs(30),
    )
    .await?;
    Ok(())
}

/// Pede `mover_dados` (o mesmo comando do botão "Mover e reabrir"; o diálogo nativo de pasta
/// não é alcançável pelo WebDriver) e espera o app reabrir sozinho com a pasta nova: o log
/// dela anota a pasta antiga apagada e o gateway volta.
async fn mover_e_esperar(c: &Client, app: &Path, de: &Path, para: &Path) -> Result<Duration> {
    let antes = pid_do_app(app).context("o app não está rodando")?;
    let gw = processos::com_nome(processos::GATEWAY);
    let t0 = Instant::now();
    js(
        c,
        &format!(
            "window.__TAURI__.core.invoke('mover_dados', {{ destino: {} }}).catch(() => {{}}); return true;",
            serde_json::to_string(&texto(para))?
        ),
    )
    .await?;
    let fim = Instant::now() + Duration::from_secs(120);
    while processos::vivo(antes) {
        if Instant::now() > fim {
            bail!("o app não reabriu depois de mover os dados");
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    let apagada = format!("pasta de dados antiga apagada: {}", texto(de));
    while !Pastas::log_em(para).contains(&apagada) {
        if Instant::now() > fim {
            bail!(
                "o log em {} não mostrou \"{apagada}\"; fim do log: {}",
                texto(para),
                Pastas::log_em(para)
                    .lines()
                    .rev()
                    .take(15)
                    .collect::<Vec<_>>()
                    .join(" / ")
            );
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    processos::esperar_novo(processos::GATEWAY, &gw, Duration::from_secs(60)).await?;
    Ok(t0.elapsed())
}

/// 19.C2, ida: os dados vão para outra pasta e a base fica só com o endereço.
async fn mover_ida(c: &Client, app: &Path, pastas: &Pastas, novo: &Path) -> Result<String> {
    conferir_pasta_na_tela(c, &pastas.dados).await?;
    let t = mover_e_esperar(c, app, &pastas.dados, novo).await?;
    let sobrou: Vec<String> = std::fs::read_dir(&pastas.dados)?
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    if sobrou != ["pasta-de-dados.txt"] {
        bail!("a pasta antiga ficou com {sobrou:?}");
    }
    if !novo.join("desktop.json").is_file() {
        bail!("a pasta nova não tem o desktop.json");
    }
    Ok(format!(
        "dados copiados, conferidos e abertos de {} em {:.1} s; a pasta antiga ficou só com o endereço",
        texto(novo),
        t.as_secs_f64()
    ))
}

/// 19.C2, volta: o app reaberto mostra a pasta nova, e os dados voltam para a padrão.
async fn mover_volta(c: &Client, app: &Path, pastas: &Pastas, novo: &Path) -> Result<String> {
    conferir_pasta_na_tela(c, novo).await?;
    esperar(
        c,
        "[data-teste=escolher-pasta-dados]",
        Duration::from_secs(5),
    )
    .await?;
    mover_e_esperar(c, app, novo, &pastas.dados).await?;
    if novo.exists() {
        bail!("a pasta de fora não foi apagada");
    }
    if pastas.dados.join("pasta-de-dados.txt").exists() {
        bail!("o endereço continuou na pasta padrão");
    }
    Ok("a tela mostrou a pasta nova; a volta apagou a de fora e tirou o endereço".into())
}

async fn esperar_log(pastas: &Pastas, linha: &str, tempo: Duration) -> Result<()> {
    let fim = Instant::now() + tempo;
    while Instant::now() < fim {
        if pastas.log_do_app().contains(linha) {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    bail!("o log do app não mostrou \"{linha}\" em {tempo:?}")
}

/// Serve a pasta da versão nova (instalador e `.sig`) e o `latest.json` que aponta para ela.
async fn servir_atualizacao(pasta: &Path, versao: &str) -> Result<String> {
    use axum::routing::get;
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", l.local_addr()?);
    let mut arquivos = std::fs::read_dir(pasta)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect::<Vec<_>>();
    arquivos.sort();
    let pacote = arquivos
        .iter()
        .find(|p| {
            let n = p.to_string_lossy();
            n.ends_with("-setup.exe") || n.ends_with(".AppImage")
        })
        .context("a pasta da atualização não tem o instalador NSIS nem o AppImage")?
        .clone();
    let assinatura = std::fs::read_to_string(format!("{}.sig", pacote.display()))
        .context("falta o .sig do pacote da versão nova")?;
    let nome = pacote
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    // A chave do atualizador: `windows-x86_64`, `windows-aarch64` (19.E8), `linux-x86_64`.
    let plataforma = format!(
        "{}-{}",
        if cfg!(windows) { "windows" } else { "linux" },
        std::env::consts::ARCH
    );
    let latest = serde_json::json!({
        "version": versao,
        "notes": "Versão do teste de atualização",
        "pub_date": "2026-11-30T00:00:00Z",
        "platforms": { plataforma: { "signature": assinatura.trim(), "url": format!("{base}/{nome}") } },
    });
    let bytes = std::fs::read(&pacote)?;
    let app = axum::Router::new()
        .route(
            "/latest.json",
            get(move || {
                let l = latest.clone();
                async move { axum::Json(l) }
            }),
        )
        .route(
            &format!("/{nome}"),
            get(move || {
                let b = bytes.clone();
                async move { b }
            }),
        );
    tokio::spawn(async move {
        let _ = axum::serve(l, app).await;
    });
    Ok(format!("{base}/latest.json"))
}

async fn atualizacao(
    c: &Client,
    app: &Path,
    pastas: &Pastas,
    ambiente: &[(String, String)],
    versao: &str,
) -> Result<String> {
    esperar(c, ".chat-textarea", Duration::from_secs(90)).await?;
    // Preferências → Atualizações.
    esperar(c, "body", Duration::from_secs(5))
        .await?
        .send_keys("\u{E009},\u{E000}")
        .await?;
    botao(c, "Procurar agora", Duration::from_secs(30))
        .await?
        .click()
        .await?;
    let velho = pid_do_app(app);
    botao(c, "Reiniciar agora", Duration::from_secs(180))
        .await?
        .click()
        .await?;
    // O app fecha, o instalador roda e a versão nova abre sozinha; a sessão do WebDriver
    // fica com o app velho, que morreu.
    //
    // No Windows o instalador reabre o app como o usuário do Explorer, com o ambiente dele e
    // não com o do teste: a versão nova abre sem as variáveis que apontam para a pasta de
    // dados do teste. Quando o instalador termina e a versão nova está aberta, o teste fecha
    // essa e abre o app instalado com o ambiente do teste, uma vez só.
    let arquivo = pastas.dados.join("versao-do-gateway");
    let fim = Instant::now() + Duration::from_secs(240);
    let mut reaberto = false;
    loop {
        let anotada = std::fs::read_to_string(&arquivo).unwrap_or_default();
        if anotada.trim() == versao {
            break;
        }
        if cfg!(windows) && !reaberto && processos::pids_com("installer").is_empty() {
            if let Some(novo) = pid_do_app(app).filter(|p| Some(*p) != velho) {
                eprintln!(
                    "[aviso] a versão nova abriu fora do ambiente do teste (pid {novo}); reabrindo com a pasta de dados do teste"
                );
                processos::matar(novo);
                processos::esperar_sumir(processos::GATEWAY, Duration::from_secs(30)).await?;
                // Com o processo velho ainda de pé, a instância única passaria a vez para ele.
                let ate = Instant::now() + Duration::from_secs(30);
                while pid_do_app(app).is_some() && Instant::now() < ate {
                    tokio::time::sleep(Duration::from_millis(300)).await;
                }
                std::process::Command::new(app)
                    .envs(ambiente.iter().map(|(k, v)| (k, v)))
                    .stdin(std::process::Stdio::null())
                    .spawn()
                    .with_context(|| format!("abrir {}", app.display()))?;
                reaberto = true;
            }
        }
        if Instant::now() >= fim {
            // O que está na tela dos processos do instalador e do app (uma caixa de diálogo
            // parada explica um instalador que não termina).
            let pids: Vec<u32> = ["installer", "zylos"]
                .iter()
                .flat_map(|n| processos::pids_com(n))
                .collect();
            bail!(
                "a versão {versao} não subiu em 4 min (anotada: {:?}); processos: {:?}; janelas: {:?}",
                anotada.trim(),
                processos::listar(&["zylos", "installer"]),
                janela::textos(&pids)
            );
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    // Os dados de antes continuam e a cópia dos bancos foi feita (19.E2).
    if pastas.bot().is_err() {
        bail!("o bot sumiu depois da atualização");
    }
    let copias: Vec<String> = std::fs::read_dir(pastas.dados.join("backups"))
        .map(|it| {
            it.filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    if !copias
        .iter()
        .any(|n| n.starts_with(&format!("antes-de-{versao}-")))
    {
        bail!("não houve cópia dos bancos antes da {versao}: {copias:?}");
    }
    // Sai da versão nova (aberta fora do WebDriver) matando o processo; o gateway vai junto.
    if let Some(pid) = pid_do_app(app) {
        processos::matar(pid);
    }
    processos::esperar_sumir(processos::GATEWAY, Duration::from_secs(30)).await?;
    Ok(format!(
        "\"Procurar agora\" achou a {versao} no latest.json local, \"Reiniciar agora\" instalou, a versão nova subiu com o bot e os bancos (cópia {}){}",
        copias
            .iter()
            .find(|n| n.starts_with(&format!("antes-de-{versao}-")))
            .cloned()
            .unwrap_or_default(),
        if reaberto {
            "; o instalador reabriu o app sozinho e o teste o reabriu com a pasta de dados do teste"
        } else {
            ""
        }
    ))
}

// ---------------------------------------------------------------- instalação

/// Pasta da instalação por usuário do NSIS do Tauri.
fn pasta_instalada() -> Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA").context("sem LOCALAPPDATA")?;
    Ok(PathBuf::from(base).join("Zylos"))
}

fn instalar(instalador: &Path, medidas: &mut Medidas) -> Result<PathBuf> {
    medidas.instalador_bytes = Some(std::fs::metadata(instalador)?.len());
    let s = std::process::Command::new(instalador).arg("/S").status()?;
    if !s.success() {
        bail!("o instalador saiu com {s}");
    }
    let exe = pasta_instalada()?.join("zylos-desktop.exe");
    let fim = Instant::now() + Duration::from_secs(60);
    while !exe.exists() {
        if Instant::now() >= fim {
            bail!("o instalador terminou e {} não existe", exe.display());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    if !pasta_instalada()?.join("zylos-gateway.exe").exists() {
        bail!("a instalação não tem o zylos-gateway.exe");
    }
    Ok(exe)
}

async fn desinstalar() -> Result<String> {
    let pasta = pasta_instalada()?;
    // A atualização pode deixar uma instância aberta pelo próprio instalador (fora do
    // ambiente do teste); com ela viva o executável fica preso e não sai. Quem desinstala
    // fecha o app antes, como o teste faz aqui.
    let mut sobrando = Vec::new();
    for nome in ["zylos-desktop", processos::GATEWAY] {
        for pid in processos::com_nome(nome) {
            sobrando.push(format!("{nome} {pid}"));
            processos::matar(pid);
        }
        let _ = processos::esperar_sumir(nome, Duration::from_secs(20)).await;
    }
    if !sobrando.is_empty() {
        eprintln!(
            "[aviso] antes de desinstalar, encerrados: {}",
            sobrando.join(", ")
        );
    }
    let s = std::process::Command::new(pasta.join("uninstall.exe"))
        .arg("/S")
        .status()?;
    if !s.success() {
        bail!("o desinstalador saiu com {s}");
    }
    // O desinstalador se copia para o temporário (Un_A.exe ou Au_.exe) e termina depois.
    // No Windows ARM64 ele roda emulado (o NSIS é x86) e leva de 70 s a mais de 90 s, então
    // o prazo é longo e, enquanto essa cópia estiver viva, o teste continua esperando.
    let exe = pasta.join("zylos-desktop.exe");
    let inicio = Instant::now();
    let fim = inicio + Duration::from_secs(300);
    while exe.exists() {
        if Instant::now() >= fim {
            let desinstaladores = processos::listar(&["un_a", "au_"]);
            let vivos: Vec<String> = ["zylos-desktop", processos::GATEWAY]
                .iter()
                .flat_map(|n| {
                    processos::com_nome(n)
                        .into_iter()
                        .map(move |p| format!("{n} {p}"))
                })
                .collect();
            bail!(
                "{} continua lá {} s depois de desinstalar (processos do Zylos vivos: {}; desinstalador: {})",
                exe.display(),
                inicio.elapsed().as_secs(),
                if vivos.is_empty() {
                    "nenhum".to_string()
                } else {
                    vivos.join(", ")
                },
                if desinstaladores.is_empty() {
                    "terminou".to_string()
                } else {
                    desinstaladores.join(", ")
                }
            );
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    Ok(format!(
        "desinstalado em modo silencioso; o executável saiu em {} s",
        inicio.elapsed().as_secs()
    ))
}

// ---------------------------------------------------------------- controle do computador

/// Título da barra que o desktop mostra enquanto o agente controla o computador.
const TITULO_BARRA: &str = "Zylos: o agente está controlando o computador";

/// Liga o controle do computador no `desktop.json`, liberando o Bloco de Notas para o bot.
fn ligar_controle(dados: &Path, bot: &str) -> Result<()> {
    let arq = dados.join("desktop.json");
    let mut cfg: serde_json::Value = match std::fs::read_to_string(&arq) {
        Ok(t) => serde_json::from_str(&t)?,
        Err(_) => serde_json::json!({}),
    };
    cfg["controle_computador"] = serde_json::json!({
        "ligado": true,
        "apps_por_bot": { bot: ["notepad"] },
        // De fábrica as imagens não ficam (334); o cenário escolhe guardar para conferi-las.
        "guardar_imagens_dias": 7,
        "imagens_escolhidas": true,
    });
    std::fs::write(&arq, serde_json::to_string_pretty(&cfg)?)?;
    Ok(())
}

/// Dá ao bot as ferramentas `computador.*`, sem cartão de aprovação (quem aprova aqui é o
/// teste), mantendo o resto do `bot.toml`.
fn liberar_computador(arquivo: &Path) -> Result<()> {
    let txt = std::fs::read_to_string(arquivo)
        .with_context(|| format!("o bot criado não tem {}", arquivo.display()))?;
    let mut doc: toml_edit::DocumentMut = txt.parse()?;
    for (secao, chave) in [("ferramentas", "permitidas"), ("aprovacao", "nunca")] {
        let sec = doc
            .entry(secao)
            .or_insert(toml_edit::table())
            .as_table_mut()
            .with_context(|| format!("[{secao}] não é tabela"))?;
        let lista = sec
            .entry(chave)
            .or_insert(toml_edit::value(toml_edit::Array::new()))
            .as_array_mut()
            .with_context(|| format!("[{secao}] {chave} não é lista"))?;
        if !lista.iter().any(|v| v.as_str() == Some("computador.*")) {
            lista.push("computador.*");
        }
    }
    std::fs::write(arquivo, doc.to_string())?;
    Ok(())
}

/// Faz o que `zylos-cli politicas aceitar --bot` faria depois de [`liberar_computador`]: a
/// permissão nova num `bot.toml` já visto para a execução até a pessoa aceitar (F96.3), e
/// aqui quem aceita é o teste. Sem registro ou sem o bot nele, nada a fazer: na primeira vez
/// o gateway aceita sozinho.
fn aceitar_permissao_nova(dados: &Path, bot: &str) -> Result<()> {
    let registro = dados.join("presenca-politicas.json");
    let Ok(txt) = std::fs::read_to_string(&registro) else {
        return Ok(());
    };
    let mut mapa: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&txt)
        .with_context(|| format!("registro ilegível: {}", registro.display()))?;
    let fim = format!("/{bot}/bot.toml").to_lowercase();
    for (caminho, campos) in mapa.iter_mut() {
        if !caminho.replace('\\', "/").to_lowercase().ends_with(&fim) {
            continue;
        }
        let lista = campos
            .as_array_mut()
            .with_context(|| format!("campos de {caminho} não são lista"))?;
        let campo = serde_json::json!("aprovacao.nunca:computador.*");
        if !lista.contains(&campo) {
            lista.push(campo);
        }
    }
    std::fs::write(&registro, serde_json::to_string_pretty(&mapa)?)?;
    Ok(())
}

/// Os prints que o desktop guardou em `<dados>/computador/<execução>/` nesta corrida: print
/// sem o nonce dela (de outra corrida, copiado) não conta (CÓRTEX C20).
fn prints_do_controle(dados: &Path, nonce: &str) -> usize {
    let Ok(execucoes) = std::fs::read_dir(dados.join("computador")) else {
        return 0;
    };
    execucoes
        .filter_map(Result::ok)
        .filter_map(|e| std::fs::read_dir(e.path()).ok())
        .flatten()
        .filter_map(Result::ok)
        .filter(|f| f.path().extension().is_some_and(|x| x == "png"))
        .filter(|f| std::fs::read(f.path()).is_ok_and(|png| nonce_captura::da_corrida(&png, nonce)))
        .count()
}

/// Bloco de Notas aberto só durante o cenário.
struct BlocoDeNotas(std::process::Child);

impl BlocoDeNotas {
    fn abrir() -> Result<Self> {
        let filho = std::process::Command::new("notepad.exe")
            .spawn()
            .context("não deu para abrir o Bloco de Notas")?;
        Ok(Self(filho))
    }

    fn texto(&self) -> String {
        let mut pids = processos::com_nome("notepad");
        pids.push(self.0.id());
        janela::textos(&pids).join("\n")
    }
}

impl Drop for BlocoDeNotas {
    fn drop(&mut self) {
        let _ = self.0.kill();
        for pid in processos::com_nome("notepad") {
            processos::matar(pid);
        }
    }
}

/// No `windows-11-arm` o Bloco de Notas novo (da Store) abre um pedido de login da conta
/// Microsoft (`pickerhost`, janelas "Windows Security" e "Microsoft account"), e o Windows não
/// deixa nenhum outro app passar na frente dele. Não é coisa do Zylos. O workflow remove esse
/// Bloco de Notas no ARM64; se ainda assim o pedido aparecer, esta guarda o encerra a cada
/// 400 ms enquanto o cenário roda (para quando é solta).
struct GuardaDeAvisos {
    parar: std::sync::Arc<std::sync::atomic::AtomicBool>,
    fio: Option<std::thread::JoinHandle<()>>,
}

impl GuardaDeAvisos {
    const TITULOS: [&'static str; 3] = [
        "Windows Security",
        "Segurança do Windows",
        "Microsoft account",
    ];

    /// Uma passada: encerra o `pickerhost` e tira da frente as janelas dos títulos acima.
    /// Devolve quantos avisos achou.
    fn limpar() -> usize {
        let mut pids: Vec<u32> = processos::com_nome("pickerhost");
        for t in Self::TITULOS {
            pids.extend(janela::tirar_da_frente(t));
        }
        // A janela da frente pode ser invisível (o `IsWindowVisible` diz que não) e ainda
        // assim segurar o foco: no ARM64 ficou "Microsoft account" na frente depois de o
        // `pickerhost` morrer. Essa sai pelo HWND, e o dono morre se não for do sistema.
        let mut donos = Vec::new();
        if let Some((h, pid, titulo)) = janela::frente() {
            if Self::TITULOS.iter().any(|t| titulo.starts_with(t)) {
                janela::fechar_janela(h);
                donos.push(pid);
                pids.push(pid);
            } else if processos::nome(pid).as_deref() == Some("windowsterminal") {
                // O terminal do runner às vezes pula para a frente no meio do cenário. Ele pode
                // hospedar o próprio job, então só sai da frente, sem fechar.
                println!("(terminal do runner na frente; minimizando)");
                janela::minimizar(h);
            }
        }
        pids.sort_unstable();
        pids.dedup();
        for &pid in &pids {
            let nome = processos::nome(pid).unwrap_or_default();
            println!("(aviso do runner na frente: processo {pid} {nome})");
            let do_sistema = matches!(
                nome.as_str(),
                "explorer" | "csrss" | "dwm" | "winlogon" | "lsass" | "svchost" | ""
            );
            if nome == "pickerhost" || (donos.contains(&pid) && !do_sistema) {
                processos::matar(pid);
            }
        }
        pids.len()
    }

    /// Começa a guarda e espera os avisos pararem de voltar (3 s seguidos sem nenhum, no
    /// máximo 30 s) antes de devolver. Depois deixa o app na frente com um clique de verdade,
    /// como quem acabou de escrever no chat (o WebDriver escreve sem dar o foco do sistema):
    /// no ARM64, ao fechar os avisos, a busca do Windows ("Search") ficava com o foco.
    async fn comecar(app: Option<u32>) -> Self {
        let fim = Instant::now() + Duration::from_secs(30);
        let mut quieto = 0;
        while quieto < 3 && Instant::now() < fim {
            quieto = if Self::limpar() == 0 { quieto + 1 } else { 0 };
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        if let Some(pid) = app {
            for _ in 0..5 {
                match janela::frente() {
                    Some((_, dono, _)) if dono == pid => break,
                    Some((_, dono, titulo)) => {
                        let nome = processos::nome(dono).unwrap_or_default();
                        println!(
                            "(na frente antes de perguntar: {nome} \"{titulo}\"; clicando no app)"
                        );
                        // A busca e o Iniciar fecham com Esc; ainda não há execução para o
                        // Esc parar.
                        if titulo == "Search" || titulo == "Start" || titulo == "Pesquisar" {
                            let _ = janela::apertar_esc();
                            tokio::time::sleep(Duration::from_millis(300)).await;
                        }
                        janela::clicar_no_app(pid);
                    }
                    None => {
                        janela::clicar_no_app(pid);
                    }
                }
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
        let parar = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let p = parar.clone();
        let fio = std::thread::spawn(move || {
            while !p.load(std::sync::atomic::Ordering::Relaxed) {
                Self::limpar();
                std::thread::sleep(Duration::from_millis(400));
            }
        });
        Self {
            parar,
            fio: Some(fio),
        }
    }
}

impl Drop for GuardaDeAvisos {
    fn drop(&mut self) {
        self.parar.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(f) = self.fio.take() {
            let _ = f.join();
        }
    }
}

/// 19.G1–G3: o agente lista as janelas, foca o Bloco de Notas, digita e captura a tela, com
/// os prints guardados; depois, numa execução que não acaba, Esc mostra a barra sumindo e a
/// execução cancelada.
async fn controle_do_computador(c: &Client, pastas: &Pastas, app: &Path) -> Result<String> {
    esperar(c, ".chat-textarea", Duration::from_secs(90)).await?;
    let bloco = BlocoDeNotas::abrir()?;
    let guarda = GuardaDeAvisos::comecar(pid_do_app(app)).await;

    perguntar(c, "Escreva no bloco de notas").await?;
    esperar_texto(
        c,
        ".chat-messages",
        "Escrevi no Bloco de Notas.",
        Duration::from_secs(120),
    )
    .await?;
    let fim = Instant::now() + Duration::from_secs(10);
    while !bloco.texto().contains(modelo::TEXTO_NO_BLOCO) {
        if Instant::now() >= fim {
            bail!(
                "o Bloco de Notas não tem \"{}\": {}",
                modelo::TEXTO_NO_BLOCO,
                bloco.texto()
            );
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    let prints = prints_do_controle(&pastas.dados, &pastas.nonce);
    if prints == 0 {
        bail!(
            "nenhum print guardado em {}",
            pastas.dados.join("computador").display()
        );
    }

    // Esc para tudo.
    // A barra da primeira execução fica até 20 s depois da última ação; espera ela sumir
    // para que a barra vista a seguir seja a da execução lenta (e o Esc pare essa).
    let fim = Instant::now() + Duration::from_secs(45);
    while janela::com_titulo(TITULO_BARRA) {
        if Instant::now() >= fim {
            bail!("a barra \"{TITULO_BARRA}\" não sumiu sozinha depois da primeira execução");
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    perguntar(c, "Escreva devagar no bloco de notas").await?;
    let fim = Instant::now() + Duration::from_secs(60);
    while !janela::com_titulo(TITULO_BARRA) {
        if Instant::now() >= fim {
            bail!("a barra \"{TITULO_BARRA}\" não apareceu");
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    let t_esc = Instant::now();
    // O Esc que cai logo depois de uma tecla do próprio agente é ignorado; tenta de novo.
    let fim = Instant::now() + Duration::from_secs(20);
    while !pastas
        .log_do_app()
        .contains("controle do computador parado (Esc)")
    {
        if Instant::now() >= fim {
            bail!("Esc não parou o controle do computador");
        }
        janela::apertar_esc()?;
        tokio::time::sleep(Duration::from_millis(900)).await;
    }
    let parou = t_esc.elapsed();
    let fim = Instant::now() + Duration::from_secs(10);
    while janela::com_titulo(TITULO_BARRA) {
        if Instant::now() >= fim {
            bail!("a barra continuou na tela depois do Esc");
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    drop(guarda);
    drop(bloco);
    Ok(format!(
        "listar → focar → digitar → capturar escreveu \"{}\" no Bloco de Notas ({prints} prints guardados); Esc parou a execução em {:.1} s e a barra sumiu",
        modelo::TEXTO_NO_BLOCO,
        parou.as_secs_f64()
    ))
}

/// Espera o elemento e clica nele pela página (`element.click()`), o que vale mesmo com um
/// aviso flutuante por cima, onde o clique do WebDriver é recusado.
async fn clicar(c: &Client, css: &str, tempo: Duration) -> Result<()> {
    esperar(c, css, tempo).await?;
    js(
        c,
        &format!(
            "document.querySelector({}).click(); return true;",
            serde_json::to_string(css)?
        ),
    )
    .await?;
    Ok(())
}

/// Ponto da tela, em pixels de verdade, onde soltar o arquivo no chat.
///
/// A conversa aceita o arquivo em qualquer ponto da janela; o preferido é o centro do campo.
/// Mas uma notificação do Windows (a do 19.B4, por exemplo) pode estar por cima desse ponto
/// no canto de baixo da tela do runner, e aí quem recusa o arrasto é ela. Então confere com o
/// `WindowFromPoint` que o ponto é mesmo da janela do app e, se não for, tenta outros pontos
/// da conversa, mais para cima e para a esquerda.
async fn ponto_do_campo(c: &Client, janela: usize) -> Result<(i32, i32)> {
    let v = js(
        c,
        "const t = document.querySelector('.chat-textarea').getBoundingClientRect(); \
         const a = (document.querySelector('.chat2') || document.body).getBoundingClientRect(); \
         const p = [[t.left + t.width / 2, t.top + t.height / 2], \
                    [t.left + t.width * 0.2, t.top + t.height / 2], \
                    [a.left + a.width / 2, a.top + a.height * 0.25], \
                    [a.left + a.width * 0.2, a.top + a.height * 0.4], \
                    [a.left + a.width * 0.2, a.top + a.height * 0.15]]; \
         return { p, dpr: window.devicePixelRatio };",
    )
    .await?;
    let dpr = v["dpr"]
        .as_f64()
        .context("a página não deu o devicePixelRatio")?;
    let (ox, oy) = nativo::origem(janela).context("sem a posição da janela do app")?;
    let pontos: Vec<(i32, i32)> = v["p"]
        .as_array()
        .context("a página não deu a posição do campo")?
        .iter()
        .filter_map(|p| Some((p[0].as_f64()?, p[1].as_f64()?)))
        .map(|(x, y)| (ox + (x * dpr).round() as i32, oy + (y * dpr).round() as i32))
        .collect();
    let primeiro = *pontos
        .first()
        .context("a página não deu a posição do campo")?;
    if !janela::SUPORTADO {
        return Ok(primeiro);
    }
    for &(x, y) in &pontos {
        match janela::no_ponto(x, y) {
            Some((raiz, _, _)) if raiz == janela => return Ok((x, y)),
            Some((_, dono, titulo)) => {
                let nome = processos::nome(dono).unwrap_or_default();
                eprintln!("(em ({x}, {y}) está {nome} \"{titulo}\", não o app; outro ponto)");
            }
            None => eprintln!("(nenhuma janela em ({x}, {y}))"),
        }
    }
    Ok(primeiro)
}

/// Arrasta `caminho` para o campo do chat e solta (numa linha à parte: o OLE bloqueia).
/// A linha é solta (não `spawn_blocking`): um arrasto preso não segura o fim do E2E, e o
/// prazo daqui vira erro em vez de travar o job.
async fn soltar_no_campo(c: &Client, janela: usize, caminho: &Path) -> Result<bool> {
    let (x, y) = ponto_do_campo(c, janela).await?;
    eprintln!("(arrastando {} até ({x}, {y}))", caminho.display());
    let p = caminho.to_path_buf();
    let (tx, rx) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        let _ = tx.send(nativo::soltar(&p, x, y, Duration::from_millis(1500)));
    });
    let r = tokio::time::timeout(Duration::from_secs(60), rx)
        .await
        .map_err(|_| anyhow!("o arrasto de {} não terminou em 60 s", caminho.display()))?
        .map_err(|_| anyhow!("a linha do arrasto caiu"))?;
    eprintln!("(arrasto terminou: {r:?})");
    r
}

/// 19.B7 no Windows: arrasta um arquivo e depois uma pasta de verdade (o arrasto do OLE, o
/// mesmo do Explorer) e solta em cima do campo do chat. O arquivo vira anexo; a pasta, com 9
/// arquivos, pergunta se indexa e vira a coleção com os 8 que o índice lê.
async fn soltar_de_verdade(c: &Client, pastas: &Pastas, app: &Path) -> Result<String> {
    esperar(c, ".chat-textarea", Duration::from_secs(90)).await?;
    let base = pastas.raiz.join("soltar");
    let arquivo = base.join("relatório de vendas.csv");
    let manual = base.join("Manual do Produto");
    std::fs::create_dir_all(manual.join("imagens"))?;
    std::fs::create_dir_all(manual.join(".git"))?;
    std::fs::write(&arquivo, "mes,total\njan,10\nfev,12\n")?;
    for i in 1..=8 {
        std::fs::write(
            manual.join(format!("capitulo {i}.md")),
            format!("# Capítulo {i}\n\nComo usar a parte {i} do produto.\n"),
        )?;
    }
    std::fs::write(
        manual.join("imagens").join("tela.png"),
        [0x89, b'P', b'N', b'G', 0, 0],
    )?;
    std::fs::write(manual.join(".git").join("config"), "[core]\n")?;

    let pid = pid_do_app(app).context("o app não está rodando")?;
    let janela = janela::principal(pid).context("sem a janela do app")?;
    nativo::ciente_de_dpi();
    let guarda = GuardaDeAvisos::comecar(Some(pid)).await;

    let aceitou = soltar_no_campo(c, janela, &arquivo).await?;
    esperar_texto(
        c,
        "[data-teste=anexos]",
        "relatório de vendas.csv",
        Duration::from_secs(30),
    )
    .await
    .with_context(|| {
        format!(
            "o arquivo solto não virou anexo (o alvo {} o arrasto)",
            if aceitou { "aceitou" } else { "recusou" }
        )
    })?;

    soltar_no_campo(c, janela, &manual).await?;
    let pergunta = esperar_texto(
        c,
        "[data-teste=pergunta-pasta]",
        "Manual do Produto",
        Duration::from_secs(60),
    )
    .await?;
    if !pergunta.contains("9 arquivos (8 dá para indexar)") {
        bail!("a pergunta da pasta não contou certo: {pergunta}");
    }
    clicar(c, "[data-teste=indexar-pasta]", Duration::from_secs(5)).await?;
    esperar_texto(
        c,
        "[data-teste=anexos]",
        "coleção Manual do Produto (8 documentos)",
        Duration::from_secs(180),
    )
    .await?;
    drop(guarda);
    Ok("um CSV arrastado do disco virou anexo; a pasta com 9 arquivos (mais um .git) perguntou e virou a coleção com os 8 que o índice lê".into())
}

/// Prazo total de um cenário com entrada nativa: se algo do Windows prender, o cenário
/// falha com motivo e o resto do E2E segue.
async fn com_prazo(f: impl std::future::Future<Output = Result<String>>) -> Result<String> {
    tokio::time::timeout(Duration::from_secs(360), f)
        .await
        .map_err(|_| anyhow!("o cenário passou de 6 min"))?
}

/// Título do diálogo de pasta do 19.B8 (o mesmo do `escolher_pasta` do app).
const TITULO_DIALOGO_PASTA: &str = "Escolha a pasta de trabalho do bot";

/// 19.B8 no Windows: "Escolher…" abre o diálogo nativo, a pasta escolhida nele volta para a
/// tela, "Ligar" escreve o `[espaco]` no `bot.toml` e "Desligar" tira.
async fn pasta_pelo_dialogo(c: &Client, pastas: &Pastas, app: &Path) -> Result<String> {
    esperar(c, ".chat-textarea", Duration::from_secs(90)).await?;
    let projeto = pastas.raiz.join("projeto do bot");
    std::fs::create_dir_all(&projeto)?;
    std::fs::write(projeto.join("LEIAME.md"), "# Projeto\n")?;
    let bot = pastas.bot()?;
    let toml = pastas.bots.join(&bot).join("bot.toml");

    esperar(c, "body", Duration::from_secs(5))
        .await?
        .send_keys("\u{E009},\u{E000}")
        .await?;
    // Clique pela página: um aviso (toast) do cenário anterior pode estar por cima do botão.
    clicar(c, "[data-teste=escolher-pasta]", Duration::from_secs(30)).await?;
    let pid = pid_do_app(app).context("o app não está rodando")?;
    let p = projeto.clone();
    tokio::task::spawn_blocking(move || {
        nativo::escolher_no_dialogo(pid, TITULO_DIALOGO_PASTA, &p, Duration::from_secs(30))
    })
    .await??;

    let esperado = std::fs::canonicalize(&projeto)?;
    let fim = Instant::now() + Duration::from_secs(15);
    let escolhido = loop {
        let v = js(
            c,
            "return document.querySelector('[data-teste=caminho-pasta]').value;",
        )
        .await?;
        let v = v.as_str().unwrap_or_default().to_string();
        if !v.is_empty() && std::fs::canonicalize(&v).ok().as_ref() == Some(&esperado) {
            break v;
        }
        if Instant::now() >= fim {
            bail!(
                "o campo da pasta ficou com {v:?}; esperava {}",
                projeto.display()
            );
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    };

    clicar(c, "[data-teste=ligar-pasta]", Duration::from_secs(5)).await?;
    esperar_texto(
        c,
        "[data-teste=pastas]",
        "projeto do bot",
        Duration::from_secs(90),
    )
    .await?;
    let conteudo = std::fs::read_to_string(&toml)?;
    if !conteudo.contains("[espaco]") {
        bail!("o bot.toml de {bot} ficou sem [espaco]: {conteudo}");
    }
    clicar(c, "[data-teste=pastas] button", Duration::from_secs(5)).await?;
    let fim = Instant::now() + Duration::from_secs(90);
    while std::fs::read_to_string(&toml)?.contains("[espaco]") {
        if Instant::now() >= fim {
            bail!("\"Desligar\" não tirou o [espaco] do bot.toml de {bot}");
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    Ok(format!(
        "o diálogo nativo escolheu {escolhido}; \"Ligar\" escreveu o [espaco] no bot.toml de {bot} e \"Desligar\" tirou"
    ))
}

/// Onde a porta do celular escuta no E2E.
const PORTA_CELULAR: &str = "127.0.0.1:39181";

/// 29.B6: liga "Permitir acesso do celular", gera o QR, um cliente de teste pareia pela porta
/// do celular com a impressão fixada, o PC confirma pelo número e o aparelho fica ligado.
async fn celular_pareia(c: &Client, pastas: &Pastas) -> Result<String> {
    esperar(c, ".chat-textarea", Duration::from_secs(90)).await?;
    esperar(c, "body", Duration::from_secs(5))
        .await?
        .send_keys("\u{E009},\u{E000}")
        .await?;
    clicar(c, "[data-teste=chave-celular]", Duration::from_secs(30)).await?;
    // A chave reinicia o gateway com a porta; o Parear habilita quando ela ligou.
    let fim = Instant::now() + Duration::from_secs(120);
    loop {
        let v = js(
            c,
            "const b = document.querySelector('[data-teste=parear]'); return !!b && !b.disabled;",
        )
        .await?;
        if v.as_bool() == Some(true) {
            break;
        }
        if Instant::now() >= fim {
            bail!("o botão Parear não habilitou depois de ligar a chave do celular");
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    clicar(c, "[data-teste=parear]", Duration::from_secs(5)).await?;
    esperar(c, ".qr-svg svg", Duration::from_secs(15)).await?;
    let codigo = esperar(c, ".qr-code", Duration::from_secs(5))
        .await?
        .text()
        .await?;

    let der = std::fs::read(pastas.raiz.join("celular").join("certificado.der"))
        .context("o gateway não gravou o certificado do celular")?;
    let impressao = celular::impressao(&der);
    let addr: std::net::SocketAddr = PORTA_CELULAR.parse()?;
    let (st, v) = celular::pedir(
        addr,
        &impressao,
        "POST",
        "/api/v1/celular/parear",
        None,
        Some(&serde_json::json!({"codigo": codigo, "nome": "Celular de teste", "plataforma": "android"})),
    )
    .await?;
    if st != 201 {
        bail!("parear deu {st}: {v}");
    }
    let token = v["token"].as_str().context("sem token")?.to_string();
    let conferencia = v["conferencia"].as_str().context("sem número")?.to_string();
    let (st, _) = celular::pedir(
        addr,
        &impressao,
        "GET",
        "/api/v1/execucoes",
        Some(&token),
        None,
    )
    .await?;
    if st != 401 {
        bail!("pendente acessou /execucoes ({st})");
    }

    esperar_texto(
        c,
        "[data-teste=aparelho-pendente]",
        &conferencia,
        Duration::from_secs(30),
    )
    .await?;
    clicar(c, "[data-teste=confirmar]", Duration::from_secs(5)).await?;
    esperar_texto(
        c,
        ".device-list",
        "Celular de teste",
        Duration::from_secs(30),
    )
    .await?;
    esperar_texto(c, ".device-list", "Ligado", Duration::from_secs(30)).await?;
    let (st, v) = celular::pedir(
        addr,
        &impressao,
        "GET",
        "/api/v1/celular/eu",
        Some(&token),
        None,
    )
    .await?;
    if st != 200 || v["estado"] != "ativo" {
        bail!("depois de confirmar, /celular/eu deu {st}: {v}");
    }
    let outra = "0".repeat(64);
    if celular::pedir(
        addr,
        &outra,
        "GET",
        "/api/v1/celular/eu",
        Some(&token),
        None,
    )
    .await
    .is_ok()
    {
        bail!("o cliente aceitou um certificado com outra impressão");
    }
    Ok(format!(
        "chave ligada, QR na tela, o cliente fixado em {}… pareou, o PC confirmou o número {conferencia} e o aparelho ficou ligado",
        &impressao[..12]
    ))
}

// ---------------------------------------------------------------- execução

/// Print e HTML da página quando um cenário falha (o CI guarda a pasta).
async fn evidencia(c: &Client, pasta: &Path) {
    let n = std::fs::read_dir(pasta).map(|i| i.count()).unwrap_or(0);
    if let Ok(png) = c.screenshot().await {
        let _ = std::fs::write(pasta.join(format!("falha-{n}.png")), png);
    }
    if let Ok(html) = c.source().await {
        let _ = std::fs::write(pasta.join(format!("falha-{n}.html")), html);
    }
}

async fn com_sessao<F, Fut>(
    evidencias: &Path,
    nativo: Option<&Path>,
    ambiente: &[(String, String)],
    app: &Path,
    f: F,
) -> Result<String>
where
    F: FnOnce(Client, Instant) -> Fut,
    Fut: std::future::Future<Output = (Client, Result<String>)>,
{
    // Uma instância sobrando faria a nova só passar a vez para ela (instância única) e sair
    // antes de a WebView abrir.
    if let Some(pid) = pid_do_app(app) {
        eprintln!("[aviso] {} sobrando (pid {pid}); encerrando", texto(app));
        processos::matar(pid);
    }
    // A partida conta do momento em que o app é aberto: no Windows o E2E abre o app antes
    // do driver; pelo `tauri-driver`, o app só abre com a sessão.
    let mut t0 = Instant::now();
    let d = match nativo {
        Some(n) if cfg!(windows) => match driver::Driver::anexar(n, ambiente, app) {
            // No runner a WebView2 às vezes não fica pronta na primeira partida (a janela nem
            // chega a ser montada). Uma segunda tentativa, avisada no log, separa isso de um
            // app que nunca abre.
            Err(e) if format!("{e:#}").contains("não abriu a porta de depuração") => {
                eprintln!("[aviso] a WebView2 não abriu na 1ª tentativa ({e:#}); abrindo de novo");
                eprintln!("{}", diagnostico(ambiente));
                t0 = Instant::now();
                driver::Driver::anexar(n, ambiente, app)
            }
            r => r,
        },
        _ => driver::Driver::subir(nativo, ambiente).inspect(|_| t0 = Instant::now()),
    };
    let d = match d {
        Ok(d) => d,
        Err(e) => {
            let diag = diagnostico(ambiente);
            eprintln!("{diag}");
            if let Some(pid) = pid_do_app(app) {
                processos::matar(pid);
            }
            return Err(e.context(diag));
        }
    };
    let c = match d.sessao(app).await {
        Ok(c) => c,
        Err(e) => {
            let d = diagnostico(ambiente);
            eprintln!("{d}");
            if let Some(pid) = pid_do_app(app) {
                processos::matar(pid);
            }
            return Err(e.context(d));
        }
    };
    let (c, r) = f(c, t0).await;
    if r.is_err() {
        evidencia(&c, evidencias).await;
    }
    driver::largar(c).await;
    // O que sobrar desta sessão não pode atrapalhar a próxima.
    if let Some(pid) = pid_do_app(app) {
        processos::matar(pid);
    }
    let _ = processos::esperar_sumir(processos::GATEWAY, Duration::from_secs(20)).await;
    r
}

/// O que ajuda a entender uma sessão que não abriu: processos vivos e o fim do log do app.
fn diagnostico(ambiente: &[(String, String)]) -> String {
    let procs = processos::listar(&["zylos", "msedgewebview2", "msedgedriver", "tauri-driver"]);
    let mut s = format!("processos: {}", procs.join(", "));
    let dados = ambiente
        .iter()
        .find(|(k, _)| k == "ZYLOS_DESKTOP_DADOS")
        .map(|(_, v)| PathBuf::from(v));
    if let Some(d) = dados {
        let log = Pastas::log_em(&d);
        let linhas: Vec<&str> = log.lines().collect();
        let fim = &linhas[linhas.len().saturating_sub(40)..];
        s += &format!(
            "\nfim do log do app ({} linhas):\n{}",
            linhas.len(),
            fim.join("\n")
        );
    }
    s
}

fn mb(b: u64) -> String {
    format!("{:.1} MB", b as f64 / 1_048_576.0)
}

fn relatorio(cenarios: &[Cenario], m: &Medidas) -> String {
    let mut s =
        String::from("# E2E do app desktop\n\n| Cenário | Resultado | Detalhe |\n|---|---|---|\n");
    for c in cenarios {
        s += &format!(
            "| {} | {} | {} |\n",
            c.nome,
            if c.ok { "✅" } else { "❌" },
            c.detalhe.replace('|', "\\|").replace('\n', " ")
        );
    }
    s += "\n## Medidas (19.F5)\n\n| Medida | Valor | Meta |\n|---|---|---|\n";
    if let Some(b) = m.instalador_bytes {
        s += &format!("| Instalador NSIS | {} | < 40 MB |\n", mb(b));
    }
    if let Some(t) = m.partida_ate_assistente {
        s += &format!(
            "| Primeira partida até o assistente inicial | {:.1} s | — |\n",
            t.as_secs_f64()
        );
    }
    if let Some(t) = m.partida_ate_chat {
        s += &format!(
            "| Partida até o chat utilizável | {:.1} s | < 3 s |\n",
            t.as_secs_f64()
        );
    }
    if let Some(a) = &m.memoria_parada {
        // No Windows a meta vale para a memória privada (a soma do working set conta mais de
        // uma vez as páginas divididas pelos processos da WebView2); no Linux, para a residente.
        match a.privada {
            Some(p) => {
                s += &format!(
                    "| Memória privada com a janela aberta e parada (app + WebView + gateway) | {} | < 250 MB |\n",
                    mb(p)
                );
                s += &format!(
                    "| Working set somado (conta páginas divididas mais de uma vez) | {} | — |\n",
                    mb(a.residente)
                );
            }
            None => {
                s += &format!(
                    "| Memória com a janela aberta e parada (app + WebView + gateway) | {} | < 250 MB |\n",
                    mb(a.residente)
                );
            }
        }
        s += "\nProcessos somados: ";
        s += &a
            .partes
            .iter()
            .map(|(n, r, p)| match p {
                Some(p) => format!("{n} {} (privada {})", mb(*r), mb(*p)),
                None => format!("{n} {}", mb(*r)),
            })
            .collect::<Vec<_>>()
            .join(", ");
        s += "\n";
    }
    s
}

#[tokio::main]
async fn main() -> Result<()> {
    let o = ler_opcoes()?;
    let raiz = match &o.pasta {
        Some(p) => p.clone(),
        None => std::env::temp_dir().join(format!("zylos-desktop-e2e-{}", std::process::id())),
    };
    let pastas = Pastas::em(raiz)?;
    let nativo = driver::driver_nativo(o.nativo.clone());
    let ev = pastas.raiz.join("evidencias");
    std::fs::create_dir_all(&ev)?;
    let mut medidas = Medidas::default();
    let mut cenarios = Vec::new();
    let mut anotar = |nome: &'static str, r: Result<String>| {
        let ok = r.is_ok();
        let detalhe = match r {
            Ok(d) => d,
            Err(e) => format!("{e:#}"),
        };
        eprintln!("[{}] {nome}: {detalhe}", if ok { "ok" } else { "FALHOU" });
        cenarios.push(Cenario { nome, ok, detalhe });
        ok
    };

    let modelo_falso = modelo::subir(modelo::PORTA).await?;

    let app = match (&o.instalador, &o.app) {
        (Some(i), _) => {
            let r = instalar(i, &mut medidas);
            let exe = r.as_ref().ok().cloned();
            anotar(
                "instalar (19.F2)",
                r.map(|e| format!("NSIS /S instalou {}", e.display())),
            );
            exe
        }
        (None, Some(a)) => Some(a.clone()),
        (None, None) => bail!("passe --app ou --instalador"),
    };

    if let Some(app) = app {
        let amb = pastas.ambiente(&[]);
        let (a, p, m) = (&app, &pastas, &mut medidas);
        let r = com_sessao(
            &ev,
            nativo.as_deref(),
            &amb,
            &app,
            move |c, t0| async move {
                let r = primeira_vez(&c, a, p, m, t0).await;
                (c, r)
            },
        )
        .await;
        let seguir = anotar("primeira vez (19.F2)", r);

        if seguir {
            let m = &mut medidas;
            let mf = modelo_falso.clone();
            let r = com_sessao(
                &ev,
                nativo.as_deref(),
                &amb,
                &app,
                move |c, t0| async move {
                    let r = queda(&c, m, &mf, t0).await;
                    (c, r)
                },
            )
            .await;
            anotar("queda do gateway (19.F4)", r);

            let (a, p) = (&app, &pastas);
            let r = com_sessao(&ev, nativo.as_deref(), &amb, &app, move |c, _| async move {
                let r = notificacoes(&c, a, p).await;
                (c, r)
            })
            .await;
            anotar("notificações de falha e conclusão (19.B4)", r);

            let novo = pastas.raiz.join("outro disco").join("Zylos");
            let (a, p, n) = (&app, &pastas, &novo);
            let r = com_sessao(&ev, nativo.as_deref(), &amb, &app, move |c, _| async move {
                let r = mover_ida(&c, a, p, n).await;
                (c, r)
            })
            .await;
            if anotar("mover dados, ida (19.C2)", r) {
                let r = com_sessao(&ev, nativo.as_deref(), &amb, &app, move |c, _| async move {
                    let r = mover_volta(&c, a, p, n).await;
                    (c, r)
                })
                .await;
                anotar("mover dados, volta (19.C2)", r);
            }

            if janela::SUPORTADO {
                let (a, p) = (&app, &pastas);
                let r = com_sessao(&ev, nativo.as_deref(), &amb, &app, move |c, _| async move {
                    let r = com_prazo(soltar_de_verdade(&c, p, a)).await;
                    (c, r)
                })
                .await;
                anotar("arrastar arquivo e pasta do disco (19.B7)", r);

                let r = com_sessao(&ev, nativo.as_deref(), &amb, &app, move |c, _| async move {
                    let r = com_prazo(pasta_pelo_dialogo(&c, p, a)).await;
                    (c, r)
                })
                .await;
                anotar("pasta de trabalho pelo diálogo nativo (19.B8)", r);

                let p = &pastas;
                let r = com_sessao(&ev, nativo.as_deref(), &amb, &app, move |c, _| async move {
                    let r = com_prazo(celular_pareia(&c, p)).await;
                    (c, r)
                })
                .await;
                anotar("celular: chave, QR, pareia e confirma (29.B6)", r);

                let r = pastas.bot().and_then(|bot| {
                    ligar_controle(&pastas.dados, &bot)?;
                    liberar_computador(&pastas.bots.join(&bot).join("bot.toml"))?;
                    aceitar_permissao_nova(&pastas.dados, &bot)
                });
                let r = match r {
                    Ok(()) => {
                        let (a, p) = (&app, &pastas);
                        com_sessao(&ev, nativo.as_deref(), &amb, &app, move |c, _| async move {
                            let r = controle_do_computador(&c, p, a).await;
                            (c, r)
                        })
                        .await
                    }
                    Err(e) => Err(e),
                };
                anotar("controle do computador (19.G1–G3)", r);
            }

            if let Some(pasta) = &o.atualizacao {
                let versao = o
                    .versao_nova
                    .clone()
                    .context("--atualizacao precisa de --versao-nova")?;
                let r = async {
                    let url = servir_atualizacao(pasta, &versao).await?;
                    let amb = pastas.ambiente(&[("ZYLOS_ATUALIZACAO_URL", url)]);
                    let (a, p, v, e) = (&app, &pastas, &versao, &amb);
                    com_sessao(&ev, nativo.as_deref(), &amb, &app, move |c, _| async move {
                        let r = atualizacao(&c, a, p, e, v).await;
                        (c, r)
                    })
                    .await
                }
                .await;
                anotar("atualização (19.F3)", r);
            }
        }

        if o.instalador.is_some() {
            anotar("desinstalar (19.F2)", desinstalar().await);
        }
    }

    let texto = relatorio(&cenarios, &medidas);
    println!("{texto}");
    if let Some(r) = &o.relatorio {
        std::fs::write(r, &texto)?;
    }
    if cenarios.iter().any(|c| !c.ok) {
        bail!("algum cenário falhou");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn print_de_outra_corrida_nao_conta() {
        let d = tempfile::tempdir().unwrap();
        let pasta = d.path().join("computador").join("exec-1");
        std::fs::create_dir_all(&pasta).unwrap();
        let mut png = vec![137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13];
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&[0; 13 + 4]);
        png.extend_from_slice(&[0, 0, 0, 0]);
        png.extend_from_slice(b"IEND");
        png.extend_from_slice(&[0; 4]);
        let desta = nonce_captura::inserir(&png, "corrida-a").unwrap();
        let de_outra = nonce_captura::inserir(&png, "corrida-b").unwrap();
        std::fs::write(pasta.join("001-a.png"), &desta).unwrap();
        std::fs::write(pasta.join("002-b.png"), &de_outra).unwrap();
        std::fs::write(pasta.join("003-sem.png"), &png).unwrap();
        assert_eq!(prints_do_controle(d.path(), "corrida-a"), 1);
    }

    #[test]
    fn aprovacao_entra_no_bot_sem_mexer_no_resto() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("bot.toml");
        std::fs::write(
            &f,
            "# meu bot\nprovedor = \"lmstudio\"\n\n[aprovacao]\nnunca = [\"arquivos.*\"]\n",
        )
        .unwrap();
        exigir_aprovacao(&f).unwrap();
        let t = std::fs::read_to_string(&f).unwrap();
        assert!(t.starts_with("# meu bot\nprovedor = \"lmstudio\""));
        assert!(t.contains("nunca = [\"arquivos.*\"]"));
        assert!(t.contains("sempre = [\"matematica.*\"]"));
    }

    #[test]
    fn permissao_nova_do_computador_fica_aceita_so_no_bot_certo() {
        let d = tempfile::tempdir().unwrap();
        let reg = d.path().join("presenca-politicas.json");
        std::fs::write(
            &reg,
            r#"{"D:\\x/bots\\analista\\bot.toml": ["aprovacao", "permissoes.vistas"],
                "D:\\x/bots\\outro\\bot.toml": ["permissoes.vistas"]}"#,
        )
        .unwrap();
        aceitar_permissao_nova(d.path(), "analista").unwrap();
        aceitar_permissao_nova(d.path(), "analista").unwrap();
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&reg).unwrap()).unwrap();
        assert_eq!(
            v["D:\\x/bots\\analista\\bot.toml"],
            serde_json::json!([
                "aprovacao",
                "permissoes.vistas",
                "aprovacao.nunca:computador.*"
            ])
        );
        assert_eq!(
            v["D:\\x/bots\\outro\\bot.toml"],
            serde_json::json!(["permissoes.vistas"])
        );
        // Sem registro, nada a fazer.
        aceitar_permissao_nova(&d.path().join("nada"), "analista").unwrap();
    }

    #[test]
    fn relatorio_tem_os_cenarios_e_as_metas() {
        let m = Medidas {
            instalador_bytes: Some(30 * 1_048_576),
            partida_ate_chat: Some(Duration::from_millis(2500)),
            ..Medidas::default()
        };
        let r = relatorio(
            &[Cenario {
                nome: "queda",
                ok: true,
                detalhe: "a|b".into(),
            }],
            &m,
        );
        assert!(r.contains("| queda | ✅ | a\\|b |"));
        assert!(r.contains("| Instalador NSIS | 30.0 MB | < 40 MB |"));
        assert!(r.contains("2.5 s"));
    }
}
