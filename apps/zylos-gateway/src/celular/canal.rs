//! Canal WebSocket do celular (F29): o aparelho abre `GET /celular/canal` e o
//! gateway manda ações; o celular responde com `Resultado`/`Situacao`/`Batimento`.
//!
//! O laço é uma tarefa por conexão. O `Drop` de `GuardaDesligar` garante o
//! `canais.desligar` mesmose a tarefa for largada sem passar pelo fim do laço.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{
    ws::{Message, WebSocket, WebSocketUpgrade},
    State,
};
use axum::response::Response;
use axum::Extension;
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::sync::{mpsc, oneshot};
use tokio::time::timeout;
use zylos_celular_canal::{Acao, Desfecho, DoCelular, DoPc, BATIMENTO_S, MAX_MENSAGEM, VERSAO};
use zylos_ferramentas::mobile::remoto::{AparelhoRemoto, CelularLigado, Celulares};

use crate::celular::aparelhos::CanaisCelular;
use crate::relay_api::{AparelhoAtivo, RelayState};

/// Prazo para o `Hello` chegar depois do upgrade.
const PRAZO_HELLO_S: u64 = 10;
/// Prazo de cada envio ao celular (o celular que não lê não prende a tarefa).
const PRAZO_ENVIO: Duration = Duration::from_secs(10);
/// Quantas mensagens ruins seguidas fecham a conexão.
const RUINS_SEGUIDAS: u32 = 5;
/// Silêncio máximo antes de considerar a conexão caída: `3 * BATIMENTO_S - 1` s.
const SILENCIO_MAX: Duration = Duration::from_secs(3 * BATIMENTO_S - 1);

/// Canais abertos por id de aparelho. `pedir` espera a resposta do celular.
pub struct CanaisCelular {
    /// id do aparelho -> (conexão, contador de mensagens ruins).
    abertos: Mutex<HashMap<String, Conexao>>,
}

struct Conexao {
    /// Envia uma ação e espera o `Desfecho` correspondente.
    pedir: mpsc::Sender<Pedido>,
    /// Última mensagem recebida (texto, ping ou pong) — base do relógio de queda.
    ultimo: Instant,
    /// Mensagens ruins seguidas (JSON ruim ou binário).
    ruins: u32,
}

/// Pedido de ação: o receptor responde pelo `responder` quando o `Resultado` chega.
pub struct Pedido {
    pub id: String,
    pub prazo_ms: u64,
    pub acao: Acao,
    pub responder: oneshot::Sender<Desfecho>,
}

impl CanaisCelular {
    pub fn novo() -> Self {
        Self {
            abertos: Mutex::new(HashMap::new()),
        }
    }

    /// Registra a conexão e devolve o canal de pedidos. Se já havia um, o antigo é
    /// substituído (o receptor antigo morre sozinho quando o canal fecha).
    pub fn ligar(&self, id: &str, pedir: mpsc::Sender<Pedido>) -> mpsc::Receiver<Pedido> {
        let (tx, rx) = mpsc::channel(16);
        let mut abertos = self.abertos.lock().unwrap_or_else(|p| p.into_inner());
        abertos.insert(
            id.to_string(),
            Conexao {
                pedir: tx,
                ultimo: Instant::now(),
                ruins: 0,
            },
        );
        rx
    }

    /// Remove a conexão só se for a mesma que está registrada (não apaga uma nova).
    pub fn desligar(&self, id: &str, pedir: &mpsc::Sender<Pedido>) {
        let mut abertos = self.abertos.lock().unwrap_or_else(|p| p.into_inner());
        if abertos.get(id).is_some_and(|c| c.pedir.same_channel(pedir)) {
            abertos.remove(id);
        }
    }

    /// Envia uma ação e espera o `Desfecho`. `Ok(None)` = sem conexão aberta.
    pub async fn pedir(
        &self,
        id: &str,
        acao: Acao,
        prazo: Duration,
    ) -> Result<Option<Desfecho>, String> {
        let pedir = {
            let abertos = self.abertos.lock().unwrap_or_else(|p| p.into_inner());
            let Some(c) = abertos.get(id) else {
                return Ok(None);
            };
            c.pedir.clone()
        };
        let (responder, recebido) = oneshot::channel();
        let pedido = Pedido {
            id: String::new(),
            prazo_ms: prazo.as_millis().min(u64::MAX as u128) as u64,
            acao,
            responder,
        };
        pedir
            .send(pedido)
            .await
            .map_err(|_| "canal fechado".to_string())?;
        match timeout(prazo, recebido).await {
            Ok(Ok(d)) => Ok(Some(d)),
            Ok(Err(_)) => Err("canal fechado".to_string()),
            Err(_) => Err("prazo vencido".to_string()),
        }
    }
}

impl Default for CanaisCelular {
    fn default() -> Self {
        Self::novo()
    }
}

/// Ponte entre o `Celulares` (quem usa o canal) e os canais abertos.
pub struct PonteCelular {
    pub canais: Arc<CanaisCelular>,
    pub store: Arc<crate::relay_api::RelayStore>,
}

#[async_trait::async_trait]
impl Celulares for PonteCelular {
    fn ligados(&self, _tenant: Option<&str>) -> Vec<CelularLigado> {
        // O store não guarda o estado do canal; a lista vem dos canais abertos.
        let abertos = self
            .canais
            .abertos
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        abertos
            .keys()
            .map(|id| CelularLigado {
                id: id.clone(),
                nome: String::new(),
                controle: false,
                permitido: false,
            })
            .collect()
    }

    async fn pedir(
        &self,
        _tenant: Option<&str>,
        id: &str,
        acao: Acao,
        prazo: Duration,
        _c: &crate::cancelamento::Cancelamento,
    ) -> Result<Desfecho, String> {
        match self.canais.pedir(id, acao, prazo).await? {
            Some(d) => Ok(d),
            None => Err(format!("celular {id} não conectado")),
        }
    }
}

/// Guarda que chama `canais.desligar` ao cair, mesmo se a tarefa for largada.
struct GuardaDesligar {
    canais: Arc<CanaisCelular>,
    id: String,
    pedir: mpsc::Sender<Pedido>,
}

impl Drop for GuardaDesligar {
    fn drop(&mut self) {
        self.canais.desligar(&self.id, &self.pedir);
    }
}

/// `GET /celular/canal`: exige `Extension<AparelhoAtivo>` (posta por `so_celular`).
pub async fn canal(
    State(state): State<RelayState>,
    Extension(aparelho): Extension<AparelhoAtivo>,
    ws: WebSocketUpgrade,
) -> Response {
    ws.max_message_size(MAX_MENSAGEM)
        .max_write_buffer_size(MAX_MENSAGEM)
        .on_upgrade(move |socket| laço(state, aparelho, socket))
}

async fn laço(state: RelayState, aparelho: AparelhoAtivo, mut socket: WebSocket) -> () {
    let id = aparelho.id.clone();
    let canais = state.canais.clone();
    let (pedir, mut pedidos) = canais.ligar(&id, mpsc::Sender::new());
    // A guarda desliga no Drop, mesmo se o laço for largado no meio.
    let _guarda = GuardaDesligar {
        canais: canais.clone(),
        id: id.clone(),
        pedir: pedir.clone(),
    };

    // Espera o Hello por 10 s.
    let primeiro = match timeout(Duration::from_secs(PRAZO_HELLO_S), socket.next()).await {
        Ok(Some(Ok(Message::Text(t)))) => t,
        Ok(Some(Ok(Message::Ping(_)))) | Ok(Some(Ok(Message::Pong(_)))) => {
            // Ping/pong antes do Hello não contam como primeira mensagem.
            return laço_após_ping(state, aparelho, socket, canais, pedir, pedidos).await;
        }
        Ok(Some(Ok(_))) => {
            let _ = enviar(
                &mut socket,
                &DoPc::Erro {
                    codigo: "hello".to_string(),
                    mensagem: "primeira mensagem deve ser Hello".to_string(),
                },
            )
            .await;
            return;
        }
        Ok(Some(Err(_))) | Ok(None) | Err(_) => return,
    };

    let hello: DoCelular = match serde_json::from_str(&primeiro) {
        Ok(h) => h,
        Err(_) => {
            let _ = enviar(
                &mut socket,
                &DoPc::Erro {
                    codigo: "hello".to_string(),
                    mensagem: "primeira mensagem deve ser Hello".to_string(),
                },
            )
            .await;
            return;
        }
    };
    let DoCelular::Hello { versao, .. } = hello else {
        let _ = enviar(
            &mut socket,
            &DoPc::Erro {
                codigo: "hello".to_string(),
                mensagem: "primeira mensagem deve ser Hello".to_string(),
            },
        )
        .await;
        return;
    };
    if versao != VERSAO {
        let _ = enviar(
            &mut socket,
            &DoPc::Erro {
                codigo: "versao".to_string(),
                mensagem: format!("versão esperada {VERSAO}, recebida {versao}"),
            },
        )
        .await;
        return;
    }

    if enviar(&mut socket, &DoPc::Bemvindo { versao: VERSAO })
        .await
        .is_err()
    {
        return;
    }
    tracing::info!(target: "auditoria", id = %id, "celular: canal ligado");

    laço_principal(state, aparelho, socket, canais, pedir, pedidos).await;
}

/// Ping/pong antes do Hello: descarta e volta a esperar o Hello.
async fn laço_após_ping(
    state: RelayState,
    aparelho: AparelhoAtivo,
    mut socket: WebSocket,
    canais: Arc<CanaisCelular>,
    pedir: mpsc::Sender<Pedido>,
    mut pedidos: mpsc::Receiver<Pedido>,
) {
    let id = aparelho.id.clone();
    let _guarda = GuardaDesligar {
        canais: canais.clone(),
        id: id.clone(),
        pedir: pedir.clone(),
    };
    let primeiro = match timeout(Duration::from_secs(PRAZO_HELLO_S), socket.next()).await {
        Ok(Some(Ok(Message::Text(t)))) => t,
        _ => return,
    };
    let Ok(hello) = serde_json::from_str::<DoCelular>(&primeiro) else {
        let _ = enviar(
            &mut socket,
            &DoPc::Erro {
                codigo: "hello".to_string(),
                mensagem: "primeira mensagem deve ser Hello".to_string(),
            },
        )
        .await;
        return;
    };
    let DoCelular::Hello { versao, .. } = hello else {
        let _ = enviar(
            &mut socket,
            &DoPc::Erro {
                codigo: "hello".to_string(),
                mensagem: "primeira mensagem deve ser Hello".to_string(),
            },
        )
        .await;
        return;
    };
    if versao != VERSAO {
        let _ = enviar(
            &mut socket,
            &DoPc::Erro {
                codigo: "versao".to_string(),
                mensagem: format!("versão esperada {VERSAO}, recebida {versao}"),
            },
        )
        .await;
        return;
    }
    if enviar(&mut socket, &DoPc::Bemvindo { versao: VERSAO })
        .await
        .is_err()
    {
        return;
    }
    tracing::info!(target: "auditoria", id = %id, "celular: canal ligado");
    laço_principal(state, aparelho, socket, canais, pedir, pedidos).await;
}

async fn laço_principal(
    state: RelayState,
    aparelho: AparelhoAtivo,
    mut socket: WebSocket,
    canais: Arc<CanaisCelular>,
    pedir: mpsc::Sender<Pedido>,
    mut pedidos: mpsc::Receiver<Pedido>,
) {
    let id = aparelho.id.clone();
    let _guarda = GuardaDesligar {
        canais: canais.clone(),
        id: id.clone(),
        pedir: pedir.clone(),
    };
    let mut ultimo = Instant::now();
    let mut ruins: u32 = 0;
    let mut relogio = tokio::time::interval(Duration::from_secs(BATIMENTO_S));
    relogio.tick().await; // primeiro tique imediato: já conferido no Hello

    loop {
        tokio::select! {
         pedido = pedidos.recv() => {
        let Some(pedido) = pedido else { break };
          let msg = DoPc::Acao {
         id: pedido.id.clone(),
           prazo_ms: pedido.prazo_ms,
          acao: pedido.acao,
        };
         if enviar(&mut socket, &msg).await.is_err() {
        let _ = pedido.responder.send(Desfecho::Falhou {
           erro: "envio falhou".to_string(),
        });
         break;
        }
          }
         msg = socket.next() => {
          let Some(msg) = msg else { break };
         match msg {
          Ok(Message::Text(t)) => {
        ultimo = Instant::now();
         match serde_json::from_str::<DoCelular>(&t) {
          Ok(DoCelular::Resultado { id: rid, desfecho }) => {
            // Responde ao pedido pendente com esse id.
           if let Some(p) = pedidos_pendentes().remove(&rid) {
          let _ = p.responder.send(desfecho);
         }
        }
          Ok(DoCelular::Situacao { .. }) | Ok(DoCelular::Batimento) => {}
           Ok(DoCelular::Hello {.. }) => {}
         Err(_) => {
          ruins += 1;
            if ruins >= RUINS_SEGUIDAS { break; }
         }
         }
        }
          Ok(Message::Binary(_)) => {
         ultimo = Instant::now();
        ruins += 1;
        if ruins >= RUINS_SEGUIDAS { break; }
        }
         Ok(Message::Ping(_)) | Ok(Message::Pong(_)) => {
        ultimo = Instant::now();
        }
         Ok(Message::Close(_)) | Err(_) => break,
        }
          }
        _ = relogio.tick() => {
          // Queda: nada recebido há mais de 3 * BATIMENTO_S - 1 s.
         if ultimo.elapsed() > SILENCIO_MAX {
          tracing::info!(target: "auditoria", id = %id, motivo = "silencio", "celular: canal desligado");
        break;
        }
        if enviar(&mut socket, &DoPc::Batimento).await.is_err() {
         break;
         }
          // Reconfere o aparelho no banco (fora do executor).
        let store = state.store.clone();
         let id2 = id.clone();
         let estado = tokio::task::spawn_blocking(move || {
            store.ativo_por_id(&id2)
         }).await;
         match estado {
         Ok(Ok(Some(_))) => {}
         Ok(Ok(None)) => {
        let _ = enviar(&mut socket, &DoPc::Erro {
         codigo: "revogado".to_string(),
          mensagem: "aparelho revogado".to_string(),
          }).await;
        tracing::info!(target: "auditoria", id = %id, motivo = "revogado", "celular: canal desligado");
         break;
         }
         _ => {} // erro do banco não derruba
          }
         }
        }
    }
}

/// Pedidos pendentes por id, para o `Resultado` achar o `responder`.
fn pedidos_pendentes() -> &'static mut HashMap<String, Pedido> {
    static PENDENTES: std::sync::LazyLock<Mutex<HashMap<String, Pedido>>> =
        std::sync::LazyLock::new(|| Mutex::new(HashMap::new()));
    &mut PENDENTES.lock().unwrap_or_else(|p| p.into_inner())
}

async fn enviar(socket: &mut WebSocket, msg: &DoPc) -> Result<(), axum::Error> {
    let texto = serde_json::to_string(msg).map_err(|_| axum::Error::new("json"))?;
    timeout(PRAZO_ENVIO, socket.send(Message::Text(texto)))
        .await
        .map_err(|_| axum::Error::new("prazo de envio"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silencio_max_e_14s() {
        assert_eq!(SILENCIO_MAX, Duration::from_secs(14));
    }

    #[test]
    fn desligar_nao_apaga_conexao_nova() {
        let canais = CanaisCelular::novo();
        let (tx1, _rx1) = mpsc::channel::<Pedido>(1);
        let (tx2, _rx2) = mpsc::channel::<Pedido>(1);
        canais.ligar("a", tx1.clone());
        canais.ligar("a", tx2.clone());
        canais.desligar("a", &tx1);
        assert!(canais.abertos.lock().unwrap().contains_key("a"));
    }
}
