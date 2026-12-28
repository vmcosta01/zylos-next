//! F49.20: o robô de cada bot (forma e cor).
//!
//! O escolhido pela pessoa fica em `robo.json`, na pasta do bot. Sem o arquivo, ou com ele
//! estragado, vale o automático, que [`distribuir`] não repete entre os bots.

use std::path::Path;

use axum::{
    extract::{rejection::JsonRejection, Path as Caminho, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_contrato::robo::{distribuir, Robo};
use zylos_pensar::bots::{listar, nome_valido, InfoBot};
use zylos_pensar::escrita_segura::{gravar_atomico, ErroEscrita};

use crate::bots_api::BotsState;
use crate::execucoes_api::problema_simples;
use crate::identidade::Identidade;

const ARQUIVO: &str = "robo.json";

/// `{"forma": id, "cor": id}`: o mesmo formato no arquivo e na API.
pub fn json(r: Robo) -> Value {
    json!({ "forma": r.forma().id, "cor": r.cor().id })
}

fn escolhido(pasta_bots: &Path, nome: &str) -> Option<Robo> {
    let bytes = std::fs::read(pasta_bots.join(nome).join(ARQUIVO)).ok()?;
    let v: Value = serde_json::from_slice(&bytes).ok()?;
    Robo::novo(v["forma"].as_str()?, v["cor"].as_str()?)
}

/// O robô de cada bot da lista, na mesma ordem.
pub fn dos_bots(pasta_bots: &Path, bots: &[InfoBot]) -> Vec<Robo> {
    distribuir(
        bots.iter()
            .map(|b| (b.nome.as_str(), escolhido(pasta_bots, &b.nome))),
    )
}

/// O robô de um bot, igual ao que a lista mostra.
pub fn do_bot(pasta_bots: &Path, nome: &str) -> Robo {
    let bots = listar(pasta_bots);
    bots.iter()
        .zip(dos_bots(pasta_bots, &bots))
        .find_map(|(b, robo)| (b.nome == nome).then_some(robo))
        .unwrap_or_else(|| Robo::automatico(nome))
}

#[derive(Debug)]
enum Falha {
    BotInexistente,
    Disco(ErroEscrita),
}

/// Grava o robô escolhido (`None` volta ao automático) e devolve o que passa a valer.
fn gravar(pasta_bots: &Path, nome: &str, robo: Option<Robo>) -> Result<Robo, Falha> {
    let pasta = pasta_bots.join(nome);
    if !nome_valido(nome) || !pasta.is_dir() {
        return Err(Falha::BotInexistente);
    }
    let arquivo = pasta.join(ARQUIVO);
    match robo {
        Some(r) => {
            gravar_atomico(&arquivo, json(r).to_string().as_bytes(), 3).map_err(Falha::Disco)?;
        }
        None => match std::fs::remove_file(&arquivo) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(Falha::Disco(e.into()));
            }
            _ => {}
        },
    }
    Ok(do_bot(pasta_bots, nome))
}

/// Os dois campos juntos escolhem o robô; nenhum dos dois volta ao automático.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedidoRobo {
    forma: Option<String>,
    cor: Option<String>,
}

impl PedidoRobo {
    fn robo(self) -> Result<Option<Robo>, &'static str> {
        match (self.forma, self.cor) {
            (None, None) => Ok(None),
            (Some(f), Some(c)) => Robo::novo(&f, &c)
                .map(Some)
                .ok_or("forma ou cor desconhecida"),
            _ => Err("mande a forma e a cor juntas, ou nenhuma das duas"),
        }
    }
}

/// `PUT /api/v1/bots/:nome/robo` — troca o robô do bot.
pub async fn put_robo(
    State(st): State<BotsState>,
    quem: Identidade,
    Caminho(nome): Caminho<String>,
    corpo: Result<Json<PedidoRobo>, JsonRejection>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return problema_simples(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "seu papel não pode trocar o robô de um bot".into(),
        );
    }
    let pedido = corpo
        .map_err(|e| e.body_text())
        .and_then(|Json(p)| p.robo().map_err(str::to_string));
    let robo = match pedido {
        Ok(r) => r,
        Err(m) => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "pedido-invalido",
                "Pedido inválido",
                m,
            )
        }
    };
    let pasta = st.cfg.pasta_bots.clone();
    match tokio::task::spawn_blocking(move || gravar(&pasta, &nome, robo)).await {
        Ok(Ok(r)) => Json(json!({ "robo": json(r) })).into_response(),
        Ok(Err(Falha::BotInexistente)) => problema_simples(
            StatusCode::NOT_FOUND,
            "bot-inexistente",
            "Bot inexistente",
            "não há bot com esse nome".into(),
        ),
        falhou => {
            match falhou {
                Ok(Err(Falha::Disco(e))) => tracing::warn!("robô do bot não foi gravado: {e}"),
                _ => tracing::warn!("a gravação do robô do bot foi interrompida"),
            }
            problema_simples(
                StatusCode::INTERNAL_SERVER_ERROR,
                "erro-interno",
                "Erro interno",
                "falha ao gravar o robô do bot".into(),
            )
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pasta(bots: &[&str]) -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        for b in bots {
            std::fs::create_dir(d.path().join(b)).unwrap();
        }
        d
    }

    #[test]
    fn grava_o_escolhido_e_volta_ao_automatico() {
        let d = pasta(&["a", "b"]);
        let automatico = do_bot(d.path(), "a");
        let novo = Robo::novo("gota", "azul").unwrap();
        assert_ne!(automatico, novo);
        assert_eq!(gravar(d.path(), "a", Some(novo)).unwrap(), novo);
        assert_eq!(do_bot(d.path(), "a"), novo);
        for _ in 0..2 {
            assert_eq!(gravar(d.path(), "a", None).unwrap(), automatico);
        }
    }

    #[test]
    fn arquivo_estragado_vale_o_automatico() {
        let d = pasta(&["a"]);
        for ruim in ["{", "[]", r#"{"forma":"dragao","cor":"azul"}"#] {
            std::fs::write(d.path().join("a").join(ARQUIVO), ruim).unwrap();
            assert_eq!(do_bot(d.path(), "a"), Robo::automatico("a"), "{ruim}");
        }
    }

    #[test]
    fn um_bot_sozinho_tem_o_mesmo_robo_da_lista() {
        let nomes: Vec<String> = (0..60).map(|i| format!("bot{i}")).collect();
        let d = pasta(&nomes.iter().map(String::as_str).collect::<Vec<_>>());
        let bots = listar(d.path());
        for (b, r) in bots.iter().zip(dos_bots(d.path(), &bots)) {
            assert_eq!(do_bot(d.path(), &b.nome), r);
        }
    }

    #[test]
    fn recusa_bot_que_nao_existe_e_pedido_pela_metade() {
        let d = pasta(&["a"]);
        for nome in ["fantasma", "../a", ""] {
            let r = gravar(d.path(), nome, None);
            assert!(matches!(r, Err(Falha::BotInexistente)), "{nome}");
        }
        let pedido = |v: Value| serde_json::from_value::<PedidoRobo>(v).unwrap().robo();
        assert!(pedido(json!({ "forma": "gota" })).is_err());
        assert!(pedido(json!({ "forma": "gota", "cor": "dourado" })).is_err());
        assert_eq!(pedido(json!({ "forma": null, "cor": null })), Ok(None));
    }
}
