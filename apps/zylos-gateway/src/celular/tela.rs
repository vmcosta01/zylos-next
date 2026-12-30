//! F95: a tela do PC no celular. Permissão por aparelho, uma sessão por vez com prazo, o
//! stream dos quadros e a entrega das ações às [`Maos`]. O log de auditoria guarda aparelho,
//! modo, começo, fim e motivo; nunca o que foi digitado nem onde o mouse passou.
//! Contratos em `docs/f95-pc-no-celular/CONTRATOS.md`.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use axum::body::{Body, Bytes};
use axum::extract::{Extension, Query, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::Notify;
use tokio::task::spawn_blocking;
use zylos_tela::{mensagem, quadro::Comparador, ritmo::Ritmo, RgbaImage};

use super::maos::{agir_sem_pressa, Acao, Falha, Maos};
use super::video::{Compressor, Video};
use crate::relay_api::{AparelhoAtivo, RelayState};
use crate::remote_input::InjetorEntrada;

pub const TIPO_DO_STREAM: &str = "application/x-zylos-tela";

/// Teto do texto copiado, em caracteres, nos dois sentidos.
const COPIADO_TETO: usize = 100_000;
const MINUTOS_PADRAO: u32 = 15;
const MINUTOS_TETO: u32 = 30;
const VAZIA_A_CADA: Duration = Duration::from_secs(2);
const ESTADO_A_CADA: Duration = Duration::from_secs(10);
const DEPOIS_DE_FALHA: Duration = Duration::from_millis(500);
/// Sessão sem ninguém lendo o stream por este tempo acaba: o app fechou ou perdeu a rede.
const SEM_STREAM: Duration = Duration::from_secs(60);
/// Espera entre quadros de vídeo com a tela mudando.
const QUADRO_DE_VIDEO: Duration = Duration::from_millis(33);
const VIGIA: Duration = Duration::from_millis(500);

/// O que o dono deixou o aparelho fazer com a tela, do menor para o maior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Permissao {
    Nenhuma,
    Ver,
    Mexer,
}

impl Permissao {
    pub fn texto(self) -> &'static str {
        match self {
            Self::Nenhuma => "nenhuma",
            Self::Ver => "ver",
            Self::Mexer => "mexer",
        }
    }

    pub fn do_texto(texto: &str) -> Option<Self> {
        match texto {
            "nenhuma" => Some(Self::Nenhuma),
            "ver" => Some(Self::Ver),
            "mexer" => Some(Self::Mexer),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modo {
    Ver,
    Mexer,
}

impl Modo {
    pub fn texto(self) -> &'static str {
        match self {
            Self::Ver => "ver",
            Self::Mexer => "mexer",
        }
    }
}

/// De onde vêm as fotos da tela e quem mexe nela. Os testes trocam por um PC de mentira.
pub trait Computador: Send + Sync {
    fn fotografar(&self) -> Result<RgbaImage, String>;
    /// Onde o mouse está, de 0 a 1.
    fn cursor(&self) -> Option<(f64, f64)>;
    fn maos(&self) -> Result<Maos, String>;
    /// O texto copiado no PC; vazio se o que está copiado não é texto.
    fn copiado(&self) -> Result<String, String>;
    fn copiar(&self, texto: &str) -> Result<(), String>;
    /// Quem comprime a tela em vídeo; erro num PC que só manda JPEG.
    fn compressor(
        &self,
        _largura: u32,
        _altura: u32,
        _bits: u32,
    ) -> Result<Box<dyn Compressor>, String> {
        Err("este PC não comprime vídeo".into())
    }
}

/// O computador onde o gateway roda. O injetor só é criado quando alguém abre a tela.
#[derive(Default)]
pub struct EsteComputador {
    injetor: std::sync::OnceLock<Result<Arc<dyn InjetorEntrada>, String>>,
}

impl EsteComputador {
    fn injetor(&self) -> &Result<Arc<dyn InjetorEntrada>, String> {
        self.injetor.get_or_init(|| {
            #[cfg(feature = "input-injection")]
            {
                crate::remote_input::InjetorReal::novo()
                    .map(|i| Arc::new(i) as Arc<dyn InjetorEntrada>)
            }
            #[cfg(not(feature = "input-injection"))]
            {
                Err("esta versão do zylos não mexe no mouse".into())
            }
        })
    }
}

impl Computador for EsteComputador {
    fn fotografar(&self) -> Result<RgbaImage, String> {
        zylos_computer_view::session::capture_primary_monitor()
    }

    fn cursor(&self) -> Option<(f64, f64)> {
        self.injetor().as_ref().ok()?.posicao_na_tela()
    }

    fn maos(&self) -> Result<Maos, String> {
        let injetor = self.injetor().clone()?;
        Ok(Maos::nova(
            injetor,
            Arc::new(crate::sala_controle::MonitorPrimario),
        ))
    }

    #[cfg(windows)]
    fn compressor(
        &self,
        largura: u32,
        altura: u32,
        bits: u32,
    ) -> Result<Box<dyn Compressor>, String> {
        let placa = zylos_tela::placa::Placa::abrir(largura, altura, bits)?;
        tracing::info!(
            na_placa = placa.na_placa(),
            largura,
            altura,
            "tela do PC: em vídeo"
        );
        Ok(Box::new(placa))
    }

    #[cfg(feature = "input-injection")]
    fn copiado(&self) -> Result<String, String> {
        match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
            Err(arboard::Error::ContentNotAvailable) => Ok(String::new()),
            outro => outro.map_err(|e| e.to_string()),
        }
    }

    #[cfg(feature = "input-injection")]
    fn copiar(&self, texto: &str) -> Result<(), String> {
        arboard::Clipboard::new()
            .and_then(|mut c| c.set_text(texto))
            .map_err(|e| e.to_string())
    }

    #[cfg(not(feature = "input-injection"))]
    fn copiado(&self) -> Result<String, String> {
        Err("esta versão do zylos não lê o texto copiado".into())
    }

    #[cfg(not(feature = "input-injection"))]
    fn copiar(&self, _: &str) -> Result<(), String> {
        Err("esta versão do zylos não muda o texto copiado".into())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recusa {
    Ocupada,
    Encerrada,
    SemMaos,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Aberta {
    pub sessao: String,
    pub modo: Modo,
    pub segundos: u64,
}

/// Quem está com a tela aberta, para o PC mostrar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Situacao {
    pub aparelho: String,
    pub nome: String,
    pub modo: Modo,
    pub segundos: u64,
}

struct Sessao {
    id: String,
    aparelho: String,
    nome: String,
    modo: Modo,
    fim: Instant,
    ritmo: Ritmo,
    maos: Option<Arc<Mutex<Maos>>>,
    ultima_acao: Instant,
    /// Número do stream atual: o mais novo tira a vez do anterior.
    stream: u32,
    /// Desde quando ninguém lê o stream; `None` com um aberto.
    sem_stream: Option<Instant>,
}

impl Sessao {
    fn segundos(&self, agora: Instant) -> u64 {
        self.fim.saturating_duration_since(agora).as_secs()
    }

    fn largar(&mut self) {
        if let Some(maos) = self.maos.take() {
            travar(&maos).encerrar();
        }
    }
}

#[derive(Default)]
struct Estado {
    sessao: Option<Sessao>,
    /// A última que acabou e por quê, para o stream dela dizer ao app.
    encerrada: Option<(String, &'static str)>,
}

impl Estado {
    fn encerrar(&mut self, motivo: &'static str) {
        if let Some(mut s) = self.sessao.take() {
            s.largar();
            tracing::info!(target: "auditoria", aparelho = %s.aparelho, modo = s.modo.texto(), motivo, "tela do PC: sessão encerrada");
            self.encerrada = Some((s.id, motivo));
        }
    }

    /// A sessão pedida, se ainda vale e é deste aparelho.
    fn valida(
        &mut self,
        sessao: &str,
        aparelho: &str,
        agora: Instant,
    ) -> Result<&mut Sessao, Recusa> {
        if self.sessao.as_ref().is_some_and(|s| agora >= s.fim) {
            self.encerrar("prazo");
        }
        self.sessao
            .as_mut()
            .filter(|s| s.id == sessao && s.aparelho == aparelho)
            .ok_or(Recusa::Encerrada)
    }
}

pub struct TelaDoPc {
    computador: Mutex<Arc<dyn Computador>>,
    estado: Mutex<Estado>,
    mudou: Notify,
}

impl Default for TelaDoPc {
    fn default() -> Self {
        Self::nova(Arc::new(EsteComputador::default()))
    }
}

/// O que o stream faz nesta volta.
struct Volta {
    modo: Modo,
    segundos: u64,
    pode_enviar: bool,
    qualidade: u8,
    intervalo: Duration,
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// O relógio do tokio, para os testes andarem com o tempo.
fn agora() -> Instant {
    tokio::time::Instant::now().into_std()
}

impl TelaDoPc {
    fn computador(&self) -> Arc<dyn Computador> {
        travar(&self.computador).clone()
    }

    /// Troca o computador mostrado; o teste do app no Android simulado põe um de mentira.
    pub fn trocar_computador(&self, computador: Arc<dyn Computador>) {
        *travar(&self.computador) = computador;
    }

    pub fn nova(computador: Arc<dyn Computador>) -> Self {
        Self {
            computador: Mutex::new(computador),
            estado: Mutex::default(),
            mudou: Notify::new(),
        }
    }

    /// Abre a sessão. O mesmo aparelho troca a dele; outro aparelho espera a atual acabar.
    pub fn abrir(
        &self,
        aparelho: &str,
        nome: &str,
        modo: Modo,
        minutos: Option<u32>,
        agora: Instant,
    ) -> Result<Aberta, Recusa> {
        let maos = match modo {
            Modo::Ver => None,
            Modo::Mexer => Some(self.computador().maos().map_err(|erro| {
                tracing::warn!(%erro, "tela do PC: sem controle do mouse");
                Recusa::SemMaos
            })?),
        };
        let mut bytes = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut bytes);
        let id: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let prazo = minutos.unwrap_or(MINUTOS_PADRAO).clamp(1, MINUTOS_TETO);
        let prazo = Duration::from_secs(u64::from(prazo) * 60);

        let mut estado = travar(&self.estado);
        match &estado.sessao {
            Some(s) if agora >= s.fim => estado.encerrar("prazo"),
            Some(s) if s.aparelho != aparelho => return Err(Recusa::Ocupada),
            Some(_) => estado.encerrar("aberta de novo"),
            None => {}
        }
        tracing::info!(target: "auditoria", %aparelho, modo = modo.texto(), segundos = prazo.as_secs(), "tela do PC: sessão aberta");
        estado.sessao = Some(Sessao {
            id: id.clone(),
            aparelho: aparelho.into(),
            nome: nome.into(),
            modo,
            fim: agora + prazo,
            ritmo: Ritmo::novo(),
            maos: maos.map(|m| Arc::new(Mutex::new(m))),
            ultima_acao: agora,
            stream: 0,
            sem_stream: Some(agora),
        });
        self.mudou.notify_waiters();
        Ok(Aberta {
            sessao: id,
            modo,
            segundos: prazo.as_secs(),
        })
    }

    pub fn conferir(
        &self,
        sessao: &str,
        aparelho: &str,
        agora: Instant,
    ) -> Result<(Modo, u64), Recusa> {
        let mut estado = travar(&self.estado);
        let s = estado.valida(sessao, aparelho, agora)?;
        Ok((s.modo, s.segundos(agora)))
    }

    /// O app desenhou até o quadro `numero`.
    fn visto(&self, sessao: &str, aparelho: &str, numero: u32, agora: Instant) {
        if let Ok(s) = travar(&self.estado).valida(sessao, aparelho, agora) {
            s.ritmo.visto(numero, agora);
        }
        self.mudou.notify_waiters();
    }

    /// As mãos da sessão no modo `mexer`; marca a hora, para a captura voltar ao ritmo cheio.
    fn maos_para_agir(
        &self,
        sessao: &str,
        aparelho: &str,
        agora: Instant,
    ) -> Result<Option<Arc<Mutex<Maos>>>, Recusa> {
        let mut estado = travar(&self.estado);
        let s = estado.valida(sessao, aparelho, agora)?;
        s.ultima_acao = agora;
        Ok(s.maos.clone())
    }

    /// Tira o controle desta sessão; ela continua vendo.
    fn so_ver(&self, sessao: &str, motivo: &'static str) {
        if let Some(s) = travar(&self.estado)
            .sessao
            .as_mut()
            .filter(|s| s.id == sessao && s.modo == Modo::Mexer)
        {
            s.largar();
            s.modo = Modo::Ver;
            tracing::info!(target: "auditoria", aparelho = %s.aparelho, motivo, "tela do PC: passou a só ver");
        }
        self.mudou.notify_waiters();
    }

    pub fn parar(&self, motivo: &'static str) {
        travar(&self.estado).encerrar(motivo);
        self.mudou.notify_waiters();
    }

    pub fn parar_aparelho(&self, aparelho: &str, motivo: &'static str) {
        let mut estado = travar(&self.estado);
        if estado
            .sessao
            .as_ref()
            .is_some_and(|s| s.aparelho == aparelho)
        {
            estado.encerrar(motivo);
        }
        drop(estado);
        self.mudou.notify_waiters();
    }

    pub fn situacao(&self) -> Option<Situacao> {
        let agora = agora();
        let estado = travar(&self.estado);
        let s = estado.sessao.as_ref().filter(|s| agora < s.fim)?;
        Some(Situacao {
            aparelho: s.aparelho.clone(),
            nome: s.nome.clone(),
            modo: s.modo,
            segundos: s.segundos(agora),
        })
    }

    /// Cuida do que não depende do app: prazo, app que sumiu, tecla esquecida e o dono
    /// mexendo no mouse. `false` quando a sessão acabou.
    fn vigiar(&self, sessao: &str, agora: Instant) -> bool {
        let maos = {
            let mut estado = travar(&self.estado);
            let Some(s) = estado.sessao.as_ref().filter(|s| s.id == sessao) else {
                return false;
            };
            let fim = if agora >= s.fim {
                Some("prazo")
            } else if s
                .sem_stream
                .is_some_and(|t| agora.saturating_duration_since(t) >= SEM_STREAM)
            {
                Some("o app saiu")
            } else {
                None
            };
            if let Some(motivo) = fim {
                estado.encerrar(motivo);
                drop(estado);
                self.mudou.notify_waiters();
                return false;
            }
            s.maos.clone()
        };
        let mexeu = maos.is_some_and(|m| {
            let mut m = travar(&m);
            if m.parada_demais(agora) {
                m.soltar_tudo();
            }
            m.dono_mexeu()
        });
        if mexeu {
            self.so_ver(sessao, "o dono mexeu no mouse");
        }
        true
    }

    /// Um stream novo desta sessão: tira a vez do anterior e recomeça a regulagem.
    fn entrar(&self, sessao: &str, aparelho: &str, agora: Instant) -> Result<u32, Recusa> {
        let mut estado = travar(&self.estado);
        let s = estado.valida(sessao, aparelho, agora)?;
        s.stream += 1;
        s.sem_stream = None;
        s.ritmo = Ritmo::novo();
        let vez = s.stream;
        drop(estado);
        self.mudou.notify_waiters();
        Ok(vez)
    }

    fn volta(
        &self,
        sessao: &str,
        aparelho: &str,
        vez: u32,
        mudou: Instant,
        agora: Instant,
    ) -> Result<Volta, &'static str> {
        let mut estado = travar(&self.estado);
        let Ok(s) = estado.valida(sessao, aparelho, agora) else {
            return Err(match &estado.encerrada {
                Some((id, motivo)) if id == sessao => motivo,
                _ => "encerrada",
            });
        };
        if s.stream != vez {
            return Err("aberta de novo");
        }
        let parada = agora.saturating_duration_since(mudou.max(s.ultima_acao));
        Ok(Volta {
            modo: s.modo,
            segundos: s.segundos(agora),
            pode_enviar: s.ritmo.pode_enviar(),
            qualidade: s.ritmo.qualidade(),
            intervalo: s.ritmo.intervalo(parada),
        })
    }

    fn enviado(&self, sessao: &str, vez: u32, numero: u32) {
        let agora = agora();
        if let Some(s) = travar(&self.estado)
            .sessao
            .as_mut()
            .filter(|s| s.id == sessao && s.stream == vez)
        {
            s.ritmo.enviado(numero, agora);
        }
    }
}

/// Avisa que o stream fechou, também quando o app some no meio.
struct Saida {
    tela: Arc<TelaDoPc>,
    sessao: String,
    vez: u32,
}

impl Drop for Saida {
    fn drop(&mut self) {
        if let Some(s) = travar(&self.tela.estado)
            .sessao
            .as_mut()
            .filter(|s| s.id == self.sessao && s.stream == self.vez)
        {
            s.sem_stream = Some(agora());
        }
    }
}

/// O que sai de uma foto da tela.
enum Quadro {
    Pedacos(zylos_tela::quadro::Quadro),
    Video(super::video::Imagem),
}

fn estado_final(motivo: &str) -> Bytes {
    mensagem::estado(&json!({ "modo": "ver", "segundos": 0, "fim": motivo })).into()
}

/// O stream dos quadros. Nunca guarda quadro velho: com três sem confirmação, espera e depois
/// manda a tela como está.
fn quadros(
    tela: Arc<TelaDoPc>,
    sessao: String,
    aparelho: String,
    vez: u32,
    video: bool,
) -> impl futures_util::Stream<Item = Result<Bytes, std::convert::Infallible>> + Send {
    async_stream::stream! {
        let _saida = Saida { tela: tela.clone(), sessao: sessao.clone(), vez };
        let mut comparador = Comparador::default();
        let mut video = video.then(Video::default);
        let mut numero = 0u32;
        let mut cursor = None;
        let mut modo = None;
        let mut mudou = agora();
        let mut ultimo_envio = agora();
        let mut ultimo_estado = agora();
        let mut proxima_foto = agora();
        let mut falhando = false;
        loop {
            // Inscrito antes de olhar o estado, para não perder um aviso no meio.
            let aviso = tela.mudou.notified();
            tokio::pin!(aviso);
            aviso.as_mut().enable();

            let inicio = agora();
            let v = match tela.volta(&sessao, &aparelho, vez, mudou, inicio) {
                Ok(mut v) => {
                    // Só acelera a tela que está mudando; a parada continua devagar.
                    if video.is_some() && v.intervalo < Duration::from_millis(500) {
                        v.intervalo = QUADRO_DE_VIDEO;
                    }
                    v
                }
                Err(motivo) => {
                    yield Ok(estado_final(motivo));
                    return;
                }
            };
            if modo != Some(v.modo) || inicio.duration_since(ultimo_estado) >= ESTADO_A_CADA {
                modo = Some(v.modo);
                ultimo_estado = inicio;
                ultimo_envio = inicio;
                yield Ok(mensagem::estado(&json!({
                    "modo": v.modo.texto(), "segundos": v.segundos, "sem_imagem": falhando
                })).into());
            }
            // Uma ação ou mudança recente encurta a espera de uma tela que estava parada.
            proxima_foto = proxima_foto.min(inicio + v.intervalo);
            if v.pode_enviar && inicio >= proxima_foto {
                proxima_foto = inicio + v.intervalo;
                let pc = tela.computador();
                let mut c = std::mem::take(&mut comparador);
                let mut filme = video.take();
                let feito = spawn_blocking(move || {
                    let quadro = pc.fotografar().and_then(|foto| {
                        if let Some(f) = &mut filme {
                            let abrir = |l, a, bits| pc.compressor(l, a, bits);
                            match f.quadro(foto, v.qualidade, &abrir) {
                                Ok(q) => return Ok(q.map(Quadro::Video)),
                                Err(erro) => {
                                    tracing::info!(%erro, "tela do PC: sem vídeo, segue em JPEG");
                                    filme = None;
                                }
                            }
                            return Ok(None);
                        }
                        c.comparar(&foto, v.qualidade)
                            .map(|q| q.map(Quadro::Pedacos))
                            .map_err(|e| e.to_string())
                    });
                    (c, filme, quadro, pc.cursor())
                })
                .await;
                let (quadro, onde) = match feito {
                    Ok((c, filme, quadro, onde)) => {
                        comparador = c;
                        video = filme;
                        (quadro, onde)
                    }
                    Err(_) => (Err("a captura parou no meio".into()), None),
                };
                let falhou = quadro.is_err();
                match quadro {
                    Ok(Some(q)) => {
                        numero = numero.wrapping_add(1);
                        mudou = agora();
                        ultimo_envio = mudou;
                        tela.enviado(&sessao, vez, numero);
                        yield Ok(match q {
                            Quadro::Pedacos(q) => mensagem::quadro(numero, &q),
                            Quadro::Video(i) => {
                                mensagem::video(numero, i.largura, i.altura, i.chave, &i.h264)
                            }
                        }
                        .into());
                    }
                    Ok(None) => {}
                    Err(erro) => {
                        if !falhando {
                            tracing::warn!(%erro, "tela do PC: sem imagem");
                        }
                        comparador.reiniciar();
                        proxima_foto = agora() + DEPOIS_DE_FALHA;
                    }
                }
                if falhou != falhando {
                    falhando = falhou;
                    modo = None;
                    continue;
                }
                let onde = onde.map(|(x, y)| {
                    let u = |v: f64| (v.clamp(0.0, 1.0) * f64::from(u16::MAX)) as u16;
                    (u(x), u(y))
                });
                if let Some((x, y)) = onde.filter(|_| onde != cursor) {
                    cursor = onde;
                    mudou = agora();
                    ultimo_envio = mudou;
                    yield Ok(mensagem::cursor(x, y).into());
                }
            }
            let fim = agora();
            if fim.duration_since(ultimo_envio) >= VAZIA_A_CADA {
                ultimo_envio = fim;
                yield Ok(mensagem::vazia().into());
            }
            let espera = if v.pode_enviar {
                proxima_foto.saturating_duration_since(fim)
            } else {
                VIGIA
            };
            tokio::select! {
                _ = &mut aviso => {}
                _ = tokio::time::sleep(espera) => {}
            }
        }
    }
}

pub(super) fn erro(status: StatusCode, codigo: &str, texto: &str) -> Response {
    (status, Json(json!({ "erro": codigo, "error": texto }))).into_response()
}

fn recusar(r: Recusa) -> Response {
    match r {
        Recusa::Ocupada => erro(
            StatusCode::CONFLICT,
            "ocupada",
            "outro celular está vendo a tela agora",
        ),
        Recusa::Encerrada => erro(StatusCode::GONE, "encerrada", "a sessão da tela acabou"),
        Recusa::SemMaos => erro(
            StatusCode::SERVICE_UNAVAILABLE,
            "maos",
            "este PC só deixa ver a tela, sem mexer",
        ),
    }
}

pub(super) fn sem_permissao() -> Response {
    erro(
        StatusCode::FORBIDDEN,
        "permissao",
        "este celular não tem essa permissão; mude no PC",
    )
}

pub(super) type Aparelho = Option<Extension<AparelhoAtivo>>;

#[allow(
    clippy::result_large_err,
    reason = "o erro já é a resposta HTTP, criada uma vez por pedido"
)]
pub(super) async fn permissao(st: &RelayState, a: &AparelhoAtivo) -> Result<Permissao, Response> {
    let store = st.store.clone();
    let (tenant, id) = (a.identidade.tenant.clone(), a.id.clone());
    spawn_blocking(move || store.permissao_tela(&tenant, &id))
        .await
        .ok()
        .and_then(Result::ok)
        .ok_or_else(|| {
            erro(
                StatusCode::INTERNAL_SERVER_ERROR,
                "banco",
                "não consegui ler a permissão",
            )
        })
}

/// `GET /celular/tela`: o que este aparelho pode e se outro já está com a tela.
async fn get_tela(State(st): State<RelayState>, aparelho: Aparelho) -> Response {
    let Some(Extension(a)) = aparelho else {
        return sem_permissao();
    };
    let ocupada = st.tela.situacao().is_some_and(|s| s.aparelho != a.id);
    match permissao(&st, &a).await {
        Ok(p) => Json(json!({ "permissao": p.texto(), "ocupada": ocupada })).into_response(),
        Err(r) => r,
    }
}

#[derive(Deserialize)]
struct Abrir {
    modo: Modo,
    minutos: Option<u32>,
}

/// `POST /celular/tela/abrir`: só o lado Rust do app chama, depois do PIN ou da digital.
async fn post_abrir(
    State(st): State<RelayState>,
    aparelho: Aparelho,
    Json(p): Json<Abrir>,
) -> Response {
    let Some(Extension(a)) = aparelho else {
        return sem_permissao();
    };
    // Quem errou o PIN muitas vezes também não abre a tela.
    if a.travado {
        return erro(
            StatusCode::FORBIDDEN,
            "travado",
            "este celular está travado por PINs errados; destrave no PC",
        );
    }
    let minima = match p.modo {
        Modo::Ver => Permissao::Ver,
        Modo::Mexer => Permissao::Mexer,
    };
    match permissao(&st, &a).await {
        Ok(tem) if tem >= minima => {}
        Ok(_) => return sem_permissao(),
        Err(r) => return r,
    }
    match st.tela.abrir(&a.id, &a.nome, p.modo, p.minutos, agora()) {
        Ok(aberta) => {
            let (tela, id) = (st.tela.clone(), aberta.sessao.clone());
            tokio::spawn(async move {
                while tela.vigiar(&id, agora()) {
                    tokio::time::sleep(VIGIA).await;
                }
            });
            Json(aberta).into_response()
        }
        Err(r) => recusar(r),
    }
}

#[derive(Deserialize)]
struct DaSessao {
    sessao: String,
}

#[derive(Deserialize)]
struct DoStream {
    sessao: String,
    /// 1 quando o celular sabe abrir H.264.
    #[serde(default)]
    video: u8,
}

/// `GET /celular/tela/quadros?sessao=&video=`: o stream.
async fn get_quadros(
    State(st): State<RelayState>,
    aparelho: Aparelho,
    Query(q): Query<DoStream>,
) -> Response {
    let Some(Extension(a)) = aparelho else {
        return sem_permissao();
    };
    let vez = match st.tela.entrar(&q.sessao, &a.id, agora()) {
        Ok(vez) => vez,
        Err(r) => return recusar(r),
    };
    let corpo = Body::from_stream(quadros(st.tela.clone(), q.sessao, a.id, vez, q.video == 1));
    (
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static(TIPO_DO_STREAM),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
        corpo,
    )
        .into_response()
}

#[derive(Deserialize)]
struct Acoes {
    sessao: String,
    #[serde(default)]
    visto: Option<u32>,
    #[serde(default)]
    eventos: Vec<Value>,
}

/// `POST /celular/tela/acoes`: confirma o quadro desenhado e mexe no PC.
async fn post_acoes(
    State(st): State<RelayState>,
    aparelho: Aparelho,
    Json(p): Json<Acoes>,
) -> Response {
    let Some(Extension(a)) = aparelho else {
        return sem_permissao();
    };
    if let Some(numero) = p.visto {
        st.tela.visto(&p.sessao, &a.id, numero, agora());
    }
    if !p.eventos.is_empty() {
        let maos = match st.tela.maos_para_agir(&p.sessao, &a.id, agora()) {
            Ok(Some(m)) => m,
            Ok(None) => return sem_permissao(),
            Err(r) => return recusar(r),
        };
        let Ok(acoes) = p
            .eventos
            .into_iter()
            .map(serde_json::from_value::<Acao>)
            .collect::<Result<Vec<_>, _>>()
        else {
            return erro(StatusCode::UNPROCESSABLE_ENTITY, "evento", "ação inválida");
        };
        let feito = spawn_blocking(move || agir_sem_pressa(&maos, acoes, agora)).await;
        match feito {
            Ok(Ok(())) => {}
            Ok(Err(Falha::DonoMexeu)) => st.tela.so_ver(&p.sessao, "o dono mexeu no mouse"),
            Ok(Err(Falha::Encerrada)) => return recusar(Recusa::Encerrada),
            Ok(Err(Falha::Evento(motivo))) => {
                return erro(StatusCode::UNPROCESSABLE_ENTITY, "evento", motivo)
            }
            Ok(Err(Falha::Injetor(erro_do_pc))) => {
                tracing::warn!(erro = %erro_do_pc, "tela do PC: a ação falhou");
                return erro(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "maos",
                    "o PC não deixou mexer agora",
                );
            }
            Err(_) => {
                return erro(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "maos",
                    "a ação parou no meio",
                )
            }
        }
    }
    match st.tela.conferir(&p.sessao, &a.id, agora()) {
        Ok((modo, segundos)) => Json(json!({ "modo": modo, "segundos": segundos })).into_response(),
        Err(r) => recusar(r),
    }
}

/// `POST /celular/tela/fechar`: fechar de novo não é erro.
async fn post_fechar(
    State(st): State<RelayState>,
    aparelho: Aparelho,
    Json(p): Json<DaSessao>,
) -> Response {
    let Some(Extension(a)) = aparelho else {
        return sem_permissao();
    };
    if st.tela.conferir(&p.sessao, &a.id, agora()).is_ok() {
        st.tela.parar_aparelho(&a.id, "fechada no celular");
    }
    Json(json!({ "fechada": true })).into_response()
}

/// Confere que a sessão é deste aparelho e está no modo `mexer`.
#[allow(
    clippy::result_large_err,
    reason = "o erro já é a resposta HTTP, criada uma vez por pedido"
)]
fn pode_copiar(st: &RelayState, a: &AparelhoAtivo, sessao: &str) -> Result<(), Response> {
    match st.tela.maos_para_agir(sessao, &a.id, agora()) {
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err(sem_permissao()),
        Err(r) => Err(recusar(r)),
    }
}

fn sem_copiado(erro_do_pc: &str) -> Response {
    tracing::warn!(erro = %erro_do_pc, "tela do PC: o texto copiado falhou");
    erro(
        StatusCode::SERVICE_UNAVAILABLE,
        "copiado",
        "o PC não deixou usar o texto copiado agora",
    )
}

/// `GET /celular/tela/copiado?sessao=`: o texto copiado no PC, quando a pessoa pede.
async fn get_copiado(
    State(st): State<RelayState>,
    aparelho: Aparelho,
    Query(q): Query<DaSessao>,
) -> Response {
    let Some(Extension(a)) = aparelho else {
        return sem_permissao();
    };
    if let Err(r) = pode_copiar(&st, &a, &q.sessao) {
        return r;
    }
    let pc = st.tela.computador();
    let texto = match spawn_blocking(move || pc.copiado()).await {
        Ok(Ok(texto)) => texto,
        Ok(Err(e)) => return sem_copiado(&e),
        Err(_) => return sem_copiado("a leitura parou no meio"),
    };
    if texto.chars().count() > COPIADO_TETO {
        return copiado_grande();
    }
    tracing::info!(target: "auditoria", aparelho = %a.id, tamanho = texto.len(), "tela do PC: leu o texto copiado");
    Json(json!({ "texto": texto })).into_response()
}

fn copiado_grande() -> Response {
    erro(
        StatusCode::PAYLOAD_TOO_LARGE,
        "grande",
        "o texto copiado é grande demais",
    )
}

#[derive(Deserialize)]
struct Copiar {
    sessao: String,
    texto: String,
}

/// `POST /celular/tela/copiado`: o texto do celular vira o texto copiado do PC.
async fn post_copiado(
    State(st): State<RelayState>,
    aparelho: Aparelho,
    Json(p): Json<Copiar>,
) -> Response {
    let Some(Extension(a)) = aparelho else {
        return sem_permissao();
    };
    if let Err(r) = pode_copiar(&st, &a, &p.sessao) {
        return r;
    }
    if p.texto.chars().count() > COPIADO_TETO {
        return copiado_grande();
    }
    let (pc, tamanho) = (st.tela.computador(), p.texto.len());
    match spawn_blocking(move || pc.copiar(&p.texto)).await {
        Ok(Ok(())) => {}
        Ok(Err(e)) => return sem_copiado(&e),
        Err(_) => return sem_copiado("a cópia parou no meio"),
    }
    tracing::info!(target: "auditoria", aparelho = %a.id, tamanho, "tela do PC: mudou o texto copiado");
    Json(json!({ "copiado": true })).into_response()
}

pub fn rotas() -> Router<RelayState> {
    Router::new()
        .route("/celular/tela", get(get_tela))
        .route("/celular/tela/abrir", post(post_abrir))
        .route("/celular/tela/quadros", get(get_quadros))
        .route("/celular/tela/acoes", post(post_acoes))
        .route("/celular/tela/fechar", post(post_fechar))
        .route("/celular/tela/copiado", get(get_copiado).post(post_copiado))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::sala_controle::Tela;
    use futures_util::StreamExt;
    use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
    use zylos_tela::mensagem::{Leitor, Mensagem};

    #[derive(Default)]
    struct Falso {
        falhar: AtomicBool,
        cor: AtomicU8,
        mouse: Arc<Mouse>,
        copiado: Mutex<String>,
    }

    #[derive(Default)]
    struct Mouse {
        onde: Mutex<(i32, i32)>,
        feito: Mutex<Vec<String>>,
    }

    impl InjetorEntrada for Mouse {
        fn clique(&self, _: i32, _: i32, _: &str) -> Result<(), String> {
            Ok(())
        }
        fn tecla(&self, _: &str, _: bool) -> Result<(), String> {
            Ok(())
        }
        fn mover(&self, x: i32, y: i32) -> Result<(), String> {
            *travar(&self.onde) = (x, y);
            Ok(())
        }
        fn botao(&self, botao: &str, apertado: bool) -> Result<(), String> {
            travar(&self.feito).push(format!("{botao} {apertado}"));
            Ok(())
        }
        fn posicao(&self) -> Option<(i32, i32)> {
            Some(*travar(&self.onde))
        }
    }

    struct Cem;
    impl Tela for Cem {
        fn tamanho(&self) -> Result<(u32, u32), String> {
            Ok((101, 101))
        }
    }

    impl Computador for Falso {
        fn fotografar(&self) -> Result<RgbaImage, String> {
            if self.falhar.load(Ordering::SeqCst) {
                return Err("sem tela".into());
            }
            let cor = self.cor.load(Ordering::SeqCst);
            let mut foto = RgbaImage::new(64, 64);
            foto.pixels_mut().for_each(|p| p.0 = [cor, cor, cor, 255]);
            Ok(foto)
        }
        fn cursor(&self) -> Option<(f64, f64)> {
            None
        }
        fn maos(&self) -> Result<Maos, String> {
            Ok(Maos::nova(self.mouse.clone(), Arc::new(Cem)))
        }
        fn copiado(&self) -> Result<String, String> {
            Ok(travar(&self.copiado).clone())
        }
        fn copiar(&self, texto: &str) -> Result<(), String> {
            *travar(&self.copiado) = texto.into();
            Ok(())
        }
    }

    fn nova() -> (Arc<Falso>, Arc<TelaDoPc>) {
        let pc = Arc::new(Falso::default());
        (pc.clone(), Arc::new(TelaDoPc::nova(pc)))
    }

    fn abrir(tela: &TelaDoPc, aparelho: &str, modo: Modo) -> Result<Aberta, Recusa> {
        tela.abrir(aparelho, "Celular", modo, None, agora())
    }

    fn assistir(
        tela: &Arc<TelaDoPc>,
        sessao: &str,
    ) -> std::pin::Pin<Box<impl futures_util::Stream<Item = Result<Bytes, std::convert::Infallible>>>>
    {
        let vez = tela.entrar(sessao, "a", agora()).unwrap();
        Box::pin(quadros(tela.clone(), sessao.into(), "a".into(), vez, false))
    }

    async fn proxima<S>(s: &mut S) -> Option<Mensagem>
    where
        S: futures_util::Stream<Item = Result<Bytes, std::convert::Infallible>> + Unpin,
    {
        let mut leitor = Leitor::default();
        leitor.juntar(&s.next().await?.unwrap());
        leitor.proxima().unwrap()
    }

    fn fim(m: &Option<Mensagem>) -> Option<&str> {
        match m {
            Some(Mensagem::Estado(v)) => v["fim"].as_str(),
            _ => None,
        }
    }

    #[test]
    fn uma_sessao_por_vez_e_a_nova_do_mesmo_aparelho_troca_a_velha() {
        let (_, t) = nova();
        let velha = abrir(&t, "a", Modo::Ver).unwrap();
        assert_eq!(abrir(&t, "b", Modo::Ver), Err(Recusa::Ocupada));
        let atual = abrir(&t, "a", Modo::Ver).unwrap();
        assert_eq!(
            t.conferir(&velha.sessao, "a", agora()),
            Err(Recusa::Encerrada)
        );
        assert_eq!(
            t.conferir(&atual.sessao, "b", agora()),
            Err(Recusa::Encerrada)
        );
        assert!(t.conferir(&atual.sessao, "a", agora()).is_ok());
    }

    #[test]
    fn prazo_tem_teto_e_acaba() {
        let (_, t) = nova();
        let inicio = agora();
        let s = t.abrir("a", "A", Modo::Ver, Some(99), inicio).unwrap();
        assert_eq!(s.segundos, 30 * 60);
        let depois = inicio + Duration::from_secs(30 * 60);
        assert_eq!(t.conferir(&s.sessao, "a", depois), Err(Recusa::Encerrada));
        assert!(t.abrir("b", "B", Modo::Ver, None, depois).is_ok());
    }

    #[test]
    fn dono_mexendo_no_mouse_tira_o_controle_e_solta_o_botao() {
        let (pc, t) = nova();
        let s = abrir(&t, "a", Modo::Mexer).unwrap().sessao;
        let maos = t.maos_para_agir(&s, "a", agora()).unwrap().unwrap();
        let acoes = [
            Acao::Mover { x: 0.5, y: 0.5 },
            Acao::Botao {
                botao: "left".into(),
                apertado: true,
            },
        ];
        travar(&maos).agir(&acoes, agora()).unwrap();
        assert!(t.vigiar(&s, agora()));
        assert_eq!(t.conferir(&s, "a", agora()).unwrap().0, Modo::Mexer);
        *travar(&pc.mouse.onde) = (0, 0);
        assert!(t.vigiar(&s, agora()));
        assert_eq!(t.conferir(&s, "a", agora()).unwrap().0, Modo::Ver);
        assert_eq!(*travar(&pc.mouse.feito), ["left true", "left false"]);
        assert_eq!(travar(&maos).agir(&acoes, agora()), Err(Falha::Encerrada));
    }

    #[test]
    fn app_que_sumiu_libera_a_tela() {
        let (_, t) = nova();
        let s = abrir(&t, "a", Modo::Ver).unwrap().sessao;
        assert!(t.vigiar(&s, agora() + Duration::from_secs(59)));
        assert!(!t.vigiar(&s, agora() + Duration::from_secs(61)));
        assert!(abrir(&t, "b", Modo::Ver).is_ok());
    }

    #[tokio::test]
    async fn manda_o_primeiro_inteiro_e_para_no_terceiro_sem_confirmacao() {
        let (pc, t) = nova();
        let s = abrir(&t, "a", Modo::Ver).unwrap().sessao;
        let mut stream = assistir(&t, &s);
        assert!(matches!(
            proxima(&mut stream).await,
            Some(Mensagem::Estado(_))
        ));
        for esperado in 1..=3u32 {
            pc.cor.store(esperado as u8 * 60, Ordering::SeqCst);
            let Some(Mensagem::Quadro { numero, quadro }) = proxima(&mut stream).await else {
                panic!("esperava o quadro {esperado}");
            };
            assert_eq!((numero, quadro.pedacos.len()), (esperado, 1));
        }
        pc.cor.store(255, Ordering::SeqCst);
        let mais = tokio::time::timeout(Duration::from_millis(800), proxima(&mut stream)).await;
        assert!(mais.is_err(), "mandou o quarto sem confirmação");
        t.visto(&s, "a", 3, agora());
        assert!(matches!(
            proxima(&mut stream).await,
            Some(Mensagem::Quadro { numero: 4, .. })
        ));
    }

    #[tokio::test]
    async fn tela_parada_manda_so_sinal_de_vida() {
        let (_, t) = nova();
        let s = abrir(&t, "a", Modo::Ver).unwrap().sessao;
        let mut stream = assistir(&t, &s);
        proxima(&mut stream).await;
        proxima(&mut stream).await;
        t.visto(&s, "a", 1, agora());
        assert_eq!(proxima(&mut stream).await, Some(Mensagem::Vazia));
    }

    #[tokio::test]
    async fn falha_da_captura_avisa_e_volta_com_a_imagem_inteira() {
        let (pc, t) = nova();
        pc.falhar.store(true, Ordering::SeqCst);
        let s = abrir(&t, "a", Modo::Ver).unwrap().sessao;
        let mut stream = assistir(&t, &s);
        proxima(&mut stream).await;
        let Some(Mensagem::Estado(v)) = proxima(&mut stream).await else {
            panic!("esperava o aviso");
        };
        assert_eq!(v["sem_imagem"], true);
        pc.falhar.store(false, Ordering::SeqCst);
        assert!(matches!(
            proxima(&mut stream).await,
            Some(Mensagem::Quadro { numero: 1, .. })
        ));
    }

    #[tokio::test]
    async fn parar_no_pc_diz_o_motivo_ao_app() {
        let (_, t) = nova();
        let s = abrir(&t, "a", Modo::Ver).unwrap().sessao;
        let mut stream = assistir(&t, &s);
        proxima(&mut stream).await;
        t.parar("parada no PC");
        loop {
            let m = proxima(&mut stream).await;
            if let Some(motivo) = fim(&m) {
                assert_eq!(motivo, "parada no PC");
                break;
            }
            assert!(m.is_some(), "acabou sem dizer o motivo");
        }
        assert_eq!(proxima(&mut stream).await, None);
    }

    #[tokio::test]
    async fn stream_novo_tira_a_vez_do_velho() {
        let (_, t) = nova();
        let s = abrir(&t, "a", Modo::Ver).unwrap().sessao;
        let mut velho = assistir(&t, &s);
        proxima(&mut velho).await;
        let mut novo = assistir(&t, &s);
        proxima(&mut novo).await;
        while fim(&proxima(&mut velho).await).is_none() {}
        drop(velho);
        assert!(travar(&t.estado)
            .sessao
            .as_ref()
            .unwrap()
            .sem_stream
            .is_none());
        drop(novo);
        assert!(travar(&t.estado)
            .sessao
            .as_ref()
            .unwrap()
            .sem_stream
            .is_some());
    }
}
