//! 19 — Turnos dobráveis (F56.4) numa tarefa longa: o modelo lê 10 relatórios grandes, um por
//! volta, e no fim soma os totais e diz qual relatório teve o maior. Dois braços com a mesma
//! tarefa: dobras e grafo de trabalho ligados (`ZYLOS_DOBRAS`, `ZYLOS_GRAFO_TRABALHO`) e
//! desligados. Mede tokens de entrada, voltas e acerto.
//!
//! `cargo run -p zylos-exemplos --example 19_dobras_turnos`
//!
//! Sem `ZYLOS_BOT`, um roteiro faz o papel do modelo (lê, dobra o relatório anterior com o
//! total no resumo, e responde) e o CI confere o caminho. Com `ZYLOS_BOT` (modelo real),
//! `ZYLOS_DOBRAS_TAREFAS` (padrão 20) tarefas por braço, `ZYLOS_DOBRAS_PARALELO` (padrão 4)
//! ao mesmo tempo; cada execução vira uma linha em `ZYLOS_DOBRAS_SAIDA` (padrão
//! `target/dobras-turnos.jsonl`) e no fim sai uma tabela por braço. Meta do aceite: braço
//! ligado com ≥20% menos tokens de entrada e sem cair o acerto.

use std::io::Write;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, modelo_real, CerebroRoteiro, Volta};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::conversa::{Mensagem, Parte};

const RELATORIOS: usize = 10;
const LINHAS: usize = 160;

/// Gerador simples e fixo (mesma tarefa nos dois braços).
fn numero(semente: u64, i: u64) -> u64 {
    let mut x = semente
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(i.wrapping_mul(1_442_695_040_888_963_407));
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^ (x >> 29)
}

/// Total do relatório `r` (1..=10) da tarefa `t`.
fn total(t: u64, r: usize) -> u64 {
    1_000 + numero(t * 100 + r as u64, 7) % 9_000
}

/// O relatório: linhas de vendas e, numa linha do meio, o TOTAL.
fn relatorio(t: u64, r: usize) -> String {
    let onde = 20 + (numero(t, r as u64) % 120) as usize;
    let mut s = format!("relatório {r} da loja {t}\n");
    for i in 0..LINHAS {
        if i == onde {
            s.push_str(&format!("relatorio {r} TOTAL={}\n", total(t, r)));
        } else {
            s.push_str(&format!(
                "venda {:05} produto P{:03} quantidade {} valor {} filial {}\n",
                i,
                numero(t + r as u64, i as u64) % 900,
                1 + numero(t, i as u64) % 9,
                10 + numero(r as u64, i as u64) % 990,
                numero(t * r as u64, i as u64) % 40
            ));
        }
    }
    s
}

struct Ler(Perfil, u64);

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let n = a["n"].as_u64().unwrap_or(0) as usize;
        if !(1..=RELATORIOS).contains(&n) {
            return Err(ErroFerramenta::falhou("n vai de 1 a 10"));
        }
        Ok(Saida::texto(relatorio(self.1, n)))
    }
}

fn textos(msgs: &[Mensagem]) -> String {
    let mut t = String::new();
    for m in msgs {
        let partes = match m {
            Mensagem::ResultadoFerramenta { partes, .. } => partes,
            Mensagem::Assistente { partes, .. } => partes,
            Mensagem::Usuario { partes } => partes,
        };
        for p in partes {
            if let Parte::Texto { texto } = p {
                t.push_str(texto);
                t.push('\n');
            }
        }
    }
    t
}

/// Os totais que aparecem no texto ("relatorio N TOTAL=X").
fn totais_vistos(t: &str) -> Vec<(usize, u64)> {
    let mut v: Vec<(usize, u64)> = Vec::new();
    for pedaco in t.split("relatorio ").skip(1) {
        let Some((n, resto)) = pedaco.split_once(" TOTAL=") else {
            continue;
        };
        let Ok(n) = n.trim().parse::<usize>() else {
            continue;
        };
        let x: String = resto.chars().take_while(char::is_ascii_digit).collect();
        if let Ok(x) = x.parse() {
            if !v.iter().any(|(m, _)| *m == n) {
                v.push((n, x));
            }
        }
    }
    v.sort();
    v
}

/// O roteiro: lê um relatório; na volta seguinte dobra o anterior com o total no resumo.
fn roteiro(msgs: &[Mensagem]) -> Volta {
    let lidos: Vec<(String, String)> = msgs
        .iter()
        .enumerate()
        .filter_map(|(i, m)| match m {
            Mensagem::ResultadoFerramenta {
                id_chamada, partes, ..
            } if i + 2 < msgs.len() => match partes.as_slice() {
                [Parte::Texto { texto }] if texto.starts_with("relatório ") => {
                    Some((id_chamada.clone(), texto.clone()))
                }
                _ => None,
            },
            _ => None,
        })
        .collect();
    if let Some((id, texto)) = lidos.first() {
        let resumo = totais_vistos(texto)
            .iter()
            .map(|(n, x)| format!("relatorio {n} TOTAL={x}"))
            .collect::<Vec<_>>()
            .join("; ");
        return Volta::Ferramenta {
            nome: "contexto.dobrar".into(),
            argumentos: json!({"ids": [id], "resumo": resumo}),
        };
    }
    let lidos: Vec<u64> = msgs
        .iter()
        .filter_map(|m| match m {
            Mensagem::Assistente { chamadas, .. } => Some(chamadas),
            _ => None,
        })
        .flatten()
        // O nome que o modelo vê pode vir encurtado (F25.2): o argumento `n` é só da leitura.
        .filter_map(|c| c.argumentos.get("n").and_then(Value::as_u64))
        .collect();
    if let Some(r) = (1..=RELATORIOS as u64).find(|r| !lidos.contains(r)) {
        return Volta::Ferramenta {
            nome: "relatorio.ler".into(),
            argumentos: json!({"n": r}),
        };
    }
    let vistos = totais_vistos(&textos(msgs));
    let soma: u64 = vistos.iter().map(|(_, x)| x).sum();
    let maior = vistos.iter().max_by_key(|(_, x)| *x).map_or(0, |(n, _)| *n);
    Volta::Texto(format!("soma={soma} maior={maior}"))
}

fn certo(resposta: &str, t: u64) -> bool {
    let soma: u64 = (1..=RELATORIOS).map(|r| total(t, r)).sum();
    let maior = (1..=RELATORIOS).max_by_key(|r| total(t, *r)).unwrap_or(0);
    let r = resposta.replace(['*', '`', '.', ' '], "");
    r.contains(&format!("soma={soma}")) && r.contains(&format!("maior={maior}"))
}

/// Liga ou desliga as dobras e o grafo pelas chaves que o agente lê.
fn braco(ligado: bool) {
    for k in ["ZYLOS_DOBRAS", "ZYLOS_GRAFO_TRABALHO"] {
        if ligado {
            std::env::remove_var(k);
        } else {
            std::env::set_var(k, "0");
        }
    }
}

fn numero_env(nome: &str, padrao: usize) -> usize {
    std::env::var(nome)
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(padrao)
}

async fn uma(t: u64, ligado: bool) -> Value {
    let mut reg = Registro::com_embutidas();
    reg.registrar(Ler(
        Perfil::novo(
            "relatorio.ler",
            "Devolve o relatório de vendas número n (1 a 10). Texto grande.",
            json!({"type": "object", "properties": {"n": {"type": "integer", "minimum": 1, "maximum": 10}}, "required": ["n"]}),
            Efeito::Leitura,
        ),
        t,
    ))
    .expect("registro");
    let mut limites = zylos_agente::Limites {
        max_passos: 40,
        max_segundos: 1_200,
        max_tokens_contexto: 40_000,
        ..Default::default()
    };
    if modelo_real() {
        limites.max_custo_usd = Some(
            std::env::var("ZYLOS_TETO_CUSTO_USD")
                .ok()
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(50.0),
        );
    }
    let e = agente(CerebroRoteiro::novo(roteiro), reg)
        .executar(
            PedidoExecucao {
                espaco_modo: Default::default(),
                bot: "dobras".into(),
                sistema: "Use as ferramentas para responder. Trabalhe com cuidado e mantenha \
                          a conversa enxuta."
                    .into(),
                tarefa: format!(
                    "Leia os relatórios de vendas de 1 a {RELATORIOS} com relatorio.ler, um por \
                     vez. Cada um tem uma linha 'relatorio N TOTAL=X'. No fim, responda só no \
                     formato soma=S maior=N, onde S é a soma dos {RELATORIOS} totais e N o \
                     número do relatório com o maior total."
                ),
                historico: vec![],
                limites,
                aprovacao: Default::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;
    let resposta = e.resposta.clone().unwrap_or_default();
    let g = &e.gasto;
    let usou = |nome: &str| {
        e.mensagens
            .iter()
            .filter_map(|m| match m {
                Mensagem::Assistente { chamadas, .. } => Some(chamadas),
                _ => None,
            })
            .flatten()
            .filter(|c| c.nome == nome)
            .count()
    };
    json!({
        "braco": if ligado { "ligado" } else { "desligado" },
        "tarefa": t,
        "acerto": e.estado == EstadoExecucao::Concluida && certo(&resposta, t),
        "estado": format!("{:?}", e.estado),
        "tokens_entrada_total": g.tokens_entrada_total.max(g.tokens_entrada),
        "tokens_saida": g.tokens_saida,
        "voltas": g.chamadas_modelo,
        "dobras": usou("contexto.dobrar"),
        "desdobras": usou("contexto.desdobrar"),
        "anotacoes": usou("trabalho.anotar"),
        "segundos": g.segundos_ativos,
        "resposta": resposta.chars().take(120).collect::<String>(),
    })
}

#[tokio::main]
async fn main() {
    let saida =
        std::env::var("ZYLOS_DOBRAS_SAIDA").unwrap_or_else(|_| "target/dobras-turnos.jsonl".into());
    let real = modelo_real();
    let tarefas = if real {
        numero_env("ZYLOS_DOBRAS_TAREFAS", 20)
    } else {
        1
    };
    let paralelo = numero_env("ZYLOS_DOBRAS_PARALELO", 4).max(1);
    // Com o roteiro, só o braço ligado (o roteiro sempre dobra).
    let bracos: &[bool] = if real { &[true, false] } else { &[true] };
    let mut linhas: Vec<Value> = Vec::new();
    for &ligado in bracos {
        // As chaves são do processo: um braço inteiro por vez, tarefas em paralelo dentro dele.
        braco(ligado);
        let sem = Arc::new(tokio::sync::Semaphore::new(paralelo));
        let mut js = tokio::task::JoinSet::new();
        for t in 1..=tarefas as u64 {
            let sem = sem.clone();
            js.spawn(async move {
                let _vez = sem.acquire_owned().await;
                uma(t, ligado).await
            });
        }
        while let Some(r) = js.join_next().await {
            let l = r.expect("tarefa");
            println!("{l}");
            linhas.push(l);
        }
    }
    braco(true);
    if let Some(p) = std::path::Path::new(&saida).parent() {
        let _ = std::fs::create_dir_all(p);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&saida)
    {
        for l in &linhas {
            let _ = writeln!(f, "{l}");
        }
    }
    println!(
        "\nbraço      execuções  acertos  tokens_entrada(média)  voltas(média)  dobras(média)"
    );
    let mut medias = Vec::new();
    for b in ["ligado", "desligado"] {
        let ls: Vec<&Value> = linhas.iter().filter(|l| l["braco"] == b).collect();
        if ls.is_empty() {
            continue;
        }
        let n = ls.len() as f64;
        let acertos = ls.iter().filter(|l| l["acerto"] == true).count();
        let media = |k: &str| ls.iter().map(|l| l[k].as_f64().unwrap_or(0.0)).sum::<f64>() / n;
        let tokens = media("tokens_entrada_total");
        medias.push(tokens);
        println!(
            "{b:<10} {:>9}  {acertos:>7}  {tokens:>21.0}  {:>13.1}  {:>13.1}",
            ls.len(),
            media("voltas"),
            media("dobras")
        );
    }
    if let [ligado, desligado] = medias[..] {
        if desligado > 0.0 {
            println!(
                "\nbraço ligado gastou {:.1}% {} tokens de entrada que o desligado",
                ((ligado - desligado) / desligado * 100.0).abs(),
                if ligado <= desligado { "menos" } else { "mais" }
            );
        }
    }
    if !real {
        let l = &linhas[0];
        assert_eq!(l["acerto"], true, "o roteiro deveria acertar: {l}");
        assert!(
            l["dobras"].as_u64().unwrap_or(0) >= 5,
            "o roteiro deveria dobrar: {l}"
        );
    }
}
