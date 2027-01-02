//! Gatilhos do projeto (F34.12): `.zylos/gatilhos.toml` em cada pasta aprovada
//! (`ZYLOS_PASTAS_APROVADAS`) diz que bot roda, com que pedido, quando algo acontece.
//!
//! - arquivo mudou: o sistema avisa ([`zylos_fluxos::vigia`], F59.6) e o lote é colhido a cada
//!   [`BATIDA`] (1 s), para o disparo sair em menos de 2 s; reler os `gatilhos.toml` e a
//!   varredura completa (sem vigia, ou para criar a vigia) seguem a cada [`INTERVALO`] (5 s);
//!   se o sistema não deixar vigiar, volta à varredura das datas de modificação, com um aviso
//!   em `problemas` (aparece no cockpit);
//! - horário: cron de 5 campos, uma vez por minuto;
//! - bot terminou: as execuções do tenant local avisam ao terminar ([`ParaGatilhos`]);
//! - processo terminou ou escreveu um texto (F78.13): os comandos em segundo plano do tenant
//!   local avisam ([`fundo::ouvir`]);
//! - um servidor do `mcp.toml` mandou uma notificação (F79.15, [`ouvir_avisos`]): repetido
//!   ignorado e limite por minuto do próprio gatilho;
//! - `POST /api/v1/gatilhos/webhook/:id/:segredo`: o corpo vira `{corpo}`;
//! - `POST /api/v1/gatilhos/github`: evento do GitHub (cabeçalho `X-GitHub-Event`), com a
//!   assinatura `X-Hub-Signature-256` conferida com o segredo próprio do GitHub.
//!
//! Os segredos ficam fora do repositório, em `<dados>/gatilhos/segredo` (webhooks) e
//! `<dados>/gatilhos/segredo-github` (GitHub), criados na primeira vez, e aparecem em
//! `GET /api/v1/gatilhos`. Tudo que vem de fora entra no pedido embrulhado em `<dado>`
//! ([`zylos_fluxos::gatilhos::embrulhar`]), para não virar instrução.
//!
//! Cada gatilho dispara no máximo uma vez a cada [`PAUSA_MINIMA`]: uma rajada de gravações
//! vira um disparo só, e uma corrente de bots que se chamam não vira laço sem fim.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path as Caminho, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use zylos_agente::tipos::{EventoAgente, Execucao};
use zylos_ferramentas::fundo;
use zylos_ferramentas::mcp::{ouvir_avisos, AvisoMcp};
use zylos_fluxos::gatilhos::{self, ArquivoGatilhos, Disparo, Evento};
use zylos_fluxos::gatilhos_editar;
use zylos_fluxos::vigia::{Mudanca, Vigia};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::{Identidade, Papel};

/// De quanto em quanto tempo os `gatilhos.toml` são relidos e a pasta sem vigia é varrida.
pub const INTERVALO: Duration = Duration::from_secs(5);
/// De quanto em quanto tempo os avisos da vigia são colhidos (disparo em menos de 2 s).
pub const BATIDA: Duration = Duration::from_secs(1);
/// Um gatilho não dispara de novo antes disto.
pub const PAUSA_MINIMA: Duration = Duration::from_secs(30);
/// Quantas entregas do GitHub são lembradas para não disparar duas vezes.
const MAX_ENTREGAS: usize = 1000;
/// F79.15: o mesmo aviso de um servidor MCP não dispara de novo antes disto.
const REPETIDO: Duration = Duration::from_secs(2 * 60);
/// Mais arquivos que isto numa pasta: a varredura para (projeto enorme não trava o gateway).
const MAX_ARQUIVOS: usize = 20_000;
/// Pastas que nunca são olhadas.
const IGNORAR: [&str; 6] = [".git", "target", "node_modules", ".zylos", "dist", ".venv"];

/// Um projeto com gatilhos.
#[derive(Default)]
struct Projeto {
    pasta: PathBuf,
    arquivo: Option<ArquivoGatilhos>,
    problemas: Vec<String>,
    lido_em: Option<SystemTime>,
    datas: HashMap<String, SystemTime>,
    vigia: Option<Vigia>,
    /// Por que a vigia não está ligada (a varredura está no lugar dela).
    aviso_vigia: Option<String>,
    /// Já houve uma vigia antes desta (a primeira só prepara).
    ja_vigiou: bool,
}

impl Projeto {
    /// Problemas do `gatilhos.toml` mais o aviso da vigia, para o cockpit.
    fn todos_os_problemas(&self) -> Vec<String> {
        self.problemas
            .iter()
            .cloned()
            .chain(self.aviso_vigia.clone())
            .collect()
    }

    /// Arquivos que mudaram: pelos avisos do sistema, ou pela varredura se a vigia não pôde
    /// começar. A primeira vez só prepara (a vigia, ou as datas). Com `varrer` falso, só os
    /// avisos da vigia saem (a varredura completa espera o [`INTERVALO`]).
    fn mudancas(&mut self, varrer: bool) -> Vec<String> {
        if self.vigia.as_ref().is_some_and(|v| !v.viva()) {
            self.vigia = None;
        }
        if self.vigia.is_none() && self.pasta.is_dir() {
            if !varrer {
                return Vec::new();
            }
            match Vigia::nova(&self.pasta, &IGNORAR) {
                Ok(v) => {
                    self.vigia = Some(v);
                    self.aviso_vigia = None;
                    self.datas.clear();
                    // A vigia anterior morreu (pasta apagada e recriada, ou erro do sistema):
                    // o que mudou nesse meio não deu aviso, então tudo conta como mudado.
                    if std::mem::replace(&mut self.ja_vigiou, true) {
                        return datas_da_pasta(&self.pasta).into_keys().collect();
                    }
                    return Vec::new();
                }
                Err(e) => {
                    if self.aviso_vigia.is_none() {
                        tracing::warn!(pasta = %self.pasta.display(), "{e}: usando varredura");
                    }
                    self.aviso_vigia = Some(format!(
                        "{e}: usando varredura a cada {} s",
                        INTERVALO.as_secs()
                    ));
                }
            }
        }
        if let Some(v) = &self.vigia {
            // Apagar não dispara "arquivo mudou" (a varredura de antes também não via).
            // `+ JANELA`: o lote em aberto também sai (a pausa entre colheitas já é longa).
            let agora = Instant::now() + zylos_fluxos::vigia::JANELA;
            return v
                .colher(agora)
                .into_iter()
                .filter(|(_, m)| *m != Mudanca::Apagado)
                .map(|(c, _)| c)
                .collect();
        }
        if !varrer {
            return Vec::new();
        }
        let novas = datas_da_pasta(&self.pasta);
        let mut mudou = Vec::new();
        if !self.datas.is_empty() {
            for (c, t) in &novas {
                if self.datas.get(c) != Some(t) {
                    mudou.push(c.clone());
                }
            }
        }
        self.datas = novas;
        mudou
    }
}

/// F79.15: um aviso MCP que já disparou um gatilho.
struct AvisoVisto {
    gatilho: String,
    aviso: String,
    em: Instant,
}

/// O estado dos gatilhos (um por gateway).
#[derive(Default)]
pub struct Gatilhos {
    projetos: Mutex<Vec<Projeto>>,
    /// Quando cada gatilho disparou (a pausa mínima e o `"ultimo"` da tela).
    ultimos: Mutex<HashMap<String, (Instant, SystemTime)>>,
    minuto: Mutex<String>,
    segredo: Mutex<Option<String>>,
    segredo_github: Mutex<Option<String>>,
    /// F78.13: os pares processo e gatilho que já acordaram alguém pelo texto escrito.
    ja_escreveu: Mutex<HashSet<(String, String)>>,
    /// F79.15: os avisos de servidores MCP que dispararam há pouco.
    mcp_vistos: Mutex<Vec<AvisoVisto>>,
    /// As últimas entregas do GitHub (em memória, as 1000 mais recentes).
    entregas: Mutex<VecDeque<String>>,
}

static CANAL: OnceLock<tokio::sync::mpsc::UnboundedSender<(String, String)>> = OnceLock::new();

/// Observador das execuções: avisa "bot terminou" aos gatilhos (só o tenant local, que é o da
/// pasta do computador).
pub struct ParaGatilhos;

#[async_trait::async_trait]
impl zylos_agente::Observador for ParaGatilhos {
    async fn evento(&self, ev: &EventoAgente, e: &Execucao) {
        if !matches!(ev, EventoAgente::Terminou { .. }) || e.tenant != zylos_agente::TENANT_LOCAL {
            return;
        }
        if let Some(tx) = CANAL.get() {
            let resultado = e
                .resposta
                .clone()
                .or_else(|| e.erro.clone().map(|m| format!("erro: {m}")))
                .unwrap_or_default();
            let _ = tx.send((e.bot.clone(), resultado));
        }
    }
}

impl Gatilhos {
    fn pasta_dados(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
        ambiente("ZYLOS_GATILHOS_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| zylos_pensar::casa_zylos(ambiente).join("gatilhos"))
    }

    /// O segredo dos webhooks (criado na primeira vez).
    pub fn segredo(&self) -> Option<String> {
        self.segredo_de(&self.segredo, "segredo")
    }

    /// O segredo do GitHub (criado na primeira vez, próprio dos webhooks).
    pub fn segredo_github(&self) -> Option<String> {
        self.segredo_de(&self.segredo_github, "segredo-github")
    }

    /// Lê ou cria o segredo em `<dados>/gatilhos/<nome>` (40 caracteres alfanuméricos).
    fn segredo_de(&self, caixa: &Mutex<Option<String>>, nome: &str) -> Option<String> {
        let mut s = caixa.lock().ok()?;
        if s.is_none() {
            let pasta = Self::pasta_dados(&crate::bots_api::ambiente);
            let arq = pasta.join(nome);
            let lido = std::fs::read_to_string(&arq)
                .ok()
                .map(|t| t.trim().to_string())
                .filter(|t| t.len() >= 32);
            *s = Some(match lido {
                Some(t) => t,
                None => {
                    use rand::Rng;
                    let novo: String = rand::thread_rng()
                        .sample_iter(&rand::distributions::Alphanumeric)
                        .take(40)
                        .map(char::from)
                        .collect();
                    std::fs::create_dir_all(&pasta).ok()?;
                    std::fs::write(&arq, &novo).ok()?;
                    novo
                }
            });
        }
        s.clone()
    }

    /// Relê os `gatilhos.toml` que mudaram e acerta a lista de pastas.
    fn recarregar(&self, pastas: &[PathBuf]) {
        let Ok(mut ps) = self.projetos.lock() else {
            return;
        };
        ps.retain(|p| pastas.contains(&p.pasta));
        for pasta in pastas {
            if !ps.iter().any(|p| &p.pasta == pasta) {
                ps.push(Projeto {
                    pasta: pasta.clone(),
                    ..Default::default()
                });
            }
        }
        for p in ps.iter_mut() {
            let arq = p.pasta.join(gatilhos::CAMINHO);
            let data = std::fs::metadata(&arq).and_then(|m| m.modified()).ok();
            if data == p.lido_em {
                continue;
            }
            p.lido_em = data;
            match std::fs::read_to_string(&arq) {
                Err(_) => {
                    p.arquivo = None;
                    p.problemas.clear();
                }
                Ok(t) => match gatilhos::ler(&t) {
                    Ok(a) => {
                        p.arquivo = Some(a);
                        p.problemas.clear();
                    }
                    Err(v) => {
                        tracing::warn!(pasta = %p.pasta.display(), "gatilhos.toml com problema: {v:?}");
                        p.arquivo = None;
                        p.problemas = v;
                    }
                },
            }
        }
    }

    /// Os disparos de um evento em todas as pastas.
    fn casar(&self, ev: &Evento) -> Vec<(PathBuf, Disparo)> {
        let Ok(ps) = self.projetos.lock() else {
            return Vec::new();
        };
        ps.iter()
            .filter_map(|p| p.arquivo.as_ref().map(|a| (p, a)))
            .flat_map(|(p, a)| {
                gatilhos::disparos(a, ev)
                    .into_iter()
                    .map(|d| (p.pasta.clone(), d))
            })
            .collect()
    }

    /// Filtra os que dispararam há menos de [`PAUSA_MINIMA`] e marca os que passam.
    fn filtrar(&self, ds: Vec<(PathBuf, Disparo)>, agora: Instant) -> Vec<(PathBuf, Disparo)> {
        let Ok(mut u) = self.ultimos.lock() else {
            return Vec::new();
        };
        let mut saem = Vec::new();
        for (pasta, d) in ds {
            let chave = format!("{}#{}", pasta.display(), d.gatilho);
            if u.get(&chave)
                .is_some_and(|(t, _)| agora.duration_since(*t) < PAUSA_MINIMA)
            {
                continue;
            }
            u.insert(chave, (agora, SystemTime::now()));
            saem.push((pasta, d));
        }
        saem
    }

    /// Marca o disparo de um gatilho (o aviso MCP não passa por [`Self::filtrar`]).
    fn anotar(&self, pasta: &Caminho, d: &Disparo, agora: Instant) {
        if let Ok(mut u) = self.ultimos.lock() {
            u.insert(
                format!("{}#{}", pasta.display(), d.gatilho),
                (agora, SystemTime::now()),
            );
        }
    }

    /// O GitHub reenvia a mesma entrega quando acha que falhou: ela dispara uma vez só.
    fn entrega_repetida(&self, id: &str) -> bool {
        if id.is_empty() {
            return false;
        }
        let mut vistas = self.entregas.lock().unwrap_or_else(|e| e.into_inner());
        if vistas.iter().any(|v| v == id) {
            return true;
        }
        if vistas.len() >= MAX_ENTREGAS {
            vistas.pop_front();
        }
        vistas.push_back(id.to_string());
        false
    }

    /// O gatilho como a tela mostra: a configuração, a próxima hora e a última vez.
    fn gatilho_na_tela(
        &self,
        pasta: &Caminho,
        a: &ArquivoGatilhos,
        x: &gatilhos::Gatilho,
    ) -> Value {
        let mut v = json!(x);
        let agora = chrono::Local::now().fixed_offset();
        v["proxima"] = json!(gatilhos::proximo_horario(a, x, agora).map(|t| t.to_rfc3339()));
        let chave = format!("{}#{}", pasta.display(), x.id);
        let ultimo = self
            .ultimos
            .lock()
            .ok()
            .and_then(|u| u.get(&chave).map(|(_, t)| *t));
        v["ultimo"] =
            json!(ultimo.map(|t| chrono::DateTime::<chrono::Local>::from(t).to_rfc3339()));
        v
    }

    /// F78.13: os disparos do que um comando em segundo plano fez. O texto combinado acorda
    /// uma vez só por processo.
    fn do_processo(&self, a: &fundo::Aviso) -> Vec<(PathBuf, Disparo)> {
        let p = &a.processo;
        if p.tenant
            .as_deref()
            .is_some_and(|t| t != zylos_agente::TENANT_LOCAL)
        {
            return Vec::new();
        }
        let (bot, comando) = (p.bot.as_deref(), p.comando.as_str());
        let id = format!("{}#{}", p.execucao, p.id);
        let Ok(mut ja) = self.ja_escreveu.lock() else {
            return Vec::new();
        };
        match &a.fato {
            fundo::Fato::Escreveu(linha) => {
                let mut ds = self.casar(&Evento::ProcessoEscreveu {
                    bot,
                    comando,
                    linha,
                });
                ds.retain(|(pasta, d)| {
                    ja.insert((id.clone(), format!("{}#{}", pasta.display(), d.gatilho)))
                });
                ds
            }
            fundo::Fato::Terminou(fim) => {
                ja.retain(|(processo, _)| *processo != id);
                // Parado de propósito, ou porque a execução dele acabou: não é aviso.
                if fim.como == "parado" {
                    return Vec::new();
                }
                let resultado = match fim.codigo {
                    Some(c) => format!("{} com código {c}", fim.como),
                    None => fim.como.to_string(),
                };
                self.casar(&Evento::ProcessoTerminou {
                    bot,
                    comando,
                    resultado: &resultado,
                })
            }
        }
    }

    /// F79.15: os disparos de um aviso de servidor MCP. O repetido (mesmo gatilho e mesmo
    /// aviso há menos de [`REPETIDO`]) não dispara nem gasta o limite por minuto do gatilho.
    fn do_mcp(&self, a: &AvisoMcp, agora: Instant) -> Vec<(PathBuf, Disparo)> {
        let dados = a.dados.to_string();
        let mut ds = self.casar(&Evento::Mcp {
            servidor: &a.servidor,
            evento: &a.evento,
            dados: &dados,
        });
        let Ok(mut vistos) = self.mcp_vistos.lock() else {
            return Vec::new();
        };
        vistos.retain(|v| agora.duration_since(v.em) < REPETIDO);
        ds.retain(|(pasta, d)| {
            let novo = AvisoVisto {
                gatilho: format!("{}#{}", pasta.display(), d.gatilho),
                aviso: format!("{} {} {dados}", a.servidor, a.evento),
                em: agora,
            };
            let do_gatilho = || vistos.iter().filter(|v| v.gatilho == novo.gatilho);
            let no_minuto = do_gatilho()
                .filter(|v| agora.duration_since(v.em) < Duration::from_secs(60))
                .count();
            if do_gatilho().any(|v| v.aviso == novo.aviso)
                || no_minuto >= d.max_por_minuto.unwrap_or(1) as usize
            {
                return false;
            }
            vistos.push(novo);
            self.anotar(pasta, d, agora);
            true
        });
        ds
    }

    /// Relê os gatilhos (se `varrer`) e colhe os arquivos que mudaram, fora do laço assíncrono.
    async fn olhar_pastas(self: Arc<Self>, varrer: bool) -> Vec<String> {
        tokio::task::spawn_blocking(move || {
            if varrer {
                self.recarregar(&crate::execucoes_api::aprovadas_do_ambiente());
            }
            self.mudancas(varrer)
        })
        .await
        .unwrap_or_default()
    }

    /// Os disparos de uma batida: os arquivos que mudaram e, uma vez por minuto, o relógio.
    fn da_batida(
        &self,
        mudou: &[String],
        agora: chrono::DateTime<chrono::FixedOffset>,
    ) -> Vec<(PathBuf, Disparo)> {
        let mut ds: Vec<_> = mudou
            .iter()
            .flat_map(|c| self.casar(&Evento::ArquivoMudou { caminho: c }))
            .collect();
        let minuto = agora.format("%Y%m%d%H%M").to_string();
        let novo_minuto = self
            .minuto
            .lock()
            .is_ok_and(|mut visto| std::mem::replace(&mut *visto, minuto.clone()) != minuto);
        if novo_minuto {
            ds.extend(self.casar(&Evento::Minuto(agora)));
        }
        ds
    }

    /// Arquivos que mudaram desde a última colheita, em todas as pastas que têm gatilho de
    /// arquivo (a primeira só prepara). Com `varrer` falso, só os avisos da vigia saem.
    fn mudancas(&self, varrer: bool) -> Vec<String> {
        let Ok(mut ps) = self.projetos.lock() else {
            return Vec::new();
        };
        let mut mudou = Vec::new();
        for p in ps.iter_mut() {
            let olha_arquivo = p.arquivo.as_ref().is_some_and(|a| {
                a.gatilhos
                    .iter()
                    .any(|g| matches!(g.quando, gatilhos::Quando::Arquivo(_)))
            });
            if !olha_arquivo {
                if varrer {
                    p.datas.clear();
                    p.vigia = None;
                    p.aviso_vigia = None;
                    p.ja_vigiou = false;
                }
                continue;
            }
            mudou.extend(p.mudancas(varrer));
        }
        mudou
    }
}

/// Caminho relativo (com `/`) → data de modificação, sem as pastas de [`IGNORAR`].
fn datas_da_pasta(raiz: &Caminho) -> HashMap<String, SystemTime> {
    let mut m = HashMap::new();
    let mut pilha = vec![raiz.to_path_buf()];
    while let Some(d) = pilha.pop() {
        let Ok(es) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in es.flatten() {
            if m.len() >= MAX_ARQUIVOS {
                return m;
            }
            let nome = e.file_name().to_string_lossy().into_owned();
            let Ok(tipo) = e.file_type() else { continue };
            if tipo.is_symlink() {
                continue;
            }
            if tipo.is_dir() {
                if !IGNORAR.contains(&nome.as_str()) {
                    pilha.push(e.path());
                }
            } else if let Ok(t) = e.metadata().and_then(|x| x.modified()) {
                if let Ok(rel) = e.path().strip_prefix(raiz) {
                    m.insert(rel.to_string_lossy().replace('\\', "/"), t);
                }
            }
        }
    }
    m
}

fn dono_local() -> Identidade {
    Identidade {
        tenant: zylos_agente::TENANT_LOCAL.to_string(),
        dono: zylos_agente::DONO_LOCAL.to_string(),
        papeis: vec![Papel::Operador],
    }
}

/// Roda o bot de cada disparo, sem esperar (cada um vira uma execução normal, com aprovação
/// pela caixa quando a ferramenta pede).
fn rodar(st: &ExecucoesState, ds: Vec<(PathBuf, Disparo)>) -> Vec<Value> {
    let mut v = Vec::new();
    for (pasta, d) in ds {
        tracing::info!(gatilho = %d.gatilho, bot = %d.bot, "gatilho disparou");
        v.push(json!({"gatilho": d.gatilho, "bot": d.bot}));
        let st = st.clone();
        let _ = pasta;
        tokio::spawn(async move {
            let quem = dono_local();
            let carga = json!({"tarefa": d.prompt, "sozinho": true});
            if let Err((m, _)) =
                crate::orchestrate_api::rodar_agente(&st, &quem, &d.bot, &carga, 0).await
            {
                tracing::warn!(gatilho = %d.gatilho, "o bot do gatilho falhou: {m}");
            }
        });
    }
    v
}

fn estado() -> &'static Arc<Gatilhos> {
    static G: OnceLock<Arc<Gatilhos>> = OnceLock::new();
    G.get_or_init(Default::default)
}

/// Liga o laço dos gatilhos (arquivo, horário e bot terminou).
pub fn ligar(st: ExecucoesState) {
    if tokio::runtime::Handle::try_current().is_err() {
        return;
    }
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    if CANAL.set(tx).is_err() {
        return;
    }
    let (tx, mut processos) = tokio::sync::mpsc::unbounded_channel();
    fundo::ouvir(tx);
    let (tx_mcp, mut avisos_mcp) = tokio::sync::mpsc::unbounded_channel();
    ouvir_avisos(tx_mcp);
    let g = estado().clone();
    tokio::spawn(async move {
        let mut batida = tokio::time::interval(BATIDA);
        let mut proxima_varredura = Instant::now();
        loop {
            let ds = tokio::select! {
                _ = batida.tick() => {
                    let varrer = Instant::now() >= proxima_varredura;
                    if varrer {
                        proxima_varredura = Instant::now() + INTERVALO;
                    }
                    let mudou = g.clone().olhar_pastas(varrer).await;
                    let ds = g.da_batida(&mudou, chrono::Local::now().fixed_offset());
                    g.filtrar(ds, Instant::now())
                }
                Some(aviso) = processos.recv() => {
                    g.filtrar(g.do_processo(&aviso), Instant::now())
                }
                Some((bot, resultado)) = rx.recv() => {
                    let ev = Evento::BotTerminou { bot: &bot, resultado: &resultado };
                    g.filtrar(g.casar(&ev), Instant::now())
                }
                Some(aviso) = avisos_mcp.recv() => g.do_mcp(&aviso, Instant::now()),
            };
            rodar(&st, ds);
        }
    });
}

pub fn router() -> Router<ExecucoesState> {
    Router::new()
        .route(
            "/gatilhos",
            get(get_gatilhos).put(put_gatilho).delete(del_gatilho),
        )
        .route("/gatilhos/webhook/:id/:segredo", post(post_webhook))
        .route("/gatilhos/github", post(post_github))
}

fn sem_permissao() -> Response {
    (
        StatusCode::FORBIDDEN,
        Json(json!({"erro": "só quem administra a instalação vê os gatilhos"})),
    )
        .into_response()
}

/// Um gatilho com hora marcada ou periódico, para a agenda do projeto.
pub(crate) struct Agendado {
    pub id: String,
    pub bot: String,
    /// A próxima hora; `None` no batimento, que não tem hora exata.
    pub quando: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub repete: String,
}

/// Os gatilhos ligados de horário e de batimento das `pastas`, entre as aprovadas da instalação.
pub(crate) fn agendados(pastas: &[PathBuf]) -> Vec<Agendado> {
    let real = |p: &PathBuf| std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
    let pastas: Vec<PathBuf> = pastas.iter().map(real).collect();
    let agora = chrono::Local::now().fixed_offset();
    let g = estado();
    g.recarregar(&crate::execucoes_api::aprovadas_do_ambiente());
    let ps = g.projetos.lock().unwrap_or_else(|e| e.into_inner());
    let mut saida = Vec::new();
    for p in ps.iter().filter(|p| pastas.contains(&real(&p.pasta))) {
        let Some(arq) = &p.arquivo else { continue };
        for gatilho in arq.gatilhos.iter().filter(|g| g.ligado) {
            let (quando, repete) = match &gatilho.quando {
                gatilhos::Quando::Horario(cron) => {
                    (gatilhos::proximo_horario(arq, gatilho, agora), cron.clone())
                }
                gatilhos::Quando::Batimento(n) => (None, format!("a cada {n} min")),
                _ => continue,
            };
            saida.push(Agendado {
                id: gatilho.id.clone(),
                bot: gatilho.bot.clone(),
                quando,
                repete,
            });
        }
    }
    saida
}

async fn get_gatilhos(quem: Identidade) -> Response {
    if !quem.administra_a_instalacao() {
        return sem_permissao();
    }
    let g = estado();
    g.recarregar(&crate::execucoes_api::aprovadas_do_ambiente());
    let segredo = g.segredo().unwrap_or_default();
    let segredo_github = g.segredo_github().unwrap_or_default();
    let ps = g.projetos.lock().map(|ps| {
        ps.iter()
            .map(|p| {
                json!({
                    "pasta": p.pasta.display().to_string(),
                    "versao": ler_arquivo(&p.pasta).map(|t| versao(&t)).unwrap_or_default(),
                    "gatilhos": p.arquivo.as_ref().map(|a| {
                        a.gatilhos.iter().map(|x| g.gatilho_na_tela(&p.pasta, a, x)).collect::<Vec<_>>()
                    }),
                    "problemas": p.todos_os_problemas(),
                })
            })
            .collect::<Vec<_>>()
    });
    Json(json!({
        "projetos": ps.unwrap_or_default(),
        "webhook": format!("/api/v1/gatilhos/webhook/<id>/{segredo}"),
        "github": {
            "caminho": "/api/v1/gatilhos/github",
            "segredo": segredo_github,
        },
    }))
    .into_response()
}

/// O texto do `gatilhos.toml` da pasta (vazio se o arquivo não existe).
fn ler_arquivo(pasta: &Caminho) -> std::io::Result<String> {
    match std::fs::read_to_string(pasta.join(gatilhos::CAMINHO)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        r => r,
    }
}

/// O que identifica o texto que a tela leu: o sha256, ou vazio sem arquivo.
fn versao(texto: &str) -> String {
    use sha2::{Digest, Sha256};
    if texto.is_empty() {
        return String::new();
    }
    hex::encode(Sha256::digest(texto.as_bytes()))
}

fn confere(segredo: &str) -> bool {
    estado()
        .segredo()
        .is_some_and(|s| gatilhos::segredo_confere(&s, segredo))
}

#[derive(serde::Deserialize)]
struct PedidoSalvar {
    pasta: String,
    versao: String,
    /// O id que o gatilho tinha; ausente = gatilho novo.
    antigo: Option<String>,
    gatilho: gatilhos::Gatilho,
}

#[derive(serde::Deserialize)]
struct PedidoApagar {
    pasta: String,
    versao: String,
    id: String,
}

type ErroEdicao = (StatusCode, String);

/// Edita o `gatilhos.toml` de uma pasta aprovada, se ele ainda for o que a tela leu, e devolve
/// a versão nova.
fn editar_arquivo(
    g: &Gatilhos,
    pasta: &str,
    lida: &str,
    mudar: impl FnOnce(&str) -> Result<String, Vec<String>>,
) -> Result<String, ErroEdicao> {
    let interno = |e: String| (StatusCode::INTERNAL_SERVER_ERROR, e);
    let pasta = crate::execucoes_api::aprovadas_do_ambiente()
        .into_iter()
        .find(|p| p.display().to_string() == pasta)
        .ok_or((
            StatusCode::NOT_FOUND,
            "a pasta não está entre as aprovadas".to_string(),
        ))?;
    let mut projetos = g.projetos.lock().unwrap_or_else(|e| e.into_inner());
    let texto = ler_arquivo(&pasta).map_err(|e| interno(e.to_string()))?;
    if versao(&texto) != lida {
        return Err((
            StatusCode::CONFLICT,
            "o arquivo mudou desde que a tela abriu; confira e salve de novo".into(),
        ));
    }
    let novo = mudar(&texto).map_err(|p| (StatusCode::UNPROCESSABLE_ENTITY, p.join("; ")))?;
    let arq = pasta.join(gatilhos::CAMINHO);
    if let Some(pai) = arq.parent() {
        std::fs::create_dir_all(pai).map_err(|e| interno(e.to_string()))?;
    }
    zylos_pensar::escrita_segura::gravar_atomico(&arq, novo.as_bytes(), 3)
        .map_err(|e| interno(e.to_string()))?;
    // A data sozinha não basta: duas gravações podem cair no mesmo instante do relógio.
    if let Some(p) = projetos.iter_mut().find(|p| p.pasta == pasta) {
        p.lido_em = None;
    }
    Ok(versao(&novo))
}

/// Roda a edição fora do laço do servidor e monta a resposta. `detail` é o que a tela mostra.
async fn responder_edicao(
    quem: Identidade,
    editar: impl FnOnce(&Gatilhos) -> Result<String, ErroEdicao> + Send + 'static,
) -> Response {
    if !quem.administra_a_instalacao() {
        return sem_permissao();
    }
    let g = estado().clone();
    let r = tokio::task::spawn_blocking(move || editar(&g))
        .await
        .unwrap_or_else(|e| Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())));
    match r {
        Ok(versao) => Json(json!({ "versao": versao })).into_response(),
        Err((status, erro)) => {
            (status, Json(json!({ "erro": erro, "detail": erro }))).into_response()
        }
    }
}

async fn put_gatilho(quem: Identidade, Json(p): Json<PedidoSalvar>) -> Response {
    responder_edicao(quem, move |g| {
        editar_arquivo(g, &p.pasta, &p.versao, |t| {
            gatilhos_editar::salvar(t, p.antigo.as_deref(), &p.gatilho)
        })
    })
    .await
}

async fn del_gatilho(quem: Identidade, Json(p): Json<PedidoApagar>) -> Response {
    responder_edicao(quem, move |g| {
        editar_arquivo(g, &p.pasta, &p.versao, |t| {
            gatilhos_editar::apagar(t, &p.id)
        })
    })
    .await
}

async fn post_webhook(
    State(st): State<ExecucoesState>,
    Path((id, segredo)): Path<(String, String)>,
    corpo: String,
) -> Response {
    if !confere(&segredo) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let g = estado();
    g.recarregar(&crate::execucoes_api::aprovadas_do_ambiente());
    let ds = g.casar(&Evento::Webhook {
        id: &id,
        corpo: &corpo,
    });
    if ds.is_empty() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let ds = g.filtrar(ds, Instant::now());
    let v = rodar(&st, ds);
    (StatusCode::ACCEPTED, Json(json!({"disparos": v}))).into_response()
}

async fn post_github(State(st): State<ExecucoesState>, cab: HeaderMap, corpo: Bytes) -> Response {
    let g = estado();
    let assinado = cab
        .get("x-hub-signature-256")
        .and_then(|v| v.to_str().ok())
        .zip(g.segredo_github())
        .is_some_and(|(a, segredo)| crate::soar_api::assinatura_confere(&segredo, &corpo, a));
    if !assinado {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"erro": "assinatura do GitHub ausente ou errada"})),
        )
            .into_response();
    }
    let evento = cab
        .get("x-github-event")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    if evento.is_empty() {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"erro": "falta o cabeçalho X-GitHub-Event"})),
        )
            .into_response();
    }
    if evento == "ping" {
        return Json(json!({ "ok": true })).into_response();
    }
    let Ok(carga) = serde_json::from_slice::<Value>(&corpo) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"erro": "JSON inválido: escolha Content type application/json no webhook do GitHub"})),
        )
            .into_response();
    };
    let entrega = cab
        .get("x-github-delivery")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    if g.entrega_repetida(entrega) {
        return Json(json!({ "disparos": [], "repetido": true })).into_response();
    }
    let acao = carga["action"].as_str().map(str::to_string);
    g.recarregar(&crate::execucoes_api::aprovadas_do_ambiente());
    let ds = g.casar(&Evento::Github {
        evento: &evento,
        acao: acao.as_deref(),
        carga: &carga,
    });
    let ds = g.filtrar(ds, Instant::now());
    let v = rodar(&st, ds);
    (StatusCode::ACCEPTED, Json(json!({"disparos": v}))).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pausa_minima_segura_a_rajada() {
        let g = Gatilhos::default();
        let d = || {
            (
                PathBuf::from("/p"),
                Disparo {
                    gatilho: "g".into(),
                    bot: "b".into(),
                    prompt: "x".into(),
                    max_por_minuto: None,
                },
            )
        };
        let t = Instant::now();
        assert_eq!(g.filtrar(vec![d(), d()], t).len(), 1);
        assert!(g.filtrar(vec![d()], t + Duration::from_secs(5)).is_empty());
        assert_eq!(g.filtrar(vec![d()], t + PAUSA_MINIMA).len(), 1);
    }

    /// O "de tempos em tempos" sai uma vez no minuto certo e fica quieto nos outros.
    #[test]
    fn batimento_dispara_no_minuto_certo() {
        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(t.path().join(".zylos")).unwrap();
        std::fs::write(
            t.path().join(gatilhos::CAMINHO),
            "[[gatilho]]\nid = \"ronda\"\nquando = { batimento = 30 }\nbot = \"b\"\nprompt = \"Olhe tudo\"\n",
        )
        .unwrap();
        let g = Gatilhos::default();
        g.recarregar(&[t.path().to_path_buf()]);
        let as_ = |hora: &str| {
            let quando = format!("2026-12-26T{hora}-03:00");
            let quando = chrono::DateTime::parse_from_rfc3339(&quando).unwrap();
            g.da_batida(&[], quando).len()
        };
        assert_eq!(as_("10:29:59"), 0);
        assert_eq!(as_("10:30:00"), 1);
        assert_eq!(as_("10:30:01"), 0);
        assert_eq!(as_("10:31:00"), 0);
        assert_eq!(as_("11:00:00"), 1);
    }

    /// F79.15: o mesmo aviso acorda uma vez só; avisos diferentes respeitam o limite por minuto.
    #[test]
    fn aviso_de_servidor_mcp_acorda_uma_vez() {
        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(t.path().join(".zylos")).unwrap();
        std::fs::write(
            t.path().join(gatilhos::CAMINHO),
            "[[gatilho]]\nid = \"novo\"\nquando = { mcp = { servidor = \"caixa\", evento = \"resources/updated\" } }\nbot = \"b\"\nprompt = \"{dados}\"\n",
        )
        .unwrap();
        let g = Gatilhos::default();
        g.recarregar(&[t.path().to_path_buf()]);
        let aviso = |n: u32| AvisoMcp {
            servidor: "caixa".into(),
            evento: "resources/updated".into(),
            dados: json!({"uri": format!("caixa://{n}")}),
        };
        let t0 = Instant::now();
        assert_eq!(g.do_mcp(&aviso(1), t0).len(), 1);
        assert!(g.do_mcp(&aviso(1), t0).is_empty());
        assert_eq!(g.do_mcp(&aviso(2), t0).len(), 1);
        assert!(g.do_mcp(&aviso(3), t0).is_empty(), "limite de 2 por minuto");
        let depois = t0 + Duration::from_secs(61);
        assert_eq!(g.do_mcp(&aviso(3), depois).len(), 1);
        assert!(g.do_mcp(&aviso(1), depois).is_empty(), "ainda repetido");
        assert_eq!(g.do_mcp(&aviso(1), t0 + REPETIDO).len(), 1);
    }

    /// F78.13: o texto combinado acorda uma vez só por processo, e parar de propósito não acorda.
    #[tokio::test]
    async fn comando_em_segundo_plano_acorda_uma_vez() {
        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(t.path().join(".zylos")).unwrap();
        std::fs::write(
            t.path().join(gatilhos::CAMINHO),
            "[[gatilho]]\nid = \"no-ar\"\nquando = { processo_escreveu = { comando = \"servidor\", texto = \"pronto\" } }\nbot = \"b\"\nprompt = \"{linha}\"\n\
             [[gatilho]]\nid = \"fim\"\nquando = { processo_terminou = \"servidor\" }\nbot = \"b\"\nprompt = \"{resultado}\"\n",
        )
        .unwrap();
        let g = Gatilhos::default();
        g.recarregar(&[t.path().to_path_buf()]);

        let mut c = tokio::process::Command::new("git");
        c.arg("--version");
        let ctx = zylos_ferramentas::Contexto {
            id_execucao: "gatilho-processo".into(),
            ..Default::default()
        };
        let processo = fundo::iniciar(c, "servidor", &ctx, Duration::from_secs(30)).unwrap();
        assert!(processo.esperar(Duration::from_secs(30)).await);
        let fim = processo.fim().unwrap();
        let quantos = |fato: fundo::Fato| {
            let processo = processo.clone();
            g.do_processo(&fundo::Aviso { processo, fato }).len()
        };
        assert_eq!(quantos(fundo::Fato::Escreveu("compilando".into())), 0);
        assert_eq!(quantos(fundo::Fato::Escreveu("pronto".into())), 1);
        assert_eq!(quantos(fundo::Fato::Escreveu("pronto de novo".into())), 0);
        assert_eq!(quantos(fundo::Fato::Terminou(fim.clone())), 1);
        let parado = fundo::Fim {
            como: "parado",
            ..fim
        };
        assert_eq!(quantos(fundo::Fato::Terminou(parado)), 0);
    }

    #[test]
    fn varredura_ve_mudanca_e_ignora_target() {
        let t = tempfile::tempdir().unwrap();
        let raiz = t.path().to_path_buf();
        std::fs::create_dir_all(raiz.join(".zylos")).unwrap();
        std::fs::create_dir_all(raiz.join("src")).unwrap();
        std::fs::create_dir_all(raiz.join("target")).unwrap();
        std::fs::write(
            raiz.join(gatilhos::CAMINHO),
            "[[gatilho]]\nid = \"rs\"\nquando = { arquivo = \"src/**/*.rs\" }\nbot = \"revisor\"\nprompt = \"mudou {arquivo}\"\n",
        )
        .unwrap();
        std::fs::write(raiz.join("src/a.rs"), "fn a() {}").unwrap();
        let g = Gatilhos::default();
        g.recarregar(std::slice::from_ref(&raiz));
        assert!(g.mudancas(true).is_empty(), "a primeira varredura só anota");
        // Data diferente sem depender do relógio do sistema de arquivos.
        let f = std::fs::File::options()
            .write(true)
            .open(raiz.join("src/a.rs"))
            .unwrap();
        f.set_modified(SystemTime::now() + Duration::from_secs(60))
            .unwrap();
        std::fs::write(raiz.join("target/b.rs"), "x").unwrap();
        let m = esperar_mudancas(&g);
        assert_eq!(m, vec!["src/a.rs".to_string()]);
        let ds = g.casar(&Evento::ArquivoMudou { caminho: &m[0] });
        assert_eq!(ds.len(), 1);
        assert_eq!(ds[0].1.bot, "revisor");
        assert!(ds[0].1.prompt.contains("src/a.rs"));
    }

    /// Colhe até aparecer alguma mudança (os avisos do sistema chegam em outra thread).
    fn esperar_mudancas(g: &Gatilhos) -> Vec<String> {
        let fim = Instant::now() + Duration::from_secs(5);
        while Instant::now() < fim {
            std::thread::sleep(Duration::from_millis(150));
            let m = g.mudancas(true);
            if !m.is_empty() {
                std::thread::sleep(Duration::from_millis(300));
                let mut m = m;
                m.extend(g.mudancas(true));
                m.sort();
                m.dedup();
                return m;
            }
        }
        Vec::new()
    }

    fn projeto_com_gatilho_rs() -> (tempfile::TempDir, PathBuf, Gatilhos) {
        let t = tempfile::tempdir().unwrap();
        let raiz = t.path().join("proj");
        std::fs::create_dir_all(raiz.join(".zylos")).unwrap();
        std::fs::create_dir_all(raiz.join("src")).unwrap();
        std::fs::write(
            raiz.join(gatilhos::CAMINHO),
            "[[gatilho]]\nid = \"rs\"\nquando = { arquivo = \"src/**/*.rs\" }\nbot = \"revisor\"\nprompt = \"mudou {arquivo}\"\n",
        )
        .unwrap();
        let g = Gatilhos::default();
        g.recarregar(std::slice::from_ref(&raiz));
        assert!(g.mudancas(true).is_empty(), "a primeira vez só prepara");
        (t, raiz, g)
    }

    /// Defeito 350: o segredo ia para a casa da pessoa mesmo com a pasta de dados em outro lugar.
    #[test]
    fn segredo_fica_na_pasta_de_dados() {
        let com = |vars: &'static [(&str, &str)]| {
            Gatilhos::pasta_dados(&|k| {
                vars.iter()
                    .find(|(n, _)| *n == k)
                    .map(|(_, v)| v.to_string())
            })
        };
        let casa = PathBuf::from("/casa").join(".zylos").join("gatilhos");
        assert_eq!(com(&[("HOME", "/casa")]), casa);
        assert_eq!(
            com(&[("HOME", "/casa"), ("ZYLOS_DADOS", "/teste")]),
            PathBuf::from("/teste").join("gatilhos")
        );
        assert_eq!(
            com(&[("ZYLOS_GATILHOS_DIR", "/x"), ("ZYLOS_DADOS", "/teste")]),
            PathBuf::from("/x")
        );
    }

    /// Aceite do 59.6: um checkout que toca 200 arquivos dispara o gatilho uma vez só.
    #[test]
    fn rajada_de_200_arquivos_dispara_uma_vez() {
        let (_t, raiz, g) = projeto_com_gatilho_rs();
        for i in 0..200 {
            std::fs::write(raiz.join(format!("src/m{i}.rs")), "fn x() {}").unwrap();
        }
        let m = esperar_mudancas(&g);
        assert!(m.len() > 1, "{m:?}");
        let ds: Vec<_> = m
            .iter()
            .flat_map(|c| g.casar(&Evento::ArquivoMudou { caminho: c }))
            .collect();
        assert_eq!(g.filtrar(ds, Instant::now()).len(), 1);
    }

    /// Aceite do 59.6: a pasta apagada e recriada volta a ser vigiada.
    #[test]
    fn pasta_recriada_volta_a_disparar() {
        let (_t, raiz, g) = projeto_com_gatilho_rs();
        let gatilho = std::fs::read(raiz.join(gatilhos::CAMINHO)).unwrap();
        std::fs::remove_dir_all(&raiz).unwrap();
        assert!(g.mudancas(true).is_empty());
        std::fs::create_dir_all(raiz.join(".zylos")).unwrap();
        std::fs::create_dir_all(raiz.join("src")).unwrap();
        std::fs::write(raiz.join(gatilhos::CAMINHO), gatilho).unwrap();
        std::fs::write(raiz.join("src/a.rs"), "fn a() {}").unwrap();
        let m = g.mudancas(true);
        assert!(
            m.contains(&"src/a.rs".to_string()),
            "o que veio junto com a pasta conta: {m:?}"
        );
        std::fs::write(raiz.join("src/b.rs"), "fn b() {}").unwrap();
        // No Windows o aviso de criação do a.rs pode chegar de novo pelo
        // vigia novo; o que importa é que o b.rs, escrito depois, dispara.
        let m = esperar_mudancas(&g);
        assert!(m.contains(&"src/b.rs".to_string()), "{m:?}");
    }

    #[test]
    fn arquivo_com_problema_nao_dispara_e_aparece() {
        let t = tempfile::tempdir().unwrap();
        let raiz = t.path().to_path_buf();
        std::fs::create_dir_all(raiz.join(".zylos")).unwrap();
        std::fs::write(raiz.join(gatilhos::CAMINHO), "[[gatilho]]\nid = \"\"\n").unwrap();
        let g = Gatilhos::default();
        g.recarregar(std::slice::from_ref(&raiz));
        let ps = g.projetos.lock().unwrap();
        assert!(ps[0].arquivo.is_none());
        assert!(!ps[0].problemas.is_empty());
    }
}
