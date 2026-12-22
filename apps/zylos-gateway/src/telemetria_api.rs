//! `GET /api/v1/modelos/telemetria` (F25.1k): a saúde de cada modelo vista pelo roteador
//! (latência média, quedas, se está de lado agora) e o acerto do cache de prompt por bot,
//! somado das execuções do tenant desde que o gateway subiu.

use std::collections::BTreeMap;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/modelos/telemetria", get(telemetria))
}

#[derive(Default)]
struct Soma {
    execucoes: u64,
    entrada: u64,
    cache_lido: u64,
    cache_escrito: u64,
}

/// Fração da entrada lida que veio do cache (`None` sem entrada).
pub fn taxa_de_acerto(entrada_total: u64, cache_lido: u64) -> Option<f64> {
    (entrada_total > 0).then(|| (cache_lido as f64 / entrada_total as f64).min(1.0))
}

async fn telemetria(State(st): State<ExecucoesState>, quem: Identidade) -> Json<Value> {
    let mut por_bot: BTreeMap<String, Soma> = BTreeMap::new();
    for e in st.execucoes.iter() {
        let Ok(x) = e.value().execucao.lock() else {
            continue;
        };
        if x.tenant != quem.tenant {
            continue;
        }
        let s = por_bot.entry(x.bot.clone()).or_default();
        s.execucoes += 1;
        // Execuções gravadas antes do campo novo: a entrada simples.
        s.entrada += x.gasto.tokens_entrada_total.max(x.gasto.tokens_entrada);
        s.cache_lido += x.gasto.tokens_cache_lido;
        s.cache_escrito += x.gasto.tokens_cache_escrito;
    }
    let cache: Vec<Value> = por_bot
        .into_iter()
        .map(|(bot, s)| {
            json!({
                "bot": bot,
                "execucoes": s.execucoes,
                "tokens_entrada_total": s.entrada,
                "tokens_cache_lido": s.cache_lido,
                "tokens_cache_escrito": s.cache_escrito,
                "taxa_acerto": taxa_de_acerto(s.entrada, s.cache_lido),
            })
        })
        .collect();
    let modelos: Vec<Value> = zylos_agente::roteador::saude_dos_modelos()
        .into_iter()
        .map(|(modelo, latencia_ms, quedas, respostas, fora)| {
            json!({
                "modelo": modelo,
                "latencia_ms": latencia_ms,
                "quedas": quedas,
                "respostas": respostas,
                "fora_do_ar": fora,
            })
        })
        .collect();
    Json(json!({ "modelos": modelos, "cache": cache }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taxa_considera_os_dois_jeitos_de_contar() {
        assert_eq!(taxa_de_acerto(0, 0), None);
        assert_eq!(taxa_de_acerto(100, 25), Some(0.25));
        assert_eq!(taxa_de_acerto(120, 100), Some(100.0 / 120.0));
    }
}
