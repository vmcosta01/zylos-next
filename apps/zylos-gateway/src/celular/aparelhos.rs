//! Os celulares ligados agora, em memória, e a ponte deles para as ferramentas `mobile.*`.
//!
//! Tudo o que pertence a uma conexão mora em [`Conexao`]: tirá-la do mapa fecha o canal de
//! saída e solta quem esperava resposta. A trava do mapa nunca atravessa um `await`.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use async_trait::async_trait;
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use zylos_agente::TENANT_LOCAL;
use zylos_celular_canal::{Acao, Desfecho, DoPc};
use zylos_ferramentas::mobile::remoto::{CelularLigado, Celulares};

use crate::relay_api::RelayStore;

/// Máximo de ações por segundo em um aparelho; a seguinte espera, não falha.
const RITMO: usize = 10;
/// Ações enfileiradas para uma conexão que não está lendo.
const FILA: usize = 8;

/// Um celular ligado, como o gateway o anuncia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ligado {
    pub id: String,
    pub nome: String,
    pub controle: bool,
    pub capacidades: Vec<String>,
}

struct Conexao {
    numero: u64,
    ligado: Ligado,
    envio: mpsc::Sender<DoPc>,
    /// Quem segura é o único a falar com o aparelho; guarda os instantes das últimas ações.
    vez: Arc<tokio::sync::Mutex<VecDeque<Instant>>>,
    /// Id da ação em curso e quem espera por ela.
    pendente: Option<(String, oneshot::Sender<Desfecho>)>,
}

/// `(tenant, id)`: outro tenant não alcança o aparelho nem sabe que ele existe.
type Chave = (String, String);

#[derive(Default)]
struct Mapa {
    ultimo: u64,
    conexoes: HashMap<Chave, Conexao>,
}

impl Mapa {
    fn da_conexao(&mut self, id: &str, numero: u64) -> Option<&mut Conexao> {
        self.conexoes
            .values_mut()
            .find(|c| c.numero == numero && c.ligado.id == id)
    }
}

/// Canais dos celulares ligados.
#[derive(Default)]
pub struct CanaisCelular(Mutex<Mapa>);

/// Tira o pendente em qualquer saída de `pedir`, inclusive com o future largado.
struct GuardaPendente<'a> {
    canais: &'a CanaisCelular,
    id: &'a str,
    conexao: u64,
    acao: String,
}

impl Drop for GuardaPendente<'_> {
    fn drop(&mut self) {
        if let Some(c) = self.canais.mapa().da_conexao(self.id, self.conexao) {
            c.pendente.take_if(|(acao, _)| *acao == self.acao);
        }
    }
}

fn desligado(id: &str) -> String {
    format!("o celular {id} está desligado ou sem o app aberto")
}

const DESCONECTOU: &str = "o celular se desconectou";

impl CanaisCelular {
    fn mapa(&self) -> MutexGuard<'_, Mapa> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Liga o aparelho e devolve o número da conexão. Se já havia uma, ela cai.
    pub fn ligar(
        &self,
        tenant: &str,
        id: &str,
        nome: &str,
        capacidades: Vec<String>,
        controle: bool,
    ) -> (u64, mpsc::Receiver<DoPc>) {
        let (envio, receptor) = mpsc::channel(FILA);
        let mut mapa = self.mapa();
        mapa.ultimo += 1;
        let numero = mapa.ultimo;
        mapa.conexoes.insert(
            (tenant.to_string(), id.to_string()),
            Conexao {
                numero,
                ligado: Ligado {
                    id: id.to_string(),
                    nome: nome.to_string(),
                    controle,
                    capacidades,
                },
                envio,
                vez: Arc::default(),
                pendente: None,
            },
        );
        (numero, receptor)
    }

    /// Só se ainda for a mesma conexão: a tarefa antiga não derruba a nova.
    pub fn desligar(&self, id: &str, conexao: u64) {
        self.mapa()
            .conexoes
            .retain(|(_, cid), c| cid != id || c.numero != conexao);
    }

    /// Revogado: cai qualquer conexão do aparelho.
    pub fn derrubar(&self, id: &str) {
        self.mapa().conexoes.retain(|(_, cid), _| cid != id);
    }

    pub fn derrubar_todos(&self) {
        self.mapa().conexoes.clear();
    }

    /// O controle foi ligado ou desligado no próprio celular.
    pub fn situacao(&self, id: &str, conexao: u64, controle: bool) {
        if let Some(c) = self.mapa().da_conexao(id, conexao) {
            c.ligado.controle = controle;
        }
    }

    /// Entrega a resposta de uma ação. `false` = repetida, atrasada ou desconhecida.
    pub fn resultado(&self, id: &str, conexao: u64, acao: &str, d: Desfecho) -> bool {
        let espera = self
            .mapa()
            .da_conexao(id, conexao)
            .and_then(|c| c.pendente.take_if(|(esperada, _)| esperada == acao));
        let Some((_, espera)) = espera else {
            tracing::warn!(target: "auditoria", aparelho = %id, "celular: resposta sem pedido");
            return false;
        };
        espera.send(d).is_ok()
    }

    pub fn online(&self, tenant: &str) -> Vec<Ligado> {
        self.mapa()
            .conexoes
            .iter()
            .filter(|((t, _), _)| t == tenant)
            .map(|(_, c)| c.ligado.clone())
            .collect()
    }

    /// Pede uma ação e espera a resposta. O prazo cobre tudo: vez, ritmo, envio e resposta.
    pub async fn pedir(
        &self,
        tenant: &str,
        id: &str,
        acao: Acao,
        prazo: Duration,
        c: &CancellationToken,
    ) -> Result<Desfecho, String> {
        acao.validar()?;
        tokio::select! {
            _ = c.cancelled() => Err("cancelado".into()),
            _ = tokio::time::sleep(prazo) => {
                Err(format!("o celular não respondeu em {} s", prazo.as_secs()))
            }
            r = self.pedir_na_vez(tenant, id, acao, Instant::now() + prazo) => r,
        }
    }

    async fn pedir_na_vez(
        &self,
        tenant: &str,
        id: &str,
        acao: Acao,
        fim: Instant,
    ) -> Result<Desfecho, String> {
        let chave = (tenant.to_string(), id.to_string());
        let (conexao, vez) = self
            .mapa()
            .conexoes
            .get(&chave)
            .map(|c| (c.numero, c.vez.clone()))
            .ok_or_else(|| desligado(id))?;
        let mut ultimas = vez.lock().await;
        if ultimas.len() == RITMO {
            if let Some(antiga) = ultimas.pop_front() {
                tokio::time::sleep_until(antiga + Duration::from_secs(1)).await;
            }
        }
        ultimas.push_back(Instant::now());

        let guarda = GuardaPendente {
            canais: self,
            id,
            conexao,
            acao: uuid::Uuid::new_v4().to_string(),
        };
        let (responder, resposta) = oneshot::channel();
        {
            // A conexão pode ter caído ou trocado enquanto a vez não chegava.
            let mut mapa = self.mapa();
            let c = mapa
                .conexoes
                .get_mut(&chave)
                .filter(|c| c.numero == conexao)
                .ok_or(DESCONECTOU)?;
            c.envio
                .try_send(DoPc::Acao {
                    id: guarda.acao.clone(),
                    prazo_ms: fim.duration_since(Instant::now()).as_millis() as u64,
                    acao,
                })
                .map_err(|_| "o celular não está recebendo ações")?;
            c.pendente = Some((guarda.acao.clone(), responder));
        }
        resposta.await.map_err(|_| DESCONECTOU.into())
    }
}

/// Os celulares do gateway vistos pelas ferramentas `mobile.*`.
pub struct PonteCelular {
    pub canais: Arc<CanaisCelular>,
    pub store: Arc<RelayStore>,
}

/// Erro do banco = não permitido.
fn permitido(store: &RelayStore, tenant: &str, id: &str) -> bool {
    store.controle_permitido(tenant, id).unwrap_or_else(|e| {
        tracing::error!(erro = ?e, "celular: permissão de controle ilegível");
        false
    })
}

#[async_trait]
impl Celulares for PonteCelular {
    fn ligados(&self, tenant: Option<&str>) -> Vec<CelularLigado> {
        let tenant = tenant.unwrap_or(TENANT_LOCAL);
        self.canais
            .online(tenant)
            .into_iter()
            .map(|l| CelularLigado {
                permitido: permitido(&self.store, tenant, &l.id),
                id: l.id,
                nome: l.nome,
                controle: l.controle,
            })
            .collect()
    }

    /// A permissão é conferida a cada ação: desligar no PC vale na seguinte.
    async fn pedir(
        &self,
        tenant: Option<&str>,
        id: &str,
        acao: Acao,
        prazo: Duration,
        c: &CancellationToken,
    ) -> Result<Desfecho, String> {
        let tenant = tenant.unwrap_or(TENANT_LOCAL);
        let conferir = {
            let (store, tenant, id) = (self.store.clone(), tenant.to_string(), id.to_string());
            move || permitido(&store, &tenant, &id)
        };
        if !tokio::task::spawn_blocking(conferir).await.unwrap_or(false) {
            return Err(format!("o controle do celular {id} está desligado no PC"));
        }
        self.canais.pedir(tenant, id, acao, prazo, c).await
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    use tokio::task::JoinHandle;

    const T: &str = TENANT_LOCAL;

    fn ligar(c: &CanaisCelular) -> (u64, mpsc::Receiver<DoPc>) {
        c.ligar(T, "a1", "Pixel", vec!["tela".into()], true)
    }

    fn pedir(c: &Arc<CanaisCelular>, acao: Acao) -> JoinHandle<Result<Desfecho, String>> {
        let c = c.clone();
        tokio::spawn(async move {
            let nunca = CancellationToken::new();
            c.pedir(T, "a1", acao, Duration::from_secs(5), &nunca).await
        })
    }

    async fn chegou(rx: &mut mpsc::Receiver<DoPc>) -> (String, Acao) {
        match rx.recv().await {
            Some(DoPc::Acao { id, acao, .. }) => (id, acao),
            outra => panic!("esperava uma ação, veio {outra:?}"),
        }
    }

    fn feito(n: i32) -> Desfecho {
        Desfecho::Feito { dados: json!(n) }
    }

    #[tokio::test]
    async fn so_a_resposta_certa_entra_e_uma_vez() {
        let c = Arc::new(CanaisCelular::default());
        let (n, mut rx) = ligar(&c);
        let p = pedir(&c, Acao::Tela);
        let (id, acao) = chegou(&mut rx).await;
        assert_eq!(acao, Acao::Tela);
        assert!(!c.resultado("a1", n, "outra", feito(0)));
        assert!(!c.resultado("a1", n + 1, &id, feito(0)));
        assert!(!c.resultado("a2", n, &id, feito(0)));
        assert!(c.resultado("a1", n, &id, feito(1)));
        assert!(!c.resultado("a1", n, &id, feito(2)));
        assert_eq!(p.await.unwrap(), Ok(feito(1)));
    }

    #[tokio::test]
    async fn conexao_nova_derruba_a_antiga_e_solta_quem_esperava() {
        let c = Arc::new(CanaisCelular::default());
        let (antiga, mut rx) = ligar(&c);
        let p = pedir(&c, Acao::Tela);
        chegou(&mut rx).await;
        let (nova, _rx) = ligar(&c);
        assert_eq!(p.await.unwrap(), Err(DESCONECTOU.into()));
        assert!(rx.recv().await.is_none());
        // A tarefa antiga, ao sair, não mexe na nova.
        c.desligar("a1", antiga);
        c.situacao("a1", antiga, false);
        assert!(c.online(T)[0].controle);
        c.situacao("a1", nova, false);
        assert!(!c.online(T)[0].controle);
        c.desligar("a1", nova);
        assert!(c.online(T).is_empty());
    }

    #[tokio::test]
    async fn revogar_solta_quem_espera_e_quem_esta_na_fila() {
        for derrubar in [
            (|c| c.derrubar("a1")) as fn(&CanaisCelular),
            CanaisCelular::derrubar_todos,
        ] {
            let c = Arc::new(CanaisCelular::default());
            let (_, mut rx) = ligar(&c);
            let primeira = pedir(&c, Acao::Tela);
            chegou(&mut rx).await;
            let segunda = pedir(&c, Acao::Tamanho);
            tokio::task::yield_now().await;
            derrubar(&c);
            assert!(primeira.await.unwrap().is_err());
            assert!(segunda.await.unwrap().is_err());
        }
    }

    #[tokio::test]
    async fn cancelar_ou_largar_limpa_o_pendente() {
        let c = Arc::new(CanaisCelular::default());
        let (n, mut rx) = ligar(&c);
        let p = pedir(&c, Acao::Tela);
        let (id, _) = chegou(&mut rx).await;
        p.abort();
        assert!(p.await.unwrap_err().is_cancelled());
        assert!(!c.resultado("a1", n, &id, feito(1)));

        let fim = CancellationToken::new();
        let pedido = c.pedir(T, "a1", Acao::Tela, Duration::from_secs(5), &fim);
        let cancelar = async {
            let (id, _) = chegou(&mut rx).await;
            fim.cancel();
            id
        };
        let (r, id) = tokio::join!(pedido, cancelar);
        assert_eq!(r, Err("cancelado".into()));
        assert!(!c.resultado("a1", n, &id, feito(1)));
        // E a vez ficou livre.
        let p = pedir(&c, Acao::Tamanho);
        let (id, _) = chegou(&mut rx).await;
        assert!(c.resultado("a1", n, &id, feito(3)));
        assert_eq!(p.await.unwrap(), Ok(feito(3)));
    }

    #[tokio::test]
    async fn uma_acao_por_vez() {
        let c = Arc::new(CanaisCelular::default());
        let (n, mut rx) = ligar(&c);
        let primeira = pedir(&c, Acao::Tela);
        let (id1, _) = chegou(&mut rx).await;
        let segunda = pedir(&c, Acao::Tamanho);
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(rx.try_recv().is_err());
        assert!(c.resultado("a1", n, &id1, feito(1)));
        let (id2, acao) = chegou(&mut rx).await;
        assert_eq!(acao, Acao::Tamanho);
        assert!(c.resultado("a1", n, &id2, feito(2)));
        assert_eq!(primeira.await.unwrap(), Ok(feito(1)));
        assert_eq!(segunda.await.unwrap(), Ok(feito(2)));
    }

    #[tokio::test(start_paused = true)]
    async fn a_decima_primeira_no_mesmo_segundo_espera_e_o_prazo_vale() {
        let c = Arc::new(CanaisCelular::default());
        let (n, mut rx) = ligar(&c);
        let inicio = Instant::now();
        for i in 0..=RITMO {
            let p = pedir(&c, Acao::Tela);
            let (id, _) = chegou(&mut rx).await;
            assert_eq!(inicio.elapsed() >= Duration::from_secs(1), i == RITMO);
            assert!(c.resultado("a1", n, &id, feito(0)));
            p.await.unwrap().unwrap();
        }
        let calado = pedir(&c, Acao::Tela).await.unwrap();
        assert!(calado.unwrap_err().contains("5 s"));
    }

    #[tokio::test]
    async fn outro_tenant_e_permissao_desligada_nao_alcancam() {
        let c = Arc::new(CanaisCelular::default());
        let (_, mut rx) = ligar(&c);
        let (prazo, nunca) = (Duration::from_secs(1), CancellationToken::new());
        assert!(c.online("outro").is_empty());
        let r = c.pedir("outro", "a1", Acao::Tela, prazo, &nunca).await;
        assert_eq!(r, Err(desligado("a1")));
        // Aparelho que o banco não conhece: ligado, mas sem permissão.
        let ponte = PonteCelular {
            canais: c,
            store: Arc::new(RelayStore::open(":memory:").unwrap()),
        };
        assert!(!ponte.ligados(None)[0].permitido);
        let r = ponte.pedir(None, "a1", Acao::Tela, prazo, &nunca).await;
        assert!(r.unwrap_err().contains("desligado no PC"));
        assert!(rx.try_recv().is_err());
    }
}
