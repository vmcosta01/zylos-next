//! Empresa de agentes (F9): organograma, metas que o chefe quebra em tarefas, quadro,
//! orçamento por mês, pulso dos cargos, catálogo de personas e enxame.
//!
//! - `GET/POST /api/v1/empresas`, `GET/PUT/DELETE /api/v1/empresas/:nome`.
//! - `GET /api/v1/empresas/:nome/quadro`: metas, tarefas, gastos do mês e organograma.
//! - `POST /api/v1/empresas/:nome/metas` `{texto}`: o chefe planeja as tarefas.
//! - `POST /api/v1/empresas/:nome/tarefas`, `.../tarefas/:id/trabalhar`, `.../decidir`.
//! - `POST /api/v1/empresas/:nome/pulso` `{ate_acabar}`: cada cargo pega a próxima tarefa.
//! - `GET /api/v1/personas[/:id]`, `POST /api/v1/personas/:id/instalar`.
//! - `GET /api/v1/bots-prontos[/:id]`, `POST /api/v1/bots-prontos/:id/instalar`: bots completos
//!   do catálogo (`zylos_empresa::bots_prontos`).
//! - `POST /api/v1/enxame/votacao`, `POST /api/v1/enxame/debate`.
//! - `POST /api/v1/enxame/conselho` (F34.11): bots de provedores diferentes, quórum, limite de
//!   chamadas ao mesmo tempo por provedor e divergência registrada no livro de evidências.
//! - `POST /api/v1/enxame/conselho/revisao` (F44.10) `{texto, bots, autor_modelo}`: revisores
//!   de papéis fixos (correção, segurança, simplicidade), nunca no modelo do autor, cada um
//!   devolve exatamente 3 mudanças com citação literal, antes/depois e custo, mais "o que não
//!   fazer"; resposta fora do formato é pedida de novo uma vez.
//!
//! As empresas ficam em `ZYLOS_EMPRESAS_DIR` (padrão `~/.zylos/empresas`).
//!
//! Tenant (F16): as do tenant local ficam na pasta como sempre; as de outro tenant em
//! `.tenants/<pasta do tenant>/` (com o nome do tenant no arquivo `tenant`). Cada empresa
//! guarda quem a criou (`dono`). Ler pede só a identidade; criar, planejar, pôr tarefa,
//! trabalhar e pulsar pedem papel que executa; trocar e apagar, poder alterar a empresa;
//! decidir, papel que aprova. As execuções nascem no tenant de quem pediu; as do pulso
//! agendado, no do dono da empresa. Instalar persona cria um bot na instalação, então pede
//! quem administra a instalação. Votação e debate rodam como quem pediu.

use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use dashmap::DashMap;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_empresa::{
    bots_prontos, conselho, enxame, personas, Empresa, Gastos, Loja, Quadro, Situacao, Tarefa,
    TarefaNova,
};
use zylos_fluxos::agenda::Cron;

use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::{raiz_do_tenant, Identidade, Papel, PASTA_TENANTS};
use crate::orchestrate_api::rodar_agente;

/// O máximo de rodadas de `pulso` com `ate_acabar`.
const MAX_RODADAS: usize = 50;

pub struct Empresas {
    pub loja: Loja,
    /// Serializa leitura e gravação do quadro e dos gastos.
    pub(crate) trava: tokio::sync::Mutex<()>,
    /// Último minuto em que o pulso de cada `empresa/cargo` disparou.
    pulsos: DashMap<String, String>,
    /// Último acesso de cada pessoa a cada projeto (F31), para juntar avisos.
    pub(crate) presencas: DashMap<String, chrono::DateTime<chrono::Utc>>,
    /// Fila do coordenador e eventos ao vivo de cada projeto (F31).
    pub(crate) coordenacao: crate::coordenador::Coordenacao,
}

impl Empresas {
    pub fn nova(raiz: impl Into<PathBuf>) -> Self {
        Empresas {
            loja: Loja::nova(raiz),
            trava: tokio::sync::Mutex::new(()),
            pulsos: DashMap::new(),
            presencas: DashMap::new(),
            coordenacao: Default::default(),
        }
    }

    /// As empresas de um tenant (ver o topo do módulo).
    pub fn do_tenant(&self, tenant: &str) -> Loja {
        if tenant == zylos_agente::TENANT_LOCAL {
            return Loja::nova(self.loja.raiz.clone());
        }
        let raiz = raiz_do_tenant(&self.loja.raiz, tenant);
        // O nome do tenant fica guardado para o pulso agendado saber de quem é a pasta.
        if !raiz.join("tenant").is_file() && std::fs::create_dir_all(&raiz).is_ok() {
            let _ = std::fs::write(raiz.join("tenant"), tenant);
        }
        Loja::nova(raiz)
    }

    /// O tenant local e cada tenant que já tem pasta, com a loja de cada um.
    pub(crate) fn todos_os_tenants(&self) -> Vec<(String, Loja)> {
        let mut v = vec![(
            zylos_agente::TENANT_LOCAL.to_string(),
            Loja::nova(self.loja.raiz.clone()),
        )];
        let outros = std::fs::read_dir(self.loja.raiz.join(PASTA_TENANTS))
            .into_iter()
            .flatten()
            .flatten();
        for e in outros {
            if let Ok(t) = std::fs::read_to_string(e.path().join("tenant")) {
                let t = t.trim().to_string();
                // Só a pasta que é mesmo a desse tenant (nada de arquivo `tenant` forjado).
                if !t.is_empty() && e.path() == raiz_do_tenant(&self.loja.raiz, &t) {
                    v.push((t, Loja::nova(e.path())));
                }
            }
        }
        v
    }
}

/// Quem criou a empresa (`local:dono` para as de antes do F16).
pub(crate) fn dono_da_empresa(loja: &Loja, nome: &str) -> String {
    zylos_fluxos::id_valido(nome)
        .then(|| std::fs::read_to_string(loja.raiz.join(nome).join("dono")).ok())
        .flatten()
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| zylos_agente::DONO_LOCAL.to_string())
}

pub(crate) fn sem_permissao(o_que: &str) -> Response {
    problema_simples(
        StatusCode::FORBIDDEN,
        "sem-permissao",
        "Sem permissão",
        format!("seu papel não pode {o_que}"),
    )
}

/// Pasta das empresas: `ZYLOS_EMPRESAS_DIR`, senão `~/.zylos/empresas`.
pub fn pasta_do_ambiente() -> PathBuf {
    crate::bots_api::ambiente("ZYLOS_EMPRESAS_DIR")
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("empresas"))
}

pub(crate) fn mes() -> String {
    zylos_empresa::mes_de(chrono::Utc::now())
}

pub(crate) type Erro = (StatusCode, String, String);

pub(crate) fn erro(s: StatusCode, tipo: &str, m: impl Into<String>) -> Erro {
    (s, tipo.to_string(), m.into())
}

pub(crate) fn resposta_erro((s, tipo, m): Erro) -> Response {
    problema_simples(s, &tipo, "Não deu", m)
}

pub(crate) fn nao_achou(nome: &str) -> Erro {
    erro(
        StatusCode::NOT_FOUND,
        "empresa-inexistente",
        format!("não há o projeto {nome}"),
    )
}

/// Faz uma tarefa: confere orçamento e dependências, roda o bot do cargo e anota o
/// resultado, o custo e a nova situação. `sozinho` = ninguém acompanha (80.7).
pub async fn trabalhar(
    st: &ExecucoesState,
    quem: &Identidade,
    nome: &str,
    id: u64,
    sozinho: bool,
) -> Result<Tarefa, Erro> {
    let em = &st.areas.empresas;
    let loja = em.do_tenant(&quem.tenant);
    let (e, bot, pedido, resta) = {
        let _g = em.trava.lock().await;
        let e = loja.ler(nome).ok_or_else(|| nao_achou(nome))?;
        let mut q = loja.quadro(nome);
        let g = loja.gastos(nome);
        let t = q.tarefa(id).cloned().ok_or_else(|| {
            erro(
                StatusCode::NOT_FOUND,
                "tarefa-inexistente",
                format!("não há a tarefa {id}"),
            )
        })?;
        if !matches!(t.situacao, Situacao::Aberta | Situacao::Falhou) {
            return Err(erro(
                StatusCode::CONFLICT,
                "tarefa-nao-esta-aberta",
                format!("a tarefa {id} está {:?}", t.situacao).to_lowercase(),
            ));
        }
        if !q.pronta(&t) {
            let mensagem = match q.aviso_travada(&t) {
                Some(aviso) => format!("a tarefa {id} está {aviso}"),
                None => format!("a tarefa {id} espera outras terminarem"),
            };
            return Err(erro(StatusCode::CONFLICT, "tarefa-esperando", mensagem));
        }
        let resta = match e.pode_gastar(&g, &t.cargo, &mes()) {
            Ok(r) => r,
            Err(m) => {
                if let Some(x) = q.tarefa_mut(id) {
                    x.erro = Some(m.clone());
                }
                let _ = loja.gravar_quadro(nome, &q);
                return Err(erro(StatusCode::PAYMENT_REQUIRED, "orcamento-esgotado", m));
            }
        };
        let bot = e.cargo(&t.cargo).map(|c| c.bot.clone()).unwrap_or_default();
        let pedido = zylos_empresa::pedido_de_trabalho(&e, &q, &t);
        q.mudar(id, Situacao::Fazendo);
        if let Some(x) = q.tarefa_mut(id) {
            x.erro = None;
        }
        loja.gravar_quadro(nome, &q)
            .map_err(|m| erro(StatusCode::INTERNAL_SERVER_ERROR, "gravacao", m))?;
        (e, bot, pedido, resta)
    };
    let mut p = json!({"tarefa": pedido, "sozinho": sozinho});
    if let Some(r) = resta {
        p["limites"] = json!({"max_custo_usd": r});
    }
    let r = rodar_agente(st, quem, &bot, &p, 0).await;
    let _g = em.trava.lock().await;
    let mut q = loja.quadro(nome);
    let mut g = loja.gastos(nome);
    let (saida, falha) = match r {
        Ok(s) => (s, None),
        Err((m, s)) => (s, Some(m)),
    };
    let custo = saida["custo_usd"].as_f64().unwrap_or(0.0);
    let cargo = q.tarefa(id).map(|t| t.cargo.clone()).unwrap_or_default();
    g.lancar(&mes(), &cargo, custo, Some(id));
    let precisa = q.tarefa(id).is_some_and(|t| t.precisa_aprovacao);
    let nova = match &falha {
        Some(_) => Situacao::Falhou,
        None if precisa => Situacao::Aguardando,
        None => Situacao::Feita,
    };
    q.mudar(id, nova);
    if let Some(t) = q.tarefa_mut(id) {
        t.custo_usd += custo;
        t.execucao_id = saida["execucao_id"].as_str().map(str::to_string);
        t.resultado = saida["resposta"].as_str().map(str::to_string);
        t.erro = falha;
    }
    loja.gravar_quadro(nome, &q)
        .and_then(|_| loja.gravar_gastos(nome, &g))
        .map_err(|m| erro(StatusCode::INTERNAL_SERVER_ERROR, "gravacao", m))?;
    drop(e);
    q.tarefa(id)
        .cloned()
        .ok_or_else(|| erro(StatusCode::NOT_FOUND, "tarefa-inexistente", "sumiu"))
}

/// Uma rodada: cada cargo com tarefa pronta trabalha nela (os cargos em paralelo).
/// Devolve as tarefas feitas nesta rodada.
pub async fn pulso(
    st: &ExecucoesState,
    quem: &Identidade,
    nome: &str,
    so_cargo: Option<&str>,
    sozinho: bool,
) -> Result<Vec<Tarefa>, Erro> {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let e = loja.ler(nome).ok_or_else(|| nao_achou(nome))?;
    let q = loja.quadro(nome);
    let ids: Vec<u64> = e
        .cargos
        .iter()
        .filter(|c| so_cargo.is_none_or(|s| s == c.id))
        .filter_map(|c| q.proxima(&c.id))
        .collect();
    let feitas = futures_util::future::join_all(
        ids.iter().map(|id| trabalhar(st, quem, nome, *id, sozinho)),
    )
    .await;
    Ok(feitas.into_iter().filter_map(Result::ok).collect())
}

/// O chefe quebra a meta em tarefas. Devolve (id da meta, ids das tarefas).
pub async fn planejar(
    st: &ExecucoesState,
    quem: &Identidade,
    nome: &str,
    texto: &str,
) -> Result<(u64, Vec<u64>, Value), Erro> {
    let em = &st.areas.empresas;
    let loja = em.do_tenant(&quem.tenant);
    let e = loja.ler(nome).ok_or_else(|| nao_achou(nome))?;
    let chefe = e.chefe_geral().cloned().ok_or_else(|| {
        erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "sem-chefe",
            "o projeto não tem um cargo no topo",
        )
    })?;
    {
        let g = loja.gastos(nome);
        if let Err(m) = e.pode_gastar(&g, &chefe.id, &mes()) {
            return Err(erro(StatusCode::PAYMENT_REQUIRED, "orcamento-esgotado", m));
        }
    }
    let p = json!({"tarefa": zylos_empresa::pedido_de_plano(&e, texto)});
    let r = rodar_agente(st, quem, &chefe.bot, &p, 0).await;
    let (saida, falha) = match r {
        Ok(s) => (s, None),
        Err((m, s)) => (s, Some(m)),
    };
    let _g = em.trava.lock().await;
    let mut gastos = loja.gastos(nome);
    gastos.lancar(
        &mes(),
        &chefe.id,
        saida["custo_usd"].as_f64().unwrap_or(0.0),
        None,
    );
    let _ = loja.gravar_gastos(nome, &gastos);
    if let Some(m) = falha {
        return Err(erro(StatusCode::BAD_GATEWAY, "chefe-falhou", m));
    }
    let resposta = saida["resposta"].as_str().unwrap_or_default().to_string();
    let plano = zylos_empresa::ler_plano(&e, &resposta).map_err(|m| {
        erro(
            StatusCode::BAD_GATEWAY,
            "plano-invalido",
            format!("{m}. Resposta: {resposta}"),
        )
    })?;
    let mut q = loja.quadro(nome);
    let meta = q.nova_meta(texto);
    let ids = q
        .adicionar_plano(&e, plano, Some(meta))
        .map_err(|m| erro(StatusCode::BAD_GATEWAY, "plano-invalido", m))?;
    if let Some(m) = q.metas.iter_mut().find(|m| m.id == meta) {
        m.plano = Some(resposta);
    }
    loja.gravar_quadro(nome, &q)
        .map_err(|m| erro(StatusCode::INTERNAL_SERVER_ERROR, "gravacao", m))?;
    Ok((meta, ids, saida))
}

/// O pulso agendado: a cada 20 s, cargos com `pulso` que casa com o minuto pegam a
/// próxima tarefa (uma vez por minuto).
pub fn agendar(st: ExecucoesState) {
    if tokio::runtime::Handle::try_current().is_err() {
        return;
    }
    tokio::spawn(async move {
        let mut t = tokio::time::interval(std::time::Duration::from_secs(20));
        loop {
            t.tick().await;
            disparar_pulsos(&st, chrono::Local::now());
            gravar_relatorios_da_semana(&st, chrono::Local::now());
            // F31: despertares do coordenador, lembretes das conversas e resumo de fora.
            crate::coordenador::relogio(&st, chrono::Utc::now()).await;
            // 43.1: a porta do GitHub (desligada sem `<dados>/porta-github.toml`).
            crate::porta_github::relogio(&st, chrono::Utc::now()).await;
            // 32.6: a volta noturna do curador de memória (uma por dia, por projeto).
            crate::coordenador::volta_noturna(&st, chrono::Local::now().fixed_offset()).await;
            // 79.16: o resumo da manhã (desligado sem `ZYLOS_RESUMO_MANHA`).
            crate::resumo_manha::relogio(&st, chrono::Local::now().fixed_offset());
        }
    });
}

/// Dispara os pulsos que casam com `t`. Devolve `empresa/cargo` de cada um.
pub fn disparar_pulsos<T: chrono::Datelike + chrono::Timelike>(
    st: &ExecucoesState,
    t: T,
) -> Vec<String> {
    let minuto = format!(
        "{:04}{:02}{:02}{:02}{:02}",
        t.year(),
        t.month(),
        t.day(),
        t.hour(),
        t.minute()
    );
    let mut out = vec![];
    for (tenant, loja) in st.areas.empresas.todos_os_tenants() {
        for e in loja.listar() {
            // O pulso agendado trabalha em nome de quem criou a empresa.
            let quem = Identidade {
                tenant: tenant.clone(),
                dono: dono_da_empresa(&loja, &e.nome),
                papeis: vec![Papel::Operador],
            };
            for c in &e.cargos {
                let Some(Ok(cron)) = c.pulso.as_deref().map(Cron::ler) else {
                    continue;
                };
                let chave = if tenant == zylos_agente::TENANT_LOCAL {
                    format!("{}/{}", e.nome, c.id)
                } else {
                    format!("{tenant}|{}/{}", e.nome, c.id)
                };
                if !cron.casa(&t)
                    || st
                        .areas
                        .empresas
                        .pulsos
                        .get(&chave)
                        .is_some_and(|m| *m == minuto)
                {
                    continue;
                }
                st.areas
                    .empresas
                    .pulsos
                    .insert(chave.clone(), minuto.clone());
                let (st2, nome, cargo, quem) =
                    (st.clone(), e.nome.clone(), c.id.clone(), quem.clone());
                tokio::spawn(async move {
                    if let Err((_, _, m)) = pulso(&st2, &quem, &nome, Some(&cargo), true).await {
                        tracing::warn!(empresa = %nome, cargo = %cargo, erro = %m, "pulso falhou");
                    }
                });
                out.push(chave);
            }
        }
    }
    out
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/empresas", get(get_lista).post(post_empresa))
        .route(
            "/empresas/:nome",
            get(get_empresa).put(put_empresa).delete(delete_empresa),
        )
        .route("/empresas/:nome/quadro", get(get_quadro))
        .route("/empresas/:nome/metas", post(post_meta))
        .route("/empresas/:nome/tarefas", post(post_tarefa))
        .route(
            "/empresas/:nome/tarefas/:id/trabalhar",
            post(post_trabalhar),
        )
        .route("/empresas/:nome/tarefas/:id/decidir", post(post_decidir))
        .route("/empresas/:nome/pulso", post(post_pulso))
        .route("/empresas/:nome/contratar", post(post_contratar))
        .route("/empresas/:nome/relatorio", get(get_relatorio))
        .route("/empresas/:nome/relatorios", get(get_relatorios))
        .route("/personas", get(get_personas))
        .route("/personas/:id", get(get_persona))
        .route("/personas/:id/instalar", post(post_instalar))
        .route("/bots-prontos", get(get_bots_prontos))
        .route("/bots-prontos/:id", get(get_bot_pronto))
        .route("/bots-prontos/:id/instalar", post(post_instalar_bot_pronto))
        .route("/enxame/votacao", post(post_votacao))
        .route("/enxame/debate", post(post_debate))
        .route("/enxame/conselho", post(post_conselho))
        .route("/enxame/conselho/revisao", post(post_conselho_revisao))
}

/// Bots do organograma que ainda não existem (aviso, não erro: dá para criar depois).
pub(crate) fn bots_faltando(st: &ExecucoesState, e: &Empresa) -> Vec<String> {
    let mut v: Vec<String> = e
        .cargos
        .iter()
        .filter(|c| !st.cfg.pasta_bots.join(&c.bot).join("bot.toml").exists())
        .map(|c| c.bot.clone())
        .collect();
    v.sort();
    v.dedup();
    v
}

fn ler_empresa(corpo: Value) -> Result<Empresa, Box<Response>> {
    let r = match corpo.get("toml").and_then(Value::as_str) {
        Some(t) => toml::from_str::<Empresa>(t).map_err(|e| e.to_string()),
        None => serde_json::from_value::<Empresa>(corpo).map_err(|e| e.to_string()),
    };
    r.map_err(|m| {
        Box::new(resposta_erro(erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "empresa-invalida",
            m,
        )))
    })
}

pub(crate) fn invalida(p: Vec<String>) -> Response {
    (
        StatusCode::UNPROCESSABLE_ENTITY,
        Json(json!({
            "type": "https://zylos.dev/problemas/empresa-invalida",
            "title": "Projeto inválido",
            "status": 422,
            "problemas": p,
        })),
    )
        .into_response()
}

fn resumo(loja: &Loja, e: &Empresa) -> Value {
    let q = loja.quadro(&e.nome);
    let g = loja.gastos(&e.nome);
    json!({
        "nome": e.nome, "titulo": e.titulo, "missao": e.missao, "cargos": e.cargos.len(),
        "orcamento_mensal_usd": e.orcamento_mensal_usd,
        "gasto_no_mes": g.total(&mes(), None),
        "tarefas": q.contagem(),
    })
}

async fn get_lista(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let v: Vec<Value> = loja.listar().iter().map(|e| resumo(&loja, e)).collect();
    Json(json!({"empresas": v})).into_response()
}

pub(crate) async fn gravar_empresa(
    st: &ExecucoesState,
    quem: &Identidade,
    e: Empresa,
    criar: bool,
) -> Response {
    let p = e.validar();
    if !p.is_empty() {
        return invalida(p);
    }
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let existe = loja.existe(&e.nome);
    if criar && existe {
        return resposta_erro(erro(
            StatusCode::CONFLICT,
            "empresa-existe",
            format!("já existe o projeto {}", e.nome),
        ));
    }
    if !criar && !existe {
        return resposta_erro(nao_achou(&e.nome));
    }
    if !criar && !quem.pode_alterar(&quem.tenant, &dono_da_empresa(&loja, &e.nome)) {
        return sem_permissao("mudar um projeto de outra pessoa");
    }
    // O dono vai antes do empresa.toml: sem ele a empresa seria lida como do tenant local
    // (dono_da_empresa), e sem o empresa.toml ela ainda não existe.
    if criar {
        let dono = loja.raiz.join(&e.nome).join("dono");
        if let Err(m) = std::fs::create_dir_all(loja.raiz.join(&e.nome))
            .and_then(|_| std::fs::write(&dono, &quem.dono))
        {
            return resposta_erro(erro(
                StatusCode::INTERNAL_SERVER_ERROR,
                "gravacao",
                format!("não consegui gravar o dono: {m}"),
            ));
        }
    }
    if let Err(m) = loja.gravar(&e) {
        return resposta_erro(erro(StatusCode::INTERNAL_SERVER_ERROR, "gravacao", m));
    }
    let mut v = serde_json::to_value(&e).unwrap_or_default();
    v["bots_faltando"] = json!(bots_faltando(st, &e));
    let s = if criar {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    (s, Json(v)).into_response()
}

async fn post_empresa(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(corpo): Json<Value>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("criar projetos");
    }
    match ler_empresa(corpo) {
        Ok(e) => gravar_empresa(&st, &quem, e, true).await,
        Err(r) => *r,
    }
}

async fn put_empresa(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Json(corpo): Json<Value>,
) -> Response {
    match ler_empresa(corpo) {
        Ok(e) if e.nome != nome => invalida(vec!["o nome do corpo não é o do caminho".into()]),
        Ok(e) => gravar_empresa(&st, &quem, e, false).await,
        Err(r) => *r,
    }
}

async fn get_empresa(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    match st.areas.empresas.do_tenant(&quem.tenant).ler(&nome) {
        Some(e) => {
            let mut v = serde_json::to_value(&e).unwrap_or_default();
            v["bots_faltando"] = json!(bots_faltando(&st, &e));
            v["toml"] = json!(toml::to_string_pretty(&e).unwrap_or_default());
            Json(v).into_response()
        }
        None => resposta_erro(nao_achou(&nome)),
    }
}

async fn delete_empresa(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    if !loja.existe(&nome) {
        return resposta_erro(nao_achou(&nome));
    }
    if !quem.pode_alterar(&quem.tenant, &dono_da_empresa(&loja, &nome)) {
        return sem_permissao("apagar um projeto de outra pessoa");
    }
    if loja.apagar(&nome) {
        StatusCode::NO_CONTENT.into_response()
    } else {
        resposta_erro(nao_achou(&nome))
    }
}

async fn get_quadro(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let Some(e) = loja.ler(&nome) else {
        return resposta_erro(nao_achou(&nome));
    };
    let q: Quadro = loja.quadro(&nome);
    let g: Gastos = loja.gastos(&nome);
    let m = mes();
    let cargos: Vec<Value> = e
        .cargos
        .iter()
        .map(|c| {
            json!({
                "id": c.id, "titulo": c.titulo, "bot": c.bot, "chefe": c.chefe,
                "orcamento_mensal_usd": c.orcamento_mensal_usd,
                "gasto_no_mes": g.total(&m, Some(&c.id)),
                "proxima": q.proxima(&c.id),
            })
        })
        .collect();
    let tarefas: Vec<Value> = q
        .tarefas
        .iter()
        .map(|t| {
            let mut v = serde_json::to_value(t).unwrap_or(Value::Null);
            if let Some(aviso) = q.aviso_travada(t) {
                if let Some(obj) = v.as_object_mut() {
                    if !obj.contains_key("erro") {
                        obj.insert("erro".to_string(), Value::String(aviso));
                    }
                }
            }
            v
        })
        .collect();
    Json(json!({
        "empresa": e.nome,
        "organograma": e.arvore(),
        "cargos": cargos,
        "metas": q.metas,
        "tarefas": tarefas,
        "contagem": q.contagem(),
        "gastos": g.resumo(&m),
        "orcamento_mensal_usd": e.orcamento_mensal_usd,
    }))
    .into_response()
}

#[derive(Deserialize)]
struct PedidoMeta {
    texto: String,
}

async fn post_meta(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Json(p): Json<PedidoMeta>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("dar metas aos projetos");
    }
    if p.texto.trim().is_empty() {
        return resposta_erro(erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "meta-vazia",
            "diga a meta",
        ));
    }
    match planejar(&st, &quem, &nome, &p.texto).await {
        Ok((meta, ids, saida)) => {
            let q = st.areas.empresas.do_tenant(&quem.tenant).quadro(&nome);
            let tarefas: Vec<&Tarefa> = ids.iter().filter_map(|i| q.tarefa(*i)).collect();
            (
                StatusCode::CREATED,
                Json(json!({
                    "meta": meta, "tarefas": tarefas,
                    "execucao_id": saida["execucao_id"], "custo_usd": saida["custo_usd"],
                })),
            )
                .into_response()
        }
        Err(e) => resposta_erro(e),
    }
}

async fn post_tarefa(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Json(t): Json<TarefaNova>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("pôr tarefas nos projetos");
    }
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let Some(e) = loja.ler(&nome) else {
        return resposta_erro(nao_achou(&nome));
    };
    let _g = st.areas.empresas.trava.lock().await;
    let mut q = loja.quadro(&nome);
    match q.adicionar(&e, t, None) {
        Ok(id) => match loja.gravar_quadro(&nome, &q) {
            Ok(()) => (StatusCode::CREATED, Json(json!(q.tarefa(id)))).into_response(),
            Err(m) => resposta_erro(erro(StatusCode::INTERNAL_SERVER_ERROR, "gravacao", m)),
        },
        Err(m) => resposta_erro(erro(StatusCode::UNPROCESSABLE_ENTITY, "tarefa-invalida", m)),
    }
}

#[derive(Deserialize, Default)]
struct Esperar {
    #[serde(default = "sim")]
    esperar: bool,
}

fn sim() -> bool {
    true
}

async fn post_trabalhar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
    corpo: Option<Json<Esperar>>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("pôr os cargos para trabalhar");
    }
    let esperar = corpo.map(|c| c.0.esperar).unwrap_or(true);
    if !esperar {
        let st2 = st.clone();
        let nome2 = nome.clone();
        let quem2 = quem.clone();
        tokio::spawn(async move {
            let _ = trabalhar(&st2, &quem2, &nome2, id, false).await;
        });
        return (StatusCode::ACCEPTED, Json(json!({"trabalhando": id}))).into_response();
    }
    match trabalhar(&st, &quem, &nome, id, false).await {
        Ok(t) => Json(json!(t)).into_response(),
        Err(e) => resposta_erro(e),
    }
}

#[derive(Deserialize)]
struct Decisao {
    aprovar: bool,
    #[serde(default)]
    motivo: Option<String>,
}

async fn post_decidir(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
    Json(d): Json<Decisao>,
) -> Response {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    if loja.ler(&nome).is_none() {
        return resposta_erro(nao_achou(&nome));
    }
    if !quem.pode_aprovar() {
        return sem_permissao("decidir tarefas");
    }
    let _g = st.areas.empresas.trava.lock().await;
    let mut q = loja.quadro(&nome);
    match q.tarefa(id).map(|t| t.situacao) {
        None => resposta_erro(erro(
            StatusCode::NOT_FOUND,
            "tarefa-inexistente",
            format!("não há a tarefa {id}"),
        )),
        Some(Situacao::Aguardando) => {
            q.mudar(
                id,
                if d.aprovar {
                    Situacao::Feita
                } else {
                    Situacao::Recusada
                },
            );
            if let (false, Some(t)) = (d.aprovar, q.tarefa_mut(id)) {
                t.erro = Some(d.motivo.unwrap_or_else(|| "recusada".into()));
            }
            match loja.gravar_quadro(&nome, &q) {
                Ok(()) => Json(json!(q.tarefa(id))).into_response(),
                Err(m) => resposta_erro(erro(StatusCode::INTERNAL_SERVER_ERROR, "gravacao", m)),
            }
        }
        Some(_) => resposta_erro(erro(
            StatusCode::CONFLICT,
            "nada-a-decidir",
            format!("a tarefa {id} não espera aprovação"),
        )),
    }
}

#[derive(Deserialize, Default)]
struct PedidoPulso {
    /// Continua rodando enquanto houver tarefa pronta (até 50 rodadas).
    #[serde(default)]
    ate_acabar: bool,
    #[serde(default)]
    cargo: Option<String>,
}

async fn post_pulso(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    corpo: Option<Json<PedidoPulso>>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("pulsar os projetos");
    }
    let p = corpo.map(|c| c.0).unwrap_or_default();
    let mut feitas: Vec<Tarefa> = Vec::new();
    for _ in 0..MAX_RODADAS {
        match pulso(&st, &quem, &nome, p.cargo.as_deref(), false).await {
            Ok(v) if v.is_empty() => break,
            Ok(v) => {
                let parar = !p.ate_acabar || v.iter().all(|t| t.situacao != Situacao::Feita);
                feitas.extend(v);
                if parar {
                    break;
                }
            }
            Err(e) => return resposta_erro(e),
        }
    }
    let q = st.areas.empresas.do_tenant(&quem.tenant).quadro(&nome);
    Json(json!({"trabalhadas": feitas, "contagem": q.contagem()})).into_response()
}

async fn get_personas(_quem: Identidade) -> Response {
    let v: Vec<Value> = personas::PERSONAS.iter().map(|p| p.resumo_json()).collect();
    Json(json!({"personas": v})).into_response()
}

fn persona_inexistente(id: &str) -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "persona-inexistente",
        "Persona não encontrada",
        format!("não há a persona {id}"),
    )
}

async fn get_persona(_quem: Identidade, Path(id): Path<String>) -> Response {
    match personas::buscar(&id) {
        Some(p) => Json(p.json()).into_response(),
        None => persona_inexistente(&id),
    }
}

#[derive(Deserialize)]
struct PedidoInstalar {
    #[serde(default)]
    nome: Option<String>,
    provedor: String,
    /// Vazio com `provedor = "padrao"`: o bot segue o modelo padrão global.
    #[serde(default)]
    modelo: String,
    /// Modelo barato (`provedor/modelo`) para os resumos de contexto.
    #[serde(default)]
    modelo_barato: Option<String>,
}

async fn post_instalar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(p): Json<PedidoInstalar>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return sem_permissao("instalar bots na instalação");
    }
    let Some(persona) = personas::buscar(&id) else {
        return persona_inexistente(&id);
    };
    let nome = p.nome.unwrap_or_else(|| id.clone());
    match personas::instalar_com_resumo(
        persona,
        &st.cfg.pasta_bots,
        &nome,
        &p.provedor,
        &p.modelo,
        p.modelo_barato.as_deref().filter(|m| !m.trim().is_empty()),
    ) {
        Ok(_) => {
            crate::prova::comecar(&st.cfg.pasta_bots, &nome);
            (
                StatusCode::CREATED,
                Json(json!({"bot": nome, "persona": id, "dataset": persona.dataset()})),
            )
                .into_response()
        }
        Err(m) => resposta_erro(erro(StatusCode::UNPROCESSABLE_ENTITY, "instalacao", m)),
    }
}

async fn get_bots_prontos(_quem: Identidade) -> Response {
    let v: Vec<Value> = bots_prontos::BOTS.iter().map(|b| b.resumo_json()).collect();
    Json(json!({"bots": v})).into_response()
}

fn bot_pronto_inexistente(id: &str) -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "bot-pronto-inexistente",
        "Bot pronto não encontrado",
        format!("não há o bot pronto {id}"),
    )
}

async fn get_bot_pronto(_quem: Identidade, Path(id): Path<String>) -> Response {
    let Some(b) = bots_prontos::buscar(&id) else {
        return bot_pronto_inexistente(&id);
    };
    let mut v = b.resumo_json();
    v["alma"] = json!(b.alma);
    v["bot_toml"] = json!(b.bot_toml);
    v["dataset"] = b.dataset().unwrap_or(Value::Null);
    Json(v).into_response()
}

#[derive(Deserialize)]
struct PedidoInstalarPronto {
    #[serde(default)]
    nome: Option<String>,
    /// Vazio ou `padrao`: o bot segue o modelo padrão global.
    #[serde(default)]
    provedor: String,
    #[serde(default)]
    modelo: String,
}

async fn post_instalar_bot_pronto(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(p): Json<PedidoInstalarPronto>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return sem_permissao("instalar bots na instalação");
    }
    let Some(b) = bots_prontos::buscar(&id) else {
        return bot_pronto_inexistente(&id);
    };
    let nome = p.nome.unwrap_or_else(|| id.clone());
    match bots_prontos::instalar(b, &st.cfg.pasta_bots, &nome, &p.provedor, &p.modelo) {
        Ok(_) => (
            StatusCode::CREATED,
            Json(json!({"bot": nome, "bot_pronto": id, "dataset": b.dataset().unwrap_or(Value::Null)})),
        )
            .into_response(),
        Err(m) => resposta_erro(erro(StatusCode::UNPROCESSABLE_ENTITY, "instalacao", m)),
    }
}

/// "Contratar" uma persona do catálogo num clique (F25.1h): cria o bot (se ainda não
/// existe, com o modelo padrão da instalação) e o cargo na empresa, abaixo do chefe geral.
#[derive(Deserialize)]
struct PedidoContratar {
    persona: String,
    /// Id do cargo (padrão: o id da persona, com sufixo se já houver).
    #[serde(default)]
    cargo: Option<String>,
    #[serde(default)]
    titulo: Option<String>,
    /// Padrão: o chefe geral (ou nenhum, se a empresa ainda não tem cargos).
    #[serde(default)]
    chefe: Option<String>,
    #[serde(default)]
    pulso: Option<String>,
    #[serde(default)]
    orcamento_mensal_usd: Option<f64>,
    /// Nome do bot (padrão: o id da persona). Um bot que já existe é reaproveitado.
    #[serde(default)]
    bot: Option<String>,
    /// Padrão `padrao`: o modelo padrão da instalação.
    #[serde(default)]
    provedor: Option<String>,
    #[serde(default)]
    modelo: String,
}

async fn post_contratar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Json(p): Json<PedidoContratar>,
) -> Response {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let Some(mut e) = loja.ler(&nome) else {
        return resposta_erro(nao_achou(&nome));
    };
    if !quem.pode_alterar(&quem.tenant, &dono_da_empresa(&loja, &nome)) {
        return sem_permissao("mudar um projeto de outra pessoa");
    }
    let Some(persona) = personas::buscar(&p.persona) else {
        return persona_inexistente(&p.persona);
    };
    let bot = p.bot.clone().unwrap_or_else(|| persona.id.to_string());
    let novo_bot = !st.cfg.pasta_bots.join(&bot).join("bot.toml").exists();
    if novo_bot {
        if !quem.administra_a_instalacao() {
            return sem_permissao("instalar bots na instalação");
        }
        let provedor = p.provedor.clone().unwrap_or_else(|| "padrao".into());
        if let Err(m) = personas::instalar(persona, &st.cfg.pasta_bots, &bot, &provedor, &p.modelo)
        {
            return resposta_erro(erro(StatusCode::UNPROCESSABLE_ENTITY, "instalacao", m));
        }
        crate::prova::comecar(&st.cfg.pasta_bots, &bot);
    }
    let base = p.cargo.clone().unwrap_or_else(|| persona.id.to_string());
    let mut id = base.clone();
    let mut n = 2;
    while e.cargo(&id).is_some() {
        id = format!("{base}-{n}");
        n += 1;
    }
    let chefe = p
        .chefe
        .clone()
        .or_else(|| e.chefe_geral().map(|c| c.id.clone()));
    e.cargos.push(zylos_empresa::Cargo {
        id: id.clone(),
        titulo: p
            .titulo
            .clone()
            .unwrap_or_else(|| persona.titulo.to_string()),
        bot: bot.clone(),
        chefe,
        descricao: persona.resumo.to_string(),
        pulso: p.pulso.clone(),
        orcamento_mensal_usd: p.orcamento_mensal_usd,
    });
    let r = gravar_empresa(&st, &quem, e, false).await;
    if r.status() != StatusCode::OK {
        return r;
    }
    let corpo = axum::body::to_bytes(r.into_body(), 1 << 20)
        .await
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .unwrap_or_default();
    (
        StatusCode::CREATED,
        Json(json!({
            "empresa": corpo,
            "cargo": id,
            "bot": bot,
            "bot_criado": novo_bot,
            "persona": persona.id,
        })),
    )
        .into_response()
}

#[derive(Deserialize)]
struct Ate {
    /// Fim do período (RFC 3339); padrão: agora. O relatório cobre os 7 dias até aqui.
    #[serde(default)]
    ate: Option<String>,
}

/// Relatório semanal da empresa (F25.1h), em JSON com o `markdown` pronto.
async fn get_relatorio(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Query(q): Query<Ate>,
) -> Response {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let Some(e) = loja.ler(&nome) else {
        return resposta_erro(nao_achou(&nome));
    };
    let fim = match q.ate.as_deref().map(chrono::DateTime::parse_from_rfc3339) {
        None => chrono::Utc::now(),
        Some(Ok(d)) => d.with_timezone(&chrono::Utc),
        Some(Err(_)) => {
            return resposta_erro(erro(
                StatusCode::BAD_REQUEST,
                "data",
                "`ate` precisa ser uma data RFC 3339",
            ))
        }
    };
    Json(zylos_empresa::relatorio::relatorio(
        &e,
        &loja.quadro(&nome),
        &loja.gastos(&nome),
        fim,
    ))
    .into_response()
}

/// Os relatórios semanais já gravados (`relatorios/AAAA-Wss.md`), do mais novo ao mais velho.
async fn get_relatorios(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    if !loja.existe(&nome) {
        return resposta_erro(nao_achou(&nome));
    }
    let pasta = loja.raiz.join(&nome).join("relatorios");
    let mut l: Vec<Value> = std::fs::read_dir(&pasta)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|x| {
            let n = x.file_name().into_string().ok()?;
            let semana = n.strip_suffix(".md")?.to_string();
            let texto = std::fs::read_to_string(x.path()).ok()?;
            Some(json!({"semana": semana, "markdown": texto}))
        })
        .collect();
    l.sort_by(|a, b| b["semana"].as_str().cmp(&a["semana"].as_str()));
    Json(json!({"relatorios": l})).into_response()
}

/// Às segundas, a partir das 8h, grava o relatório da semana que passou em cada empresa
/// (uma vez por semana). Devolve as empresas que ganharam relatório.
pub fn gravar_relatorios_da_semana<T: chrono::Datelike + chrono::Timelike>(
    st: &ExecucoesState,
    t: T,
) -> Vec<String> {
    if t.weekday() != chrono::Weekday::Mon || t.hour() < 8 {
        return vec![];
    }
    let agora = chrono::Utc::now();
    let semana = zylos_empresa::relatorio::semana_de(agora - chrono::Duration::days(1));
    let mut out = vec![];
    for (_, loja) in st.areas.empresas.todos_os_tenants() {
        for e in loja.listar() {
            let arq = loja
                .raiz
                .join(&e.nome)
                .join("relatorios")
                .join(format!("{semana}.md"));
            if arq.exists() {
                continue;
            }
            let r = zylos_empresa::relatorio::relatorio(
                &e,
                &loja.quadro(&e.nome),
                &loja.gastos(&e.nome),
                agora,
            );
            let _ = std::fs::create_dir_all(arq.parent().unwrap_or(&loja.raiz));
            if std::fs::write(&arq, r["markdown"].as_str().unwrap_or_default()).is_ok() {
                out.push(e.nome.clone());
            }
        }
    }
    out
}

#[derive(Deserialize)]
struct PedidoVotacao {
    bots: Vec<String>,
    pergunta: String,
    #[serde(default)]
    juiz: Option<String>,
}

fn texto_ou_erro(r: &Result<Value, (String, Value)>) -> (String, f64, Option<String>) {
    match r {
        Ok(s) => (
            s["resposta"].as_str().unwrap_or_default().to_string(),
            s["custo_usd"].as_f64().unwrap_or(0.0),
            None,
        ),
        Err((m, s)) => (
            String::new(),
            s["custo_usd"].as_f64().unwrap_or(0.0),
            Some(m.clone()),
        ),
    }
}

async fn post_votacao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoVotacao>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("rodar votações");
    }
    if p.bots.is_empty() || p.bots.len() > 9 || p.pergunta.trim().is_empty() {
        return resposta_erro(erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "votacao-invalida",
            "diga a pergunta e de 1 a 9 bots",
        ));
    }
    let carga = json!({"tarefa": p.pergunta});
    let rs = futures_util::future::join_all(
        p.bots
            .iter()
            .map(|b| rodar_agente(&st, &quem, b, &carga, 0)),
    )
    .await;
    let mut custo = 0.0;
    let mut respostas = Vec::new();
    let mut validas: Vec<(usize, String, String)> = Vec::new();
    for (i, (b, r)) in p.bots.iter().zip(&rs).enumerate() {
        let (texto, c, e) = texto_ou_erro(r);
        custo += c;
        if e.is_none() && !texto.trim().is_empty() {
            validas.push((i, b.clone(), texto.clone()));
        }
        respostas.push(json!({"bot": b, "resposta": texto, "custo_usd": c, "erro": e}));
    }
    if validas.is_empty() {
        return (
            StatusCode::BAD_GATEWAY,
            Json(json!({"respostas": respostas, "erro": "nenhum bot respondeu"})),
        )
            .into_response();
    }
    let (metodo, i, extra) = match &p.juiz {
        Some(j) => {
            let lista: Vec<(String, String)> =
                validas.iter().map(|v| (v.1.clone(), v.2.clone())).collect();
            let r = rodar_agente(
                &st,
                &quem,
                j,
                &json!({"tarefa": enxame::pedido_juiz(&p.pergunta, &lista)}),
                0,
            )
            .await;
            let (t, c, e) = texto_ou_erro(&r);
            custo += c;
            match enxame::ler_veredito(&t, validas.len()) {
                Some((k, motivo)) => ("juiz", validas[k].0, json!({"motivo": motivo})),
                None => {
                    let msg =
                        e.unwrap_or_else(|| format!("o juiz não deu um veredito válido: {t}"));
                    return (
                        StatusCode::BAD_GATEWAY,
                        Json(json!({"respostas": respostas, "erro": msg})),
                    )
                        .into_response();
                }
            }
        }
        None => {
            let textos: Vec<String> = validas.iter().map(|v| v.2.clone()).collect();
            let (k, votos) = enxame::maioria(&textos).unwrap_or((0, 1));
            ("maioria", validas[k].0, json!({"votos": votos}))
        }
    };
    let mut vencedora =
        json!({"indice": i, "bot": p.bots[i], "resposta": respostas[i]["resposta"]});
    if let (Some(o), Some(x)) = (vencedora.as_object_mut(), extra.as_object()) {
        o.extend(x.clone());
    }
    Json(json!({"metodo": metodo, "vencedora": vencedora, "respostas": respostas, "custo_usd": custo}))
        .into_response()
}

#[derive(Deserialize)]
struct Lado {
    bot: String,
    lado: String,
}

#[derive(Deserialize)]
struct PedidoDebate {
    tema: String,
    a: Lado,
    b: Lado,
    juiz: String,
    #[serde(default)]
    rodadas: Option<usize>,
}

async fn post_debate(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoDebate>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("rodar debates");
    }
    let rodadas = p.rodadas.unwrap_or(2).clamp(1, 4);
    let mut historico: Vec<(String, String)> = Vec::new();
    let mut custo = 0.0;
    for _ in 0..rodadas {
        for l in [&p.a, &p.b] {
            let pedido = enxame::pedido_debate(&p.tema, &l.lado, &historico);
            let r = rodar_agente(&st, &quem, &l.bot, &json!({"tarefa": pedido}), 0).await;
            let (t, c, e) = texto_ou_erro(&r);
            custo += c;
            if let Some(m) = e {
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({"historico": historico, "erro": format!("{}: {m}", l.bot)})),
                )
                    .into_response();
            }
            historico.push((format!("{} ({})", l.bot, l.lado), t));
        }
    }
    let r = rodar_agente(
        &st,
        &quem,
        &p.juiz,
        &json!({"tarefa": enxame::pedido_conclusao(&p.tema, &historico)}),
        0,
    )
    .await;
    let (conclusao, c, e) = texto_ou_erro(&r);
    custo += c;
    let falas: Vec<Value> = historico
        .iter()
        .map(|(q, f)| json!({"quem": q, "fala": f}))
        .collect();
    let s = if e.is_some() {
        StatusCode::BAD_GATEWAY
    } else {
        StatusCode::OK
    };
    (
        s,
        Json(json!({"falas": falas, "conclusao": conclusao, "erro": e, "custo_usd": custo})),
    )
        .into_response()
}

#[derive(Deserialize)]
struct PedidoConselho {
    bots: Vec<String>,
    pergunta: String,
    #[serde(default)]
    quorum: Option<f64>,
    #[serde(default)]
    limite_por_provedor: Option<usize>,
    /// Quem desempata quando não há quórum.
    #[serde(default)]
    juiz: Option<String>,
}

/// Verificação prévia de um bot: carrega, resolve o provedor e a chave, e olha se o provedor
/// disse "cota esgotada" há pouco. Devolve (provedor, prontidão).
async fn prontidao_do_bot(
    st: &ExecucoesState,
    tenant: &str,
    bot: &str,
) -> (String, conselho::Prontidao) {
    use conselho::Prontidao;
    let cfg = st.cfg.clone();
    let cofres = st.seguranca.cofres.clone();
    let (t, b) = (tenant.to_string(), bot.to_string());
    let r = tokio::task::spawn_blocking(move || {
        let cofre = cofres.valores(&t).map_err(|e| (String::new(), e))?;
        let provedor = zylos_pensar::bots::carregar(&cfg.pasta_bots, &b)
            .map(|x| x.provedor)
            .unwrap_or_default();
        zylos_pensar::preparar_com_cofre(
            &cfg,
            &crate::bots_api::ambiente,
            &|k| cofre.get(k).cloned(),
            &b,
        )
        .map(|p| p.provedor.nome)
        .map_err(|e| (provedor, e.to_string()))
    })
    .await;
    match r {
        Ok(Ok(provedor)) => {
            let p = match zylos_agente::cerebro::capacidades().sem_cota_ate(&provedor) {
                Some(ate) => Prontidao::SemCota {
                    volta_em: Some(
                        chrono::DateTime::<chrono::Local>::from(ate)
                            .format("%H:%M")
                            .to_string(),
                    ),
                },
                None => Prontidao::Pronto,
            };
            (provedor, p)
        }
        Ok(Err((provedor, m))) if m.contains("chave") => (provedor, Prontidao::SemChave),
        Ok(Err((provedor, m))) => (provedor, Prontidao::Fora { motivo: m }),
        Err(e) => (
            String::new(),
            Prontidao::Fora {
                motivo: e.to_string(),
            },
        ),
    }
}

#[derive(Deserialize)]
struct PedidoRevisaoConselho {
    texto: String,
    bots: Vec<String>,
    /// Modelo que escreveu o texto: nenhum papel roda nele.
    autor_modelo: String,
}

async fn post_conselho_revisao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoRevisaoConselho>,
) -> Response {
    use zylos_empresa::conselho_formato;
    if !quem.pode_executar() {
        return sem_permissao("rodar conselhos");
    }
    if p.texto.trim().is_empty() || p.bots.is_empty() {
        return resposta_erro(erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "conselho-invalido",
            "diga o texto e os bots revisores",
        ));
    }
    // Modelo de cada bot (o primeiro bot de cada modelo responde por ele).
    let mut bot_do_modelo: Vec<(String, String)> = Vec::new();
    for b in &p.bots {
        let modelo = match zylos_pensar::bots::carregar(&st.cfg.pasta_bots, b) {
            Ok(x) => x.modelo.unwrap_or(x.nome),
            Err(e) => {
                return resposta_erro(erro(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "conselho-invalido",
                    format!("bot {b}: {e:?}"),
                ))
            }
        };
        if !bot_do_modelo.iter().any(|(m, _)| *m == modelo) {
            bot_do_modelo.push((modelo, b.clone()));
        }
    }
    let modelos: Vec<String> = bot_do_modelo.iter().map(|(m, _)| m.clone()).collect();
    let custo = std::sync::Mutex::new(0.0_f64);
    let r = conselho_formato::revisar(&p.texto, &modelos, &p.autor_modelo, |modelo, pedido| {
        let bot = bot_do_modelo
            .iter()
            .find(|(m, _)| *m == modelo)
            .map(|(_, b)| b.clone())
            .unwrap_or_default();
        let (st, quem, custo) = (&st, &quem, &custo);
        async move {
            let r = rodar_agente(st, quem, &bot, &json!({"tarefa": pedido}), 0).await;
            let (texto, gasto, e) = texto_ou_erro(&r);
            *custo.lock().unwrap_or_else(|e| e.into_inner()) += gasto;
            match e {
                Some(e) => Err(e),
                None => Ok(texto),
            }
        }
    })
    .await;
    let custo_usd = custo.into_inner().unwrap_or_else(|e| e.into_inner());
    match r {
        Ok((pareceres, recusas)) => Json(json!({
            "pareceres": pareceres,
            "recusas": recusas,
            "custo_usd": custo_usd,
        }))
        .into_response(),
        Err(m) => resposta_erro(erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "conselho-invalido",
            m,
        )),
    }
}

async fn post_conselho(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoConselho>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("rodar conselhos");
    }
    if p.pergunta.trim().is_empty() {
        return resposta_erro(erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "conselho-invalido",
            "diga a pergunta",
        ));
    }
    // Verificação prévia: quem está pronto (provedor, chave e cota).
    let mut provedores = std::collections::HashMap::new();
    for b in &p.bots {
        provedores.insert(b.clone(), prontidao_do_bot(&st, &quem.tenant, b).await);
    }
    let c = conselho::Conselho {
        assentos: p
            .bots
            .iter()
            .map(|b| conselho::Assento {
                bot: b.clone(),
                provedor: provedores.get(b).map(|x| x.0.clone()).unwrap_or_default(),
            })
            .collect(),
        quorum: p.quorum.unwrap_or(0.5),
        limite_por_provedor: p.limite_por_provedor.unwrap_or(2),
    };
    if let Err(m) = c.validar() {
        return resposta_erro(erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "conselho-invalido",
            m,
        ));
    }
    let mesa = c.sentar(&|a: &conselho::Assento| {
        provedores
            .get(&a.bot)
            .map(|x| x.1.clone())
            .unwrap_or(conselho::Prontidao::Fora {
                motivo: "sem verificação".into(),
            })
    });
    let ausentes: Vec<Value> = mesa
        .ausentes
        .iter()
        .map(|(a, pr)| json!({"bot": a.bot, "provedor": a.provedor, "prontidao": pr}))
        .collect();
    if !mesa.tem_quorum_minimo(&c) {
        return (
            StatusCode::CONFLICT,
            Json(json!({
                "erro": "o conselho precisa de pelo menos 2 bots prontos de 2 provedores diferentes",
                "ausentes": ausentes,
            })),
        )
            .into_response();
    }
    // Ondas: nunca mais que `limite_por_provedor` chamadas ao mesmo provedor de uma vez.
    // Cada bot fecha com a escolha numa linha só: votos iguais com textos diferentes se somam.
    let carga = json!({"tarefa": format!("{}\n\n{}", p.pergunta, conselho::INSTRUCAO_DECISAO)});
    let mut votos = Vec::new();
    let mut custo = 0.0;
    for onda in conselho::ondas(&mesa.presentes, c.limite_por_provedor) {
        let rs = futures_util::future::join_all(
            onda.iter()
                .map(|a| rodar_agente(&st, &quem, &a.bot, &carga, 0)),
        )
        .await;
        for (a, r) in onda.into_iter().zip(&rs) {
            let (texto, gasto, e) = texto_ou_erro(r);
            custo += gasto;
            votos.push(conselho::Voto {
                assento: a,
                resposta: (!texto.trim().is_empty()).then_some(texto),
                erro: e,
            });
        }
    }
    let mut ap = conselho::apurar(&c, &votos);
    let mut desempate = Value::Null;
    if ap.decisao.is_none() && ap.precisa_juiz {
        if let Some(j) = &p.juiz {
            let lista: Vec<(String, String)> = ap
                .grupos
                .iter()
                .map(|g| (g.provedores.join(", "), g.resposta.clone()))
                .collect();
            let r = rodar_agente(
                &st,
                &quem,
                j,
                &json!({"tarefa": enxame::pedido_juiz(&p.pergunta, &lista)}),
                0,
            )
            .await;
            let (t, gasto, e) = texto_ou_erro(&r);
            custo += gasto;
            match enxame::ler_veredito(&t, lista.len()) {
                Some((k, motivo)) => {
                    ap.decisao = Some(ap.grupos[k].resposta.clone());
                    desempate = json!({"juiz": j, "motivo": motivo});
                }
                None => desempate = json!({"juiz": j, "erro": e.unwrap_or(t)}),
            }
        }
    }
    // Divergência registrada: o livro de evidências guarda quem votou o quê.
    let mut evidencia = Value::Null;
    if let Some(l) = &st.seguranca.livro {
        let pedido = zylos_evidence_ledger::AppendRequest {
            evidence_type: "enxame_conselho".into(),
            actor: format!("tenant:{}", quem.tenant),
            description: "apuração de um conselho multiprovedor (F34.11)".into(),
            payload: json!({
                "pergunta": p.pergunta,
                "conselho": conselho::registro(&c, &ap),
                "desempate": desempate,
            }),
            tags: vec!["conselho".into()],
        };
        evidencia = match l.anexar(pedido).await {
            Ok(e) => json!(e.id),
            Err(m) => json!({"erro": m}),
        };
    }
    let s = if ap.decisao.is_some() {
        StatusCode::OK
    } else {
        StatusCode::ACCEPTED
    };
    (
        s,
        Json(json!({
            "decisao": ap.decisao,
            "apuracao": ap,
            "desempate": desempate,
            "ausentes": ausentes,
            "evidencia": evidencia,
            "custo_usd": custo,
        })),
    )
        .into_response()
}

/// Para o `ExecucoesState`.
pub fn padrao() -> Arc<Empresas> {
    Arc::new(Empresas::nova(pasta_do_ambiente()))
}
