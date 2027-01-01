//! Supervisor do zylos-gateway (F20.1 e F20.6).
//!
//! Sobe o `zylos-gateway` como processo filho, espera `GET /api/v1/health` responder e grava
//! `<pasta de dados>/gateway.json` (porta, pid, versão), que o app desktop (19.A4) e a CLI leem para
//! usar este gateway em vez de subir outro. Depois vigia: o processo saiu ou o health falhou
//! 3 vezes seguidas = queda. Cada queda espera 1, 2, 4, 8, 16, 30 s antes de subir de novo; mais
//! de 5 quedas em 10 minutos e o supervisor desiste (fica `Falhou`, com a frase no log).
//!
//! Atualização coordenada: um binário novo colocado em `<dados>/atualizacao/` é detectado na
//! vigia; o supervisor pede backup (F18.4), encerra limpo (F18.7), guarda o atual como
//! `.anterior`, troca e sobe. Se o novo não subir, volta o anterior sozinho. Cada passo da
//! troca fica anotado em `atualizacao/troca.json` (F57.3): se o processo morrer no meio, a
//! próxima subida deixa o anterior ou o novo inteiro, nunca nenhum.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::desfecho::{Desfecho, ErroDesfecho, EstadoDetector, Sonda, Veredito, REPETICOES_PADRAO};
use anyhow::{bail, Context as AnyhowContext};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio::fs;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{watch, RwLock};
use tracing::{error, info, warn};
use zylos_contrato::gateway::{env, rotas};

use crate::troca;

/// Configuração do supervisor.
#[derive(Debug, Clone)]
pub struct ConfigSupervisor {
    /// Caminho para o binário do gateway.
    pub binario: PathBuf,
    /// Pasta de dados (ZYLOS_DADOS e cwd do gateway).
    pub dados: PathBuf,
    /// Porta preferida de escuta.
    pub porta_preferida: u16,
    /// Intervalo entre verificações de saúde.
    pub intervalo_saude: Duration,
    /// Tempo máximo para o gateway responder ao health após iniciar.
    pub prazo_subir: Duration,
    /// Tempo máximo para o gateway encerrar após POST /sistema/encerrar.
    pub prazo_encerrar: Duration,
    /// Limite de reinícios dentro da janela deslizante.
    pub limite_reinicios: u32,
    /// Janela deslizante para contar reinícios.
    pub janela_reinicios: Duration,
    /// Sequência de esperas entre reinícios (último valor se repete).
    pub esperas: Vec<Duration>,
    /// Arquivo de anúncio lido pelo app desktop.
    pub arquivo_anuncio: PathBuf,
    /// Pasta onde novos binários são depositados para atualização.
    pub pasta_atualizacao: PathBuf,
    /// Variáveis de ambiente extras passadas ao gateway.
    pub ambiente: Vec<(String, String)>,
    /// Argumentos extras (usado principalmente em testes).
    pub args: Vec<String>,
}

impl ConfigSupervisor {
    /// Cria uma configuração com valores padrão sensatos.
    pub fn padrao(binario: PathBuf, dados: PathBuf) -> Self {
        Self {
            binario,
            porta_preferida: zylos_contrato::gateway::PORTA_PADRAO,
            intervalo_saude: Duration::from_secs(10),
            prazo_subir: Duration::from_secs(30),
            prazo_encerrar: Duration::from_secs(10),
            limite_reinicios: 5,
            janela_reinicios: Duration::from_secs(600),
            esperas: vec![
                Duration::from_secs(1),
                Duration::from_secs(2),
                Duration::from_secs(4),
                Duration::from_secs(8),
                Duration::from_secs(16),
                Duration::from_secs(30),
            ],
            arquivo_anuncio: dados.join("gateway.json"),
            pasta_atualizacao: dados.join("atualizacao"),
            dados,
            ambiente: Vec::new(),
            args: Vec::new(),
        }
    }
}

/// Situação atual do gateway supervisionado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Situacao {
    Iniciando,
    Rodando,
    Reiniciando,
    Atualizando,
    Parando,
    Parado,
    Falhou,
}

/// Estado observável do supervisor.
#[derive(Debug, Clone, Serialize)]
pub struct EstadoSupervisor {
    pub situacao: Situacao,
    pub pid: Option<u32>,
    pub porta: Option<u16>,
    pub versao: Option<String>,
    pub iniciado_em: Option<DateTime<Utc>>,
    pub ultima_saude_ok: Option<DateTime<Utc>>,
    pub reinicios_na_janela: u32,
    pub reinicios_total: u64,
    pub ultimo_erro: Option<String>,
    pub ultima_atualizacao: Option<String>,
    /// Desde quando o health do gateway passa do prazo (processo ocupado, não morto; 54.5).
    pub ocupado_desde: Option<DateTime<Utc>>,
}

/// Estado compartilhado entre handlers e o loop do supervisor.
pub type EstadoCompartilhado = Arc<RwLock<EstadoSupervisor>>;

/// Cria um estado inicial vazio.
pub fn estado_inicial() -> EstadoCompartilhado {
    Arc::new(RwLock::new(EstadoSupervisor {
        situacao: Situacao::Parado,
        pid: None,
        porta: None,
        versao: None,
        iniciado_em: None,
        ultima_saude_ok: None,
        reinicios_na_janela: 0,
        reinicios_total: 0,
        ultimo_erro: None,
        ultima_atualizacao: None,
        ocupado_desde: None,
    }))
}

/// Resposta parcial do endpoint de health do gateway.
#[derive(Deserialize)]
struct HealthResposta {
    #[allow(dead_code, reason = "campo lido só para validar o contrato do health")]
    status: Option<String>,
    version: Option<String>,
}

/// Anúncio gravado em disco para o app desktop.
#[derive(Serialize, Deserialize)]
struct AnuncioGateway {
    porta: u16,
    pid: u32,
    host: String,
    versao: Option<String>,
    iniciado_em: DateTime<Utc>,
    dono: String,
    /// Assinatura do processo (pid + boot + início + linha), para provar a identidade depois (54.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    assinatura: Option<crate::processo::Assinatura>,
}

/// Contador de quedas com janela deslizante.
#[derive(Debug)]
struct ContadorQuedas {
    janela: Duration,
    instants: VecDeque<Instant>,
}

impl ContadorQuedas {
    fn novo(janela: Duration) -> Self {
        Self {
            janela,
            instants: VecDeque::new(),
        }
    }

    /// Registra uma nova queda e retorna quantas ocorreram na janela.
    fn registrar(&mut self) -> u32 {
        self.registrar_em(Instant::now())
    }

    /// Registra uma queda em `agora` e retorna quantas ocorreram na janela.
    fn registrar_em(&mut self, agora: Instant) -> u32 {
        self.instants.push_back(agora);
        self.limpar(agora);
        self.instants.len() as u32
    }

    /// Remove entradas fora da janela.
    fn limpar(&mut self, agora: Instant) {
        while let Some(frente) = self.instants.front() {
            if agora.duration_since(*frente) > self.janela {
                self.instants.pop_front();
            } else {
                break;
            }
        }
    }

    /// Quantidade atual de quedas na janela (sem registrar nova).
    fn quantidade(&self) -> u32 {
        self.instants.len() as u32
    }
}

/// Escolhe a próxima espera baseada no número de quedas consecutivas.
fn escolher_espera(esperas: &[Duration], quedas_consecutivas: u32) -> Duration {
    if esperas.is_empty() {
        return Duration::from_secs(1);
    }
    let idx = (quedas_consecutivas.saturating_sub(1) as usize).min(esperas.len() - 1);
    esperas[idx]
}

/// Como terminou uma rodada de vigia do gateway.
enum Fim {
    /// Pediram para o daemon parar.
    Parar,
    /// F39.50: o gateway saiu sozinho com 0, 4 ou 5 (alguém pediu a parada direto a ele):
    /// não reinicia.
    Parou(String),
    /// O gateway caiu ou travou.
    Queda(String),
    /// Há um binário novo em `pasta_atualizacao`.
    Atualizar(PathBuf),
}

/// Um gateway que subiu e respondeu ao health.
struct Gateway {
    filho: Child,
    pid: u32,
    porta: u16,
    versao: Option<String>,
    iniciado_em: DateTime<Utc>,
}

/// O prazo de conectar é metade do total e tem o seu próprio erro: no Windows a porta fechada
/// só recusa depois de ~2 s de novas tentativas, e sem isso o prazo total estourava no meio da
/// conexão e "ninguém ouvindo" virava "ocupado" (54.5).
fn cliente(timeout: Duration) -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(timeout / 2)
        .timeout(timeout)
        .build()
        .unwrap_or_default()
}

/// A porta está livre em 127.0.0.1?
fn porta_livre(porta: u16) -> bool {
    std::net::TcpListener::bind(("127.0.0.1", porta)).is_ok()
}

/// A preferida, se livre; senão a próxima livre até +50.
fn escolher_porta(preferida: u16) -> u16 {
    (preferida..=preferida.saturating_add(50))
        .find(|p| porta_livre(*p))
        .unwrap_or(preferida)
}

/// Pediram para o daemon parar?
fn pediram_parar(parar: &watch::Receiver<bool>) -> bool {
    *parar.borrow()
}

/// Loop principal: sobe, vigia, reinicia, atualiza. Ver a documentação do módulo.
pub async fn rodar(
    mut cfg: ConfigSupervisor,
    estado: EstadoCompartilhado,
    mut parar: watch::Receiver<bool>,
) -> anyhow::Result<()> {
    fs::create_dir_all(&cfg.dados).await.with_context(|| {
        format!(
            "não deu para criar a pasta de dados {}",
            cfg.dados.display()
        )
    })?;
    let _ = fs::create_dir_all(&cfg.pasta_atualizacao).await;
    // O gateway roda com a pasta de dados como diretório de trabalho: caminho relativo do
    // binário deixaria de apontar para ele.
    if let Ok(abs) = std::path::absolute(&cfg.binario) {
        cfg.binario = abs;
    }
    match troca::arrumar_troca_pela_metade(&cfg.binario, &cfg.pasta_atualizacao) {
        Ok(a @ (troca::Arrumacao::VoltouAnterior | troca::Arrumacao::ManteveNovo)) => {
            let msg = if a == troca::Arrumacao::VoltouAnterior {
                "uma troca de versão parou no meio; voltou a versão anterior"
            } else {
                "uma troca de versão parou no fim; ficou a versão nova"
            };
            warn!("{msg}");
            atualizar_estado(&estado, |e| e.ultima_atualizacao = Some(msg.into())).await;
        }
        Ok(_) => {}
        Err(e) => {
            let msg = format!("não deu para arrumar a troca de versão que parou no meio: {e}");
            warn!("{msg}");
            atualizar_estado(&estado, |e| e.ultima_atualizacao = Some(msg)).await;
        }
    }

    let mut contador = ContadorQuedas::novo(cfg.janela_reinicios);
    let mut quedas_seguidas: u32 = 0;
    let mut porta = escolher_porta(cfg.porta_preferida);

    // Gateway órfão de um daemon anterior só é encerrado se a assinatura provar quem ele é.
    recolher_gateway_orfao(&cfg.arquivo_anuncio).await;
    // Um anúncio que sobrou de um daemon que morreu de repente não vale mais.
    remover_anuncio_se_nosso(&cfg.arquivo_anuncio, None).await;

    loop {
        if pediram_parar(&parar) {
            atualizar_estado(&estado, |e| {
                e.situacao = Situacao::Parado;
                e.pid = None;
            })
            .await;
            return Ok(());
        }
        atualizar_estado(&estado, |e| {
            e.situacao = if quedas_seguidas == 0 {
                Situacao::Iniciando
            } else {
                Situacao::Reiniciando
            };
            e.pid = None;
        })
        .await;
        if !porta_livre(porta) {
            porta = escolher_porta(cfg.porta_preferida);
        }

        let motivo_queda = match subir_gateway(&cfg, porta, &mut parar).await {
            Ok(None) => continue, // pediram para parar durante a subida
            Err(e) => format!("o gateway não subiu: {e:#}"),
            Ok(Some(mut gw)) => {
                anunciar(&cfg, &estado, &gw).await?;
                let subiu_em = Instant::now();
                let motivo = loop {
                    match vigiar_gateway(&cfg, &estado, &mut gw, &mut parar, &mut contador).await {
                        Fim::Parar => {
                            atualizar_estado(&estado, |e| e.situacao = Situacao::Parando).await;
                            encerrar_gateway_limpo(&cfg, &mut gw).await;
                            remover_anuncio_se_nosso(&cfg.arquivo_anuncio, Some(gw.pid)).await;
                            atualizar_estado(&estado, |e| {
                                e.situacao = Situacao::Parado;
                                e.pid = None;
                            })
                            .await;
                            info!("gateway encerrado; daemon parando");
                            return Ok(());
                        }
                        Fim::Parou(m) => {
                            remover_anuncio_se_nosso(&cfg.arquivo_anuncio, Some(gw.pid)).await;
                            atualizar_estado(&estado, |e| {
                                e.situacao = Situacao::Parado;
                                e.ultimo_erro = Some(m.clone());
                                e.pid = None;
                            })
                            .await;
                            info!("{m}; daemon parando sem reiniciar");
                            return Ok(());
                        }
                        Fim::Queda(m) => {
                            remover_anuncio_se_nosso(&cfg.arquivo_anuncio, Some(gw.pid)).await;
                            break m;
                        }
                        Fim::Atualizar(novo) => {
                            let pid_antigo = gw.pid;
                            match atualizar_gateway(&cfg, &estado, gw, &novo, &mut parar).await {
                                Ok(g) => {
                                    gw = g;
                                    if gw.pid != pid_antigo {
                                        remover_anuncio_se_nosso(
                                            &cfg.arquivo_anuncio,
                                            Some(pid_antigo),
                                        )
                                        .await;
                                    }
                                    anunciar(&cfg, &estado, &gw).await?;
                                }
                                Err(m) => {
                                    remover_anuncio_se_nosso(
                                        &cfg.arquivo_anuncio,
                                        Some(pid_antigo),
                                    )
                                    .await;
                                    break m;
                                }
                            }
                        }
                    }
                };
                // Ficou de pé 5 minutos: as quedas anteriores não contam para a espera.
                if subiu_em.elapsed() >= Duration::from_secs(300) {
                    quedas_seguidas = 0;
                }
                motivo
            }
        };

        // Queda: conta, decide se ainda reinicia e espera.
        quedas_seguidas += 1;
        let na_janela = contador.registrar();
        warn!("{motivo_queda}");
        atualizar_estado(&estado, |e| {
            e.reinicios_na_janela = na_janela;
            e.ultimo_erro = Some(motivo_queda.clone());
            e.pid = None;
        })
        .await;
        if na_janela > cfg.limite_reinicios {
            let msg = format!(
                "o gateway caiu {na_janela} vezes em {} minutos; parei de reiniciar. Veja o log.",
                (cfg.janela_reinicios.as_secs() / 60).max(1)
            );
            error!("{msg}");
            atualizar_estado(&estado, |e| {
                e.situacao = Situacao::Falhou;
                e.ultimo_erro = Some(msg.clone());
            })
            .await;
            remover_anuncio_se_nosso(&cfg.arquivo_anuncio, None).await;
            return Err(anyhow::Error::new(ErroDesfecho::novo(
                Desfecho::TentativasEsgotadas,
                msg,
            )));
        }
        let espera = escolher_espera(&cfg.esperas, quedas_seguidas);
        info!("reiniciando o gateway em {} ms", espera.as_millis());
        atualizar_estado(&estado, |e| {
            e.situacao = Situacao::Reiniciando;
            e.reinicios_total += 1;
        })
        .await;
        tokio::select! {
            _ = tokio::time::sleep(espera) => {}
            r = parar.changed() => { if r.is_err() { return Ok(()); } }
        }
    }
}

/// Grava `gateway.json` e só então marca o estado como Rodando.
async fn anunciar(
    cfg: &ConfigSupervisor,
    estado: &EstadoCompartilhado,
    gw: &Gateway,
) -> anyhow::Result<()> {
    // Grava o anúncio antes de marcar Rodando: quem vê Rodando já encontra o gateway.json.
    escrever_anuncio(
        &cfg.arquivo_anuncio,
        gw.porta,
        gw.pid,
        gw.versao.as_deref(),
        gw.iniciado_em,
    )
    .await
    .with_context(|| format!("não deu para gravar {}", cfg.arquivo_anuncio.display()))?;
    atualizar_estado(estado, |e| {
        e.situacao = Situacao::Rodando;
        e.pid = Some(gw.pid);
        e.porta = Some(gw.porta);
        e.versao = gw.versao.clone();
        e.iniciado_em = Some(gw.iniciado_em);
        e.ultima_saude_ok = Some(Utc::now());
    })
    .await;
    info!(
        "gateway de pé em 127.0.0.1:{} (pid {}, versão {})",
        gw.porta,
        gw.pid,
        gw.versao.as_deref().unwrap_or("?")
    );
    Ok(())
}

/// Sobe o gateway e espera o health. `Ok(None)` = pediram para parar no meio.
async fn subir_gateway(
    cfg: &ConfigSupervisor,
    porta: u16,
    parar: &mut watch::Receiver<bool>,
) -> anyhow::Result<Option<Gateway>> {
    let listen = format!("127.0.0.1:{porta}");
    let mut cmd = Command::new(&cfg.binario);
    cmd.current_dir(&cfg.dados)
        .env(env::LISTEN, &listen)
        .env(env::DADOS, &cfg.dados)
        .env(env::SUPERVISIONADO, "1")
        .env(env::SHUTDOWN_TIMEOUT_SECS, "8")
        .args(&cfg.args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    for (k, v) in &cfg.ambiente {
        cmd.env(k, v);
    }
    aplicar_flags_plataforma(&mut cmd);

    let mut filho = cmd
        .spawn()
        .with_context(|| format!("não deu para iniciar {}", cfg.binario.display()))?;
    let pid = filho.id().unwrap_or(0);
    encaminhar_logs(filho.stdout.take());
    encaminhar_logs(filho.stderr.take());
    info!(
        "gateway iniciado: {} (pid {pid}, porta {porta})",
        cfg.binario.display()
    );

    let iniciado_em = Utc::now();
    let prazo = Instant::now() + cfg.prazo_subir;
    let http = cliente(Duration::from_secs(3));
    let url = format!("http://{listen}{}", rotas::completa(rotas::SAUDE));
    loop {
        if pediram_parar(parar) {
            let _ = filho.kill().await;
            return Ok(None);
        }
        if let Some(status) = filho
            .try_wait()
            .context("consultar o processo do gateway")?
        {
            bail!("o processo saiu antes de ficar pronto ({status})");
        }
        if let Ok(r) = http.get(&url).send().await {
            if r.status().is_success() {
                let versao = r
                    .json::<HealthResposta>()
                    .await
                    .ok()
                    .and_then(|h| h.version);
                return Ok(Some(Gateway {
                    filho,
                    pid,
                    porta,
                    versao,
                    iniciado_em,
                }));
            }
        }
        if Instant::now() >= prazo {
            let _ = filho.kill().await;
            bail!("não respondeu em {} s em {url}", cfg.prazo_subir.as_secs());
        }
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(250)) => {}
            r = parar.changed() => { if r.is_err() { let _ = filho.kill().await; return Ok(None); } }
        }
    }
}

/// Binário novo esperando em `pasta_atualizacao`, se houver e for diferente do atual.
async fn binario_novo(cfg: &ConfigSupervisor) -> Option<PathBuf> {
    let novo = cfg.pasta_atualizacao.join(cfg.binario.file_name()?);
    if !novo.is_file() {
        return None;
    }
    match arquivos_sao_iguais(&cfg.binario, &novo).await {
        Ok(true) => {
            // Igual ao que já roda: nada a fazer, e não olhar de novo.
            let _ = fs::remove_file(&novo).await;
            None
        }
        Ok(false) => Some(novo),
        Err(e) => {
            warn!("não deu para comparar o binário novo: {e:#}");
            None
        }
    }
}

/// F39.50: o código de saída do gateway vira [`Fim`]. 0, 4 e 5 foram pedidos (parada limpa,
/// segundo sinal, prazo esgotado) e não reiniciam; outro código ou morte por sinal é queda.
fn fim_da_saida(pid: u32, codigo: Option<i32>) -> Fim {
    let msg = match codigo {
        Some(c) => format!("o gateway (pid {pid}) saiu com código {c}"),
        None => format!("o gateway (pid {pid}) foi morto por sinal"),
    };
    if zylos_contrato::gateway::saida::classificar(codigo).reiniciar() {
        Fim::Queda(msg)
    } else {
        Fim::Parou(msg)
    }
}

/// Vigia até o gateway cair, travar, chegar binário novo ou pedirem para parar.
async fn vigiar_gateway(
    cfg: &ConfigSupervisor,
    estado: &EstadoCompartilhado,
    gw: &mut Gateway,
    parar: &mut watch::Receiver<bool>,
    contador: &mut ContadorQuedas,
) -> Fim {
    let http = cliente(Duration::from_secs(3));
    let url = format!(
        "http://127.0.0.1:{}{}",
        gw.porta,
        rotas::completa(rotas::SAUDE)
    );
    let mut falhas: u32 = 0;
    let mut ocupado_logado = false;
    // Fora da prova: a prova é o /health do gateway, e gravar o estado não a muda.
    let caminho_detector = cfg.dados.join("detector-gateway.json");
    let mut detector = EstadoDetector::ler_de(&caminho_detector, &gw.pid.to_string());
    let mut relogio = tokio::time::interval(cfg.intervalo_saude);
    relogio.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    relogio.tick().await;
    loop {
        if pediram_parar(parar) {
            return Fim::Parar;
        }
        tokio::select! {
            r = gw.filho.wait() => {
                return match r {
                    Ok(status) => fim_da_saida(gw.pid, status.code()),
                    Err(e) => Fim::Queda(format!("o gateway (pid {}) saiu: {e}", gw.pid)),
                };
            }
            r = parar.changed() => {
                if r.is_err() || pediram_parar(parar) { return Fim::Parar; }
            }
            _ = relogio.tick() => {
                let resposta = http.get(&url).send().await;
                let saude = classificar_saude(&resposta);
                let sonda = sonda_do_health(resposta).await;
                let veredito = detector.observar(&sonda, REPETICOES_PADRAO);
                if let Err(e) = detector.gravar(&caminho_detector) {
                    warn!("não gravei o estado do detector de travado: {e}");
                }
                match saude {
                    Saude::Ok => {
                        falhas = 0;
                        ocupado_logado = false;
                        atualizar_estado(estado, |e| {
                            e.ultima_saude_ok = Some(Utc::now());
                            e.ocupado_desde = None;
                        })
                        .await;
                    }
                    Saude::Ocupado => {
                        // Ocupado ≠ morto: um processo lento não é morto (54.5).
                        if !ocupado_logado {
                            ocupado_logado = true;
                            warn!(
                                "o gateway (pid {}) está ocupado: o health passou do prazo; não vou matar um processo lento",
                                gw.pid
                            );
                        }
                        atualizar_estado(estado, |e| {
                            e.ocupado_desde.get_or_insert_with(Utc::now);
                        })
                        .await;
                    }
                    Saude::Falhou => {
                        falhas += 1;
                        if let (Veredito::Travado, Sonda::Violacao { evidencia }) =
                            (veredito, &sonda)
                        {
                            let _ = gw.filho.kill().await;
                            return Fim::Queda(format!(
                                "o gateway (pid {}) travou: respondeu {REPETICOES_PADRAO} vezes \
                                 seguidas o mesmo erro ({evidencia}); matei",
                                gw.pid
                            ));
                        }
                        if falhas >= limite_de_falhas(&sonda) {
                            let _ = gw.filho.kill().await;
                            return Fim::Queda(format!(
                                "o gateway (pid {}) respondeu com erro ou não respondeu ao health {falhas} vezes seguidas; matei",
                                gw.pid
                            ));
                        }
                    }
                }
                contador.limpar(Instant::now());
                let n = contador.quantidade();
                atualizar_estado(estado, |e| e.reinicios_na_janela = n).await;
                if let Some(novo) = binario_novo(cfg).await {
                    return Fim::Atualizar(novo);
                }
            }
        }
    }
}

/// Quantas falhas seguidas derrubam o gateway. Erro que muda a cada resposta é sinal de que
/// ele ainda trabalha, então ganha o triplo da paciência, mas não a vida toda.
fn limite_de_falhas(sonda: &Sonda) -> u32 {
    match sonda {
        Sonda::Violacao { .. } => 3 * REPETICOES_PADRAO,
        _ => 3,
    }
}

/// O que o health disse, para o detector (71.10): resposta com status de erro é defeito com
/// prova; prazo estourado ou porta fechada é sonda que falhou, e não prova travamento.
async fn sonda_do_health(r: Result<reqwest::Response, reqwest::Error>) -> Sonda {
    match r {
        Ok(resp) if resp.status().is_success() => Sonda::Livre,
        Ok(resp) => {
            let status = resp.status().as_u16();
            let corpo = resp.text().await.unwrap_or_default();
            Sonda::Violacao {
                evidencia: format!("HTTP {status}: {}", inicio_do_corpo(&corpo)),
            }
        }
        Err(e) => Sonda::SemResposta {
            motivo: e.to_string(),
        },
    }
}

/// Os primeiros 200 caracteres do corpo: bastam para a impressão e não enchem o log.
fn inicio_do_corpo(texto: &str) -> String {
    texto.chars().take(200).collect()
}

/// `POST /api/v1/sistema/encerrar` (F18.7), espera sair; passou do prazo, mata.
async fn encerrar_gateway_limpo(cfg: &ConfigSupervisor, gw: &mut Gateway) {
    let url = format!(
        "http://127.0.0.1:{}{}",
        gw.porta,
        rotas::completa(rotas::ENCERRAR)
    );
    let pediu = matches!(
        cliente(Duration::from_secs(3)).post(&url).send().await,
        Ok(r) if r.status().is_success()
    );
    if !pediu {
        warn!("a rota de encerrar não respondeu; o gateway será morto se não sair");
    }
    match tokio::time::timeout(cfg.prazo_encerrar, gw.filho.wait()).await {
        Ok(_) => info!("gateway (pid {}) encerrado", gw.pid),
        Err(_) => {
            // 63.19: com filho trabalhando (agente, build, teste), dá mais um prazo antes de
            // matar. Consulta que falhou é "não verifiquei", nunca "sem filhos".
            let pid = gw.pid;
            let filhos = tokio::task::spawn_blocking(move || crate::processo::filhos_vivos(pid))
                .await
                .unwrap_or_else(|e| crate::processo::Filhos::NaoVerifiquei(e.to_string()));
            let mais = match &filhos {
                crate::processo::Filhos::Vivos(v) => {
                    warn!(
                        "gateway (pid {pid}) tem {} processo(s) filho(s) trabalhando ({v:?}); \
                         espero mais {} s antes de matar",
                        v.len(),
                        cfg.prazo_encerrar.as_secs()
                    );
                    true
                }
                crate::processo::Filhos::NaoVerifiquei(e) => {
                    // Sem prova de que não há filho trabalhando, dá o mesmo prazo a mais.
                    warn!(
                        "não verifiquei os filhos do gateway (pid {pid}): {e}; \
                         espero mais {} s antes de matar",
                        cfg.prazo_encerrar.as_secs()
                    );
                    true
                }
                crate::processo::Filhos::Nenhum => false,
            };
            if mais
                && tokio::time::timeout(cfg.prazo_encerrar, gw.filho.wait())
                    .await
                    .is_ok()
            {
                info!("gateway (pid {pid}) encerrado depois de esperar os filhos");
                return;
            }
            warn!(
                "gateway (pid {}) não saiu em {} s; matando",
                gw.pid,
                cfg.prazo_encerrar.as_secs()
            );
            let _ = gw.filho.kill().await;
        }
    }
}

/// Move `de` para `para`; entre discos diferentes, copia e apaga.
async fn mover(de: &Path, para: &Path) -> std::io::Result<()> {
    if fs::rename(de, para).await.is_ok() {
        return Ok(());
    }
    fs::copy(de, para).await?;
    fs::remove_file(de).await
}

/// F20.6: backup, encerra, troca o binário e sobe; se o novo não subir, volta ao anterior.
/// Devolve o gateway que ficou rodando, ou o motivo de nenhum ter subido (vira queda).
async fn atualizar_gateway(
    cfg: &ConfigSupervisor,
    estado: &EstadoCompartilhado,
    mut gw: Gateway,
    novo: &Path,
    parar: &mut watch::Receiver<bool>,
) -> Result<Gateway, String> {
    atualizar_estado(estado, |e| e.situacao = Situacao::Atualizando).await;
    let versao_antiga = gw.versao.clone().unwrap_or_else(|| "?".into());
    info!("binário novo do gateway em {}; atualizando", novo.display());

    // 1. Arquivos conferidos contra SHA256SUMS (F57.3) e backup (F18.4). Sem os dois, não troca.
    let url = format!(
        "http://127.0.0.1:{}{}",
        gw.porta,
        rotas::completa(rotas::BACKUP)
    );
    let conferido = troca::conferir_somas(&cfg.pasta_atualizacao)
        .and_then(|_| troca::sha256_arquivo(novo).map_err(|e| format!("{}: {e}", novo.display())));
    let sha256_novo = match conferido {
        Err(motivo) => Err(motivo),
        Ok(sha) => match cliente(Duration::from_secs(120)).post(&url).send().await {
            Ok(r) if r.status().is_success() => Ok(sha),
            Ok(r) => Err(format!("o backup respondeu {}", r.status())),
            Err(e) => Err(format!("o backup falhou: {e}")),
        },
    };
    let sha256_novo = match sha256_novo {
        Ok(sha) => sha,
        Err(motivo) => {
            let recusado = novo.with_extension("recusado");
            let _ = fs::remove_file(&recusado).await;
            let _ = mover(novo, &recusado).await;
            let msg = format!(
                "atualização recusada ({motivo}); o novo binário ficou em {}",
                recusado.display()
            );
            warn!("{msg}");
            atualizar_estado(estado, |e| {
                e.ultima_atualizacao = Some(msg);
                e.situacao = Situacao::Rodando;
            })
            .await;
            return Ok(gw);
        }
    };

    // 2. Encerra o atual e troca os arquivos, anotando cada passo no diário (F57.3).
    encerrar_gateway_limpo(cfg, &mut gw).await;
    let pasta = &cfg.pasta_atualizacao;
    let mut diario = troca::Diario {
        fase: troca::Fase::GuardandoAnterior,
        sha256_novo,
        iniciado_em: Utc::now().to_rfc3339(),
    };
    let anterior = troca::caminho_anterior(&cfg.binario);
    let _ = fs::remove_file(&anterior).await;
    let guardado = match troca::anotar(pasta, &diario) {
        Ok(()) => mover(&cfg.binario, &anterior).await,
        Err(e) => Err(e),
    };
    if let Err(e) = guardado {
        troca::concluir(pasta);
        let msg = format!("não deu para guardar o binário atual: {e}");
        atualizar_estado(estado, |e| e.ultima_atualizacao = Some(msg.clone())).await;
        return Err(msg);
    }
    diario.fase = troca::Fase::InstalandoNovo;
    let instalado = match troca::anotar(pasta, &diario) {
        Ok(()) => mover(novo, &cfg.binario).await,
        Err(e) => Err(e),
    };
    if let Err(e) = instalado {
        let _ = fs::remove_file(&cfg.binario).await;
        let _ = mover(&anterior, &cfg.binario).await;
        troca::concluir(pasta);
        let msg = format!("não deu para instalar o binário novo: {e}");
        atualizar_estado(estado, |e| e.ultima_atualizacao = Some(msg.clone())).await;
        return Err(msg);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&cfg.binario, std::fs::Permissions::from_mode(0o755));
    }
    troca::concluir(pasta);

    // 3. Sobe o novo; se não subir, volta ao anterior.
    let porta = escolher_porta(cfg.porta_preferida);
    let motivo = match subir_gateway(cfg, porta, parar).await {
        Ok(Some(g)) => {
            let msg = format!(
                "atualizado de {versao_antiga} para {}",
                g.versao.as_deref().unwrap_or("?")
            );
            info!("{msg}");
            atualizar_estado(estado, |e| e.ultima_atualizacao = Some(msg)).await;
            return Ok(g);
        }
        Ok(None) => "pediram para parar no meio da atualização".to_string(),
        Err(e) => format!("{e:#}"),
    };
    warn!("o gateway novo não subiu ({motivo}); voltando para o anterior");
    let _ = fs::remove_file(&cfg.binario).await;
    if let Err(e) = mover(&anterior, &cfg.binario).await {
        let msg = format!("o novo não subiu ({motivo}) e não deu para voltar o anterior: {e}");
        atualizar_estado(estado, |e| e.ultima_atualizacao = Some(msg.clone())).await;
        return Err(msg);
    }
    let msg = format!("voltou para a versão anterior: {motivo}");
    atualizar_estado(estado, |e| e.ultima_atualizacao = Some(msg.clone())).await;
    match subir_gateway(cfg, porta, parar).await {
        Ok(Some(g)) => Ok(g),
        Ok(None) => Err("pediram para parar".into()),
        Err(e) => Err(format!("{msg}; e o anterior também não subiu: {e:#}")),
    }
}

/// Compara dois arquivos por tamanho e conteúdo.
async fn arquivos_sao_iguais(a: &Path, b: &Path) -> anyhow::Result<bool> {
    let ma = fs::metadata(a).await.ok();
    let mb = fs::metadata(b).await.ok();
    match (ma, mb) {
        (Some(ma), Some(mb)) if ma.len() != mb.len() => return Ok(false),
        (None, _) | (_, None) => return Ok(false),
        _ => {}
    }
    let ca = fs::read(a).await.context("leitura do binário atual")?;
    let cb = fs::read(b).await.context("leitura do binário novo")?;
    Ok(ca == cb)
}

/// Escreve o anúncio atomicamente.
async fn escrever_anuncio(
    caminho: &Path,
    porta: u16,
    pid: u32,
    versao: Option<&str>,
    iniciado_em: DateTime<Utc>,
) -> anyhow::Result<()> {
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).await.ok();
    }
    let anuncio = AnuncioGateway {
        porta,
        pid,
        host: "127.0.0.1".into(),
        versao: versao.map(|s| s.to_string()),
        iniciado_em,
        dono: "zylos-daemon".into(),
        assinatura: crate::processo::assinar(pid),
    };
    let json = serde_json::to_vec_pretty(&anuncio).context("serializar anúncio")?;
    let tmp = caminho.with_extension("tmp");
    fs::write(&tmp, &json)
        .await
        .context("escrever anúncio temporário")?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(0o600);
        let _ = std::fs::set_permissions(&tmp, perms);
    }

    fs::rename(&tmp, caminho)
        .await
        .context("renomear anúncio para destino final")?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Saude {
    Ok,
    Ocupado,
    Falhou,
}

/// Timeout é o gateway ocupado, não morto; recusa de conexão ou HTTP de erro é falha.
fn classificar_saude(r: &Result<reqwest::Response, reqwest::Error>) -> Saude {
    match r {
        Ok(resp) if resp.status().is_success() => Saude::Ok,
        // Timeout ao conectar não é processo lento: ninguém aceitou a conexão.
        Err(e) if e.is_timeout() && !e.is_connect() => Saude::Ocupado,
        _ => Saude::Falhou,
    }
}

/// Encerra um gateway órfão de um daemon anterior SÓ se a assinatura provar que é o mesmo
/// processo anunciado (54.5). Anúncio antigo, sem assinatura, não prova nada: não mexe.
async fn recolher_gateway_orfao(caminho: &Path) {
    let Ok(conteudo) = fs::read_to_string(caminho).await else {
        return;
    };
    let Ok(anuncio) = serde_json::from_str::<AnuncioGateway>(&conteudo) else {
        return;
    };
    if anuncio.dono != "zylos-daemon" {
        return;
    }
    let Some(assinatura) = anuncio.assinatura else {
        warn!(
            "anúncio anterior do gateway (pid {}) sem assinatura: não dá para provar quem é, não mexo nele",
            anuncio.pid
        );
        return;
    };
    let pid = assinatura.pid;
    let r = tokio::task::spawn_blocking(move || {
        let antes = crate::processo::situacao(&assinatura);
        let resultado = crate::processo::encerrar_se_mesmo(&assinatura);
        (antes, resultado)
    })
    .await;
    match r {
        Ok((antes, crate::processo::ResultadoSinal::Encerrado)) => {
            if matches!(antes, Some(crate::processo::Situacao::Pausado)) {
                info!("gateway órfão pausado de um daemon anterior encerrado (pid {pid})")
            } else {
                info!("gateway órfão de um daemon anterior encerrado (pid {pid})")
            }
        }
        Ok((antes, crate::processo::ResultadoSinal::JaAusente)) => match antes {
            Some(crate::processo::Situacao::Terminado) => {
                info!("gateway anterior já tinha terminado (pid {pid})")
            }
            Some(crate::processo::Situacao::Substituido) => {
                info!("o PID {pid} agora é de outro processo; não mexi nele")
            }
            _ => {}
        },
        Ok((_, crate::processo::ResultadoSinal::Recusado { motivo })) => warn!("{motivo}"),
        Err(e) => warn!("não deu para conferir o gateway anterior (pid {pid}): {e}"),
    }
}

/// Remove o anúncio apenas se o PID bater (ou se pid for None, remove sempre).
async fn remover_anuncio_se_nosso(caminho: &Path, pid_esperado: Option<u32>) {
    let conteudo = match fs::read_to_string(caminho).await {
        Ok(c) => c,
        Err(_) => return,
    };
    if let Ok(anuncio) = serde_json::from_str::<AnuncioGateway>(&conteudo) {
        if anuncio.dono != "zylos-daemon" {
            return;
        }
        if let Some(pid) = pid_esperado {
            if anuncio.pid != pid {
                return;
            }
        }
    }
    let _ = fs::remove_file(caminho).await;
}

/// Aplica flags específicas de plataforma ao comando.
#[cfg_attr(
    not(any(windows, target_os = "linux")),
    allow(unused_variables, reason = "parâmetro usado só no Windows e no Linux")
)]
fn aplicar_flags_plataforma(cmd: &mut Command) {
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(target_os = "linux")]
    #[allow(unsafe_code, reason = "prctl entre fork e exec, onde é seguro")]
    {
        // SAFETY: o fecho só chama prctl, que é seguro entre fork e exec.
        unsafe {
            cmd.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM, 0, 0, 0);
                Ok(())
            });
        }
    }
}

/// Repassa cada linha do stdout/stderr do gateway para o log do daemon.
fn encaminhar_logs<R>(stream: Option<R>)
where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
    let Some(stream) = stream else { return };
    tokio::spawn(async move {
        let mut linhas = BufReader::new(stream).lines();
        while let Ok(Some(linha)) = linhas.next_line().await {
            info!(target: "gateway", "{linha}");
        }
    });
}

/// F62.12: o que ainda está preso depois que [`rodar`] terminou, com quem segura: cópias do
/// estado além das `donos` que quem chamou ainda tem (tarefa que não terminou) e gateways que
/// o supervisor subiu (`pids`, executável com um dos `nomes`) e continuam vivos (processo órfão). Vazio é o esperado.
/// Só os testes usam: o daemon em produção sai junto com o processo.
#[cfg(test)]
fn presos(estado: &EstadoCompartilhado, donos: usize, pids: &[u32], nomes: &[&str]) -> Vec<String> {
    let mut presos = Vec::new();
    let copias = Arc::strong_count(estado);
    if copias > donos {
        presos.push(format!(
            "estado do supervisor: {} cópia(s) além das {donos} esperadas (tarefa que não terminou)",
            copias - donos
        ));
    }
    for &pid in pids {
        // Só conta se ainda é o gateway (`nomes`): o pid pode ter ido para outro processo.
        if matches!(
            crate::processo::identificar(pid, nomes),
            crate::processo::Identidade::Zylos { .. }
        ) {
            presos.push(format!("gateway {pid} ainda vivo depois de parar"));
        }
    }
    presos
}

/// Atalho seguro para atualizar o estado compartilhado.
async fn atualizar_estado<F>(estado: &EstadoCompartilhado, f: F)
where
    F: FnOnce(&mut EstadoSupervisor),
{
    let mut guarda = estado.write().await;
    f(&mut guarda);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use tempfile::TempDir;

    /// Gateway falso embutido no próprio binário de teste.
    #[test]
    fn gateway_falso_modo() {
        if env::var("ZYLOS_TESTE_GATEWAY_FALSO").is_err() {
            return;
        }

        let listen = env::var("ZYLOS_LISTEN").expect("ZYLOS_LISTEN obrigatório");
        let versao = env::var("ZYLOS_TESTE_VERSAO").unwrap_or_else(|_| "0.0.1".into());
        let morrer_em_ms = env::var("ZYLOS_TESTE_MORRER_EM_MS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok());
        let nao_sobe = env::var("ZYLOS_TESTE_NAO_SOBE")
            .map(|v| v == "1")
            .unwrap_or(false);

        if nao_sobe {
            std::thread::sleep(Duration::from_secs(3600));
            return;
        }

        let rt = tokio::runtime::Runtime::new().expect("runtime tokio");
        rt.block_on(async move {
            let app = axum::Router::new()
                .route(
                    "/api/v1/health",
                    axum::routing::get(move || async move {
                        axum::Json(serde_json::json!({
                            "status": "ok",
                            "version": versao
                        }))
                    }),
                )
                .route(
                    "/api/v1/sistema/encerrar",
                    axum::routing::post(|| async move {
                        tokio::spawn(async {
                            tokio::time::sleep(Duration::from_millis(100)).await;
                            std::process::exit(0);
                        });
                        axum::http::StatusCode::OK
                    }),
                )
                .route(
                    "/api/v1/sistema/backup",
                    axum::routing::post(|| async move { axum::Json(serde_json::json!({})) }),
                );

            let listener = tokio::net::TcpListener::bind(&listen)
                .await
                .expect("bind no gateway falso");

            if let Some(ms) = morrer_em_ms {
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(ms)).await;
                    std::process::exit(3);
                });
            }

            axum::serve(listener, app)
                .await
                .expect("servir gateway falso");
        });
    }

    fn config_teste(tmp: &TempDir) -> ConfigSupervisor {
        let exe = env::current_exe().expect("exe atual");
        let dados = tmp.path().join("dados");
        let mut cfg = ConfigSupervisor::padrao(exe, dados);
        cfg.args = vec![
            "--exact".into(),
            "supervisor::tests::gateway_falso_modo".into(),
            "--nocapture".into(),
            "--test-threads=1".into(),
        ];
        cfg.ambiente = vec![("ZYLOS_TESTE_GATEWAY_FALSO".into(), "1".into())];
        cfg.prazo_subir = Duration::from_secs(20);
        cfg.intervalo_saude = Duration::from_millis(200);
        cfg.prazo_encerrar = Duration::from_secs(5);
        cfg.arquivo_anuncio = tmp.path().join("gateway.json");
        // Cada teste numa porta própria: os testes rodam em paralelo.
        cfg.porta_preferida = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        cfg.pasta_atualizacao = tmp.path().join("atualizacao");
        cfg
    }

    #[tokio::test]
    async fn sobe_anuncia_e_encerra_limpo() {
        let tmp = TempDir::new().unwrap();
        let cfg = config_teste(&tmp);
        let estado = estado_inicial();
        let (tx, rx) = watch::channel(false);

        let handle = tokio::spawn({
            let cfg = cfg.clone();
            let estado = estado.clone();
            async move { rodar(cfg, estado, rx).await }
        });

        assert!(
            esperar_ate(&estado, Duration::from_secs(20), |e| e.situacao
                == Situacao::Rodando)
            .await,
            "o gateway falso não subiu"
        );
        assert!(cfg.arquivo_anuncio.exists(), "anuncio deve existir");
        let conteudo = fs::read_to_string(&cfg.arquivo_anuncio).await.unwrap();
        let anuncio: AnuncioGateway = serde_json::from_str(&conteudo).unwrap();
        assert_eq!(anuncio.dono, "zylos-daemon");
        assert!(anuncio.porta > 0);

        let pid = estado.read().await.pid.expect("deve ter pid");
        tx.send(true).unwrap();
        handle.await.unwrap().unwrap();

        assert!(!cfg.arquivo_anuncio.exists(), "anuncio deve ser removido");
        assert_eq!(estado.read().await.situacao, Situacao::Parado);
        // F62.12: parado, nada fica preso (nem tarefa com o estado nem gateway vivo).
        let p = presos_depois(&estado, &[pid]).await;
        assert!(p.is_empty(), "ficou preso: {p:?}");
    }

    #[tokio::test]
    async fn reinicia_quando_cai_e_respeita_o_limite() {
        let tmp = TempDir::new().unwrap();
        let mut cfg = config_teste(&tmp);
        cfg.ambiente
            .push(("ZYLOS_TESTE_MORRER_EM_MS".into(), "300".into()));
        cfg.esperas = vec![Duration::from_millis(10)];
        cfg.limite_reinicios = 2;
        cfg.janela_reinicios = Duration::from_secs(60);

        let estado = estado_inicial();
        let (_tx, rx) = watch::channel(false);

        let res = rodar(cfg.clone(), estado.clone(), rx).await;
        assert!(res.is_err(), "deve falhar após exceder limite");
        assert_eq!(
            Desfecho::de_erro(res.as_ref().unwrap_err()),
            Desfecho::TentativasEsgotadas
        );

        let est = estado.read().await;
        assert_eq!(est.situacao, Situacao::Falhou);
        // Limite 2: a 1ª e a 2ª queda reiniciam; a 3ª passa do limite e para.
        assert_eq!(est.reinicios_total, 2);
        assert_eq!(est.reinicios_na_janela, 3);
        assert!(!cfg.arquivo_anuncio.exists());
    }

    /// Espera o que [`presos`] acusa sumir (processo leva um instante para sair) e devolve o
    /// que sobrou.
    async fn presos_depois(estado: &EstadoCompartilhado, pids: &[u32]) -> Vec<String> {
        let fim = Instant::now() + Duration::from_secs(5);
        loop {
            let exe = env::current_exe().unwrap();
            let nome = exe.file_stem().unwrap().to_string_lossy();
            let p = presos(estado, 1, pids, &[&nome]);
            if p.is_empty() || Instant::now() >= fim {
                return p;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// Espera até `cond` valer (ou o prazo vencer).
    async fn esperar_ate<F: Fn(&EstadoSupervisor) -> bool>(
        estado: &EstadoCompartilhado,
        prazo: Duration,
        cond: F,
    ) -> bool {
        let fim = Instant::now() + prazo;
        while Instant::now() < fim {
            if cond(&*estado.read().await) {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        false
    }

    #[tokio::test]
    async fn kill_do_gateway_volta_sozinho() {
        let tmp = TempDir::new().unwrap();
        let cfg = config_teste(&tmp);
        let estado = estado_inicial();
        let (tx, rx) = watch::channel(false);

        let handle = tokio::spawn({
            let cfg = cfg.clone();
            let estado = estado.clone();
            async move { rodar(cfg, estado, rx).await }
        });

        assert!(
            esperar_ate(&estado, Duration::from_secs(20), |e| e.situacao
                == Situacao::Rodando)
            .await,
            "o gateway falso não subiu"
        );
        let pid_original = estado.read().await.pid.expect("deve ter pid");

        #[cfg(unix)]
        #[allow(unsafe_code, reason = "o teste mata o processo que ele mesmo abriu")]
        // SAFETY: kill num pid que o próprio teste acabou de ler.
        unsafe {
            libc::kill(pid_original as i32, libc::SIGKILL);
        }
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("taskkill")
                .args(["/F", "/PID", &pid_original.to_string()])
                .status();
        }

        assert!(
            esperar_ate(&estado, Duration::from_secs(20), |e| {
                e.situacao == Situacao::Rodando && e.pid.is_some() && e.pid != Some(pid_original)
            })
            .await,
            "não voltou sozinho: {:?}",
            *estado.read().await
        );
        let pid_novo = estado.read().await.pid.expect("deve ter pid");

        tx.send(true).unwrap();
        handle.await.unwrap().unwrap();
        // F62.12: nem o gateway derrubado nem o que voltou ficam vivos depois de parar.
        let p = presos_depois(&estado, &[pid_original, pid_novo]).await;
        assert!(p.is_empty(), "ficou preso: {p:?}");
    }

    #[test]
    fn presos_acusa_copia_do_estado_e_processo_vivo() {
        let estado = estado_inicial();
        assert!(presos(&estado, 1, &[], &[]).is_empty());
        let copia = estado.clone();
        let exe = env::current_exe().unwrap();
        let nome = exe.file_stem().unwrap().to_string_lossy();
        let p = presos(&estado, 1, &[std::process::id()], &[&nome]);
        assert_eq!(p.len(), 2, "{p:?}");
        assert!(p[0].contains("1 cópia"), "{p:?}");
        assert!(p[1].contains("ainda vivo"), "{p:?}");
        // Outro executável no mesmo pid não conta (pid reaproveitado).
        assert_eq!(
            presos(&estado, 1, &[std::process::id()], &["outro"]).len(),
            1
        );
        drop(copia);
        assert_eq!(presos(&estado, 1, &[], &[]), Vec::<String>::new());
    }

    #[tokio::test]
    async fn atualizacao_troca_o_binario_e_volta_se_nao_subir() {
        let tmp = TempDir::new().unwrap();
        let mut cfg = config_teste(&tmp);
        // Copia o exe atual como "binário oficial".
        let exe = env::current_exe().unwrap();
        let bin_oficial = tmp.path().join("zylos-gateway-fake");
        std::fs::copy(&exe, &bin_oficial).unwrap();
        cfg.binario = bin_oficial.clone();

        let estado = estado_inicial();
        let (tx, rx) = watch::channel(false);

        let handle = tokio::spawn({
            let cfg = cfg.clone();
            let estado = estado.clone();
            async move { rodar(cfg, estado, rx).await }
        });

        assert!(
            esperar_ate(&estado, Duration::from_secs(20), |e| e.situacao
                == Situacao::Rodando)
            .await,
            "o gateway falso não subiu"
        );

        // Coloca um arquivo inválido como "nova versão".
        fs::create_dir_all(&cfg.pasta_atualizacao).await.unwrap();
        let novo = cfg.pasta_atualizacao.join(cfg.binario.file_name().unwrap());
        fs::write(&novo, b"nao sou um executavel valido")
            .await
            .unwrap();

        assert!(
            esperar_ate(&estado, Duration::from_secs(40), |e| {
                e.situacao == Situacao::Rodando
                    && e.ultima_atualizacao
                        .as_deref()
                        .is_some_and(|m| m.starts_with("voltou"))
            })
            .await,
            "não voltou para o anterior: {:?}",
            *estado.read().await
        );
        let est = estado.read().await.clone();
        assert_eq!(est.situacao, Situacao::Rodando);
        let msg = est.ultima_atualizacao.as_deref().unwrap_or("");
        assert!(msg.starts_with("voltou"), "deve ter revertido: {msg}");

        tx.send(true).unwrap();
        handle.await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn health_lento_e_ocupado_e_porta_fechada_e_falha() {
        // Aceita a conexão e nunca responde: timeout = ocupado, não morto (54.5).
        let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        tokio::spawn(async move {
            let mut abertas = Vec::new();
            while let Ok((sock, _)) = ouvinte.accept().await {
                abertas.push(sock);
            }
        });
        let http = cliente(Duration::from_millis(200));
        let r = http.get(format!("http://127.0.0.1:{porta}/")).send().await;
        assert_eq!(classificar_saude(&r), Saude::Ocupado);

        let fechada = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let r = http
            .get(format!("http://127.0.0.1:{fechada}/"))
            .send()
            .await;
        assert_eq!(classificar_saude(&r), Saude::Falhou);
    }

    #[test]
    fn contador_quedas_janela_deslizante() {
        let mut c = ContadorQuedas::novo(Duration::from_millis(200));
        assert_eq!(c.registrar(), 1);
        std::thread::sleep(Duration::from_millis(250));
        assert_eq!(c.registrar(), 1); // antiga saiu
        assert_eq!(c.quantidade(), 1);
    }

    #[test]
    fn contador_quedas_sorteado() {
        zylos_relogio::semente::para_cada(200, |_, g| {
            let mut c = ContadorQuedas::novo(Duration::from_secs(60));
            let mut agora = Instant::now();
            let mut instantes: Vec<Instant> = Vec::new();
            let n = g.ate(41);
            for _ in 0..n {
                agora += Duration::from_secs(g.ate(91));
                instantes.push(agora);
                let esperado = instantes
                    .iter()
                    .filter(|i| agora.duration_since(**i) <= Duration::from_secs(60))
                    .count() as u32;
                assert_eq!(c.registrar_em(agora), esperado);
            }
        });
    }

    #[test]
    fn escolha_da_espera_respeita_limites() {
        let esperas = vec![
            Duration::from_secs(1),
            Duration::from_secs(2),
            Duration::from_secs(4),
        ];
        assert_eq!(escolher_espera(&esperas, 0), Duration::from_secs(1));
        assert_eq!(escolher_espera(&esperas, 1), Duration::from_secs(1));
        assert_eq!(escolher_espera(&esperas, 2), Duration::from_secs(2));
        assert_eq!(escolher_espera(&esperas, 3), Duration::from_secs(4));
        assert_eq!(escolher_espera(&esperas, 100), Duration::from_secs(4));
        assert_eq!(escolher_espera(&[], 5), Duration::from_secs(1));
    }

    #[test]
    fn fim_da_saida_so_reinicia_em_queda() {
        for c in [0, 4, 5] {
            assert!(matches!(fim_da_saida(42, Some(c)), Fim::Parou(_)), "{c}");
        }
        for c in [Some(1), Some(101), None] {
            assert!(matches!(fim_da_saida(42, c), Fim::Queda(_)), "{c:?}");
        }
    }
}
