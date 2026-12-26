//! Texto do PDF aberto no navegador. O painel fica com o texto e o usa como o de qualquer
//! página: na pergunta, na conferência da citação e na coleção.

use axum::extract::{DefaultBodyLimit, Extension};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use zylos_extensao_nucleo::pagina::{cortar_em_fronteira, Pagina, MAX_TEXTO};

use super::acesso::recusar;
use super::estado::ExtensaoState;
use super::perguntar::avaliar_enderecos;
use crate::identidade::Identidade;

/// O mesmo teto do que o navegador consegue mandar pela ponte.
pub(super) fn limite() -> DefaultBodyLimit {
    DefaultBodyLimit::max(8 * 1024 * 1024)
}

/// Recebe a página com os bytes do PDF e devolve a página com o texto.
pub(super) async fn post_pdf(
    Extension(st): Extension<ExtensaoState>,
    quem: Identidade,
    Json(pagina): Json<Pagina>,
) -> Response {
    if !quem.pode_executar() {
        let frase = "seu papel só permite ler os documentos";
        return recusar(StatusCode::FORBIDDEN, "sem_permissao", frase);
    }
    let conferida = avaliar_enderecos(std::slice::from_ref(&pagina), &st.atual().sites);
    let feito = match conferida {
        Ok(()) => com_texto(pagina).await,
        Err(motivo) => Err(motivo),
    };
    match feito {
        Ok(pagina) => Json(pagina).into_response(),
        Err(motivo) => recusar(StatusCode::UNPROCESSABLE_ENTITY, "pdf", &motivo),
    }
}

async fn com_texto(mut pagina: Pagina) -> Result<Pagina, String> {
    let pdf = pagina.pdf.take().ok_or("falta o PDF")?;
    let bytes = STANDARD
        .decode(pdf)
        .map_err(|_| "o PDF chegou quebrado".to_string())?;
    let texto = tokio::task::spawn_blocking(move || zylos_rag::formatos::ler("pagina.pdf", &bytes))
        .await
        .map_err(|_| "não deu para ler o PDF".to_string())??;
    (pagina.texto, pagina.cortada) = cortar_em_fronteira(&texto, MAX_TEXTO);
    if pagina.titulo.is_empty() {
        let caminho = pagina.url.split(['?', '#']).next().unwrap_or_default();
        pagina.titulo = caminho.rsplit('/').next().unwrap_or_default().to_string();
    }
    Ok(pagina)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pagina(pdf: Option<&str>) -> Pagina {
        Pagina {
            url: "https://a.com/autos/peticao.pdf?x=1".to_string(),
            titulo: String::new(),
            texto: String::new(),
            retirados: 0,
            ocultos: 0,
            cortada: false,
            pdf: pdf.map(str::to_string),
        }
    }

    #[tokio::test]
    async fn sem_pdf_ou_com_pdf_quebrado_diz_o_que_houve() {
        let erro = com_texto(pagina(None)).await.unwrap_err();
        assert_eq!(erro, "falta o PDF");
        let erro = com_texto(pagina(Some("não é base64"))).await.unwrap_err();
        assert_eq!(erro, "o PDF chegou quebrado");
    }

    #[test]
    fn pagina_com_pdf_sem_texto_nao_vira_pergunta() {
        let sites = [zylos_extensao_nucleo::sites::normalizar("a.com").unwrap()];
        let erro = super::super::perguntar::conferir(&[pagina(Some("JVBERg=="))], &sites);
        assert_eq!(erro, Err("falta tirar o texto do PDF".to_string()));
    }
}
