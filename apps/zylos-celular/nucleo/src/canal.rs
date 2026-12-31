//! O cliente do canal de ações: o PC pede, o celular executa e responde (29.F1 e F3).
//!
//! Uma ação por vez, numa tarefa própria: o batimento e o Parar continuam andando.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::net::TcpStream;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout, Instant};
use tokio_rustls::client::TlsStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::protocol::{Message, WebSocketConfig};
use tokio_tungstenite::tungstenite::Error as ErroWs;
use tokio_tungstenite::WebSocketStream;
use tokio_util::sync::CancellationToken;
use zylos_celular_canal::{
    Acao, Desfecho, DoCelular, DoPc, Motivo, BATIMENTO_S, MAX_MENSAGEM, VERSAO,
};

use crate::espera::{Espera, FimCanal};
use crate::pareamento::Vinculo;
use crate::travas::{Janela, Travas};
use crate::ErroNucleo;

/// Quem lê a tela e age no celular (no app, o plugin Android).
#[async_trait::async_trait]
pub trait Executor: Send + Sync {
    fn servico_ligado(&self) -> bool;
    async fn janelas(&self) -> Result<Vec<Janela>, String>;
    async fn titulo_ativo(&self) -> Option<String>;
    async fn executar(&self, a: &Acao) -> Result<Value, String>;
}

const CAPACIDADES: [&str; 4] = ["tela", "toque", "texto", "captura"];
const MAX_FILA: usize = 8;
/// Ids já vistos: uma ação repetida nunca é executada de novo.
const MAX_IDS: usize = 256;
const MAX_ERRO: usize = 300;

type Ws = WebSocketStream<TlsStream<TcpStream>>;

/// Por que uma conexão acabou.
enum Fim {
    Desconectado,
    Versao,
    Queda,
}

/// Os tempos do canal, para o teste usar valores curtos.
#[derive(Clone, Copy)]
struct Tempos {
    abrir: Duration,
    batimento: Duration,
    silencio: Duration,
    espera: Espera,
    versao: Duration,
    /// Conexão que durou mais que isto zera a espera.
    boa: Duration,
}

impl Default for Tempos {
    fn default() -> Self {
        Tempos {
            abrir: Duration::from_secs(10),
            batimento: Duration::from_secs(BATIMENTO_S),
            silencio: Duration::from_secs(3 * BATIMENTO_S - 1),
            espera: Espera::nova(),
            versao: Duration::from_secs(60),
            boa: Duration::from_secs(60),
        }
    }
}

/// Mantém o canal ligado e atende as ações. Só termina quando o app manda parar ou o PC
/// desconecta o aparelho.
pub async fn manter_canal(
    v: Arc<Vinculo>,
    exec: Arc<dyn Executor>,
    travas: Arc<Travas>,
    parar: CancellationToken,
) -> FimCanal {
    manter_com(v, exec, travas, parar, Tempos::default()).await
}

async fn manter_com(
    v: Arc<Vinculo>,
    exec: Arc<dyn Executor>,
    travas: Arc<Travas>,
    parar: CancellationToken,
    tempos: Tempos,
) -> FimCanal {
    tokio::select! {
        // Largar o laço larga também a ação em curso: ela vive num `JoinSet` dele.
        _ = parar.cancelled() => FimCanal::Parado,
        _ = manter_sempre(&v, &exec, &travas, tempos) => FimCanal::Desconectado,
    }
}

/// Reconecta até o PC desconectar o aparelho.
async fn manter_sempre(
    v: &Vinculo,
    exec: &Arc<dyn Executor>,
    travas: &Arc<Travas>,
    tempos: Tempos,
) {
    let mut espera = tempos.espera;
    loop {
        let inicio = Instant::now();
        let fim = match conectar(v, tempos.abrir).await {
            Ok(ws) => atender(ws, exec, travas, tempos).await,
            Err(fim) => fim,
        };
        if inicio.elapsed() > tempos.boa {
            espera.reiniciar();
        }
        let descanso = match fim {
            Fim::Desconectado => return,
            Fim::Versao => tempos.versao,
            Fim::Queda => espera.proxima(),
        };
        // Até 20% de variação, para vários aparelhos não voltarem juntos.
        sleep(descanso.mul_f64(rand::random::<f64>().mul_add(0.4, 0.8))).await;
    }
}

/// TCP, TLS com a impressão fixada e aperto de mão do WebSocket.
async fn conectar(v: &Vinculo, prazo: Duration) -> Result<Ws, Fim> {
    let (_, base) = v.alcancar().await.map_err(|e| match e {
        ErroNucleo::Desconectado => Fim::Desconectado,
        _ => Fim::Queda,
    })?;
    timeout(prazo, abrir_ws(v, &base))
        .await
        .unwrap_or(Err(Fim::Queda))
}

async fn abrir_ws(v: &Vinculo, base: &str) -> Result<Ws, Fim> {
    let queda = |_| Fim::Queda;
    let endereco: std::net::SocketAddr = base
        .trim_start_matches("https://")
        .parse()
        .map_err(|_| Fim::Queda)?;
    let mut pedido = format!("wss://{endereco}/api/v1/celular/canal")
        .into_client_request()
        .map_err(|_| Fim::Queda)?;
    let mut token =
        HeaderValue::from_str(&format!("Bearer {}", v.token)).map_err(|_| Fim::Queda)?;
    token.set_sensitive(true);
    pedido.headers_mut().insert("authorization", token);
    let config = crate::tls::config_tls(&v.impressao).map_err(|_| Fim::Queda)?;
    let tcp = TcpStream::connect(endereco).await.map_err(queda)?;
    let tls = tokio_rustls::TlsConnector::from(config)
        .connect(endereco.ip().into(), tcp)
        .await
        .map_err(queda)?;
    let limites = WebSocketConfig {
        max_message_size: Some(MAX_MENSAGEM),
        max_frame_size: Some(MAX_MENSAGEM),
        ..Default::default()
    };
    match tokio_tungstenite::client_async_with_config(pedido, tls, Some(limites)).await {
        Ok((ws, _)) => Ok(ws),
        Err(ErroWs::Http(r)) if r.status().as_u16() == 401 => Err(Fim::Desconectado),
        Err(_) => Err(Fim::Queda),
    }
}

/// Uma ação aceita, com a hora em que chegou.
struct Pedido {
    id: String,
    acao: Acao,
    vence: Instant,
}

/// O que espera e o que está em curso numa conexão.
#[derive(Default)]
struct Trabalho {
    vistos: VecDeque<String>,
    fila: VecDeque<Pedido>,
    /// Id da ação em curso; a tarefa dela é a única do `JoinSet`.
    atual: Option<String>,
    tarefa: JoinSet<Desfecho>,
}

impl Trabalho {
    /// Guarda o pedido; devolve a resposta se ele não couber. Id repetido é ignorado.
    fn receber(&mut self, p: Pedido) -> Option<DoCelular> {
        if self.vistos.contains(&p.id) {
            return None;
        }
        self.vistos.push_back(p.id.clone());
        if self.vistos.len() > MAX_IDS {
            self.vistos.pop_front();
        }
        if self.fila.len() >= MAX_FILA {
            return Some(DoCelular::Resultado {
                id: p.id,
                desfecho: Desfecho::Falhou {
                    erro: "o celular já tem ações demais na fila".into(),
                },
            });
        }
        self.fila.push_back(p);
        None
    }

    fn comecar(&mut self, exec: &Arc<dyn Executor>, travas: &Arc<Travas>) {
        if self.atual.is_some() {
            return;
        }
        if let Some(p) = self.fila.pop_front() {
            self.atual = Some(p.id.clone());
            self.tarefa.spawn(cumprir(p, exec.clone(), travas.clone()));
        }
    }

    /// Larga a ação em curso e a fila; devolve as respostas que o PC está esperando.
    async fn largar(&mut self) -> Vec<DoCelular> {
        self.tarefa.shutdown().await;
        self.atual
            .take()
            .into_iter()
            .chain(self.fila.drain(..).map(|p| p.id))
            .map(|id| DoCelular::Resultado {
                id,
                desfecho: Desfecho::Recusado {
                    motivo: Motivo::Parado,
                    detalhe: "a pessoa parou o controle no celular".into(),
                },
            })
            .collect()
    }
}

/// Enquanto o Android troca de tela, a janela nova aparece sem nome por um instante.
const TROCA_DE_TELA: Duration = Duration::from_secs(1);

/// Confere as travas imediatamente antes de executar.
async fn cumprir(p: Pedido, exec: Arc<dyn Executor>, travas: Arc<Travas>) -> Desfecho {
    if p.vence <= Instant::now() {
        return Desfecho::Recusado {
            motivo: Motivo::PrazoVencido,
            detalhe: "o prazo venceu antes de começar".into(),
        };
    }
    if let Err(erro) = p.acao.validar() {
        return Desfecho::Falhou { erro };
    }
    let trabalho = async {
        let desiste = Instant::now() + TROCA_DE_TELA;
        loop {
            // Sem as janelas a lista fica vazia, e as travas recusam.
            let janelas = exec.janelas().await.unwrap_or_default();
            let titulo = exec.titulo_ativo().await;
            match travas.checar(&p.acao, exec.servico_ligado(), &janelas, titulo.as_deref()) {
                Ok(()) => break,
                // Só a leitura espera: um toque cairia numa tela que o bot ainda não viu.
                Err((Motivo::SobreposicaoDesconhecida, _))
                    if matches!(p.acao, Acao::Tela) && Instant::now() < desiste =>
                {
                    sleep(Duration::from_millis(100)).await;
                }
                Err((motivo, detalhe)) => return Desfecho::Recusado { motivo, detalhe },
            }
        }
        match exec.executar(&p.acao).await {
            Ok(dados) => Desfecho::Feito { dados },
            Err(erro) => Desfecho::Falhou {
                erro: erro.chars().take(MAX_ERRO).collect(),
            },
        }
    };
    tokio::time::timeout_at(p.vence, trabalho)
        .await
        .unwrap_or_else(|_| Desfecho::Falhou {
            erro: "o prazo venceu no meio da ação".into(),
        })
}

/// Uma conexão, do Hello ao fim.
async fn atender(
    mut ws: Ws,
    exec: &Arc<dyn Executor>,
    travas: &Arc<Travas>,
    tempos: Tempos,
) -> Fim {
    let mut sinal = travas.sinal();
    let hello = DoCelular::Hello {
        versao: VERSAO,
        capacidades: CAPACIDADES.map(String::from).to_vec(),
        controle: *sinal.borrow_and_update(),
    };
    let mut saida = vec![hello];
    let mut bemvindo = false;
    let mut trabalho = Trabalho::default();
    let mut batimento = tokio::time::interval(tempos.batimento);
    let mut quieto_ate = Instant::now() + tempos.abrir;
    loop {
        for m in saida.drain(..) {
            // PC que não lê não prende o celular.
            match timeout(tempos.abrir, enviar(&mut ws, &m)).await {
                Ok(Ok(())) => {}
                _ => return Fim::Queda,
            }
        }
        trabalho.comecar(exec, travas);
        tokio::select! {
            _ = tokio::time::sleep_until(quieto_ate) => return Fim::Queda,
            _ = batimento.tick(), if bemvindo => saida.push(DoCelular::Batimento),
            mudou = sinal.changed() => {
                if mudou.is_err() {
                    return Fim::Queda;
                }
                let controle = *sinal.borrow_and_update();
                if !controle {
                    saida = trabalho.largar().await;
                }
                saida.push(DoCelular::Situacao { controle });
            }
            Some(fim) = trabalho.tarefa.join_next() => {
                if let Some(id) = trabalho.atual.take() {
                    let desfecho = fim.unwrap_or_else(|_| Desfecho::Falhou {
                        erro: "a ação falhou no celular".into(),
                    });
                    saida.push(DoCelular::Resultado { id, desfecho });
                }
            }
            chegou = ws.next() => {
                let texto = match chegou {
                    Some(Ok(Message::Text(t))) => t,
                    Some(Ok(Message::Close(_)) | Err(_)) | None => return Fim::Queda,
                    // O tungstenite responde o ping sozinho.
                    Some(Ok(_)) => {
                        if bemvindo {
                            quieto_ate = Instant::now() + tempos.silencio;
                        }
                        continue;
                    }
                };
                match serde_json::from_str(&texto) {
                    Ok(DoPc::Bemvindo { versao }) if versao == VERSAO => bemvindo = true,
                    Ok(DoPc::Bemvindo { .. }) => return Fim::Versao,
                    Ok(DoPc::Erro { codigo, .. }) if codigo == "revogado" => {
                        return Fim::Desconectado
                    }
                    Ok(DoPc::Erro { codigo, .. }) if codigo == "versao" => return Fim::Versao,
                    Ok(DoPc::Acao { id, prazo_ms, acao }) if bemvindo => {
                        // Teto de 10 min: um prazo absurdo não estoura a conta.
                        let prazo = Duration::from_millis(prazo_ms.min(600_000));
                        saida.extend(trabalho.receber(Pedido {
                            id,
                            acao,
                            vence: Instant::now() + prazo,
                        }));
                    }
                    Ok(_) => {}
                    Err(_) => tracing::warn!("mensagem do PC que este app não entende"),
                }
                if bemvindo {
                    quieto_ate = Instant::now() + tempos.silencio;
                }
            }
        }
    }
}

#[allow(
    clippy::result_large_err,
    reason = "o erro é o do tungstenite, do tamanho que ele escolheu"
)]
async fn enviar(ws: &mut Ws, m: &DoCelular) -> Result<(), ErroWs> {
    let texto = serde_json::to_string(m).map_err(|e| ErroWs::Io(e.into()))?;
    ws.send(Message::Text(texto)).await
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::cofre::CofreMemoria;
    use crate::travas::TipoJanela;
    use axum::extract::ws::{Message as M, WebSocket, WebSocketUpgrade};
    use axum::http::{HeaderMap, StatusCode};
    use axum::response::IntoResponse;
    use axum::{routing::get, Router};
    use std::future::Future;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::sync::mpsc;

    #[derive(Default)]
    struct Falso {
        chamadas: AtomicUsize,
        demora: Duration,
        /// Quantas leituras das janelas ainda voltam sem saber de quem são.
        sem_nome: AtomicUsize,
    }

    #[async_trait::async_trait]
    impl Executor for Falso {
        fn servico_ligado(&self) -> bool {
            true
        }
        async fn janelas(&self) -> Result<Vec<Janela>, String> {
            let falta = self.sem_nome.load(Ordering::SeqCst);
            self.sem_nome
                .store(falta.saturating_sub(1), Ordering::SeqCst);
            let pacote = if falta > 0 { "" } else { "com.exemplo" };
            Ok(vec![Janela {
                pacote: pacote.into(),
                tipo: TipoJanela::App,
            }])
        }
        async fn titulo_ativo(&self) -> Option<String> {
            None
        }
        async fn executar(&self, _: &Acao) -> Result<Value, String> {
            self.chamadas.fetch_add(1, Ordering::SeqCst);
            sleep(self.demora).await;
            Ok(serde_json::json!({"ok": true}))
        }
    }

    /// PC de mentira; cada conexão passa por `roteiro`.
    async fn pc<F, Fut>(roteiro: F) -> Arc<Vinculo>
    where
        F: Fn(WebSocket) -> Fut + Clone + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let canal = move |h: HeaderMap, ws: WebSocketUpgrade| {
            let roteiro = roteiro.clone();
            async move {
                if h["authorization"] != "Bearer tok-do-aparelho" || h.contains_key("origin") {
                    return StatusCode::BAD_REQUEST.into_response();
                }
                ws.on_upgrade(move |mut s| async move {
                    let _ = ler(&mut s).await; // Hello
                    diga(&mut s, &DoPc::Bemvindo { versao: VERSAO }).await;
                    roteiro(s).await
                })
            }
        };
        let app = Router::new()
            .route("/api/v1/celular/eu", get(|| async { "{}" }))
            .route("/api/v1/celular/canal", get(canal));
        let (addr, impressao) = crate::teste::pc_tls(app).await;
        Arc::new(Vinculo::de_teste(addr, impressao))
    }

    async fn diga(s: &mut WebSocket, m: &DoPc) {
        let _ = s.send(M::Text(serde_json::to_string(m).unwrap())).await;
    }

    async fn ler(s: &mut WebSocket) -> Option<DoCelular> {
        while let Some(Ok(m)) = s.recv().await {
            if let M::Text(t) = m {
                return serde_json::from_str(&t).ok();
            }
        }
        None
    }

    /// Lê até o próximo resultado, pulando batimento e situação.
    async fn resultado(s: &mut WebSocket) -> Option<(String, Desfecho)> {
        loop {
            match ler(s).await? {
                DoCelular::Resultado { id, desfecho } => return Some((id, desfecho)),
                _ => continue,
            }
        }
    }

    fn acao(id: &str, prazo_ms: u64) -> DoPc {
        DoPc::Acao {
            id: id.into(),
            prazo_ms,
            acao: Acao::Tocar { x: 1, y: 1 },
        }
    }

    fn travas(ligado: bool) -> Arc<Travas> {
        let t = Travas::nova(Arc::new(CofreMemoria::default())).unwrap();
        if ligado {
            t.ligar(true).unwrap();
        }
        Arc::new(t)
    }

    fn curtos() -> Tempos {
        Tempos {
            abrir: Duration::from_secs(2),
            batimento: Duration::from_millis(50),
            silencio: Duration::from_millis(400),
            espera: Espera::de(Duration::from_millis(10)),
            versao: Duration::from_millis(50),
            boa: Duration::from_secs(60),
        }
    }

    /// Roda o canal contra um PC que manda `acoes` e devolve `n` resultados.
    async fn rodar(
        exec: Arc<Falso>,
        travas: Arc<Travas>,
        acoes: Vec<DoPc>,
        n: usize,
        no_meio: impl FnOnce(),
    ) -> Vec<(String, Desfecho)> {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let v = pc(move |mut s| {
            let (tx, acoes) = (tx.clone(), acoes.clone());
            async move {
                for a in &acoes {
                    diga(&mut s, a).await;
                }
                while let Ok(Some(r)) = timeout(Duration::from_secs(3), resultado(&mut s)).await {
                    let _ = tx.send(r);
                    diga(&mut s, &DoPc::Batimento).await;
                }
            }
        })
        .await;
        let parar = CancellationToken::new();
        let mut tempos = curtos();
        tempos.silencio = Duration::from_secs(5);
        let tarefa = tokio::spawn(manter_com(v, exec, travas, parar.clone(), tempos));
        sleep(Duration::from_millis(300)).await;
        no_meio();
        let mut saiu = Vec::new();
        for _ in 0..n {
            saiu.push(
                timeout(Duration::from_secs(1), rx.recv())
                    .await
                    .unwrap()
                    .unwrap(),
            );
        }
        sleep(Duration::from_millis(100)).await;
        assert!(rx.try_recv().is_err(), "veio resposta a mais");
        parar.cancel();
        assert_eq!(tarefa.await.unwrap(), FimCanal::Parado);
        saiu
    }

    #[tokio::test]
    async fn ida_e_volta_e_id_repetido_uma_vez() {
        let exec = Arc::new(Falso::default());
        let r = rodar(
            exec.clone(),
            travas(true),
            vec![acao("a", 5000), acao("a", 5000), acao("b", 5000)],
            2,
            || {},
        )
        .await;
        assert!(matches!(&r[0], (id, Desfecho::Feito { .. }) if id == "a"));
        assert!(matches!(&r[1], (id, Desfecho::Feito { .. }) if id == "b"));
        assert_eq!(exec.chamadas.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn travada_nao_chama_o_executor() {
        let exec = Arc::new(Falso::default());
        let r = rodar(exec.clone(), travas(false), vec![acao("a", 5000)], 1, || {}).await;
        assert!(matches!(r[0].1, Desfecho::Recusado { .. }), "{r:?}");
        assert_eq!(exec.chamadas.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn troca_de_tela_a_leitura_espera_e_o_toque_nao() {
        let exec = Arc::new(Falso {
            sem_nome: AtomicUsize::new(3),
            ..Default::default()
        });
        let ler_tela = DoPc::Acao {
            id: "b".into(),
            prazo_ms: 5000,
            acao: Acao::Tela,
        };
        let r = rodar(
            exec.clone(),
            travas(true),
            vec![acao("a", 5000), ler_tela],
            2,
            || {},
        )
        .await;
        assert!(matches!(r[0].1, Desfecho::Recusado { .. }), "{r:?}");
        assert!(matches!(r[1].1, Desfecho::Feito { .. }), "{r:?}");
    }

    #[tokio::test]
    async fn parar_larga_a_acao_e_a_fila_em_menos_de_um_segundo() {
        let exec = Arc::new(Falso {
            demora: Duration::from_secs(30),
            ..Default::default()
        });
        let t = travas(true);
        let t2 = t.clone();
        let r = rodar(
            exec.clone(),
            t,
            vec![acao("a", 60_000), acao("b", 60_000)],
            2,
            move || t2.parar(),
        )
        .await;
        for (r, id) in r.iter().zip(["a", "b"]) {
            assert_eq!(r.0, id);
            assert!(
                matches!(
                    r.1,
                    Desfecho::Recusado {
                        motivo: Motivo::Parado,
                        ..
                    }
                ),
                "{r:?}"
            );
        }
        assert_eq!(exec.chamadas.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn fila_cheia_e_prazo_vencido() {
        let exec = Arc::new(Falso {
            demora: Duration::from_millis(500),
            ..Default::default()
        });
        // Uma em curso (prazo no meio), oito na fila (vencem esperando) e uma que não cabe.
        let acoes: Vec<DoPc> = (0..10).map(|i| acao(&i.to_string(), 200)).collect();
        let r = rodar(exec.clone(), travas(true), acoes, 10, || {}).await;
        let falhou = |d: &Desfecho| matches!(d, Desfecho::Falhou { .. });
        assert_eq!(r.iter().filter(|(_, d)| falhou(d)).count(), 2, "{r:?}");
        assert_eq!(exec.chamadas.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn queda_e_silencio_reconectam() {
        let vezes = Arc::new(AtomicUsize::new(0));
        let v2 = vezes.clone();
        let v = pc(move |mut s| {
            let n = v2.fetch_add(1, Ordering::SeqCst);
            async move {
                // A primeira cai na hora; as outras leem e nunca falam.
                while n > 0 && ler(&mut s).await.is_some() {}
            }
        })
        .await;
        let parar = CancellationToken::new();
        let tarefa = tokio::spawn(manter_com(
            v,
            Arc::new(Falso::default()),
            travas(true),
            parar.clone(),
            curtos(),
        ));
        sleep(Duration::from_millis(1500)).await;
        parar.cancel();
        assert_eq!(tarefa.await.unwrap(), FimCanal::Parado);
        assert!(vezes.load(Ordering::SeqCst) >= 3, "{vezes:?}");
    }

    #[tokio::test]
    async fn revogado_e_401_desconectam() {
        let v = pc(|mut s| async move {
            diga(
                &mut s,
                &DoPc::Erro {
                    codigo: "revogado".into(),
                    mensagem: String::new(),
                },
            )
            .await;
        })
        .await;
        let nega = Router::new()
            .route("/api/v1/celular/eu", get(|| async { "{}" }))
            .route(
                "/api/v1/celular/canal",
                get(|| async { StatusCode::UNAUTHORIZED }),
            );
        let (addr, impressao) = crate::teste::pc_tls(nega).await;
        for v in [v, Arc::new(Vinculo::de_teste(addr, impressao))] {
            let fim = manter_com(
                v,
                Arc::new(Falso::default()),
                travas(true),
                CancellationToken::new(),
                curtos(),
            );
            let fim = timeout(Duration::from_secs(5), fim).await.unwrap();
            assert_eq!(fim, FimCanal::Desconectado);
        }
    }
}
