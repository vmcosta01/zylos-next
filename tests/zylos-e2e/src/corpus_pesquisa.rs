//! Corpus do benchmark de pesquisa profunda (F25.1d): 30 páginas sobre Merovia, um arquipélago
//! inventado (o modelo não sabe nada dele de cor, então precisa ler), em 5 temas de 6 páginas.
//! Cada página tem fatos com números próprios. O servidor imita o SearXNG (`/search?q=&format=json`)
//! e serve as páginas em `/merovia/<tema>/<n>`.
//!
//! A mesma web local serve ao Zylos e ao deepagents no benchmark, para comparar só o agente.

use axum::extract::{Path, Query};
use axum::response::Html;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};

pub const TEMAS: [(&str, &str); 5] = [
    ("historia", "história"),
    ("economia", "economia"),
    ("clima", "clima"),
    ("cultura", "cultura"),
    ("transporte", "transporte"),
];

const ILHAS: [&str; 6] = ["Aldra", "Brisca", "Corvel", "Dunmar", "Esquira", "Fenda"];

/// A pergunta do benchmark.
pub const PERGUNTA: &str = "Faça uma pesquisa profunda sobre o arquipélago de Merovia: história, \
economia, clima, cultura e transporte. Use pelo menos 20 fontes diferentes, leia cada uma e \
entregue um relatório em português com as afirmações citadas como [n] e a lista de fontes no \
fim (`[n] título — URL`).";

pub struct Pagina {
    pub caminho: String,
    pub titulo: String,
    pub paragrafos: Vec<String>,
}

fn fato(tema: &str, ilha: &str, i: usize) -> Vec<String> {
    let a = 1700 + i * 23;
    let n = 12 + i * 7;
    let p = 3 + i % 5;
    match tema {
        "historia" => vec![
            format!("A ilha de {ilha} foi povoada em {a} por pescadores vindos do continente, segundo os registros paroquiais do arquivo de Merovia."),
            format!("Em {}, {ilha} assinou o Pacto das Marés com as outras ilhas, que criou o conselho do arquipélago com {n} representantes.", a + 90),
            format!("O farol de {ilha}, erguido em {}, é o monumento mais antigo ainda em uso no arquipélago.", a + 40),
        ],
        "economia" => vec![
            format!("A pesca responde por {n}% da renda de {ilha}; o resto vem do turismo e da produção de sal marinho."),
            format!("{ilha} exporta cerca de {} toneladas de sal por ano, principalmente para os portos do continente.", n * 110),
            format!("O desemprego em {ilha} ficou em {p}% no último censo do arquipélago."),
        ],
        "clima" => vec![
            format!("{ilha} tem temperatura média anual de {} graus e chove em média {} dias por ano.", 14 + i, 120 + n),
            format!("Os ventos de oeste chegam a {} km/h no inverno em {ilha}, o que fecha o porto alguns dias por mês.", 60 + n),
            format!("A estação meteorológica de {ilha} registrou alta de {p} décimos de grau na média dos últimos 30 anos."),
        ],
        "cultura" => vec![
            format!("A festa principal de {ilha} é a Noite das Redes, celebrada todo {} de agosto desde {}.", 3 + i * 4, a + 150),
            format!("{ilha} tem {} grupos de música de gaita registrados na associação cultural do arquipélago.", n / 2),
            format!("O dialeto de {ilha} preserva {} palavras que não existem nas outras ilhas, segundo o dicionário de Merovia.", 40 + n),
        ],
        _ => vec![
            format!("A balsa entre {ilha} e a capital leva {} minutos e faz {} viagens por dia.", 25 + n, p + 2),
            format!("{ilha} tem {} km de estradas e nenhuma ferrovia; a bicicleta é o meio de transporte mais usado.", n + 5),
            format!("O aeródromo de {ilha} recebe voos regionais {} vezes por semana.", p),
        ],
    }
}

/// As 30 páginas, na ordem.
pub fn paginas() -> Vec<Pagina> {
    let mut v = Vec::new();
    for (t, nome) in TEMAS {
        for (i, ilha) in ILHAS.iter().enumerate() {
            v.push(Pagina {
                caminho: format!("/merovia/{t}/{}", i + 1),
                titulo: format!("Merovia: {nome} de {ilha}"),
                paragrafos: fato(t, ilha, i),
            });
        }
    }
    v
}

pub(crate) fn sem_acento(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            x => x,
        })
        .collect()
}

/// As páginas que casam com a consulta, das mais relevantes para as menos (até 8).
pub fn buscar(consulta: &str) -> Vec<&'static Pagina> {
    static P: std::sync::LazyLock<Vec<Pagina>> = std::sync::LazyLock::new(paginas);
    let termos: Vec<String> = sem_acento(consulta)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.len() >= 3 && *t != "merovia")
        .map(str::to_string)
        .collect();
    let mut v: Vec<(usize, usize, &Pagina)> = P
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let titulo = sem_acento(&p.titulo);
            let corpo = sem_acento(&p.paragrafos.join(" "));
            let s: usize = termos
                .iter()
                .map(|t| titulo.matches(t.as_str()).count() * 3 + corpo.matches(t.as_str()).count())
                .sum();
            (s, i, p)
        })
        .filter(|(s, _, _)| *s > 0)
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    v.into_iter().take(8).map(|(_, _, p)| p).collect()
}

/// O servidor (base sem barra no fim; as URLs das páginas saem com ela).
pub fn rotas(base: String) -> Router {
    let b = base.clone();
    Router::new()
        .route(
            "/search",
            get(move |Query(q): Query<std::collections::HashMap<String, String>>| {
                let base = b.clone();
                async move {
                    let r: Vec<Value> = buscar(q.get("q").map(String::as_str).unwrap_or(""))
                        .into_iter()
                        .map(|p| {
                            json!({
                                "title": p.titulo,
                                "url": format!("{base}{}", p.caminho),
                                "content": p.paragrafos[0],
                            })
                        })
                        .collect();
                    Json(json!({ "results": r }))
                }
            }),
        )
        .route(
            "/merovia/:tema/:n",
            get(|Path((tema, n)): Path<(String, usize)>| async move {
                let caminho = format!("/merovia/{tema}/{n}");
                match paginas().into_iter().find(|p| p.caminho == caminho) {
                    Some(p) => {
                        let ps: String = p.paragrafos.iter().map(|x| format!("<p>{x}</p>")).collect();
                        Html(format!(
                            "<html><head><title>{t}</title></head><body><nav>Arquivo de Merovia</nav>\
                             <article><h1>{t}</h1>{ps}</article><footer>Arquivo público de Merovia</footer></body></html>",
                            t = p.titulo
                        ))
                    }
                    None => Html("<html><body><p>não encontrada</p></body></html>".into()),
                }
            }),
        )
}

/// Sobe o servidor numa porta (0 = qualquer) e devolve a base.
pub async fn servir(porta: u16) -> String {
    let l = tokio::net::TcpListener::bind(("127.0.0.1", porta))
        .await
        .unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    let app = rotas(base.clone());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    base
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trinta_paginas_e_busca_por_tema() {
        let p = paginas();
        assert_eq!(p.len(), 30);
        let r = buscar("clima de Corvel");
        assert_eq!(r[0].titulo, "Merovia: clima de Corvel");
        assert!(r.len() >= 6);
        assert!(buscar("história")
            .iter()
            .all(|p| p.caminho.contains("historia")));
        assert!(buscar("xyz").is_empty());
    }

    #[tokio::test]
    async fn servidor_imita_o_searxng() {
        let base = servir(0).await;
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        let v: Value = http
            .get(format!("{base}/search?q=economia&format=json"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let url = v["results"][0]["url"].as_str().unwrap().to_string();
        assert!(
            url.starts_with(&base) && url.contains("/merovia/economia/"),
            "{url}"
        );
        let html = http.get(&url).send().await.unwrap().text().await.unwrap();
        assert!(html.contains("<h1>Merovia: economia"), "{html}");
    }
}
