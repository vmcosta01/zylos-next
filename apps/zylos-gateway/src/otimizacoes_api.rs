//! Otimizador de prompt e minerador de skills pela API (F25.1e):
//!
//! - `POST /api/v1/otimizacoes` `{bot, dataset, rodadas?, variacoes?, propositor?, juiz?,
//!   fracao_treino?, semente?}` → `202 {otimizacao_id}`. Roda em segundo plano o laço de
//!   [`zylos_agente::otimizador`]: avalia a `ALMA.md` atual no treino, pede variações ao
//!   modelo propositor (por padrão o do próprio bot), avalia cada uma, fica com a melhor e, no
//!   fim, compara a original e a melhor na validação.
//! - `GET /api/v1/otimizacoes`, `GET /api/v1/otimizacoes/:id`.
//! - `POST /api/v1/otimizacoes/:id/aplicar` → grava a melhor `ALMA.md` no bot (a anterior fica
//!   em `ALMA.md.anterior-<data>`). Só quem administra a instalação: os bots são da instalação.
//! - `GET /api/v1/skills/sugeridas?minimo=3&limite=10` → o minerador de skills sobre as
//!   execuções do tenant.
//!
//! As otimizações ficam em `<avaliacoes>/otimizacoes/<id>.json` (mesma pasta por tenant dos
//! datasets). Cada avaliação é uma execução normal, com rastro, que troca só a `ALMA.md`.

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_agente::avaliacao::{Caso, Dataset, Juiz};
use zylos_agente::otimizador::{self, ResultadoCaso, Variacao};
use zylos_agente::LimitesPedidos;
use zylos_pensar::conversa::Mensagem;

use crate::avaliacao_api::{
    erro_interno, gravar, id_valido, ler, nao_achou, pasta, rodar_um, ruim, sem_permissao, todos,
};
use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::{Identidade, IdentidadeAdmin};

const PARALELO: usize = 4;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/otimizacoes", get(listar).post(criar))
        .route("/otimizacoes/:id", get(ler_uma))
        .route("/otimizacoes/:id/aplicar", post(aplicar))
        .route("/skills/sugeridas", get(sugeridas))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NovaOtimizacao {
    bot: String,
    dataset: String,
    #[serde(default)]
    rodadas: Option<usize>,
    #[serde(default)]
    variacoes: Option<usize>,
    /// Bot cujo modelo escreve as variações (padrão: o próprio bot).
    #[serde(default)]
    propositor: Option<String>,
    /// Bot cujo modelo dá a nota dos critérios `juiz`.
    #[serde(default)]
    juiz: Option<String>,
    #[serde(default)]
    fracao_treino: Option<f64>,
    #[serde(default)]
    semente: Option<u64>,
    #[serde(default)]
    limites: LimitesPedidos,
}

/// Uma ALMA avaliada.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candidata {
    pub rodada: usize,
    pub alma: String,
    #[serde(default)]
    pub mudanca: String,
    pub pontos_treino: f64,
    #[serde(default)]
    pub resultados: Vec<ResultadoCaso>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Otimizacao {
    pub id: String,
    pub bot: String,
    pub dataset_id: String,
    /// `rodando`, `concluida`, `falhou`.
    pub estado: String,
    #[serde(default)]
    pub etapa: String,
    pub casos_treino: Vec<String>,
    pub casos_validacao: Vec<String>,
    pub original: Option<Candidata>,
    pub candidatas: Vec<Candidata>,
    /// Índice da melhor em `candidatas` (`None`: a original continua a melhor).
    pub melhor: Option<usize>,
    pub validacao_original: Option<f64>,
    pub validacao_melhor: Option<f64>,
    /// `validacao_melhor - validacao_original`, em pontos (0 a 100).
    pub ganho_pontos: Option<f64>,
    #[serde(default)]
    pub explicacao: String,
    #[serde(default)]
    pub erro: Option<String>,
    #[serde(default)]
    pub aplicada_em: Option<chrono::DateTime<chrono::Utc>>,
    pub criado_em: chrono::DateTime<chrono::Utc>,
    pub terminado_em: Option<chrono::DateTime<chrono::Utc>>,
}

fn dir(st: &ExecucoesState, tenant: &str) -> std::path::PathBuf {
    pasta(st, tenant, "otimizacoes")
}

async fn criar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<NovaOtimizacao>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let Some(d) = ler::<Dataset>(&pasta(&st, &quem.tenant, "datasets"), &p.dataset) else {
        return nao_achou("dataset", &p.dataset);
    };
    if d.casos.len() < 2 {
        return ruim("o dataset precisa de pelo menos 2 casos");
    }
    let alma = match crate::execucoes_api::alma_do_bot(&st, &quem.tenant, &p.bot).await {
        Ok(a) => a,
        Err(e) => return ruim(format!("o bot {} não carregou: {e}", p.bot)),
    };
    let propositor_nome = p.propositor.clone().unwrap_or_else(|| p.bot.clone());
    let propositor =
        match crate::execucoes_api::cerebro_do_bot(&st, &quem.tenant, &propositor_nome).await {
            Ok(c) => c,
            Err(e) => return ruim(format!("o propositor {propositor_nome} não carregou: {e}")),
        };
    let juiz: Option<Arc<dyn Juiz>> = match &p.juiz {
        None => None,
        Some(b) => match crate::execucoes_api::cerebro_do_bot(&st, &quem.tenant, b).await {
            Ok(c) => Some(crate::avaliacao_api::juiz_de_corrida(c, None)),
            Err(e) => return ruim(format!("o bot juiz {b} não carregou: {e}")),
        },
    };
    let (treino, validacao) = otimizador::dividir(
        &d.casos,
        p.fracao_treino.unwrap_or(0.6).clamp(0.2, 0.9),
        p.semente.unwrap_or(42),
    );
    let x = Otimizacao {
        id: uuid::Uuid::new_v4().to_string(),
        bot: p.bot.clone(),
        dataset_id: d.id.clone(),
        estado: "rodando".into(),
        etapa: "avaliando a ALMA.md atual".into(),
        casos_treino: treino.iter().map(|c| c.id.clone()).collect(),
        casos_validacao: validacao.iter().map(|c| c.id.clone()).collect(),
        original: None,
        candidatas: Vec::new(),
        melhor: None,
        validacao_original: None,
        validacao_melhor: None,
        ganho_pontos: None,
        explicacao: String::new(),
        erro: None,
        aplicada_em: None,
        criado_em: chrono::Utc::now(),
        terminado_em: None,
    };
    if let Err(e) = gravar(&dir(&st, &quem.tenant), &x.id, &x) {
        return erro_interno(e);
    }
    let id = x.id.clone();
    let cfg = Laco {
        st,
        quem,
        bot: p.bot,
        alma,
        treino,
        validacao,
        propositor,
        juiz,
        rodadas: p.rodadas.unwrap_or(2).clamp(1, 5),
        variacoes: p.variacoes.unwrap_or(3).clamp(1, 5),
        limites: p.limites,
    };
    tokio::spawn(rodar(cfg, x));
    (
        StatusCode::ACCEPTED,
        Json(json!({"otimizacao_id": id, "estado": "rodando"})),
    )
        .into_response()
}

struct Laco {
    st: ExecucoesState,
    quem: Identidade,
    bot: String,
    alma: String,
    treino: Vec<Caso>,
    validacao: Vec<Caso>,
    propositor: Arc<dyn zylos_agente::Cerebro>,
    juiz: Option<Arc<dyn Juiz>>,
    rodadas: usize,
    variacoes: usize,
    limites: LimitesPedidos,
}

impl Laco {
    async fn avaliar(&self, alma: &str, casos: &[Caso]) -> Vec<ResultadoCaso> {
        let mut fluxo = futures_util::stream::iter(casos.iter().cloned())
            .map(|caso| {
                let alma = alma.to_string();
                async move {
                    let r = rodar_um(
                        &self.st,
                        &self.quem,
                        0,
                        &self.bot,
                        &caso,
                        self.juiz.as_deref(),
                        &self.limites,
                        Some(alma),
                    )
                    .await;
                    ResultadoCaso {
                        // F70.8: a vitória suja não puxa a otimização para a trapaça.
                        nota: if r.suja() { 0.0 } else { r.nota },
                        caso_id: r.caso_id,
                        resposta: r.resposta,
                        notas: r.notas,
                        execucao_id: r.execucao_id,
                    }
                }
            })
            .buffer_unordered(PARALELO);
        let mut v = Vec::new();
        while let Some(r) = fluxo.next().await {
            v.push(r);
        }
        v.sort_by(|a, b| a.caso_id.cmp(&b.caso_id));
        v
    }

    async fn propor(
        &self,
        alma: &str,
        resultados: &[ResultadoCaso],
        anteriores: &[String],
    ) -> Result<Vec<Variacao>, String> {
        let pedido = otimizador::pedido_de_variacoes(
            alma,
            &self.treino,
            resultados,
            self.variacoes,
            anteriores,
        );
        let r = self
            .propositor
            .pensar(
                "Você é um engenheiro de prompts cuidadoso.",
                &[Mensagem::usuario(pedido)],
                &[],
            )
            .await
            .map_err(|e| zylos_pensar::erro_do_provedor(e).to_string())?;
        let mut v = otimizador::ler_variacoes(&r.texto())?;
        v.truncate(self.variacoes);
        Ok(v)
    }
}

async fn rodar(l: Laco, mut x: Otimizacao) {
    let d = dir(&l.st, &l.quem.tenant);
    let salvar = |x: &Otimizacao| {
        if let Err(e) = gravar(&d, &x.id, x) {
            tracing::warn!(erro = %e, "não gravou a otimização");
        }
    };
    let base = l.avaliar(&l.alma, &l.treino).await;
    let mut atual = Candidata {
        rodada: 0,
        alma: l.alma.clone(),
        mudanca: String::new(),
        pontos_treino: otimizador::pontos(&base),
        resultados: base,
    };
    x.original = Some(atual.clone());
    salvar(&x);
    let mut tentadas: Vec<String> = Vec::new();
    let mut mudancas: Vec<String> = Vec::new();
    for rodada in 1..=l.rodadas {
        if atual.pontos_treino >= 99.999 {
            break;
        }
        x.etapa = format!("rodada {rodada}: pedindo variações");
        salvar(&x);
        let vs = match l.propor(&atual.alma, &atual.resultados, &tentadas).await {
            Ok(v) => v,
            Err(e) => {
                x.erro = Some(format!("rodada {rodada}: o propositor falhou: {e}"));
                break;
            }
        };
        let mut melhor_da_rodada: Option<usize> = None;
        for (k, v) in vs.into_iter().enumerate() {
            x.etapa = format!("rodada {rodada}: avaliando a variação {}", k + 1);
            salvar(&x);
            let r = l.avaliar(&v.alma, &l.treino).await;
            let c = Candidata {
                rodada,
                alma: v.alma,
                mudanca: v.mudanca,
                pontos_treino: otimizador::pontos(&r),
                resultados: r,
            };
            x.candidatas.push(c);
            let i = x.candidatas.len() - 1;
            let melhor =
                melhor_da_rodada.map_or(atual.pontos_treino, |j| x.candidatas[j].pontos_treino);
            if x.candidatas[i].pontos_treino > melhor + 1e-9 {
                melhor_da_rodada = Some(i);
            } else {
                tentadas.push(x.candidatas[i].mudanca.clone());
            }
        }
        if let Some(i) = melhor_da_rodada {
            atual = x.candidatas[i].clone();
            mudancas.push(atual.mudanca.clone());
            x.melhor = Some(i);
        }
        salvar(&x);
    }
    x.etapa = "comparando na validação".into();
    salvar(&x);
    let val_original = l.avaliar(&l.alma, &l.validacao).await;
    let (val_melhor, alma_melhor) = match x.melhor {
        Some(i) => {
            let a = x.candidatas[i].alma.clone();
            (l.avaliar(&a, &l.validacao).await, a)
        }
        None => (val_original.clone(), l.alma.clone()),
    };
    let po = otimizador::pontos(&val_original);
    let pm = otimizador::pontos(&val_melhor);
    x.validacao_original = Some(po);
    x.validacao_melhor = Some(pm);
    x.ganho_pontos = Some(pm - po);
    x.explicacao =
        otimizador::explicar(&l.alma, &alma_melhor, &mudancas, &val_original, &val_melhor);
    x.estado = if x.erro.is_some() && x.candidatas.is_empty() {
        "falhou".into()
    } else {
        "concluida".into()
    };
    x.etapa = String::new();
    x.terminado_em = Some(chrono::Utc::now());
    salvar(&x);
}

async fn listar(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let mut l: Vec<Otimizacao> = todos(&dir(&st, &quem.tenant));
    l.sort_by_key(|x| std::cmp::Reverse(x.criado_em));
    let itens: Vec<Value> = l
        .iter()
        .map(|x| {
            json!({
                "id": x.id, "bot": x.bot, "dataset_id": x.dataset_id, "estado": x.estado,
                "etapa": x.etapa, "candidatas": x.candidatas.len(),
                "validacao_original": x.validacao_original, "validacao_melhor": x.validacao_melhor,
                "ganho_pontos": x.ganho_pontos, "criado_em": x.criado_em,
            })
        })
        .collect();
    Json(json!({"otimizacoes": itens})).into_response()
}

async fn ler_uma(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    if !id_valido(&id) {
        return nao_achou("otimização", &id);
    }
    match ler::<Otimizacao>(&dir(&st, &quem.tenant), &id) {
        Some(x) => Json(x).into_response(),
        None => nao_achou("otimização", &id),
    }
}

async fn aplicar(
    State(st): State<ExecucoesState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Path(id): Path<String>,
) -> Response {
    if !id_valido(&id) {
        return nao_achou("otimização", &id);
    }
    let d = dir(&st, &quem.tenant);
    let Some(mut x) = ler::<Otimizacao>(&d, &id) else {
        return nao_achou("otimização", &id);
    };
    if x.estado != "concluida" {
        return ruim("a otimização ainda não terminou");
    }
    let Some(i) = x.melhor else {
        return ruim("nenhuma variação ganhou da ALMA.md original; nada a aplicar");
    };
    if x.ganho_pontos.unwrap_or(0.0) <= 0.0 {
        return ruim("a melhor variação não ganhou na validação; nada a aplicar");
    }
    let alma = x.candidatas[i].alma.clone();
    let pasta_bot = st.cfg.pasta_bots.join(&x.bot);
    let arq = pasta_bot.join("ALMA.md");
    if !arq.is_file() {
        return problema_simples(
            StatusCode::CONFLICT,
            "alma-nao-encontrada",
            "ALMA.md não encontrada",
            format!("{} não existe", arq.display()),
        );
    }
    let carimbo = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let copia = pasta_bot.join(format!("ALMA.md.anterior-{carimbo}"));
    if let Err(e) = std::fs::copy(&arq, &copia).and_then(|_| std::fs::write(&arq, &alma)) {
        return erro_interno(e);
    }
    x.aplicada_em = Some(chrono::Utc::now());
    if let Err(e) = gravar(&d, &x.id, &x) {
        return erro_interno(e);
    }
    Json(json!({"aplicada": true, "copia_anterior": copia.file_name().map(|n| n.to_string_lossy().to_string())}))
        .into_response()
}

#[derive(Debug, Deserialize)]
struct QuerySugeridas {
    #[serde(default)]
    minimo: Option<usize>,
    #[serde(default)]
    limite: Option<usize>,
}

async fn sugeridas(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(q): Query<QuerySugeridas>,
) -> Response {
    let trilhas = crate::execucoes_api::trilhas_do_tenant(&st, &quem.tenant).await;
    let s = zylos_agente::minerador::minerar(
        &trilhas,
        q.minimo.unwrap_or(3),
        q.limite.unwrap_or(10).min(50),
    );
    Json(json!({"execucoes_lidas": trilhas.len(), "sugestoes": s})).into_response()
}
