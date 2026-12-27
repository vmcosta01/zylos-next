//! Protocolo assistido no PJe (F86, etapa 1): a pasta de cada petição, a conferência, o roteiro
//! para copiar no PJe e o recibo. Nada aqui abre o PJe nem envia: quem protocola é a pessoa.
//!
//! As rotas ficam em `/peticoes`, porque `/protocolos` já fala de MCP, ACP e A2A.

use std::path::PathBuf;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Extension, Path, Query};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_juridico::conferencia_pje::Achado;
use zylos_juridico::limites_pje::Limites;
use zylos_juridico::pasta_protocolo::{Dados, Papel, Protocolo, Situacao};
use zylos_juridico::recibo_pje::quanto_falta;
use zylos_juridico::roteiro_pje::{roteiro, Passo};
use zylos_juridico_ferramentas::protocolo::guarda::{Guarda, Novo};

use crate::identidade::Identidade;

/// Maior arquivo que a pessoa pode juntar; o programa divide ou reduz depois.
const MAIOR_ARQUIVO: usize = 200 * 1024 * 1024;

#[derive(Clone)]
struct Casa(PathBuf);

pub fn rotas<S: Clone + Send + Sync + 'static>() -> Router<S> {
    rotas_em(zylos_pensar::casa_zylos(&crate::bots_api::ambiente))
}

fn rotas_em<S: Clone + Send + Sync + 'static>(casa: PathBuf) -> Router<S> {
    Router::new()
        .route("/peticoes", get(listar).post(criar))
        .route("/peticoes/:id", get(obter).put(mudar))
        .route("/peticoes/:id/arquivos", post(juntar))
        .route("/peticoes/:id/arquivos/:arquivo", delete(retirar))
        .route("/peticoes/:id/ordem", put(ordem))
        .route("/peticoes/:id/conferido", post(conferido))
        .route("/peticoes/:id/enviei", post(enviei))
        .route("/peticoes/:id/recibo", post(recibo))
        .route("/peticoes/:id/esta-la", post(esta_la))
        .route("/peticoes/:id/de-novo", post(de_novo))
        .route("/peticoes/:id/prontos/:nome", get(pronto))
        .route("/peticoes-limites", get(limites).put(confirmar_limites))
        .layer(DefaultBodyLimit::max(MAIOR_ARQUIVO))
        .layer(Extension(Casa(casa)))
}

/// O que a tela mostra de um protocolo aberto.
#[derive(Serialize)]
struct Vista {
    protocolo: Protocolo,
    achados: Vec<Achado>,
    /// Só aparece com a conferência valendo: sem ela, ninguém copia nada para o PJe.
    roteiro: Vec<Passo>,
    conferencia_vale: bool,
    falta: Option<String>,
    pasta: String,
}

#[derive(Serialize)]
struct VistaDoRecibo {
    #[serde(flatten)]
    vista: Vista,
    problema: Option<String>,
}

enum Falha {
    SemAcesso,
    NaoAchei,
    Recusa(String),
}

impl From<anyhow::Error> for Falha {
    fn from(e: anyhow::Error) -> Self {
        Falha::Recusa(e.to_string())
    }
}

impl IntoResponse for Falha {
    fn into_response(self) -> Response {
        let (status, texto) = match self {
            Falha::SemAcesso => (
                StatusCode::FORBIDDEN,
                "só o dono ou o administrador mexe nos protocolos".to_string(),
            ),
            Falha::NaoAchei => (
                StatusCode::NOT_FOUND,
                "protocolo não encontrado".to_string(),
            ),
            Falha::Recusa(texto) => (StatusCode::BAD_REQUEST, texto),
        };
        // Sem título: o texto já diz tudo, e a tela mostra só o `detail`.
        let corpo = json!({ "status": status.as_u16(), "detail": texto });
        let tipo = [(header::CONTENT_TYPE, "application/problem+json")];
        (status, tipo, Json(corpo)).into_response()
    }
}

/// Roda `f` fora do laço de rede: ler PDF e refazer hashes trava a thread.
async fn com_guarda<T, F>(casa: Casa, quem: Identidade, f: F) -> Result<T, Falha>
where
    T: Send + 'static,
    F: FnOnce(&Guarda, &str) -> Result<T, Falha> + Send + 'static,
{
    if !quem.papel_amplo() {
        return Err(Falha::SemAcesso);
    }
    tokio::task::spawn_blocking(move || f(&Guarda::novo(&casa.0, &quem.tenant), &quem.dono))
        .await
        .map_err(|e| Falha::Recusa(format!("a tarefa parou no meio: {e}")))?
}

/// "Não encontrado" só quando não existe: protocolo estragado tem de dizer que está estragado, para
/// a pessoa não criar outro igual.
fn exigir(guarda: &Guarda, id: &str) -> Result<(), Falha> {
    if guarda.existe(id) {
        Ok(())
    } else {
        Err(Falha::NaoAchei)
    }
}

/// Faz `acao` num protocolo que existe e devolve a vista dele já relida do disco.
async fn agir<F>(casa: Casa, quem: Identidade, id: String, acao: F) -> Result<Json<Vista>, Falha>
where
    F: FnOnce(&Guarda, &str, &str) -> anyhow::Result<()> + Send + 'static,
{
    com_guarda(casa, quem, move |guarda, dono| {
        exigir(guarda, &id)?;
        acao(guarda, &id, dono)?;
        Ok(Json(vista(guarda, &id)?))
    })
    .await
}

fn vista(guarda: &Guarda, id: &str) -> anyhow::Result<Vista> {
    let agora = chrono::Local::now().naive_local();
    let protocolo = guarda.abrir(id)?;
    let conferencia_vale = protocolo.conferencia_vale();
    Ok(Vista {
        achados: guarda.achados(&protocolo, agora.date())?,
        roteiro: if conferencia_vale {
            roteiro(&protocolo)
        } else {
            Vec::new()
        },
        conferencia_vale,
        falta: protocolo
            .dados
            .prazo
            .filter(|_| protocolo.situacao != Situacao::Protocolado)
            .map(|prazo| quanto_falta(prazo, agora)),
        pasta: guarda.pasta_pronta(id)?.to_string_lossy().into_owned(),
        protocolo,
    })
}

async fn listar(quem: Identidade, Extension(casa): Extension<Casa>) -> Result<Json<Value>, Falha> {
    com_guarda(casa, quem, |guarda, _| {
        Ok(Json(json!({ "protocolos": guarda.listar()? })))
    })
    .await
}

async fn criar(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Json(dados): Json<Dados>,
) -> Result<Json<Vista>, Falha> {
    com_guarda(casa, quem, move |guarda, dono| {
        let p = guarda.criar(dono, dados)?;
        Ok(Json(vista(guarda, &p.id)?))
    })
    .await
}

async fn obter(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path(id): Path<String>,
) -> Result<Json<Vista>, Falha> {
    agir(casa, quem, id, |_, _, _| Ok(())).await
}

async fn mudar(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path(id): Path<String>,
    Json(dados): Json<Dados>,
) -> Result<Json<Vista>, Falha> {
    agir(casa, quem, id, move |g, id, dono| {
        g.mudar_dados(id, dono, dados).map(drop)
    })
    .await
}

#[derive(Deserialize)]
struct ParamsJuntar {
    papel: Papel,
    tipo: String,
    descricao: String,
    nome: String,
}

async fn juntar(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path(id): Path<String>,
    Query(q): Query<ParamsJuntar>,
    corpo: Bytes,
) -> Result<Json<Vista>, Falha> {
    agir(casa, quem, id, move |g, id, dono| {
        let novo = Novo {
            papel: q.papel,
            tipo_documento: q.tipo,
            descricao: q.descricao,
            nome: q.nome,
            bytes: corpo.to_vec(),
        };
        g.juntar(id, dono, novo).map(drop)
    })
    .await
}

async fn retirar(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path((id, arquivo)): Path<(String, u32)>,
) -> Result<Json<Vista>, Falha> {
    agir(casa, quem, id, move |g, id, dono| {
        g.retirar(id, dono, arquivo).map(drop)
    })
    .await
}

#[derive(Deserialize)]
struct CorpoOrdem {
    ordem: Vec<u32>,
}

async fn ordem(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path(id): Path<String>,
    Json(corpo): Json<CorpoOrdem>,
) -> Result<Json<Vista>, Falha> {
    agir(casa, quem, id, move |g, id, dono| {
        g.reordenar(id, dono, &corpo.ordem).map(drop)
    })
    .await
}

#[derive(Deserialize)]
struct CorpoConferido {
    motivo: Option<String>,
}

async fn conferido(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path(id): Path<String>,
    Json(corpo): Json<CorpoConferido>,
) -> Result<Json<Vista>, Falha> {
    agir(casa, quem, id, move |g, id, dono| {
        let hoje = chrono::Local::now().date_naive();
        g.marcar_conferido(id, dono, corpo.motivo, hoje).map(drop)
    })
    .await
}

async fn enviei(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path(id): Path<String>,
) -> Result<Json<Vista>, Falha> {
    agir(casa, quem, id, |g, id, dono| g.enviei(id, dono).map(drop)).await
}

async fn recibo(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path(id): Path<String>,
    corpo: Bytes,
) -> Result<Json<VistaDoRecibo>, Falha> {
    com_guarda(casa, quem, move |guarda, dono| {
        exigir(guarda, &id)?;
        let problema = guarda
            .recibo(&id, dono, &corpo)?
            .err()
            .map(|e| e.to_string());
        Ok(Json(VistaDoRecibo {
            vista: vista(guarda, &id)?,
            problema,
        }))
    })
    .await
}

#[derive(Deserialize)]
struct CorpoEstaLa {
    observacao: String,
}

async fn esta_la(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path(id): Path<String>,
    Json(corpo): Json<CorpoEstaLa>,
) -> Result<Json<Vista>, Falha> {
    agir(casa, quem, id, move |g, id, dono| {
        g.esta_la(id, dono, &corpo.observacao).map(drop)
    })
    .await
}

async fn de_novo(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path(id): Path<String>,
) -> Result<Json<Vista>, Falha> {
    agir(casa, quem, id, |g, id, dono| {
        g.protocolar_de_novo(id, dono).map(drop)
    })
    .await
}

/// Baixa uma parte pronta. O nome só vale se está na lista do protocolo.
async fn pronto(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path((id, nome)): Path<(String, String)>,
) -> Result<Response, Falha> {
    com_guarda(casa, quem, move |guarda, _| {
        let caminho = guarda
            .caminho_da_parte(&id, &nome)
            .map_err(|_| Falha::NaoAchei)?;
        let bytes = std::fs::read(caminho).map_err(|_| Falha::NaoAchei)?;
        let tipo = match nome.rsplit('.').next() {
            Some("pdf") => "application/pdf",
            Some("mp3") => "audio/mpeg",
            Some("ogg") => "audio/ogg",
            Some("mp4") => "video/mp4",
            _ => "application/octet-stream",
        };
        let cabecalhos = [
            (header::CONTENT_TYPE, tipo),
            (header::CONTENT_DISPOSITION, "attachment"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ];
        Ok((cabecalhos, bytes).into_response())
    })
    .await
}

async fn limites(quem: Identidade, Extension(casa): Extension<Casa>) -> Result<Response, Falha> {
    com_guarda(casa, quem, |guarda, _| {
        Ok(Json(guarda.limites()?).into_response())
    })
    .await
}

async fn confirmar_limites(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Json(novos): Json<Limites>,
) -> Result<Response, Falha> {
    com_guarda(casa, quem, move |guarda, dono| {
        Ok(Json(guarda.confirmar_limites(dono, novos)?).into_response())
    })
    .await
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    const NUMERO: &str = "1234567-48.2024.8.08.0024";

    fn quem(tenant: &str, papel: crate::identidade::Papel) -> Identidade {
        Identidade {
            tenant: tenant.into(),
            dono: format!("{tenant}:ana"),
            papeis: vec![papel],
        }
    }

    async fn pedir(
        casa: &std::path::Path,
        quem: Identidade,
        metodo: &str,
        caminho: &str,
        corpo: Value,
    ) -> (StatusCode, Value) {
        let mut pedido = Request::builder()
            .method(metodo)
            .uri(caminho)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(corpo.to_string()))
            .unwrap();
        pedido.extensions_mut().insert(quem);
        let r = rotas_em::<()>(casa.to_path_buf())
            .oneshot(pedido)
            .await
            .unwrap();
        let status = r.status();
        let bytes = axum::body::to_bytes(r.into_body(), usize::MAX)
            .await
            .unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    fn dados(numero: &str) -> Value {
        json!({"numero": numero, "grau": 1, "representado": "Fulana de Teste",
               "partes": ["Empresa Inventada"], "prazo": null})
    }

    #[tokio::test]
    async fn cria_abre_e_nao_mostra_a_outro_tenant() {
        use crate::identidade::Papel::{DonoTenant, Leitor};
        let casa = tempfile::tempdir().unwrap();
        let ana = quem("a", DonoTenant);
        let (st, v) = pedir(casa.path(), ana.clone(), "POST", "/peticoes", dados(NUMERO)).await;
        assert_eq!(st, StatusCode::OK, "{v}");
        assert_eq!(v["conferencia_vale"], false);
        assert_eq!(v["roteiro"], json!([]));
        let caminho = format!("/peticoes/{}", v["protocolo"]["id"].as_str().unwrap());

        let (st, _) = pedir(casa.path(), ana.clone(), "GET", &caminho, Value::Null).await;
        assert_eq!(st, StatusCode::OK);
        let outro = quem("b", DonoTenant);
        let (st, _) = pedir(casa.path(), outro.clone(), "GET", &caminho, Value::Null).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let (_, v) = pedir(casa.path(), outro, "GET", "/peticoes", Value::Null).await;
        assert_eq!(v["protocolos"], json!([]));
        let leitor = quem("a", Leitor);
        let (st, _) = pedir(casa.path(), leitor, "GET", &caminho, Value::Null).await;
        assert_eq!(st, StatusCode::FORBIDDEN);

        // Sem petição não dá para conferir, e sem conferir não dá para dizer que enviou.
        for (rota, corpo) in [
            ("conferido", json!({"motivo": null})),
            ("enviei", json!({})),
        ] {
            let alvo = format!("{caminho}/{rota}");
            let (st, v) = pedir(casa.path(), ana.clone(), "POST", &alvo, corpo).await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "{rota}: {v}");
        }
    }

    #[tokio::test]
    async fn numero_errado_e_recusado_e_parte_fora_da_lista_nao_sai() {
        let casa = tempfile::tempdir().unwrap();
        let ana = quem("a", crate::identidade::Papel::DonoTenant);
        let errado = dados("1234567-49.2024.8.08.0024");
        let (st, _) = pedir(casa.path(), ana.clone(), "POST", "/peticoes", errado).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        let (_, v) = pedir(casa.path(), ana.clone(), "POST", "/peticoes", dados(NUMERO)).await;
        let id = v["protocolo"]["id"].as_str().unwrap();
        let fora = format!("/peticoes/{id}/prontos/..%2Fprotocolo.json");
        let (st, _) = pedir(casa.path(), ana, "GET", &fora, Value::Null).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
    }
}
