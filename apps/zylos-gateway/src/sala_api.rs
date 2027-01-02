//! F49.4: rotas da sala de reunião.
//!
//! - `POST /api/v1/salas` e `POST /api/v1/salas/:id/convites` (com login): criam a sala e os
//!   convites. O token vai no fragmento `#` do link, que o navegador não manda ao servidor,
//!   então não cai em log de acesso.
//! - `GET /sala/:id/sinal` (WebSocket, sem login: o convite é a credencial): a 1ª mensagem é
//!   `{"tipo":"entrar","convite":"…","nome":"…"}`; depois vêm os pedidos de
//!   [`zylos_live_comm::salas::Pedido`]. A lógica (espera, aprovação do dono, sinalização só
//!   entre aprovados, DTLS-SRTP obrigatório) fica em `zylos_live_comm::salas`; aqui só há
//!   transporte. Nunca vão para o log o token nem o SDP.
//! - F49.10: logo antes do `aprovado`, quem entra recebe `{"tipo":"ice",…}` com o STUN/TURN
//!   embutido ([`crate::sala_turn`]) e credenciais de vida curta, para funcionar fora da
//!   mesma rede. O TURN só sobe (na 1ª entrada) se `ZYLOS_TURN_IP_PUBLICO` estiver definida.
//! - F78.10: logo depois do `aprovado` vem `{"tipo":"passe","passe":"…"}`. Se a conexão cair,
//!   `{"tipo":"voltar","passe":"…"}` como 1ª mensagem devolve a pessoa à chamada por até 2
//!   minutos, uma vez, sem gastar o convite nem pedir nova aprovação.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use futures_util::stream::SplitStream;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::mpsc;
use tokio::sync::OnceCell;
use zylos_live_comm::ata::FalaRegistrada;
use zylos_live_comm::salas::{Aviso, Envios, ErroSala, Papel, Pedido, Salas};

use crate::identidade::Identidade;
use crate::sala_ata::{self, Redator, RedatorDoBot};
use crate::sala_escuta::{self, ConfigTranscricao, Fala, Transcritor, TranscritorHttp};
use crate::sala_sfu::{Comando, ConfigSfu, Sfu};
use crate::sala_turn::{ConfigTurn, Turn};
use crate::sala_vez::{duracao, Acabou, Chamado, Ouviu, Vez};

/// Tamanho máximo de uma mensagem do WebSocket (um SDP cabe com folga).
pub const MAX_MENSAGEM: usize = 64 * 1024;

/// Prazo para a mensagem de entrada chegar.
const PRAZO_ENTRADA: Duration = Duration::from_secs(10);

/// Validade das credenciais TURN entregues a quem foi aprovado (um dia de reuniões).
const VIDA_CREDENCIAL: Duration = Duration::from_secs(8 * 60 * 60);

type Conexoes = HashMap<(String, String), mpsc::UnboundedSender<Message>>;

/// Salas abertas e o canal de envio de cada participante conectado.
#[derive(Clone, Default)]
pub struct SalasApi {
    salas: Arc<Mutex<Salas>>,
    conexoes: Arc<Mutex<Conexoes>>,
    turn: Arc<OnceCell<Option<Turn>>>,
    sfu: Arc<std::sync::OnceLock<Option<Sfu>>>,
    transcritor: Arc<std::sync::OnceLock<Option<Arc<dyn Transcritor>>>>,
    /// Salas que o agente está ouvindo (F49.7).
    escutando: Arc<Mutex<std::collections::HashSet<String>>>,
    /// F49.15: controle remoto da tela do dono (só com `ZYLOS_SALA_CONTROLE=1`).
    controle: Option<Arc<crate::sala_controle::ControleDaSala>>,
    /// F49.14: salas com gravação em curso.
    gravando: Arc<Mutex<std::collections::HashSet<String>>>,
    /// F49.18: salas cifradas ponta a ponta (o servidor não vê nem ouve).
    cifradas: Arc<Mutex<std::collections::HashSet<String>>>,
    /// Falas transcritas de cada sala, para a ata (F49.8).
    transcricoes: Arc<Mutex<HashMap<String, Vec<FalaRegistrada>>>>,
    /// Quem escreve a ata (o modelo de um bot), se configurado.
    redator: Option<Arc<dyn Redator>>,
    /// Última ata de cada sala: (ata em JSON, Markdown).
    atas: Arc<Mutex<HashMap<String, (serde_json::Value, String)>>>,
    /// Salas com ata sendo escrita (uma por vez).
    gerando_ata: Arc<Mutex<std::collections::HashSet<String>>>,
    /// Quem responde quando o agente é chamado pelo nome (F49.11).
    respondedor: Option<Arc<dyn Redator>>,
    /// F49.20: pasta dos bots e o bot que responde, para mostrar o robô dele.
    bot_do_agente: Option<(std::path::PathBuf, String)>,
    /// Última foto de tela mostrada ao agente em cada sala (F49.11).
    telas: Arc<Mutex<HashMap<String, crate::sala_tela::Tela>>>,
    /// A vez do agente em cada sala: o que ele responde, a fila e o que está falando (F102).
    vezes: Arc<Mutex<HashMap<String, Vez>>>,
    /// Reuniões marcadas (F49.9).
    agendas: Arc<crate::sala_agenda::Agendas>,
    /// Motor das execuções: acorda os bots da reunião e posta a ata no projeto (F49.9).
    motor: Option<crate::execucoes_api::ExecucoesState>,
}

/// Falas guardadas por sala (as mais antigas saem).
const MAX_FALAS_GUARDADAS: usize = 10_000;

/// Maior SDP aceito pela sinalização do SFU.
const MAX_SDP: usize = 64 * 1024;

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn texto(valor: &impl serde::Serialize) -> Message {
    Message::Text(serde_json::to_string(valor).unwrap_or_default())
}

fn erro(mensagem: impl std::fmt::Display) -> Message {
    texto(&json!({ "tipo": "erro", "mensagem": mensagem.to_string() }))
}

/// A vez de uma sala com o agente respondendo; ao cair, o próximo da fila é atendido ou a sala
/// fica sabendo que ele parou de pensar (F49.20).
struct VezDeResponder {
    api: SalasApi,
    sala: String,
    numero: u64,
}

impl Drop for VezDeResponder {
    fn drop(&mut self) {
        let acabou = self.api.vez(&self.sala, |v| v.acabou(self.numero));
        match acabou {
            Acabou::Trocada => {}
            Acabou::Livre => self.api.a_todos(&self.sala, &pensando(false)),
            Acabou::Proximo(numero, chamado) => self.api.responder(&self.sala, numero, chamado),
        }
    }
}

/// F49.20: o agente começou (`true`) ou parou de pensar na resposta.
fn pensando(sim: bool) -> Message {
    texto(&json!({ "tipo": "agente_estado", "pensando": sim }))
}

/// F102: a voz do agente baixa (`true`) ou volta ao normal em todos os que estão na chamada.
fn agente_baixa(sim: bool) -> Message {
    texto(&json!({ "tipo": "agente_baixa", "baixa": sim }))
}

/// Quem falou por cima do agente e não foi transcrito até aqui não disse nada que interesse.
const ESPERA_DA_TRANSCRICAO: std::time::Duration = std::time::Duration::from_secs(6);

impl SalasApi {
    fn vez<T>(&self, sala: &str, f: impl FnOnce(&mut Vez) -> T) -> T {
        f(travar(&self.vezes).entry(sala.to_string()).or_default())
    }

    /// F102: alguém começou a falar; se o agente está falando, a voz dele baixa na hora.
    fn alguem_falou(&self, sala: &str) {
        let Some(numero) = self.vez(sala, |v| v.alguem_falou(std::time::Instant::now())) else {
            return;
        };
        self.a_todos(sala, &agente_baixa(true));
        let (api, sala) = (self.clone(), sala.to_string());
        tokio::spawn(async move {
            tokio::time::sleep(ESPERA_DA_TRANSCRICAO).await;
            if api.vez(&sala, |v| v.voltar(numero)) {
                api.a_todos(&sala, &agente_baixa(false));
            }
        });
    }

    /// F49.18: a sala é cifrada ponta a ponta?
    pub(crate) fn cifrada(&self, sala: &str) -> bool {
        travar(&self.cifradas).contains(sala)
    }

    /// F49.8: a ata é escrita pelo modelo do bot `ZYLOS_SALA_ATA_BOT`.
    pub fn com_modelo(mut self, cfg: Arc<zylos_pensar::Config>, cliente: reqwest::Client) -> Self {
        self.bot_do_agente =
            crate::sala_voz::bot_do_agente().map(|bot| (cfg.pasta_bots.clone(), bot));
        self.respondedor = crate::sala_voz::bot_do_agente().map(|bot| {
            Arc::new(RedatorDoBot::do_bot(cfg.clone(), cliente.clone(), bot)) as Arc<dyn Redator>
        });
        self.redator =
            RedatorDoBot::do_ambiente(cfg, cliente).map(|r| Arc::new(r) as Arc<dyn Redator>);
        self
    }

    /// F49.9: agenda guardada em arquivo e o motor que acorda os bots.
    pub fn com_agenda(
        mut self,
        agendas: crate::sala_agenda::Agendas,
        motor: crate::execucoes_api::ExecucoesState,
    ) -> Self {
        self.agendas = Arc::new(agendas);
        self.motor = Some(motor);
        self
    }

    /// F49.15: liga o controle remoto da tela do dono.
    pub fn com_controle(
        mut self,
        controle: Option<Arc<crate::sala_controle::ControleDaSala>>,
    ) -> Self {
        self.controle = controle;
        self
    }

    /// F49.15: o vigia confere o prazo do controle e o mouse do dono; quando o controle
    /// acaba, avisa a sala.
    pub fn ligar_controle(&self) {
        let Some(controle) = self.controle.clone() else {
            return;
        };
        let api = self.clone();
        tokio::spawn(async move {
            let mut relogio = tokio::time::interval(crate::sala_controle::VIGIA);
            loop {
                relogio.tick().await;
                for (sala, m) in controle.vigiar() {
                    api.avisar_controle(&sala, m);
                }
            }
        });
    }

    /// F49.15: põe a mudança do controle na tela de quem precisa saber.
    fn avisar_controle(&self, sala: &str, m: crate::sala_controle::Mudanca) {
        use crate::sala_controle::Mudanca;
        let pessoas = self.salas().participantes(sala);
        let nome = |id: &str| {
            pessoas
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.nome.clone())
                .unwrap_or_default()
        };
        let a = |id: &str, msg: serde_json::Value| {
            if let Some(tx) = travar(&self.conexoes).get(&(sala.to_string(), id.to_string())) {
                let _ = tx.send(texto(&msg));
            }
        };
        match m {
            Mudanca::Pedido { quem } => {
                if let Some(dono) = pessoas.iter().find(|p| p.papel == Papel::Dono) {
                    a(
                        &dono.id,
                        json!({ "tipo": "controle_pedido", "quem": quem, "nome": nome(&quem) }),
                    );
                }
            }
            Mudanca::Concedido { para, segundos } => self.a_todos(
                sala,
                &texto(&json!({
                    "tipo": "controle",
                    "para": para,
                    "nome": nome(&para),
                    "segundos": segundos,
                })),
            ),
            Mudanca::Devolvido { motivo, .. } => self.a_todos(
                sala,
                &texto(&json!({ "tipo": "controle", "para": null, "motivo": motivo })),
            ),
            Mudanca::Recusado { quem } => a(
                &quem,
                json!({ "tipo": "controle", "para": null, "motivo": "o dono não aceitou o pedido de controle" }),
            ),
            Mudanca::Nada => {}
        }
    }

    pub(crate) fn agendas(&self) -> &crate::sala_agenda::Agendas {
        &self.agendas
    }

    pub(crate) fn motor(&self) -> Option<&crate::execucoes_api::ExecucoesState> {
        self.motor.as_ref()
    }

    /// Cria (ou completa) a sala de uma reunião marcada.
    pub(crate) fn restaurar(&self, r: &zylos_live_comm::reunioes::ReuniaoMarcada) {
        self.salas().restaurar(r);
    }

    /// A reunião acabou ou foi desmarcada: a sala fecha quando esvaziar.
    pub(crate) fn desmarcar_sala(&self, sala: &str) {
        self.salas().desmarcar(sala);
    }

    /// Manda um aviso a quem está na chamada da sala.
    pub(crate) fn avisar_sala(&self, sala: &str, valor: &serde_json::Value) {
        self.a_todos(sala, &texto(valor));
    }

    /// F49.13: esquece a ata em memória de uma sala cujos arquivos venceram.
    pub(crate) fn esquecer_ata(&self, sala: &str) {
        travar(&self.atas).remove(sala);
    }

    /// Manda `msg` a quem está na chamada da sala.
    fn a_todos(&self, sala: &str, msg: &Message) {
        let aprovados: Vec<String> = self
            .salas()
            .participantes(sala)
            .into_iter()
            .map(|p| p.id)
            .collect();
        let conexoes = travar(&self.conexoes);
        for id in aprovados {
            if let Some(tx) = conexoes.get(&(sala.to_string(), id)) {
                let _ = tx.send(msg.clone());
            }
        }
    }

    /// F49.8: o dono pede a ata; ela é escrita em segundo plano e vai a todos na chamada.
    fn gerar_ata(&self, sala: &str, quem: &str, tx: &mpsc::UnboundedSender<Message>) {
        let pessoas = self.salas().participantes(sala);
        if !pessoas
            .iter()
            .any(|p| p.id == quem && p.papel == Papel::Dono)
        {
            let _ = tx.send(erro("só o dono pede a ata"));
            return;
        }
        let Some(redator) = self.redator.clone() else {
            let _ = tx.send(erro("a ata precisa de um bot: defina ZYLOS_SALA_ATA_BOT"));
            return;
        };
        if !travar(&self.gerando_ata).insert(sala.to_string()) {
            let _ = tx.send(erro("a ata já está sendo escrita"));
            return;
        }
        let falas = travar(&self.transcricoes)
            .get(sala)
            .cloned()
            .unwrap_or_default();
        // Quem está na chamada e quem falou e já saiu: todos podem ser responsáveis.
        let mut nomes: Vec<String> = pessoas.into_iter().map(|p| p.nome).collect();
        for f in &falas {
            if !nomes.contains(&f.quem) {
                nomes.push(f.quem.clone());
            }
        }
        self.a_todos(sala, &texto(&json!({ "tipo": "ata_em_andamento" })));
        let tenant = self.salas().tenant_de(sala);
        let (api, sala, tx) = (self.clone(), sala.to_string(), tx.clone());
        tokio::spawn(async move {
            let gerada = sala_ata::gerar(redator.as_ref(), &falas, &nomes).await;
            travar(&api.gerando_ata).remove(&sala);
            match gerada {
                Ok((ata, md)) => {
                    if let Err(e) = sala_ata::salvar(&sala, tenant.as_deref(), &ata, &md) {
                        tracing::warn!("sala: ata não foi salva: {e}");
                    }
                    let valor = serde_json::to_value(&ata).unwrap_or_default();
                    let msg = texto(&json!({ "tipo": "ata", "ata": valor, "markdown": md }));
                    crate::sala_agenda::ata_ao_projeto(&api, &sala, &md);
                    travar(&api.atas).insert(sala.clone(), (valor, md));
                    api.a_todos(&sala, &msg);
                }
                Err(e) => {
                    api.a_todos(&sala, &texto(&json!({ "tipo": "ata_falhou" })));
                    let _ = tx.send(erro(e));
                }
            }
        });
    }

    fn salas(&self) -> MutexGuard<'_, Salas> {
        travar(&self.salas)
    }

    /// O TURN da sala, se configurado; sobe na 1ª vez.
    async fn turn(&self) -> Option<&Turn> {
        self.turn
            .get_or_init(|| async {
                let Some(cfg) = ConfigTurn::do_ambiente() else {
                    if std::env::var_os("ZYLOS_TURN_IP_PUBLICO").is_some() {
                        tracing::warn!(
                            "configuração ZYLOS_TURN_* inválida ou incompleta; a sala segue sem STUN/TURN"
                        );
                    }
                    return None;
                };
                match Turn::iniciar(cfg).await {
                    Ok(turn) => Some(turn),
                    Err(e) => {
                        tracing::warn!("{e}; a sala segue sem STUN/TURN");
                        None
                    }
                }
            })
            .await
            .as_ref()
    }

    /// O SFU da sala (F49.6), se configurado; sobe na 1ª vez.
    fn sfu(&self) -> Option<&Sfu> {
        self.sfu
            .get_or_init(|| {
                let cfg = ConfigSfu::do_ambiente()?;
                Sfu::iniciar(cfg)
                    .map_err(|e| {
                        tracing::warn!("SFU da sala não subiu: {e}; a sala segue em malha P2P")
                    })
                    .ok()
            })
            .as_ref()
    }

    /// Quem transcreve as falas (F49.7): o serviço configurado ou, sem ele, o motor local (F97),
    /// se o modelo já foi baixado. O local não fica guardado, para valer logo após o download.
    fn transcritor(&self) -> Option<Arc<dyn Transcritor>> {
        self.transcritor
            .get_or_init(|| {
                ConfigTranscricao::do_ambiente()
                    .map(|c| Arc::new(TranscritorHttp::new(c)) as Arc<dyn Transcritor>)
            })
            .clone()
            .or_else(crate::fala_local::transcritor)
    }

    /// F49.7: o agente ouve a sala enquanto o dono quiser (só ele liga e desliga); a
    /// escuta acompanha essa escolha.
    fn ajustar_escuta(&self, sala: &str) {
        // Agente desligado esquece a tela que viu (F49.11).
        if !self.salas().escutando(sala) {
            travar(&self.telas).remove(sala);
            let vez = travar(&self.vezes).remove(sala);
            if vez.is_some_and(|mut v| v.desistir()) {
                self.a_todos(sala, &pensando(false));
            }
        }
        let (Some(sfu), Some(transcritor)) = (self.sfu(), self.transcritor()) else {
            return;
        };
        let liberada = self.salas().escutando(sala);
        let mut escutando = travar(&self.escutando);
        if liberada == escutando.contains(sala) {
            return;
        }
        if !liberada {
            escutando.remove(sala);
            sfu.enviar(Comando::PararDeOuvir {
                sala: sala.to_string(),
            });
            return;
        }
        escutando.insert(sala.to_string());
        let (tx, pacotes) = mpsc::unbounded_channel();
        let (tx_fala, mut falas) = mpsc::unbounded_channel();
        sfu.enviar(Comando::Ouvir {
            sala: sala.to_string(),
            tx,
        });
        let liberada = {
            let (salas, sala) = (self.salas.clone(), sala.to_string());
            Arc::new(move || travar(&salas).escutando(&sala))
        };
        let ao_falar = {
            let (api, sala) = (self.clone(), sala.to_string());
            Arc::new(move || api.alguem_falou(&sala))
        };
        sala_escuta::ouvir(pacotes, transcritor, liberada, ao_falar, tx_fala);
        let (api, sala) = (self.clone(), sala.to_string());
        tokio::spawn(async move {
            while let Some(fala) = falas.recv().await {
                api.publicar_fala(&sala, fala);
            }
        });
    }

    /// F49.14: grava enquanto todos na chamada consentem (F49.5) e o SFU está no ar. Quem
    /// entra depois volta o pedido a "pendente", e a gravação pausa até essa pessoa aceitar
    /// (cada retomada é uma gravação nova, com seu manifesto).
    fn ajustar_gravacao(&self, sala: &str) {
        let Some(sfu) = self.sfu() else {
            return;
        };
        let liberada = self.salas().pode_gravar(sala).is_ok();
        let mut gravando = travar(&self.gravando);
        if liberada == gravando.contains(sala) {
            return;
        }
        if !liberada {
            gravando.remove(sala);
            sfu.enviar(Comando::PararDeGravar {
                sala: sala.to_string(),
            });
            return;
        }
        // O id da sala é hexadecimal (gerado pelo servidor); nada de `..` ou barras.
        if sala.is_empty() || !sala.chars().all(|c| c.is_ascii_hexdigit()) {
            return;
        }
        let pasta = crate::sala_ata::pasta(sala);
        let nomes = {
            let (salas, sala) = (self.salas.clone(), sala.to_string());
            Box::new(move |id: &str| {
                travar(&salas)
                    .participantes(&sala)
                    .into_iter()
                    .find(|p| p.id == id)
                    .map(|p| p.nome)
                    .unwrap_or_default()
            }) as Box<dyn Fn(&str) -> String + Send>
        };
        let max =
            crate::sala_gravacao::max_bytes_de(std::env::var("ZYLOS_SALA_GRAVACAO_MAX_MB").ok());
        let gravacao = match crate::sala_gravacao::Gravacao::nova(&pasta, sala, max, nomes) {
            Ok(g) => g,
            Err(e) => {
                tracing::warn!(sala, "a gravação não começou: {e}");
                return;
            }
        };
        if let Some(t) = self.salas().tenant_de(sala) {
            let dono = json!({ "tenant": t }).to_string();
            if let Err(e) = std::fs::write(pasta.join(crate::sala_guarda::ARQUIVO_DONO), dono) {
                tracing::warn!(sala, "gravação: dono da pasta não foi anotado: {e}");
            }
        }
        gravando.insert(sala.to_string());
        let (tx, pacotes) = mpsc::unbounded_channel();
        let (tx_fim, fim) = tokio::sync::oneshot::channel();
        sfu.enviar(Comando::Gravar {
            sala: sala.to_string(),
            tx,
        });
        crate::sala_gravacao::gravar(gravacao, pacotes, tx_fim);
        tracing::info!(sala, "gravação começou");
        let (api, sala) = (self.clone(), sala.to_string());
        tokio::spawn(async move {
            let Ok(m) = fim.await else { return };
            tracing::info!(sala = %sala, trilhas = m.trilhas.len(), "gravação guardada");
            let dono = api
                .salas()
                .participantes(&sala)
                .into_iter()
                .find(|p| p.papel == Papel::Dono);
            if let Some(dono) = dono {
                if let Some(tx) = travar(&api.conexoes).get(&(sala.clone(), dono.id)) {
                    let _ = tx.send(texto(&json!({
                        "tipo": "gravacao_salva",
                        "trilhas": m.trilhas.len(),
                        "cortada": m.cortada,
                    })));
                }
            }
        });
    }

    /// Manda a fala transcrita a quem está na chamada, com o nome de quem falou. Confere de
    /// novo: uma fala que chega depois de o dono desligar o agente não sai.
    fn publicar_fala(&self, sala: &str, fala: Fala) {
        let (nome, aprovados) = {
            let salas = self.salas();
            if !salas.escutando(sala) {
                return;
            }
            let pessoas = salas.participantes(sala);
            let Some(nome) = pessoas
                .iter()
                .find(|p| p.id == fala.pessoa)
                .map(|p| p.nome.clone())
            else {
                return;
            };
            (nome, pessoas.into_iter().map(|p| p.id).collect::<Vec<_>>())
        };
        {
            let mut t = travar(&self.transcricoes);
            let lista = t.entry(sala.to_string()).or_default();
            if lista.len() >= MAX_FALAS_GUARDADAS {
                lista.remove(0);
            }
            lista.push(FalaRegistrada {
                quem: nome.clone(),
                texto: fala.texto.clone(),
                em: Utc::now(),
            });
        }
        let aviso = texto(&json!({ "tipo": "transcricao", "quem": nome, "texto": fala.texto }));
        {
            let conexoes = travar(&self.conexoes);
            for id in aprovados {
                if let Some(tx) = conexoes.get(&(sala.to_string(), id)) {
                    let _ = tx.send(aviso.clone());
                }
            }
        }
        let agente = zylos_contrato::conversa_voz::nome_ouvido(
            &fala.texto,
            &crate::sala_voz::nome_do_agente(),
        );
        let ouviu = self.vez(sala, |v| {
            v.ouviu(&fala.texto, &agente, std::time::Instant::now())
        });
        match ouviu {
            Ouviu::Ignora => return,
            Ouviu::Cala { pediu_silencio } => {
                self.a_todos(sala, &texto(&json!({ "tipo": "agente_cala" })));
                if pediu_silencio {
                    self.a_todos(sala, &pensando(false));
                    return;
                }
            }
            Ouviu::Volta => {
                self.a_todos(sala, &agente_baixa(false));
                return;
            }
            Ouviu::Desiste => {
                self.a_todos(sala, &pensando(false));
                return;
            }
            Ouviu::Segue => {}
        }
        if self.respondedor.is_none() {
            return;
        }
        if let Some(pergunta) = zylos_live_comm::agente_sala::chamado(&fala.texto, &agente) {
            let chamado = Chamado {
                pessoa: fala.pessoa,
                nome,
                pergunta,
            };
            if let Some((numero, chamado)) = self.vez(sala, |v| v.chamar(chamado)) {
                self.responder(sala, numero, chamado);
            }
        }
    }

    /// F49.11: chegou a foto inteira da tela de `quem`; vale para o agente da sala se ele
    /// estiver ligado, e todos são avisados.
    fn guardar_tela(&self, sala: &str, quem: &str, base64: String) -> Result<(), String> {
        let nome = {
            let salas = self.salas();
            if !salas.escutando(sala) {
                return Err("ligue o agente antes de mostrar a tela a ele".into());
            }
            salas
                .participantes(sala)
                .into_iter()
                .find(|p| p.id == quem)
                .map(|p| p.nome)
                .ok_or("só quem está na chamada mostra a tela")?
        };
        travar(&self.telas).insert(
            sala.to_string(),
            crate::sala_tela::Tela {
                base64,
                quem: nome.clone(),
                em: std::time::Instant::now(),
            },
        );
        self.a_todos(
            sala,
            &texto(&json!({ "tipo": "tela_com_agente", "quem": nome })),
        );
        Ok(())
    }

    /// F49.11: alguém chamou o agente pelo nome; ele responde (texto e, com a API de voz,
    /// áudio) a todos na chamada. Uma resposta por vez em cada sala ([`Vez`]).
    fn responder(&self, sala: &str, numero: u64, chamado: Chamado) {
        let vez = VezDeResponder {
            api: self.clone(),
            sala: sala.to_string(),
            numero,
        };
        let Some(respondedor) = self.respondedor.clone() else {
            return;
        };
        let falas = travar(&self.transcricoes)
            .get(sala)
            .cloned()
            .unwrap_or_default();
        let mut pedido =
            zylos_live_comm::agente_sala::pedido(&chamado.nome, &chamado.pergunta, &falas);
        let tela = travar(&self.telas)
            .get(sala)
            .filter(|t| t.valida(std::time::Instant::now()))
            .cloned();
        if let Some(t) = &tela {
            pedido.push_str(&format!(
                "\nA imagem junto é a tela que {} mostrou ao agente; use-a se a pergunta for sobre ela.",
                t.quem
                    .chars()
                    .take(64)
                    .filter(|c| !c.is_control() && !matches!(c, '<' | '>'))
                    .collect::<String>()
            ));
        }
        let imagem = tela.map(|t| t.base64);
        // Lido a cada resposta: a voz pode ter sido baixada com a reunião em andamento.
        let falador = crate::sala_voz::falador_da_sala();
        let voz = match &self.bot_do_agente {
            Some((pasta, bot)) => crate::vozes::do_bot(pasta, bot),
            None => zylos_contrato::voz::PADRAO,
        };
        self.a_todos(sala, &pensando(true));
        let (api, sala) = (self.clone(), sala.to_string());
        let na_sala = sala.clone();
        let tarefa = tokio::spawn(async move {
            // Solta a vez da sala em qualquer saída, até num pânico.
            let _vez = vez;
            let inicio = std::time::Instant::now();
            let resposta = tokio::time::timeout(
                crate::sala_voz::PRAZO_RESPOSTA,
                respondedor.redigir_vendo(
                    zylos_live_comm::agente_sala::SISTEMA,
                    &pedido,
                    imagem.as_deref(),
                ),
            )
            .await
            .map_err(|_| "o modelo demorou demais".to_string())
            .and_then(|r| r);
            let texto_resposta =
                match resposta.map(|r| zylos_live_comm::agente_sala::limpar_resposta(&r)) {
                    Ok(Some(t)) => t,
                    Ok(None) => return,
                    Err(e) => {
                        tracing::warn!("sala: o agente não respondeu: {e}");
                        return;
                    }
                };
            let audio = match &falador {
                Some(f) => match f.falar(&texto_resposta, voz).await {
                    Ok(a) => Some(a),
                    Err(e) => {
                        tracing::warn!("sala: a voz do agente falhou: {e}");
                        None
                    }
                },
                None => None,
            };
            // Não atropela o que ele ainda está dizendo.
            while let Some(falta) = api.vez(&sala, |v| v.falta(std::time::Instant::now())) {
                tokio::time::sleep(falta).await;
            }
            let ms = inicio.elapsed().as_millis() as u64;
            tracing::info!(sala = %sala, ms, "sala: o agente respondeu");
            {
                let mut t = travar(&api.transcricoes);
                let lista = t.entry(sala.clone()).or_default();
                if lista.len() >= MAX_FALAS_GUARDADAS {
                    lista.remove(0);
                }
                lista.push(FalaRegistrada {
                    quem: crate::sala_voz::nome_do_agente(),
                    texto: texto_resposta.clone(),
                    em: Utc::now(),
                });
            }
            // A escuta pode ter sido desligada enquanto o modelo pensava.
            if !api.salas().escutando(&sala) {
                return;
            }
            if let Some(a) = &audio {
                let dura = duracao(a, &texto_resposta);
                api.vez(&sala, |v| {
                    v.falou(&texto_resposta, dura, std::time::Instant::now())
                });
            }
            drop(_vez);
            api.a_todos(
                &sala,
                &texto(&json!({
                    "tipo": "agente_fala",
                    "nome": crate::sala_voz::nome_do_agente(),
                    "texto": texto_resposta,
                    "audio": audio.as_ref().map(|a| base64::Engine::encode(
                        &base64::engine::general_purpose::STANDARD,
                        a,
                    )),
                    "formato": audio.as_deref().map_or("mp3", crate::sala_voz::formato),
                    "ms": ms,
                })),
            );
        });
        self.vez(&na_sala, |v| v.comecou(numero, tarefa.abort_handle()));
    }

    /// F49.20: nome e robô do agente, e se ele está pensando numa resposta.
    fn apresentar_agente(&self, sala: &str) -> Message {
        let nome = crate::sala_voz::nome_do_agente();
        let robo = match &self.bot_do_agente {
            Some((pasta, bot)) => crate::robos::do_bot(pasta, bot),
            None => zylos_contrato::robo::Robo::automatico(&nome),
        };
        texto(&json!({
            "tipo": "agente_estado",
            "nome": nome,
            "robo": crate::robos::json(robo),
            "pensando": self.vez(sala, |v| v.pensando()),
        }))
    }

    /// Manda cada aviso a quem está conectado; quem foi recusado tem a conexão fechada e
    /// quem foi aprovado recebe antes os servidores ICE, com credencial só dele.
    fn entregar(&self, sala: &str, envios: Envios, turn: Option<&Turn>) {
        // Antes de travar as conexões: as duas travas nunca ficam presas juntas aqui.
        let mut passes: HashMap<String, String> = envios
            .iter()
            .filter(|(_, aviso)| matches!(aviso, Aviso::Aprovado { .. }))
            .filter_map(|(id, _)| Some((id.clone(), self.salas().passe_de_volta(sala, id)?)))
            .collect();
        let escutando = self.salas().escutando(sala);
        let agente = (escutando
            && envios.iter().any(|(_, a)| {
                matches!(a, Aviso::Aprovado { .. } | Aviso::Escuta { ligada: true })
            }))
        .then(|| self.apresentar_agente(sala));
        let conexoes = travar(&self.conexoes);
        for (destino, aviso) in envios {
            let passe = passes.remove(&destino);
            let Some(tx) = conexoes.get(&(sala.to_string(), destino)) else {
                continue;
            };
            if let (Aviso::Aprovado { voce, .. }, Some(turn)) = (&aviso, turn) {
                let ice = turn.servidores_ice(&format!("{sala}/{voce}"), VIDA_CREDENCIAL);
                let _ = tx.send(texto(&ice));
            }
            // F49.18: quem entra numa sala cifrada monta o grupo de chaves antes da mídia.
            if matches!(aviso, Aviso::Aprovado { .. }) && self.cifrada(sala) {
                let _ = tx.send(texto(&json!({ "tipo": "cifrada" })));
            }
            if matches!(aviso, Aviso::Aprovado { .. }) && self.sfu().is_some() {
                let _ = tx.send(texto(&json!({ "tipo": "modo", "sfu": true })));
            }
            // F49.15: quem entra fica sabendo que pode pedir o controle da tela do dono.
            if matches!(aviso, Aviso::Aprovado { .. }) && self.controle.is_some() {
                let _ = tx.send(texto(&json!({ "tipo": "controle_disponivel" })));
            }
            if matches!(
                aviso,
                Aviso::Aprovado {
                    papel: Papel::Dono,
                    ..
                }
            ) {
                let _ = tx.send(texto(&precos_json(precos())));
            }
            let _ = tx.send(texto(&aviso));
            if let Some(passe) = passe {
                let _ = tx.send(texto(&json!({ "tipo": "passe", "passe": passe })));
            }
            // F49.20: quem entra com o agente já ligado também fica sabendo que ele ouve.
            if let Some(agente) = &agente {
                if matches!(aviso, Aviso::Aprovado { .. }) {
                    let _ = tx.send(texto(&Aviso::Escuta { ligada: true }));
                }
                if matches!(
                    aviso,
                    Aviso::Aprovado { .. } | Aviso::Escuta { ligada: true }
                ) {
                    let _ = tx.send(agente.clone());
                }
            }
            if aviso == Aviso::Recusado {
                let _ = tx.send(Message::Close(None));
            }
        }
    }
}

/// F49.12: preços da estimativa de custo, de `ZYLOS_SALA_PRECO_BANDA_GB`,
/// `_TRANSCRICAO_MIN`, `_GPU_HORA`, `_ARMAZENAMENTO_GB_MES` e `_ATA` (dólares). Valor
/// ausente, negativo ou que não é número fica no padrão.
pub fn precos_de(ler: impl Fn(&str) -> Option<String>) -> zylos_contrato::sala_custo::Precos {
    let padrao = zylos_contrato::sala_custo::Precos::default();
    let v = |nome: &str, p: f64| {
        ler(&format!("ZYLOS_SALA_PRECO_{nome}"))
            .and_then(|t| t.trim().replace(',', ".").parse::<f64>().ok())
            .filter(|x| x.is_finite() && *x >= 0.0)
            .unwrap_or(p)
    };
    zylos_contrato::sala_custo::Precos {
        banda_gb: v("BANDA_GB", padrao.banda_gb),
        transcricao_min: v("TRANSCRICAO_MIN", padrao.transcricao_min),
        gpu_hora: v("GPU_HORA", padrao.gpu_hora),
        armazenamento_gb_mes: v("ARMAZENAMENTO_GB_MES", padrao.armazenamento_gb_mes),
        ata: v("ATA", padrao.ata),
    }
}

fn precos() -> &'static zylos_contrato::sala_custo::Precos {
    static P: std::sync::OnceLock<zylos_contrato::sala_custo::Precos> = std::sync::OnceLock::new();
    P.get_or_init(|| precos_de(|n| std::env::var(n).ok()))
}

fn precos_json(p: &zylos_contrato::sala_custo::Precos) -> serde_json::Value {
    json!({
        "tipo": "precos",
        "banda_gb": p.banda_gb,
        "transcricao_min": p.transcricao_min,
        "gpu_hora": p.gpu_hora,
        "armazenamento_gb_mes": p.armazenamento_gb_mes,
        "ata": p.ata,
    })
}

fn resposta_erro(e: ErroSala) -> Response {
    let status = match e {
        ErroSala::SalaInexistente => StatusCode::NOT_FOUND,
        _ => StatusCode::BAD_REQUEST,
    };
    (status, Json(json!({ "error": e.to_string() }))).into_response()
}

fn link(sala: &str, token: &str) -> String {
    format!("/sala/{sala}#convite={token}")
}

#[derive(Deserialize, Default)]
struct PedidoSala {
    /// F49.18: sala cifrada ponta a ponta.
    #[serde(default)]
    cifrada: bool,
}

async fn criar_sala(
    State(api): State<SalasApi>,
    quem: Identidade,
    corpo: Option<Json<PedidoSala>>,
) -> Response {
    let pedido = corpo.map(|Json(p)| p).unwrap_or_default();
    let criada = api.salas().criar(&quem.tenant, &quem.dono, Utc::now());
    match criada {
        Ok((sala, token)) => {
            if pedido.cifrada {
                travar(&api.cifradas).insert(sala.clone());
            }
            Json(json!({
                "sala": sala,
                "link_dono": link(&sala, &token),
                "cifrada": pedido.cifrada,
            }))
            .into_response()
        }
        Err(e) => resposta_erro(e),
    }
}

/// F49.18: mensagem do grupo de chaves (MLS), repassada sem ser lida.
#[derive(Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum PedidoMls {
    Mls { para: Option<String>, dados: String },
}

/// Maior mensagem do grupo de chaves aceita.
const MAX_MLS: usize = 256 * 1024;

/// F49.18: repassa uma mensagem do grupo de chaves a um destinatário (ou a todos
/// os outros na chamada). O servidor não abre `dados`.
fn repassar_mls(
    api: &SalasApi,
    sala: &str,
    de: &str,
    para: Option<String>,
    dados: String,
) -> Result<(), String> {
    if !api.cifrada(sala) {
        return Err("esta sala não é cifrada".into());
    }
    let base64 = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=');
    if dados.is_empty() || dados.len() > MAX_MLS || !dados.bytes().all(base64) {
        return Err("mensagem do grupo inválida".into());
    }
    let destinos: Vec<String> = {
        let salas = api.salas();
        if !salas.aprovado(sala, de) {
            return Err("só quem está na chamada".into());
        }
        match para {
            Some(p) if salas.aprovado(sala, &p) => vec![p],
            Some(_) => return Err("destinatário não está na chamada".into()),
            None => salas
                .participantes(sala)
                .into_iter()
                .filter(|p| p.id != de)
                .map(|p| p.id)
                .collect(),
        }
    };
    let msg = texto(&json!({ "tipo": "mls", "de": de, "dados": dados }));
    let conexoes = travar(&api.conexoes);
    for d in destinos {
        if let Some(tx) = conexoes.get(&(sala.to_string(), d)) {
            let _ = tx.send(msg.clone());
        }
    }
    Ok(())
}

/// F49.18: o que o servidor não faz numa sala cifrada (ele não vê nem ouve a mídia).
const SALA_CIFRADA: &str = "sala cifrada: o servidor não vê nem ouve a reunião, então não grava, não transcreve, não faz ata e o agente não participa";

#[derive(Deserialize, Default)]
struct PedidoConvite {
    usos: Option<u32>,
    validade_min: Option<i64>,
}

async fn criar_convite(
    State(api): State<SalasApi>,
    Path(sala): Path<String>,
    quem: Identidade,
    corpo: Option<Json<PedidoConvite>>,
) -> Response {
    let pedido = corpo.map(|Json(p)| p).unwrap_or_default();
    let usos = pedido.usos.unwrap_or(1);
    // Fora de 1 minuto a 30 dias o convite já seria recusado; aqui só evita o estouro.
    let minutos = pedido.validade_min.unwrap_or(60).clamp(0, 30 * 24 * 60 + 1);
    let validade = chrono::Duration::minutes(minutos);
    let convite = api
        .salas()
        .convidar(&sala, &quem.tenant, &quem.dono, usos, validade, Utc::now());
    match convite {
        Ok(token) => Json(json!({ "link": link(&sala, &token) })).into_response(),
        Err(e) => resposta_erro(e),
    }
}

/// F49.8: a última ata da sala (só do tenant dono da sala).
async fn ler_ata(
    State(api): State<SalasApi>,
    Path(sala): Path<String>,
    quem: Identidade,
) -> Response {
    if !api.salas().existe(&sala, &quem.tenant) {
        return resposta_erro(ErroSala::SalaInexistente);
    }
    match travar(&api.atas).get(&sala) {
        Some((ata, md)) => Json(json!({ "ata": ata, "markdown": md })).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "a sala ainda não tem ata" })),
        )
            .into_response(),
    }
}

/// Rotas com login, para montar dentro de `/api/v1`.
pub fn rotas_api(api: SalasApi) -> Router {
    Router::new()
        .route("/salas", post(criar_sala))
        .route(
            "/salas/agenda",
            post(crate::sala_agenda::marcar).get(crate::sala_agenda::listar),
        )
        .route(
            "/salas/agenda/:id",
            axum::routing::delete(crate::sala_agenda::desmarcar),
        )
        .route("/salas/:id/convites", post(criar_convite))
        .route("/salas/:id/ata", get(ler_ata))
        .with_state(api)
}

/// Rota pública do WebSocket de sinalização (fora de `/api/v1`).
pub fn rotas_publicas(api: SalasApi) -> Router {
    Router::new()
        .route("/sala/:id/sinal", get(sinal))
        .with_state(api)
}

async fn sinal(
    State(api): State<SalasApi>,
    Path(sala): Path<String>,
    origem: Option<ConnectInfo<SocketAddr>>,
    ws: WebSocketUpgrade,
) -> Response {
    let origem = origem.map_or("desconhecida".to_string(), |ConnectInfo(a)| {
        a.ip().to_string()
    });
    ws.max_message_size(MAX_MENSAGEM)
        .on_upgrade(move |socket| conexao(api, sala, origem, socket))
}

#[derive(Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum SinalSfu {
    SfuOferta { sdp: String },
    SfuResposta { sdp: String },
}

#[derive(Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum PedidoAta {
    GerarAta,
}

#[derive(Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum Entrada {
    Entrar {
        convite: String,
        nome: String,
    },
    /// F78.10: quem caiu volta com o passe que recebeu ao ser aprovado.
    Voltar {
        passe: String,
    },
}

/// Próxima mensagem de texto do cliente; `None` quando a conexão acaba.
async fn proximo_texto(rx: &mut SplitStream<WebSocket>) -> Option<String> {
    while let Some(Ok(msg)) = rx.next().await {
        match msg {
            Message::Text(t) => return Some(t),
            Message::Close(_) => return None,
            _ => {}
        }
    }
    None
}

async fn conexao(api: SalasApi, sala: String, origem: String, socket: WebSocket) {
    let (mut para_cliente, mut do_cliente) = socket.split();
    let (tx, mut fila) = mpsc::unbounded_channel::<Message>();
    let envio = tokio::spawn(async move {
        while let Some(msg) = fila.recv().await {
            let fechar = matches!(msg, Message::Close(_));
            if para_cliente.send(msg).await.is_err() || fechar {
                break;
            }
        }
    });

    let id = match tokio::time::timeout(PRAZO_ENTRADA, proximo_texto(&mut do_cliente)).await {
        Ok(Some(t)) => entrar(&api, &sala, &origem, &t, &tx, api.turn().await),
        _ => Err("a entrada não chegou a tempo".to_string()),
    };
    let id = match id {
        Ok(id) => id,
        Err(motivo) => {
            let _ = tx.send(erro(motivo));
            let _ = tx.send(Message::Close(None));
            drop(tx);
            let _ = envio.await;
            return;
        }
    };

    let mut no_sfu = false;
    let mut montagem = crate::sala_tela::Montagem::default();
    while let Some(t) = proximo_texto(&mut do_cliente).await {
        if let Ok(crate::sala_tela::PedidoTela::TelaParte { n, total, dados }) =
            serde_json::from_str(&t)
        {
            let pronta = if api.cifrada(&sala) {
                Err(SALA_CIFRADA.into())
            } else if api.salas().aprovado(&sala, &id) {
                montagem.por(n, total, dados)
            } else {
                Err("só quem está na chamada mostra a tela".into())
            };
            let guardada = match pronta {
                Ok(Some(foto)) => api.guardar_tela(&sala, &id, foto),
                Ok(None) => Ok(()),
                Err(e) => Err(e),
            };
            if let Err(e) = guardada {
                let _ = tx.send(erro(e));
            }
            continue;
        }
        if let Ok(pedido) = serde_json::from_str::<crate::sala_controle::PedidoControle>(&t) {
            let papel = api
                .salas()
                .participantes(&sala)
                .into_iter()
                .find(|p| p.id == id)
                .map(|p| p.papel);
            let r = match (&api.controle, papel) {
                (None, _) => Err("o controle remoto está desligado neste zylos".to_string()),
                (Some(_), None) => Err("só quem está na chamada pede o controle".to_string()),
                (Some(c), Some(papel)) => c.pedido(&sala, &id, papel == Papel::Dono, pedido),
            };
            match r {
                Ok(m) => api.avisar_controle(&sala, m),
                Err(e) => {
                    let _ = tx.send(erro(e));
                }
            }
            continue;
        }
        if let Ok(PedidoMls::Mls { para, dados }) = serde_json::from_str(&t) {
            if let Err(e) = repassar_mls(&api, &sala, &id, para, dados) {
                let _ = tx.send(erro(e));
            }
            continue;
        }
        if serde_json::from_str::<PedidoAta>(&t).is_ok() {
            if api.cifrada(&sala) {
                let _ = tx.send(erro(SALA_CIFRADA));
            } else {
                api.gerar_ata(&sala, &id, &tx);
            }
            continue;
        }
        if let Ok(sinal) = serde_json::from_str::<SinalSfu>(&t) {
            sinal_sfu(&api, &sala, &id, sinal, &tx, &mut no_sfu);
            continue;
        }
        let Ok(pedido) = serde_json::from_str::<Pedido>(&t) else {
            let _ = tx.send(erro("mensagem inválida: esperado um pedido em JSON"));
            continue;
        };
        if api.cifrada(&sala)
            && matches!(
                pedido,
                Pedido::PedirGravacao | Pedido::Escuta { ligada: true }
            )
        {
            let _ = tx.send(erro(SALA_CIFRADA));
            continue;
        }
        let aprovar = matches!(pedido, Pedido::Aprovar { .. });
        let decidido = api.salas().decidir(&sala, &id, pedido);
        match decidido {
            Ok(envios) => {
                let turn = if aprovar { api.turn().await } else { None };
                api.entregar(&sala, envios, turn);
                api.ajustar_escuta(&sala);
                api.ajustar_gravacao(&sala);
            }
            Err(e) => {
                let _ = tx.send(erro(e));
            }
        }
    }

    envio.abort();
    if let (true, Some(sfu)) = (no_sfu, api.sfu()) {
        sfu.enviar(Comando::Sair {
            sala: sala.clone(),
            pessoa: id.clone(),
        });
    }
    travar(&api.conexoes).remove(&(sala.clone(), id.clone()));
    if let Some(c) = api.controle.clone() {
        let dono = api
            .salas()
            .participantes(&sala)
            .into_iter()
            .any(|p| p.id == id && p.papel == Papel::Dono);
        let m = c.saiu(&sala, &id, dono);
        api.avisar_controle(&sala, m);
    }
    let saida = api.salas().sair(&sala, &id);
    api.entregar(&sala, saida, None);
    api.ajustar_escuta(&sala);
    api.ajustar_gravacao(&sala);
    // Sala vazia: a transcrição não fica guardada (a ata, se houver, fica).
    if api.salas().participantes(&sala).is_empty() {
        travar(&api.transcricoes).remove(&sala);
        travar(&api.telas).remove(&sala);
    }
}

/// Oferta ou resposta para o SFU; só de quem está na chamada.
fn sinal_sfu(
    api: &SalasApi,
    sala: &str,
    id: &str,
    sinal: SinalSfu,
    tx: &mpsc::UnboundedSender<Message>,
    no_sfu: &mut bool,
) {
    let Some(sfu) = api.sfu() else {
        let _ = tx.send(erro("esta sala não tem servidor de mídia"));
        return;
    };
    if !api.salas().aprovado(sala, id) {
        let _ = tx.send(erro("só quem está na chamada fala com o servidor de mídia"));
        return;
    }
    *no_sfu = true;
    let (sala, pessoa) = (sala.to_string(), id.to_string());
    let comando = match sinal {
        SinalSfu::SfuOferta { sdp } | SinalSfu::SfuResposta { sdp } if sdp.len() > MAX_SDP => {
            let _ = tx.send(erro("SDP grande demais"));
            return;
        }
        SinalSfu::SfuOferta { sdp } => Comando::Oferta {
            sala,
            pessoa,
            sdp,
            tx: tx.clone(),
        },
        SinalSfu::SfuResposta { sdp } => Comando::Resposta { sala, pessoa, sdp },
    };
    sfu.enviar(comando);
}

/// F78.10: fecha a conexão antiga de quem voltou, se o servidor ainda a tinha por viva.
fn desligar(api: &SalasApi, sala: &str, id: &str) {
    if let Some(tx) = travar(&api.conexoes).remove(&(sala.to_string(), id.to_string())) {
        let _ = tx.send(Message::Close(None));
    }
    if let Some(sfu) = api.sfu() {
        sfu.enviar(Comando::Sair {
            sala: sala.to_string(),
            pessoa: id.to_string(),
        });
    }
}

/// Trata a 1ª mensagem: registra a conexão e entrega os avisos da entrada.
fn entrar(
    api: &SalasApi,
    sala: &str,
    origem: &str,
    t: &str,
    tx: &mpsc::UnboundedSender<Message>,
    turn: Option<&Turn>,
) -> Result<String, String> {
    let agora = Utc::now();
    let (id, envios) = match serde_json::from_str::<Entrada>(t) {
        Ok(Entrada::Entrar { convite, nome }) => {
            let entrou = api.salas().entrar(sala, &convite, &nome, origem, agora);
            entrou.map_err(|e| e.to_string())?
        }
        Ok(Entrada::Voltar { passe }) => {
            let voltou = api.salas().voltar(sala, &passe, agora);
            let (id, antigo, envios) = voltou.map_err(|e| e.to_string())?;
            desligar(api, sala, &antigo);
            (id, envios)
        }
        Err(_) => {
            return Err(r#"envie primeiro {"tipo":"entrar","convite":"…","nome":"…"}"#.into());
        }
    };
    travar(&api.conexoes).insert((sala.to_string(), id.clone()), tx.clone());
    api.entregar(sala, envios, turn);
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precos_vem_do_ambiente_e_valor_ruim_fica_no_padrao() {
        let p = precos_de(|n| match n {
            "ZYLOS_SALA_PRECO_BANDA_GB" => Some("0,12".into()),
            "ZYLOS_SALA_PRECO_GPU_HORA" => Some("-3".into()),
            "ZYLOS_SALA_PRECO_ATA" => Some("abc".into()),
            _ => None,
        });
        let d = zylos_contrato::sala_custo::Precos::default();
        assert_eq!(p.banda_gb, 0.12);
        assert_eq!(p.gpu_hora, d.gpu_hora);
        assert_eq!(p.ata, d.ata);
        assert_eq!(precos_json(&p)["tipo"], "precos");
    }

    /// Responde devagar, repetindo a pergunta.
    struct Repete;

    #[async_trait::async_trait]
    impl Redator for Repete {
        async fn redigir(&self, _: &str, pedido: &str) -> Result<String, String> {
            tokio::time::sleep(Duration::from_millis(100)).await;
            let pergunta = pedido.rsplit("\">").next().unwrap_or_default();
            Ok(pergunta.trim_end_matches("</pergunta>").to_string())
        }
    }

    /// Ana e Bia na chamada, com o agente ligado; o que chega à tela de cada uma.
    fn reuniao() -> (
        SalasApi,
        String,
        [mpsc::UnboundedReceiver<Message>; 2],
        [String; 2],
    ) {
        let api = SalasApi {
            respondedor: Some(Arc::new(Repete)),
            ..SalasApi::default()
        };
        let (sala, link) = api.salas().criar("t", "ana", Utc::now()).unwrap();
        let entrar = |nome: &str| {
            let (id, _) = api
                .salas()
                .entrar(&sala, &link, nome, nome, Utc::now())
                .unwrap();
            let (tx, rx) = mpsc::unbounded_channel();
            travar(&api.conexoes).insert((sala.clone(), id.clone()), tx);
            (id, rx)
        };
        let ((ana, tela_ana), (bia, tela_bia)) = (entrar("Ana"), entrar("Bia"));
        api.salas()
            .decidir(&sala, &ana, Pedido::Escuta { ligada: true })
            .unwrap();
        (api, sala, [tela_ana, tela_bia], [ana, bia])
    }

    fn diz(api: &SalasApi, sala: &str, pessoa: &str, texto: &str) {
        let fala = Fala {
            pessoa: pessoa.into(),
            texto: texto.into(),
        };
        api.publicar_fala(sala, fala);
    }

    /// Os avisos do agente que já chegaram, sem a transcrição.
    fn avisos(tela: &mut mpsc::UnboundedReceiver<Message>) -> Vec<String> {
        let mut lidos = Vec::new();
        while let Ok(Message::Text(t)) = tela.try_recv() {
            let v: serde_json::Value = serde_json::from_str(&t).unwrap();
            match v["tipo"].as_str().unwrap() {
                "agente_fala" => lidos.push(format!("fala: {}", v["texto"].as_str().unwrap())),
                "agente_estado" => lidos.push(format!("pensando: {}", v["pensando"])),
                "agente_baixa" => lidos.push(format!("baixa: {}", v["baixa"])),
                "agente_cala" => lidos.push("cala".into()),
                _ => {}
            }
        }
        lidos
    }

    #[tokio::test]
    async fn f102_segundo_chamado_e_atendido_e_a_mesma_pessoa_corrige() {
        let (api, sala, [mut tela, _], [ana, bia]) = reuniao();
        diz(&api, &sala, &ana, "Zylos, qual é o prazo?");
        diz(&api, &sala, &bia, "Zylos, e a multa?");
        diz(&api, &sala, &ana, "Zilus, o prazo do outro contrato");
        tokio::time::sleep(Duration::from_millis(600)).await;
        let falas: Vec<String> = avisos(&mut tela)
            .into_iter()
            .filter(|a| a != "pensando: true")
            .collect();
        assert_eq!(
            falas,
            [
                "fala: Zilus, o prazo do outro contrato",
                "pensando: false",
                "fala: Zylos, e a multa?"
            ]
        );
    }

    #[tokio::test]
    async fn f102_quem_fala_por_cima_cala_o_agente_para_todos() {
        let (api, sala, telas, [_, bia]) = reuniao();
        let falando = |v: &mut Vez| {
            v.falou(
                "O contrato termina na sexta.",
                Duration::from_secs(9),
                std::time::Instant::now(),
            );
        };
        api.vez(&sala, falando);
        api.alguem_falou(&sala);
        diz(&api, &sala, &bia, "Aham.");
        diz(&api, &sala, &bia, "Para.");
        api.vez(&sala, falando);
        diz(&api, &sala, &bia, "Zylos, e a multa?");
        for mut tela in telas {
            assert_eq!(
                avisos(&mut tela),
                [
                    "baixa: true",
                    "baixa: false",
                    "cala",
                    "pensando: false",
                    "cala",
                    "pensando: true"
                ]
            );
        }
        diz(&api, &sala, &bia, "Zylos, deixa pra lá.");
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(!api.vez(&sala, |v| v.pensando()));
    }
}
