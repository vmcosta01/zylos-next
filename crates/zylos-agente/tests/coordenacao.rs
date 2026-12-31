//! F34.3 no laço de verdade: agentes na mesma pasta com o mesmo quadro de coordenação.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::sync::{Barrier, Notify};
use tokio_util::sync::CancellationToken;
use zylos_agente::coordenacao::QuadroCoordenacao;
use zylos_agente::*;
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

type Decide = dyn Fn(usize, &[Mensagem]) -> RespostaConversa + Send + Sync;

/// Cérebro que decide pela conversa; pode esperar um portão antes de uma volta.
struct Reativo {
    decide: Box<Decide>,
    voltas: Mutex<usize>,
    vistos: Mutex<Vec<Vec<Mensagem>>>,
    portao: Option<(usize, Arc<Notify>)>,
    barreira: Option<(usize, Arc<Barrier>)>,
}

impl Reativo {
    fn novo(
        decide: impl Fn(usize, &[Mensagem]) -> RespostaConversa + Send + Sync + 'static,
    ) -> Self {
        Reativo {
            decide: Box::new(decide),
            voltas: Mutex::new(0),
            vistos: Mutex::new(Vec::new()),
            portao: None,
            barreira: None,
        }
    }
}

#[async_trait]
impl Cerebro for Reativo {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "modelo-falso"
    }
    async fn pensar(
        &self,
        _sistema: &str,
        mensagens: &[Mensagem],
        _ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let volta = {
            let mut v = self.voltas.lock().unwrap();
            *v += 1;
            *v - 1
        };
        if let Some((k, n)) = &self.portao {
            if *k == volta {
                n.notified().await;
            }
        }
        if let Some((k, b)) = &self.barreira {
            if *k == volta {
                b.wait().await;
            }
        }
        self.vistos.lock().unwrap().push(mensagens.to_vec());
        Ok((self.decide)(volta, mensagens))
    }
}

fn chamar(nome: &str, a: Value) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: format!("c-{}", uuid::Uuid::new_v4()),
            nome: nome.into(),
            argumentos: a,
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

fn fim() -> RespostaConversa {
    RespostaConversa {
        partes: vec![Parte::texto("pronto")],
        chamadas: vec![],
        motivo_parada: MotivoParada::Fim,
        uso: None,
    }
}

fn pedido(bot: &str) -> PedidoExecucao {
    PedidoExecucao {
        bot: bot.into(),
        sistema: "teste".into(),
        tarefa: "edite x.txt".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    }
}

fn agente(c: Arc<Reativo>, pasta: &std::path::Path, q: &Arc<QuadroCoordenacao>) -> Agente {
    Agente::novo(c, Registro::com_nativas())
        .com_pasta_fixa(pasta)
        .com_coordenacao(q.clone())
}

/// Último resultado de ferramenta: (nome da chamada, primeiro texto, erro).
fn ultimo(m: &[Mensagem]) -> Option<(String, String, bool)> {
    let i = m
        .iter()
        .rposition(|x| matches!(x, Mensagem::ResultadoFerramenta { .. }))?;
    let Mensagem::ResultadoFerramenta { partes, erro, .. } = &m[i] else {
        return None;
    };
    let nome = m[..i].iter().rev().find_map(|x| match x {
        Mensagem::Assistente { chamadas, .. } => chamadas.first().map(|c| c.nome.clone()),
        _ => None,
    })?;
    let texto = match partes.first() {
        Some(Parte::Texto { texto }) => texto.clone(),
        _ => String::new(),
    };
    Some((nome, texto, *erro))
}

/// O nome que o modelo viu pode vir encurtado pela economia de tokens (F25.2): `ler` por
/// `arquivos.ler`.
fn mesmo(visto: &str, nome: &str) -> bool {
    visto == nome
        || nome
            .rsplit_once('.')
            .is_some_and(|(_, curto)| curto == visto)
}

fn todo_texto(m: &[Mensagem]) -> String {
    m.iter()
        .flat_map(|x| match x {
            Mensagem::ResultadoFerramenta { partes, .. } | Mensagem::Usuario { partes } => {
                partes.clone()
            }
            _ => vec![],
        })
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn b_e_avisado_com_diff_e_nao_grava_sobre_a_versao_velha() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("x.txt"), "linha 1\n").unwrap();
    let q = QuadroCoordenacao::novo();
    let portao = Arc::new(Notify::new());

    let mut b = Reativo::novo(|volta, m| match volta {
        0 => chamar("arquivos.ler", json!({"caminho": "x.txt"})),
        // Grava sem saber que A mudou o arquivo: tem de ser recusado.
        1 => chamar(
            "arquivos.escrever",
            json!({"caminho": "x.txt", "conteudo": "linha 1\nde B\n"}),
        ),
        2 => chamar("arquivos.ler", json!({"caminho": "x.txt"})),
        3 => {
            let (_, atual, _) = ultimo(m).unwrap();
            chamar(
                "arquivos.escrever",
                json!({"caminho": "x.txt", "conteudo": format!("{atual}de B\n")}),
            )
        }
        _ => fim(),
    });
    b.portao = Some((1, portao.clone()));
    let b = Arc::new(b);
    let ag_b = agente(b.clone(), d.path(), &q);
    let tarefa_b = tokio::spawn(async move {
        ag_b.executar(pedido("bot-b"), CancellationToken::new())
            .await
    });

    // Espera B entrar na volta 1 (parado no portão): aí a leitura da volta 0 já foi
    // registrada no quadro. Esperar só a volta 0 deixava uma janela em que A gravava antes
    // do registro (o CI de cobertura, mais lento, pegou).
    let t0 = Instant::now();
    while *b.voltas.lock().unwrap() < 2 {
        assert!(t0.elapsed() < Duration::from_secs(20));
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    let a = Arc::new(Reativo::novo(|volta, _| match volta {
        0 => chamar("arquivos.ler", json!({"caminho": "x.txt"})),
        1 => chamar(
            "arquivos.escrever",
            json!({"caminho": "x.txt", "conteudo": "linha 1\nde A\n"}),
        ),
        _ => fim(),
    }));
    let ea = agente(a, d.path(), &q)
        .executar(pedido("bot-a"), CancellationToken::new())
        .await;
    assert_eq!(ea.estado, EstadoExecucao::Concluida, "{:?}", ea.erro);
    let quando_a_gravou = Instant::now();
    // O aviso já está na caixa de B (B está parado no modelo).
    let b_id = q
        .membros(&d.path().canonicalize().unwrap())
        .into_iter()
        .map(|(id, _)| id)
        .next()
        .unwrap();
    assert!(q.pendentes(&b_id) >= 1);
    assert!(quando_a_gravou.elapsed() < Duration::from_secs(1));
    portao.notify_one();

    let eb = tarefa_b.await.unwrap();
    assert_eq!(eb.estado, EstadoExecucao::Concluida, "{:?}", eb.erro);
    let vistos = b.vistos.lock().unwrap().clone();
    // Volta 2: viu a recusa e o aviso com o diff de A.
    let antes_da_volta_2 = todo_texto(&vistos[2]);
    assert!(
        antes_da_volta_2.contains("mudou pelo agente"),
        "{antes_da_volta_2}"
    );
    assert!(
        antes_da_volta_2.contains("[coordenação]"),
        "{antes_da_volta_2}"
    );
    assert!(antes_da_volta_2.contains("+ de A"), "{antes_da_volta_2}");
    assert!(eb.passos.iter().any(|p| p.tipo == TipoPasso::Coordenacao));
    assert_eq!(
        std::fs::read_to_string(d.path().join("x.txt")).unwrap(),
        "linha 1\nde A\nde B\n",
        "nada do trabalho de A se perdeu"
    );
    // Os dois terminaram: o quadro ficou vazio.
    assert!(q.membros(&d.path().canonicalize().unwrap()).is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn quatro_agentes_gravam_o_mesmo_arquivo_sem_perder_nada() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("x.txt"), "início\n").unwrap();
    let q = QuadroCoordenacao::novo();
    // Todos leem a mesma versão antes de qualquer um gravar.
    let barreira = Arc::new(Barrier::new(4));
    let recusas = Arc::new(Mutex::new(0usize));
    let mut tarefas = Vec::new();
    for k in 0..4 {
        let recusas = recusas.clone();
        let mut c = Reativo::novo(move |_, m| match ultimo(m) {
            None => chamar("arquivos.ler", json!({"caminho": "x.txt"})),
            Some((n, atual, false)) if mesmo(&n, "arquivos.ler") => chamar(
                "arquivos.escrever",
                json!({"caminho": "x.txt", "conteudo": format!("{atual}agente {k}\n")}),
            ),
            Some((n, _, true)) if mesmo(&n, "arquivos.escrever") => {
                *recusas.lock().unwrap() += 1;
                chamar("arquivos.ler", json!({"caminho": "x.txt"}))
            }
            _ => fim(),
        });
        c.barreira = Some((1, barreira.clone()));
        let ag = agente(Arc::new(c), d.path(), &q);
        tarefas.push(tokio::spawn(async move {
            ag.executar(pedido(&format!("bot-{k}")), CancellationToken::new())
                .await
        }));
    }
    for t in tarefas {
        let e = t.await.unwrap();
        assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    }
    let final_ = std::fs::read_to_string(d.path().join("x.txt")).unwrap();
    for k in 0..4 {
        assert!(
            final_.contains(&format!("agente {k}\n")),
            "perdeu agente {k}:\n{final_}"
        );
    }
    assert_eq!(final_.lines().count(), 5, "{final_}");
    // Três gravaram sobre a versão velha na primeira tentativa e foram barrados.
    assert!(*recusas.lock().unwrap() >= 3);
}

#[tokio::test]
async fn o_agente_nao_grava_a_lista_de_funcionalidades_por_fora() {
    let d = tempfile::tempdir().unwrap();
    sessao_longa::inicializar(
        d.path(),
        vec![sessao_longa::Funcionalidade {
            id: "f1".into(),
            categoria: "x".into(),
            descricao: "y".into(),
            passos: vec![],
            passa: false,
        }],
        "true",
    )
    .unwrap();
    let c = Arc::new(Reativo::novo(|volta, _| match volta {
        0 => chamar(
            "arquivos.escrever",
            json!({"caminho": "./.zylos/sessao/funcionalidades.json", "conteudo": "{\"funcionalidades\": []}"}),
        ),
        1 => chamar(
            "arquivos.editar",
            json!({"caminho": ".zylos/sessao/funcionalidades.json", "antigo": "false", "novo": "true"}),
        ),
        _ => fim(),
    }));
    // Mesmo sem quadro de coordenação a proteção vale.
    let e = Agente::novo(c.clone(), {
        let mut r = Registro::com_nativas();
        for f in sessao_longa::ferramentas() {
            r.registrar_arc(f).unwrap();
        }
        r
    })
    .com_pasta_fixa(d.path())
    .executar(pedido("bot"), CancellationToken::new())
    .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    let texto = todo_texto(&e.mensagens);
    assert_eq!(
        texto.matches("protocolo de sessão longa").count(),
        2,
        "{texto}"
    );
    let l = sessao_longa::ler(d.path()).unwrap();
    assert_eq!(l.funcionalidades.len(), 1);
    assert!(!l.funcionalidades[0].passa);
}

/// 146: a execução que acaba sem `sessao.encerrar` não segura a próxima sessão.
#[tokio::test]
async fn execucao_que_acaba_solta_a_trava_da_sessao_longa() {
    let d = tempfile::tempdir().unwrap();
    sessao_longa::inicializar(
        d.path(),
        vec![sessao_longa::Funcionalidade {
            id: "f1".into(),
            categoria: "x".into(),
            descricao: "y".into(),
            passos: vec![],
            passa: false,
        }],
        "true",
    )
    .unwrap();
    let c = Arc::new(Reativo::novo(|volta, _| match volta {
        0 => chamar("sessao.iniciar", json!({})),
        _ => fim(),
    }));
    let mut r = Registro::com_nativas();
    for f in sessao_longa::ferramentas() {
        r.registrar_arc(f).unwrap();
    }
    let e = Agente::novo(c, r)
        .com_pasta_fixa(d.path())
        .executar(pedido("bot"), CancellationToken::new())
        .await;
    let texto = todo_texto(&e.mensagens);
    assert!(texto.contains("começou"), "{texto}");
    sessao_longa::iniciar_sessao(d.path(), "outra").unwrap();
}
