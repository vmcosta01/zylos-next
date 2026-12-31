//! F49.21: a voz de cada bot.
//!
//! A escolhida pela pessoa fica em `voz.json`, na pasta do bot. Sem o arquivo, ou com ele
//! estragado, vale a Faber ([`PADRAO`]).

use std::path::Path;

use axum::{
    extract::{rejection::JsonRejection, Path as Caminho, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use zylos_contrato::voz::{timbre, Timbre, PADRAO};
use zylos_pensar::bots::nome_valido;
use zylos_pensar::escrita_segura::gravar_atomico;

use crate::bots_api::BotsState;
use crate::execucoes_api::problema_simples;
use crate::identidade::Identidade;

const ARQUIVO: &str = "voz.json";

/// `{"voz": id}`: o mesmo formato no arquivo e na API.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Escolha {
    voz: String,
}

/// A voz de um bot. Quem não escolheu fala com a padrão.
pub fn do_bot(pasta_bots: &Path, nome: &str) -> Timbre {
    let ler = || {
        let bytes = std::fs::read(pasta_bots.join(nome).join(ARQUIVO)).ok()?;
        timbre(&serde_json::from_slice::<Escolha>(&bytes).ok()?.voz)
    };
    nome_valido(nome).then(ler).flatten().unwrap_or(PADRAO)
}

/// `PUT /api/v1/bots/:nome/voz` — troca a voz do bot.
pub async fn put_voz(
    State(st): State<BotsState>,
    quem: Identidade,
    Caminho(nome): Caminho<String>,
    corpo: Result<Json<Escolha>, JsonRejection>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return problema_simples(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "seu papel não pode trocar a voz de um bot".into(),
        );
    }
    let pedida = corpo
        .map_err(|e| e.body_text())
        .and_then(|Json(p)| timbre(&p.voz).ok_or_else(|| "voz desconhecida".to_string()));
    let voz = match pedida {
        Ok(t) => t.id,
        Err(m) => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "pedido-invalido",
                "Pedido inválido",
                m,
            )
        }
    };
    let pasta = st.cfg.pasta_bots.join(&nome);
    if !nome_valido(&nome) || !pasta.is_dir() {
        return problema_simples(
            StatusCode::NOT_FOUND,
            "bot-inexistente",
            "Bot inexistente",
            "não há bot com esse nome".into(),
        );
    }
    let corpo = json!({ "voz": voz });
    let bytes = corpo.to_string();
    let gravou = tokio::task::spawn_blocking(move || {
        gravar_atomico(&pasta.join(ARQUIVO), bytes.as_bytes(), 3).map_err(|e| e.to_string())
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));
    if let Err(e) = gravou {
        tracing::warn!("a voz do bot não foi gravada: {e}");
        return problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "erro-interno",
            "Erro interno",
            "falha ao gravar a voz do bot".into(),
        );
    }
    Json(corpo).into_response()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sem_escolha_ou_com_arquivo_estragado_vale_a_padrao() {
        let d = tempfile::tempdir().unwrap();
        let bot = d.path().join("ana");
        std::fs::create_dir(&bot).unwrap();
        assert_eq!(do_bot(d.path(), "ana"), PADRAO);
        for (conteudo, espera) in [
            (r#"{"voz":"grace"}"#, "grace"),
            ("{", "faber"),
            (r#"{"voz":"ninguem"}"#, "faber"),
        ] {
            std::fs::write(bot.join(ARQUIVO), conteudo).unwrap();
            assert_eq!(do_bot(d.path(), "ana").id, espera, "{conteudo}");
        }
        std::fs::write(bot.join(ARQUIVO), r#"{"voz":"grace"}"#).unwrap();
        assert_eq!(do_bot(&d.path().join("ana"), "../ana"), PADRAO);
    }
}
