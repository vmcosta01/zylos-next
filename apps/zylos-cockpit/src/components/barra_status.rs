//! Barra de status do chat (F37.22): modelo, raciocínio, modo rápido, interruptores
//! desligados, estilo, contexto usado e cache da última mensagem e custo da conversa.
//!
//! O que vem da execução (contexto, cache, custo) é lido no fim de cada mensagem em
//! `GET /api/v1/execucoes/:id` e `GET /api/v1/execucoes/:id/contexto`. O custo soma as
//! mensagens desta conversa com o bot (zera ao trocar de bot).

use std::collections::HashSet;

use leptos::prelude::*;
use serde_json::Value;

use super::seletor_modelo::Escolha;

/// O que a barra sabe da conversa.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Status {
    /// Execuções já somadas (para não contar duas vezes).
    pub contadas: HashSet<String>,
    /// Execuções já pedidas ao gateway.
    pub pedidas: HashSet<String>,
    pub custo_usd: Option<f64>,
    pub contexto_pct: Option<f64>,
    pub cache_pct: Option<f64>,
    pub rapidas: u64,
}

impl Status {
    /// Junta o que veio de uma execução terminada (`execucao` e o relatório de `contexto`).
    pub fn somar(&mut self, id: &str, execucao: &Value, contexto: &Value) {
        if !self.contadas.insert(id.to_string()) {
            return;
        }
        let g = &execucao["gasto"];
        if let Some(c) = g["custo_usd"].as_f64() {
            self.custo_usd = Some(self.custo_usd.unwrap_or(0.0) + c);
        }
        let entrada = g["tokens_entrada"].as_u64().unwrap_or(0);
        let lido = g["tokens_cache_lido"].as_u64().unwrap_or(0);
        self.cache_pct =
            (entrada + lido > 0).then(|| lido as f64 * 100.0 / (entrada + lido) as f64);
        self.rapidas += g["chamadas_rapidas"].as_u64().unwrap_or(0);
        self.contexto_pct = contexto["percentual"].as_f64();
    }
}

/// Os pedaços da barra, em ordem.
pub fn pedacos(
    modelo: Option<&str>,
    raciocinio: Option<&str>,
    rapido: Option<bool>,
    interruptores: &serde_json::Map<String, Value>,
    estilo: Option<&str>,
    s: &Status,
) -> Vec<String> {
    let mut v = Vec::new();
    v.push(modelo.unwrap_or("modelo do bot").to_string());
    if let Some(r) = raciocinio {
        v.push(format!(
            "raciocínio {}",
            super::seletor_modelo::rotulo_nivel(&crate::contrato::atual().niveis, r)
        ));
    }
    if rapido == Some(true) {
        v.push("rápido (custa mais)".into());
    }
    for (k, rotulo) in [("web", "sem web"), ("conectores", "sem conectores")] {
        if interruptores.get(k) == Some(&Value::Bool(false)) {
            v.push(rotulo.into());
        }
    }
    if interruptores.get("pesquisa_profunda") == Some(&Value::Bool(true)) {
        v.push("pesquisa profunda".into());
    }
    if let Some(e) = estilo {
        v.push(format!("estilo {e}"));
    }
    if let Some(p) = s.contexto_pct {
        v.push(format!("contexto {p:.0}%"));
    }
    if let Some(p) = s.cache_pct {
        v.push(format!("cache {p:.0}%"));
    }
    if let Some(c) = s.custo_usd {
        v.push(format!("US$ {c:.4} nesta conversa"));
    }
    v
}

/// A barra, embaixo do seletor. `ultima` é a última execução da conversa e `rodando` diz se
/// ainda está em andamento (a barra só lê o gasto no fim).
#[component]
pub fn BarraStatus(
    escolha: Escolha,
    ultima: RwSignal<Option<String>>,
    rodando: Signal<bool>,
) -> impl IntoView {
    let status = RwSignal::new(Status::default());
    Effect::new(move |_| {
        escolha.bot.track();
        status.set(Status::default());
    });
    Effect::new(move |_| {
        let (Some(id), false) = (ultima.get(), rodando.get()) else {
            return;
        };
        if status.with_untracked(|s| s.pedidas.contains(&id)) {
            return;
        }
        // Pedida uma vez só, mesmo se a rede falhar (não fica pedindo de novo).
        status.update(|s| {
            s.pedidas.insert(id.clone());
        });
        let bot = escolha.bot.get_untracked();
        wasm_bindgen_futures::spawn_local(async move {
            let caminho = format!("/api/v1/execucoes/{}", crate::auth::url_encode(&id));
            let Ok(e) = crate::gateway_http::get_json::<Value>(&caminho).await else {
                return;
            };
            let c = crate::gateway_http::get_json::<Value>(&format!("{caminho}/contexto"))
                .await
                .unwrap_or_default();
            // A pessoa pode ter trocado de bot enquanto esperava: não mistura as conversas.
            if escolha.bot.try_get_untracked().flatten() != bot {
                return;
            }
            status.try_update(|s| s.somar(&id, &e, &c));
        });
    });
    move || {
        let s = status.get();
        let i = escolha.interruptores.get();
        let partes = pedacos(
            escolha.nome_atual_reativo().as_deref(),
            escolha.raciocinio.get().as_deref(),
            escolha.rapido.get(),
            &i,
            escolha.estilo.get().as_deref(),
            &s,
        );
        view! {
            <div class="chat-barra-status" role="status" aria-label=crate::t!("Estado da conversa", "Conversation status")>
                {partes.into_iter().map(|p| view! { <span>{p}</span> }).collect_view()}
            </div>
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn soma_e_monta_os_pedacos() {
        let mut s = Status::default();
        let e = json!({"gasto": {"custo_usd": 0.01, "tokens_entrada": 100, "tokens_cache_lido": 300, "chamadas_rapidas": 1}});
        s.somar("a", &e, &json!({"percentual": 12.4}));
        s.somar("a", &e, &json!({}));
        s.somar("b", &e, &json!({"percentual": 30.0}));
        assert!((s.custo_usd.unwrap() - 0.02).abs() < 1e-12);
        assert_eq!(s.cache_pct, Some(75.0));
        assert_eq!(s.contexto_pct, Some(30.0));
        let mut i = serde_json::Map::new();
        i.insert("web".into(), json!(false));
        let p = pedacos(
            Some("anthropic/x"),
            Some("alto"),
            Some(true),
            &i,
            Some("conciso"),
            &s,
        );
        assert_eq!(
            p,
            [
                "anthropic/x",
                "raciocínio alto",
                "rápido (custa mais)",
                "sem web",
                "estilo conciso",
                "contexto 30%",
                "cache 75%",
                "US$ 0.0200 nesta conversa"
            ]
        );
    }
}
