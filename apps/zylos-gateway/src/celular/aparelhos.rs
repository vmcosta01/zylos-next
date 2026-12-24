use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::{mpsc, oneshot, OwnedSemaphorePermit, Semaphore};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;
use zylos_celular_canal::{Acao, Desfecho, DoPc, Motivo};

use crate::celular::canal::Ligado;
use crate::identidade::TENANT_LOCAL;
use crate::relay_api::{RelayError, RelayStore};

/// Quantas ações por segundo um aparelho aceita (espera, não erro).
const POR_SEGUNDO: usize = 10;
/// Capacidade da fila de saída de cada conexão.
const FILA: usize = 32;

#[derive(Debug)]
struct Pendente {
    /// Só a conexão que enviou a ação pode responder.
    conexao: u64,
    /// Recebedor da resposta; `None` depois de entregue.
    resposta: Option<oneshot::Sender<Desfecho>>,
}

#[derive(Debug)]
struct Conexao {
    nome: String,
    capacidades: Vec<String>,
    controle: bool,
    /// Fila de saída para o WebSocket.
    saida: mpsc::Sender<DoPc>,
    /// Uma ação por vez: quem espera segura o semáforo.
    vez: Arc<Semaphore>,
    /// Limite de 10 ações/s: um permit por ação, reposto a cada segundo.
    ritmo: Arc<Semaphore>,
    /// Ação em andamento, se houver.
    pendente: Option<Pendente>,
}

impl Conexao {
    fn nova(
        nome: String,
        capacidades: Vec<String>,
        controle: bool,
    ) -> (Self, mpsc::Receiver<DoPc>) {
        let (saida, receptor) = mpsc::channel(FILA);
        let conexao = Self {
            nome,
            capacidades,
            controle,
            saida,
            vez: Arc::new(Semaphore::new(1)),
            ritmo: Arc::new(Semaphore::new(POR_SEGUNDO)),
            pendente: None,
        };
        (conexao, receptor)
    }
}

/// Canais ligados, em memória. Um aparelho tem no máximo uma conexão.
#[derive(Default)]
pub struct CanaisCelular {
    /// Chave: `(tenant, id)`.
    mapa: Mutex<HashMap<(String, String), Conexao>>,
    /// Próximo número de conexão; nunca repete.
    proximo: Mutex<u64>,
}

impl CanaisCelular {
    pub fn new() -> Self {
        Self::default()
    }

    /// Liga o aparelho; se já havia conexão dele, a antiga cai (o receptor dela fecha) e quem
    /// esperava recebe erro.
    pub fn ligar(
        &self,
        tenant: &str,
        id: &str,
        nome: &str,
        capacidades: Vec<String>,
        controle: bool,
    ) -> (u64, mpsc::Receiver<DoPc>) {
        let (conexao, receptor) = Conexao::nova(nome.to_owned(), capacidades, controle);
        let numero = {
            let mut proximo = self.proximo.lock().unwrap_or_else(|p| p.into_inner());
            *proximo += 1;
            *proximo
        };
        let antiga = {
            let mut mapa = self.mapa.lock().unwrap_or_else(|p| p.into_inner());
            mapa.insert((tenant.to_owned(), id.to_owned()), conexao)
        };
        if let Some(mut antiga) = antiga {
            // Fecha a fila: o receptor da antiga fecha e o `pedir` em andamento acorda.
            drop(antiga.saida);
            if let Some(pendente) = antiga.pendente.take() {
                let _ = pendente.resposta.send(Desfecho::Falhou {
                    erro: "conexão substituída".to_owned(),
                });
            }
        }
        (numero, receptor)
    }

    /// Desliga só se ainda for a mesma conexão.
    pub fn desligar(&self, id: &str, conexao: u64) {
        let mut mapa = self.mapa.lock().unwrap_or_else(|p| p.into_inner());
        let chave = mapa.keys().find(|(_, aparelho)| aparelho == id).cloned();
        let Some(chave) = chave else { return };
        let Some(entrada) = mapa.get_mut(&chave) else {
            return;
        };
        if entrada
            .pendente
            .as_ref()
            .is_some_and(|p| p.conexao == conexao)
        {
            // A conexão que caiu era a dona do pendente: entrega o erro e sai.
            if let Some(pendente) = entrada.pendente.take() {
                let _ = pendente.resposta.send(Desfecho::Falhou {
                    erro: "conexão fechada".to_owned(),
                });
            }
        }
        // Só remove se a conexão atual for a mesma que caiu.
        if entrada.pendente.is_none() && entrada.saida.is_closed() {
            mapa.remove(&chave);
        }
    }

    /// Revogado: qualquer conexão.
    pub fn derrubar(&self, id: &str) {
        let mut mapa = self.mapa.lock().unwrap_or_else(|p| p.into_inner());
        let chaves: Vec<(String, String)> = mapa
            .keys()
            .filter(|(_, aparelho)| aparelho == id)
            .cloned()
            .collect();
        for chave in chaves {
            if let Some(mut entrada) = mapa.remove(&chave) {
                drop(entrada.saida);
                if let Some(pendente) = entrada.pendente.take() {
                    let _ = pendente.resposta.send(Desfecho::Falhou {
                        erro: "aparelho revogado".to_owned(),
                    });
                }
            }
        }
    }

    /// Atualiza o controle de uma conexão; só vale se for a mesma.
    pub fn situacao(&self, id: &str, conexao: u64, controle: bool) {
        let mut mapa = self.mapa.lock().unwrap_or_else(|p| p.into_inner());
        let chave = mapa.keys().find(|(_, aparelho)| aparelho == id).cloned();
        let Some(chave) = chave else { return };
        let Some(entrada) = mapa.get_mut(&chave) else {
            return;
        };
        if entrada
            .pendente
            .as_ref()
            .is_some_and(|p| p.conexao == conexao)
        {
            entrada.controle = controle;
        }
    }

    /// Entrega o desfecho de uma ação. `false` = duplicado, atrasado ou desconhecido.
    pub fn resultado(&self, id: &str, conexao: u64, acao: &str, d: Desfecho) -> bool {
        let mut mapa = self.mapa.lock().unwrap_or_else(|p| p.into_inner());
        let chave = mapa.keys().find(|(_, aparelho)| aparelho == id).cloned();
        let Some(chave) = chave else {
            tracing::warn!(target: "auditoria", id, acao, conexao, "resultado de aparelho desconhecido");
            return false;
        };
        let Some(entrada) = mapa.get_mut(&chave) else {
            return false;
        };
        let Some(pendente) = entrada.pendente.take() else {
            tracing::warn!(target: "auditoria", id, acao, conexao, "resultado duplicado ou atrasado");
            return false;
        };
        if pendente.conexao != conexao {
            tracing::warn!(target: "auditoria", id, acao, conexao, "resultado de outra conexão");
            return false;
        }
        let _ = pendente.resposta.send(d);
        true
    }

    /// Aparelhos ligados de um tenant.
    pub fn online(&self, tenant: &str) -> Vec<Ligado> {
        let mapa = self.mapa.lock().unwrap_or_else(|p| p.into_inner());
        mapa.iter()
            .filter(|((t, _), _)| t == tenant)
            .map(|((_, id), c)| Ligado {
                id: id.clone(),
                nome: c.nome.clone(),
                controle: c.controle,
                capacidades: c.capacidades.clone(),
            })
            .collect()
    }

    /// Pede uma ação ao aparelho. Uma por vez; espera conta no prazo.
    pub async fn pedir(
        &self,
        tenant: &str,
        id: &str,
        acao: Acao,
        prazo: Duration,
        c: &CancellationToken,
    ) -> Result<Desfecho, String> {
        acao.validar().map_err(|e| format!("ação inválida: {e}"))?;
        let (vez, ritmo) = {
            let mapa = self.mapa.lock().unwrap_or_else(|p| p.into_inner());
            let Some(entrada) = mapa.get(&(tenant.to_owned(), id.to_owned())) else {
                return Err("aparelho desligado".to_owned());
            };
            (entrada.vez.clone(), entrada.ritmo.clone())
        };
        // Espera a vez e o ritmo, dentro do prazo; cancelamento também conta.
        let (vez, ritmo) = tokio::select! {
        biased;
         _ = c.cancelled() => return Err("cancelado".to_owned()),
        r = vez.clone().acquire_owned() => match r {
           Ok(v) => (v, ritmo),
         Err(_) => return Err("conexão fechada".to_owned()),
        },
        r = ritmo.clone().acquire_owned() => match r {
          Ok(p) => (vez, p),
         Err(_) => return Err("conexão fechada".to_owned()),
         },
        };
        // A trava do mapa nunca atravessa um `await`.
        let (saida, resposta) = {
            let mut mapa = self.mapa.lock().unwrap_or_else(|p| p.into_inner());
            let Some(entrada) = mapa.get_mut(&(tenant.to_owned(), id.to_owned())) else {
                return Err("aparelho desligado".to_owned());
            };
            if entrada.pendente.is_some() {
                return Err("ação já em andamento".to_owned());
            }
            let (tx, rx) = oneshot::channel();
            entrada.pendente = Some(Pendente {
                conexao: 0,
                resposta: Some(tx),
            });
            (entrada.saida.clone(), rx)
        };
        let _ = vez;
        let _ = ritmo;
        let id_acao = Uuid::new_v4().to_string();
        let prazo_ms = prazo.as_millis().min(u64::MAX as u128) as u64;
        let envio = saida.send(DoPc::Acao {
            id: id_acao.clone(),
            prazo_ms,
            acao,
        });
        let mut guarda = GuardaPendente {
            canais: self,
            tenant: tenant.to_owned(),
            id: id.to_owned(),
            conexao: 0,
        };
        tokio::select! {
         biased;
        _ = c.cancelled() => Err("cancelado".to_owned()),
         _ = tokio::time::sleep(prazo) => Err("prazo vencido".to_owned()),
         r = envio => match r {
         Ok(()) => match resposta.await {
          Ok(d) => Ok(d),
         Err(_) => Err("conexão fechada".to_owned()),
        },
         Err(_) => Err("conexão fechada".to_owned()),
         },
        }
    }
}

/// Limpa o pendente em qualquer saída: resposta, prazo, cancelamento ou future largado.
struct GuardaPendente {
    canais: &'static CanaisCelular,
    tenant: String,
    id: String,
    conexao: u64,
}

impl Drop for GuardaPendente {
    fn drop(&mut self) {
        let mut mapa = self.canais.mapa.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(entrada) = mapa.get_mut(&(self.tenant.clone(), self.id.clone())) {
            if entrada
                .pendente
                .as_ref()
                .is_some_and(|p| p.conexao == self.conexao)
            {
                entrada.pendente = None;
            }
        }
    }
}

/// Ponte para as `mobile.*`: tenant `None` é o local; permissão vem do store.
pub struct PonteCelular {
    pub canais: Arc<CanaisCelular>,
    pub store: Arc<RelayStore>,
}

impl PonteCelular {
    pub fn new(canais: Arc<CanaisCelular>, store: Arc<RelayStore>) -> Self {
        Self { canais, store }
    }
}

impl zylos_ferramentas::mobile::remoto::Celulares for PonteCelular {
    fn ligados(
        &self,
        tenant: Option<&str>,
    ) -> Vec<zylos_ferramentas::mobile::remoto::CelularLigado> {
        let tenant = tenant.unwrap_or(TENANT_LOCAL);
        self.canais
            .online(tenant)
            .into_iter()
            .map(|l| zylos_ferramentas::mobile::remoto::CelularLigado {
                id: l.id,
                nome: l.nome,
                controle: l.controle,
                permitido: self.permitido(tenant, &l.id),
            })
            .collect()
    }

    async fn pedir(
        &self,
        tenant: Option<&str>,
        id: &str,
        acao: Acao,
        prazo: Duration,
        c: &CancellationToken,
    ) -> Result<Desfecho, String> {
        let tenant = tenant.unwrap_or(TENANT_LOCAL);
        if !self.permitido(tenant, id) {
            return Err("controle não permitido".to_owned());
        }
        self.canais.pedir(tenant, id, acao, prazo, c).await
    }
}

impl PonteCelular {
    /// Erro do banco = não permitido.
    fn permitido(&self, tenant: &str, id: &str) -> bool {
        let store = Arc::clone(&self.store);
        let tenant = tenant.to_owned();
        let id = id.to_owned();
        // SQLite é síncrono: roda fora da thread do runtime.
        let resultado = tokio::task::spawn_blocking(move || store.controle_permitido(&tenant, &id))
            .map(|r| r.unwrap_or(false))
            .unwrap_or(false);
        resultado
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Arc;
    use tokio::sync::mpsc;
    use zylos_celular_canal::{Acao, Desfecho, DoPc, Motivo};

    fn canais() -> Arc<CanaisCelular> {
        Arc::new(CanaisCelular::new())
    }

    fn tela() -> Acao {
        Acao::Tela
    }

    #[tokio::test]
    async fn ida_e_volta() {
        let canais = canais();
        let (conexao, mut receptor) =
            canais.ligar("t1", "cel-1", "Celular", vec!["tela".into()], true);
        let tarefa = tokio::spawn({
            let canais = Arc::clone(&canais);
            async move {
                canais
                    .pedir(
                        "t1",
                        "cel-1",
                        tela(),
                        Duration::from_secs(5),
                        &CancellationToken::new(),
                    )
                    .await
            }
        });
        let mensagem = receptor.recv().await.expect("ação chegou");
        let DoPc::Acao { id, prazo_ms, acao } = mensagem else {
            panic!("esperava ação");
        };
        assert_eq!(acao, tela());
        assert!(prazo_ms > 0);
        assert!(canais.resultado(
            "cel-1",
            conexao,
            &id,
            Desfecho::Feito {
                dados: serde_json::json!({})
            }
        ));
        assert_eq!(
            tarefa.await.expect("tarefa"),
            Ok(Desfecho::Feito {
                dados: serde_json::json!({})
            })
        );
    }

    #[tokio::test]
    async fn duplicado_atrasado_e_outra_conexao_devolvem_false() {
        let canais = canais();
        let (conexao, mut receptor) = canais.ligar("t1", "cel-1", "Celular", vec![], true);
        let tarefa = tokio::spawn({
            let canais = Arc::clone(&canais);
            async move {
                canais
                    .pedir(
                        "t1",
                        "cel-1",
                        tela(),
                        Duration::from_secs(5),
                        &CancellationToken::new(),
                    )
                    .await
            }
        });
        let _ = receptor.recv().await.expect("ação chegou");
        assert!(canais.resultado(
            "cel-1",
            conexao,
            "a1",
            Desfecho::Feito {
                dados: serde_json::json!({})
            }
        ));
        assert!(!canais.resultado(
            "cel-1",
            conexao,
            "a1",
            Desfecho::Feito {
                dados: serde_json::json!({})
            }
        ));
        assert!(!canais.resultado(
            "cel-1",
            conexao + 1,
            "a1",
            Desfecho::Feito {
                dados: serde_json::json!({})
            }
        ));
        assert!(!canais.resultado(
            "cel-1",
            conexao,
            "a2",
            Desfecho::Feito {
                dados: serde_json::json!({})
            }
        ));
        assert_eq!(
            tarefa.await.expect("tarefa"),
            Ok(Desfecho::Feito {
                dados: serde_json::json!({})
            })
        );
    }

    #[tokio::test]
    async fn nova_conexao_solta_quem_esperava_na_antiga() {
        let canais = canais();
        let (_antiga, _receptor_antigo) = canais.ligar("t1", "cel-1", "Celular", vec![], true);
        let tarefa = tokio::spawn({
            let canais = Arc::clone(&canais);
            async move {
                canais
                    .pedir(
                        "t1",
                        "cel-1",
                        tela(),
                        Duration::from_secs(5),
                        &CancellationToken::new(),
                    )
                    .await
            }
        });
        tokio::time::sleep(Duration::from_millis(50)).await;
        let (_nova, _receptor_novo) = canais.ligar("t1", "cel-1", "Celular", vec![], true);
        let resultado = tarefa.await.expect("tarefa");
        assert!(matches!(resultado, Err(_)));
    }

    #[tokio::test]
    async fn future_cancelado_limpa_o_pendente() {
        let canais = canais();
        let (_conexao, mut receptor) = canais.ligar("t1", "cel-1", "Celular", vec![], true);
        let token = CancellationToken::new();
        let tarefa = tokio::spawn({
            let canais = Arc::clone(&canais);
            let token = token.clone();
            async move {
                canais
                    .pedir("t1", "cel-1", tela(), Duration::from_secs(5), &token)
                    .await
            }
        });
        let _ = receptor.recv().await.expect("ação chegou");
        token.cancel();
        assert!(matches!(tarefa.await.expect("tarefa"), Err(_)));
        // O pendente saiu: uma nova ação pode entrar.
        let tarefa2 = tokio::spawn({
            let canais = Arc::clone(&canais);
            async move {
                canais
                    .pedir(
                        "t1",
                        "cel-1",
                        tela(),
                        Duration::from_secs(5),
                        &CancellationToken::new(),
                    )
                    .await
            }
        });
        let _ = receptor.recv().await.expect("segunda ação chegou");
        assert!(canais.resultado(
            "cel-1",
            1,
            "x",
            Desfecho::Feito {
                dados: serde_json::json!({})
            }
        ));
        assert!(tarefa2.await.expect("tarefa2").is_ok());
    }

    #[tokio::test]
    async fn outro_tenant_nao_alcanca() {
        let canais = canais();
        let (_conexao, _receptor) = canais.ligar("t1", "cel-1", "Celular", vec![], true);
        let resultado = canais
            .pedir(
                "t2",
                "cel-1",
                tela(),
                Duration::from_secs(1),
                &CancellationToken::new(),
            )
            .await;
        assert!(matches!(resultado, Err(_)));
        assert!(canais.online("t2").is_empty());
        assert_eq!(canais.online("t1").len(), 1);
    }

    #[tokio::test]
    async fn duas_acoes_nao_se_misturam() {
        let canais = canais();
        let (conexao, mut receptor) = canais.ligar("t1", "cel-1", "Celular", vec![], true);
        let primeira = tokio::spawn({
            let canais = Arc::clone(&canais);
            async move {
                canais
                    .pedir(
                        "t1",
                        "cel-1",
                        tela(),
                        Duration::from_secs(5),
                        &CancellationToken::new(),
                    )
                    .await
            }
        });
        let _ = receptor.recv().await.expect("primeira ação");
        let segunda = tokio::spawn({
            let canais = Arc::clone(&canais);
            async move {
                canais
                    .pedir(
                        "t1",
                        "cel-1",
                        Acao::Tamanho,
                        Duration::from_secs(5),
                        &CancellationToken::new(),
                    )
                    .await
            }
        });
        tokio::time::sleep(Duration::from_millis(50)).await;
        // A segunda ainda espera a vez: não chegou ao receptor.
        assert!(receptor.try_recv().is_err());
        assert!(canais.resultado(
            "cel-1",
            conexao,
            "a1",
            Desfecho::Feito {
                dados: serde_json::json!({})
            }
        ));
        assert!(primeira.await.expect("primeira").is_ok());
        let _ = receptor.recv().await.expect("segunda ação");
        assert!(canais.resultado(
            "cel-1",
            conexao,
            "a2",
            Desfecho::Feito {
                dados: serde_json::json!({})
            }
        ));
        assert!(segunda.await.expect("segunda").is_ok());
    }

    #[tokio::test]
    async fn desligar_e_derrubar() {
        let canais = canais();
        let (conexao, _receptor) = canais.ligar("t1", "cel-1", "Celular", vec![], true);
        canais.desligar("cel-1", conexao);
        assert!(canais.online("t1").is_empty());
        let (_conexao2, _receptor2) = canais.ligar("t1", "cel-1", "Celular", vec![], true);
        canais.derrubar("cel-1");
        assert!(canais.online("t1").is_empty());
    }
}
