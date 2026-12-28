//! As telas ao vivo do chat chamam ferramentas por aqui (F85.8).
//!
//! `POST /api/v1/bots/:nome/tela` com `{"ferramenta": "...", "argumentos": {...}, "muda": false}`
//! responde `{"dados": ...}`. Vale o que o bot já pode: a lista `[ferramentas]`, a pasta, o
//! egress e a `[aprovacao]` dele, pelo mesmo caminho das outras chamadas
//! ([`crate::catalogo_operacoes::chamar`]), com evidência no livro. A tela roda consultas
//! sozinha, então `muda: false` só aceita ferramenta que lê.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
    Extension, Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_pensar::conversa::Parte;

use crate::catalogo_operacoes::{chamar, problema, tem_escopo, Ambiente, Fim, PelaCaixa, Regras};
use crate::execucoes_api::{alcance_do_bot, ExecucoesState};
use crate::identidade::Identidade;
use crate::tokens_pessoais::ViaTokenPessoal;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/bots/:nome/tela", post(post_tela))
}

#[derive(Deserialize)]
struct Pedido {
    ferramenta: String,
    #[serde(default)]
    argumentos: Option<Value>,
    /// Veio de um botão que altera algo (`Mutation`).
    #[serde(default)]
    muda: bool,
}

async fn post_tela(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    via: Option<Extension<ViaTokenPessoal>>,
    Path(bot): Path<String>,
    Json(p): Json<Pedido>,
) -> Response {
    if !tem_escopo(via.as_ref().map(|Extension(v)| v.escopos.as_slice())) {
        return problema(StatusCode::FORBIDDEN, "o token não pode usar ferramentas");
    }
    let alcance = match alcance_do_bot(&st, &quem.tenant, &bot).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    let nome = p.ferramenta.as_str();
    let perfil = alcance
        .ferramentas
        .perfil(nome)
        .filter(|_| !zylos_ferramentas::pedido_humano(nome) && !zylos_ferramentas::interna(nome));
    let Some(perfil) = perfil.cloned() else {
        return problema(
            StatusCode::NOT_FOUND,
            format!("o bot {bot} não tem a ferramenta {nome} para usar numa tela"),
        );
    };
    if !p.muda && !perfil.efeito.so_le() {
        return problema(
            StatusCode::FORBIDDEN,
            format!("{nome} altera algo: numa tela, só por um botão com Mutation"),
        );
    }
    let execucao_id = format!("tela-{}", uuid::Uuid::new_v4());
    let espaco = st.espacos_do_tenant(&quem.tenant).join(&execucao_id);
    let amb = Ambiente {
        pasta: alcance.pasta.unwrap_or(espaco),
        execucao_id,
        bot: &bot,
        dono_memoria: bot.clone(),
        cancelar: Default::default(),
        regras: Some(Regras {
            ferramentas: &alcance.ferramentas,
            aprovacao: &alcance.agente.aprovacao,
            egress: &alcance.agente.egress,
        }),
    };
    let aprovador = PelaCaixa {
        st: &st,
        quem: &quem,
        bot: &bot,
        origem: format!("tela do bot {bot}"),
    };
    let argumentos = p.argumentos.unwrap_or_else(|| json!({}));
    let fim = chamar(
        &st,
        &quem,
        &[perfil],
        nome,
        argumentos,
        None,
        amb,
        &aprovador,
    )
    .await;
    match fim {
        Fim::Feita {
            partes,
            dados,
            erro: false,
            ..
        } => Json(json!({ "dados": para_a_tela(&partes, dados) })).into_response(),
        Fim::Feita { partes, .. } => problema(StatusCode::UNPROCESSABLE_ENTITY, texto(&partes)),
        Fim::Recusada(m) => problema(StatusCode::FORBIDDEN, m),
        Fim::VersaoMudou { .. } | Fim::Desconhecida => problema(
            StatusCode::CONFLICT,
            format!("{nome} mudou agora; tente de novo"),
        ),
    }
}

fn texto(partes: &[Parte]) -> String {
    let textos = partes.iter().filter_map(|p| match p {
        Parte::Texto { texto } => Some(texto.as_str()),
        _ => None,
    });
    textos.collect()
}

/// O formato que o agente viu quando usou a ferramenta: o JSON do texto. Sem JSON no texto, vão
/// o texto e o estruturado, cada um com o seu nome.
fn para_a_tela(partes: &[Parte], dados: Option<Value>) -> Value {
    let texto = texto(partes);
    match serde_json::from_str::<Value>(&texto) {
        Ok(v @ (Value::Object(_) | Value::Array(_))) => v,
        _ => json!({ "texto": texto, "dados": dados }),
    }
}
