//! 21 — Busca entre saídas (F44.1) quando o modelo não sabe onde está o fato: oito ferramentas
//! devolvem ~600 linhas cada, todas no mesmo formato, e a resposta exige seguir uma cadeia por
//! três saídas diferentes (incidente → pedido → nó e tempo de fila).
//!
//! `cargo run -p zylos-exemplos --example 21_busca_entre_saidas`
//!
//! As saídas grandes são compactadas e as linhas do fato não chamam atenção (mesmo formato das
//! vizinhas), então elas não ficam à vista. Sem `contexto.buscar`, o modelo precisa adivinhar em
//! qual depósito `<<ccr:...>>` procurar; com ela, uma busca acha o incidente e outra acha o
//! pedido em todas as saídas. Cada execução vira uma linha em `ZYLOS_BUSCA_SAIDA` (padrão
//! `target/busca-entre-saidas.jsonl`), com as chamadas por ferramenta.
//!
//! Sem `ZYLOS_BOT`, um roteiro faz o papel do modelo e o CI confere o caminho. Com `ZYLOS_BOT`,
//! `ZYLOS_BUSCA_REPETICOES` (padrão 1) repete cada braço, e o exemplo falha se o braço com busca
//! não acertar a cadeia inteira nenhuma vez.

use std::io::Write;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{economia_ferramentas, EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, modelo_real, CerebroRoteiro, Volta};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::conversa::{Mensagem, Parte};

const LINHAS: usize = 600;
const INCIDENTE: &str = "LC-4471";
const PEDIDO: &str = "77812";
const NO: &str = "7";
const ESPERA: &str = "4321";

/// (ferramenta, descrição). O incidente está em `logs.api`, o nó em `logs.balanceador` e a
/// espera em `logs.fila`; as outras cinco só têm linhas comuns.
const FONTES: [(&str, &str); 8] = [
    (
        "logs.auth",
        "Devolve o log de autenticação de hoje (texto grande).",
    ),
    (
        "logs.cache",
        "Devolve o log do cache de hoje (texto grande).",
    ),
    (
        "logs.fila",
        "Devolve o log da fila de pedidos de hoje (texto grande).",
    ),
    (
        "logs.email",
        "Devolve o log de envio de e-mails de hoje (texto grande).",
    ),
    (
        "logs.balanceador",
        "Devolve o log do balanceador de hoje (texto grande).",
    ),
    ("logs.api", "Devolve o log da API de hoje (texto grande)."),
    (
        "logs.pagamento",
        "Devolve o log de pagamentos de hoje (texto grande).",
    ),
    (
        "logs.estoque",
        "Devolve o log de estoque de hoje (texto grande).",
    ),
];

/// Uma linha comum (`pedido` e `extra` variam) ou a linha do fato, no mesmo formato.
fn linha(ferramenta: &str, i: usize, pedido: &str, extra: &str) -> String {
    format!(
        "2026-12-12T09:{:02}:{:02}Z INFO {ferramenta} pedido {pedido} {extra}\n",
        i / 60,
        i % 60
    )
}

fn texto_grande(ferramenta: &str, posicao: usize) -> String {
    let fato = 150 + posicao * 37;
    let mut t = String::new();
    for i in 0..LINHAS {
        let comum = (90_000 + i * 7 + posicao).to_string();
        let (pedido, extra) = match (ferramenta, i == fato) {
            ("logs.api", true) => (PEDIDO.to_string(), format!("status=ok ref={INCIDENTE}")),
            ("logs.api", false) => (comum, format!("status=ok ref=LC-{}", 1000 + i)),
            ("logs.balanceador", true) => (PEDIDO.to_string(), format!("atendido no nó {NO}")),
            ("logs.balanceador", false) => (comum, format!("atendido no nó {}", i % 5)),
            ("logs.fila", true) => (PEDIDO.to_string(), format!("espera {ESPERA} ms")),
            ("logs.fila", false) => (comum, format!("espera {} ms", 20 + i % 37)),
            _ => (comum, format!("ok em {} ms", 10 + i % 41)),
        };
        t.push_str(&linha(ferramenta, i, &pedido, &extra));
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

/// A palavra depois de `marca` na primeira linha que contém `filtro`.
fn depois<'a>(t: &'a str, filtro: &str, marca: &str) -> Option<&'a str> {
    t.lines()
        .filter(|l| l.contains(filtro))
        .find_map(|l| l.split(marca).nth(1))
        .and_then(|r| r.split_whitespace().next())
}

/// Lê as oito saídas; com `busca`, procura o incidente, depois o pedido; e responde com o que
/// estiver à vista.
fn roteiro(busca: bool) -> impl Fn(&[Mensagem]) -> Volta + Send + Sync + 'static {
    move |msgs| {
        let n = zylos_exemplos::resultados(msgs);
        if let Some(f) = FONTES.get(n) {
            return Volta::Ferramenta {
                nome: f.0.into(),
                argumentos: json!({}),
            };
        }
        let t = resultados_texto(msgs);
        let pedido = depois(&t, &format!("ref={INCIDENTE}"), "pedido ");
        let buscar = |consulta: &str| Volta::Ferramenta {
            nome: zylos_ferramentas::CONTEXTO_BUSCAR.into(),
            argumentos: json!({ "consulta": consulta }),
        };
        match (busca, n - FONTES.len(), pedido) {
            (true, 0, _) => buscar(INCIDENTE),
            (true, 1, Some(p)) => buscar(&format!("pedido {p}")),
            _ => {
                let p = pedido.unwrap_or("?");
                let alvo = format!("pedido {p} ");
                let no = depois(&t, &alvo, "nó ").unwrap_or("?");
                let espera = depois(&t, &alvo, "espera ").unwrap_or("?");
                Volta::Texto(format!("pedido={p} no={no} espera_ms={espera}"))
            }
        }
    }
}

fn acertos(resposta: &str) -> usize {
    let r = resposta.replace(['*', '`'], "");
    let numeros: Vec<&str> = r.split(|c: char| !c.is_ascii_digit()).collect();
    [PEDIDO, NO, ESPERA]
        .iter()
        .filter(|v| numeros.contains(v))
        .count()
}

#[tokio::main]
async fn main() {
    let saida = std::env::var("ZYLOS_BUSCA_SAIDA")
        .unwrap_or_else(|_| "target/busca-entre-saidas.jsonl".into());
    let repeticoes: usize = if modelo_real() {
        std::env::var("ZYLOS_BUSCA_REPETICOES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1)
    } else {
        1
    };
    let mut linhas: Vec<Value> = Vec::new();
    for rep in 0..repeticoes {
        for busca in [true, false] {
            let braco = if busca { "com_busca" } else { "sem_busca" };
            let mut reg = Registro::com_embutidas();
            if !busca {
                reg.remover_prefixo(zylos_ferramentas::CONTEXTO_BUSCAR);
            }
            for (posicao, (nome, descricao)) in FONTES.into_iter().enumerate() {
                reg.registrar(Fixa(
                    Perfil::novo(
                        nome,
                        descricao,
                        json!({"type": "object", "properties": {}}),
                        Efeito::Leitura,
                    ),
                    texto_grande(nome, posicao),
                ))
                .unwrap();
            }
            let sistema = if busca {
                "Use as ferramentas para responder. Saídas grandes voltam compactadas: para achar \
                 algo em qualquer uma delas, use contexto.buscar com palavras do que procura."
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
                        tarefa: format!(
                            "Chame as oito ferramentas de log (logs.auth, logs.cache, logs.fila, \
                             logs.email, logs.balanceador, logs.api, logs.pagamento, \
                             logs.estoque). O incidente {INCIDENTE} aparece em algum desses \
                             logs, ligado a um pedido. Diga o número desse pedido, em qual nó o \
                             balanceador o atendeu e quantos ms ele esperou na fila. Responda \
                             no formato pedido=N no=N espera_ms=N."
                        ),
                        historico: vec![],
                        limites: {
                            let mut l = limites();
                            l.max_segundos = l.max_segundos.max(900);
                            l.max_passos = l.max_passos.max(24);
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
                "braco": braco, "repeticao": rep, "acertos": certos, "de": 3,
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
            ls.len() * 3,
            soma("tokens_entrada_total") / n,
            soma("custo_usd"),
            soma("voltas") / n
        );
    }
    // Defeito 335: todas as execuções paravam no teto de custo e o exemplo terminava "ok".
    if !linhas
        .iter()
        .any(|l| l["braco"] == "com_busca" && l["acertos"] == 3)
    {
        eprintln!("FALHOU: com busca, nenhuma execução acertou a cadeia inteira");
        std::process::exit(1);
    }
    if !modelo_real() {
        let braco = |b: &str| {
            linhas
                .iter()
                .find(|l| l["braco"] == b)
                .cloned()
                .unwrap_or_default()
        };
        let (com, sem) = (braco("com_busca"), braco("sem_busca"));
        assert_eq!(
            com["acertos"], 3,
            "com busca o roteiro segue a cadeia: {com}"
        );
        assert_eq!(
            sem["acertos"], 0,
            "sem busca as linhas do fato não deveriam ficar à vista: {sem}"
        );
    }
}
