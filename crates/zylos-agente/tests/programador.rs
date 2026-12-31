//! Aceite do agente de código (F11): num repositório com um bug semeado, o agente lê,
//! corrige, roda os testes, cria um ramo, faz commit, envia e abre o pull request.
//! O modelo é um roteiro; o git, os testes e o "GitHub" (um servidor falso) são de verdade.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::repositorio::{self, OpcoesGithub};
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

struct Roteiro(Mutex<VecDeque<RespostaConversa>>);

#[async_trait]
impl Cerebro for Roteiro {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "m"
    }
    async fn pensar(
        &self,
        _: &str,
        _: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(RespostaConversa {
                partes: vec![Parte::texto("Pronto: corrigi a soma e abri o PR.")],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            }))
    }
}

fn chama(nome: &str, a: Value) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: nome.replace('.', "-"),
            nome: nome.into(),
            argumentos: a,
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

fn sh(pasta: &Path, args: &[&str]) {
    let s = std::process::Command::new("git")
        .current_dir(pasta)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        s.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&s.stderr)
    );
}

fn tem(prog: &str) -> bool {
    std::process::Command::new(prog)
        .arg("--version")
        .output()
        .is_ok()
}

#[tokio::test]
async fn corrige_bug_semeado_testa_e_abre_pr() {
    if !tem("git") || !tem("make") {
        eprintln!("sem git ou make: pulando");
        return;
    }
    // "GitHub" falso.
    let pedidos: Arc<Mutex<Vec<Value>>> = Arc::default();
    let p2 = pedidos.clone();
    let app = Router::new().route(
        "/repos/ana/app/pulls",
        post(move |Json(c): Json<Value>| {
            let p2 = p2.clone();
            async move {
                p2.lock().unwrap().push(c);
                (
                    axum::http::StatusCode::CREATED,
                    Json(json!({"number": 7, "html_url": "https://github.com/ana/app/pull/7"})),
                )
            }
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });

    // Repositório com o bug e um remoto "ana/app.git" local.
    let d = tempfile::tempdir().unwrap();
    let remoto = d.path().join("ana/app.git");
    std::fs::create_dir_all(&remoto).unwrap();
    sh(&remoto, &["init", "-q", "--bare"]);
    let repo = d.path().join("app");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("soma.sh"), "#!/bin/sh\necho $(( $1 - $2 ))\n").unwrap();
    std::fs::write(
        repo.join("teste.sh"),
        "#!/bin/sh\nr=$(sh soma.sh 2 3)\n[ \"$r\" = \"5\" ] || { echo \"esperava 5, veio $r\"; exit 1; }\necho ok\n",
    )
    .unwrap();
    std::fs::write(repo.join("Makefile"), "test:\n\tsh teste.sh\n").unwrap();
    sh(&repo, &["init", "-q"]);
    sh(&repo, &["add", "-A"]);
    sh(&repo, &["commit", "-q", "-m", "inicio"]);
    sh(
        &repo,
        &["remote", "add", "origin", remoto.to_str().unwrap()],
    );
    sh(&repo, &["push", "-q", "-u", "origin", "main"]);

    let mut r = Registro::com_nativas();
    for f in zylos_ferramentas::programador::todas()
        .into_iter()
        .chain(repositorio::locais())
        .chain(repositorio::remotas(OpcoesGithub {
            token: Some("ghp_falso".into()),
            api: api.clone(),
            qualquer_servidor: true,
        }))
    {
        r.registrar_arc(f).unwrap();
    }
    let roteiro = Roteiro(Mutex::new(VecDeque::from([
        chama("testes.rodar", json!({})),
        chama("arquivos.ler", json!({"caminho": "soma.sh"})),
        chama(
            "arquivos.editar_varios",
            json!({"edicoes": [{"caminho": "soma.sh", "antigo": "$1 - $2", "novo": "$1 + $2"}]}),
        ),
        chama("testes.rodar", json!({})),
        chama("git.ramo", json!({"nome": "fix/soma"})),
        chama(
            "git.commit",
            json!({"mensagem": "fix: soma somava subtraindo"}),
        ),
        chama("git.enviar", json!({})),
        chama(
            "github.abrir_pr",
            json!({"titulo": "fix: soma", "corpo": "Corrige a soma.", "base": "main"}),
        ),
    ])));
    let agente = Agente::novo(Arc::new(roteiro), r).com_pasta_fixa(repo.clone());
    let pedido = PedidoExecucao {
        bot: "programador".into(),
        sistema: "Você corrige bugs.".into(),
        tarefa: "O teste da soma falha. Corrija e abra um PR.".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao {
            sempre: vec![],
            nunca: vec![
                "testes.rodar".into(),
                "git.enviar".into(),
                "github.abrir_pr".into(),
            ],
            ..Default::default()
        },
        conversa_id: None,
        espaco_modo: Default::default(),
    };
    let e = agente.executar(pedido, CancellationToken::new()).await;
    let resultados: Vec<(String, bool)> = e
        .mensagens
        .iter()
        .filter_map(|m| match m {
            Mensagem::ResultadoFerramenta { partes, erro, .. } => Some((
                partes
                    .iter()
                    .filter_map(|p| match p {
                        Parte::Texto { texto } => Some(texto.clone()),
                        _ => None,
                    })
                    .collect::<String>(),
                *erro,
            )),
            _ => None,
        })
        .collect();
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{resultados:#?}");
    assert!(resultados[0].0.starts_with("Falhou"), "{:?}", resultados[0]);
    assert!(resultados[3].0.starts_with("Passou"), "{:?}", resultados[3]);
    assert!(resultados.iter().all(|r| !r.1), "{resultados:#?}");
    assert_eq!(
        std::fs::read_to_string(repo.join("soma.sh")).unwrap(),
        "#!/bin/sh\necho $(( $1 + $2 ))\n"
    );
    // O ramo chegou ao remoto e o PR foi pedido com ele.
    let o = std::process::Command::new("git")
        .current_dir(&remoto)
        .args(["log", "--format=%s", "fix/soma"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&o.stdout).contains("fix: soma somava subtraindo"));
    let p = pedidos.lock().unwrap().clone();
    assert_eq!(p.len(), 1);
    assert_eq!(p[0]["head"], "fix/soma");
    assert_eq!(p[0]["base"], "main");
    assert!(resultados[7].0.contains("pull/7"), "{:?}", resultados[7]);
}

/// Regras de envio na ferramenta real: sem teste verde, para o ramo principal ou com chave no
/// commit, nada chega ao remoto.
#[tokio::test]
async fn envio_que_fura_as_regras_e_recusado() {
    if !tem("git") || !tem("make") {
        eprintln!("sem git ou make: pulando");
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let remoto = d.path().join("ana/app.git");
    std::fs::create_dir_all(&remoto).unwrap();
    sh(&remoto, &["init", "-q", "--bare"]);
    let repo = d.path().join("app");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("Makefile"), "test:\n\ttrue\n").unwrap();
    sh(&repo, &["init", "-q"]);
    sh(&repo, &["add", "-A"]);
    sh(&repo, &["commit", "-q", "-m", "inicio"]);
    sh(
        &repo,
        &["remote", "add", "origin", remoto.to_str().unwrap()],
    );
    sh(&repo, &["push", "-q", "-u", "origin", "main"]);

    let mut r = Registro::com_nativas();
    let sem_token = OpcoesGithub {
        qualquer_servidor: true,
        ..Default::default()
    };
    for f in zylos_ferramentas::programador::todas()
        .into_iter()
        .chain(repositorio::locais())
        .chain(repositorio::remotas(sem_token))
    {
        r.registrar_arc(f).unwrap();
    }
    // Montada em pedaços para o próprio teste não parecer um vazamento.
    let chave = format!("ghp_{}", "aB3dE5gH7jK9mN1pQ3sT5vW7yZ9bC1dE3fG5");
    let roteiro = Roteiro(Mutex::new(VecDeque::from([
        chama(
            "arquivos.escrever",
            json!({"caminho": "nota.md", "conteudo": chave}),
        ),
        chama("git.commit", json!({"mensagem": "nota"})),
        chama("git.enviar", json!({})),
        chama("testes.rodar", json!({})),
        chama("git.enviar", json!({"remoto": "origin"})),
        chama("git.ramo", json!({"nome": "zylos/nota"})),
        chama("git.enviar", json!({"caminho": "."})),
        chama(
            "github.abrir_pr",
            json!({"titulo": "nota", "corpo": "Anota.", "base": "main"}),
        ),
    ])));
    let agente = Agente::novo(Arc::new(roteiro), r).com_pasta_fixa(repo.clone());
    let pedido = PedidoExecucao {
        bot: "programador".into(),
        sistema: "Você programa.".into(),
        tarefa: "Anote e envie.".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao {
            sempre: vec![],
            nunca: vec![
                "testes.rodar".into(),
                "git.enviar".into(),
                "github.abrir_pr".into(),
            ],
            ..Default::default()
        },
        conversa_id: None,
        espaco_modo: Default::default(),
    };
    let e = agente.executar(pedido, CancellationToken::new()).await;
    let recusas: Vec<String> = e
        .mensagens
        .iter()
        .filter_map(|m| match m {
            Mensagem::ResultadoFerramenta {
                partes, erro: true, ..
            } => Some(format!("{partes:?}")),
            _ => None,
        })
        .collect();
    assert_eq!(recusas.len(), 4, "{recusas:#?}");
    assert!(recusas[0].contains("ainda não foram compilados e testados"));
    assert!(recusas[1].contains("ramo principal (main)"));
    assert!(recusas[2].contains("há chave") && !recusas[2].contains(&chave));
    // O modelo diz que abriu o PR; a pessoa lê que não.
    let resposta = e.resposta.unwrap_or_default();
    assert!(
        resposta.contains("a última tentativa de abrir o pull request falhou"),
        "{resposta}"
    );

    let o = std::process::Command::new("git")
        .current_dir(&remoto)
        .args(["log", "--all", "--format=%s"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "inicio");
}
