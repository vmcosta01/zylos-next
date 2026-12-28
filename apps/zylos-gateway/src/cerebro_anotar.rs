//! "Anota isso" de qualquer lugar (F89.12).
//!
//! - `POST /api/v1/cerebro/anotar` `{chave, texto, quando?, canal?}`: grava na caixa de entrada e
//!   põe na página que o recado cita. A mesma `chave` não anota duas vezes: o celular sem conexão
//!   manda de novo até dar certo.
//! - `GET /api/v1/cerebro/caixa`: o que espera a pessoa escolher o lugar.
//! - `POST /api/v1/cerebro/caixa/:chave` `{pagina}`, `{cliente}`, `{nova: true}` ou
//!   `{descartar: true}`.
//!
//! No chat e nos canais, a mensagem que pede para anotar ([`pedido`]) não vai ao modelo.

#![allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Local};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_cerebro::cofre::{dobrar, Anotado, Duvida, Escolha, Lugar, NaCaixa, Pagina, Recado};
use zylos_pensar::conversa::{Mensagem, Parte};

use crate::caderno_api::{no_cerebro, sem_permissao, Cadernos};
use crate::execucoes_api::{problema_simples, Areas, ExecucoesState};
use crate::identidade::Identidade;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/cerebro/anotar", post(post_anotar))
        .route("/cerebro/caixa", get(get_caixa))
        .route("/cerebro/caixa/:chave", post(post_decidir))
}

/// Uma mensagem que pede para anotar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pedido {
    /// `None`: "anota isso" se refere à mensagem anterior.
    pub texto: Option<String>,
    /// "anota isso na página X": o lugar, que não faz parte do recado.
    pub onde: Option<String>,
}

/// Lugares que são trabalho do bot, e não o caderno: "anota isso no arquivo X".
const DO_BOT: [&str; 14] = [
    "agenda",
    "arquivo",
    "calendario",
    "codigo",
    "commit",
    "documento",
    "drive",
    "issue",
    "pasta",
    "planilha",
    "projeto",
    "readme",
    "repositorio",
    "tarefa",
];

/// Reconhece "anota isso", "anota aí que...", "anote no caderno: ...". Pede a palavra que aponta
/// ("isso", "aí", "que", "no caderno" ou os dois-pontos): "anota os erros do relatório" é tarefa
/// para o bot.
pub fn pedido(mensagem: &str) -> Option<Pedido> {
    let mut resto = mensagem.trim();
    let tirar = |resto: &mut &str, frases: &[&str]| -> Option<usize> {
        let i = frases.iter().position(|f| depois_de(resto, f).is_some())?;
        *resto = depois_de(resto, frases[i])?;
        Some(i)
    };
    while tirar(&mut resto, &["zylos", "ei", "oi", "por favor"]).is_some() {
        resto = resto.trim_start_matches([',', '!', ' ']);
    }
    let verbo = tirar(
        &mut resto,
        &["anota", "anote", "toma nota", "tome nota", "anotar"],
    )?;
    let (mut aponta, mut isso) = (false, false);
    loop {
        // "anotar isso dá trabalho" é conversa.
        if verbo == 4 {
            break;
        }
        let achada = tirar(
            &mut resto,
            &[
                "isso",
                "isto",
                "ai",
                "que",
                "no caderno",
                "no meu caderno",
                "pra mim",
                "para mim",
                "por favor",
            ],
        );
        let Some(i) = achada else { break };
        isso |= i < 2;
        aponta |= i < 6;
        if i == 3 {
            break;
        }
        resto = resto.trim_start_matches([',', ' ']);
    }
    let dois_pontos = resto.trim_start().starts_with(':');
    if !(aponta || dois_pontos) {
        return None;
    }
    let resto = resto
        .trim_start_matches([':', ',', '-', '.', '!', ' ', '\n'])
        .trim();
    if resto.is_empty() {
        return Some(Pedido::default());
    }
    let mut primeiras = resto.split_whitespace().map(dobrar);
    let preposicao = primeiras.next().is_some_and(|p| {
        matches!(
            p.as_str(),
            "em" | "no" | "na" | "nos" | "nas" | "num" | "numa" | "pro" | "pra" | "para"
        )
    });
    if preposicao && !dois_pontos {
        let alvo = primeiras.next().unwrap_or_default();
        let alvo = alvo.trim_end_matches([':', ',', '.']);
        if DO_BOT.contains(&alvo) || alvo.contains(['/', '.', '#']) {
            return None;
        }
        if isso {
            // "anota isso na página X: texto" traz o recado junto.
            return Some(match resto.split_once(':') {
                Some((onde, texto)) if !texto.trim().is_empty() => Pedido {
                    texto: Some(texto.trim().into()),
                    onde: Some(onde.trim().into()),
                },
                _ => Pedido {
                    texto: None,
                    onde: Some(resto.into()),
                },
            });
        }
    }
    Some(Pedido {
        texto: Some(resto.into()),
        onde: None,
    })
}

/// O que vem depois de `frase`, sem olhar acento nem maiúscula, se `texto` começa com ela inteira.
fn depois_de<'a>(texto: &'a str, frase: &str) -> Option<&'a str> {
    let mut resto = texto.trim_start();
    for palavra in frase.split(' ') {
        resto = resto.trim_start();
        let fim = resto
            .find(|c: char| !c.is_alphanumeric())
            .unwrap_or(resto.len());
        if dobrar(&resto[..fim]) != palavra {
            return None;
        }
        resto = &resto[fim..];
    }
    Some(resto)
}

/// O texto da última mensagem da conversa que tem texto.
pub(crate) fn ultima(historico: &[Mensagem]) -> Option<String> {
    historico.iter().rev().find_map(|m| {
        let (Mensagem::Usuario { partes } | Mensagem::Assistente { partes, .. }) = m else {
            return None;
        };
        let textos: Vec<&str> = partes
            .iter()
            .filter_map(|p| match p {
                Parte::Texto { texto } => Some(texto.trim()),
                _ => None,
            })
            .filter(|t| !t.is_empty())
            .collect();
        (!textos.is_empty()).then(|| textos.join("\n"))
    })
}

/// Anota e devolve a frase para a pessoa. `anterior` é a mensagem a que "isso" se refere.
pub(crate) async fn responder(
    cadernos: &Arc<Cadernos>,
    tenant: &str,
    chave: String,
    canal: &str,
    pedido: Pedido,
    anterior: Option<String>,
) -> String {
    let Some(texto) = pedido.texto.or(anterior) else {
        return "Anotar o quê? Escreva junto, por exemplo: \"anota aí: ligar para o cliente\"."
            .into();
    };
    let recado = Recado {
        chave,
        texto,
        onde: pedido.onde,
        quando: Local::now(),
        canal: canal.into(),
    };
    let (cadernos, tenant) = (cadernos.clone(), tenant.to_string());
    let feito =
        tokio::task::spawn_blocking(move || cadernos.do_tenant(&tenant)?.anotar(&recado)).await;
    match feito {
        Ok(Ok(anotado)) => frase(&anotado),
        Ok(Err(zylos_cerebro::Erro::Invalido(motivo))) => format!("Não anotei: {motivo}."),
        outro => {
            tracing::error!(erro = ?outro, "anotar");
            "Não consegui confirmar a anotação. Confira a caixa de entrada no Caderno.".into()
        }
    }
}

fn nome_do_lugar(l: &Lugar) -> String {
    match &l.cliente {
        Some(cliente) => format!("{cliente} › {}", l.titulo),
        None => l.titulo.clone(),
    }
}

fn frase(anotado: &Anotado) -> String {
    match anotado {
        Anotado::Guardado { lugar } => format!("Anotado em {}.", nome_do_lugar(lugar)),
        Anotado::Repetido { .. } => "Isso já estava anotado.".into(),
        Anotado::NaCaixa { duvida, opcoes } => {
            let motivo = match duvida {
                Duvida::SemLugar => "não achei nele o nome de um cliente nem de uma página",
                Duvida::Varios => "ele cita mais de um lugar",
                Duvida::NomeParecido => "o nome é parecido com um que já existe, mas não igual",
            };
            let nomes: Vec<String> = opcoes.iter().map(nome_do_lugar).collect();
            let pode = if nomes.is_empty() {
                String::new()
            } else {
                format!(" Pode ser: {}.", nomes.join("; "))
            };
            format!(
                "Anotado na caixa de entrada do Caderno. Falta você escolher a página: {motivo}.{pode}"
            )
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Anotacao {
    chave: String,
    texto: String,
    quando: Option<DateTime<Local>>,
    canal: Option<String>,
}

async fn post_anotar(
    State(st): State<Areas>,
    quem: Identidade,
    Json(a): Json<Anotacao>,
) -> Result<Json<Value>, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    let agora = Local::now();
    let recado = Recado {
        chave: a.chave,
        texto: a.texto,
        onde: None,
        // Relógio adiantado no aparelho não põe o recado no futuro.
        quando: a.quando.unwrap_or(agora).min(agora),
        canal: a
            .canal
            .map_or_else(|| "tela".into(), |c| c.chars().take(20).collect()),
    };
    let anotado = no_cerebro(&st.cadernos, &quem, move |c| c.anotar(&recado)).await?;
    let mut resposta = json!(anotado);
    resposta["frase"] = json!(frase(&anotado));
    Ok(Json(resposta))
}

async fn get_caixa(
    State(st): State<Areas>,
    quem: Identidade,
) -> Result<Json<Vec<NaCaixa>>, Response> {
    no_cerebro(&st.cadernos, &quem, |c| c.caixa())
        .await
        .map(Json)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Decisao {
    pagina: Option<String>,
    cliente: Option<String>,
    #[serde(default)]
    nova: bool,
    #[serde(default)]
    descartar: bool,
}

async fn post_decidir(
    State(st): State<Areas>,
    quem: Identidade,
    Path(chave): Path<String>,
    Json(d): Json<Decisao>,
) -> Result<Json<Option<Pagina>>, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    let escolha = match (d.pagina, d.cliente, d.nova, d.descartar) {
        (Some(id), None, false, false) => Escolha::Pagina(id),
        (None, Some(cliente), false, false) => Escolha::Cliente(cliente),
        (None, None, true, false) => Escolha::Nova,
        (None, None, false, true) => Escolha::Descartar,
        _ => {
            return Err(problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "escolha-invalida",
                "Escolha inválida",
                "mande só um: pagina, cliente, nova ou descartar".to_string(),
            ))
        }
    };
    no_cerebro(&st.cadernos, &quem, move |c| {
        c.decidir_recado(&chave, &escolha)
    })
    .await
    .map(Json)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn p(texto: Option<&str>, onde: Option<&str>) -> Option<Pedido> {
        Some(Pedido {
            texto: texto.map(Into::into),
            onde: onde.map(Into::into),
        })
    }

    #[test]
    fn reconhece_o_pedido_de_anotar() {
        for (dito, certo) in [
            ("Anota isso", p(None, None)),
            ("anota isso aí, por favor!", p(None, None)),
            ("Zylos, anota aí: comprar pão", p(Some("comprar pão"), None)),
            ("anote que a Alfa ligou", p(Some("a Alfa ligou"), None)),
            ("anota pra mim que é dia 10", p(Some("é dia 10"), None)),
            (
                "Anota no caderno: café\nleite",
                p(Some("café\nleite"), None),
            ),
            ("anotar: pagar a luz", p(Some("pagar a luz"), None)),
            ("toma nota: Alfa às 15:30", p(Some("Alfa às 15:30"), None)),
            (
                "anota isso na página Semana",
                p(None, Some("na página Semana")),
            ),
            (
                "anota isso na Alfa: ligar amanhã",
                p(Some("ligar amanhã"), Some("na Alfa")),
            ),
            (
                "anota aí na segunda tem reunião",
                p(Some("na segunda tem reunião"), None),
            ),
        ] {
            assert_eq!(pedido(dito), certo, "{dito}");
        }
    }

    #[test]
    fn tarefa_e_conversa_continuam_indo_ao_bot() {
        for dito in [
            "anota os erros do relatório em erros.md",
            "anota isso no arquivo de pendências",
            "anota isso na pasta do cliente",
            "anota isso na agenda de amanhã",
            "anota isso em docs/notas.md",
            "anotar isso dá muito trabalho?",
            "o que você anotou ontem?",
            "anotação de aula sobre Rust",
            "resume isso e anota aí",
            "anotado",
            "",
        ] {
            assert_eq!(pedido(dito), None, "{dito}");
        }
    }

    #[test]
    fn isso_e_a_ultima_mensagem_com_texto() {
        let h = [
            Mensagem::usuario("antes"),
            Mensagem::Assistente {
                partes: vec![Parte::texto("O prazo é dia 10.")],
                chamadas: vec![],
            },
            Mensagem::usuario("  "),
        ];
        assert_eq!(ultima(&h).as_deref(), Some("O prazo é dia 10."));
        assert_eq!(ultima(&[]), None);
    }
}
