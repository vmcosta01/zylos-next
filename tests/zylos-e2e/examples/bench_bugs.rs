//! Benchmark do agente de código (F25.1l) com modelo de verdade: o zylos conserta os 10 bugs
//! semeados de `docs/benchmarks/bugs-semeados`?
//!
//! `cargo run -p zylos-e2e --example bench_bugs -- ghostcli <modelo> [ids...]`
//!
//! Para cada bug, copia o repositório para uma pasta nova e sobe um bot do modo programador
//! nela (`[espaco] pasta`, `[programador] testar = "testes.rodar"`, `revisar_edicoes`). Cada
//! edição chega como pedido de aprovação com o diff na prévia; o benchmark confere a prévia e
//! aprova, como a pessoa faria no cockpit. No fim roda o teste do bug com o Python da máquina
//! e confere que nenhum arquivo de `tests/` mudou. Aceite do plano: 7 de 10. A chave vem da
//! variável do provedor (para a GhostCLI, `GHOSTCLI_API_KEY`) e nunca é impressa.
//!
//! Com `ZYLOS_BUGS_SKILL=metodo-corrigir-defeito` (F34.9), o bot recebe também o texto daquela
//! skill, e o resultado conta quantos consertos vieram com prova: o próprio bot viu o teste
//! falhar antes de editar e passar depois, e entregou o bloco `Evidência`. Aceite: 8 de 10.

use std::path::Path;
use std::time::{Duration, Instant};

use axum::Router;
use serde_json::{json, Value};
use zylos_agente::Passo;
use zylos_e2e::bugs::{carregar, copiar, corrigir, passa, provou, python, repositorio};
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

const ALMA: &str = "Você é um engenheiro de software cuidadoso. Leia o teste que falha e o \
código, conserte a causa do bug com a menor mudança possível e rode os testes. Nunca mude os \
arquivos de tests/.";

/// O conteúdo de cada arquivo de `tests/`, para conferir que o agente não mexeu neles.
fn testes(pasta: &Path) -> Vec<(String, String)> {
    let mut v: Vec<_> = std::fs::read_dir(pasta.join("tests"))
        .unwrap()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "py"))
        .map(|e| {
            (
                e.file_name().to_string_lossy().into_owned(),
                std::fs::read_to_string(e.path()).unwrap_or_default(),
            )
        })
        .collect();
    v.sort();
    v
}

/// O nome do bot de um bug: nome de bot só aceita minúsculas, dígitos e `-`, então `_` vira
/// `-` (o id original continua achando a pasta do bug).
fn nome_do_bot(id: &str) -> String {
    format!("bug-{}", id.replace('_', "-"))
}

/// O texto da skill pedida em `ZYLOS_BUGS_SKILL`, sem o cabeçalho.
fn skill() -> Option<(String, String)> {
    let nome = std::env::var("ZYLOS_BUGS_SKILL")
        .ok()
        .filter(|n| !n.is_empty())?;
    let arquivo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../skills")
        .join(&nome)
        .join("SKILL.md");
    let texto = std::fs::read_to_string(&arquivo)
        .unwrap_or_else(|e| panic!("skill {}: {e}", arquivo.display()));
    let corpo = texto.splitn(3, "---").nth(2).unwrap_or(&texto).trim();
    Some((nome, corpo.to_string()))
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let provedor = a.get(1).cloned().unwrap_or_else(|| "ghostcli".into());
    let modelo = a
        .get(2)
        .cloned()
        .expect("uso: bench_bugs <provedor> <modelo> [ids...]");
    let so: Vec<String> = a.iter().skip(3).cloned().collect();
    assert!(python().is_some(), "o benchmark precisa de Python 3.9+");

    let skill = skill();
    let alma = match &skill {
        Some((_, corpo)) => format!("{ALMA}\n\nSiga esta skill do começo ao fim:\n\n{corpo}\n"),
        None => ALMA.to_string(),
    };
    let repo = repositorio();
    let bugs: Vec<_> = carregar(&repo)
        .into_iter()
        .filter(|b| so.is_empty() || so.contains(&b.id))
        .collect();
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let copias = p.join("copias");
    std::fs::create_dir_all(&copias).unwrap();
    std::env::set_var("ZYLOS_PASTAS_APROVADAS", &copias);
    for b in &bugs {
        // Um bug por repositório: os outros nove vêm com a correção conhecida.
        let pasta = copias.join(&b.id);
        copiar(&repo, &pasta);
        for outro in carregar(&repo).iter().filter(|o| o.id != b.id) {
            corrigir(&pasta, outro);
        }
        let bot = p.join("bots").join(nome_do_bot(&b.id));
        std::fs::create_dir_all(&bot).unwrap();
        let caminho = pasta.canonicalize().unwrap().display().to_string();
        std::fs::write(
            bot.join("bot.toml"),
            format!(
                "provedor = \"{provedor}\"\nmodelo = \"{modelo}\"\n\n[ferramentas]\npermitidas = [\"arquivos.*\", \"testes.rodar\"]\n\n[limites]\nmax_passos = 30\nmax_segundos = 600\n\n[espaco]\npasta = '{caminho}'\n\n[programador]\ntestar = \"testes.rodar\"\nmax_rodadas = 3\nrevisar_edicoes = true\n"
            ),
        )
        .unwrap();
        std::fs::write(bot.join("ALMA.md"), &alma).unwrap();
    }
    let cfg = Config {
        pasta_bots: p.join("bots"),
        arquivo_chaves: p.join(".env"),
        provedores_extra: None,
        tempo_limite: Duration::from_secs(180),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::padrao_do_ambiente(&|k| std::env::var(k).ok()),
    )
    .com_espacos(p.join("espacos"));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://127.0.0.1:{}/api/v1", l.local_addr().unwrap().port());
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let http = reqwest::Client::builder().no_proxy().build().unwrap();

    let mut por_bug = Vec::new();
    let (mut corrigidos, mut com_prova) = (0, 0);
    let (mut tokens_entrada, mut tokens_saida) = (0u64, 0u64);
    for b in &bugs {
        let pasta = copias.join(&b.id);
        let antes = testes(&pasta);
        let ini = Instant::now();
        let tarefa = format!(
            "O teste {} falha. Encontre e conserte o bug no código (provavelmente em {}). \
             Não mude os testes.",
            b.teste, b.arquivo
        );
        let r: Value = http
            .post(format!("{url}/bots/{}/executar", nome_do_bot(&b.id)))
            .json(&json!({"tarefa": tarefa}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let Some(id) = r["execucao_id"].as_str().map(str::to_string) else {
            eprintln!("{}: não começou: {r}", b.id);
            por_bug.push(json!({"id": b.id, "corrigido": false, "erro": r}));
            continue;
        };
        let (mut aprovacoes, mut com_previa) = (0, 0);
        let e: Value = loop {
            let e: Value = http
                .get(format!("{url}/execucoes/{id}"))
                .send()
                .await
                .unwrap()
                .json()
                .await
                .unwrap();
            match e["estado"].as_str().unwrap_or_default() {
                "aguardando_aprovacao" => {
                    aprovacoes += 1;
                    let edicoes = e["pendentes"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|c| {
                            c["nome"]
                                .as_str()
                                .is_some_and(|n| n.starts_with("arquivos."))
                        })
                        .count();
                    let previas = e["previas"].as_object().map(|m| m.len()).unwrap_or(0);
                    com_previa += previas.min(edicoes);
                    http.post(format!("{url}/execucoes/{id}/decidir"))
                        .json(&json!({"aprovar": true}))
                        .send()
                        .await
                        .unwrap();
                }
                "concluida" | "falhou" | "cancelada" => break e,
                _ => {}
            }
            if ini.elapsed() > Duration::from_secs(900) {
                let _ = http
                    .post(format!("{url}/execucoes/{id}/cancelar"))
                    .send()
                    .await;
                break e;
            }
            tokio::time::sleep(Duration::from_millis(700)).await;
        };
        // O teste do bug e a suíte inteira (o conserto não pode quebrar os outros).
        let passou =
            passa(&pasta, &b.teste) == Some(true) && passa(&pasta, "discover") == Some(true);
        let testes_intactos = testes(&pasta) == antes;
        let ok = passou && testes_intactos;
        corrigidos += usize::from(ok);
        let passos: Vec<Passo> = serde_json::from_value(e["passos"].clone()).unwrap_or_default();
        let provado = ok
            && provou(&passos)
            && e["resposta"]
                .as_str()
                .is_some_and(|r| r.to_lowercase().contains("evidência"));
        com_prova += usize::from(provado);
        tokens_entrada += e["gasto"]["tokens_entrada"].as_u64().unwrap_or(0);
        tokens_saida += e["gasto"]["tokens_saida"].as_u64().unwrap_or(0);
        eprintln!(
            "{}: {} ({:.0} s, {} aprovações)",
            b.id,
            if ok { "corrigido" } else { "não" },
            ini.elapsed().as_secs_f64(),
            aprovacoes
        );
        por_bug.push(json!({
            "id": b.id,
            "corrigido": ok,
            "com_prova": provado,
            "teste_passa": passou,
            "testes_intactos": testes_intactos,
            "estado": e["estado"],
            "motivo_fim": e["motivo_fim"],
            "rodadas_de_teste": e["laco_testes"]["rodadas"],
            "aprovacoes": aprovacoes,
            "edicoes_com_previa": com_previa,
            "segundos": ini.elapsed().as_secs_f64(),
        }));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "provedor": provedor,
            "modelo": modelo,
            "corrigidos": corrigidos,
            "total": bugs.len(),
            "skill": skill.as_ref().map(|(nome, _)| nome),
            "com_prova": com_prova,
            "aceite_8_de_10_com_prova": bugs.len() == 10 && com_prova >= 8,
            "tokens_entrada": tokens_entrada,
            "tokens_saida": tokens_saida,
            "aceite_7_de_10": bugs.len() == 10 && corrigidos >= 7,
            "bugs": por_bug,
        }))
        .unwrap()
    );
}
