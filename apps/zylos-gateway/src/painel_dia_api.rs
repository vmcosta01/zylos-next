//! O painel do dia do advogado (F85.6): prazos, publicações novas e processos parados. Só dono ou
//! admin; quem confere um prazo é sempre quem está logado, e nenhum bot tem ferramenta para isto.
//!
//! - `GET /api/v1/painel-dia`: o painel, se há atualização correndo e a OAB em uso.
//! - `POST /api/v1/painel-dia/atualizar`: consulta o DJEN em segundo plano (202).
//! - `PUT /api/v1/painel-dia/config` `{ "oab", "uf", "sufixos" }`.
//! - `POST /api/v1/painel-dia/itens/:id` `{ "acao": "visto|conferir|desfazer|concluir|reabrir" }`.
//! - `POST` e `GET /api/v1/painel-dia/itens/:id/certidao`: guarda e baixa o PDF.
//! - `POST /api/v1/painel-dia/itens/:id/aviso` `{ "bot" }`: o rascunho de aviso ao cliente. A
//!   pessoa revisa e copia; não há rota que envie.
//! - `POST /api/v1/painel-dia/processos/ignorar` `{ "processo", "ignorar" }`.
//! - `POST /api/v1/painel-dia/contratos/resolver` `{ "contrato", "chave" }`: o aviso de um contrato
//!   assinado (F99.6) já foi resolvido.

#![allow(
    clippy::result_large_err,
    reason = "o erro é a própria resposta HTTP, montada uma vez por pedido"
)]

use std::path::PathBuf;
use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Extension, Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use zylos_agente::Cerebro;
use zylos_juridico::aviso_cliente::INSTRUCAO;
use zylos_juridico::painel_dia::Aviso;
use zylos_juridico_ferramentas::consulta_djen::Api;
use zylos_juridico_ferramentas::contratos;
use zylos_juridico_ferramentas::dia::{Acao, Config, Dia, Pedido, Preparo};
use zylos_pensar::conversa::Mensagem;

use crate::execucoes_api::{cerebro_do_bot, ExecucoesState};
use crate::identidade::Identidade;

pub(crate) type Ambiente = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

#[derive(Clone)]
pub(crate) struct Base {
    pub casa: PathBuf,
    pub ambiente: Ambiente,
}

/// À parte das outras: acha o modelo do bot no estado do gateway.
pub fn rotas_do_aviso() -> Router<ExecucoesState> {
    Router::new()
        .route("/painel-dia/itens/:id/aviso", post(avisar))
        .layer(Extension(Base {
            casa: zylos_pensar::casa_zylos(&crate::bots_api::ambiente),
            ambiente: Arc::new(crate::bots_api::ambiente),
        }))
}

pub fn rotas<S: Clone + Send + Sync + 'static>() -> Router<S> {
    rotas_em(
        zylos_pensar::casa_zylos(&crate::bots_api::ambiente),
        crate::bots_api::ambiente,
    )
}

fn rotas_em<S: Clone + Send + Sync + 'static>(
    casa: PathBuf,
    ambiente: impl Fn(&str) -> Option<String> + Send + Sync + 'static,
) -> Router<S> {
    let ambiente = Arc::new(ambiente);
    Router::new()
        .route("/painel-dia", get(painel))
        .route("/painel-dia/atualizar", post(atualizar))
        .route("/painel-dia/config", put(gravar_config))
        .route("/painel-dia/itens/:id", post(agir))
        .route(
            "/painel-dia/itens/:id/certidao",
            post(guardar_certidao).get(baixar_certidao),
        )
        .route("/painel-dia/processos/ignorar", post(ignorar))
        .route("/painel-dia/contratos/resolver", post(resolver_contrato))
        .layer(Extension(Base { casa, ambiente }))
}

fn erro(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "error": msg.into() }))).into_response()
}

fn falha(e: anyhow::Error) -> Response {
    erro(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}"))
}

fn feito_ou_404(feito: bool) -> Response {
    if feito {
        Json(json!({ "feito": true })).into_response()
    } else {
        erro(StatusCode::NOT_FOUND, "não encontrei este item no painel")
    }
}

/// O painel do tenant de quem pede; 403 para quem não é dono nem admin.
fn dia_de(quem: &Identidade, base: &Base) -> Result<Dia, Response> {
    if !quem.papel_amplo() {
        return Err(erro(
            StatusCode::FORBIDDEN,
            "só o dono ou o admin usa o painel do dia",
        ));
    }
    Ok(Dia::novo(&base.casa, &quem.tenant))
}

/// Faz `f` no disco, fora das tarefas do servidor.
async fn no_disco<T: Send + 'static>(
    f: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
) -> Result<T, Response> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| falha(e.into()))?
        .map_err(falha)
}

/// A OAB do tenant ou, só para quem administra a instalação, a do ambiente. O `bool` diz se veio
/// do ambiente.
pub(crate) fn config_em_uso(
    dia: &Dia,
    quem: &Identidade,
    base: &Base,
) -> anyhow::Result<Option<(Config, bool)>> {
    if let Some(c) = dia.config()? {
        return Ok(Some((c, false)));
    }
    if !quem.administra_a_instalacao() {
        return Ok(None);
    }
    let ler = |nome| (base.ambiente)(nome).filter(|v| !v.trim().is_empty());
    let (Some(oab), Some(uf)) = (ler("ZYLOS_DJEN_OAB"), ler("ZYLOS_DJEN_UF")) else {
        return Ok(None);
    };
    let sufixos = ler("ZYLOS_DJEN_SUFIXOS").unwrap_or_default();
    let config = Config {
        oab: oab.trim().to_string(),
        uf: uf.trim().to_uppercase(),
        sufixos: sufixos
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
    };
    Ok(Some((config, true)))
}

async fn painel(quem: Identidade, Extension(base): Extension<Base>) -> Result<Response, Response> {
    let dia = dia_de(&quem, &base)?;
    let v = no_disco(move || {
        let config = config_em_uso(&dia, &quem, &base)?;
        let agora = chrono::Local::now().fixed_offset();
        let painel = dia.painel(agora, config.as_ref().map(|c| &c.0))?;
        Ok(json!({
            "painel": painel,
            "atualizando": dia.atualizando(),
            "oab_da_instalacao": config.as_ref().is_some_and(|c| c.1),
            "config": config.map(|c| c.0),
        }))
    })
    .await?;
    Ok(Json(v).into_response())
}

async fn atualizar(
    quem: Identidade,
    Extension(base): Extension<Base>,
) -> Result<Response, Response> {
    let dia = dia_de(&quem, &base)?;
    let d = dia.clone();
    let config = no_disco(move || config_em_uso(&d, &quem, &base)).await?;
    let api = Api::oficial().map_err(falha)?;
    tokio::spawn(async move {
        if let Err(e) = dia.atualizar(&api, config.map(|c| c.0)).await {
            tracing::warn!(erro = %format!("{e:#}"), "não atualizou o painel do dia");
        }
    });
    Ok((StatusCode::ACCEPTED, Json(json!({ "atualizando": true }))).into_response())
}

async fn gravar_config(
    quem: Identidade,
    Extension(base): Extension<Base>,
    Json(nova): Json<Config>,
) -> Result<Response, Response> {
    let dia = dia_de(&quem, &base)?;
    let nova = nova
        .conferida()
        .map_err(|e| erro(StatusCode::BAD_REQUEST, e.to_string()))?;
    let gravada = no_disco(move || dia.gravar_config(&nova)).await?;
    Ok(Json(gravada).into_response())
}

async fn agir(
    quem: Identidade,
    Extension(base): Extension<Base>,
    Path(id): Path<String>,
    Json(acao): Json<Acao>,
) -> Result<Response, Response> {
    let dia = dia_de(&quem, &base)?;
    let feito = no_disco(move || dia.agir(&id, acao, &quem.dono)).await?;
    Ok(feito_ou_404(feito))
}

/// A certidão já guardada. A alterada no disco é conflito: tentar de novo não resolve.
async fn certidao_guardada(dia: &Dia, id: &str) -> Result<Option<std::path::PathBuf>, Response> {
    let (dia, id) = (dia.clone(), id.to_string());
    no_disco(move || Ok(dia.certidao(&id)))
        .await?
        .map_err(|e| erro(StatusCode::CONFLICT, format!("{e:#}")))
}

async fn guardar_certidao(
    quem: Identidade,
    Extension(base): Extension<Base>,
    Path(id): Path<String>,
) -> Result<Response, Response> {
    let dia = dia_de(&quem, &base)?;
    certidao_guardada(&dia, &id).await?;
    let api = Api::oficial().map_err(falha)?;
    match dia.guardar_certidao(&api, &id).await {
        Ok(Some(c)) => Ok(Json(c).into_response()),
        Ok(None) => Ok(feito_ou_404(false)),
        Err(e) => Err(erro(StatusCode::BAD_GATEWAY, format!("{e:#}"))),
    }
}

async fn baixar_certidao(
    quem: Identidade,
    Extension(base): Extension<Base>,
    Path(id): Path<String>,
) -> Result<Response, Response> {
    let dia = dia_de(&quem, &base)?;
    let caminho = certidao_guardada(&dia, &id).await?;
    let pdf = no_disco(move || Ok(caminho.map(std::fs::read).transpose()?)).await?;
    let pdf = pdf.ok_or_else(|| feito_ou_404(false))?;
    let cabecalhos = [
        (header::CONTENT_TYPE, "application/pdf"),
        (
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"certidao-djen.pdf\"",
        ),
        (header::CACHE_CONTROL, "no-store"),
    ];
    Ok((cabecalhos, pdf).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QuemEscreve {
    bot: String,
}

async fn avisar(
    quem: Identidade,
    State(st): State<ExecucoesState>,
    Extension(base): Extension<Base>,
    Path(id): Path<String>,
    Json(QuemEscreve { bot }): Json<QuemEscreve>,
) -> Result<Json<Aviso>, Response> {
    let dia = dia_de(&quem, &base)?;
    let d = dia.clone();
    let hoje = chrono::Local::now().date_naive();
    let pedido = match no_disco(move || d.preparar_aviso(&id, hoje)).await? {
        Preparo::SemItem => return Err(feito_ou_404(false)),
        Preparo::Recusado(motivo) => return Err(erro(StatusCode::UNPROCESSABLE_ENTITY, motivo)),
        Preparo::Pronto(aviso) => return Ok(Json(aviso)),
        Preparo::Escrever(pedido) => pedido,
    };
    let cerebro = cerebro_do_bot(&st, &quem.tenant, &bot).await.map_err(|e| {
        erro(
            StatusCode::BAD_REQUEST,
            format!("o bot {bot} não carregou: {e}"),
        )
    })?;
    escrever(&dia, *pedido, &*cerebro, &quem.dono)
        .await
        .map(Json)
}

/// Pede o rascunho ao modelo; recusado, pede mais uma vez dizendo por quê.
async fn escrever(
    dia: &Dia,
    mut pedido: Pedido,
    cerebro: &dyn Cerebro,
    quem: &str,
) -> Result<Aviso, Response> {
    let mut mensagem = pedido.mensagem.clone();
    let mut problemas = Vec::new();
    for _ in 0..2 {
        let resposta = cerebro
            .pensar(INSTRUCAO, &[Mensagem::usuario(&mensagem)], &[])
            .await
            .map_err(|e| {
                let e = zylos_pensar::erro_do_provedor(e);
                erro(StatusCode::BAD_GATEWAY, e.to_string())
            })?;
        match dia
            .guardar_aviso(&pedido, &resposta.texto(), quem)
            .map_err(falha)?
        {
            Ok(aviso) => return Ok(aviso),
            Err(p) => problemas = p,
        }
        let motivos = pedido.mascarar(&problemas.join("\n- "));
        mensagem = format!(
            "{}\n\nO rascunho anterior foi recusado por isto, não repita:\n- {motivos}",
            pedido.mensagem
        );
    }
    Err(erro(
        StatusCode::UNPROCESSABLE_ENTITY,
        format!(
            "o rascunho foi recusado duas vezes: {}",
            problemas.join("; ")
        ),
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AvisoDoContrato {
    contrato: u64,
    chave: String,
}

async fn resolver_contrato(
    quem: Identidade,
    Extension(base): Extension<Base>,
    Json(a): Json<AvisoDoContrato>,
) -> Result<Response, Response> {
    dia_de(&quem, &base)?;
    let feito =
        no_disco(move || contratos::resolver_aviso(&base.casa, &quem.tenant, a.contrato, &a.chave))
            .await?;
    Ok(feito_ou_404(feito))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ignorar {
    processo: String,
    ignorar: bool,
}

async fn ignorar(
    quem: Identidade,
    Extension(base): Extension<Base>,
    Json(pedido): Json<Ignorar>,
) -> Result<Response, Response> {
    let dia = dia_de(&quem, &base)?;
    let feito = no_disco(move || dia.ignorar(&pedido.processo, pedido.ignorar, &quem.dono)).await?;
    Ok(feito_ou_404(feito))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::identidade::Papel;
    use axum::{body::Body, http::Request};
    use serde_json::Value;
    use std::path::Path as Caminho;
    use tower::ServiceExt;

    fn ambiente_vazio(_nome: &str) -> Option<String> {
        None
    }

    fn ambiente_com_oab(nome: &str) -> Option<String> {
        match nome {
            "ZYLOS_DJEN_OAB" => Some("123456".to_string()),
            "ZYLOS_DJEN_UF" => Some("SP".to_string()),
            "ZYLOS_DJEN_SUFIXOS" => Some("A, B".to_string()),
            _ => None,
        }
    }

    async fn pedir(
        casa: &Caminho,
        (tenant, papel): (&str, Papel),
        metodo: &str,
        uri: &str,
        corpo: &str,
    ) -> (StatusCode, Value) {
        pedir_com_ambiente(casa, (tenant, papel), metodo, uri, corpo, ambiente_vazio).await
    }

    async fn pedir_com_ambiente(
        casa: &Caminho,
        (tenant, papel): (&str, Papel),
        metodo: &str,
        uri: &str,
        corpo: &str,
        ambiente: fn(&str) -> Option<String>,
    ) -> (StatusCode, Value) {
        let quem = Identidade {
            tenant: tenant.into(),
            dono: "ana".into(),
            papeis: vec![papel],
        };
        let pedido = Request::builder()
            .method(metodo)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(corpo.to_string()))
            .unwrap();
        let r = rotas_em::<()>(casa.into(), ambiente)
            .layer(Extension(quem))
            .oneshot(pedido)
            .await
            .unwrap();
        let status = r.status();
        let bytes = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        let valor: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, valor)
    }

    fn casa_temporaria() -> (tempfile::TempDir, PathBuf) {
        let pasta = tempfile::tempdir().unwrap();
        let casa = pasta.path().to_path_buf();
        (pasta, casa)
    }

    #[tokio::test]
    async fn painel_sem_oab_mostra_fonte_nao_configurada() {
        let (_pasta, casa) = casa_temporaria();
        let (status, valor) =
            pedir(&casa, ("acme", Papel::DonoTenant), "GET", "/painel-dia", "").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(valor["config"], Value::Null);
        assert_eq!(valor["oab_da_instalacao"], false);
        assert_eq!(valor["painel"]["nada_a_fazer"], false);
        assert_eq!(valor["painel"]["fontes"][0]["nome"], "DJEN");
        assert_eq!(valor["painel"]["fontes"][0]["respondeu"], false);
    }

    #[tokio::test]
    async fn rotas_exigem_papel_amplo() {
        let (_pasta, casa) = casa_temporaria();
        let rotas = [
            ("GET", "/painel-dia", ""),
            ("POST", "/painel-dia/atualizar", ""),
            (
                "PUT",
                "/painel-dia/config",
                r#"{"oab":"123456","uf":"SP","sufixos":[]}"#,
            ),
            ("POST", "/painel-dia/itens/qualquer", r#"{"acao":"visto"}"#),
            ("POST", "/painel-dia/itens/qualquer/certidao", ""),
            ("GET", "/painel-dia/itens/qualquer/certidao", ""),
            (
                "POST",
                "/painel-dia/processos/ignorar",
                r#"{"processo":"qualquer","ignorar":true}"#,
            ),
        ];
        for papel in [Papel::Leitor, Papel::Operador, Papel::Aprovador] {
            for (metodo, uri, corpo) in rotas {
                let (status, valor) = pedir(&casa, ("acme", papel), metodo, uri, corpo).await;
                assert_eq!(status, StatusCode::FORBIDDEN, "{metodo} {uri}");
                assert_eq!(valor["error"], "só o dono ou o admin usa o painel do dia");
            }
        }
    }

    #[tokio::test]
    async fn config_gravada_e_lida_so_no_proprio_tenant() {
        let (_pasta, casa) = casa_temporaria();
        let (status, valor) = pedir(
            &casa,
            ("acme", Papel::DonoTenant),
            "PUT",
            "/painel-dia/config",
            r#"{"oab":"123456","uf":"SP","sufixos":["A"]}"#,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(valor["oab"], "123456");
        assert_eq!(valor["uf"], "SP");
        assert_eq!(valor["sufixos"], json!(["A"]));

        let (status, valor) =
            pedir(&casa, ("acme", Papel::DonoTenant), "GET", "/painel-dia", "").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(valor["config"]["oab"], "123456");
        assert_eq!(valor["config"]["uf"], "SP");
        assert_eq!(valor["oab_da_instalacao"], false);

        let (status, valor) = pedir(
            &casa,
            ("outro", Papel::DonoTenant),
            "GET",
            "/painel-dia",
            "",
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(valor["config"], Value::Null);
    }

    #[tokio::test]
    async fn config_invalida_da_400() {
        let (_pasta, casa) = casa_temporaria();
        let (status, _) = pedir(
            &casa,
            ("acme", Papel::DonoTenant),
            "PUT",
            "/painel-dia/config",
            r#"{"oab":"","uf":"SP","sufixos":[]}"#,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn item_desconhecido_da_404() {
        let (_pasta, casa) = casa_temporaria();
        let (status, _) = pedir(
            &casa,
            ("acme", Papel::DonoTenant),
            "POST",
            "/painel-dia/itens/inexistente",
            r#"{"acao":"visto"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        let (status, _) = pedir(
            &casa,
            ("acme", Papel::DonoTenant),
            "POST",
            "/painel-dia/processos/ignorar",
            r#"{"processo":"processo-de-exemplo","ignorar":true}"#,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn conferir_sem_a_data_e_recusado() {
        let (_pasta, casa) = casa_temporaria();
        let (status, _) = pedir(
            &casa,
            ("acme", Papel::DonoTenant),
            "POST",
            "/painel-dia/itens/qualquer",
            r#"{"acao":"conferir"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn oab_do_ambiente_so_para_quem_administra() {
        let (_pasta, casa) = casa_temporaria();
        let ver = |tenant| {
            let casa = casa.clone();
            async move {
                let quem = (tenant, Papel::DonoTenant);
                pedir_com_ambiente(&casa, quem, "GET", "/painel-dia", "", ambiente_com_oab).await
            }
        };
        let (_, valor) = ver(zylos_agente::TENANT_LOCAL).await;
        assert_eq!(
            valor["config"],
            json!({ "oab": "123456", "uf": "SP", "sufixos": ["A", "B"] })
        );
        assert_eq!(valor["oab_da_instalacao"], true);

        let (_, valor) = ver("outro").await;
        assert_eq!(valor["config"], Value::Null);
        assert_eq!(valor["oab_da_instalacao"], false);
    }

    /// Um painel com uma sentença de hoje, e o pedido de aviso dela.
    fn com_sentenca(casa: &Caminho) -> (Dia, Pedido) {
        let hoje = chrono::Local::now().date_naive();
        let registro = json!([{
            "id": "s1", "origem": "djen", "processo": "PROCESSO-1", "tribunal": "TJES",
            "orgao": "1ª Vara Cível", "classe": "PROCEDIMENTO COMUM CÍVEL",
            "titulo": "Sentença", "nome": "Sentença",
            "texto": "JULGO PROCEDENTE o pedido e condeno a ré a pagar R$ 1.234,56.",
            "link": null, "data": hoje, "hash": null, "id_djen": 1, "cancelada": false,
            "chegou_em": chrono::Utc::now(), "visto": false, "conferido": null,
            "concluido_em": null,
        }]);
        let pasta = casa.join("painel-dia/acme");
        std::fs::create_dir_all(&pasta).unwrap();
        std::fs::write(pasta.join("registros.json"), registro.to_string()).unwrap();
        let dia = Dia::novo(casa, "acme");
        let Preparo::Escrever(pedido) = dia.preparar_aviso("s1", hoje).unwrap() else {
            panic!("não quis escrever o aviso");
        };
        (dia, *pedido)
    }

    /// Devolve as respostas dadas, uma por chamada, e guarda o que recebeu.
    struct Escritor {
        respostas: std::sync::Mutex<Vec<&'static str>>,
        recebidas: std::sync::Mutex<Vec<String>>,
    }

    impl Escritor {
        fn novo(respostas: &[&'static str]) -> Self {
            Self {
                respostas: std::sync::Mutex::new(respostas.iter().rev().copied().collect()),
                recebidas: std::sync::Mutex::default(),
            }
        }
    }

    #[async_trait::async_trait]
    impl Cerebro for Escritor {
        fn provedor(&self) -> &str {
            "teste"
        }
        fn modelo(&self) -> &str {
            "teste"
        }
        async fn pensar(
            &self,
            _sistema: &str,
            mensagens: &[Mensagem],
            ferramentas: &[zylos_pensar::conversa::DefinicaoFerramenta],
        ) -> Result<zylos_pensar::conversa::RespostaConversa, zylos_pensar::linguas::ErroProvedor>
        {
            assert!(ferramentas.is_empty(), "quem escreve o aviso não age");
            let recebida = serde_json::to_string(mensagens).unwrap();
            self.recebidas.lock().unwrap().push(recebida);
            let texto = self.respostas.lock().unwrap().pop().unwrap();
            Ok(zylos_pensar::conversa::RespostaConversa {
                partes: vec![zylos_pensar::conversa::Parte::texto(texto)],
                chamadas: vec![],
                motivo_parada: zylos_pensar::conversa::MotivoParada::Fim,
                uso: None,
            })
        }
    }

    const FIEL: &str = "Saiu a sentença: a outra parte deve pagar R$ 1.234,56.";
    const INVENTADO: &str = "Saiu a sentença: a outra parte deve pagar R$ 9.999,99.";

    #[tokio::test]
    async fn aviso_recusado_volta_ao_modelo_com_o_motivo() {
        let (_pasta, casa) = casa_temporaria();
        let (dia, pedido) = com_sentenca(&casa);
        let escritor = Escritor::novo(&[INVENTADO, FIEL]);
        let aviso = escrever(&dia, pedido, &escritor, "ana").await.unwrap();
        assert_eq!((aviso.texto.as_str(), aviso.por.as_str()), (FIEL, "ana"));
        let recebidas = escritor.recebidas.into_inner().unwrap();
        assert!(!recebidas[0].contains("recusado"));
        assert!(recebidas[1].contains("9.999,99"), "{}", recebidas[1]);
    }

    #[tokio::test]
    async fn aviso_recusado_duas_vezes_nao_aparece_nem_fica_guardado() {
        let (_pasta, casa) = casa_temporaria();
        let (dia, pedido) = com_sentenca(&casa);
        let escritor = Escritor::novo(&[INVENTADO, INVENTADO]);
        let resposta = escrever(&dia, pedido, &escritor, "ana").await.unwrap_err();
        assert_eq!(resposta.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let hoje = chrono::Local::now().date_naive();
        assert!(matches!(
            dia.preparar_aviso("s1", hoje).unwrap(),
            Preparo::Escrever(_)
        ));
    }
}
