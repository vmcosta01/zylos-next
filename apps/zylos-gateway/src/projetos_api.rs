//! Projetos (F31): a empresa com chat. Um projeto é uma empresa da F9 vista pelo jeito de
//! trabalhar dos projetos: chat com o coordenador, conversas com estado, cartões de decisão,
//! memória e resumo de quando a pessoa está fora. O núcleo fica em `zylos_empresa::projeto`.
//!
//! - `GET /api/v1/projetos`: os projetos do tenant, com as conversas por estado;
//!   `POST` cria um pelo formulário (`crate::projeto_novo`).
//! - `GET /api/v1/projetos/:nome`: o projeto, as conversas (estado e checklist), os cartões
//!   abertos e o índice da memória.
//! - `GET /api/v1/projetos/:nome/chat?conversa=principal|todas|<id>`;
//!   `POST .../chat` `{texto, conversa?}`.
//! - `GET /api/v1/projetos/:nome/cartoes?abertos=true`; `POST .../cartoes` (abre);
//!   `POST .../cartoes/:id/escolher` `{opcao}`; `POST .../cartoes/:id/fechar` `{opcao?}`.
//! - `POST /api/v1/projetos/:nome/conversas/:id/parar` `{lembrar_em?}` e `.../retomar`.
//! - `POST /api/v1/projetos/:nome/conversas/:id/arquivar` e `.../desarquivar` (31.12): tira a
//!   conversa da vista, sem mudar a situação, e devolve.
//! - `GET /api/v1/projetos/:nome/biblioteca` (31.10): os arquivos do projeto, com a mensagem de
//!   onde cada um veio.
//! - `POST /api/v1/projetos/:nome/conversas/:id/voltar` `{passo, mensagem?}`: a conversa
//!   volta a um passo da execução dela (checkpoint) e continua dali.
//! - `POST /api/v1/projetos/:nome/conversas/:id/ajustar` `{modelo?, esforco?}`: modelo e
//!   esforço da próxima execução da conversa (texto vazio volta ao do bot).
//! - `GET /api/v1/projetos/:nome/memoria`; `GET/PUT/DELETE .../memoria/:assunto`.
//! - `POST /api/v1/projetos/:nome/presenca`: marca que a pessoa está olhando; se ela estava
//!   fora, devolve o resumo dos avisos que esperaram.
//! - `GET /api/v1/projetos/:nome/pendencias` (F79.7): o que só a pessoa pode fazer, abertas
//!   primeiro; `POST /api/v1/projetos/:nome/pendencias/:id/concluir` marca uma como feita.
//! - `GET/PUT /api/v1/projetos/:nome/ordens` (F79.10) `{manter?, resumo?, limite_usd?,
//!   pausada?}`: as ordens permanentes; o PUT muda só o que veio.
//! - `GET /api/v1/projetos/:nome/precisa-de-mim` (F44.11): três listas (resposta, decisão,
//!   mudança), até 5 por lista, com a fonte de cada item; só lê, não envia nada.
//! - `GET /api/v1/projetos/:nome/eventos`: SSE com o que muda no projeto (`mensagem`,
//!   `cartao`, `conversa`, `aviso`, `memoria`).
//!
//! O coordenador ([`crate::coordenador`]) acorda quando a pessoa escreve no chat principal
//! e quando ela responde um cartão. Mensagem da pessoa numa conversa que já parou faz a
//! conversa voltar a trabalhar.
//!
//! Permissões (F16): ler pede só a identidade; escrever no chat, abrir e fechar cartão,
//! parar e retomar conversa e gravar memória pedem papel que executa; escolher num cartão
//! pede papel que aprova, e quem escolhe fica registrado. Texto de agente nunca escolhe.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_empresa::projeto::{
    checklist_do_plano, esta_fora, estado_conversa, estagio, lembretes_vencidos, Autor, CartaoNovo,
    Espera, EstadoConversa, ItemChecklist,
};
use zylos_empresa::versao::{self, ErroEscrita, Esperada};
use zylos_empresa::{Loja, Situacao, Tarefa};

use crate::coordenador::{self, Projeto};
use crate::empresas_api::{erro, mes, nao_achou, resposta_erro, sem_permissao, Erro};
use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

/// Minutos sem olhar para a pessoa contar como fora.
pub const MINUTOS_FORA: i64 = 30;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route(
            "/projetos",
            get(get_lista).post(crate::projeto_novo::post_projeto),
        )
        .route("/projetos/:nome", get(get_projeto))
        .route("/projetos/:nome/chat", get(get_chat).post(post_chat))
        .route("/projetos/:nome/biblioteca", get(get_biblioteca))
        .route("/projetos/:nome/artefatos", get(get_artefatos))
        .route("/projetos/:nome/artefatos/:slug", get(get_artefato))
        .route(
            "/projetos/:nome/artefatos/:slug/comentarios",
            post(post_comentario),
        )
        .route(
            "/projetos/:nome/biblioteca/*caminho",
            get(get_arquivo_biblioteca),
        )
        .route("/projetos/:nome/chat/:id/reagir", post(post_reagir))
        .route("/projetos/:nome/chat/:id/editar", post(post_editar))
        .route(
            "/projetos/:nome/cartoes",
            get(get_cartoes).post(post_cartao),
        )
        .route("/projetos/:nome/cartoes/:id/escolher", post(post_escolher))
        .route("/projetos/:nome/cartoes/:id/fechar", post(post_fechar))
        .route("/projetos/:nome/conversas/:id/parar", post(post_parar))
        .route("/projetos/:nome/conversas/:id/retomar", post(post_retomar))
        .route("/projetos/:nome/conversas/:id/exportar", get(get_exportar))
        .route("/projetos/:nome/conversas/importar", post(post_importar))
        .route(
            "/projetos/:nome/conversas/:id/renomear",
            post(post_renomear),
        )
        .route("/projetos/:nome/conversas/:id/voltar", post(post_voltar))
        .route("/projetos/:nome/conversas/:id/ajustar", post(post_ajustar))
        .route(
            "/projetos/:nome/conversas/:id/concluir",
            post(post_concluir),
        )
        .route("/projetos/:nome/memoria", get(get_memoria))
        .route(
            "/projetos/:nome/memoria/:assunto",
            get(get_assunto).put(put_assunto).delete(delete_assunto),
        )
        .route("/projetos/:nome/presenca", post(post_presenca))
        .route("/projetos/:nome/pendencias", get(get_pendencias))
        .route(
            "/projetos/:nome/pendencias/:id/concluir",
            post(post_concluir_pendencia),
        )
        .route("/projetos/:nome/ordens", get(get_ordens).put(put_ordens))
        .route("/projetos/:nome/precisa-de-mim", get(get_precisa_de_mim))
        .route("/projetos/:nome/eventos", get(get_eventos))
        .route(
            "/projetos/:nome/conversas/:id/arquivar",
            post(post_arquivar),
        )
        .route(
            "/projetos/:nome/conversas/:id/desarquivar",
            post(post_desarquivar),
        )
}

fn ok(v: Value) -> Response {
    Json(v).into_response()
}

fn gravacao(m: String) -> Erro {
    erro(StatusCode::INTERNAL_SERVER_ERROR, "gravacao", m)
}

fn loja_com(st: &ExecucoesState, quem: &Identidade, nome: &str) -> Result<Loja, Erro> {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    if loja.existe(nome) {
        Ok(loja)
    } else {
        Err(nao_achou(nome))
    }
}

/// Da execução da conversa: se espera a pessoa, se ainda roda e o checklist que ela tem agora.
fn da_execucao(st: &ExecucoesState, t: &Tarefa) -> (bool, bool, Option<Vec<ItemChecklist>>) {
    let Some(id) = &t.execucao_id else {
        return (false, false, None);
    };
    let Some(entrada) = st.execucoes.get(id).map(|e| e.value().clone()) else {
        return (false, false, None);
    };
    // A vista da árvore: um subagente esperando alguém conta como esperando (B7).
    let Some(e) = crate::execucoes_api::vista_da_arvore(st, &entrada) else {
        return (false, false, None);
    };
    let checklist = (!e.plano.is_empty()).then(|| {
        checklist_do_plano(
            e.plano
                .iter()
                .map(|i| (i.descricao.as_str(), i.estado.as_str())),
        )
    });
    (e.estado.aguardando(), !e.estado.terminou(), checklist)
}

fn conversa_json(st: &ExecucoesState, t: &Tarefa, cartoes_abertos: &[u64]) -> Value {
    let (esperando, rodando, checklist) = da_execucao(st, t);
    let estado = estado_conversa(
        t,
        Espera {
            execucao_esperando_pessoa: esperando,
            cartao_aberto: cartoes_abertos.contains(&t.id),
        },
    );
    let estagio = estagio(estado, rodando);
    json!({
        "id": t.id,
        "titulo": t.titulo,
        "cargo": t.cargo,
        "estado": estado,
        "rotulo": estado.rotulo(),
        "estagio": estagio,
        "estagio_rotulo": estagio.rotulo(),
        "situacao": t.situacao,
        "checklist": checklist.unwrap_or_else(|| t.checklist.clone()),
        "execucao_id": t.execucao_id,
        "resultado": t.resultado,
        "erro": t.erro,
        "custo_usd": t.custo_usd,
        "lembrar_em": t.lembrar_em,
        "arquivada_em": t.arquivada_em,
        "pr": t.pr,
        "worktree": t.worktree.as_ref().map(|w| json!({"ramo": w.ramo, "pasta": w.pasta})),
        "aparelho": t.aparelho,
        "revisa": t.revisa,
        "modelo": t.modelo,
        "esforco": t.esforco,
        "atualizada_em": t.atualizada_em,
    })
}

/// As conversas do projeto, com os lembretes vencidos já de volta.
async fn conversas(st: &ExecucoesState, loja: &Loja, nome: &str) -> Vec<Value> {
    let _g = st.areas.empresas.trava.lock().await;
    let mut q = loja.quadro(nome);
    let vencidos: Vec<u64> = lembretes_vencidos(&q.tarefas, chrono::Utc::now())
        .iter()
        .map(|t| t.id)
        .collect();
    if !vencidos.is_empty() {
        for id in &vencidos {
            q.mudar(*id, Situacao::Aberta);
            if let Some(t) = q.tarefa_mut(*id) {
                t.lembrar_em = None;
            }
        }
        let _ = loja.gravar_quadro(nome, &q);
    }
    let abertos: Vec<u64> = loja
        .cartoes(nome)
        .abertos(None)
        .iter()
        .filter_map(|c| c.tarefa)
        .collect();
    let mut v: Vec<Value> = q
        .tarefas
        .iter()
        .map(|t| conversa_json(st, t, &abertos))
        .collect();
    // As que precisam da pessoa primeiro; depois as mais recentes.
    v.sort_by(|a, b| {
        let p = |x: &Value| x["estado"] != json!(EstadoConversa::PrecisaDeVoce);
        p(a).cmp(&p(b)).then_with(|| {
            b["atualizada_em"]
                .as_str()
                .cmp(&a["atualizada_em"].as_str())
        })
    });
    v
}

fn contagem(cs: &[Value]) -> Value {
    let mut m = serde_json::Map::new();
    for c in cs {
        if let Some(e) = c["estado"].as_str() {
            let n = m.get(e).and_then(Value::as_u64).unwrap_or(0);
            m.insert(e.to_string(), json!(n + 1));
        }
    }
    Value::Object(m)
}

async fn get_lista(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let mut v = Vec::new();
    for e in loja.listar() {
        let cs = conversas(&st, &loja, &e.nome).await;
        v.push(json!({
            "nome": e.nome,
            "titulo": e.titulo,
            "missao": e.missao,
            "coordenador": e.chefe_geral().map(|c| c.bot.clone()),
            "conversas": contagem(&cs),
            "cartoes_abertos": loja.cartoes(&e.nome).abertos(None).len(),
            "gasto_no_mes": loja.gastos(&e.nome).total(&mes(), None),
        }));
    }
    ok(json!({"projetos": v}))
}

/// Filtro da lista de conversas (42.15). Sem nada vêm todas; `concluidas=false` esconde as
/// concluídas, `arquivadas=false` esconde as arquivadas (31.12) e `estado` (vários separados por vírgula) fica só com esses estados.
#[derive(Deserialize, Default)]
struct FiltroConversas {
    estado: Option<String>,
    concluidas: Option<bool>,
    arquivadas: Option<bool>,
}

fn filtrar_conversas(cs: &[Value], f: &FiltroConversas) -> Vec<Value> {
    let estados: Vec<&str> = f
        .estado
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .collect();
    cs.iter()
        .filter(|c| {
            let e = c["estado"].as_str().unwrap_or_default();
            (f.concluidas != Some(false) || e != "concluida")
                && (f.arquivadas != Some(false) || e != "arquivada")
                && (estados.is_empty() || estados.contains(&e))
        })
        .cloned()
        .collect()
}

async fn get_projeto(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Query(f): Query<FiltroConversas>,
) -> Response {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let Some(e) = loja.ler(&nome) else {
        return resposta_erro(nao_achou(&nome));
    };
    let cs = conversas(&st, &loja, &nome).await;
    let cartoes = loja.cartoes(&nome);
    ok(json!({
        "projeto": e,
        "coordenador": e.chefe_geral().map(|c| c.bot.clone()),
        "conversas": filtrar_conversas(&cs, &f),
        "deslocamento_min": zylos_empresa::projeto::deslocamento_min(
            e.fuso.as_deref(),
            chrono::Utc::now()
        ),
        "contagem": contagem(&cs),
        "cartoes_abertos": cartoes.abertos(None),
        "memoria": loja.memoria(&nome),
        "avisos_esperando": loja.avisos(&nome).pendentes.len(),
    }))
}

/// Mais mensagens que uma página do chat traz.
const LIMITE_CHAT: usize = 500;

#[derive(Deserialize, Default)]
struct FiltroChat {
    /// `principal` (padrão), `todas` ou o id de uma conversa.
    #[serde(default)]
    conversa: Option<String>,
    /// Quantas mensagens devolver (1 a 500). Sem ele, devolve tudo.
    #[serde(default)]
    limite: Option<usize>,
    /// Só mensagens que vêm antes da mensagem com esse id na ordem.
    #[serde(default)]
    antes: Option<u64>,
}

fn qual_conversa(c: Option<&str>) -> Result<Option<Option<u64>>, Erro> {
    match c.unwrap_or("principal") {
        "principal" => Ok(Some(None)),
        "todas" => Ok(None),
        n => n.parse::<u64>().map(|i| Some(Some(i))).map_err(|_| {
            erro(
                StatusCode::UNPROCESSABLE_ENTITY,
                "conversa-invalida",
                format!("conversa deve ser principal, todas ou um número, não {n}"),
            )
        }),
    }
}

async fn get_chat(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Query(f): Query<FiltroChat>,
) -> Response {
    let r = loja_com(&st, &quem, &nome).and_then(|loja| {
        let filtro = qual_conversa(f.conversa.as_deref())?;
        if f.limite.is_some_and(|n| !(1..=LIMITE_CHAT).contains(&n)) {
            return Err(erro(
                StatusCode::UNPROCESSABLE_ENTITY,
                "limite-invalido",
                format!("limite deve ser de 1 a {LIMITE_CHAT}"),
            ));
        }
        // Uma a mais que o pedido, só para saber se há mais antigas.
        let pagina = zylos_empresa::indice_chat::Pagina {
            limite: f.limite.map(|n| n + 1),
            antes: f.antes,
        };
        Ok(loja.chat_pagina(&nome, filtro, pagina))
    });
    match r {
        Ok(mut m) => {
            let Some(limite) = f.limite else {
                return ok(json!({"mensagens": m}));
            };
            let ha_mais = m.len() > limite;
            if ha_mais {
                m.remove(0);
            }
            ok(json!({"mensagens": m, "ha_mais": ha_mais}))
        }
        Err(e) => resposta_erro(e),
    }
}

#[derive(Deserialize)]
struct NovaMensagem {
    texto: String,
    #[serde(default)]
    conversa: Option<u64>,
}

#[derive(Deserialize)]
struct NovaReacao {
    emoji: String,
    #[serde(default)]
    tirar: bool,
}

#[derive(Deserialize)]
struct Correcao {
    texto: String,
    nota: String,
}

async fn post_reagir(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
    Json(p): Json<NovaReacao>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("reagir no chat dos projetos");
    }
    let _g = st.areas.empresas.trava.lock().await;
    let r = loja_com(&st, &quem, &nome).and_then(|_| {
        let autor = Autor::Pessoa {
            nome: quem.dono.clone(),
        };
        coordenador::reagir(&st, &quem.tenant, &nome, id, &p.emoji, autor, p.tirar)
            .map_err(|m| erro(StatusCode::UNPROCESSABLE_ENTITY, "reacao-invalida", m))
    });
    match r {
        Ok(m) => ok(json!(m)),
        Err(e) => resposta_erro(e),
    }
}

async fn post_editar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
    Json(p): Json<Correcao>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("corrigir mensagens dos projetos");
    }
    let _g = st.areas.empresas.trava.lock().await;
    let r = loja_com(&st, &quem, &nome).and_then(|_| {
        let autor = Autor::Pessoa {
            nome: quem.dono.clone(),
        };
        coordenador::editar(&st, &quem.tenant, &nome, id, &autor, &p.texto, &p.nota)
            .map_err(|m| erro(StatusCode::UNPROCESSABLE_ENTITY, "correcao-invalida", m))
    });
    match r {
        Ok(m) => ok(json!(m)),
        Err(e) => resposta_erro(e),
    }
}

async fn post_chat(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Json(p): Json<NovaMensagem>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("escrever no chat dos projetos");
    }
    // O número da mensagem sai da última linha do chat: sem a trava, duas mensagens ao mesmo
    // tempo (ou uma mensagem e um cartão) ganhavam o mesmo número.
    let _g = st.areas.empresas.trava.lock().await;
    let r = loja_com(&st, &quem, &nome).and_then(|loja| {
        if let Some(t) = p.conversa {
            if loja.quadro(&nome).tarefa(t).is_none() {
                return Err(erro(
                    StatusCode::NOT_FOUND,
                    "conversa-inexistente",
                    format!("não há a conversa {t}"),
                ));
            }
        }
        let autor = Autor::Pessoa {
            nome: quem.dono.clone(),
        };
        let m = coordenador::postar(&st, &quem.tenant, &nome, autor, &p.texto, p.conversa, None)
            .map_err(|m| erro(StatusCode::UNPROCESSABLE_ENTITY, "mensagem-invalida", m))?;
        // F42 42.4: no chat principal o coordenador marca "recebi" (👀) até a volta dele
        // terminar. A resposta já leva a reação.
        if p.conversa.is_none() {
            if let Ok(com) = coordenador::reagir(
                &st,
                &quem.tenant,
                &nome,
                m.id,
                zylos_empresa::projeto::RECEBI,
                Autor::Coordenador,
                false,
            ) {
                return Ok(com);
            }
        }
        Ok(m)
    });
    let m = match r {
        Ok(m) => m,
        Err(e) => return resposta_erro(e),
    };
    // Daqui em diante (zerar a contagem de testes, retomar a conversa) a trava é pega de novo.
    drop(_g);
    match p.conversa {
        // No chat principal: o coordenador acorda com o que a pessoa disse.
        None => coordenador::acordar(
            &st,
            &quem,
            &nome,
            format!("{} escreveu no chat: {}", quem.dono, p.texto),
        ),
        // Numa conversa trabalhando: entra no próximo passo dela, sem parar (F32 32.11).
        // Numa conversa que já parou: ela volta a trabalhar com a mensagem.
        Some(t) => acordar_conversa(&st, &quem, &nome, t, &p.texto).await,
    }
    (StatusCode::CREATED, Json(json!(m))).into_response()
}

/// A pessoa escreveu numa conversa (no chat dela ou num artefato que ela publicou): se ela
/// está trabalhando, a mensagem entra no próximo passo; se parou, volta a trabalhar com ela.
async fn acordar_conversa(st: &ExecucoesState, quem: &Identidade, nome: &str, t: u64, texto: &str) {
    let proj = Projeto::novo(st, quem, nome);
    if let Err(e) = coordenador::zerar_testes(&proj, t).await {
        tracing::warn!(conversa = t, erro = %e, "contagem de testes não zerada");
    }
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let tarefa = loja.quadro(nome).tarefa(t).cloned();
    if let Some(x) = tarefa.as_ref().filter(|x| coordenador::rodando(st, x)) {
        coordenador::orientar_conversa(st, x, &format!("{}: {}", quem.dono, texto));
    }
    // Uma conversa importada (42.10) ainda não rodou aqui, mas tem o histórico trazido.
    let parada = tarefa.as_ref().is_some_and(|x| {
        (x.execucao_id.is_some() || loja.historico_importado(nome, t).is_some())
            && !coordenador::rodando(st, x)
    });
    if parada && tokio::runtime::Handle::try_current().is_ok() {
        let proj = Projeto::novo(st, quem, nome);
        let texto = texto.to_string();
        tokio::spawn(async move {
            if let Err(e) = coordenador::retomar_com_mensagem(&proj, t, &texto).await {
                tracing::warn!(conversa = t, erro = %e, "conversa não retomada");
            }
        });
    }
}

#[derive(Deserialize, Default)]
struct FiltroCartoes {
    #[serde(default)]
    abertos: bool,
}

async fn get_cartoes(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Query(f): Query<FiltroCartoes>,
) -> Response {
    match loja_com(&st, &quem, &nome) {
        Ok(loja) => {
            let c = loja.cartoes(&nome);
            let v: Vec<_> = if f.abertos {
                c.abertos(None).into_iter().cloned().collect()
            } else {
                c.cartoes
            };
            ok(json!({"cartoes": v}))
        }
        Err(e) => resposta_erro(e),
    }
}

async fn post_cartao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Json(c): Json<CartaoNovo>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("abrir cartões");
    }
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    let _g = st.areas.empresas.trava.lock().await;
    if let Some(t) = c.tarefa {
        if loja.quadro(&nome).tarefa(t).is_none() {
            return resposta_erro(erro(
                StatusCode::NOT_FOUND,
                "conversa-inexistente",
                format!("não há a conversa {t}"),
            ));
        }
    }
    let mut cs = loja.cartoes(&nome);
    let id = match cs.abrir(c) {
        Ok(id) => id,
        Err(m) => {
            return resposta_erro(erro(StatusCode::UNPROCESSABLE_ENTITY, "cartao-invalido", m))
        }
    };
    if let Err(m) = loja.gravar_cartoes(&nome, &cs) {
        return resposta_erro(gravacao(m));
    }
    drop(_g);
    if let Some(c) = cs.cartao(id) {
        coordenador::cartao_aberto(&st, &quem, &nome, c);
    }
    (StatusCode::CREATED, Json(json!(cs.cartao(id)))).into_response()
}

#[derive(Deserialize)]
struct Escolha {
    opcao: usize,
}

async fn post_escolher(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
    Json(p): Json<Escolha>,
) -> Response {
    if let Err(e) = loja_com(&st, &quem, &nome) {
        return resposta_erro(e);
    }
    if !quem.pode_aprovar() {
        return sem_permissao("escolher nos cartões");
    }
    match responder_cartao(&st, &quem, &nome, id, RespostaCartao::Escolher(p.opcao)).await {
        Ok(c) => ok(json!(c)),
        Err(e) => resposta_erro(e),
    }
}

/// Como a pessoa respondeu um cartão.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum RespostaCartao {
    /// A pessoa escolheu a opção (no cockpit, na caixa ou no Telegram).
    Escolher(usize),
    /// O coordenador fechou: com a opção que a pessoa deu em palavras, ou retirado.
    Fechar(Option<usize>),
}

/// Responde o cartão `id`, grava, avisa o SSE, acorda o coordenador, leva a escolha à
/// conversa e fecha o pedido na caixa única. É o caminho de toda resposta (31.5).
pub(crate) async fn responder_cartao(
    st: &ExecucoesState,
    quem: &Identidade,
    nome: &str,
    id: u64,
    r: RespostaCartao,
) -> Result<zylos_empresa::projeto::Cartao, Erro> {
    let loja = loja_com(st, quem, nome)?;
    let g = st.areas.empresas.trava.lock().await;
    let mut cs = loja.cartoes(nome);
    let feito = match r {
        RespostaCartao::Escolher(o) => cs.escolher(
            id,
            o,
            &Autor::Pessoa {
                nome: quem.dono.clone(),
            },
        ),
        RespostaCartao::Fechar(o) => cs.fechar(id, o, &quem.dono),
    };
    if let Err(m) = feito {
        let s = if cs.cartao(id).is_none() {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::CONFLICT
        };
        let codigo = match r {
            RespostaCartao::Escolher(_) => "cartao-nao-escolhido",
            RespostaCartao::Fechar(_) => "cartao-nao-fechado",
        };
        return Err(erro(s, codigo, m));
    }
    loja.gravar_cartoes(nome, &cs).map_err(gravacao)?;
    let c = cs.cartao(id).cloned().ok_or_else(|| {
        erro(
            StatusCode::NOT_FOUND,
            "cartao-inexistente",
            format!("não há o cartão {id}"),
        )
    })?;
    // 79.13: só a escolha da própria pessoa manda o recado; o coordenador fechar o cartão com
    // a opção "Mandar" não vale como sim.
    coordenador::entregar_recado(st, quem, nome, id, r == RespostaCartao::Escolher(0));
    drop(g);
    respondido(st, quem, nome, Some(&c));
    Ok(c)
}

/// Um cartão foi respondido (ou retirado): avisa o SSE e acorda o coordenador.
fn respondido(
    st: &ExecucoesState,
    quem: &Identidade,
    nome: &str,
    c: Option<&zylos_empresa::projeto::Cartao>,
) {
    let Some(c) = c else {
        return;
    };
    coordenador::publicar(st, &quem.tenant, nome, "cartao", json!(c));
    aplicar_proposta_de_memoria(st, quem, nome, c);
    let motivo = match c.opcao_em_vigor().and_then(|i| c.opcoes.get(i)) {
        Some(o) => format!(
            "{} escolheu \"{}\" no cartão #{} ({})",
            quem.dono, o.rotulo, c.id, c.pergunta
        ),
        None => format!("O cartão #{} ({}) foi retirado", c.id, c.pergunta),
    };
    coordenador::acordar(st, quem, nome, motivo);
    if tokio::runtime::Handle::try_current().is_err() {
        return;
    }
    if let Some(p) = st.seguranca.caixa.clone() {
        let (tenant, nome, id, escolhido) = (
            quem.tenant.clone(),
            nome.to_string(),
            c.id,
            c.opcao_em_vigor().is_some(),
        );
        tokio::spawn(async move { p.cartao_respondido(&tenant, &nome, id, escolhido).await });
    }
    if c.tarefa.is_some() {
        let (st, quem, nome, c) = (st.clone(), quem.clone(), nome.to_string(), c.clone());
        tokio::spawn(async move {
            coordenador::escolha_para_a_conversa(&st, &quem, &nome, &c).await;
        });
    }
}

/// O cartão era uma proposta do curador de memória (32.6): "Aplicar" grava o texto novo
/// (guardando o anterior); qualquer resposta tira a proposta da fila.
fn aplicar_proposta_de_memoria(
    st: &ExecucoesState,
    quem: &Identidade,
    nome: &str,
    c: &zylos_empresa::projeto::Cartao,
) {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let mut v = loja.propostas_memoria(nome);
    let Some(i) = v.iter().position(|p| p.cartao == c.id) else {
        return;
    };
    let proposta = v.remove(i);
    let _ = loja.gravar_propostas_memoria(nome, &v);
    if c.opcao_em_vigor() == Some(0) {
        match loja.gravar_memoria(nome, &proposta.assunto, &proposta.conteudo) {
            Ok(()) => coordenador::publicar(
                st,
                &quem.tenant,
                nome,
                "memoria",
                json!({"assunto": proposta.assunto}),
            ),
            Err(m) => {
                tracing::warn!(erro = %m, "proposta de memória não aplicada");
                // A proposta já saiu da fila com o cartão: a pessoa precisa ver que não entrou.
                let _ = coordenador::postar(
                    st,
                    &quem.tenant,
                    nome,
                    Autor::Sistema,
                    &format!(
                        "A memória \"{}\" não foi gravada ({m}); peça ao coordenador para propor de novo.",
                        proposta.assunto
                    ),
                    None,
                    None,
                );
            }
        }
    }
}

#[derive(Deserialize, Default)]
struct Fechar {
    /// A opção que a pessoa deu em palavras; sem ela, o cartão é retirado.
    #[serde(default)]
    opcao: Option<usize>,
}

async fn post_fechar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
    corpo: Option<Json<Fechar>>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("fechar cartões");
    }
    let opcao = corpo.and_then(|c| c.0.opcao);
    match responder_cartao(&st, &quem, &nome, id, RespostaCartao::Fechar(opcao)).await {
        Ok(c) => ok(json!(c)),
        Err(e) => resposta_erro(e),
    }
}

#[derive(Deserialize, Default)]
struct Parar {
    /// RFC 3339: quando a conversa volta para a lista.
    #[serde(default)]
    lembrar_em: Option<String>,
}

async fn mudar_conversa(
    st: &ExecucoesState,
    quem: &Identidade,
    nome: &str,
    id: u64,
    parar: Option<Parar>,
) -> Result<Value, Erro> {
    let loja = loja_com(st, quem, nome)?;
    if let Some(l) = parar.as_ref().and_then(|p| p.lembrar_em.as_deref()) {
        chrono::DateTime::parse_from_rfc3339(l).map_err(|_| {
            erro(
                StatusCode::UNPROCESSABLE_ENTITY,
                "data-invalida",
                format!("lembrar_em deve ser RFC 3339, não {l}"),
            )
        })?;
    }
    let _g = st.areas.empresas.trava.lock().await;
    let mut q = loja.quadro(nome);
    let t = q.tarefa(id).cloned().ok_or_else(|| {
        erro(
            StatusCode::NOT_FOUND,
            "conversa-inexistente",
            format!("não há a conversa {id}"),
        )
    })?;
    match parar {
        Some(p) => {
            if t.situacao == Situacao::Feita {
                return Err(erro(
                    StatusCode::CONFLICT,
                    "nao-da-para-parar",
                    format!("a conversa {id} já terminou"),
                ));
            }
            q.mudar(id, Situacao::Parada);
            if let Some(x) = q.tarefa_mut(id) {
                x.lembrar_em = p.lembrar_em;
            }
        }
        None => {
            if t.situacao != Situacao::Parada {
                return Err(erro(
                    StatusCode::CONFLICT,
                    "nao-esta-parada",
                    format!("a conversa {id} não está parada"),
                ));
            }
            if coordenador::ocupada(st, quem, nome, &t) {
                return Err(erro(
                    StatusCode::CONFLICT,
                    "ainda-parando",
                    format!("a conversa {id} ainda está parando; tente de novo em instantes"),
                ));
            }
            q.mudar(id, Situacao::Aberta);
            if let Some(x) = q.tarefa_mut(id) {
                x.lembrar_em = None;
            }
        }
    }
    loja.gravar_quadro(nome, &q).map_err(gravacao)?;
    let t = q.tarefa(id).cloned().unwrap_or(t);
    // 148: a execução para depois de o quadro dizer "parada", para o vigia dela não anotar falha.
    if t.situacao == Situacao::Parada && coordenador::rodando(st, &t) {
        if let Some(x) = &t.execucao_id {
            crate::execucoes_api::cancelar(st, x);
        }
    }
    let abertos: Vec<u64> = loja
        .cartoes(nome)
        .abertos(None)
        .iter()
        .filter_map(|c| c.tarefa)
        .collect();
    let v = conversa_json(st, &t, &abertos);
    coordenador::publicar(st, &quem.tenant, nome, "conversa", v.clone());
    Ok(v)
}

async fn post_parar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
    corpo: Option<Json<Parar>>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("parar conversas");
    }
    let p = corpo.map(|c| c.0).unwrap_or_default();
    match mudar_conversa(&st, &quem, &nome, id, Some(p)).await {
        Ok(v) => ok(v),
        Err(e) => resposta_erro(e),
    }
}

async fn post_retomar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("retomar conversas");
    }
    let v = match mudar_conversa(&st, &quem, &nome, id, None).await {
        Ok(v) => v,
        Err(e) => return resposta_erro(e),
    };
    // 148: a que já tinha começado volta a trabalhar de onde parou.
    let p = coordenador::Projeto::novo(&st, &quem, &nome);
    match coordenador::continuar(&p, id).await {
        Ok(()) => ok(v),
        Err(m) => resposta_erro(erro(StatusCode::CONFLICT, "nao-continuou", m)),
    }
}

/// F42 42.10: a conversa inteira (tarefa, chat e histórico da última execução) para levar a
/// outra máquina.
async fn get_exportar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("exportar conversas");
    }
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    let Some(t) = loja.quadro(&nome).tarefa(id).cloned() else {
        return resposta_erro(erro(
            StatusCode::NOT_FOUND,
            "conversa-inexistente",
            format!("não há a conversa {id}"),
        ));
    };
    let executada = coordenador::historico_da_execucao(&st, &t);
    let historico = if executada.is_empty() {
        loja.historico_importado(&nome, id).unwrap_or(Value::Null)
    } else {
        serde_json::to_value(executada).unwrap_or(Value::Null)
    };
    match loja.exportar_conversa(&nome, id, historico) {
        Ok(x) => ok(json!(x)),
        Err(m) => resposta_erro(erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "exportacao-invalida",
            m,
        )),
    }
}

/// F42 42.10: traz uma conversa exportada; ela fica parada e continua do mesmo ponto quando
/// receber uma mensagem.
async fn post_importar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Json(x): Json<zylos_empresa::projeto::ConversaExportada>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("importar conversas");
    }
    let _g = st.areas.empresas.trava.lock().await;
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    match loja.importar_conversa(&nome, &x) {
        Ok(novo) => (StatusCode::CREATED, Json(json!({"id": novo}))).into_response(),
        Err(m) => resposta_erro(erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "importacao-invalida",
            m,
        )),
    }
}

/// F42 42.14: os artefatos publicados no projeto, com os comentários.
async fn get_artefatos(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    match loja_com(&st, &quem, &nome) {
        Ok(loja) => ok(json!({"artefatos": loja.artefatos(&nome)})),
        Err(e) => resposta_erro(e),
    }
}

/// A política da página de um artefato: roda isolada (origem opaca, sem cookies nem acesso ao
/// gateway), sem buscar nada fora da própria página.
const CSP_ARTEFATO: &str = "sandbox allow-scripts allow-popups; default-src 'none'; \
     script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:; \
     media-src data:; connect-src 'none'; form-action 'none'; base-uri 'none'";

async fn get_artefato(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, slug)): Path<(String, String)>,
) -> Response {
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    let Some(html) = loja.html_do_artefato(&nome, &slug) else {
        return resposta_erro(erro(
            StatusCode::NOT_FOUND,
            "artefato-inexistente",
            format!("não há o artefato {slug}"),
        ));
    };
    (
        [
            (axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (axum::http::header::CONTENT_SECURITY_POLICY, CSP_ARTEFATO),
            (axum::http::header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (axum::http::header::REFERRER_POLICY, "no-referrer"),
        ],
        html,
    )
        .into_response()
}

#[derive(Deserialize)]
struct NovoComentario {
    texto: String,
}

/// Comentário da pessoa num artefato: fica guardado e acorda quem publicou (a conversa ou o
/// coordenador).
async fn post_comentario(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, slug)): Path<(String, String)>,
    Json(c): Json<NovoComentario>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("comentar artefatos");
    }
    let g = st.areas.empresas.trava.lock().await;
    let r = loja_com(&st, &quem, &nome).and_then(|loja| {
        let autor = Autor::Pessoa {
            nome: quem.dono.clone(),
        };
        let (artefato, comentario) = loja
            .comentar_artefato(&nome, &slug, autor.clone(), &c.texto)
            .map_err(|m| {
                if loja.artefato(&nome, &slug).is_none() {
                    erro(StatusCode::NOT_FOUND, "artefato-inexistente", m)
                } else {
                    erro(StatusCode::UNPROCESSABLE_ENTITY, "comentario-invalido", m)
                }
            })?;
        // Aparece no chat de quem publicou, para a conversa ver e a pessoa achar depois.
        let texto = format!(
            "Comentário no artefato \"{}\" (versão {}): {}",
            artefato.titulo, comentario.versao, comentario.texto
        );
        let tarefa = artefato
            .tarefa
            .filter(|t| loja.quadro(&nome).tarefa(*t).is_some());
        // O comentário já está guardado: se o chat falhar, ele continua valendo e quem
        // publicou é acordado do mesmo jeito.
        if let Err(m) = coordenador::postar(&st, &quem.tenant, &nome, autor, &texto, tarefa, None) {
            tracing::warn!(projeto = %nome, artefato = %slug, erro = %m, "comentário fora do chat");
        }
        Ok((comentario, tarefa, texto))
    });
    drop(g);
    let (com, tarefa, texto) = match r {
        Ok(x) => x,
        Err(e) => return resposta_erro(e),
    };
    match tarefa {
        Some(t) => acordar_conversa(&st, &quem, &nome, t, &texto).await,
        None => coordenador::acordar(
            &st,
            &quem,
            &nome,
            format!("{} escreveu: {texto}", quem.dono),
        ),
    }
    (StatusCode::CREATED, Json(json!(com))).into_response()
}

/// F42 42.7: os arquivos da biblioteca do projeto.
async fn get_biblioteca(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    let chat = loja.chat(&nome, None);
    let origens = zylos_empresa::projeto::origem_dos_arquivos(&chat);
    let quadro = loja.quadro(&nome);
    let (biblioteca, recusados) = loja.biblioteca_e_recusados(&nome);
    let arquivos: Vec<Value> = biblioteca
        .into_iter()
        .map(|a| {
            let origem = origens.get(a.caminho.as_str()).map(|o| {
                let titulo = o
                    .conversa
                    .and_then(|id| quadro.tarefa(id))
                    .map(|t| &t.titulo);
                json!({
                    "mensagem": o.mensagem,
                    "conversa": o.conversa,
                    "titulo": titulo,
                    "em": o.em,
                })
            });
            json!({"caminho": a.caminho, "tamanho": a.tamanho, "em": a.em, "origem": origem})
        })
        .collect();
    let fuso = loja.ler(&nome).and_then(|e| e.fuso);
    ok(json!({
        "arquivos": arquivos,
        "recusados": recusados,
        "deslocamento_min":
            zylos_empresa::projeto::deslocamento_min(fuso.as_deref(), chrono::Utc::now()),
    }))
}

/// O tipo com que um anexo é servido. HTML e SVG nunca vão como página (texto puro e imagem
/// com `nosniff`), para um anexo não rodar script no cockpit.
fn tipo_do_anexo(caminho: &str) -> &'static str {
    let ext = caminho
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match ext.as_str() {
        "md" | "txt" | "csv" | "json" | "log" | "html" | "htm" | "svg" | "rs" | "toml" => {
            "text/plain; charset=utf-8"
        }
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

async fn get_arquivo_biblioteca(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, caminho)): Path<(String, String)>,
) -> Response {
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    let nao_ha = || {
        resposta_erro(erro(
            StatusCode::NOT_FOUND,
            "anexo-inexistente",
            format!("não há o anexo {caminho}"),
        ))
    };
    let Some(arquivo) = loja.arquivo_da_biblioteca(&nome, &caminho) else {
        return nao_ha();
    };
    let Ok(bytes) = tokio::fs::read(&arquivo).await else {
        return nao_ha();
    };
    let nome_arquivo = caminho.rsplit('/').next().unwrap_or("anexo");
    let disposition = disposicao("inline", nome_arquivo);
    (
        [
            (
                axum::http::header::CONTENT_TYPE,
                tipo_do_anexo(&caminho).to_string(),
            ),
            (
                axum::http::header::X_CONTENT_TYPE_OPTIONS,
                "nosniff".to_string(),
            ),
            (axum::http::header::CONTENT_DISPOSITION, disposition),
        ],
        bytes,
    )
        .into_response()
}

/// Cabeçalho Content-Disposition só ASCII, com a forma estendida RFC 5987. `modo` é `inline` ou
/// `attachment`.
pub(crate) fn disposicao(modo: &str, nome: &str) -> String {
    let simples: String = nome
        .chars()
        .map(|c| {
            if matches!(c, ' '..='~') && !matches!(c, '"' | '\\') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let mut estendida = String::new();
    for b in nome.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            estendida.push(b as char);
        } else {
            estendida.push_str(&format!("%{b:02X}"));
        }
    }
    format!("{modo}; filename=\"{simples}\"; filename*=UTF-8''{estendida}")
}

#[derive(Deserialize)]
struct Renomear {
    titulo: String,
}

async fn post_renomear(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
    Json(r): Json<Renomear>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("renomear conversas");
    }
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    if loja.quadro(&nome).tarefa(id).is_none() {
        return resposta_erro(erro(
            StatusCode::NOT_FOUND,
            "conversa-inexistente",
            format!("não há a conversa {id}"),
        ));
    }
    let p = coordenador::Projeto::novo(&st, &quem, &nome);
    match coordenador::renomear_conversa(&p, id, &r.titulo).await {
        Ok(t) => ok(json!({"id": t.id, "titulo": t.titulo})),
        Err(m) => resposta_erro(erro(StatusCode::UNPROCESSABLE_ENTITY, "titulo-invalido", m)),
    }
}

/// Troca o modelo ou o esforço da conversa (vale na próxima execução dela).
async fn post_ajustar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
    Json(v): Json<Value>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("ajustar conversas");
    }
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    if loja.quadro(&nome).tarefa(id).is_none() {
        return resposta_erro(erro(
            StatusCode::NOT_FOUND,
            "conversa-inexistente",
            format!("não há a conversa {id}"),
        ));
    }
    let p = coordenador::Projeto::novo(&st, &quem, &nome);
    match coordenador::ajustar_conversa(&p, id, coordenador::AjusteConversa::dos_argumentos(&v))
        .await
    {
        Ok(t) => ok(json!({"id": t.id, "modelo": t.modelo, "esforco": t.esforco})),
        Err(m) => resposta_erro(erro(StatusCode::UNPROCESSABLE_ENTITY, "ajuste-invalido", m)),
    }
}

#[derive(Deserialize)]
struct Voltar {
    passo: u32,
    #[serde(default)]
    mensagem: Option<String>,
}

/// Volta a conversa a um checkpoint (um passo da execução dela) e continua dali.
async fn post_voltar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
    Json(v): Json<Voltar>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("voltar conversas");
    }
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    let Some(t) = loja.quadro(&nome).tarefa(id).cloned() else {
        return resposta_erro(erro(
            StatusCode::NOT_FOUND,
            "conversa-inexistente",
            format!("não há a conversa {id}"),
        ));
    };
    if coordenador::rodando(&st, &t) {
        return resposta_erro(erro(
            StatusCode::CONFLICT,
            "conversa-trabalhando",
            format!("a conversa {id} ainda está trabalhando; pare antes"),
        ));
    }
    let p = coordenador::Projeto::novo(&st, &quem, &nome);
    match coordenador::voltar_conversa(&p, id, v.passo, v.mensagem).await {
        Ok(t) => (
            StatusCode::ACCEPTED,
            Json(json!({"id": t.id, "execucao_id": t.execucao_id})),
        )
            .into_response(),
        Err(m) => resposta_erro(erro(StatusCode::UNPROCESSABLE_ENTITY, "nao-voltou", m)),
    }
}

/// F79.7: o que só a pessoa pode fazer neste projeto, as abertas primeiro.
async fn get_pendencias(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    let mut v = loja.pendencias(&nome);
    v.sort_by_key(|p| p.feito_em.is_some());
    ok(json!({"pendencias": v}))
}

/// F79.10: as ordens permanentes do projeto.
async fn get_ordens(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    match loja_com(&st, &quem, &nome) {
        Ok(l) => ok(json!(l.ordens(&nome))),
        Err(e) => resposta_erro(e),
    }
}

/// F79.10: muda as ordens permanentes; só os campos que vieram.
async fn put_ordens(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Json(corpo): Json<Value>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("mudar as ordens do projeto");
    }
    if let Err(e) = loja_com(&st, &quem, &nome) {
        return resposta_erro(e);
    }
    match coordenador::mudar_ordens(&Projeto::novo(&st, &quem, &nome), &corpo).await {
        Ok(o) => ok(json!(o)),
        Err(m) => resposta_erro(erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "ordens-invalidas",
            m,
        )),
    }
}

/// F79.7: a pessoa fez o que a pendência pedia.
async fn post_concluir_pendencia(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("concluir pendências");
    }
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    let _g = st.areas.empresas.trava.lock().await;
    let autor = Autor::Pessoa {
        nome: quem.dono.clone(),
    };
    match loja.concluir_pendencia(&nome, id, autor) {
        Ok(p) => ok(json!(p)),
        Err(m) => resposta_erro(erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "pendencia-invalida",
            m,
        )),
    }
}

/// Resolve a conversa: o trabalho dela acabou (a pessoa aprovou o resultado).
async fn post_concluir(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("concluir conversas");
    }
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    let v = {
        let _g = st.areas.empresas.trava.lock().await;
        let mut q = loja.quadro(&nome);
        let Some(t) = q.tarefa(id).cloned() else {
            return resposta_erro(erro(
                StatusCode::NOT_FOUND,
                "conversa-inexistente",
                format!("não há a conversa {id}"),
            ));
        };
        if coordenador::rodando(&st, &t) {
            return resposta_erro(erro(
                StatusCode::CONFLICT,
                "conversa-trabalhando",
                format!("a conversa {id} ainda está trabalhando"),
            ));
        }
        q.mudar(id, Situacao::Feita);
        if let Some(x) = q.tarefa_mut(id) {
            x.lembrar_em = None;
        }
        if let Err(m) = loja.gravar_quadro(&nome, &q) {
            return resposta_erro(gravacao(m));
        }
        let abertos: Vec<u64> = loja
            .cartoes(&nome)
            .abertos(None)
            .iter()
            .filter_map(|c| c.tarefa)
            .collect();
        conversa_json(&st, &q.tarefa(id).cloned().unwrap_or(t), &abertos)
    };
    coordenador::limpar_copia(&st, &quem.tenant, &nome, id).await;
    coordenador::publicar(&st, &quem.tenant, &nome, "conversa", v.clone());
    ok(v)
}

/// Arquiva ou desarquiva uma conversa, sem mudar a situação dela.
async fn mudar_arquivo(
    st: &ExecucoesState,
    quem: &Identidade,
    nome: &str,
    id: u64,
    arquivar: bool,
) -> Result<Value, Erro> {
    let loja = loja_com(st, quem, nome)?;
    let v = {
        let _g = st.areas.empresas.trava.lock().await;
        let mut q = loja.quadro(nome);
        let abertos: Vec<u64> = loja
            .cartoes(nome)
            .abertos(None)
            .iter()
            .filter_map(|c| c.tarefa)
            .collect();
        let t = q.tarefa_mut(id).ok_or_else(|| {
            erro(
                StatusCode::NOT_FOUND,
                "conversa-inexistente",
                format!("não há a conversa {id}"),
            )
        })?;
        if t.arquivada_em.is_some() == arquivar {
            return Ok(conversa_json(st, t, &abertos));
        }
        if arquivar {
            pode_arquivar(st, t, &abertos)?;
        }
        t.arquivada_em = arquivar.then(zylos_empresa::agora);
        let v = conversa_json(st, t, &abertos);
        loja.gravar_quadro(nome, &q).map_err(gravacao)?;
        v
    };
    coordenador::publicar(st, &quem.tenant, nome, "conversa", v.clone());
    Ok(v)
}

/// Só arquiva o que já parou e não espera ninguém.
fn pode_arquivar(st: &ExecucoesState, t: &Tarefa, abertos: &[u64]) -> Result<(), Erro> {
    if coordenador::rodando(st, t) {
        return Err(erro(
            StatusCode::CONFLICT,
            "conversa-trabalhando",
            format!("a conversa {} ainda está trabalhando", t.id),
        ));
    }
    let espera = Espera {
        execucao_esperando_pessoa: da_execucao(st, t).0,
        cartao_aberto: abertos.contains(&t.id),
    };
    if espera.cartao_aberto || !estado_conversa(t, espera).pode_arquivar() {
        return Err(erro(
            StatusCode::CONFLICT,
            "conversa-em-aberto",
            format!(
                "a conversa {} ainda espera algo: conclua, pare ou responda antes de arquivar",
                t.id
            ),
        ));
    }
    Ok(())
}

async fn responder_arquivo(
    st: ExecucoesState,
    quem: Identidade,
    (nome, id): (String, u64),
    arquivar: bool,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("arquivar conversas");
    }
    match mudar_arquivo(&st, &quem, &nome, id, arquivar).await {
        Ok(v) => ok(v),
        Err(e) => resposta_erro(e),
    }
}

async fn post_arquivar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(p): Path<(String, u64)>,
) -> Response {
    responder_arquivo(st, quem, p, true).await
}

async fn post_desarquivar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(p): Path<(String, u64)>,
) -> Response {
    responder_arquivo(st, quem, p, false).await
}

async fn get_memoria(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    match loja_com(&st, &quem, &nome) {
        Ok(loja) => ok(json!({"assuntos": loja.memoria(&nome)})),
        Err(e) => resposta_erro(e),
    }
}

fn sem_assunto(a: &str) -> Erro {
    erro(
        StatusCode::NOT_FOUND,
        "assunto-inexistente",
        format!("não há memória sobre {a}"),
    )
}

async fn get_assunto(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, assunto)): Path<(String, String)>,
) -> Response {
    let r = loja_com(&st, &quem, &nome).and_then(|loja| {
        loja.ler_memoria(&nome, &assunto)
            .ok_or_else(|| sem_assunto(&assunto))
    });
    match r {
        Ok(t) => ok(json!({
            "assunto": assunto,
            "texto": t,
            "versao": versao::de(&t),
        })),
        Err(e) => resposta_erro(e),
    }
}

#[derive(Deserialize)]
struct TextoMemoria {
    texto: String,
    /// A versão que quem grava leu (75.9); `nova` = o assunto ainda não existe.
    /// Sem versão (ausente ou vazia) só cria: gravar por cima de outro texto
    /// exige ter lido antes.
    versao: Option<String>,
}

async fn put_assunto(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, assunto)): Path<(String, String)>,
    Json(p): Json<TextoMemoria>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("gravar a memória dos projetos");
    }
    let versao_lida = p.versao.as_deref().filter(|v| !v.trim().is_empty());
    let sem_versao = versao_lida.is_none();
    let esperada = Esperada::de_texto(versao_lida.or(Some("nova")));
    let r = loja_com(&st, &quem, &nome).and_then(|loja| {
        let gravado = match loja.gravar_memoria_se(&nome, &assunto, &p.texto, &esperada) {
            Err(ErroEscrita::Conflito { atual: Some(atual) })
                if sem_versao && atual.trim() == p.texto.trim() =>
            {
                Ok(versao::de(&atual))
            }
            r => r,
        };
        gravado.map_err(|e| {
            let (status, tipo) = match e {
                ErroEscrita::Conflito { .. } => (StatusCode::CONFLICT, "memoria-conflito"),
                _ => (StatusCode::UNPROCESSABLE_ENTITY, "memoria-invalida"),
            };
            erro(status, tipo, e.to_string())
        })
    });
    match r {
        Ok(v) => ok(json!({"assunto": assunto, "gravado": true, "versao": v})),
        Err(e) => resposta_erro(e),
    }
}

async fn delete_assunto(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, assunto)): Path<(String, String)>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("apagar a memória dos projetos");
    }
    let r = loja_com(&st, &quem, &nome).and_then(|loja| {
        if loja.apagar_memoria(&nome, &assunto) {
            Ok(())
        } else {
            Err(sem_assunto(&assunto))
        }
    });
    match r {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => resposta_erro(e),
    }
}

/// Último acesso de cada pessoa (tenant + dono) a cada projeto.
fn chave_presenca(quem: &Identidade, nome: &str) -> String {
    format!("{}\u{1f}{}\u{1f}{nome}", quem.tenant, quem.dono)
}

async fn post_presenca(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    let agora = chrono::Utc::now();
    let chave = chave_presenca(&quem, &nome);
    let antes = st.areas.empresas.presencas.insert(chave, agora);
    let estava_fora = esta_fora(antes, agora, MINUTOS_FORA);
    let _g = st.areas.empresas.trava.lock().await;
    let mut f = loja.avisos(&nome);
    let resumo = if estava_fora { f.voltou() } else { None };
    if resumo.is_some() {
        if let Err(m) = loja.gravar_avisos(&nome, &f) {
            return resposta_erro(gravacao(m));
        }
    }
    ok(json!({"estava_fora": estava_fora, "resumo": resumo}))
}

/// F44.11: o que precisa da pessoa em três listas (resposta, decisão, mudança), até 5 por
/// lista, cada item com a fonte. Só lê: não envia nada nem esvazia a fila de avisos. Aviso
/// de uma conversa que já não espera a pessoa (ela respondeu, a conversa seguiu) não aparece.
async fn get_precisa_de_mim(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    use std::collections::BTreeSet;
    use zylos_empresa::precisa_de_mim::{self, Item, Lista};
    let loja = match loja_com(&st, &quem, &nome) {
        Ok(l) => l,
        Err(e) => return resposta_erro(e),
    };
    let cs = conversas(&st, &loja, &nome).await;
    let esperando = |estado: &Value| {
        *estado == json!(EstadoConversa::PrecisaDeVoce)
            || *estado == json!(EstadoConversa::ProntaParaRevisao)
    };
    let feitos: BTreeSet<String> = cs
        .iter()
        .filter(|c| !esperando(&c["estado"]))
        .filter_map(|c| c["id"].as_u64())
        .map(|t| format!("conversa:{t}"))
        .collect();
    let link = |t: Option<u64>| match t {
        Some(t) => format!("/projetos/{nome}/conversas/{t}"),
        None => format!("/projetos/{nome}"),
    };
    let avisos = loja.avisos(&nome).pendentes;
    // O que mudou não some quando a conversa segue: só as decisões são conferidas. Cartão
    // aberto de uma conversa tem a chave dela, e o mais novo dos dois fica.
    let mut itens: Vec<Item> = precisa_de_mim::de_avisos(&avisos, &link)
        .into_iter()
        .map(|mut i| {
            if i.lista == Lista::Mudanca {
                i.chave = format!("mudou:{}", i.chave);
            }
            i
        })
        .collect();
    itens.extend(loja.cartoes(&nome).abertos(None).into_iter().map(|c| {
        Item {
            lista: Lista::Decisao,
            chave: c
                .tarefa
                .map(|t| format!("conversa:{t}"))
                .unwrap_or_else(|| format!("cartao:{}", c.id)),
            titulo: c.pergunta.clone(),
            fonte: format!("/projetos/{nome}/cartoes/{}", c.id),
            em: c.criado_em.clone(),
        }
    }));
    let r = precisa_de_mim::montar(&itens, &feitos);
    ok(json!({"texto": precisa_de_mim::texto(&r), "listas": r}))
}

/// A pessoa está olhando este projeto agora? (usado por quem gera avisos).
pub fn pessoa_presente(st: &ExecucoesState, quem: &Identidade, nome: &str) -> bool {
    let u = st
        .areas
        .empresas
        .presencas
        .get(&chave_presenca(quem, nome))
        .map(|v| *v.value());
    !esta_fora(u, chrono::Utc::now(), MINUTOS_FORA)
}

async fn get_eventos(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    if let Err(e) = loja_com(&st, &quem, &nome) {
        return resposta_erro(e);
    }
    let mut rx = coordenador::assinar(&st, &quem.tenant, &nome);
    let fluxo = async_stream::stream! {
        loop {
            match rx.recv().await {
                Ok(v) => {
                    let tipo = v["tipo"].as_str().unwrap_or("evento").to_string();
                    yield Ok::<_, std::convert::Infallible>(
                        Event::default().event(tipo).data(v["dados"].to_string()),
                    );
                }
                // Quem ficou para trás perde os mais velhos e segue (o GET dá o estado).
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    };
    Sse::new(fluxo)
        .keep_alive(KeepAlive::default())
        .into_response()
}
