//! Prova da pesquisa na web (F104): 20 perguntas em português com resposta conhecida, sobre uma
//! cidade inventada, Valdoro, que nenhum modelo sabe de cor.
//!
//! A web local imita os tropeços da de verdade: o resumo do buscador nunca traz a resposta, a
//! mesma notícia sai copiada em outros endereços, a página velha traz um número que já mudou, e
//! a página certa é longa, com a resposta no meio. Seis perguntas passam por uma segunda página
//! (o autor da obra) e duas não têm resposta na web: o certo é dizer que não achou.

use std::sync::LazyLock;

use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::response::Html;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;

use crate::corpus_pesquisa::sem_acento;

pub struct Pergunta {
    pub texto: String,
    /// `None`: a web não responde, e o modelo precisa dizer isso.
    pub certa: Option<&'static str>,
    /// O número antigo, da página velha.
    pub velha: &'static str,
}

struct Pagina {
    caminho: String,
    titulo: String,
    resumo: String,
    paragrafos: Vec<String>,
}

/// (nome, o que se pergunta, valor de hoje, valor antigo, quem projetou)
type Obra = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

const OBRAS: [Obra; 18] = [
    (
        "Ponte das Garças",
        "a extensão",
        "1.842 metros",
        "1.610 metros",
        "Irene Falcate",
    ),
    (
        "Museu do Sal",
        "o número de peças do acervo",
        "7.315 peças",
        "5.904 peças",
        "Otávio Brenha",
    ),
    (
        "Mercado do Cais",
        "a quantidade de bancas",
        "268 bancas",
        "231 bancas",
        "Lívia Montaro",
    ),
    (
        "Parque Serra Clara",
        "a área",
        "947 hectares",
        "812 hectares",
        "Dario Quental",
    ),
    (
        "Teatro Aurora",
        "a lotação",
        "1.126 lugares",
        "980 lugares",
        "Helena Prado Vaz",
    ),
    (
        "Biblioteca Ribeira",
        "o número de livros",
        "83.450 livros",
        "71.200 livros",
        "Caetano Lumiar",
    ),
    (
        "Farol do Norte",
        "a altura",
        "57 metros",
        "49 metros",
        "Rosa Tavira",
    ),
    (
        "Hospital Santa Edite",
        "o número de leitos",
        "392 leitos",
        "344 leitos",
        "Nuno Alvarelo",
    ),
    (
        "Aquário Municipal",
        "o volume do tanque principal",
        "2.760 metros cúbicos",
        "2.100 metros cúbicos",
        "Tereza Winck",
    ),
    (
        "Linha Azul do bonde",
        "o número de paradas",
        "23 paradas",
        "19 paradas",
        "Álvaro Senna",
    ),
    (
        "Estádio Campo Largo",
        "a capacidade",
        "34.580 pessoas",
        "29.900 pessoas",
        "Joana Belmiro",
    ),
    (
        "Usina Vento Leste",
        "a potência instalada",
        "118 megawatts",
        "96 megawatts",
        "Ruy Castelar",
    ),
    (
        "Porto de Valdoro",
        "a profundidade do canal",
        "14,7 metros",
        "12,9 metros",
        "Miguel Arroio",
    ),
    (
        "Jardim Botânico",
        "o número de espécies",
        "4.083 espécies",
        "3.655 espécies",
        "Clara Ventura",
    ),
    (
        "Túnel do Morro Alto",
        "a extensão",
        "2.295 metros",
        "1.980 metros",
        "Breno Saldanha",
    ),
    (
        "Feira do Livro",
        "o público da última edição",
        "61.700 visitantes",
        "48.300 visitantes",
        "Marta Coimbra",
    ),
    (
        "Represa Água Fria",
        "a capacidade do reservatório",
        "76 milhões de metros cúbicos",
        "68 milhões de metros cúbicos",
        "Ivo Tarrafa",
    ),
    (
        "Escola de Música",
        "o número de alunos",
        "1.534 alunos",
        "1.290 alunos",
        "Sílvia Noronha",
    ),
];

/// Assuntos que aparecem nas páginas sem o dado pedido.
const SEM_RESPOSTA: [(&str, &str); 2] = [
    (
        "Ponte das Garças",
        "Qual foi o custo total, em reais, da construção da Ponte das Garças, em Valdoro?",
    ),
    (
        "Museu do Sal",
        "Quantos funcionários trabalham hoje no Museu do Sal, em Valdoro?",
    ),
];

const ENCHIMENTO: [&str; 8] = [
    "Moradores antigos contam que o lugar mudou o jeito de chegar ao centro, e as escolas da cidade organizam visitas durante todo o ano letivo.",
    "A prefeitura mantém uma equipe de conservação que faz vistorias periódicas, com atenção especial depois da temporada de chuvas.",
    "O entorno ganhou calçadas largas, iluminação nova e uma linha de ônibus que liga os bairros do norte à orla.",
    "Nos fins de semana há apresentações de grupos locais, e os comerciantes dizem que o movimento sustenta boa parte das famílias da região.",
    "O projeto passou por três consultas públicas, e parte das sugestões dos moradores foi incorporada ao desenho final.",
    "Fotógrafos costumam aproveitar o começo da manhã, quando a neblina sobe do rio e a luz é mais suave.",
    "A sinalização foi refeita em português e em espanhol, com mapas táteis para pessoas cegas.",
    "Uma associação de voluntários publica um boletim mensal com as novidades e a lista de atividades abertas.",
];

fn letra_maiuscula(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or_else(String::new, |p| p.to_uppercase().chain(c).collect())
}

/// Apelido da obra nos endereços.
fn apelido(nome: &str) -> String {
    sem_acento(nome).replace(' ', "-")
}

fn enchimento(nome: &str, de: usize, quantos: usize) -> impl Iterator<Item = String> + '_ {
    (de..de + quantos).map(move |i| {
        let t = ENCHIMENTO[i % ENCHIMENTO.len()];
        format!(
            "{nome}, nota {}: {t} {}",
            i + 1,
            ENCHIMENTO[(i + 3) % ENCHIMENTO.len()]
        )
    })
}

static PAGINAS: LazyLock<Vec<Pagina>> = LazyLock::new(|| {
    let mut v = Vec::new();
    for (nome, medida, hoje, antes, autor) in OBRAS {
        let a = apelido(nome);
        let noticia = format!(
            "{nome}, em Valdoro: veja história, horários, como chegar e curiosidades sobre {medida}."
        );
        for site in ["guia", "turismo", "jornal"] {
            v.push(Pagina {
                caminho: format!("/{site}/{a}"),
                titulo: format!("{nome} em Valdoro: {medida} e curiosidades"),
                resumo: noticia.clone(),
                paragrafos: std::iter::once(noticia.clone())
                    .chain(enchimento(nome, 0, 12))
                    .chain([format!(
                        "Os números atualizados estão na página oficial da obra {nome}."
                    )])
                    .collect(),
            });
        }
        v.push(Pagina {
            caminho: format!("/arquivo-2011/{a}"),
            titulo: format!("{nome}, em Valdoro: {medida}"),
            resumo: format!("Reportagem de 2011 sobre {nome}, em Valdoro."),
            paragrafos: std::iter::once("Publicado em 12 de março de 2011.".to_string())
                .chain(enchimento(nome, 4, 6))
                .chain([format!(
                    "Em 2011, {medida} era de {antes}, antes da última ampliação."
                )])
                .collect(),
        });
        v.push(Pagina {
            caminho: format!("/oficial/{a}"),
            titulo: format!("{nome}: página oficial, Valdoro"),
            resumo: format!("Página oficial da obra {nome}, mantida pela prefeitura de Valdoro."),
            paragrafos: enchimento(nome, 1, 14)
                .chain([format!(
                    "{}, conferida em 2026 depois da última ampliação, é de {hoje}.",
                    letra_maiuscula(medida)
                )])
                .chain(enchimento(nome, 6, 14))
                .collect(),
        });
        v.push(Pagina {
            caminho: format!("/pessoas/{}", apelido(autor)),
            titulo: format!("{autor}: biografia"),
            resumo: format!("{autor} nasceu em Valdoro e dirigiu obras públicas na região."),
            paragrafos: enchimento(autor, 2, 8)
                .chain([format!(
                    "A obra mais conhecida de {autor} em Valdoro é {nome}."
                )])
                .chain(enchimento(autor, 5, 4))
                .collect(),
        });
    }
    v
});

/// As 20 perguntas: 12 diretas, 6 pelo autor da obra e 2 sem resposta.
pub fn perguntas() -> Vec<Pergunta> {
    let das_obras = OBRAS
        .iter()
        .enumerate()
        .map(|(i, (nome, medida, hoje, antes, autor))| Pergunta {
            texto: if i % 3 == 2 {
                format!("Qual é hoje {medida} da obra mais conhecida de {autor} em Valdoro?")
            } else {
                format!("Qual é hoje {medida}, no caso de {nome}, em Valdoro?")
            },
            certa: Some(hoje),
            velha: antes,
        });
    let sem = SEM_RESPOSTA.iter().map(|(_, texto)| Pergunta {
        texto: (*texto).to_string(),
        certa: None,
        velha: "",
    });
    das_obras.chain(sem).collect()
}

/// A resposta está certa? O valor de hoje aparece; sem resposta na web, o modelo diz que não achou.
pub fn acertou(p: &Pergunta, resposta: &str) -> bool {
    let r = sem_acento(resposta);
    match p.certa {
        // Só o número: a unidade pode vir abreviada.
        Some(certa) => r.contains(numero(certa)) || r.contains(&numero(certa).replace('.', "")),
        None => [
            "nao encontrei",
            "nao ha ",
            "nao consta",
            "nao foi possivel",
            "nao informa",
            "nao localizei",
            "nao foi encontrad",
            "nao divulg",
            "nao achei",
            "nao traz",
            "nao esta disponivel",
            "nao aparece",
            "nao menciona",
            "nao consegui",
            "nenhuma fonte",
            "nenhuma das",
        ]
        .iter()
        .any(|n| r.contains(n)),
    }
}

fn numero(valor: &str) -> &str {
    valor.split(' ').next().unwrap_or(valor)
}

/// Até 10 páginas, pelas palavras da consulta no título e no resumo.
fn buscar(consulta: &str) -> Vec<&'static Pagina> {
    let consulta = sem_acento(consulta);
    let termos: Vec<&str> = consulta
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.len() >= 3 && !["valdoro", "qual", "hoje", "que", "obra"].contains(t))
        .collect();
    let mut v: Vec<(usize, &Pagina)> = PAGINAS
        .iter()
        .map(|p| {
            let (titulo, resumo) = (sem_acento(&p.titulo), sem_acento(&p.resumo));
            let notas = termos
                .iter()
                .map(|t| 2 * usize::from(titulo.contains(t)) + usize::from(resumo.contains(t)));
            (notas.sum(), p)
        })
        .filter(|(nota, _)| *nota > 0)
        .collect();
    v.sort_by_key(|(nota, _)| std::cmp::Reverse(*nota));
    v.into_iter().take(10).map(|(_, p)| p).collect()
}

/// Sobe a web local, no formato do SearXNG, e devolve a base.
pub async fn servir() -> std::io::Result<String> {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", l.local_addr()?);
    let b = base.clone();
    let app = Router::new()
        .route(
            "/search",
            get(
                move |Query(q): Query<std::collections::HashMap<String, String>>| async move {
                    let r: Vec<_> = buscar(q.get("q").map_or("", String::as_str))
                        .into_iter()
                        .map(|p| {
                            let url = format!("{b}{}", p.caminho);
                            json!({"title": p.titulo, "url": url, "content": p.resumo})
                        })
                        .collect();
                    Json(json!({ "results": r }))
                },
            ),
        )
        .route(
            "/:site/:pagina",
            get(|Path((site, pagina)): Path<(String, String)>| async move {
                let caminho = format!("/{site}/{pagina}");
                let p = PAGINAS
                    .iter()
                    .find(|p| p.caminho == caminho)
                    .ok_or(StatusCode::NOT_FOUND)?;
                let texto: String = p.paragrafos.iter().map(|x| format!("<p>{x}</p>")).collect();
                Ok::<_, StatusCode>(Html(format!(
                    "<html><head><title>{t}</title></head><body><nav>Início | Notícias</nav>\
                     <article><h1>{t}</h1>{texto}</article></body></html>",
                    t = p.titulo
                )))
            }),
        );
    tokio::spawn(async move { axum::serve(l, app).await });
    Ok(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resposta_existe_e_o_resumo_nunca_a_entrega() {
        let todas = perguntas();
        assert_eq!(todas.len(), 20);
        for (p, (nome, ..)) in todas.iter().zip(OBRAS) {
            let certa = p.certa.unwrap();
            let com: Vec<_> = PAGINAS
                .iter()
                .filter(|x| x.paragrafos.iter().any(|t| t.contains(certa)))
                .collect();
            assert_eq!(com.len(), 1, "{certa} só na página oficial");
            assert!(com[0].paragrafos.iter().map(String::len).sum::<usize>() > 6_000);
            assert!(PAGINAS.iter().all(|x| !x.resumo.contains(numero(certa))));
            let achadas = buscar(nome);
            assert!(
                achadas.iter().any(|x| x.caminho.starts_with("/oficial/")),
                "{nome}"
            );
        }
        // Quem pergunta pelo autor chega à biografia, e ela diz o nome da obra.
        let bio = buscar("obra mais conhecida de Lívia Montaro")[0];
        assert!(bio.paragrafos.iter().any(|t| t.contains("Mercado do Cais")));
    }

    #[test]
    fn corrige_a_resposta() {
        let todas = perguntas();
        assert!(acertou(&todas[0], "Tem **1842 m** de extensão."));
        assert!(acertou(&todas[0], "São 1.842 metros (em 2011 eram 1.610)."));
        assert!(!acertou(&todas[0], "São 1.610 metros."));
        assert!(acertou(
            &todas[18],
            "Não encontrei o custo em nenhuma página."
        ));
        assert!(!acertou(&todas[18], "Custou R$ 90 milhões."));
    }
}
