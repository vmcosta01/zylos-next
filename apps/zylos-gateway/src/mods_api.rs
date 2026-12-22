//! Rotas HTTP e cache dos mods wasm do gateway.
//!
//! Rotas (todas exigem que quem chama administre a instalacao):
//! - `GET  /mods`               lista mods, desligados, nativos e avisos
//! - `GET  /mods/comandos`      lista comandos
//! - `POST /mods/comandos/rodar` roda um comando
//! - `GET  /mods/status`        status de cada mod
//! - `POST /mods/ligar`         liga um mod ou nativo
//! - `POST /mods/desligar`      desliga um mod ou nativo
//! - `POST /mods/modo-seguro`   liga/desliga o modo seguro
//! - `GET  /mods/telas`          telas declarativas (painel, faixa, pensando)
//! - `POST /mods/telas/acao`     clique num botão de tela
//! - `GET  /mods/temas`, `GET /mods/estilos`  temas e estilos de resposta
//!
//! Os erros já saem como `Response` pronta, o mesmo padrão das outras rotas.
#![allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;

use crate::bots_api::{ambiente, BotsState};
use crate::identidade::Identidade;

type CacheMods = std::sync::Mutex<HashMap<Option<PathBuf>, Arc<zylos_mods::Gerente>>>;
static MODS: OnceLock<CacheMods> = OnceLock::new();

/// O gerente dos mods do usuário (+ do projeto, se houver), já recarregado do disco. `None` se o carregamento falhou.
pub async fn gerente(projeto: Option<PathBuf>) -> Option<(Arc<zylos_mods::Gerente>, Vec<String>)> {
    let casa = zylos_pensar::casa_zylos(&ambiente);
    // Rede criada antes do spawn_blocking (RedeReal exige runtime tokio).
    let http: Arc<dyn zylos_mods::ClienteHttp> = match zylos_mods::caixa::RedeReal::novo() {
        Ok(r) => Arc::new(r),
        Err(_) => Arc::new(zylos_mods::SemRede),
    };
    let projeto_clonado = projeto.clone();
    tokio::task::spawn_blocking(move || {
        let cache = MODS.get_or_init(|| Mutex::new(HashMap::new()));
        // O lock só cobre a consulta e a inserção: compilar wasm (carregar/recarregar) roda
        // fora dele, para um projeto não travar as execuções dos outros.
        let ja = match cache.lock() {
            Ok(g) => g.get(&projeto_clonado).cloned(),
            Err(_) => {
                tracing::warn!("mods: cache de gerentes envenenado; carregando sem cache");
                None
            }
        };
        if let Some(g) = ja {
            let (avisos, _) = g.recarregar();
            return Some((g, avisos));
        }
        let (gerente, avisos) = zylos_mods::Gerente::carregar(zylos_mods::Opcoes {
            casa,
            projeto: projeto_clonado.clone(),
            modo_seguro: false,
            http,
        });
        let gerente = Arc::new(gerente);
        if let Ok(mut c) = cache.lock() {
            // Se outra execução carregou ao mesmo tempo, fica o primeiro (mesmo disco).
            let g = c
                .entry(projeto_clonado)
                .or_insert_with(|| gerente.clone())
                .clone();
            return Some((g, avisos));
        }
        Some((gerente, avisos))
    })
    .await
    .map_err(|e| tracing::warn!("mods: o carregamento parou no meio: {e}"))
    .ok()
    .flatten()
}

// ===== Ponte de ferramenta =====

/// Transforma uma ferramenta de mod em ferramenta do bot.
pub struct FerramentaDoMod {
    gerente: Arc<zylos_mods::Gerente>,
    mod_nome: String,
    perfil: zylos_ferramentas::Perfil,
}

#[async_trait::async_trait]
impl zylos_ferramentas::Ferramenta for FerramentaDoMod {
    fn perfil(&self) -> &zylos_ferramentas::Perfil {
        &self.perfil
    }

    async fn executar(
        &self,
        argumentos: serde_json::Value,
        _ctx: &zylos_ferramentas::Contexto,
    ) -> Result<zylos_ferramentas::Saida, zylos_ferramentas::ErroFerramenta> {
        let gerente = self.gerente.clone();
        let mod_nome = self.mod_nome.clone();
        let nome = self.perfil.nome.clone();
        let quem = mod_nome.clone();
        let resultado = tokio::task::spawn_blocking(move || {
            gerente.rodar_ferramenta(&mod_nome, &nome, &argumentos)
        })
        .await;
        match resultado {
            Ok(Ok(texto)) => Ok(zylos_ferramentas::Saida::texto(texto)),
            Ok(Err(m)) => Err(zylos_ferramentas::ErroFerramenta::falhou(format!(
                "mod {quem}: {m}"
            ))),
            Err(_) => Err(zylos_ferramentas::ErroFerramenta::falhou(
                "o mod parou no meio",
            )),
        }
    }
}

/// Registra as ferramentas dos mods; nome já existente no registro é pulado com aviso (a nativa
/// vence). `permite(nome, efeito)` aplica as regras do bot (lista de ferramentas liberadas, pasta
/// só de leitura). Devolve quantas entraram.
pub fn registrar_ferramentas(
    reg: &mut zylos_ferramentas::Registro,
    gerente: &Arc<zylos_mods::Gerente>,
    permite: impl Fn(&str, zylos_ferramentas::Efeito) -> bool,
) -> usize {
    let mut entraram = 0;
    for f in gerente.ferramentas() {
        if reg.nomes().any(|n| n == f.nome) {
            tracing::warn!(
                "mods: ferramenta '{}' do mod '{}' pulada: já existe uma nativa com esse nome",
                f.nome,
                f.mod_nome
            );
            continue;
        }
        let efeito = if f.usa_rede {
            zylos_ferramentas::Efeito::EscritaExterna
        } else {
            zylos_ferramentas::Efeito::Leitura
        };
        if !permite(&f.nome, efeito) {
            continue;
        }
        let perfil = zylos_ferramentas::Perfil::novo(
            f.nome.clone(),
            format!("[mod {}] {}", f.mod_nome, f.descricao),
            f.esquema.clone(),
            efeito,
        );
        let ferramenta = FerramentaDoMod {
            gerente: gerente.clone(),
            mod_nome: f.mod_nome.clone(),
            perfil,
        };
        if reg.registrar(ferramenta).is_ok() {
            entraram += 1;
        }
    }
    entraram
}

// ===== Recursos nativos desligáveis =====

/// Tira do registro as ferramentas dos recursos nativos que o dono desligou (`zylos mods desligar nativo:x`).
pub fn aplicar_nativos(reg: &mut zylos_ferramentas::Registro, casa: &Path) {
    let prefixos_por_nativo: &[(&str, &[&str])] = &[
        ("memoria", &["memoria."]),
        ("busca-web", &["web."]),
        ("modo-codigo", &["codigo.executar"]),
        (
            "lsp",
            &[
                "codigo.definicao",
                "codigo.diagnosticos",
                "codigo.referencias",
            ],
        ),
    ];
    let nomes: Vec<String> = reg.nomes().map(|n| n.to_string()).collect();
    for (nativo, prefixos) in prefixos_por_nativo {
        if zylos_mods::nativo_ligado(casa, nativo) {
            continue;
        }
        for nome in &nomes {
            if prefixos.iter().any(|p| nome.starts_with(p)) {
                reg.remover_prefixo(nome);
            }
        }
    }
}

// ===== Rotas =====

fn erro(status: axum::http::StatusCode, tipo: &str, titulo: &str, detalhe: String) -> Response {
    (
        status,
        Json(json!({"type": tipo, "title": titulo, "detail": detalhe})),
    )
        .into_response()
}

#[derive(Deserialize)]
pub struct ConsultaProjeto {
    projeto: Option<PathBuf>,
}

fn validar_projeto(projeto: &Option<PathBuf>) -> Result<(), Response> {
    if let Some(p) = projeto {
        if !p.is_absolute() || !p.is_dir() {
            return Err(erro(
                StatusCode::UNPROCESSABLE_ENTITY,
                "projeto-invalido",
                "Projeto inválido",
                "O parâmetro `projeto` precisa ser um caminho absoluto para uma pasta existente."
                    .into(),
            ));
        }
    }
    Ok(())
}

fn nome_valido(nome: &str) -> bool {
    match nome.strip_prefix("nativo:") {
        Some(resto) => corpo_valido(resto),
        None => corpo_valido(nome),
    }
}

fn corpo_valido(nome: &str) -> bool {
    !nome.is_empty()
        && nome.len() <= 64
        && nome
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

#[derive(Deserialize)]
pub struct CorpoComando {
    comando: String,
    #[serde(default)]
    args: String,
    projeto: Option<PathBuf>,
}

pub async fn get_mods(
    State(_st): State<BotsState>,
    quem: Identidade,
    Query(q): Query<ConsultaProjeto>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "Apenas quem administra a instalação pode ver os mods.".into(),
        );
    }
    if let Err(r) = validar_projeto(&q.projeto) {
        return r;
    }
    let casa = zylos_pensar::casa_zylos(&ambiente);
    let Some((gerente, avisos)) = gerente(q.projeto.clone()).await else {
        return erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "Não foi possível carregar os mods.".into(),
        );
    };
    let casa_clonada = casa.clone();
    let dados = tokio::task::spawn_blocking(move || {
        let modo_seguro = gerente.modo_seguro();
        let lista = gerente.lista();
        let desligados: Vec<String> = zylos_mods::desligados(&casa_clonada).into_iter().collect();
        let nativos = zylos_mods::nativos(&casa_clonada);
        (modo_seguro, lista, desligados, nativos)
    })
    .await;
    match dados {
        Ok((modo_seguro, lista, desligados, nativos)) => Json(json!({
            "modo_seguro": modo_seguro,
            "mods": lista,
            "desligados": desligados,
            "nativos": nativos,
            "avisos": avisos,
        }))
        .into_response(),
        Err(_) => erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "Erro ao ler o estado dos mods.".into(),
        ),
    }
}

pub async fn get_comandos(
    State(_st): State<BotsState>,
    quem: Identidade,
    Query(q): Query<ConsultaProjeto>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "Apenas quem administra a instalação pode ver os comandos.".into(),
        );
    }
    if let Err(r) = validar_projeto(&q.projeto) {
        return r;
    }
    let Some((gerente, _)) = gerente(q.projeto).await else {
        return erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "Não foi possível carregar os mods.".into(),
        );
    };
    let g = gerente.clone();
    let comandos = tokio::task::spawn_blocking(move || g.comandos()).await;
    match comandos {
        Ok(c) => Json(json!({"comandos": c})).into_response(),
        Err(_) => erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "Erro ao listar comandos.".into(),
        ),
    }
}

pub async fn post_rodar_comando(
    State(_st): State<BotsState>,
    quem: Identidade,
    Json(corpo): Json<CorpoComando>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "Apenas quem administra a instalação pode rodar comandos.".into(),
        );
    }
    if let Err(r) = validar_projeto(&corpo.projeto) {
        return r;
    }
    let Some((gerente, _)) = gerente(corpo.projeto).await else {
        return erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "Não foi possível carregar os mods.".into(),
        );
    };
    let comando = corpo.comando;
    let args = corpo.args;
    let g = gerente.clone();
    let resultado = tokio::task::spawn_blocking(move || g.rodar_comando(&comando, &args)).await;
    match resultado {
        Ok(Ok(texto)) => Json(json!({"texto": texto})).into_response(),
        Ok(Err(m)) => erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "comando-falhou",
            "Comando falhou",
            m,
        ),
        Err(_) => erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "A tarefa do comando parou no meio.".into(),
        ),
    }
}

pub async fn get_status(
    State(_st): State<BotsState>,
    quem: Identidade,
    Query(q): Query<ConsultaProjeto>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "Apenas quem administra a instalação pode ver o status.".into(),
        );
    }
    if let Err(r) = validar_projeto(&q.projeto) {
        return r;
    }
    let Some((gerente, _)) = gerente(q.projeto).await else {
        return erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "Não foi possível carregar os mods.".into(),
        );
    };
    let g = gerente.clone();
    let status = tokio::task::spawn_blocking(move || g.status()).await;
    match status {
        Ok(s) => Json(json!({"status": s})).into_response(),
        Err(_) => erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "Erro ao ler o status.".into(),
        ),
    }
}

#[derive(Deserialize)]
pub struct CorpoNome {
    nome: String,
}

fn nativo_existe(nome: &str) -> bool {
    zylos_mods::NATIVOS.iter().any(|(n, _)| *n == nome)
}

pub async fn post_ligar(
    State(_st): State<BotsState>,
    quem: Identidade,
    Json(corpo): Json<CorpoNome>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "Apenas quem administra a instalação pode ligar mods.".into(),
        );
    }
    if !nome_valido(&corpo.nome) {
        return erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "nome-invalido",
            "Nome inválido",
            "O nome precisa seguir `[a-z0-9-]{1,64}` ou `nativo:` + isso.".into(),
        );
    }
    let casa = zylos_pensar::casa_zylos(&ambiente);
    if let Some(nativo) = corpo.nome.strip_prefix("nativo:") {
        if !nativo_existe(nativo) {
            return erro(
                StatusCode::UNPROCESSABLE_ENTITY,
                "nome-invalido",
                "Nome inválido",
                format!("Nativo desconhecido: {nativo}."),
            );
        }
        let casa_c = casa.clone();
        let nativo_c = nativo.to_string();
        let resultado = tokio::task::spawn_blocking(move || -> Result<(), Response> {
            let mut desligados: BTreeSet<String> = zylos_mods::desligados(&casa_c);
            if desligados.remove(&nativo_c) {
                zylos_mods::gravar_desligados(&casa_c, &desligados).map_err(|e| {
                    erro(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "mods-falhou",
                        "Falha nos mods",
                        e.to_string(),
                    )
                })?;
            }
            Ok(())
        })
        .await;
        return match resultado {
            Ok(Ok(())) => Json(json!({"ok": true})).into_response(),
            Ok(Err(r)) => r,
            Err(_) => erro(
                StatusCode::INTERNAL_SERVER_ERROR,
                "mods-falhou",
                "Falha nos mods",
                "A tarefa parou no meio.".into(),
            ),
        };
    }
    let Some((gerente, _)) = gerente(None).await else {
        return erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "Não foi possível carregar os mods.".into(),
        );
    };
    let g = gerente.clone();
    let nome = corpo.nome.clone();
    let resultado = tokio::task::spawn_blocking(move || -> Result<(), String> {
        g.ligar(&nome).map_err(|e| e.to_string())?;
        g.recarregar();
        Ok(())
    })
    .await;
    match resultado {
        Ok(Ok(())) => Json(json!({"ok": true})).into_response(),
        Ok(Err(m)) => erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "mods-falhou",
            "Falha nos mods",
            m,
        ),
        Err(_) => erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "A tarefa parou no meio.".into(),
        ),
    }
}

pub async fn post_desligar(
    State(_st): State<BotsState>,
    quem: Identidade,
    Json(corpo): Json<CorpoNome>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "Apenas quem administra a instalação pode desligar mods.".into(),
        );
    }
    if !nome_valido(&corpo.nome) {
        return erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "nome-invalido",
            "Nome inválido",
            "O nome precisa seguir `[a-z0-9-]{1,64}` ou `nativo:` + isso.".into(),
        );
    }
    let casa = zylos_pensar::casa_zylos(&ambiente);
    if let Some(nativo) = corpo.nome.strip_prefix("nativo:") {
        if !nativo_existe(nativo) {
            return erro(
                StatusCode::UNPROCESSABLE_ENTITY,
                "nome-invalido",
                "Nome inválido",
                format!("Nativo desconhecido: {nativo}."),
            );
        }
        let casa_c = casa.clone();
        let nativo_c = nativo.to_string();
        let resultado = tokio::task::spawn_blocking(move || -> Result<(), Response> {
            let mut desligados: BTreeSet<String> = zylos_mods::desligados(&casa_c);
            desligados.insert(nativo_c);
            zylos_mods::gravar_desligados(&casa_c, &desligados).map_err(|e| {
                erro(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "mods-falhou",
                    "Falha nos mods",
                    e.to_string(),
                )
            })?;
            Ok(())
        })
        .await;
        return match resultado {
            Ok(Ok(())) => Json(json!({"ok": true})).into_response(),
            Ok(Err(r)) => r,
            Err(_) => erro(
                StatusCode::INTERNAL_SERVER_ERROR,
                "mods-falhou",
                "Falha nos mods",
                "A tarefa parou no meio.".into(),
            ),
        };
    }
    let Some((gerente, _)) = gerente(None).await else {
        return erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "Não foi possível carregar os mods.".into(),
        );
    };
    let g = gerente.clone();
    let nome = corpo.nome.clone();
    let resultado = tokio::task::spawn_blocking(move || g.desligar(&nome)).await;
    match resultado {
        Ok(Ok(())) => Json(json!({"ok": true})).into_response(),
        Ok(Err(m)) => erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "mods-falhou",
            "Falha nos mods",
            m.to_string(),
        ),
        Err(_) => erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "A tarefa parou no meio.".into(),
        ),
    }
}

#[derive(Deserialize)]
pub struct CorpoModoSeguro {
    ligado: bool,
}

pub async fn post_modo_seguro(
    State(_st): State<BotsState>,
    quem: Identidade,
    Json(corpo): Json<CorpoModoSeguro>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "Apenas quem administra a instalação pode mudar o modo seguro.".into(),
        );
    }
    let casa = zylos_pensar::casa_zylos(&ambiente);
    if corpo.ligado {
        let Some((gerente, _)) = gerente(None).await else {
            return erro(
                StatusCode::INTERNAL_SERVER_ERROR,
                "mods-falhou",
                "Falha nos mods",
                "Não foi possível carregar os mods.".into(),
            );
        };
        let g = gerente.clone();
        let resultado = tokio::task::spawn_blocking(move || g.desligar_todos()).await;
        return match resultado {
            Ok(Ok(())) => Json(json!({"modo_seguro": true})).into_response(),
            Ok(Err(m)) => erro(
                StatusCode::INTERNAL_SERVER_ERROR,
                "mods-falhou",
                "Falha nos mods",
                m.to_string(),
            ),
            Err(_) => erro(
                StatusCode::INTERNAL_SERVER_ERROR,
                "mods-falhou",
                "Falha nos mods",
                "A tarefa parou no meio.".into(),
            ),
        };
    }
    let arquivo = casa.join("mods-modo-seguro");
    let resultado = tokio::task::spawn_blocking(move || -> std::io::Result<()> {
        match std::fs::remove_file(&arquivo) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        }
    })
    .await;
    if let Ok(Err(e)) = &resultado {
        return erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            e.to_string(),
        );
    }
    if resultado.is_err() {
        return erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "A tarefa parou no meio.".into(),
        );
    }
    let Some((gerente, _)) = gerente(None).await else {
        return erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "Não foi possível carregar os mods.".into(),
        );
    };
    let g = gerente.clone();
    let _ = tokio::task::spawn_blocking(move || g.recarregar()).await;
    Json(json!({"modo_seguro": false})).into_response()
}

// ===== Telas, temas e estilos (41.5, 41.12, 41.13) =====

#[derive(Deserialize)]
pub struct ConsultaTelas {
    lugar: String,
    projeto: Option<PathBuf>,
}

#[derive(Deserialize)]
pub struct CorpoAcaoTela {
    #[serde(rename = "mod")]
    mod_nome: String,
    lugar: String,
    acao: String,
    projeto: Option<PathBuf>,
}

/// Começo comum das rotas de leitura: confere quem chama e o projeto e devolve o gerente.
async fn gerente_para(
    quem: &Identidade,
    projeto: Option<PathBuf>,
) -> Result<Arc<zylos_mods::Gerente>, Response> {
    if !quem.administra_a_instalacao() {
        return Err(erro(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "Apenas quem administra a instalação pode usar os mods.".into(),
        ));
    }
    validar_projeto(&projeto)?;
    match gerente(projeto).await {
        Some((g, _)) => Ok(g),
        None => Err(erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "mods-falhou",
            "Falha nos mods",
            "Não foi possível carregar os mods.".into(),
        )),
    }
}

fn parou_no_meio() -> Response {
    erro(
        StatusCode::INTERNAL_SERVER_ERROR,
        "mods-falhou",
        "Falha nos mods",
        "A tarefa parou no meio.".into(),
    )
}

/// `GET /mods/telas?lugar=painel|faixa|pensando` — as telas (descrições, nunca HTML) dos mods.
pub async fn get_telas(
    State(_st): State<BotsState>,
    quem: Identidade,
    Query(q): Query<ConsultaTelas>,
) -> Response {
    let g = match gerente_para(&quem, q.projeto).await {
        Ok(g) => g,
        Err(r) => return r,
    };
    let lugar = q.lugar;
    match tokio::task::spawn_blocking(move || g.telas(&lugar, &serde_json::Value::Null)).await {
        Ok(t) => Json(json!({"telas": t})).into_response(),
        Err(_) => parou_no_meio(),
    }
}

/// `POST /mods/telas/acao` — clique num botão de uma tela de mod; devolve a tela nova.
pub async fn post_acao_tela(
    State(_st): State<BotsState>,
    quem: Identidade,
    Json(c): Json<CorpoAcaoTela>,
) -> Response {
    let g = match gerente_para(&quem, c.projeto).await {
        Ok(g) => g,
        Err(r) => return r,
    };
    let (m, l, a) = (c.mod_nome, c.lugar, c.acao);
    match tokio::task::spawn_blocking(move || g.acao_tela(&m, &l, &a)).await {
        Ok(Ok(t)) => Json(json!({"tela": t})).into_response(),
        Ok(Err(motivo)) => erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "acao-falhou",
            "A ação do mod falhou",
            motivo,
        ),
        Err(_) => parou_no_meio(),
    }
}

/// `GET /mods/temas` — temas entregues pelos mods (só cores e fontes conferidas).
pub async fn get_temas(
    State(_st): State<BotsState>,
    quem: Identidade,
    Query(q): Query<ConsultaProjeto>,
) -> Response {
    let g = match gerente_para(&quem, q.projeto).await {
        Ok(g) => g,
        Err(r) => return r,
    };
    match tokio::task::spawn_blocking(move || g.temas()).await {
        Ok(t) => Json(json!({"temas": t})).into_response(),
        Err(_) => parou_no_meio(),
    }
}

/// `GET /mods/estilos` — estilos de resposta dos mods, com o custo extra em tokens por turno.
pub async fn get_estilos(
    State(_st): State<BotsState>,
    quem: Identidade,
    Query(q): Query<ConsultaProjeto>,
) -> Response {
    let g = match gerente_para(&quem, q.projeto).await {
        Ok(g) => g,
        Err(r) => return r,
    };
    match tokio::task::spawn_blocking(move || g.estilos()).await {
        Ok(e) => Json(json!({"estilos": e})).into_response(),
        Err(_) => parou_no_meio(),
    }
}

// ===== Mods sem tela (41.15) =====

/// Comando de mod digitado num canal (Telegram etc.): responde direto, sem passar pelo modelo.
/// `None` = não é comando de mod (a mensagem segue para o bot como sempre). Só os mods do
/// usuário valem aqui (o canal não tem pasta de projeto).
pub async fn comando_no_canal(msg: &str) -> Option<String> {
    let resto = msg.trim().strip_prefix('/')?;
    let (cmd, args) = resto.split_once(char::is_whitespace).unwrap_or((resto, ""));
    // O Telegram manda `/oi@nome_do_bot` em grupos.
    let cmd = cmd.split('@').next().unwrap_or(cmd);
    if cmd.is_empty() {
        return None;
    }
    let (g, _) = gerente(None).await?;
    let nome = cmd.rsplit(':').next().unwrap_or(cmd);
    if !g.comandos().iter().any(|c| c.nome == nome) {
        return None;
    }
    let (c, a) = (cmd.to_string(), args.trim().to_string());
    let resposta = tokio::task::spawn_blocking(move || g.rodar_comando(&c, &a)).await;
    Some(match resposta {
        Ok(Ok(t)) => t,
        Ok(Err(e)) => format!("O comando /{cmd} falhou: {e}"),
        Err(_) => format!("O comando /{cmd} parou no meio."),
    })
}

#[cfg(test)]
mod testes {
    use super::nome_valido;

    #[test]
    fn nomes_bons() {
        assert!(nome_valido("meu-mod"));
        assert!(nome_valido("a"));
        assert!(nome_valido("nativo:memoria"));
        assert!(nome_valido("nativo:busca-web"));
        assert!(nome_valido("abc123"));
    }

    #[test]
    fn nomes_ruins() {
        assert!(!nome_valido(""));
        assert!(!nome_valido("Meu-Mod"));
        assert!(!nome_valido("com espaço"));
        assert!(!nome_valido("com_ponto"));
        assert!(!nome_valido("nativo:"));
        assert!(!nome_valido("nativo:Com-Grande"));
        assert!(!nome_valido(&"a".repeat(65)));
        assert!(!nome_valido(&format!("nativo:{}", "a".repeat(65))));
    }
}
