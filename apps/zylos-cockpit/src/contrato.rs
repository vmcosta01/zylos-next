//! O contrato com o gateway (`GET /api/v1/contrato`, desembaraço C3): modos de permissão,
//! níveis de raciocínio, divisões das personalidades, ordem dos estados de conversa e os
//! limites de envio. Antes o cockpit copiava essas listas à mão e elas se desencontravam.
//!
//! Carregado uma vez (`carregar`, chamado também na primeira leitura: o módulo `extras` é
//! outro wasm, com a sua própria cópia) e guardado numa sinal global. Enquanto não chega, as
//! listas ficam vazias e os limites ficam de fora: o gateway confere os limites de novo.
//!
//! A sinal é `ArcRwSignal`, que não pertence a nenhum painel: uma `RwSignal` criada na
//! primeira leitura seria descartada junto com o painel que a leu.

use std::sync::Arc;

use leptos::prelude::*;
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Contrato {
    #[serde(default)]
    pub modos: Vec<Modo>,
    #[serde(default)]
    pub niveis: Vec<Nivel>,
    #[serde(default)]
    pub divisoes: Vec<String>,
    #[serde(default)]
    pub estados_conversa: Vec<String>,
    #[serde(default)]
    pub limites: Option<Limites>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Modo {
    pub chave: String,
    pub rotulo: String,
    #[serde(default)]
    pub descricao: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Nivel {
    pub chave: String,
    pub rotulo: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Limites {
    pub anexo_max_bytes: f64,
    pub anexos_max: usize,
    pub documento_max_bytes: f64,
}

impl Limites {
    /// Sem limite no cockpit: o contrato ainda não chegou, e o gateway confere de novo.
    pub const ABERTOS: Limites = Limites {
        anexo_max_bytes: f64::INFINITY,
        anexos_max: usize::MAX,
        documento_max_bytes: f64::INFINITY,
    };
}

thread_local! {
    static CONTRATO: ArcRwSignal<Option<Arc<Contrato>>> = ArcRwSignal::new(None);
    static PEDIDO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// O contrato, se já chegou (reativo: quem lê dentro de uma vista se atualiza quando chega).
pub fn atual() -> Arc<Contrato> {
    #[cfg(target_arch = "wasm32")]
    carregar();
    CONTRATO
        .with(|s| s.get())
        .unwrap_or_else(|| Arc::new(Contrato::default()))
}

/// Como [`atual`], sem se inscrever na sinal.
pub fn agora() -> Arc<Contrato> {
    CONTRATO
        .with(|s| s.get_untracked())
        .unwrap_or_else(|| Arc::new(Contrato::default()))
}

/// Põe um contrato (usado ao carregar e nos testes).
pub fn definir(c: Contrato) {
    CONTRATO.with(|s| s.set(Some(Arc::new(c))));
}

/// Busca o contrato no gateway, uma vez. Falhou: tenta de novo na próxima chamada.
pub fn carregar() {
    if PEDIDO.with(|p| p.replace(true)) || CONTRATO.with(|s| s.get_untracked().is_some()) {
        return;
    }
    leptos::task::spawn_local(async {
        match crate::gateway_http::get_json_http::<Contrato>("/api/v1/contrato").await {
            Ok(c) => definir(c),
            Err(e) => {
                PEDIDO.with(|p| p.set(false));
                leptos::logging::warn!("contrato do gateway: {e}");
            }
        }
    });
}

/// Os limites de envio do gateway ([`Limites::ABERTOS`] enquanto não chegaram).
pub fn limites() -> Limites {
    agora().limites.unwrap_or(Limites::ABERTOS)
}

/// "O arquivo passa de 10 MB." (ou "do limite do gateway", se o contrato não chegou).
pub fn passa_do_limite_do_anexo() -> String {
    match agora().limites {
        Some(l) => crate::tf!("passa de {}", "over {}", mb(l.anexo_max_bytes)),
        None => crate::t!("passa do limite do gateway", "over the gateway limit").into(),
    }
}

/// Megabytes para mostrar ("10 MB", "2.5 MB").
pub fn mb(bytes: f64) -> String {
    let m = bytes / (1024.0 * 1024.0);
    if (m - m.round()).abs() < 0.05 {
        format!("{} MB", m.round() as u64)
    } else {
        format!("{m:.1} MB")
    }
}

#[cfg(test)]
pub(crate) fn exemplo() -> Contrato {
    serde_json::from_value(serde_json::json!({
        "modos": [
            {"chave": "manual", "rotulo": "Perguntar antes de mudar", "descricao": "Pergunta antes."},
            {"chave": "aceitar_edicoes", "rotulo": "Aceitar edições", "descricao": "Grava sem perguntar."},
            {"chave": "plano", "rotulo": "Só planejar", "descricao": "Só lê e pesquisa."},
            {"chave": "automatico", "rotulo": "Automático", "descricao": "Revisor decide."},
            {"chave": "sem_perguntar", "rotulo": "Sem perguntar", "descricao": "Nega o que pediria."}
        ],
        "niveis": [
            {"chave": "baixo", "rotulo": "baixo"},
            {"chave": "medio", "rotulo": "médio"},
            {"chave": "alto", "rotulo": "alto"},
            {"chave": "muito_alto", "rotulo": "muito alto"},
            {"chave": "maximo", "rotulo": "máximo"}
        ],
        "divisoes": ["engineering", "research", "operations", "creative", "security",
                     "management", "support", "custom"],
        "estados_conversa": ["precisa_de_voce", "pronta_para_revisao", "trabalhando",
                             "na_fila", "falhou", "parada", "concluida"],
        "limites": {"anexo_max_bytes": 10485760, "anexos_max": 20,
                    "documento_max_bytes": 31457280}
    }))
    .unwrap()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_o_json_do_gateway_e_mostra_megabytes() {
        let c = exemplo();
        assert_eq!(c.modos[2].chave, "plano");
        assert_eq!(c.limites.unwrap().anexos_max, 20);
        assert_eq!(mb(c.limites.unwrap().anexo_max_bytes), "10 MB");
        assert_eq!(mb(2.5 * 1024.0 * 1024.0), "2.5 MB");
        assert_eq!(agora().modos.len(), 0);
        definir(c);
        assert_eq!(agora().niveis.len(), 5);
    }
}
