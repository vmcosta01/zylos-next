//! 20 — Busca nas saídas antigas (F44.1) e economia por ferramenta (F44.7) numa execução real:
//! a mesma tarefa com `contexto.buscar` disponível e sem ela.
//!
//! `cargo run -p zylos-exemplos --example 20_busca_contexto`
//!
//! Quatro ferramentas (`logs.api`, `logs.fila`, `config.ler`, `metricas.ler`) devolvem ~600
//! linhas cada, com um fato escondido no meio. A saída grande é compactada (só a cabeça e o
//! fim ficam à vista, o resto vai para um depósito `<<ccr:...>>`), então para responder o
//! modelo precisa buscar. Cada execução vira uma linha em `ZYLOS_BUSCA_SAIDA` (padrão
//! `target/busca-contexto.jsonl`) e no fim sai uma tabela por braço (acertos, tokens de
//! entrada, custo, voltas) e a economia por ferramenta da última execução de cada braço.
//!
//! Sem `ZYLOS_BOT`, um roteiro faz o papel do modelo e o CI confere o caminho. Com `ZYLOS_BOT`,
//! `ZYLOS_BUSCA_REPETICOES` (padrão 2) repete cada braço, e o exemplo falha se o braço com busca
//! achar menos de 3 em cada 4 fatos.

use std::io::Write;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{economia_ferramentas, EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, modelo_real, CerebroRoteiro, Volta};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::conversa::{Mensagem, Parte};

const LINHAS: usize = 600;
const LINHA_DO_FATO: usize = 310;

/// (ferramenta, descrição, fato escondido, o que a resposta precisa conter, consulta do roteiro).
const FONTES: [(&str, &str, &str, &str, &str); 4] = [
    (
        "logs.api",
        "Devolve o log da API de hoje (texto grande).",
        "ERROR incidente LC-4471 no pedido 77812: pagamento recusado duas vezes",
        "LC-4471",
        "incidente pedido",
    ),
    (
        "logs.fila",
        "Devolve o log da fila de envio de hoje (texto grande).",
        "WARN fila parada por 312 segundos aguardando o banco",
        "312",
        "fila parada segundos",
    ),
    (
        "config.ler",
        "Devolve a configuração do serviço de pedidos (texto grande).",
        "timeout_banco_ms = 9150",
        "9150",
        "timeout_banco_ms",
    ),
    (
        "metricas.ler",
        "Devolve as métricas da última hora (texto grande).",
        "p99_checkout_ms 2875",
        "2875",
        "p99_checkout_ms",
    ),
];

fn texto_grande(ferramenta: &str, fato: &str) -> String {
    let mut t = String::new();
    for i in 0..LINHAS {
        if i == LINHA_DO_FATO {
            t.push_str(&format!(
                "2026-12-12T09:{:02}:{:02}Z {fato}\n",
                i / 60,
                i % 60
            ));
        } else {
            t.push_str(&format!(
                "2026-12-12T09:{:02}:{:02}Z INFO {ferramenta} item {} ok em {} ms no nó {}\n",
                i / 60,
                i % 60,
                10_000 + i,
                20 + i % 37,
                i % 5
            ));
        }
    }
    t
}

struct Fixa(Perfil, String);

#[async_trait]
impl Ferramenta for Fixa {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto(self.1.clone()))
    }
}

fn resultados_texto(msgs: &[Mensagem]) -> String {
    let mut t = String::new();
    for m in msgs {
        if let Mensagem::ResultadoFerramenta { partes, .. } = m {
            for p in partes {
                if let Parte::Texto { texto } = p {
                    t.push_str(texto);
                    t.push('\n');
                }
            }
        }
    }
    t
}

/// A resposta do roteiro: cada fato que estiver à vista nos resultados.
fn resposta(msgs: &[Mensagem]) -> Volta {
    let t = resultados_texto(msgs);
    let achados: Vec<&str> = FONTES
        .iter()
        .filter(|f| t.contains(f.2))
        .map(|f| f.3)
        .collect();
    Volta::Texto(format!("fatos: {}", achados.join(" ")))
}

/// Chama as quatro ferramentas; depois, se `busca`, uma `contexto.buscar` por fato; e responde.
fn roteiro(busca: bool) -> impl Fn(&[Mensagem]) -> Volta + Send + Sync + 'static {
    move |msgs| {
        let n = zylos_exemplos::resultados(msgs);
        if let Some(f) = FONTES.get(n) {
            return Volta::Ferramenta {
                nome: f.0.into(),
                argumentos: json!({}),
            };
        }
        match FONTES.get(n - FONTES.len()) {
            Some(f) if busca => Volta::Ferramenta {
                nome: zylos_ferramentas::CONTEXTO_BUSCAR.into(),
                argumentos: json!({"consulta": f.4}),
            },
            _ => resposta(msgs),
        }
    }
}

fn acertos(resposta: &str) -> usize {
    let r = resposta.replace(['*', '`'], "");
    FONTES.iter().filter(|f| r.contains(f.3)).count()
}

#[tokio::main]
async fn main() {
    let saida =
        std::env::var("ZYLOS_BUSCA_SAIDA").unwrap_or_else(|_| "target/busca-contexto.jsonl".into());
    let repeticoes: usize = if modelo_real() {
        std::env::var("ZYLOS_BUSCA_REPETICOES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(2)
    } else {
        1
    };
    let mut linhas: Vec<Value> = Vec::new();
    let mut ultimos: Vec<(&str, String)> = Vec::new();
    for rep in 0..repeticoes {
        for busca in [true, false] {
            let braco = if busca { "com_busca" } else { "sem_busca" };
            let mut reg = Registro::com_embutidas();
            if !busca {
                reg.remover_prefixo(zylos_ferramentas::CONTEXTO_BUSCAR);
            }
            for (nome, descricao, fato, _, _) in FONTES {
                reg.registrar(Fixa(
                    Perfil::novo(
                        nome,
                        descricao,
                        json!({"type": "object", "properties": {}}),
                        Efeito::Leitura,
                    ),
                    texto_grande(nome, fato),
                ))
                .unwrap();
            }
            let sistema = if busca {
                "Use as ferramentas para responder. Saídas grandes voltam compactadas: para achar \
                 algo nelas, use contexto.buscar com palavras do que procura."
            } else {
                "Use as ferramentas para responder. Saídas grandes voltam compactadas com um \
                 marcador <<ccr:...>>: use contexto.recuperar com a chave para ler o que falta."
            };
            let e = agente(CerebroRoteiro::novo(roteiro(busca)), reg)
                .executar(
                    PedidoExecucao {
                        espaco_modo: Default::default(),
                        bot: "busca".into(),
                        sistema: sistema.into(),
                        tarefa: "Chame logs.api, logs.fila, config.ler e metricas.ler. Depois \
                                 responda: qual o código do incidente (LC-...) no log da API, \
                                 por quantos segundos a fila ficou parada, qual o valor de \
                                 timeout_banco_ms e qual o p99_checkout_ms."
                            .into(),
                        historico: vec![],
                        limites: {
                            let mut l = limites();
                            l.max_segundos = l.max_segundos.max(600);
                            // 4 leituras + uma busca por fato + resposta.
                            l.max_passos = l.max_passos.max(16);
                            l
                        },
                        aprovacao: Default::default(),
                        conversa_id: None,
                    },
                    CancellationToken::new(),
                )
                .await;
            let resposta = e.resposta.clone().unwrap_or_default();
            let certos = if e.estado == EstadoExecucao::Concluida {
                acertos(&resposta)
            } else {
                0
            };
            let economia = economia_ferramentas::relatorio(&e);
            let g = &e.gasto;
            let l = json!({
                "braco": braco, "repeticao": rep, "acertos": certos, "de": FONTES.len(),
                "estado": format!("{:?}", e.estado),
                "tokens_entrada_total": g.tokens_entrada_total.max(g.tokens_entrada),
                "tokens_saida": g.tokens_saida, "cache_lido": g.tokens_cache_lido,
                "custo_usd": g.custo_usd, "voltas": g.chamadas_modelo,
                "segundos": g.segundos_ativos,
                "tokens_poupados": economia.total.diferenca_tokens,
                "ferramentas": economia
                    .linhas
                    .iter()
                    .map(|l| (l.chave.clone(), json!(l.chamadas)))
                    .collect::<serde_json::Map<_, _>>(),
                "resposta": resposta.chars().take(160).collect::<String>(),
            });
            println!("{l}");
            linhas.push(l);
            ultimos.retain(|(b, _)| *b != braco);
            ultimos.push((braco, economia_ferramentas::texto(&economia)));
        }
    }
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
        "\nbraço      execuções  acertos  tokens_entrada(média)  custo_usd(soma)  voltas(média)"
    );
    for b in ["com_busca", "sem_busca"] {
        let ls: Vec<&Value> = linhas.iter().filter(|l| l["braco"] == b).collect();
        let n = ls.len().max(1) as f64;
        let soma = |k: &str| -> f64 { ls.iter().map(|l| l[k].as_f64().unwrap_or(0.0)).sum() };
        println!(
            "{b:<10} {:>9}  {:>4}/{:<2}  {:>21.0}  {:>15.4}  {:>13.1}",
            ls.len(),
            soma("acertos") as usize,
            ls.len() * FONTES.len(),
            soma("tokens_entrada_total") / n,
            soma("custo_usd"),
            soma("voltas") / n
        );
    }
    for (b, t) in &ultimos {
        println!("\neconomia por ferramenta ({b}, última execução):\n{t}");
    }
    if modelo_real() {
        // Sem isto a noite dizia "ok" com 0 de 8 (defeito 304).
        let com: Vec<u64> = linhas
            .iter()
            .filter(|l| l["braco"] == "com_busca")
            .map(|l| l["acertos"].as_u64().unwrap_or(0))
            .collect();
        let (certos, total) = (com.iter().sum::<u64>(), (com.len() * FONTES.len()) as u64);
        if certos * 4 < total * 3 {
            eprintln!(
                "com contexto.buscar o modelo achou {certos} de {total} fatos (mínimo: 3 em 4)"
            );
            std::process::exit(1);
        }
    } else {
        let com = linhas
            .iter()
            .find(|l| l["braco"] == "com_busca")
            .expect("braço com busca");
        assert_eq!(
            com["acertos"],
            FONTES.len(),
            "com contexto.buscar o roteiro deveria achar os {} fatos: {com}",
            FONTES.len()
        );
        assert!(
            com["tokens_poupados"].as_i64().unwrap_or(0) > 0,
            "a compactação deveria poupar tokens: {com}"
        );
    }
}
