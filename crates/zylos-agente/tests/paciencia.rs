//! Item 34.10: provedor fora do ar (529) espera, avisa uma vez e volta sozinho.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::paciencia::Paciencia;
use zylos_agente::*;
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::chaves::ler_chave;
use zylos_pensar::governo::{Desfecho, Governo};
use zylos_pensar::provedores::{Lingua, Provedor};
use zylos_pensar::BotPronto;

/// 429 por excesso de pedidos; o 429 comum daqui é cota esgotada.
const EXCESSO: u16 = 1429;
const CHAVE: &str = "chave-de-teste";

#[derive(Clone, Default)]
struct Estado {
    vez: Arc<AtomicUsize>,
    corpos: Arc<Mutex<Vec<Value>>>,
    fora: Arc<AtomicBool>,
    status: Arc<AtomicU16>,
}

async fn provedor(State(s): State<Estado>, Json(v): Json<Value>) -> axum::response::Response {
    use axum::response::IntoResponse;
    s.vez.fetch_add(1, Ordering::SeqCst);
    s.corpos.lock().unwrap().push(v);
    if s.fora.load(Ordering::SeqCst) {
        let codigo = s.status.load(Ordering::SeqCst);
        if codigo == EXCESSO {
            let corpo = Json(json!({"error": {"message": "rate limit"}}));
            return (StatusCode::TOO_MANY_REQUESTS, corpo).into_response();
        }
        if codigo == 429 {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({"error": {"message": "insufficient_quota"}})),
            )
                .into_response();
        }
        return (StatusCode::from_u16(codigo).unwrap(), "sobrecarga").into_response();
    }
    Json(json!({
        "choices": [{
            "message": {"role": "assistant", "content": "resposta boa"},
            "finish_reason": "stop"
        }],
        "usage": {"prompt_tokens": 10, "completion_tokens": 5}
    }))
    .into_response()
}

async fn subir(app: Router) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}/v1", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

fn bot(endereco: String, nome: &str) -> BotPronto {
    let chave = ler_chave(Path::new("/nao/existe/.env"), "K", &|_| {
        Some(CHAVE.to_string())
    })
    .unwrap();
    let mut provedor = Provedor::novo(nome, Lingua::OpenaiChat, &endereco, Some("K"));
    provedor.suporta_ferramentas = zylos_pensar::provedores::SuporteFerramentas::Sim;
    BotPronto {
        bot: zylos_pensar::bots::Bot {
            nome: "calc".into(),
            provedor: nome.into(),
            modelo: Some("m".into()),
            nome_exibicao: None,
            alma: "Você calcula.".into(),
            agente: Default::default(),
        },
        provedor,
        modelo: "m".into(),
        chave,
        chaves_extra: Vec::new(),
        tempo_limite: Duration::from_secs(30),
    }
}

fn pedido(max_segundos: u64) -> PedidoExecucao {
    PedidoExecucao {
        bot: "calc".into(),
        sistema: "Você calcula.".into(),
        tarefa: "oi".into(),
        historico: vec![],
        limites: Limites {
            max_segundos,
            ..Default::default()
        },
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    }
}

fn rapido() -> Repeticao {
    Repeticao {
        tentativas: 0,
        espera_inicial: Duration::from_millis(10),
        espera_maxima: Duration::from_secs(1),
    }
}

/// Conta os avisos de espera de todas as execuções do agente.
#[derive(Default)]
struct Avisos(AtomicUsize);

#[async_trait::async_trait]
impl Observador for Avisos {
    async fn evento(&self, ev: &EventoAgente, e: &Execucao) {
        if let EventoAgente::EsperandoProvedor { motivo, .. } = ev {
            assert!(["sobrecarga", "limite_de_taxa"].contains(&motivo.as_str()));
            assert_eq!(e.estado, EstadoExecucao::Rodando);
            assert!(e.esperando_provedor_ate.is_some());
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
}

struct Cena {
    provedor: Estado,
    avisos: Arc<Avisos>,
    agente: Arc<Agente>,
}

impl Cena {
    /// Agente com o provedor recusando tudo com `status`. `total` = paciência; `None` = sem ela.
    async fn nova(nome: &str, status: u16, total: Option<Duration>) -> Cena {
        let paciencia = total.map(|sobrecarga| Paciencia {
            sobrecarga,
            cota: Duration::from_secs(60),
            primeira: Duration::from_millis(50),
            teto: Duration::from_millis(200),
        });
        Cena::com(nome, status, paciencia).await
    }

    async fn com(nome: &str, status: u16, paciencia: Option<Paciencia>) -> Cena {
        let provedor_falso = Estado::default();
        provedor_falso.fora.store(true, Ordering::SeqCst);
        provedor_falso.status.store(status, Ordering::SeqCst);
        let end = subir(
            Router::new()
                .route("/v1/chat/completions", post(provedor))
                .with_state(provedor_falso.clone()),
        )
        .await;
        let mut repeticao = rapido();
        if status == EXCESSO {
            repeticao.tentativas = 3;
        }
        let c =
            CerebroProvedor::novo(reqwest::Client::new(), &bot(end, nome)).com_repeticao(repeticao);
        let avisos = Arc::new(Avisos::default());
        let agente = Agente::novo(Arc::new(c), Registro::com_embutidas())
            .com_observador(avisos.clone())
            .com_paciencia(paciencia);
        Cena {
            provedor: provedor_falso,
            avisos,
            agente: Arc::new(agente),
        }
    }

    fn lancar(
        &self,
        max_segundos: u64,
        cancelar: &CancellationToken,
    ) -> (String, tokio::task::JoinHandle<Execucao>) {
        let (a, c) = (self.agente.clone(), cancelar.clone());
        let mut e = Execucao::nova(pedido(max_segundos));
        let id = e.id.clone();
        let tarefa = tokio::spawn(async move {
            a.executar_existente(&mut e, c).await;
            e
        });
        (id, tarefa)
    }

    fn voltar(&self) {
        self.provedor.fora.store(false, Ordering::SeqCst);
    }

    fn avisos(&self) -> usize {
        self.avisos.0.load(Ordering::SeqCst)
    }
}

const FOLGADA: Option<Duration> = Some(Duration::from_secs(20));

#[tokio::test]
async fn a_espera_nao_conta_no_limite_de_tempo() {
    let c = Cena::nova("p34-1", 529, FOLGADA).await;
    let livre = CancellationToken::new();
    // Limite de 1 s de trabalho e mais de 3 s de provedor fora: a espera não conta.
    let tarefas: Vec<_> = (0..4).map(|_| c.lancar(1, &livre).1).collect();
    tokio::time::sleep(Duration::from_millis(3500)).await;
    c.voltar();
    for t in tarefas {
        let e = t.await.unwrap();
        assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
        assert!(e.gasto.segundos_esperando_provedor >= 1.0, "{:?}", e.gasto);
        assert!(e.gasto.segundos_ativos < 1.0, "{:?}", e.gasto);
        assert_eq!(e.esperando_provedor_ate, None);
    }
    assert_eq!(c.avisos(), 4, "um aviso por execução");
}

/// 253: com excesso de pedidos sem parar, cada espera do laço vale um pedido só, e as esperas
/// crescem.
#[tokio::test]
async fn excesso_de_pedidos_nao_vira_enxurrada() {
    let c = Cena::nova("p253", EXCESSO, FOLGADA).await;
    let (_, tarefa) = c.lancar(60, &CancellationToken::new());
    tokio::time::sleep(Duration::from_secs(4)).await;
    // 4 da primeira vez e uma depois de cada espera: 50, 100, 200, 400, 800, 800 ms...
    let pedidos = c.provedor.vez.load(Ordering::SeqCst);
    assert!((6..=11).contains(&pedidos), "{pedidos} pedidos em 4 s");
    assert_eq!(c.avisos(), 1);
    tarefa.abort();
}

#[tokio::test]
async fn uma_resposta_boa_acorda_as_paradas_pelo_mesmo_provedor() {
    let minuto = Duration::from_secs(60);
    let c = Cena::com(
        "p34-8",
        529,
        Some(Paciencia {
            sobrecarga: minuto * 10,
            cota: minuto * 10,
            primeira: minuto,
            teto: minuto,
        }),
    )
    .await;
    let livre = CancellationToken::new();
    let tarefas: Vec<_> = (0..3).map(|_| c.lancar(60, &livre).1).collect();
    let prazo = Instant::now() + Duration::from_secs(10);
    while c.avisos() < 3 {
        assert!(Instant::now() < prazo, "as três deviam estar esperando");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    c.voltar();
    // Outra execução conseguiu resposta: sem isso, cada uma dormiria o minuto inteiro.
    Governo::global().anotar("p34-8", Desfecho::Certo, Instant::now(), 0.0);
    for t in tarefas {
        let e = tokio::time::timeout(Duration::from_secs(10), t)
            .await
            .expect("acordou antes da hora")
            .unwrap();
        assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    }
}

#[tokio::test]
async fn quem_chega_no_meio_da_queda_avisa_em_vez_de_ficar_calado_na_fila() {
    let c = Cena::nova("p34-7", 529, FOLGADA).await;
    c.voltar();
    // Outras execuções já levaram várias recusas: a próxima vez de quem chega está longe.
    for _ in 0..8 {
        Governo::global().anotar("p34-7", Desfecho::Cota, Instant::now(), 1.0);
    }
    let e = c.lancar(3, &CancellationToken::new()).1.await.unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(c.avisos(), 1);
}

#[tokio::test]
async fn orientacao_mandada_na_espera_nao_se_perde() {
    let c = Cena::nova("p34-2", 529, FOLGADA).await;
    let (id, tarefa) = c.lancar(60, &CancellationToken::new());
    tokio::time::sleep(Duration::from_millis(300)).await;
    c.agente
        .orientar(&id, "lembre-se de dizer oi")
        .expect("orientação aceita");
    c.voltar();
    let e = tarefa.await.unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    let ultimo = c
        .provedor
        .corpos
        .lock()
        .unwrap()
        .last()
        .unwrap()
        .to_string();
    assert!(ultimo.contains("lembre-se de dizer oi"), "{ultimo}");
}

#[tokio::test]
async fn cancelar_na_espera_para_na_hora() {
    let c = Cena::nova("p34-3", 529, FOLGADA).await;
    let cancelar = CancellationToken::new();
    let (_, tarefa) = c.lancar(60, &cancelar);
    tokio::time::sleep(Duration::from_millis(300)).await;
    cancelar.cancel();
    let e = tokio::time::timeout(Duration::from_secs(1), tarefa)
        .await
        .expect("parou na hora")
        .unwrap();
    assert_eq!(e.estado, EstadoExecucao::Cancelada, "{:?}", e.erro);
}

#[tokio::test]
async fn recusa_que_nao_passa_e_veto() {
    // O 429 do provedor falso é cota esgotada sem hora de volta.
    for (nome, status) in [("p34-401", 401), ("p34-429", 429)] {
        let c = Cena::nova(nome, status, FOLGADA).await;
        let e = c.lancar(60, &CancellationToken::new()).1.await.unwrap();
        assert_eq!(e.estado, EstadoExecucao::Falhou, "{status}");
        assert_eq!(c.provedor.vez.load(Ordering::SeqCst), 1, "{status}");
        assert_eq!(c.avisos(), 0, "{status}");
    }
}

#[tokio::test]
async fn sem_paciencia_ou_com_ela_vencida_falha() {
    for (nome, total, avisos) in [
        ("p34-5", None, 0),
        ("p34-6", Some(Duration::from_millis(300)), 1),
    ] {
        let c = Cena::nova(nome, 529, total).await;
        let e = c.lancar(60, &CancellationToken::new()).1.await.unwrap();
        assert_eq!(e.estado, EstadoExecucao::Falhou);
        assert_eq!(c.avisos(), avisos, "{nome}");
    }
}
