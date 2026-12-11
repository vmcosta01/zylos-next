//! 09 — Benchmark: 10 contas, cada uma numa execução nova; o agente precisa usar uma
//! ferramenta `matematica.*` e responder com o número certo. Passa com 8 acertos ou mais.
//!
//! `cargo run -p zylos-exemplos --example 09_matematica_dez_vezes`
//!
//! Com `ZYLOS_BOT` e `suporta_ferramentas = false` no `bot.toml`, mede o modo de ferramentas
//! por texto (F28.4) com um modelo de verdade: o modelo não recebe ferramentas nativas e
//! precisa pedir a conta no formato de texto.

use serde_json::json;
use tokio_util::sync::CancellationToken;
use zylos_agente::{EstadoExecucao, PedidoExecucao, TipoPasso};
use zylos_exemplos::{agente, limites, ultimo_resultado, CerebroRoteiro, Volta};
use zylos_ferramentas::Registro;
use zylos_pensar::conversa::{Mensagem, Parte};

/// (expressão, resultado esperado). Números que um modelo erra de cabeça.
const CONTAS: [(&str, &str); 10] = [
    ("17 * 23", "391"),
    ("348 + 917", "1265"),
    ("1234 - 567", "667"),
    ("84 * 76", "6384"),
    ("9801 / 99", "99"),
    ("123 * 45", "5535"),
    ("2048 + 4096", "6144"),
    ("731 * 19", "13889"),
    ("10000 - 3333", "6667"),
    ("56 * 89", "4984"),
];

/// A expressão entre crases na tarefa (o roteiro faz o papel de um modelo obediente).
fn expressao(msgs: &[Mensagem]) -> String {
    msgs.iter()
        .find_map(|m| match m {
            Mensagem::Usuario { partes } => partes.iter().find_map(|p| match p {
                Parte::Texto { texto } => texto.split('`').nth(1).map(str::to_string),
                _ => None,
            }),
            _ => None,
        })
        .unwrap_or_default()
}

/// Só os dígitos de um texto (o modelo pode escrever "6.384" ou "6,384").
fn digitos(t: &str) -> String {
    t.chars().filter(char::is_ascii_digit).collect()
}

#[tokio::main]
async fn main() {
    let mut acertos = 0;
    for (i, (conta, esperado)) in CONTAS.iter().enumerate() {
        let roteiro = CerebroRoteiro::novo(|msgs| match ultimo_resultado(msgs) {
            None => Volta::Ferramenta {
                nome: "matematica.calcular".into(),
                argumentos: json!({"expressao": expressao(msgs)}),
            },
            Some(r) => Volta::Texto(format!("Resultado: {r}")),
        });
        let e = agente(roteiro, Registro::com_embutidas())
            .executar(
                PedidoExecucao {
                    espaco_modo: Default::default(),
                    bot: "calculadora".into(),
                    sistema: "Você nunca faz contas de cabeça: use sempre uma ferramenta \
                              matematica.* e responda só com o número."
                        .into(),
                    tarefa: format!("Quanto é `{conta}`?"),
                    historico: vec![],
                    limites: {
                        // Provedores lentos (GhostCLI) passaram dos 120 s numa conta só.
                        let mut l = limites();
                        l.max_segundos = l.max_segundos.max(240);
                        l
                    },
                    aprovacao: Default::default(),
                    conversa_id: None,
                },
                CancellationToken::new(),
            )
            .await;
        zylos_exemplos::gravar_para_portao(&e);
        let usou = e.passos.iter().any(|p| {
            p.tipo == TipoPasso::Ferramenta
                && p.detalhe["nome"]
                    .as_str()
                    .is_some_and(|n| n.starts_with("matematica."))
                && p.detalhe["erro"] != true
        });
        let resposta = e.resposta.clone().unwrap_or_default();
        // O número certo aparece na resposta (sem confundir 99 com 991: compara palavra a palavra).
        let certo = resposta
            .split(|c: char| c.is_whitespace() || c == ':' || c == '=')
            .any(|pedaco| digitos(pedaco) == *esperado);
        let ok = e.estado == EstadoExecucao::Concluida && usou && certo;
        if ok {
            acertos += 1;
        }
        println!(
            "{:>2}. {conta} = {esperado}: {} (ferramenta: {usou}, resposta: {:?})",
            i + 1,
            if ok { "ok" } else { "ERRO" },
            resposta.chars().take(80).collect::<String>()
        );
        if let Some(erro) = &e.erro {
            println!("    erro da execução: {erro}");
        }
        if !ok && std::env::var("ZYLOS_BENCH_DETALHE").is_ok() {
            // O que o modelo escreveu de fato, para depurar o modo por texto.
            for m in &e.mensagens {
                if let Mensagem::Assistente { partes, chamadas } = m {
                    let t: String = partes
                        .iter()
                        .filter_map(|p| match p {
                            Parte::Texto { texto } => Some(texto.as_str()),
                            _ => None,
                        })
                        .collect();
                    println!(
                        "    modelo: {:?} chamadas: {:?}",
                        t.chars().take(400).collect::<String>(),
                        chamadas.iter().map(|c| &c.nome).collect::<Vec<_>>()
                    );
                }
            }
            for p in &e.passos {
                println!(
                    "    passo {:?}: {}",
                    p.tipo,
                    p.detalhe.to_string().chars().take(300).collect::<String>()
                );
            }
        }
    }
    println!("acertos: {acertos}/10");
    assert!(acertos >= 8, "o benchmark pede 8 de 10; teve {acertos}");
}
