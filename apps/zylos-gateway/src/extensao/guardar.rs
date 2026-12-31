//! Página da extensão guardada numa coleção de documentos, com origem, data e impressão.

use axum::extract::{Extension, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use zylos_extensao_nucleo::pagina::Pagina;

use super::acesso::recusar;
use super::estado::ExtensaoState;
use super::perguntar::conferir;
use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

/// Corpo de `POST /extensao/guardar`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Guardar {
    colecao: String,
    pagina: Pagina,
}

/// Guarda a página. A mesma página com o mesmo texto não entra duas vezes.
pub(crate) async fn post_guardar(
    State(execucoes): State<ExecucoesState>,
    Extension(st): Extension<ExtensaoState>,
    quem: Identidade,
    Json(g): Json<Guardar>,
) -> Response {
    if !quem.pode_executar() {
        let frase = "seu papel só permite ler os documentos";
        return recusar(StatusCode::FORBIDDEN, "sem_permissao", frase);
    }
    if let Err(motivo) = conferir(std::slice::from_ref(&g.pagina), &st.atual().sites) {
        return recusar(StatusCode::UNPROCESSABLE_ENTITY, "paginas", &motivo);
    }
    if g.pagina.texto.trim().is_empty() {
        let frase = "a página não tem texto para guardar";
        return recusar(StatusCode::UNPROCESSABLE_ENTITY, "vazia", frase);
    }
    if let Err(motivo) = zylos_rag::nome_ok(&g.colecao) {
        return recusar(StatusCode::UNPROCESSABLE_ENTITY, "colecao", &motivo);
    }
    let indice = match execucoes.areas.documentos.indice(&quem.tenant) {
        Ok(i) => i,
        Err(e) => return recusar(StatusCode::SERVICE_UNAVAILABLE, "indice", &e),
    };
    match guardar(&indice, &g.colecao, &g.pagina).await {
        Ok(info) => {
            let status = if info.novo {
                StatusCode::CREATED
            } else {
                StatusCode::OK
            };
            (status, Json(info)).into_response()
        }
        Err(e) => recusar(StatusCode::INTERNAL_SERVER_ERROR, "indice", &e),
    }
}

/// O nome leva a impressão do endereço e do texto: página igual cai no mesmo documento, e
/// página que mudou vira outro, sem apagar o que foi guardado antes. A data de quando entrou é
/// a `criado_em` do índice.
async fn guardar(
    indice: &zylos_rag::Indice,
    colecao: &str,
    pagina: &Pagina,
) -> Result<zylos_rag::DocumentoInfo, String> {
    let impressao = hex::encode(Sha256::digest(format!("{}\n{}", pagina.url, pagina.texto)));
    let nome = format!("{} [{}]", titulo_curto(pagina), &impressao[..16]);
    indice
        .adicionar(colecao, &nome, &pagina.url, &pagina.texto)
        .await
}

/// Título de uma linha, com no máximo 40 caracteres (cabem nos 200 bytes do índice), ou o endereço quando não há título.
fn titulo_curto(pagina: &Pagina) -> String {
    let limpo = |s: &str| -> String {
        let s = s.replace(char::is_control, " ");
        s.trim().chars().take(40).collect()
    };
    let titulo = limpo(&pagina.titulo);
    if titulo.is_empty() {
        limpo(&pagina.url)
    } else {
        titulo
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[tokio::test]
    async fn guardar_de_novo_nao_duplica_e_a_busca_acha_com_origem() {
        let pasta = tempfile::tempdir().unwrap();
        let emb = zylos_rag::do_ambiente(&|_| None);
        let indice = zylos_rag::Indice::abrir(&pasta.path().join("i.db"), emb).unwrap();
        let mut pagina = Pagina {
            url: "https://a.com/contrato".to_string(),
            titulo: "Contrato\nde aluguel".to_string(),
            texto: "A multa por atraso é de dez por cento.".to_string(),
            retirados: 0,
            ocultos: 0,
            cortada: false,
            pdf: None,
        };
        let primeira = guardar(&indice, "caso", &pagina).await.unwrap();
        assert!(primeira.novo);
        assert_eq!(primeira.origem, "https://a.com/contrato");
        assert!(primeira.nome.starts_with("Contrato de aluguel ["));
        assert!(!guardar(&indice, "caso", &pagina).await.unwrap().novo);

        pagina.texto = "A multa por atraso é de dois por cento.".to_string();
        assert!(guardar(&indice, "caso", &pagina).await.unwrap().novo);
        assert_eq!(indice.documentos("caso").unwrap().len(), 2);
    }
}
