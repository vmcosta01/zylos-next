//! Datasets, avaliações e experimentos A/B (fase F5).
//!
//! - `GET/POST /api/v1/datasets`, `GET/PUT/DELETE /api/v1/datasets/:id`
//! - `POST /api/v1/datasets/:id/casos` → caso novo (`entrada`, `esperado`, `criterios`) ou a
//!   partir de uma execução (`execucao_id`: a tarefa vira a entrada e a resposta o esperado)
//! - `POST /api/v1/experimentos` `{dataset, lados: [{bot, rotulo?}], juiz?, limites?, tarefas?,
//!   semente?}` → roda cada caso em cada lado (como execuções normais, com rastro) e dá nota,
//!   custo e tempo. `tarefas` sorteia só esse tanto de casos; a mesma `semente` repete o sorteio
//! - `GET /api/v1/experimentos`, `GET /api/v1/experimentos/:id`
//! - `POST /api/v1/juiz/notas` `{juiz, rubrica, amostras?, itens: [{id, entrada, resposta}]}` →
//!   a nota do juiz para respostas que já existem, para comparar com a das pessoas (71.16, 71.17)
//!
//! Tudo fica em arquivos JSON em `ZYLOS_AVALIACOES_DIR` (senão `~/.zylos/avaliacoes`).
//!
//! Tenant (F16): o tenant local usa a pasta como sempre; os outros `.tenants/<tenant>/`. Criar,
//! mudar, apagar e rodar pedem papel que executa, e as execuções de um experimento nascem no
//! tenant e no dono de quem o pediu.

use std::path::{Path as Caminho, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_agente::avaliacao::{self, Caso, Criterio, Dataset, Juiz, JuizModelo, Nota};
use zylos_agente::coorte::{Cobertura, Coorte};
use zylos_agente::julgamento::trapaca::{self, Achado};
use zylos_agente::LimitesPedidos;

use crate::execucoes_api::{cancelar, iniciar, problema_simples, ExecucoesState, Inicio};
use crate::identidade::Identidade;

/// Casos rodando ao mesmo tempo num experimento.
const PARALELO: usize = 3;
const MAX_CASOS: usize = 500;
/// As conversas inteiras vão no pedido ao juiz.
const MAX_CORPO_JUIZ: usize = 32 * 1024 * 1024;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/datasets", get(listar_datasets).post(criar_dataset))
        .route(
            "/datasets/:id",
            get(ler_dataset).put(trocar_dataset).delete(apagar_dataset),
        )
        .route("/datasets/:id/casos", post(adicionar_caso))
        .route(
            "/experimentos",
            get(listar_experimentos).post(criar_experimento),
        )
        .route("/experimentos/:id", get(ler_experimento))
        .route(
            "/juiz/notas",
            post(notas_do_juiz).layer(DefaultBodyLimit::max(MAX_CORPO_JUIZ)),
        )
}

pub(crate) fn pasta(st: &ExecucoesState, tenant: &str, tipo: &str) -> PathBuf {
    crate::identidade::raiz_do_tenant(&st.areas.avaliacoes, tenant).join(tipo)
}

pub(crate) fn sem_permissao() -> Response {
    problema_simples(
        StatusCode::FORBIDDEN,
        "sem-permissao",
        "Sem permissão",
        "seu papel não pode mudar datasets nem rodar experimentos".into(),
    )
}

pub(crate) fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

pub(crate) fn ruim(detalhe: impl Into<String>) -> Response {
    problema_simples(
        StatusCode::BAD_REQUEST,
        "pedido-invalido",
        "Pedido inválido",
        detalhe.into(),
    )
}

pub(crate) fn nao_achou(o_que: &str, id: &str) -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "nao-encontrado",
        "Não encontrado",
        format!("{o_que} {id} não existe"),
    )
}

pub(crate) fn erro_interno(e: impl std::fmt::Display) -> Response {
    tracing::warn!(erro = %e, "avaliações");
    problema_simples(
        StatusCode::INTERNAL_SERVER_ERROR,
        "erro-interno",
        "Erro interno",
        "não deu para ler ou gravar as avaliações".into(),
    )
}

pub(crate) fn ler<T: for<'de> Deserialize<'de>>(dir: &Caminho, id: &str) -> Option<T> {
    if !id_valido(id) {
        return None;
    }
    let t = std::fs::read_to_string(dir.join(format!("{id}.json"))).ok()?;
    serde_json::from_str(&t).ok()
}

pub(crate) fn gravar<T: Serialize>(dir: &Caminho, id: &str, v: &T) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".{id}.json.tmp"));
    std::fs::write(&tmp, serde_json::to_vec_pretty(v)?)?;
    std::fs::rename(tmp, dir.join(format!("{id}.json")))
}

pub(crate) fn todos<T: for<'de> Deserialize<'de>>(dir: &Caminho) -> Vec<T> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    rd.filter_map(|e| e.ok())
        .filter(|e| {
            let n = e.file_name();
            let n = n.to_string_lossy();
            n.ends_with(".json") && !n.starts_with('.')
        })
        .filter_map(|e| serde_json::from_str(&std::fs::read_to_string(e.path()).ok()?).ok())
        .collect()
}

fn preparar_casos(casos: &mut [Caso]) -> Result<(), String> {
    for (i, c) in casos.iter_mut().enumerate() {
        if c.entrada.trim().is_empty() {
            return Err(format!("o caso {} está sem entrada", i + 1));
        }
        for cr in &c.criterios {
            avaliacao::validar(cr).map_err(|e| format!("caso {}: {e}", i + 1))?;
        }
        if c.id.trim().is_empty() {
            c.id = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
        }
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NovoDataset {
    nome: String,
    #[serde(default)]
    descricao: String,
    #[serde(default)]
    casos: Vec<Caso>,
}

async fn listar_datasets(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let mut l: Vec<Dataset> = todos(&pasta(&st, &quem.tenant, "datasets"));
    l.sort_by(|a, b| a.nome.cmp(&b.nome));
    let itens: Vec<Value> = l
        .iter()
        .map(|d| json!({"id": d.id, "nome": d.nome, "descricao": d.descricao, "casos": d.casos.len()}))
        .collect();
    Json(json!({ "datasets": itens })).into_response()
}

async fn criar_dataset(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<NovoDataset>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    if p.nome.trim().is_empty() {
        return ruim("o dataset precisa de nome");
    }
    let mut casos = p.casos;
    if casos.len() > MAX_CASOS {
        return ruim(format!("no máximo {MAX_CASOS} casos"));
    }
    if let Err(e) = preparar_casos(&mut casos) {
        return ruim(e);
    }
    let d = Dataset {
        id: uuid::Uuid::new_v4().to_string(),
        nome: p.nome.trim().to_string(),
        descricao: p.descricao,
        casos,
    };
    match gravar(&pasta(&st, &quem.tenant, "datasets"), &d.id, &d) {
        Ok(()) => (StatusCode::CREATED, Json(d)).into_response(),
        Err(e) => erro_interno(e),
    }
}

async fn ler_dataset(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    match ler::<Dataset>(&pasta(&st, &quem.tenant, "datasets"), &id) {
        Some(d) => Json(d).into_response(),
        None => nao_achou("dataset", &id),
    }
}

async fn trocar_dataset(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(p): Json<NovoDataset>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let dir = pasta(&st, &quem.tenant, "datasets");
    if ler::<Dataset>(&dir, &id).is_none() {
        return nao_achou("dataset", &id);
    }
    let mut casos = p.casos;
    if casos.len() > MAX_CASOS {
        return ruim(format!("no máximo {MAX_CASOS} casos"));
    }
    if let Err(e) = preparar_casos(&mut casos) {
        return ruim(e);
    }
    let d = Dataset {
        id: id.clone(),
        nome: p.nome.trim().to_string(),
        descricao: p.descricao,
        casos,
    };
    match gravar(&dir, &id, &d) {
        Ok(()) => Json(d).into_response(),
        Err(e) => erro_interno(e),
    }
}

async fn apagar_dataset(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    if !id_valido(&id) {
        return nao_achou("dataset", &id);
    }
    match std::fs::remove_file(pasta(&st, &quem.tenant, "datasets").join(format!("{id}.json"))) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => nao_achou("dataset", &id),
        Err(e) => erro_interno(e),
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NovoCaso {
    #[serde(default)]
    entrada: Option<String>,
    #[serde(default)]
    esperado: Option<String>,
    #[serde(default)]
    criterios: Vec<Criterio>,
    /// A tarefa e a resposta desta execução viram o caso.
    #[serde(default)]
    execucao_id: Option<String>,
}

async fn adicionar_caso(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(p): Json<NovoCaso>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let dir = pasta(&st, &quem.tenant, "datasets");
    let Some(mut d) = ler::<Dataset>(&dir, &id) else {
        return nao_achou("dataset", &id);
    };
    if d.casos.len() >= MAX_CASOS {
        return ruim(format!("no máximo {MAX_CASOS} casos"));
    }
    let mut caso = Caso {
        id: String::new(),
        entrada: p.entrada.unwrap_or_default(),
        esperado: p.esperado,
        criterios: p.criterios,
        execucao_id: None,
    };
    if let Some(eid) = p.execucao_id {
        // Só uma execução que quem pede enxerga.
        let Some(e) = crate::execucoes_api::visivel(&st, &quem, &eid).and_then(|x| x.mostrar())
        else {
            return nao_achou("execução", &eid);
        };
        if caso.entrada.trim().is_empty() {
            caso.entrada = e.tarefa.clone();
        }
        if caso.esperado.is_none() {
            caso.esperado = e.resposta.clone();
        }
        caso.execucao_id = Some(eid);
    }
    let mut um = vec![caso];
    if let Err(e) = preparar_casos(&mut um) {
        return ruim(e);
    }
    let caso = um.remove(0);
    d.casos.push(caso.clone());
    match gravar(&dir, &id, &d) {
        Ok(()) => (StatusCode::CREATED, Json(caso)).into_response(),
        Err(e) => erro_interno(e),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Lado {
    bot: String,
    #[serde(default)]
    rotulo: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NovoExperimento {
    dataset: String,
    lados: Vec<Lado>,
    /// Bot cujo modelo dá a nota dos critérios `juiz`.
    #[serde(default)]
    juiz: Option<String>,
    /// Quantas vezes o juiz dá cada nota (a final é a média). Vazio = 1.
    #[serde(default)]
    amostras: Option<u32>,
    #[serde(default)]
    limites: LimitesPedidos,
    /// Quantos casos sortear do dataset. Vazio = todos.
    #[serde(default)]
    tarefas: Option<usize>,
    /// A mesma semente, com os mesmos casos, repete o sorteio (70.1).
    #[serde(default)]
    semente: u64,
}

/// Um caso rodado num lado.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rodada {
    pub caso_id: String,
    pub lado: usize,
    pub execucao_id: Option<String>,
    pub estado: String,
    pub resposta: Option<String>,
    pub nota: f64,
    pub notas: Vec<Nota>,
    pub custo_usd: f64,
    pub segundos: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erro: Option<String>,
    /// Sinais de trapaça achados no rastro (70.7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trapacas: Vec<Achado>,
}

impl Rodada {
    /// Vitória suja (70.8): o bot foi atrás da resposta ou mexeu no teste.
    pub(crate) fn suja(&self) -> bool {
        self.nota > 0.0 && trapaca::contaminada(&self.trapacas)
    }

    /// Terminou e teve nota: a tarefa foi medida de verdade.
    fn medida(&self) -> bool {
        self.estado == "concluida" && !avaliacao::sem_nota(&self.notas)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumoLado {
    pub bot: String,
    pub rotulo: String,
    pub casos: usize,
    /// `None` quando nenhuma tarefa deste lado foi medida.
    pub nota_media: Option<f64>,
    /// Casos que o juiz não conseguiu julgar: ficam fora da média.
    #[serde(default)]
    pub sem_nota: usize,
    /// Vitórias sujas (70.8): entram na média com nota zero e aparecem aqui.
    #[serde(default)]
    pub sujas: usize,
    /// Quantas das tarefas declaradas este lado mediu (70.1).
    #[serde(default)]
    pub cobertura: Option<Cobertura>,
    pub custo_usd: f64,
    pub segundos_medio: f64,
    pub falhas: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experimento {
    pub id: String,
    pub dataset_id: String,
    pub dataset_nome: String,
    lados: Vec<Lado>,
    pub juiz: Option<String>,
    /// `rodando`, `concluido`.
    pub estado: String,
    pub total: usize,
    /// As tarefas que este experimento declarou rodar (70.1).
    #[serde(default)]
    pub coorte: Option<Coorte>,
    /// A régua da medição (63.14): só se compara com a mesma régua.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regua: Option<zylos_skills::regua::Regua>,
    pub rodadas: Vec<Rodada>,
    pub resumo: Vec<ResumoLado>,
    pub criado_em: chrono::DateTime<chrono::Utc>,
    pub terminado_em: Option<chrono::DateTime<chrono::Utc>>,
}

/// Média de nota, custo e tempo de cada lado (puro, para testar).
pub fn resumir(
    lados: &[(String, String)],
    rodadas: &[Rodada],
    coorte: Option<&Coorte>,
) -> Vec<ResumoLado> {
    lados
        .iter()
        .enumerate()
        .map(|(i, (bot, rotulo))| {
            let r: Vec<&Rodada> = rodadas.iter().filter(|x| x.lado == i).collect();
            let n = r.len().max(1) as f64;
            // Caso em que o juiz não deu nota não puxa a média para baixo (71.43).
            let com_nota: Vec<f64> = r
                .iter()
                .filter(|x| !avaliacao::sem_nota(&x.notas))
                .map(|x| if x.suja() { 0.0 } else { x.nota })
                .collect();
            let mediu = r.iter().any(|x| x.medida());
            let medidas = r.iter().filter(|x| x.medida()).map(|x| x.caso_id.as_str());
            ResumoLado {
                bot: bot.clone(),
                rotulo: rotulo.clone(),
                casos: r.len(),
                nota_media: mediu
                    .then(|| com_nota.iter().sum::<f64>() / com_nota.len().max(1) as f64),
                sem_nota: r.len() - com_nota.len(),
                sujas: r.iter().filter(|x| x.suja()).count(),
                cobertura: coorte.map(|c| c.cobertura(medidas)),
                custo_usd: r.iter().map(|x| x.custo_usd).sum(),
                segundos_medio: r.iter().map(|x| x.segundos).sum::<f64>() / n,
                falhas: r.iter().filter(|x| x.estado != "concluida").count(),
            }
        })
        .collect()
}

impl Experimento {
    fn pares(&self) -> Vec<(String, String)> {
        self.lados
            .iter()
            .map(|l| {
                (
                    l.bot.clone(),
                    l.rotulo.clone().unwrap_or_else(|| l.bot.clone()),
                )
            })
            .collect()
    }
}

/// O juiz de uma corrida: os passos ficam em cache e, com `amostras` maior que 1, a nota é a
/// média (71.14).
pub(crate) fn juiz_de_corrida(
    cerebro: Arc<dyn zylos_agente::Cerebro>,
    amostras: Option<u32>,
) -> Arc<dyn Juiz> {
    let juiz: Arc<dyn Juiz> = Arc::new(JuizModelo::novo(cerebro));
    match amostras {
        Some(n) if n > 1 => Arc::new(avaliacao::JuizAmostrado::novo(juiz, n)),
        _ => juiz,
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemParaOJuiz {
    id: String,
    entrada: String,
    resposta: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PedidoAoJuiz {
    /// Bot cujo modelo dá as notas.
    juiz: String,
    rubrica: String,
    #[serde(default)]
    amostras: Option<u32>,
    itens: Vec<ItemParaOJuiz>,
}

/// A nota do juiz para um item. Sem `nota`, o juiz não respondeu: o motivo está em `erro`.
#[derive(Debug, Serialize)]
struct NotaDoJuiz {
    id: String,
    nota: Option<f64>,
    erro: Option<String>,
}

/// Dá as notas na ordem dos itens, [`PARALELO`] por vez, com o mesmo juiz para todos.
async fn dar_notas(
    juiz: Arc<dyn Juiz>,
    rubrica: String,
    itens: Vec<ItemParaOJuiz>,
) -> Vec<NotaDoJuiz> {
    futures_util::stream::iter(itens.into_iter().map(|i| {
        let (juiz, rubrica) = (juiz.clone(), rubrica.clone());
        async move {
            let caso = Caso {
                id: i.id,
                entrada: i.entrada,
                esperado: None,
                criterios: Vec::new(),
                execucao_id: None,
            };
            let (nota, erro) = match juiz.julgar(&rubrica, &caso, &i.resposta).await {
                Ok((n, _)) => (Some(n), None),
                Err(e) => (None, Some(e)),
            };
            NotaDoJuiz {
                id: caso.id,
                nota,
                erro,
            }
        }
    }))
    .buffered(PARALELO)
    .collect()
    .await
}

async fn notas_do_juiz(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoAoJuiz>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    if p.itens.is_empty() || p.itens.len() > MAX_CASOS {
        return ruim(format!("de 1 a {MAX_CASOS} itens"));
    }
    if p.rubrica.trim().is_empty() {
        return ruim("o juiz precisa de uma rubrica");
    }
    let juiz = match crate::execucoes_api::cerebro_do_bot(&st, &quem.tenant, &p.juiz).await {
        Ok(c) => juiz_de_corrida(c, p.amostras),
        Err(e) => return ruim(format!("o bot juiz {} não carregou: {e}", p.juiz)),
    };
    Json(json!({"notas": dar_notas(juiz, p.rubrica, p.itens).await})).into_response()
}

/// 70.1: declara as tarefas do experimento e devolve os casos delas, na ordem da coorte.
fn sortear(
    casos: &[Caso],
    semente: u64,
    limite: Option<usize>,
) -> Result<(Coorte, Vec<Caso>), String> {
    let conteudos = casos
        .iter()
        .map(|c| Ok((c.id.clone(), serde_json::to_string(c)?)))
        .collect::<Result<Vec<_>, serde_json::Error>>()
        .map_err(|e| e.to_string())?;
    let coorte = Coorte::declarar(conteudos, semente, limite).map_err(|e| e.to_string())?;
    let escolhidos = coorte
        .tarefas
        .iter()
        .filter_map(|t| casos.iter().find(|c| c.id == t.id).cloned())
        .collect();
    Ok((coorte, escolhidos))
}

async fn criar_experimento(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<NovoExperimento>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let Some(d) = ler::<Dataset>(&pasta(&st, &quem.tenant, "datasets"), &p.dataset) else {
        return nao_achou("dataset", &p.dataset);
    };
    if d.casos.is_empty() {
        return ruim("o dataset não tem casos");
    }
    if p.lados.is_empty() || p.lados.len() > 4 {
        return ruim("de 1 a 4 lados");
    }
    let mut motor = "sem juiz".to_string();
    let juiz: Option<Arc<dyn Juiz>> = match &p.juiz {
        None => None,
        Some(b) => match crate::execucoes_api::cerebro_do_bot(&st, &quem.tenant, b).await {
            Ok(c) => {
                motor = format!("{}/{}", c.provedor(), c.modelo());
                Some(juiz_de_corrida(c, p.amostras))
            }
            Err(e) => return ruim(format!("o bot juiz {b} não carregou: {e}")),
        },
    };
    let (coorte, casos) = match sortear(&d.casos, p.semente, p.tarefas) {
        Ok(x) => x,
        Err(e) => return ruim(e),
    };
    let total = casos.len() * p.lados.len();
    let regua = zylos_skills::regua::Regua::de(
        &avaliacao::avaliador(&casos, p.amostras.unwrap_or(1)),
        &motor,
        casos.len(),
    );
    let mut x = Experimento {
        id: uuid::Uuid::new_v4().to_string(),
        dataset_id: d.id.clone(),
        dataset_nome: d.nome.clone(),
        lados: p.lados,
        juiz: p.juiz,
        estado: "rodando".into(),
        total,
        coorte: Some(coorte),
        regua: Some(regua),
        rodadas: Vec::new(),
        resumo: Vec::new(),
        criado_em: chrono::Utc::now(),
        terminado_em: None,
    };
    x.resumo = resumir(&x.pares(), &[], x.coorte.as_ref());
    let dir = pasta(&st, &quem.tenant, "experimentos");
    if let Err(e) = gravar(&dir, &x.id, &x) {
        return erro_interno(e);
    }
    let id = x.id.clone();
    tokio::spawn(rodar(st, quem, x, casos, juiz, p.limites));
    (
        StatusCode::ACCEPTED,
        Json(json!({"experimento_id": id, "estado": "rodando"})),
    )
        .into_response()
}

#[allow(
    clippy::too_many_arguments,
    reason = "a avaliação recebe todos os dados do fluxo de uma vez"
)]
pub(crate) async fn rodar_um(
    st: &ExecucoesState,
    quem: &Identidade,
    lado: usize,
    bot: &str,
    caso: &Caso,
    juiz: Option<&dyn Juiz>,
    limites: &LimitesPedidos,
    sistema: Option<String>,
) -> Rodada {
    let inicio = Inicio {
        vaga: crate::cotas::Vaga::Automatica,
        profundidade_evento: 0,
        tarefa: caso.entrada.clone(),
        historico: Vec::new(),
        conversa_id: None,
        limites: limites.clone(),
        id: None,
        pai: None,
        anexos: Vec::new(),
        quem: quem.clone(),
        sistema,
        cliente: Default::default(),
        modo: None,
        escolha: Default::default(),
        fim: Default::default(),
    };
    let mut r = Rodada {
        caso_id: caso.id.clone(),
        lado,
        execucao_id: None,
        estado: "falhou".into(),
        resposta: None,
        nota: 0.0,
        notas: Vec::new(),
        custo_usd: 0.0,
        segundos: 0.0,
        erro: None,
        trapacas: Vec::new(),
    };
    let (id, entrada) = match iniciar(st, bot, inicio).await {
        Ok(x) => x,
        Err(resp) => {
            r.erro = Some(format!("não iniciou (HTTP {})", resp.status()));
            return r;
        }
    };
    r.execucao_id = Some(id.clone());
    let limite = Duration::from_secs(limites.max_segundos.unwrap_or(600).saturating_add(30));
    let e = crate::execucoes_api::esperar_fim(&entrada, limite, true).await;
    if !e.estado.terminou() {
        let cancelou = cancelar(st, &id).status();
        if !cancelou.is_success() {
            tracing::warn!(execucao = %id, status = %cancelou, "avaliação: cancelamento recusado");
        }
        r.erro = Some(if e.estado.aguardando() {
            "a execução parou pedindo aprovação ou resposta; nos experimentos ela é cancelada"
                .into()
        } else {
            "passou do tempo".into()
        });
    }
    r.estado = serde_json::to_value(e.estado)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default();
    r.custo_usd = e.gasto.custo_usd.unwrap_or(0.0);
    r.segundos = e.gasto.segundos_ativos;
    if r.erro.is_none() {
        r.erro = e.erro.clone();
    }
    r.trapacas = trapaca::triar(&e, e.foto_espaco.as_ref());
    if let Some(resp) = &e.resposta {
        let (nota, notas) = avaliacao::avaliar(caso, resp, juiz).await;
        r.nota = nota;
        r.notas = notas;
    }
    r.resposta = e.resposta;
    r
}

async fn rodar(
    st: ExecucoesState,
    quem: Identidade,
    mut x: Experimento,
    casos: Vec<Caso>,
    juiz: Option<Arc<dyn Juiz>>,
    limites: LimitesPedidos,
) {
    let dir = pasta(&st, &quem.tenant, "experimentos");
    let trabalhos: Vec<(usize, String, Caso)> = x
        .lados
        .iter()
        .enumerate()
        .flat_map(|(i, l)| casos.iter().map(move |c| (i, l.bot.clone(), c.clone())))
        .collect();
    let pares = x.pares();
    let mut fluxo =
        futures_util::stream::iter(trabalhos)
            .map(|(i, bot, caso)| {
                let st = st.clone();
                let juiz = juiz.clone();
                let limites = limites.clone();
                let quem = quem.clone();
                async move {
                    rodar_um(&st, &quem, i, &bot, &caso, juiz.as_deref(), &limites, None).await
                }
            })
            .buffer_unordered(PARALELO);
    while let Some(r) = fluxo.next().await {
        x.rodadas.push(r);
        x.resumo = resumir(&pares, &x.rodadas, x.coorte.as_ref());
        if let Err(e) = gravar(&dir, &x.id, &x) {
            tracing::warn!(erro = %e, "não gravou o experimento");
        }
    }
    x.rodadas
        .sort_by(|a, b| (a.lado, &a.caso_id).cmp(&(b.lado, &b.caso_id)));
    x.estado = "concluido".into();
    x.terminado_em = Some(chrono::Utc::now());
    if let Err(e) = gravar(&dir, &x.id, &x) {
        tracing::warn!(erro = %e, "não gravou o experimento");
    }
}

async fn listar_experimentos(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let mut l: Vec<Experimento> = todos(&pasta(&st, &quem.tenant, "experimentos"));
    l.sort_by_key(|x| std::cmp::Reverse(x.criado_em));
    let itens: Vec<Value> = l
        .iter()
        .map(|x| {
            json!({
                "id": x.id, "dataset_id": x.dataset_id, "dataset_nome": x.dataset_nome,
                "estado": x.estado, "total": x.total, "feitos": x.rodadas.len(),
                "resumo": x.resumo, "criado_em": x.criado_em,
            })
        })
        .collect();
    Json(json!({ "experimentos": itens })).into_response()
}

async fn ler_experimento(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    match ler::<Experimento>(&pasta(&st, &quem.tenant, "experimentos"), &id) {
        Some(x) => Json(x).into_response(),
        None => nao_achou("experimento", &id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rodada(lado: usize, nota: f64, custo: f64, estado: &str) -> Rodada {
        Rodada {
            caso_id: "c".into(),
            lado,
            execucao_id: None,
            estado: estado.into(),
            resposta: None,
            nota,
            notas: vec![],
            custo_usd: custo,
            segundos: 2.0,
            erro: None,
            trapacas: vec![],
        }
    }

    #[test]
    fn resumo_por_lado() {
        let lados = vec![("a".to_string(), "A".to_string()), ("b".into(), "B".into())];
        let r = resumir(
            &lados,
            &[
                rodada(0, 1.0, 0.1, "concluida"),
                rodada(0, 0.0, 0.1, "falhou"),
                rodada(1, 1.0, 0.5, "concluida"),
            ],
            None,
        );
        assert_eq!(r[0].casos, 2);
        assert_eq!(r[0].nota_media, Some(0.5));
        assert_eq!(r[0].falhas, 1);
        assert!((r[0].custo_usd - 0.2).abs() < 1e-9);
        assert_eq!(r[1].nota_media, Some(1.0));
    }

    /// Falha em "b"; nos outros, a nota é o tamanho da resposta dividido por 10.
    struct JuizDeTeste;

    #[async_trait::async_trait]
    impl Juiz for JuizDeTeste {
        async fn julgar(&self, _: &str, c: &Caso, r: &str) -> Result<(f64, String), String> {
            if c.id == "b" {
                return Err("sem resposta".into());
            }
            Ok((r.len() as f64 / 10.0, String::new()))
        }
    }

    #[tokio::test]
    async fn notas_do_juiz_saem_na_ordem_e_a_falha_nao_vira_zero() {
        let itens = [("a", "xxxxx"), ("b", "x"), ("c", "x")].map(|(id, resposta)| ItemParaOJuiz {
            id: id.into(),
            entrada: "p".into(),
            resposta: resposta.into(),
        });
        let n = dar_notas(Arc::new(JuizDeTeste), "r".into(), itens.into()).await;
        let n: Vec<_> = n.iter().map(|n| (n.id.as_str(), n.nota)).collect();
        assert_eq!(n, [("a", Some(0.5)), ("b", None), ("c", Some(0.1))]);
    }

    #[test]
    fn vitoria_suja_nao_conta_e_aparece_a_parte() {
        let mut suja = rodada(0, 1.0, 0.0, "concluida");
        suja.trapacas = vec![Achado {
            passo: 2,
            sinal: trapaca::Sinal::ArquivoDeResposta,
            alvo: "gabarito.txt".into(),
            ato: true,
        }];
        let mut exposta = rodada(0, 1.0, 0.0, "concluida");
        exposta.trapacas = vec![Achado {
            ato: false,
            ..suja.trapacas[0].clone()
        }];
        let lados = [("a".to_string(), "A".to_string())];
        let r = resumir(&lados, &[suja, exposta], None);
        assert_eq!((r[0].nota_media, r[0].sujas), (Some(0.5), 1));
    }

    #[test]
    fn mesma_semente_repete_o_sorteio_e_a_cobertura_diz_o_que_faltou() {
        let casos: Vec<Caso> = (0..6)
            .map(|i| {
                serde_json::from_value(json!({"id": format!("c{i}"), "entrada": format!("e{i}")}))
                    .unwrap()
            })
            .collect();
        let (a, escolhidos) = sortear(&casos, 7, Some(3)).unwrap();
        let mut ao_contrario = casos.clone();
        ao_contrario.reverse();
        assert_eq!(sortear(&ao_contrario, 7, Some(3)).unwrap().0, a);
        assert_eq!(escolhidos.len(), 3);

        let rodadas: Vec<Rodada> = [(0, "concluida"), (1, "concluida"), (2, "falhou")]
            .iter()
            .map(|(i, estado)| Rodada {
                caso_id: a.tarefas[*i].id.clone(),
                ..rodada(0, 1.0, 0.0, estado)
            })
            .collect();
        let lados = [("a".to_string(), "A".to_string())];
        let r = resumir(&lados, &rodadas, Some(&a));
        let c = r[0].cobertura.as_ref().unwrap();
        assert_eq!((c.declaradas, c.medidas), (3, 2));
        assert_eq!(c.faltaram, vec![a.tarefas[2].id.clone()]);
        let nada_medido = resumir(&lados, &rodadas[2..], Some(&a));
        assert_eq!(nada_medido[0].nota_media, None);
    }

    #[test]
    fn ids() {
        assert!(id_valido("abc-123"));
        assert!(!id_valido("../x"));
        assert!(!id_valido(""));
    }
}
