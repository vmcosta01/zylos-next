//! 13 — Achar um elemento da tela pela descrição (F67.10, `computador.achar`).
//!
//! `cargo run -p zylos-exemplos --example 13_achar_na_tela`
//!
//! Sem rede: um print sintético e um roteiro no lugar do modelo. Com modelo de verdade:
//! - `ZYLOS_BOT`: bot com modelo de visão (quem acha o ponto);
//! - `ZYLOS_TESTE_PRINT`: caminho de um PNG de uma tela real;
//! - `ZYLOS_JUIZ` (opcional): outro bot, que olha um recorte em volta de cada ponto e diz
//!   se ele caiu no elemento pedido;
//! - `ZYLOS_TESTE_SAIDA` (opcional): pasta onde gravar esses recortes (`<n>.png`).
//!
//! As descrições vêm dos argumentos (`-- "o menu Arquivo" "o botão fechar"`); o padrão é
//! "o botão Salvar" e "o botão Comprar ingressos".

use std::sync::Arc;

use axum::{routing::post, Json, Router};
use base64::Engine;
use serde_json::{json, Value};
use zylos_agente::achar_na_tela::AcharNaTela;
use zylos_agente::{Cerebro, CerebroProvedor};
use zylos_exemplos::{cerebro, modelo_real, CerebroRoteiro, Volta};
use zylos_ferramentas::computador::achar::{recortar, Regiao};
use zylos_ferramentas::computador::Canal;
use zylos_ferramentas::{Contexto, Ferramenta};
use zylos_pensar::conversa::{Mensagem, Parte};

/// PNG preto de 200x100.
const PRINT_SINTETICO: &str = "iVBORw0KGgoAAAANSUhEUgAAAMgAAABkCAIAAABM5OhcAAAAUElEQVR42u3BAQEAAACCIP+vbkhAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAPwZ6sQAAb+uJtwAAAAASUVORK5CYII=";

/// Lado do recorte que o juiz vê.
const LADO: u32 = 160;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let descricoes = if args.is_empty() {
        vec![
            "o botão Salvar".to_string(),
            "o botão Comprar ingressos".to_string(),
        ]
    } else {
        args
    };
    let print = match std::env::var("ZYLOS_TESTE_PRINT") {
        Ok(caminho) => base64::engine::general_purpose::STANDARD
            .encode(std::fs::read(&caminho).expect("ler ZYLOS_TESTE_PRINT")),
        Err(_) => PRINT_SINTETICO.to_string(),
    };

    // O app desktop de mentira: devolve o print a cada captura.
    let servido = print.clone();
    let app = Router::new().route(
        "/acao",
        post(move |Json(_): Json<Value>| {
            let png = servido.clone();
            async move { Json(json!({"texto": "Tela", "imagem_png": png, "dados": {"print": 1}})) }
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("porta local");
    let url = format!("http://{}", l.local_addr().expect("endereço"));
    tokio::spawn(async move { axum::serve(l, app).await.expect("desktop de mentira") });

    // Sem modelo real: acha só o "Salvar".
    let roteiro = CerebroRoteiro::novo(|msgs| {
        let pedido = format!("{msgs:?}");
        Volta::Texto(if pedido.contains("Salvar") {
            r#"{"x": 5, "y": 20}"#.into()
        } else {
            r#"{"nao_encontrado": true}"#.into()
        })
    });
    let ferramenta = AcharNaTela::novo(
        Canal::novo(url, "token-de-teste-0123456789"),
        cerebro(roteiro),
        None,
    );
    let saida = std::env::var("ZYLOS_TESTE_SAIDA").ok();
    let juiz = std::env::var("ZYLOS_JUIZ")
        .ok()
        .filter(|n| !n.trim().is_empty())
        .map(|n| cerebro_do_bot(n.trim()));

    let (mut achados, mut nao_achados, mut erros, mut confirmados) = (0, 0, 0, 0);
    let mut pontos = Vec::new();
    for (i, descricao) in descricoes.iter().enumerate() {
        let r = ferramenta
            .executar(json!({"descricao": descricao}), &Contexto::default())
            .await;
        let dados = match r {
            Ok(s) => s.dados.unwrap_or(Value::Null),
            Err(e) => {
                println!("{descricao}: erro: {e}");
                erros += 1;
                continue;
            }
        };
        if !dados["achado"].as_bool().unwrap_or(false) {
            println!("{descricao}: não encontrado");
            nao_achados += 1;
            continue;
        }
        let x = dados["x"].as_u64().unwrap_or(0) as u32;
        let y = dados["y"].as_u64().unwrap_or(0) as u32;
        println!("{descricao}: ({x}, {y})");
        achados += 1;
        pontos.push((descricao.clone(), x, y));
        // Recorte em volta do ponto; perto da borda o ponto não fica no meio.
        let canto = Regiao {
            x: x.saturating_sub(LADO / 2),
            y: y.saturating_sub(LADO / 2),
            largura: LADO,
            altura: LADO,
        };
        let Ok((recorte, usada)) = recortar(&print, &canto) else {
            continue;
        };
        if let Some(pasta) = &saida {
            let _ = std::fs::create_dir_all(pasta);
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(&recorte)
                .expect("recorte em base64");
            let _ = std::fs::write(format!("{pasta}/{i}.png"), bytes);
        }
        if let Some(juiz) = &juiz {
            let (px, py) = (x - usada.x, y - usada.y);
            let pergunta = format!(
                "Neste recorte de uma tela, o ponto ({px}, {py}) (pixels a partir do canto de \
                 cima à esquerda) está sobre: \"{descricao}\"? Responda só sim ou nao."
            );
            let msgs = [Mensagem::Usuario {
                partes: vec![
                    Parte::Imagem {
                        mime: "image/png".into(),
                        base64: recorte,
                    },
                    Parte::texto(pergunta),
                ],
            }];
            match juiz.pensar("", &msgs, &[]).await {
                Ok(r) => {
                    let resposta = r.texto().to_lowercase();
                    let primeira = resposta
                        .split(|c: char| !c.is_alphanumeric())
                        .find(|p| !p.is_empty())
                        .unwrap_or("");
                    let sim = primeira == "sim";
                    println!("  juiz: {}", if sim { "sim" } else { "nao" });
                    confirmados += usize::from(sim);
                }
                Err(e) => println!("  juiz falhou: {e:?}"),
            }
        }
    }
    println!("achados: {achados}, não encontrados: {nao_achados}, erros: {erros}");
    if juiz.is_some() {
        println!("juiz confirmou: {confirmados} de {achados}");
    }
    if !modelo_real() {
        assert_eq!(pontos, vec![("o botão Salvar".to_string(), 1, 2)]);
        assert_eq!((nao_achados, erros), (1, 0));
    }
}

/// O cérebro de outro bot (o juiz), como `zylos_exemplos::cerebro` faz com `ZYLOS_BOT`.
fn cerebro_do_bot(nome: &str) -> Arc<dyn Cerebro> {
    let cfg = zylos_pensar::Config::do_ambiente();
    let bot = zylos_pensar::preparar(&cfg, &|n| std::env::var(n).ok(), nome)
        .unwrap_or_else(|e| panic!("não preparou o bot {nome}: {e}"));
    println!("(juiz: {}/{})", bot.provedor.nome, bot.modelo);
    Arc::new(CerebroProvedor::novo(
        zylos_pensar::cliente_provedor().expect("cliente HTTP do provedor"),
        &bot,
    ))
}
