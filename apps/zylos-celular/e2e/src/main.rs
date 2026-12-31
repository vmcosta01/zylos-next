//! Do pareamento à revogação num emulador Android (29.G1, F4, 53.4).
//!
//! Uso: `zylos-celular-e2e APK PASTA`, com o emulador já no ar e o `adb` no PATH. O gateway
//! roda dentro deste processo, com dados numa pasta temporária; o lado do celular é tocado
//! como uma pessoa tocaria. Na falha, a captura, a árvore e o log do app ficam em `PASTA`.

mod adb;
mod tela;

use std::future::Future;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, ensure, Context, Result};
use tokio::sync::RwLock;
use tokio_util::sync::CancellationToken;
use zylos_celular_canal::{Acao, Desfecho, Motivo};
use zylos_celular_nucleo::pareamento::impressao_curta;
use zylos_ferramentas::mobile::remoto::{self, AparelhoRemoto};
use zylos_ferramentas::mobile::{achar, rodar_fluxo, Alvo, Aparelho, Elemento, Fluxo};
use zylos_gateway::celular::{porta, tls};
use zylos_gateway::identidade::Identidade;
use zylos_gateway::relay_api::{RelayError, RelayState};

const PACOTE: &str = "dev.zylos.celular";
const PIN: &str = "730518";
/// O que no registro do Android conta por que o app caiu.
const DO_APP: &str =
    "AndroidRuntime|RustStdoutStderr|chromium|Tauri|DEBUG|lowmemorykiller|am_crash|am_proc_died";
const NOME_NOVO: &str = "Zylos de Ana ção";
const FLUXO: &str = "docs/exemplos/mobile/ci/configuracoes.yaml";
const LENTO: Duration = Duration::from_secs(90);
/// O Parar e a revogação têm prazo de produto (ADR-F29-12), não de teste.
const PARAR: Duration = Duration::from_secs(3);
const REVOGAR: Duration = Duration::from_secs(15);

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [apk, saida] = args.as_slice() else {
        bail!("uso: zylos-celular-e2e APK PASTA");
    };
    let dados = tempfile::tempdir()?;
    // Antes de existir outra thread.
    for var in ["ZYLOS_DADOS", "ZYLOS_CELULAR_DIR"] {
        std::env::set_var(var, dados.path());
    }
    let runtime = tokio::runtime::Runtime::new()?;
    let r = runtime.block_on(roteiro(apk, Path::new(saida)));
    runtime.shutdown_timeout(Duration::from_secs(5));
    r
}

async fn roteiro(apk: &str, saida: &Path) -> Result<()> {
    let (porta, impressao, relay) = subir_pc().await?;
    let mut pc = Pc {
        relay,
        tenant: Identidade::local().tenant,
        id: String::new(),
    };
    let r = async {
        passo("instalar e abrir", instalar(apk)).await?;
        passo("parear digitando o código", pc.parear(porta, &impressao)).await?;
        passo("criar o PIN", criar_pin()).await?;
        passo("ver e mexer no PC", pc.ver_o_pc()).await?;
        passo("baixar um arquivo do PC", pc.baixar_arquivo()).await?;
        passo("ligar o controle", pc.ligar_controle()).await?;
        // Um não depende do outro: a rodada é longa, então mostra todas as falhas de uma vez.
        let soltos = [
            passo("rodar um fluxo pelo app", pc.fluxo(saida)).await,
            passo("escrever com acento", pc.renomear()).await,
            passo("Parar na notificação", pc.parar()).await,
            passo("revogar no PC", pc.revogar()).await,
        ];
        let falhas: Vec<_> = soltos.into_iter().filter_map(Result::err).collect();
        for f in &falhas {
            eprintln!("FALHOU {f:#}");
        }
        ensure!(falhas.is_empty(), "{} passo(s) falharam", falhas.len());
        Ok(())
    }
    .await;
    if r.is_err() {
        guardar(saida).await;
    }
    r
}

async fn passo(nome: &str, f: impl Future<Output = Result<()>>) -> Result<()> {
    let inicio = Instant::now();
    f.await.with_context(|| format!("passo: {nome}"))?;
    println!("ok   {nome} ({:.1} s)", inicio.elapsed().as_secs_f32());
    Ok(())
}

/// O melhor que der: a falha que interessa já aconteceu. O fim do registro sai também no
/// texto da execução, porque o arquivo guardado nem sempre está ao alcance de quem lê.
async fn guardar(saida: &Path) {
    let _ = std::fs::create_dir_all(saida);
    let captura = adb::rodar(&["exec-out", "screencap", "-p"]).await;
    let arvore = adb::shell("uiautomator dump /sdcard/e2e.xml && cat /sdcard/e2e.xml").await;
    // Não filtra por processo: se o app caiu, ele já não tem número.
    let registro = adb::shell(&format!(
        "logcat -d -b main,system,events,crash -v time | grep -E '{DO_APP}|{PACOTE}' | grep -vE 's_gl|uiautomator|D.AndroidRuntime|I.AndroidRuntime|nativeloader|AppsFilter|command: estado|FrameTracker'"
    ))
    .await;
    if let Ok(r) = &registro {
        let linhas: Vec<_> = r.lines().collect();
        let fim = linhas.len().saturating_sub(300);
        for l in &linhas[fim..] {
            eprintln!("| {}", l.chars().take(400).collect::<String>());
        }
    }
    for (nome, conteudo) in [
        ("tela.png", captura),
        ("arvore.xml", arvore.map(String::into_bytes)),
        ("registro.log", registro.map(String::into_bytes)),
    ] {
        match conteudo {
            Ok(c) => drop(std::fs::write(saida.join(nome), c)),
            Err(e) => eprintln!("sem {nome}: {e:#}"),
        }
    }
}

/// O gateway com a porta do celular aberta, como o `main` dele faz.
async fn subir_pc() -> Result<(u16, String, RelayState)> {
    let (swarm, bancos) = zylos_gateway::dados::abrir_bancos().await?;
    let estado = zylos_gateway::AppState {
        event_bus: zylos_live_comm::EventBus::new(64, None),
        skills_state: zylos_live_comm::skills_api::SkillsApiState {
            registry: Arc::new(RwLock::new(zylos_skills::SkillRegistry::empty(Path::new(
                ".",
            )))),
            validator: Arc::new(zylos_skills::SkillValidator::default_schema()?),
            eval_flywheel: Arc::new(RwLock::new(zylos_skills::EvalFlywheel::empty())),
        },
        swarm: Arc::new(swarm),
        ready: Arc::new(true.into()),
    };
    let r = zylos_gateway::build_roteadores(estado, bancos);
    let id = tls::IdentidadeTls::carregar_ou_criar(&tls::pasta_padrao(), "PC de teste")?;
    let ouvinte = tokio::net::TcpListener::bind("0.0.0.0:0").await?;
    let porta = ouvinte.local_addr()?.port();
    tokio::spawn(porta::servir(
        ouvinte,
        id.config_servidor()?,
        r.celular,
        CancellationToken::new(),
    ));
    Ok((porta, id.impressao, r.relay))
}

fn no_banco(e: RelayError) -> anyhow::Error {
    anyhow!("banco do pareamento: {e:?}")
}

fn agora() -> Result<u64> {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
    Ok(d.as_secs())
}

async fn abrir_app() -> Result<()> {
    adb::shell(&format!("am start -W -n {PACOTE}/.MainActivity"))
        .await
        .map(drop)
}

async fn instalar(apk: &str) -> Result<()> {
    adb::rodar(&["install", "-r", "-g", apk]).await?;
    // Sem o teclado na frente dos botões: o `input text` não precisa dele.
    adb::shell("settings put secure show_ime_with_hard_keyboard 0").await?;
    abrir_app().await?;
    adb::esperar_texto("Digitar o código", LENTO).await
}

/// Os dois campos, porque a pessoa repete o PIN.
async fn criar_pin() -> Result<()> {
    adb::esperar_texto("Crie um PIN", LENTO).await?;
    adb::escrever(0, PIN).await?;
    adb::escrever(1, PIN).await?;
    adb::tocar("Criar PIN").await?;
    adb::esperar("a barra do cockpit", LENTO, |t| aba_celular(t).map(drop)).await
}

/// A aba de baixo, e não outro texto da tela que fale em celular.
fn aba_celular(t: &[Elemento]) -> Option<(i32, i32)> {
    t.iter()
        .filter(|e| e.visivel() && (e.texto == "Celular" || e.descricao == "Celular"))
        .map(Elemento::centro)
        .max_by_key(|(_, y)| *y)
}

/// O lado do computador.
struct Pc {
    relay: RelayState,
    tenant: String,
    id: String,
}

impl Pc {
    async fn parear(&mut self, porta: u16, impressao: &str) -> Result<()> {
        let quem = Identidade::local();
        let (codigo, _) = self
            .relay
            .store
            .issue_code(agora()?, &quem)
            .map_err(no_banco)?;
        adb::tocar("Digitar o código").await?;
        // O emulador enxerga a máquina em 10.0.2.2.
        adb::escrever(0, &format!("10.0.2.2:{porta}")).await?;
        adb::escrever(1, &codigo).await?;
        adb::tocar("Continuar").await?;
        // A pessoa compara: a impressão que o app mostra tem de ser a do PC.
        adb::esperar_texto(&impressao_curta(impressao), LENTO).await?;
        adb::tocar("É igual, parear").await?;
        let aparelho = ate("o celular pendente no PC", LENTO, || async {
            let lista = self
                .relay
                .store
                .list(&self.tenant, agora()?)
                .map_err(no_banco)?;
            Ok(lista.into_iter().next())
        })
        .await?;
        let conferencia = aparelho.conferencia.context("sem número de conferência")?;
        adb::esperar_texto(&conferencia, LENTO).await?;
        self.id = aparelho.id;
        self.relay
            .store
            .confirmar(&self.tenant, &self.id, agora()?)
            .map_err(no_banco)?;
        Ok(())
    }

    /// Primeiro o que se toca na tela, depois o serviço do Android: ler a tela pelo
    /// `uiautomator` o derrubaria.
    async fn ligar_controle(&self) -> Result<()> {
        self.relay
            .store
            .definir_controle(&self.tenant, &self.id, true)
            .map_err(no_banco)?;
        let aba = adb::esperar_parado("a aba Celular", LENTO, aba_celular).await?;
        adb::tocar_em(aba).await?;
        adb::tocar("Ligar o controle").await?;
        // O serviço de acessibilidade e o teclado entram logo abaixo, sem reler a tela; o `ime` só aceita o nome curto.
        adb::esperar_texto("Ligado, mas ainda falta", LENTO).await?;
        for linha in [
            format!("settings put secure enabled_accessibility_services {PACOTE}/{PACOTE}.ServicoAcessibilidade"),
            "settings put secure accessibility_enabled 1".into(),
            format!("ime enable {PACOTE}/.Teclado"),
            format!("ime set {PACOTE}/.Teclado"),
            // O próprio app é sempre proibido aos bots.
            "input keyevent HOME".into(),
        ] {
            adb::shell(&linha).await?;
        }
        ate("o celular aceitar ações", LENTO, || async {
            match self.pedir(Acao::Tamanho).await {
                Ok(Desfecho::Feito { .. }) => Ok(Some(())),
                outro => Err(anyhow!("{outro:?}")),
            }
        })
        .await
    }

    async fn pedir(&self, acao: Acao) -> Result<Desfecho> {
        let (prazo, nunca) = (Duration::from_secs(20), CancellationToken::new());
        self.relay
            .canais
            .pedir(&self.tenant, &self.id, acao, prazo, &nunca)
            .await
            .map_err(|e| anyhow!(e))
    }

    /// Como as ferramentas `mobile.*` usam `cel:<id>`.
    fn aparelho(&self) -> Result<AparelhoRemoto> {
        let celulares = remoto::instalados().context("o gateway não instalou a ponte")?;
        Ok(AparelhoRemoto::novo(
            celulares,
            Some(self.tenant.clone()),
            self.id.clone(),
            None,
        ))
    }

    async fn fluxo(&self, saida: &Path) -> Result<()> {
        std::fs::create_dir_all(saida)?;
        let fluxo = Fluxo::de_arquivo(Path::new(FLUXO)).map_err(|e| anyhow!(e))?;
        let nunca = CancellationToken::new();
        let r = rodar_fluxo(&self.aparelho()?, &fluxo, Some(saida), &nunca).await;
        println!("{}", r.texto());
        if !r.ok {
            let t = self.aparelho()?.tela(&nunca).await?;
            bail!("o fluxo falhou; na tela: {}", adb::textos(&t));
        }
        Ok(())
    }

    /// Toca, limpa e digita pelo app, e lê de volta também por ele.
    async fn renomear(&self) -> Result<()> {
        let (d, c) = (self.aparelho()?, CancellationToken::new());
        adb::shell("am start -W -a android.settings.DEVICE_INFO_SETTINGS").await?;
        let (x, y) = na_tela(&d, "Device name", |t| {
            achar(t, &Alvo::Texto("Device name".into())).map(Elemento::centro)
        })
        .await?;
        d.tocar_em(x, y, &c).await?;
        let campo = |t: &[Elemento]| t.iter().find(|e| e.editavel()).cloned();
        let (x, y) = na_tela(&d, "o campo do nome", campo).await?.centro();
        d.tocar_em(x, y, &c).await?;
        d.limpar_campo(&c).await?;
        d.digitar(NOME_NOVO, &c).await?;
        na_tela(&d, NOME_NOVO, |t| campo(t).filter(|e| e.texto == NOME_NOVO)).await?;
        adb::shell("input keyevent HOME").await.map(drop)
    }

    /// Com um gesto de 10 s em curso, o Parar da notificação devolve o controle em até 3 s.
    async fn parar(&self) -> Result<()> {
        let (d, c) = (self.aparelho()?, CancellationToken::new());
        // Pede de novo a cada olhada: a ida para o início, no passo anterior, fecha o painel se
        // terminar depois do pedido. Sem abrir a notificação: o botão tem de estar à vista.
        let botao = ate("o Parar da notificação", LENTO, || async {
            adb::shell("cmd statusbar expand-notifications").await?;
            let t = d.tela(&c).await?;
            t.iter()
                .find(|e| e.visivel() && e.texto.eq_ignore_ascii_case("Parar"))
                .map(|e| Some(e.centro()))
                .ok_or_else(|| anyhow!("na tela: {}", adb::textos(&t)))
        })
        .await?;
        let gesto = Acao::Deslizar {
            de: [200, 1200],
            para: [220, 1200],
            ms: 10_000,
        };
        let parar = async {
            tokio::time::sleep(Duration::from_millis(1500)).await;
            adb::tocar_em(botao).await?;
            anyhow::Ok(Instant::now())
        };
        let (gesto, tocado) = tokio::join!(self.pedir(gesto), parar);
        let tocado = tocado?;
        ensure!(
            tocado.elapsed() <= PARAR,
            "a ação em curso levou {:?} para voltar: {gesto:?}",
            tocado.elapsed()
        );
        loop {
            match self.pedir(Acao::Tamanho).await? {
                Desfecho::Recusado {
                    motivo: Motivo::Parado,
                    ..
                } => return Ok(()),
                outro if tocado.elapsed() > PARAR => bail!("depois do Parar: {outro:?}"),
                _ => tokio::time::sleep(Duration::from_millis(100)).await,
            }
        }
    }

    async fn revogar(&self) -> Result<()> {
        adb::shell("cmd statusbar collapse").await?;
        abrir_app().await?;
        self.relay
            .store
            .revoke(&self.tenant, &self.id)
            .map_err(no_banco)?;
        self.relay.canais.derrubar(&self.id);
        adb::esperar_texto("Digitar o código", REVOGAR).await
    }
}

/// Repete até dar `Some`; o último erro explica a demora.
async fn ate<T, F: Future<Output = Result<Option<T>>>>(
    o_que: &str,
    prazo: Duration,
    f: impl Fn() -> F,
) -> Result<T> {
    let fim = Instant::now() + prazo;
    loop {
        let motivo = match f().await {
            Ok(Some(v)) => return Ok(v),
            Ok(None) => "ainda não".to_string(),
            Err(e) => format!("{e:#}"),
        };
        if Instant::now() > fim {
            bail!("esperando {o_que}: {motivo}");
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// Como [`adb::esperar`], mas lendo a tela pelo app.
async fn na_tela<T>(
    d: &AparelhoRemoto,
    o_que: &str,
    procurar: impl Fn(&[Elemento]) -> Option<T>,
) -> Result<T> {
    ate(o_que, LENTO, || async {
        let t = d.tela(&CancellationToken::new()).await?;
        match procurar(&t) {
            Some(v) => Ok(Some(v)),
            None => Err(anyhow!("na tela: {}", adb::textos(&t))),
        }
    })
    .await
}
