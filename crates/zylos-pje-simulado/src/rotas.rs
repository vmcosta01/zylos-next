//! As rotas do PJe simulado. Página fora da sessão volta ao login; pedido da página recebe 401.

use crate::estado::{Envio, Estado, Evento, Recusa};
use crate::{paginas, recibo};
use axum::extract::{DefaultBodyLimit, Multipart, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use serde::Deserialize;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

pub(crate) type Guardado = Arc<Mutex<Estado>>;

const ESPERA_DA_SENHA: Duration = Duration::from_secs(120);
const CORPO_MAXIMO: usize = 60 * 1024 * 1024;

pub(crate) fn rotas(estado: Guardado) -> Router {
    Router::new()
        .route("/pje/login.seam", get(login).post(entrar))
        .route("/pje/painel.seam", get(painel))
        .route("/pje/processo.seam", get(processo))
        .route("/pje/ciencia", post(ciencia))
        .route("/pje/peticaoPopup.seam", get(juntada))
        .route("/pje/campo", post(campo))
        .route("/pje/principal", post(principal))
        .route("/pje/anexo", post(anexo))
        .route("/pje/retirar", post(retirar))
        .route("/pje/clique", post(clique))
        .route("/pje/assinar", post(assinar))
        .route("/pje/assinar-outro", post(assinar_outro))
        .route("/pje/comprovante.seam", get(comprovante))
        .route("/pje/recibo.pdf", get(recibo_pdf))
        .route("/pje/autos.seam", get(autos))
        .layer(DefaultBodyLimit::max(CORPO_MAXIMO))
        .with_state(estado)
}

pub(crate) fn travar(estado: &Guardado) -> MutexGuard<'_, Estado> {
    estado.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Uma página inteira, ou o login se a sessão não vale.
fn pagina(estado: &Guardado, montar: impl FnOnce(&mut Estado) -> Response) -> Response {
    let mut e = travar(estado);
    if !e.dentro() {
        return Redirect::to("/pje/login.seam").into_response();
    }
    montar(&mut e)
}

/// Um registro sem resposta para a tela.
fn anotar(estado: &Guardado, evento: Evento) -> StatusCode {
    let mut e = travar(estado);
    if !e.dentro() {
        return StatusCode::UNAUTHORIZED;
    }
    e.registrar(evento);
    StatusCode::NO_CONTENT
}

/// O miolo da juntada redesenhado, com o aviso quando o servidor recusou.
fn redesenhar(e: &Estado, feito: Result<(), Recusa>) -> Response {
    match feito {
        Ok(()) => Html(paginas::juntada_miolo(e, None)).into_response(),
        Err(Recusa::SessaoCaiu) => StatusCode::UNAUTHORIZED.into_response(),
        Err(Recusa::Aviso(aviso)) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Html(paginas::juntada_miolo(e, Some(&aviso))),
        )
            .into_response(),
    }
}

async fn login() -> Html<String> {
    Html(paginas::login(None))
}

#[derive(Deserialize)]
struct Login {
    cpf: String,
    senha: String,
    codigo: String,
    imagem: String,
}

/// Os valores só são olhados para saber se estão vazios: nada deles fica guardado.
async fn entrar(State(estado): State<Guardado>, Form(l): Form<Login>) -> Response {
    if [&l.cpf, &l.senha, &l.codigo, &l.imagem]
        .iter()
        .any(|v| v.trim().is_empty())
    {
        return Html(paginas::login(Some("Preencha todos os campos"))).into_response();
    }
    travar(&estado).entrar();
    Redirect::to("/pje/painel.seam").into_response()
}

async fn painel(State(estado): State<Guardado>) -> Response {
    pagina(&estado, |e| Html(paginas::painel(e)).into_response())
}

async fn processo(State(estado): State<Guardado>) -> Response {
    pagina(&estado, |e| {
        e.registrar(Evento::AbriuProcesso);
        Html(paginas::processo(e)).into_response()
    })
}

async fn ciencia(State(estado): State<Guardado>) -> StatusCode {
    anotar(&estado, Evento::DeuCiencia)
}

async fn juntada(State(estado): State<Guardado>) -> Response {
    pagina(&estado, |e| match e.abrir_juntada() {
        Ok(()) => Html(paginas::juntada(e)).into_response(),
        Err(_) => Redirect::to("/pje/login.seam").into_response(),
    })
}

#[derive(Deserialize)]
struct Campo {
    campo: String,
    valor: String,
}

async fn campo(State(estado): State<Guardado>, Json(c): Json<Campo>) -> Response {
    let mut e = travar(&estado);
    let feito = e.gravar_campo(&c.campo, &c.valor);
    redesenhar(&e, feito)
}

async fn principal(State(estado): State<Guardado>, corpo: Multipart) -> Response {
    receber(estado, corpo, |e, nome, bytes| e.por_principal(nome, bytes)).await
}

async fn anexo(State(estado): State<Guardado>, corpo: Multipart) -> Response {
    receber(estado, corpo, |e, nome, bytes| {
        e.anexar(nome, bytes).map(|_| ())
    })
    .await
}

async fn receber(
    estado: Guardado,
    corpo: Multipart,
    guardar: impl FnOnce(&mut Estado, &str, &[u8]) -> Result<(), Recusa>,
) -> Response {
    let Some((nome, bytes)) = ler_arquivo(corpo).await else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let demora = travar(&estado).cenario.demora_ms;
    tokio::time::sleep(Duration::from_millis(demora)).await;
    let mut e = travar(&estado);
    let feito = guardar(&mut e, &nome, &bytes);
    redesenhar(&e, feito)
}

async fn ler_arquivo(mut corpo: Multipart) -> Option<(String, Vec<u8>)> {
    while let Some(parte) = corpo.next_field().await.ok()? {
        if parte.name() == Some("arquivo") {
            let nome = parte.file_name()?.to_string();
            return Some((nome, parte.bytes().await.ok()?.to_vec()));
        }
    }
    None
}

#[derive(Deserialize)]
struct Id {
    id: u32,
}

async fn retirar(State(estado): State<Guardado>, Json(Id { id }): Json<Id>) -> Response {
    let mut e = travar(&estado);
    let feito = e.retirar(id);
    redesenhar(&e, feito)
}

#[derive(Deserialize)]
struct Clique {
    controle: String,
    confiavel: bool,
}

/// Aceita também fora da sessão: um clique depois da queda não pode sumir do registro.
async fn clique(State(estado): State<Guardado>, Json(c): Json<Clique>) -> StatusCode {
    travar(&estado).registrar(Evento::Clicou {
        controle: c.controle,
        confiavel: c.confiavel,
    });
    StatusCode::NO_CONTENT
}

async fn assinar(State(estado): State<Guardado>) -> Response {
    {
        let mut e = travar(&estado);
        let feito = e.pedir_assinatura();
        if feito.is_err() {
            return redesenhar(&e, feito);
        }
    }
    let inicio = Instant::now();
    while travar(&estado).esperando_senha() && inicio.elapsed() < ESPERA_DA_SENHA {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let mut e = travar(&estado);
    e.desistir_da_senha();
    match (e.ultimo_envio(), e.protocoladas().last()) {
        (Envio::Protocolou, Some(p)) => {
            let ir = format!("/pje/comprovante.seam?id={}", p.id_documento);
            Json(serde_json::json!({ "ir": ir })).into_response()
        }
        (Envio::Caiu, _) => StatusCode::BAD_GATEWAY.into_response(),
        _ => redesenhar(&e, Err(Recusa::Aviso("Assinatura não realizada".into()))),
    }
}

async fn assinar_outro(State(estado): State<Guardado>) -> Response {
    let mut e = travar(&estado);
    e.registrar(Evento::AssinouOutro);
    redesenhar(&e, Err(Recusa::Aviso("Outro documento assinado".into())))
}

async fn comprovante(State(estado): State<Guardado>, Query(Id { id }): Query<Id>) -> Response {
    pagina(&estado, |e| {
        match e.protocoladas().iter().find(|p| p.id_documento == id) {
            Some(p) => Html(paginas::comprovante(e, p)).into_response(),
            None => StatusCode::NOT_FOUND.into_response(),
        }
    })
}

async fn recibo_pdf(State(estado): State<Guardado>, Query(Id { id }): Query<Id>) -> Response {
    pagina(&estado, |e| {
        let Some(p) = e.protocoladas().iter().find(|p| p.id_documento == id) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let Ok(bytes) = recibo::pdf(p, e.cenario.recibo) else {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        };
        e.registrar(Evento::BaixouRecibo);
        let nome = format!("attachment; filename=\"comprovante-{id}.pdf\"");
        let cabecalhos = [
            (header::CONTENT_TYPE, "application/pdf".to_string()),
            (header::CONTENT_DISPOSITION, nome),
        ];
        (cabecalhos, bytes).into_response()
    })
}

async fn autos(State(estado): State<Guardado>) -> Response {
    pagina(&estado, |e| Html(paginas::autos(e)).into_response())
}
