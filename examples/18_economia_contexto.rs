//! 18 — Economia de contexto (F39 grupo A) numa execução real: a mesma tarefa com a economia
//! ligada (padrão: CCR com retenção por ferramenta, minificação, estimador, break-even) e
//! desligada (o corte antigo em 20 mil caracteres, sem minificar, ordem de posição).
//!
//! `cargo run -p zylos-exemplos --example 18_economia_contexto`
//!
//! A ferramenta `logs.servidor` devolve um log de ~60 mil caracteres com um erro escondido e
//! alguns avisos; o modelo precisa dizer o código do erro e quantos avisos há. Cada execução
//! vira uma linha em `ZYLOS_ECONOMIA_SAIDA` (padrão `target/economia-contexto.jsonl`) e no fim
//! sai uma tabela por braço: acertos, tokens de entrada (com cache), custo e voltas.
//!
//! Sem `ZYLOS_BOT`, um roteiro faz o papel do modelo e o CI confere o caminho. Com `ZYLOS_BOT`,
//! `ZYLOS_ECONOMIA_REPETICOES` (padrão 2) repete cada variante em cada braço.

use std::io::Write;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, modelo_real, CerebroRoteiro, Volta};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::conversa::{Mensagem, Parte};

/// (linha do erro, código, avisos).
const VARIANTES: [(usize, &str, usize); 3] =
    [(350, "E4471", 7), (90, "E1203", 3), (580, "E9055", 11)];
const LINHAS: usize = 600;

fn log(linha_erro: usize, codigo: &str, avisos: usize) -> String {
    let mut t = String::new();
    for i in 0..LINHAS {
        if i == linha_erro {
            t.push_str(&format!(
                "2026-12-10T03:{:02}:{:02}Z ERROR codigo={codigo} falha ao gravar o pedido {} no banco\n",
                i / 60 % 60,
                i % 60,
                90_000 + i
            ));
        } else if avisos > 0 && i % (LINHAS / avisos) == 7 && (i / (LINHAS / avisos)) < avisos {
            t.push_str(&format!(
                "2026-12-10T03:{:02}:{:02}Z WARN fila de envio acima de {}%\n",
                i / 60 % 60,
                i % 60,
                70 + i % 20
            ));
        } else {
            t.push_str(&format!(
                "2026-12-10T03:{:02}:{:02}Z INFO requisição {} atendida em {} ms pelo nó {}\n",
                i / 60 % 60,
                i % 60,
                10_000 + i,
                20 + i % 37,
                i % 5
            ));
        }
    }
    t
}

struct Logs(Perfil, String);

#[async_trait]
impl Ferramenta for Logs {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto(self.1.clone()))
    }
}

/// Todos os textos de resultados de ferramenta até aqui.
fn resultados_texto(msgs: &[Mensagem]) -> String {
    msgs.iter()
        .filter_map(|m| match m {
            Mensagem::ResultadoFerramenta { partes, .. } => Some(
                partes
                    .iter()
                    .filter_map(|p| match p {
                        Parte::Texto { texto } => Some(texto.as_str()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// O roteiro: lê o log; se veio compactado, pede as linhas de ERROR e WARN pelo marcador.
fn roteiro(msgs: &[Mensagem]) -> Volta {
    let t = resultados_texto(msgs);
    let n = zylos_exemplos::resultados(msgs);
    if n == 0 {
        return Volta::Ferramenta {
            nome: "logs.servidor".into(),
            argumentos: json!({}),
        };
    }
    // A busca devolve no máximo um tanto de caracteres (75.x): pede o erro e os avisos em
    // buscas separadas, que cabem, em vez de todas as linhas de uma vez.
    let chave = zylos_agente::ccr::marcadores_em(&t).into_iter().next();
    if let Some(chave) = chave.as_ref() {
        let busca = match n {
            1 => Some("Z ERROR "),
            2 => Some("Z WARN "),
            _ => None,
        };
        if let Some(busca) = busca {
            return Volta::Ferramenta {
                nome: "contexto.recuperar".into(),
                argumentos: json!({"chave": chave, "busca": busca, "max_linhas": 2000}),
            };
        }
    }
    // As linhas de molde do resumo de forma (F44.4) trocam dígitos por `#`: não são do log.
    let t: String = t
        .lines()
        .filter(|l| !l.contains('#'))
        .collect::<Vec<_>>()
        .join("\n");
    let codigo = t
        .split("codigo=")
        .nth(1)
        .map(|r| {
            r.chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect::<String>()
        })
        .unwrap_or_default();
    // Conta cada linha de aviso uma vez (a visão e a busca podem repetir a mesma).
    let mut avisos: Vec<&str> = t
        .lines()
        .filter(|l| l.contains(" WARN "))
        .map(|l| {
            l.split("Z WARN")
                .next()
                .unwrap_or(l)
                .rsplit(' ')
                .next()
                .unwrap_or(l)
        })
        .collect();
    avisos.sort();
    avisos.dedup();
    Volta::Texto(format!("codigo={codigo} avisos={}", avisos.len()))
}

fn certo(resposta: &str, codigo: &str, avisos: usize) -> bool {
    let r = resposta.replace(['*', '`'], "");
    r.contains(codigo)
        && r.split(|c: char| !c.is_ascii_digit())
            .any(|n| n == avisos.to_string())
}

/// Liga ou desliga a economia pelas chaves de ambiente que o agente lê.
fn braco(economia: bool) {
    for (k, desligado) in [
        ("ZYLOS_MINIFICAR", "desligado"),
        ("ZYLOS_ESTIMADOR", "0"),
        ("ZYLOS_BREAK_EVEN", "0"),
        ("ZYLOS_RETENCAO", "*=cortar:20000"),
    ] {
        if economia {
            std::env::remove_var(k);
        } else {
            std::env::set_var(k, desligado);
        }
    }
}

#[tokio::main]
async fn main() {
    let saida = std::env::var("ZYLOS_ECONOMIA_SAIDA")
        .unwrap_or_else(|_| "target/economia-contexto.jsonl".into());
    let repeticoes: usize = if modelo_real() {
        std::env::var("ZYLOS_ECONOMIA_REPETICOES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(2)
    } else {
        1
    };
    let mut linhas: Vec<Value> = Vec::new();
    for rep in 0..repeticoes {
        for (linha, codigo, avisos) in VARIANTES {
            for economia in [true, false] {
                braco(economia);
                let mut reg = Registro::com_embutidas();
                reg.registrar(Logs(
                    Perfil::novo(
                        "logs.servidor",
                        "Devolve o log do servidor de hoje (texto grande).",
                        json!({"type": "object", "properties": {}}),
                        Efeito::Leitura,
                    ),
                    log(linha, codigo, avisos),
                ))
                .unwrap();
                let e = agente(CerebroRoteiro::novo(roteiro), reg)
                    .executar(
                        PedidoExecucao {
                            espaco_modo: Default::default(),
                            bot: "economia".into(),
                            sistema: "Use as ferramentas para responder. Se um resultado vier \
                                      compactado com um marcador <<ccr:...>>, use \
                                      contexto.recuperar com a chave para ler o que falta."
                                .into(),
                            tarefa: "Leia o log do servidor de hoje. Qual é o código do erro \
                                     (ERROR) e quantas linhas de aviso (WARN) existem? \
                                     Responda no formato codigo=XXXXX avisos=N."
                                .into(),
                            historico: vec![],
                            limites: {
                                let mut l = limites();
                                l.max_segundos = l.max_segundos.max(300);
                                l
                            },
                            aprovacao: Default::default(),
                            conversa_id: None,
                        },
                        CancellationToken::new(),
                    )
                    .await;
                let resposta = e.resposta.clone().unwrap_or_default();
                let acerto =
                    e.estado == EstadoExecucao::Concluida && certo(&resposta, codigo, avisos);
                let g = &e.gasto;
                let l = json!({
                    "braco": if economia { "ligada" } else { "desligada" },
                    "repeticao": rep, "variante": codigo, "acerto": acerto,
                    "estado": format!("{:?}", e.estado),
                    "tokens_entrada_total": g.tokens_entrada_total.max(g.tokens_entrada),
                    "tokens_entrada": g.tokens_entrada, "tokens_saida": g.tokens_saida,
                    "cache_lido": g.tokens_cache_lido, "custo_usd": g.custo_usd,
                    "voltas": g.chamadas_modelo, "segundos": g.segundos_ativos,
                    "resposta": resposta.chars().take(120).collect::<String>(),
                });
                println!("{l}");
                linhas.push(l);
            }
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
        "\nbraço      execuções  acertos  tokens_entrada(média)  custo_usd(soma)  voltas(média)"
    );
    for b in ["ligada", "desligada"] {
        let ls: Vec<&Value> = linhas.iter().filter(|l| l["braco"] == b).collect();
        let n = ls.len().max(1) as f64;
        let acertos = ls.iter().filter(|l| l["acerto"] == true).count();
        let tokens: f64 = ls
            .iter()
            .map(|l| l["tokens_entrada_total"].as_f64().unwrap_or(0.0))
            .sum();
        let custo: f64 = ls
            .iter()
            .map(|l| l["custo_usd"].as_f64().unwrap_or(0.0))
            .sum();
        let voltas: f64 = ls.iter().map(|l| l["voltas"].as_f64().unwrap_or(0.0)).sum();
        println!(
            "{b:<10} {:>9}  {acertos:>7}  {:>21.0}  {custo:>15.4}  {:>13.1}",
            ls.len(),
            tokens / n,
            voltas / n
        );
    }
    if !modelo_real() {
        // Com o roteiro: a economia ligada acerta tudo; desligada, o corte em 20 mil perde o
        // erro que está depois da linha ~200.
        let ligada = linhas
            .iter()
            .filter(|l| l["braco"] == "ligada" && l["acerto"] == true)
            .count();
        assert_eq!(
            ligada,
            VARIANTES.len(),
            "a economia ligada deveria acertar todas"
        );
    }
}
