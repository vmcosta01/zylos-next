//! A revisão de saúde das páginas (F89.9), ligada às fontes, ao modelo e às rotas.
//!
//! Uma vez por semana, mesmo com a escrita desligada: a revisão não usa modelo. A procura por
//! fatos que se contradizem usa o bot da escrita, dentro do teto dela, e só com ela ligada.
//!
//! - `GET /api/v1/cerebro/saude`: a última revisão e as dúvidas em aberto.
//! - `POST /api/v1/cerebro/saude/revisar`: revisa agora.
//! - `POST /api/v1/cerebro/saude/:chave/resolver`: faz o conserto sugerido. Devolve o número da
//!   mudança, para desfazer.
//! - `POST /api/v1/cerebro/saude/:chave/certo`: não é defeito, e não aparece mais.

use zylos_cerebro::escritor::saude::{ler_pares, Juiz, Laudo, Originais, Original, Parecer};

use super::*;

const A_CADA_DIAS: i64 = 7;
const SAIDA_DO_JUIZ: u64 = 1_000;

struct DoGateway<'a> {
    e: &'a Escrita,
    tenant: &'a str,
}

impl Originais for DoGateway<'_> {
    fn ler(&self, origem: &str) -> Result<Original, Erro> {
        let Some((tipo, resto)) = origem.split_once('/') else {
            return Ok(Original::NaoSei);
        };
        let texto = match tipo {
            "nota" => match self.e.st.areas.cadernos.do_tenant(self.tenant)?.ler(resto) {
                Ok(p) => Some(p.corpo),
                Err(Erro::NaoExiste(_)) => None,
                Err(e) => return Err(e),
            },
            "documento" => {
                let Some((colecao, nome)) = resto.split_once('/') else {
                    return Ok(Original::NaoSei);
                };
                let indice = self.e.st.areas.documentos.indice(self.tenant);
                let texto = indice
                    .and_then(|i| texto_do_documento(&i, colecao, nome))
                    .map_err(Erro::Invalido)?;
                Some(texto).filter(|t| !t.is_empty())
            }
            "conversa" if self.tenant == TENANT_LOCAL => {
                match do_que_a_pessoa_disse(&self.e.threads, resto) {
                    Ok(dela) => Some(juntas(&dela)),
                    Err(crate::threads_api::ThreadsError::NotFound) => None,
                    Err(e) => return Err(Erro::Invalido(format!("conversas: {e:?}"))),
                }
            }
            _ => return Ok(Original::NaoSei),
        };
        // Com a mesma máscara de quando o fato foi lido.
        Ok(texto.map_or(Original::Sumiu, |t| Original::Texto(mascarar_texto(&t))))
    }
}

#[async_trait]
impl Juiz for PeloModelo {
    fn custo_maximo(&self, pedido: &str) -> f64 {
        self.custo((pedido.len() / 2 + 1_000) as u64, SAIDA_DO_JUIZ)
    }

    async fn julgar(&self, pedido: &str) -> Result<Parecer, Falha> {
        let maximo = Juiz::custo_maximo(self, pedido);
        let (texto, custo_usd) = self.perguntar(SISTEMA, pedido.to_string(), maximo).await?;
        match ler_pares(&texto) {
            Ok(pares) => Ok(Parecer { pares, custo_usd }),
            Err(motivo) => Err(Falha { motivo, custo_usd }),
        }
    }
}

impl Escrita {
    async fn revisar(&self, tenant: &str) -> Result<Laudo, Erro> {
        self.com(tenant, |e, tenant, escritor| {
            escritor.revisar(&DoGateway { e, tenant }, chrono::Local::now().date_naive())
        })
        .await
    }

    /// Revisa se a última revisão tem uma semana.
    pub(super) async fn revisar_na_semana(&self, tenant: &str) -> Result<(), Erro> {
        let laudo = self.com(tenant, |_, _, escritor| escritor.laudo()).await?;
        let limite = chrono::Utc::now() - chrono::Duration::days(A_CADA_DIAS);
        let recente = laudo
            .quando
            .and_then(|q| chrono::DateTime::parse_from_rfc3339(&q).ok())
            .is_some_and(|q| q > limite);
        if !recente {
            let l = self.revisar(tenant).await?;
            tracing::info!(
                paginas = l.paginas,
                consertos = l.consertos,
                duvidas = l.duvidas.len() + l.mais,
                "revisão das páginas do cérebro"
            );
        }
        Ok(())
    }
}

pub(super) fn rotas() -> Router<Escrita> {
    Router::new()
        .route("/cerebro/saude", get(get_saude))
        .route("/cerebro/saude/revisar", post(post_revisar))
        .route("/cerebro/saude/:chave/resolver", post(post_resolver))
        .route("/cerebro/saude/:chave/certo", post(post_certo))
}

async fn get_saude(State(e): State<Escrita>, quem: Identidade) -> Result<Json<Laudo>, Response> {
    e.com(&quem.tenant, |_, _, escritor| escritor.laudo())
        .await
        .map(Json)
        .map_err(do_cerebro)
}

async fn post_revisar(State(e): State<Escrita>, quem: Identidade) -> Result<Json<Laudo>, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    e.revisar(&quem.tenant).await.map(Json).map_err(do_cerebro)
}

async fn post_resolver(
    State(e): State<Escrita>,
    quem: Identidade,
    Path(chave): Path<String>,
) -> Result<Json<Value>, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    let n = e
        .com(&quem.tenant, move |_, _, escritor| {
            escritor.resolver(&chave)
        })
        .await
        .map_err(do_cerebro)?;
    Ok(Json(json!({ "mudanca": n })))
}

async fn post_certo(
    State(e): State<Escrita>,
    quem: Identidade,
    Path(chave): Path<String>,
) -> Result<StatusCode, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    e.com(&quem.tenant, move |_, _, escritor| {
        escritor.esta_certo(&chave)
    })
    .await
    .map_err(do_cerebro)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod testes {
    use super::super::testes::cena;
    use super::*;
    use tower::ServiceExt;
    use zylos_cerebro::cofre::{Autor, Nova};

    #[tokio::test]
    async fn acha_a_origem_de_cada_lugar() {
        let d = tempfile::tempdir().unwrap();
        let e = cena(d.path()).await;
        let conversa = e.threads.proprias(&Identidade::local()).unwrap().remove(0);
        let caderno = e.st.areas.cadernos.do_tenant(TENANT_LOCAL).unwrap();
        let nota = caderno.listar(Some("Alfa")).unwrap().remove(0);
        let ler = |tenant: &str, origem: &str| {
            let g = DoGateway { e: &e, tenant };
            g.ler(origem).unwrap()
        };
        let tem = |origem: &str, pedaco: &str| {
            let o = ler(TENANT_LOCAL, origem);
            assert!(
                matches!(&o, Original::Texto(t) if t.contains(pedaco)),
                "{origem}: {o:?}"
            );
        };
        tem(&format!("nota/{}", nota.id), "reajuste");
        tem("documento/geral/a.pdf", "multa");
        tem(&format!("conversa/{}", conversa.id), "e-mail");
        for sumiu in [
            "nota/nenhuma",
            "documento/geral/z.pdf",
            "documento/outra/a.pdf",
            "conversa/nenhuma",
        ] {
            assert_eq!(ler(TENANT_LOCAL, sumiu), Original::Sumiu, "{sumiu}");
        }
        assert_eq!(ler(TENANT_LOCAL, "web/x"), Original::NaoSei);
        assert_eq!(ler(TENANT_LOCAL, "x"), Original::NaoSei);
        assert_eq!(ler("outro", "conversa/x"), Original::NaoSei);
    }

    #[tokio::test]
    async fn a_revisao_pelas_rotas() {
        let d = tempfile::tempdir().unwrap();
        let e = cena(d.path()).await;
        let caderno = e.st.areas.cadernos.do_tenant(TENANT_LOCAL).unwrap();
        for (autor, tipo, titulo, corpo) in [
            (Autor::Zylos, Tipo::Assunto, "Vazia", ""),
            (
                Autor::Pessoa,
                Tipo::Nota,
                "Recado",
                "Ver [[Reajustte]] e [[Nada]].",
            ),
        ] {
            let nova = Nova {
                autor,
                tipo,
                cliente: Some("Alfa"),
                caderno: "",
                titulo,
                corpo,
            };
            caderno.criar(&nova).unwrap();
        }
        let app = Router::new()
            .nest("/api/v1", super::super::rotas(e.clone()))
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));
        let pedir = |metodo: &str, uri: String| {
            let r = axum::http::Request::builder()
                .method(metodo)
                .uri(format!("/api/v1/cerebro/{uri}"))
                .body(axum::body::Body::empty())
                .unwrap();
            let app = app.clone();
            async move {
                let r = app.oneshot(r).await.unwrap();
                let s = r.status().as_u16();
                let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
                (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
            }
        };
        let (_, v): (_, Value) = pedir("GET", "saude".into()).await;
        assert_eq!(v["quando"], Value::Null);
        e.revisar_na_semana(TENANT_LOCAL).await.unwrap();
        let (_, v) = pedir("GET", "saude".into()).await;
        assert_eq!(
            (&v["consertos"], v["duvidas"].as_array().unwrap().len()),
            (&json!(1), 2)
        );
        // Na mesma semana não roda de novo.
        e.revisar_na_semana(TENANT_LOCAL).await.unwrap();
        assert_eq!(pedir("GET", "saude".into()).await.1["quando"], v["quando"]);

        let (a, b) = (&v["duvidas"][0], &v["duvidas"][1]);
        assert_eq!(a["conserto"]["para"], "Reajuste");
        let rota = |d: &Value, faz: &str| format!("saude/{}/{faz}", d["chave"].as_str().unwrap());
        let (s, r) = pedir("POST", rota(a, "resolver")).await;
        assert!(s == 200 && r["mudanca"].is_i64(), "{r}");
        assert_eq!(pedir("POST", rota(a, "resolver")).await.0, 404);
        // Sem sugestão, só a pessoa acerta.
        assert_eq!(pedir("POST", rota(b, "resolver")).await.0, 422);
        assert_eq!(pedir("POST", rota(b, "certo")).await.0, 204);
        let (_, v) = pedir("POST", "saude/revisar".into()).await;
        assert_eq!((&v["consertos"], &v["duvidas"]), (&json!(0), &json!([])));
        let (_, v) = pedir("GET", "mudancas".into()).await;
        assert_eq!(
            v["mudancas"][0]["consertos"][0]["especie"],
            "ligacao_quebrada"
        );
        assert_eq!(v["mudancas"][1]["apagou"], true);
    }
}
