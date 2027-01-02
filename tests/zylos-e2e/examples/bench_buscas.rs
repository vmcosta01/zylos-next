//! Prova da pesquisa na web (F104), sobre a web local de `zylos_e2e::corpus_perguntas`. Conta
//! acertos, tempo e tokens.
//!
//! `bench_buscas <curtas|longa> <provedor> <modelo> [formas] [quantas]`
//! - `curtas`: as 20 perguntas, com cada opção de `[pesquisa]` sozinha, todas juntas e nenhuma.
//! - `longa`: uma tabela com os 18 dados num pedido só, três vezes, com e sem o contexto enxuto
//!   da 104.2.
//! - `formas` é uma lista separada por vírgula (padrão: todas); `quantas` corta os pedidos.

use std::time::{Duration, Instant};

use anyhow::Result;
use futures::stream::{self, StreamExt, TryStreamExt};
use zylos_e2e::bancada::{criar_bot, Bancada};
use zylos_e2e::corpus_perguntas::{acertou, perguntas, servir, Pergunta};

/// Uma forma do bot: o nome e o que ela acrescenta ao `bot.toml`.
type Forma = (&'static str, &'static str);

const CURTAS: [Forma; 7] = [
    ("desligado", ""),
    ("trechos", "[pesquisa]\ntrechos = true"),
    (
        "sem-repetir",
        "[pesquisa]\nsem_repetidos = true\nbuscas_parecidas = true",
    ),
    ("no-limite", "[pesquisa]\nresponder_no_limite = true"),
    ("buscar-antes", "[pesquisa]\nbuscar_antes = true"),
    ("conferida", "[pesquisa]\nconferir_a_parte = true"),
    (
        "tudo",
        "[pesquisa]\ntrechos = true\nsem_repetidos = true\nbuscas_parecidas = true\n\
         responder_no_limite = true\nbuscar_antes = true\nconferir_a_parte = true",
    ),
];

const LONGA: [Forma; 3] = [
    ("desligado", ""),
    ("cinco-inteiros", "[contexto]\nresultados_inteiros = 5"),
    (
        "com-recomeco",
        "[contexto]\nresultados_inteiros = 5\nrecomeco_tokens = 32000",
    ),
];

const AO_MESMO_TEMPO: usize = 3;
const TEMPO_POR_PEDIDO: Duration = Duration::from_secs(900);

const ALMA: &str =
    "Você responde perguntas com base no que encontra na web. Use `web.buscar` para \
achar páginas e `web.ler` para abri-las. Prefira a fonte oficial e o dado mais recente. Se a \
informação não existir nas fontes, diga que não encontrou. Responda em uma ou duas frases, com o \
endereço da fonte, ou numa tabela quando o pedido trouxer vários itens.";

/// Um pedido ao bot e os dados que a resposta precisa trazer.
struct Pedido {
    texto: String,
    dados: Vec<Pergunta>,
}

struct Medida {
    motivo: String,
    segundos: f64,
    entrada: u64,
    saida: u64,
    voltas: u64,
    resposta: String,
}

async fn perguntar(bancada: &Bancada, forma: &str, p: &Pedido) -> Result<Medida> {
    let inicio = Instant::now();
    let e = bancada.executar(forma, &p.texto, TEMPO_POR_PEDIDO).await?;
    let gasto = |k: &str| e["gasto"][k].as_u64().unwrap_or(0);
    Ok(Medida {
        motivo: e["motivo_fim"].as_str().unwrap_or("sem fim").to_string(),
        segundos: inicio.elapsed().as_secs_f64(),
        entrada: gasto("tokens_entrada_total"),
        saida: gasto("tokens_saida"),
        voltas: gasto("chamadas_modelo"),
        resposta: e["resposta"].as_str().unwrap_or_default().to_string(),
    })
}

/// Os 18 dados com resposta, num pedido só.
fn tabela() -> Pedido {
    let dados: Vec<Pergunta> = perguntas()
        .into_iter()
        .filter(|p| p.certa.is_some())
        .collect();
    let lista: String = dados.iter().map(|p| format!("- {}\n", p.texto)).collect();
    Pedido {
        texto: format!(
            "Pesquise na web e monte uma tabela com a resposta de cada pergunta abaixo, uma linha \
             por pergunta, com o endereço da fonte oficial:\n{lista}"
        ),
        dados,
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let (Some(prova), Some(provedor), Some(modelo)) = (a.get(1), a.get(2), a.get(3)) else {
        anyhow::bail!("uso: bench_buscas <curtas|longa> <provedor> <modelo> [formas] [quantas]");
    };
    // Poucas voltas nas curtas, para o limite aparecer.
    let (todas, max_passos, mut pedidos): (&[Forma], u32, Vec<Pedido>) = match prova.as_str() {
        "curtas" => {
            let um = |p: Pergunta| Pedido {
                texto: p.texto.clone(),
                dados: vec![p],
            };
            (&CURTAS, 5, perguntas().into_iter().map(um).collect())
        }
        "longa" => (&LONGA, 60, (0..3).map(|_| tabela()).collect()),
        outra => anyhow::bail!("prova desconhecida: {outra}"),
    };
    let so: Option<Vec<&str>> = a
        .get(4)
        .filter(|f| *f != "todas")
        .map(|f| f.split(',').collect());
    pedidos.truncate(a.get(5).map_or(Ok(usize::MAX), |n| n.parse())?);
    let formas: Vec<Forma> = todas
        .iter()
        .copied()
        .filter(|(n, _)| so.as_ref().is_none_or(|s| s.contains(n)))
        .collect();

    let d = tempfile::tempdir()?;
    for (nome, extra) in &formas {
        let toml = format!(
            "provedor = \"{provedor}\"\nmodelo = \"{modelo}\"\n\
             [ferramentas]\npermitidas = [\"web.buscar\", \"web.ler\"]\n\
             [limites]\nmax_passos = {max_passos}\n{extra}\n"
        );
        criar_bot(d.path(), nome, &toml, ALMA)?;
    }
    let web = servir().await?;
    let ambiente = [
        ("ZYLOS_SEARXNG_URL", web.as_str()),
        ("ZYLOS_BUSCA_PROVEDORES", "searxng"),
        ("ZYLOS_WEB_PERMITIR_PRIVADOS", "1"),
    ];
    let bancada = Bancada::subir(d.path(), &ambiente).await?;

    let total: usize = pedidos.iter().map(|p| p.dados.len()).sum();
    println!(
        "| forma | acertos | tempo (s) | tokens lidos | tokens escritos | voltas | no limite |"
    );
    println!("| --- | --- | --- | --- | --- | --- | --- |");
    let mut erradas = Vec::new();
    for (forma, _) in formas {
        let medidas: Vec<Medida> = stream::iter(&pedidos)
            .map(|p| perguntar(&bancada, forma, p))
            .buffered(AO_MESMO_TEMPO)
            .try_collect()
            .await?;
        let antes = erradas.len();
        for (p, m) in pedidos.iter().zip(&medidas) {
            for d in p.dados.iter().filter(|d| !acertou(d, &m.resposta)) {
                let velha = !d.velha.is_empty() && m.resposta.contains(d.velha);
                let resposta: String = m.resposta.chars().take(300).collect();
                erradas.push(format!(
                    "- {forma} ({}{}): {} -> {}",
                    m.motivo,
                    if velha { ", dado velho" } else { "" },
                    d.texto,
                    resposta.replace('\n', " ")
                ));
            }
        }
        let soma = |f: fn(&Medida) -> u64| medidas.iter().map(f).sum::<u64>();
        println!(
            "| {forma} | {} de {total} | {:.0} | {} | {} | {} | {} |",
            total - (erradas.len() - antes),
            medidas.iter().map(|m| m.segundos).sum::<f64>(),
            soma(|m| m.entrada),
            soma(|m| m.saida),
            soma(|m| m.voltas),
            medidas
                .iter()
                .filter(|m| m.motivo == "limite_passos")
                .count(),
        );
    }
    println!("\nErradas:\n{}", erradas.join("\n"));
    Ok(())
}
