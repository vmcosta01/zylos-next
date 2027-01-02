//! F49.6: servidor de mídia (SFU) embutido para a sala de reunião, com `str0m`.
//!
//! Cada pessoa aprovada abre UMA conexão WebRTC com o gateway e manda o próprio áudio e
//! vídeo; o SFU repassa cada faixa, sem decodificar, a quem está na mesma sala. Assim a
//! sala aguenta mais gente do que a malha P2P (onde cada um manda a mídia a todos).
//!
//! - Uma porta UDP só (`ZYLOS_SFU_PORTA`), anunciada no IP `ZYLOS_SFU_IP` (ou
//!   `ZYLOS_TURN_IP_PUBLICO`); sem essa configuração a sala segue em malha P2P.
//! - Sinalização pela conexão da sala: `{"tipo":"sfu_oferta","sdp"}` e
//!   `{"tipo":"sfu_resposta","sdp"}` nos dois sentidos. O SFU renegocia sozinho quando
//!   alguém entra ou sai; o `id` do fluxo de cada faixa é o id de quem a mandou.
//! - Mídia nunca atravessa salas; no máximo [`MAX_POR_SALA`] pessoas por sala e
//!   [`MAX_CONEXOES`] no total.
//! - Laço síncrono numa thread própria (o `Rtc` do str0m é sem E/S), no modelo do exemplo
//!   `chat` do str0m (MIT/Apache-2.0).

use std::collections::VecDeque;
use std::io::ErrorKind;
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use axum::extract::ws::Message;
use serde_json::json;
use str0m::change::{SdpAnswer, SdpOffer, SdpPendingOffer};
use str0m::media::{
    Direction, KeyframeRequest, KeyframeRequestKind, MediaData, MediaKind, Mid, Rid,
};
use str0m::net::{Protocol, Receive};
use str0m::{Candidate, Event, IceConnectionState, Input, Output, Rtc};
use tokio::sync::mpsc::UnboundedSender;

use crate::sala_gravacao::{Codec as CodecGravado, PacoteDeMidia};

/// Pessoas por sala no SFU.
pub const MAX_POR_SALA: usize = 16;
/// Conexões no SFU, somando todas as salas.
pub const MAX_CONEXOES: usize = 256;
/// Prazo para o navegador responder a uma oferta do SFU; depois disso a conexão cai
/// (senão as faixas de quem entra ou sai nunca seriam renegociadas).
const PRAZO_RESPOSTA: Duration = Duration::from_secs(10);
/// Intervalo mínimo entre dois pedidos de quadro-chave para a mesma faixa.
const INTERVALO_QUADRO_CHAVE: Duration = Duration::from_secs(1);

/// Onde o SFU escuta e que endereço anuncia aos navegadores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigSfu {
    pub ip: IpAddr,
    pub porta: u16,
}

impl ConfigSfu {
    /// `ZYLOS_SFU_PORTA` liga o SFU; o IP vem de `ZYLOS_SFU_IP` ou `ZYLOS_TURN_IP_PUBLICO`.
    pub fn do_ambiente() -> Option<Self> {
        let var = |n: &str| std::env::var(n).ok();
        Self::de_valores(
            var("ZYLOS_SFU_IP")
                .or_else(|| var("ZYLOS_TURN_IP_PUBLICO"))
                .as_deref(),
            var("ZYLOS_SFU_PORTA").as_deref(),
        )
    }

    fn de_valores(ip: Option<&str>, porta: Option<&str>) -> Option<Self> {
        let ip: IpAddr = ip?.trim().parse().ok()?;
        let porta: u16 = porta?.trim().parse().ok()?;
        (porta != 0 && !ip.is_unspecified()).then_some(Self { ip, porta })
    }

    fn endereco(&self) -> SocketAddr {
        SocketAddr::new(self.ip, self.porta)
    }
}

/// Pedidos da sinalização ao laço do SFU.
pub enum Comando {
    /// Oferta do navegador: a 1ª abre a conexão; as seguintes renegociam (ex.: passou a
    /// compartilhar a tela). A resposta volta por `tx`.
    Oferta {
        sala: String,
        pessoa: String,
        sdp: String,
        tx: UnboundedSender<Message>,
    },
    /// Resposta do navegador a uma oferta do SFU.
    Resposta {
        sala: String,
        pessoa: String,
        sdp: String,
    },
    /// Saiu da sala (ou a conexão caiu).
    Sair { sala: String, pessoa: String },
    /// F49.7: passa a entregar a `tx` cada pacote de áudio (Opus) da sala, com quem falou.
    /// Substitui o ouvinte anterior da sala.
    Ouvir {
        sala: String,
        tx: UnboundedSender<PacoteDeAudio>,
    },
    /// Para de entregar o áudio da sala.
    PararDeOuvir { sala: String },
    /// F49.14: passa a entregar a `tx` toda a mídia da sala (áudio e vídeo), para gravar.
    Gravar {
        sala: String,
        tx: UnboundedSender<PacoteDeMidia>,
    },
    /// Para de entregar a mídia para a gravação (o gravador fecha os arquivos).
    PararDeGravar { sala: String },
}

/// Um pacote de áudio Opus de alguém da sala, como chegou (sem decodificar).
#[derive(Debug, Clone)]
pub struct PacoteDeAudio {
    /// Id da pessoa na sala.
    pub pessoa: String,
    /// Carga Opus de um pacote RTP; vazia quando a pessoa saiu.
    pub opus: Arc<[u8]>,
}

/// Alça do SFU: manda comandos ao laço, que roda numa thread própria.
#[derive(Clone)]
pub struct Sfu {
    comandos: Sender<Comando>,
}

impl Sfu {
    /// Abre a porta UDP e sobe o laço.
    pub fn iniciar(cfg: ConfigSfu) -> std::io::Result<Self> {
        let socket = UdpSocket::bind(SocketAddr::new(
            if cfg.ip.is_ipv4() {
                IpAddr::from([0, 0, 0, 0])
            } else {
                IpAddr::from([0u16; 8])
            },
            cfg.porta,
        ))?;
        let (comandos, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("zylos-sfu".into())
            .spawn(move || Laco::new(socket, cfg.endereco(), rx).rodar())?;
        tracing::info!(endereco = %cfg.endereco(), "SFU da sala no ar");
        Ok(Self { comandos })
    }

    pub fn enviar(&self, comando: Comando) {
        let _ = self.comandos.send(comando);
    }
}

fn sinal(tipo: &str, sdp: String) -> Message {
    Message::Text(json!({ "tipo": tipo, "sdp": sdp }).to_string())
}

fn erro(mensagem: &str) -> Message {
    Message::Text(json!({ "tipo": "erro", "mensagem": mensagem }).to_string())
}

/// Uma faixa que chega de alguém.
struct FaixaIn {
    origem: u64,
    /// Id da pessoa na sala: vira o id do fluxo no navegador de quem recebe.
    pessoa: String,
    sala: String,
    mid: Mid,
    tipo: MediaKind,
}

struct EntradaFaixa {
    faixa: Arc<FaixaIn>,
    ultimo_pedido_chave: Option<Instant>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Estado {
    AAbrir,
    Negociando(Mid),
    Aberta(Mid),
    AFechar(Mid),
    NegociandoFecho(Mid),
}

/// Uma faixa de outra pessoa que este cliente recebe.
struct FaixaOut {
    faixa: Weak<FaixaIn>,
    estado: Estado,
}

impl FaixaOut {
    fn mid(&self) -> Option<Mid> {
        match self.estado {
            Estado::AAbrir => None,
            Estado::Negociando(m)
            | Estado::Aberta(m)
            | Estado::AFechar(m)
            | Estado::NegociandoFecho(m) => Some(m),
        }
    }
}

/// O que um cliente produziu e precisa chegar aos outros da sala.
#[allow(
    clippy::large_enum_variant,
    reason = "a mídia vive pouco na fila; caixa por pacote custaria mais"
)]
enum Repasse {
    FaixaNova(Weak<FaixaIn>),
    Midia(MediaData),
    QuadroChave {
        req: KeyframeRequest,
        origem: u64,
        mid: Mid,
    },
}

struct Cliente {
    id: u64,
    sala: String,
    pessoa: String,
    rtc: Rtc,
    tx: UnboundedSender<Message>,
    conectado: bool,
    pendente: Option<(SdpPendingOffer, Instant)>,
    entradas: Vec<EntradaFaixa>,
    saidas: Vec<FaixaOut>,
    rid_escolhido: Option<Rid>,
}

impl Cliente {
    fn vivo(&self) -> bool {
        self.rtc.is_alive() && !self.tx.is_closed()
    }

    fn entrada(&mut self, input: Input) {
        if self.rtc.is_alive() && self.rtc.handle_input(input).is_err() {
            self.rtc.disconnect();
        }
    }

    /// Esvazia a saída do `Rtc`; devolve o próximo prazo.
    fn drenar(&mut self, socket: &UdpSocket, fila: &mut VecDeque<(u64, Repasse)>) -> Instant {
        loop {
            if !self.rtc.is_alive() {
                return Instant::now();
            }
            let saida = match self.rtc.poll_output() {
                Ok(s) => s,
                Err(e) => {
                    tracing::debug!(cliente = self.id, "SFU: {e}");
                    self.rtc.disconnect();
                    return Instant::now();
                }
            };
            match saida {
                Output::Timeout(t) => return t,
                Output::Transmit(t) => {
                    let _ = socket.send_to(&t.contents, t.destination);
                }
                Output::Event(e) => {
                    if let Some(r) = self.evento(e) {
                        fila.push_back((self.id, r));
                    }
                }
            }
        }
    }

    fn evento(&mut self, e: Event) -> Option<Repasse> {
        match e {
            Event::Connected => {
                self.conectado = true;
                None
            }
            Event::IceConnectionStateChange(IceConnectionState::Disconnected) => {
                self.rtc.disconnect();
                None
            }
            Event::MediaAdded(m) if m.direction.is_receiving() => {
                let faixa = Arc::new(FaixaIn {
                    origem: self.id,
                    pessoa: self.pessoa.clone(),
                    sala: self.sala.clone(),
                    mid: m.mid,
                    tipo: m.kind,
                });
                let fraca = Arc::downgrade(&faixa);
                self.entradas.push(EntradaFaixa {
                    faixa,
                    ultimo_pedido_chave: None,
                });
                Some(Repasse::FaixaNova(fraca))
            }
            Event::MediaData(dados) => {
                if !dados.contiguous {
                    self.pedir_quadro_chave(dados.mid, dados.rid, KeyframeRequestKind::Fir);
                }
                Some(Repasse::Midia(dados))
            }
            Event::KeyframeRequest(mut req) => {
                let saida = self.saidas.iter().find(|s| s.mid() == Some(req.mid))?;
                let faixa = saida.faixa.upgrade()?;
                req.rid = self.rid_escolhido;
                Some(Repasse::QuadroChave {
                    req,
                    origem: faixa.origem,
                    mid: faixa.mid,
                })
            }
            _ => None,
        }
    }

    fn pedir_quadro_chave(&mut self, mid: Mid, rid: Option<Rid>, tipo: KeyframeRequestKind) {
        let Some(entrada) = self.entradas.iter_mut().find(|e| e.faixa.mid == mid) else {
            return;
        };
        if entrada
            .ultimo_pedido_chave
            .is_some_and(|t| t.elapsed() < INTERVALO_QUADRO_CHAVE)
        {
            return;
        }
        if let Some(mut w) = self.rtc.writer(mid) {
            let _ = w.request_keyframe(rid, tipo);
            entrada.ultimo_pedido_chave = Some(Instant::now());
        }
    }

    /// Repassa mídia de `origem` para a faixa de saída correspondente.
    fn midia(&mut self, origem: u64, dados: &MediaData) {
        // Simulcast: só a camada alta ("h") ou fluxo sem camadas.
        if dados.rid.is_some() && dados.rid != Some("h".into()) {
            return;
        }
        let Some(mid) = self
            .saidas
            .iter()
            .find(|s| {
                s.faixa
                    .upgrade()
                    .is_some_and(|f| f.origem == origem && f.mid == dados.mid)
            })
            .and_then(|s| match s.estado {
                Estado::Aberta(m) => Some(m),
                _ => None,
            })
        else {
            return;
        };
        self.rid_escolhido = dados.rid;
        let Some(w) = self.rtc.writer(mid) else {
            return;
        };
        let Some(pt) = w.match_params(dados.params) else {
            return;
        };
        if w.write(pt, dados.network_time, dados.time, dados.data.clone())
            .is_err()
        {
            self.rtc.disconnect();
        }
    }

    /// Oferta do SFU quando há faixas a abrir ou fechar (só conectado e sem outra pendente).
    fn negociar(&mut self) {
        if let Some((_, desde)) = &self.pendente {
            if desde.elapsed() > PRAZO_RESPOSTA {
                let _ = self
                    .tx
                    .send(erro("o navegador não respondeu ao servidor de mídia"));
                self.rtc.disconnect();
            }
            return;
        }
        if !self.conectado {
            return;
        }
        for s in &mut self.saidas {
            if let Estado::Aberta(m) = s.estado {
                if s.faixa.upgrade().is_none() {
                    s.estado = Estado::AFechar(m);
                }
            }
        }
        let mut mudanca = self.rtc.sdp_api();
        for s in &mut self.saidas {
            match s.estado {
                Estado::AAbrir => {
                    if let Some(f) = s.faixa.upgrade() {
                        let fluxo = Some(f.pessoa.clone());
                        let mid = mudanca.add_media(f.tipo, Direction::SendOnly, fluxo, None, None);
                        s.estado = Estado::Negociando(mid);
                    }
                }
                Estado::AFechar(m) => {
                    mudanca.stop_media(m);
                    s.estado = Estado::NegociandoFecho(m);
                }
                _ => {}
            }
        }
        if !mudanca.has_changes() {
            return;
        }
        let Some((oferta, pendente)) = mudanca.apply() else {
            return;
        };
        self.pendente = Some((pendente, Instant::now()));
        let _ = self.tx.send(sinal("sfu_oferta", oferta.to_sdp_string()));
    }

    fn oferta(&mut self, sdp: &str) {
        let resposta = SdpOffer::from_sdp_string(sdp)
            .map_err(|e| e.to_string())
            .and_then(|o| {
                self.rtc
                    .sdp_api()
                    .accept_offer(o)
                    .map_err(|e| e.to_string())
            });
        // A oferta do navegador desfaz a nossa pendente: refazer depois.
        self.pendente = None;
        for s in &mut self.saidas {
            match s.estado {
                Estado::Negociando(_) => s.estado = Estado::AAbrir,
                Estado::NegociandoFecho(m) => s.estado = Estado::AFechar(m),
                _ => {}
            }
        }
        match resposta {
            Ok(r) => {
                let _ = self.tx.send(sinal("sfu_resposta", r.to_sdp_string()));
            }
            Err(e) => {
                let _ = self
                    .tx
                    .send(erro(&format!("oferta recusada pelo SFU: {e}")));
            }
        }
    }

    fn resposta(&mut self, sdp: &str) {
        let Some((pendente, _)) = self.pendente.take() else {
            return;
        };
        let aceita = SdpAnswer::from_sdp_string(sdp)
            .ok()
            .is_some_and(|r| self.rtc.sdp_api().accept_answer(pendente, r).is_ok());
        if !aceita {
            let _ = self.tx.send(erro("resposta recusada pelo SFU"));
            self.rtc.disconnect();
            return;
        }
        for s in &mut self.saidas {
            if let Estado::Negociando(m) = s.estado {
                s.estado = Estado::Aberta(m);
            }
        }
        self.saidas
            .retain(|s| !matches!(s.estado, Estado::NegociandoFecho(_)));
    }
}

struct Laco {
    socket: UdpSocket,
    endereco: SocketAddr,
    comandos: Receiver<Comando>,
    clientes: Vec<Cliente>,
    /// Quem ouve o áudio de cada sala (F49.7).
    ouvintes: std::collections::HashMap<String, UnboundedSender<PacoteDeAudio>>,
    /// Gravação por sala: o canal do gravador e as faixas de vídeo que já mandaram um quadro
    /// chave (antes dele, o vídeo gravado não decodifica).
    gravadores: std::collections::HashMap<String, Gravador>,
    fila: VecDeque<(u64, Repasse)>,
    proximo_id: u64,
}

impl Laco {
    fn new(socket: UdpSocket, endereco: SocketAddr, comandos: Receiver<Comando>) -> Self {
        Self {
            socket,
            endereco,
            comandos,
            clientes: Vec::new(),
            ouvintes: std::collections::HashMap::new(),
            gravadores: std::collections::HashMap::new(),
            fila: VecDeque::new(),
            proximo_id: 0,
        }
    }

    fn rodar(mut self) {
        let mut buf = vec![0u8; 2000];
        loop {
            self.clientes.retain(Cliente::vivo);
            loop {
                match self.comandos.try_recv() {
                    Ok(c) => self.comando(c),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => return,
                }
            }
            for c in &mut self.clientes {
                c.negociar();
            }

            let mut prazo = Instant::now() + Duration::from_millis(100);
            for c in &mut self.clientes {
                prazo = prazo.min(c.drenar(&self.socket, &mut self.fila));
            }
            if let Some((origem, r)) = self.fila.pop_front() {
                self.repassar(origem, r);
                continue;
            }

            let espera = prazo
                .saturating_duration_since(Instant::now())
                .max(Duration::from_millis(1));
            let _ = self.socket.set_read_timeout(Some(espera));
            match self.socket.recv_from(&mut buf) {
                Ok((n, origem)) => self.datagrama(&buf[..n], origem),
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                Err(e) => tracing::debug!("SFU: leitura UDP falhou: {e}"),
            }
            let agora = Instant::now();
            for c in &mut self.clientes {
                c.entrada(Input::Timeout(agora));
            }
        }
    }

    fn datagrama(&mut self, dados: &[u8], origem: SocketAddr) {
        let Ok(contents) = dados.try_into() else {
            return;
        };
        let input = Input::Receive(
            Instant::now(),
            Receive {
                proto: Protocol::Udp,
                source: origem,
                destination: self.endereco,
                contents,
            },
        );
        if let Some(c) = self.clientes.iter_mut().find(|c| c.rtc.accepts(&input)) {
            c.entrada(input);
        }
    }

    fn cliente(&mut self, sala: &str, pessoa: &str) -> Option<&mut Cliente> {
        self.clientes
            .iter_mut()
            .find(|c| c.sala == sala && c.pessoa == pessoa)
    }

    fn comando(&mut self, comando: Comando) {
        match comando {
            Comando::Oferta {
                sala,
                pessoa,
                sdp,
                tx,
            } => match self.cliente(&sala, &pessoa) {
                Some(c) => c.oferta(&sdp),
                None => self.entrar(sala, pessoa, &sdp, tx),
            },
            Comando::Resposta { sala, pessoa, sdp } => {
                if let Some(c) = self.cliente(&sala, &pessoa) {
                    c.resposta(&sdp);
                }
            }
            Comando::Sair { sala, pessoa } => {
                if let Some(c) = self.cliente(&sala, &pessoa) {
                    c.rtc.disconnect();
                }
                self.clientes.retain(Cliente::vivo);
                // Pacote sem codec: o gravador fecha as trilhas da pessoa.
                if let Some((g, _)) = self.gravadores.get(&sala) {
                    let _ = g.send(PacoteDeMidia {
                        pessoa: pessoa.clone(),
                        codec: None,
                        faixa: String::new(),
                        tempo: 0,
                        freq: 0,
                        chegada: Instant::now(),
                        dados: Arc::from(Vec::new()),
                        chave: false,
                    });
                }
                // Pacote vazio: a escuta fecha a fala em curso e esquece a pessoa.
                if let Some(ouvinte) = self.ouvintes.get(&sala) {
                    let _ = ouvinte.send(PacoteDeAudio {
                        pessoa,
                        opus: Arc::from(Vec::new()),
                    });
                }
            }
            Comando::Ouvir { sala, tx } => {
                self.ouvintes.insert(sala, tx);
            }
            Comando::PararDeOuvir { sala } => {
                self.ouvintes.remove(&sala);
            }
            Comando::Gravar { sala, tx } => {
                self.gravadores
                    .insert(sala, (tx, std::collections::HashSet::new()));
            }
            Comando::PararDeGravar { sala } => {
                self.gravadores.remove(&sala);
            }
        }
    }

    fn entrar(&mut self, sala: String, pessoa: String, sdp: &str, tx: UnboundedSender<Message>) {
        self.clientes.retain(Cliente::vivo);
        let na_sala = self.clientes.iter().filter(|c| c.sala == sala).count();
        if na_sala >= MAX_POR_SALA || self.clientes.len() >= MAX_CONEXOES {
            let _ = tx.send(erro("a sala está cheia"));
            return;
        }
        let mut rtc = Rtc::builder()
            .set_ice_lite(true)
            .set_crypto_provider(Arc::new(str0m::crypto::from_feature_flags()))
            .build(Instant::now());
        let Ok(candidato) = Candidate::host(self.endereco, "udp") else {
            let _ = tx.send(erro("endereço do SFU inválido"));
            return;
        };
        rtc.add_local_candidate(candidato);
        let resposta = SdpOffer::from_sdp_string(sdp)
            .map_err(|e| e.to_string())
            .and_then(|o| rtc.sdp_api().accept_offer(o).map_err(|e| e.to_string()));
        let resposta = match resposta {
            Ok(r) => r,
            Err(e) => {
                let _ = tx.send(erro(&format!("oferta recusada pelo SFU: {e}")));
                return;
            }
        };
        let _ = tx.send(sinal("sfu_resposta", resposta.to_sdp_string()));

        let id = self.proximo_id;
        self.proximo_id += 1;
        let mut cliente = Cliente {
            id,
            sala,
            pessoa,
            rtc,
            tx,
            conectado: false,
            pendente: None,
            entradas: Vec::new(),
            saidas: Vec::new(),
            rid_escolhido: None,
        };
        // Faixas de quem já está na sala.
        for outro in self.clientes.iter().filter(|o| o.sala == cliente.sala) {
            for e in &outro.entradas {
                cliente.saidas.push(FaixaOut {
                    faixa: Arc::downgrade(&e.faixa),
                    estado: Estado::AAbrir,
                });
            }
        }
        self.clientes.push(cliente);
    }

    /// Entrega o que `origem` produziu a quem está na mesma sala.
    /// F49.14: entrega a mídia ao gravador da sala. O vídeo de cada faixa só começa num
    /// quadro chave (pede um ao navegador enquanto não vem).
    fn gravar(&mut self, origem: u64, sala: &str, dados: &MediaData) {
        let Some((g, com_chave)) = self.gravadores.get_mut(sala) else {
            return;
        };
        let Some(de) = self.clientes.iter_mut().find(|c| c.id == origem) else {
            return;
        };
        let Some(pacote) = pacote_para_gravar(&de.pessoa, dados) else {
            return;
        };
        let video = pacote.codec.is_some_and(|c| c != CodecGravado::Opus);
        if video && !com_chave.contains(&(origem, dados.mid)) {
            if !dados.is_keyframe() {
                de.pedir_quadro_chave(dados.mid, dados.rid, KeyframeRequestKind::Pli);
                return;
            }
            com_chave.insert((origem, dados.mid));
        }
        if g.send(pacote).is_err() {
            self.gravadores.remove(sala);
        }
    }

    fn repassar(&mut self, origem: u64, r: Repasse) {
        let Some(de) = self.clientes.iter().find(|c| c.id == origem) else {
            return;
        };
        let sala = de.sala.clone();
        if let Repasse::Midia(dados) = &r {
            self.gravar(origem, &sala, dados);
        }
        let Some(de) = self.clientes.iter().find(|c| c.id == origem) else {
            return;
        };
        if let (Repasse::Midia(dados), Some(ouvinte)) = (&r, self.ouvintes.get(&sala)) {
            let audio = de
                .entradas
                .iter()
                .any(|e| e.faixa.mid == dados.mid && e.faixa.tipo == MediaKind::Audio);
            // O navegador manda pacotes só de enchimento para medir a rede; sem som dentro, eles
            // passariam pelo aviso de saída e cortariam a fala no meio.
            if audio && !dados.data.is_empty() {
                let pacote = PacoteDeAudio {
                    pessoa: de.pessoa.clone(),
                    opus: dados.data.clone(),
                };
                if ouvinte.send(pacote).is_err() {
                    self.ouvintes.remove(&sala);
                }
            }
        }
        for c in self
            .clientes
            .iter_mut()
            .filter(|c| c.id != origem && c.sala == sala)
        {
            match &r {
                Repasse::FaixaNova(f) => {
                    if f.upgrade().is_some_and(|f| f.sala == c.sala) {
                        c.saidas.push(FaixaOut {
                            faixa: f.clone(),
                            estado: Estado::AAbrir,
                        });
                    }
                }
                Repasse::Midia(dados) => c.midia(origem, dados),
                Repasse::QuadroChave {
                    req,
                    origem: dono,
                    mid,
                } if c.id == *dono => {
                    c.pedir_quadro_chave(*mid, req.rid, req.kind);
                }
                Repasse::QuadroChave { .. } => {}
            }
        }
    }
}

/// F49.14: canal do gravador da sala e as faixas de vídeo (cliente, mid) que já mandaram
/// um quadro chave.
type Gravador = (
    UnboundedSender<PacoteDeMidia>,
    std::collections::HashSet<(u64, Mid)>,
);

/// F49.14: o pacote como o gravador quer; `None` para codec que não se grava.
fn pacote_para_gravar(pessoa: &str, dados: &MediaData) -> Option<PacoteDeMidia> {
    let spec = dados.params.spec();
    let codec = match spec.codec {
        str0m::format::Codec::Opus => CodecGravado::Opus,
        str0m::format::Codec::Vp8 => CodecGravado::Vp8,
        str0m::format::Codec::Vp9 => CodecGravado::Vp9,
        str0m::format::Codec::H264 => CodecGravado::H264,
        _ => return None,
    };
    let faixa = match &dados.rid {
        Some(rid) => format!("{}/{}", dados.mid, rid),
        None => dados.mid.to_string(),
    };
    Some(PacoteDeMidia {
        pessoa: pessoa.to_string(),
        codec: Some(codec),
        faixa,
        tempo: dados.time.rebase(spec.clock_rate).numer(),
        freq: spec.clock_rate.get(),
        chegada: dados.network_time,
        dados: dados.data.clone(),
        chave: dados.is_keyframe(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configuracao_do_ambiente() {
        assert_eq!(
            ConfigSfu::de_valores(Some("203.0.113.5"), Some("3478")),
            Some(ConfigSfu {
                ip: "203.0.113.5".parse().unwrap(),
                porta: 3478
            })
        );
        assert_eq!(ConfigSfu::de_valores(None, Some("3478")), None);
        assert_eq!(ConfigSfu::de_valores(Some("203.0.113.5"), None), None);
        assert_eq!(ConfigSfu::de_valores(Some("0.0.0.0"), Some("3478")), None);
        assert_eq!(ConfigSfu::de_valores(Some("203.0.113.5"), Some("0")), None);
        assert_eq!(ConfigSfu::de_valores(Some("x"), Some("3478")), None);
    }
}
