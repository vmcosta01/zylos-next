//! `GET /api/v1/contrato`: o que o cockpit precisa saber do gateway e antes copiava à mão
//! (desembaraço C3): os modos de permissão, os níveis de raciocínio, as divisões das
//! personalidades, a ordem dos estados de conversa e os limites de envio.
//!
//! Tudo sai dos tipos e constantes que o próprio gateway usa: mudou aqui, a tela acompanha.

use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

use zylos_empresa::projeto::EstadoConversa;
use zylos_pensar::permissoes::ModoPermissao;
use zylos_pensar::raciocinio::NivelRaciocinio;
use zylos_personalities::Division;

/// O contrato como o cockpit o lê.
pub fn contrato() -> Value {
    json!({
        "modos": ModoPermissao::TODOS.iter().map(|m| json!({
            "chave": m.as_str(),
            "rotulo": m.rotulo(),
            "descricao": m.descricao(),
        })).collect::<Vec<_>>(),
        "niveis": NivelRaciocinio::TODOS.iter().map(|n| json!({
            "chave": n.chave(),
            "rotulo": n.rotulo(),
        })).collect::<Vec<_>>(),
        "divisoes": Division::TODAS.iter().map(|d| d.to_string()).collect::<Vec<_>>(),
        "estados_conversa": EstadoConversa::ORDEM_DA_BARRA
            .iter()
            .map(|e| e.chave())
            .collect::<Vec<_>>(),
        "limites": {
            "anexo_max_bytes": crate::files_api::MAX_FILE_BYTES,
            "anexos_max": crate::execucoes_api::MAX_ANEXOS,
            "documento_max_bytes": crate::documentos_api::MAX_DOCUMENTO,
        },
    })
}

pub fn rotas() -> Router {
    Router::new().route("/contrato", get(|| async { Json(contrato()) }))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn contrato_traz_as_listas_e_os_limites_do_gateway() {
        let c = contrato();
        assert_eq!(
            c["modos"].as_array().unwrap().len(),
            ModoPermissao::TODOS.len()
        );
        assert_eq!(c["modos"][1]["chave"], "aceitar_edicoes");
        assert!(!c["modos"][0]["rotulo"].as_str().unwrap().is_empty());
        assert_eq!(c["niveis"][3]["chave"], "muito_alto");
        assert_eq!(c["divisoes"][0], "engineering");
        assert_eq!(c["estados_conversa"][0], "precisa_de_voce");
        assert_eq!(c["limites"]["anexo_max_bytes"], 10 * 1024 * 1024);
        assert_eq!(c["limites"]["anexos_max"], 20);
        assert_eq!(c["limites"]["documento_max_bytes"], 30 * 1024 * 1024);
    }
}
