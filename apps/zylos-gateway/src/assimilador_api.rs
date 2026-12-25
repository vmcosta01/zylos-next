//! Assimilador pelo gateway (F33 trilha B: 33.9, 33.10, 34.4 e 34.8).
//!
//! ## Endpoints (sob `/api/v1`, só administrador)
//! - `POST /skills/from-cli` `{ "binary": "ffmpeg", "previa": false }`: lê o `--help` da CLI,
//!   gera a skill, verifica rodando e grava em `<pasta de skills>/cli/cli-<bin>/SKILL.md`. Com
//!   `previa`, só devolve o `SKILL.md` sem gravar. Verificação que falha = `422` com os casos.
//! - `POST /skills/:nome/assimilate` `{ programa, args, arquivos, entradas, regras_http, fuzz,
//!   consentir }`: inspeciona a pasta da skill instalada (SHA-256, dependências, sinais de
//!   risco). Sem consentimento para este SHA, devolve `409` com o que viu e não roda nada. Com
//!   consentimento, grava o comportamento do original (dublês HTTP e SMTP), salva em
//!   `<ZYLOS_SKILLS_DIR>/assimilador/<nome>/` e roda o self-test. Com `so_inspecionar`, só
//!   devolve o que viu (para a tela pedir o consentimento).
//! - `POST /skills/:nome/assimilate/porte` `{ "wasm_base64": "..." }`: roda o portão contra o
//!   plugin enviado e grava uma linha em `audit.jsonl`. Se passar, guarda o candidato pelo SHA e
//!   abre um pedido na caixa única de aprovações (`skills.instalar_plugin`, categoria `deploy`,
//!   que nenhuma regra aprova sozinha), com o resultado do portão no cartão (33.12).
//! - `POST /skills/:nome/assimilate/instalar` `{ "aprovacao_id": "..." }`: só com o pedido
//!   aprovado, copia o candidato (conferindo o SHA) para `<pasta de skills>/plugins/<nome>/`,
//!   com `plugin.json` e `PROMOCAO.md` (rascunho do PR que traria o código ao núcleo). O
//!   plugin nunca entra no núcleo sozinho.

use std::path::{Path, PathBuf};

use axum::{
    extract::{Path as UrlPath, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use base64::Engine as _;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_assimilator::entrada;
use zylos_assimilator::porte_wasm::PorteWasm;
use zylos_assimilator::rules::{auditar, Regras};

/// A trilha de auditoria não pode ter buraco calado: se a linha não grava, fica no log de erro.
fn auditar_ou_avisar(pasta: &Path, linha: &Value) {
    if let Err(e) = auditar(pasta, linha) {
        tracing::error!(erro = %e, "assimilador: auditoria não gravou");
    }
}
use zylos_assimilator::selftest::selftest;
use zylos_assimilator::{
    gate, record, ComandoOriginal, GateOpts, HttpResponseRule, OpcoesGravacao, Recording,
};

use crate::identidade::IdentidadeAdmin;
use crate::skills_api::{nome_valido, SkillsState};

const MAX_ENTRADAS: usize = 200;
const MAX_FUZZ: usize = 200;
const MAX_WASM: usize = 16 * 1024 * 1024;

fn problema(status: StatusCode, corpo: Value) -> Response {
    (status, Json(corpo)).into_response()
}

#[derive(Debug, Deserialize)]
pub struct PedidoCli {
    pub binary: String,
    #[serde(default)]
    pub previa: bool,
}

/// Gera, verifica e (se não for prévia) grava a skill da CLI. Devolve `(status, corpo)`.
pub fn skill_da_cli(raiz: Option<&Path>, p: &PedidoCli) -> (StatusCode, Value) {
    let arv = match zylos_cli_skill_gen::parse_help(&p.binary) {
        Ok(a) => a,
        Err(e) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": e.to_string()}),
            )
        }
    };
    let skill = zylos_cli_skill_gen::emit_skill(&arv);
    let verificacao = zylos_cli_skill_gen::verify_skill(&skill);
    let mut corpo = json!({
        "nome": skill.nome,
        "descricao": skill.descricao,
        "subcomandos": arv.subcommands.len(),
        "opcoes": arv.options.len(),
        "json_output": arv.json,
        "verificacao": verificacao,
        "skill_md": skill.skill_md,
    });
    if verificacao.iter().any(|r| !r.passou) {
        corpo["error"] = json!("a skill gerada não passou na verificação");
        return (StatusCode::UNPROCESSABLE_ENTITY, corpo);
    }
    if p.previa {
        return (StatusCode::OK, corpo);
    }
    let Some(raiz) = raiz else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            json!({"error": "nenhuma pasta de skills configurada (ZYLOS_SKILLS_DIR)"}),
        );
    };
    let mut reg = zylos_skills::SkillRegistry::empty(raiz);
    match zylos_cli_skill_gen::registrar(&mut reg, raiz, &skill, &verificacao) {
        Ok(e) => {
            corpo["pasta"] = json!(raiz.join(&e.path).display().to_string());
            corpo["digest"] = json!(e.digest);
            (StatusCode::CREATED, corpo)
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error": e.to_string()}),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct PedidoGravacao {
    /// Interpretador ou binário (`python3`, `node`).
    pub programa: String,
    #[serde(default)]
    pub args: Vec<String>,
    /// Arquivos da pasta da skill copiados para a pasta temporária (caminhos relativos).
    #[serde(default)]
    pub arquivos: Vec<String>,
    pub entradas: Vec<Value>,
    #[serde(default)]
    pub regras_http: Vec<HttpResponseRule>,
    #[serde(default = "fuzz_padrao")]
    pub fuzz: usize,
    /// A pessoa viu o SHA e os sinais e aceita rodar este conteúdo.
    #[serde(default)]
    pub consentir: bool,
    /// Só mostra o que a entrada segura viu (SHA, dependências, sinais), sem rodar nada.
    #[serde(default)]
    pub so_inspecionar: bool,
}

fn fuzz_padrao() -> usize {
    32
}

fn pasta_do_assimilador(st: &SkillsState, nome: &str) -> PathBuf {
    st.dir().join("assimilador").join(nome)
}

/// Inspeciona, pede consentimento e grava. Devolve `(status, corpo)`.
pub fn gravar(
    pasta_skill: &Path,
    pasta_dados: &Path,
    nome: &str,
    p: &PedidoGravacao,
) -> (StatusCode, Value) {
    if !p.so_inspecionar
        && (p.entradas.is_empty() || p.entradas.len() > MAX_ENTRADAS || p.fuzz > MAX_FUZZ)
    {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": format!("de 1 a {MAX_ENTRADAS} entradas e até {MAX_FUZZ} de fuzz")}),
        );
    }
    let e = match entrada::inspecionar(pasta_skill) {
        Ok(e) => e,
        Err(err) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": err.to_string()}),
            )
        }
    };
    let vista = json!({
        "sha256": e.sha256,
        "linguagem": e.linguagem,
        "arquivos": e.arquivos.len(),
        "dependencias": e.dependencias,
        "sinais": e.sinais,
    });
    let precisa = entrada::precisa_consentimento(pasta_dados, &e);
    if p.so_inspecionar {
        let mut v = vista;
        v["precisa_consentimento"] = json!(precisa);
        return (StatusCode::OK, json!({ "entrada": v }));
    }
    if precisa {
        if !p.consentir {
            return (
                StatusCode::CONFLICT,
                json!({"error": "precisa de consentimento para este conteúdo", "entrada": vista}),
            );
        }
        if let Err(err) = entrada::consentir(pasta_dados, &e) {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({"error": err.to_string()}),
            );
        }
    }
    let mut original = ComandoOriginal::novo(p.programa.clone(), &[]);
    original.args = p.args.clone();
    for a in &p.arquivos {
        let rel = Path::new(a);
        if rel.is_absolute()
            || rel
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": format!("arquivo fora da skill: {a}")}),
            );
        }
        original = original.com_arquivo(pasta_skill.join(rel));
    }
    let mut op = OpcoesGravacao::nova(nome);
    op.regras_http = p.regras_http.clone();
    op.fuzz = p.fuzz;
    op.origem_sha256 = Some(e.sha256.clone());
    let rec = match record(&original, &p.entradas, &op) {
        Ok(r) => r,
        Err(err) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": err.to_string()}),
            )
        }
    };
    if let Err(err) = rec.salvar(pasta_dados) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error": err.to_string()}),
        );
    }
    let opts = GateOpts {
        proibidos: vec![pasta_dados.to_path_buf()],
        ..Default::default()
    };
    let st = selftest(&rec, &opts);
    let fracas: Vec<String> = st
        .plantas
        .iter()
        .filter(|(_, recusou)| !recusou)
        .map(|(p, _)| format!("{p:?}"))
        .collect();
    let corpo = json!({
        "entrada": vista,
        "casos": rec.cases.len(),
        "fuzz": rec.heldout.len(),
        "instaveis": rec.instaveis.len(),
        "fingerprint": rec.fingerprint,
        "selftest": {
            "confiavel": st.confiavel(),
            "oraculo_aprovado": st.oraculo_aprovado,
            "plantas_aprovadas": fracas,
        },
        "gravacao": pasta_dados.join(zylos_assimilator::record::ARQ_GRAVACAO).display().to_string(),
    });
    auditar_ou_avisar(
        pasta_dados,
        &json!({"quando": chrono::Utc::now().to_rfc3339(), "acao": "gravar", "resultado": corpo}),
    );
    (StatusCode::CREATED, corpo)
}

#[derive(Debug, Deserialize)]
pub struct PedidoPorte {
    pub wasm_base64: String,
}

/// Roda o portão contra o plugin enviado. Devolve `(status, corpo)`.
pub fn julgar_porte(pasta_dados: &Path, p: &PedidoPorte) -> (StatusCode, Value) {
    let bytes = match base64::engine::general_purpose::STANDARD.decode(p.wasm_base64.trim()) {
        Ok(b) if b.len() <= MAX_WASM => b,
        Ok(_) => {
            return (
                StatusCode::PAYLOAD_TOO_LARGE,
                json!({"error": "plugin grande demais"}),
            )
        }
        Err(_) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": "base64 inválido"}),
            )
        }
    };
    let rec = match Recording::carregar(pasta_dados) {
        Ok(r) => r,
        Err(e) => {
            return (
                StatusCode::NOT_FOUND,
                json!({"error": format!("sem gravação para esta skill: {e}")}),
            )
        }
    };
    let porte = match PorteWasm::de_bytes(&bytes) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": e.to_string()}),
            )
        }
    };
    let regras = Regras::carregar(pasta_dados, &rec.skill).ok();
    let opts = GateOpts {
        proibidos: vec![pasta_dados.to_path_buf()],
        conhecidas: regras.map(|r| r.conhecidas().to_vec()).unwrap_or_default(),
        ..Default::default()
    };
    let g = gate(&rec, &porte, &opts);
    let corpo = json!({
        "aprovado": g.aprovado(),
        "resumo": g.resumo(),
        "checks": g.checks,
        "diferencas": g.mismatches.iter().take(20).collect::<Vec<_>>(),
        "violacoes": g.violacoes,
        "plugin_sha256": porte.sha256,
        "gravacao_fingerprint": rec.fingerprint,
    });
    let mut corpo = corpo;
    if g.aprovado() {
        // Candidato a instalar: fica guardado pelo SHA até a pessoa aprovar (33.12).
        let dir = pasta_dados.join("candidatos");
        // Entradas que funcionaram na gravação: é por elas que o robô sabe o que passar (154).
        let mut evidencia = corpo.clone();
        evidencia["exemplos"] = rec
            .cases
            .iter()
            .filter(|c| matches!(c.resultado, zylos_assimilator::record::Resultado::Ok { .. }))
            .map(|c| c.entrada.clone())
            .filter(|e| e.to_string().len() <= 1000)
            .take(3)
            .collect();
        let salvo = std::fs::create_dir_all(&dir)
            .and_then(|_| std::fs::write(dir.join(format!("{}.wasm", porte.sha256)), &bytes))
            .and_then(|_| {
                std::fs::write(
                    dir.join(format!("{}.json", porte.sha256)),
                    serde_json::to_string_pretty(&evidencia).unwrap_or_default(),
                )
            });
        if let Err(e) = salvo {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({"error": e.to_string()}),
            );
        }
        corpo["candidato"] = json!(porte.sha256);
    }
    auditar_ou_avisar(
        pasta_dados,
        &json!({"quando": chrono::Utc::now().to_rfc3339(), "acao": "portao", "resultado": corpo}),
    );
    (StatusCode::OK, corpo)
}

/// Nome da ferramenta no pedido de aprovação (caixa única, F15).
pub const FERRAMENTA_INSTALAR: &str = "skills.instalar_plugin";

/// Texto e argumentos do cartão de aprovação de um porte aprovado pelo portão.
pub fn cartao(nome: &str, corpo: &Value) -> (String, Value) {
    let linha = |n: &str| {
        corpo["checks"]
            .as_array()
            .and_then(|a| a.iter().find(|c| c["nome"] == n))
            .and_then(|c| c["detalhe"].as_str())
            .unwrap_or("?")
            .to_string()
    };
    let resumo = format!(
        "Instalar o plugin portado da skill {nome}: casos gravados {}, fuzz {}, sem processo e sem ler a gravação. Fica isolado em WebAssembly; entrar no núcleo só por PR.",
        linha("casos_gravados"),
        linha("casos_fuzz"),
    );
    let args = json!({
        "skill": nome,
        "plugin_sha256": corpo["plugin_sha256"],
        "gravacao_fingerprint": corpo["gravacao_fingerprint"],
        "checks": corpo["checks"],
    });
    (resumo, args)
}

/// Copia o candidato aprovado para `<raiz>/plugins/<nome>/` com o manifesto e o rascunho do
/// PR de promoção ao núcleo. Devolve a pasta.
pub fn instalar(
    pasta_dados: &Path,
    raiz: &Path,
    nome: &str,
    sha: &str,
    aprovacao_id: &str,
) -> Result<PathBuf, String> {
    use sha2::Digest;
    if sha.len() != 64 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("SHA inválido".into());
    }
    let cand = pasta_dados.join("candidatos");
    let wasm = std::fs::read(cand.join(format!("{sha}.wasm")))
        .map_err(|_| "o candidato aprovado não está mais guardado".to_string())?;
    if hex::encode(sha2::Sha256::digest(&wasm)) != sha {
        return Err("o arquivo guardado não bate com o SHA aprovado".into());
    }
    let evidencia: Value = std::fs::read_to_string(cand.join(format!("{sha}.json")))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let destino = raiz.join("plugins").join(nome);
    std::fs::create_dir_all(&destino).map_err(|e| e.to_string())?;
    std::fs::write(destino.join("plugin.wasm"), &wasm).map_err(|e| e.to_string())?;
    let manifesto = json!({
        "skill": nome,
        "plugin_sha256": sha,
        "mundo": "zylos:skill/skill@0.1.0",
        "gravacao_fingerprint": evidencia["gravacao_fingerprint"],
        "exemplos": evidencia["exemplos"],
        "aprovacao_id": aprovacao_id,
        "instalado_em": chrono::Utc::now().to_rfc3339(),
        "nucleo": false,
    });
    std::fs::write(
        destino.join("plugin.json"),
        serde_json::to_string_pretty(&manifesto).unwrap_or_default(),
    )
    .map_err(|e| e.to_string())?;
    let checks: Vec<String> = evidencia["checks"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|c| {
                    format!(
                        "- {} `{}`: {}",
                        if c["passou"] == true { "✅" } else { "❌" },
                        c["nome"].as_str().unwrap_or(""),
                        c["detalhe"].as_str().unwrap_or("")
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let promocao = format!(
        "# Promover `{nome}` ao núcleo\n\n\
         Rascunho do PR. O plugin já roda isolado em WebAssembly; trazer o código para um crate \
         do núcleo só com PR aprovado pelo Victor (decisão de 02/12/2026).\n\n\
         - Plugin: `{sha}`\n- Gravação: `{}`\n- Aprovação da instalação: `{aprovacao_id}`\n\n\
         ## Portão\n\n{}\n\n\
         ## O que o PR precisa ter\n\n\
         - O código-fonte do porte (o mesmo que gerou este `.wasm`), num crate do núcleo.\n\
         - O teste diferencial contra a mesma gravação (`zylos-assimilator`), com 100% dos casos.\n\
         - O self-test recusando os 5 portes errados.\n",
        evidencia["gravacao_fingerprint"].as_str().unwrap_or("?"),
        checks.join("\n"),
    );
    std::fs::write(destino.join("PROMOCAO.md"), promocao).map_err(|e| e.to_string())?;
    auditar_ou_avisar(
        pasta_dados,
        &json!({"quando": chrono::Utc::now().to_rfc3339(), "acao": "instalar", "sha": sha, "aprovacao": aprovacao_id}),
    );
    Ok(destino)
}

fn raizes() -> Vec<PathBuf> {
    zylos_ferramentas::skills::raizes_do_ambiente(&|k| std::env::var(k).ok())
}

async fn post_from_cli(_quem: IdentidadeAdmin, Json(p): Json<PedidoCli>) -> Response {
    let r = tokio::task::spawn_blocking(move || {
        let raiz = raizes().into_iter().next();
        skill_da_cli(raiz.as_deref(), &p)
    })
    .await;
    match r {
        Ok((s, c)) => problema(s, c),
        Err(e) => problema(
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error": e.to_string()}),
        ),
    }
}

async fn post_assimilate(
    State(st): State<SkillsState>,
    _quem: IdentidadeAdmin,
    UrlPath(nome): UrlPath<String>,
    Json(p): Json<PedidoGravacao>,
) -> Response {
    if !nome_valido(&nome) {
        return problema(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "nome inválido"}),
        );
    }
    let dados = pasta_do_assimilador(&st, &nome);
    let r = tokio::task::spawn_blocking(move || {
        let Some(skill) = zylos_ferramentas::skills::descobrir(&raizes(), None)
            .into_iter()
            .find(|s| s.nome == nome)
        else {
            return (
                StatusCode::NOT_FOUND,
                json!({"error": "skill não instalada"}),
            );
        };
        gravar(&skill.pasta, &dados, &nome, &p)
    })
    .await;
    match r {
        Ok((s, c)) => problema(s, c),
        Err(e) => problema(
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error": e.to_string()}),
        ),
    }
}

async fn post_porte(
    State(st): State<SkillsState>,
    quem: IdentidadeAdmin,
    UrlPath(nome): UrlPath<String>,
    Json(p): Json<PedidoPorte>,
) -> Response {
    if !nome_valido(&nome) {
        return problema(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "nome inválido"}),
        );
    }
    let dados = pasta_do_assimilador(&st, &nome);
    let (status, mut corpo) =
        match tokio::task::spawn_blocking(move || julgar_porte(&dados, &p)).await {
            Ok(r) => r,
            Err(e) => {
                return problema(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!({"error": e.to_string()}),
                )
            }
        };
    if corpo["aprovado"] == true {
        if let Some(store) = st.aprovacoes() {
            let (resumo, args) = cartao(&nome, &corpo);
            let pedido = zylos_approval::CreateApprovalRequest {
                bot_id: "assimilador".into(),
                tool_name: FERRAMENTA_INSTALAR.into(),
                // "deploy" sempre pede uma pessoa: nenhuma regra aprova sozinha.
                action_category: "deploy".into(),
                summary: resumo,
                arguments_json: args.to_string(),
                tenant: Some(quem.0.tenant.clone()),
                dono: Some(quem.0.dono.clone()),
                ..Default::default()
            };
            match store.do_tenant(&quem.0.tenant).create(pedido).await {
                Ok(id) => corpo["aprovacao_id"] = json!(id),
                Err(e) => corpo["aprovacao_erro"] = json!(e.to_string()),
            }
        }
    }
    problema(status, corpo)
}

#[derive(Debug, Deserialize)]
pub struct PedidoInstalar {
    pub aprovacao_id: String,
}

async fn post_instalar(
    State(st): State<SkillsState>,
    quem: IdentidadeAdmin,
    UrlPath(nome): UrlPath<String>,
    Json(p): Json<PedidoInstalar>,
) -> Response {
    if !nome_valido(&nome) {
        return problema(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "nome inválido"}),
        );
    }
    let Some(store) = st.aprovacoes() else {
        return problema(
            StatusCode::SERVICE_UNAVAILABLE,
            json!({"error": "caixa de aprovações indisponível"}),
        );
    };
    let pedido = match store.do_tenant(&quem.0.tenant).get(&p.aprovacao_id).await {
        Ok(r) => r,
        Err(_) => {
            return problema(
                StatusCode::NOT_FOUND,
                json!({"error": "aprovação não encontrada"}),
            )
        }
    };
    let args: Value = serde_json::from_str(&pedido.arguments_json).unwrap_or_default();
    if pedido.tool_name != FERRAMENTA_INSTALAR || args["skill"] != json!(nome) {
        return problema(
            StatusCode::CONFLICT,
            json!({"error": "esta aprovação não é da instalação desta skill"}),
        );
    }
    if pedido.status != "approved" {
        return problema(
            StatusCode::CONFLICT,
            json!({"error": format!("a aprovação está {}", pedido.status), "status": pedido.status}),
        );
    }
    let sha = args["plugin_sha256"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let dados = pasta_do_assimilador(&st, &nome);
    let id = p.aprovacao_id.clone();
    let r = tokio::task::spawn_blocking(move || {
        let raiz = raizes()
            .into_iter()
            .next()
            .ok_or_else(|| "nenhuma pasta de skills configurada".to_string())?;
        instalar(&dados, &raiz, &nome, &sha, &id)
    })
    .await;
    match r {
        Ok(Ok(pasta)) => problema(
            StatusCode::CREATED,
            json!({
                "pasta": pasta.display().to_string(),
                "promocao": pasta.join("PROMOCAO.md").display().to_string(),
            }),
        ),
        Ok(Err(e)) => problema(StatusCode::CONFLICT, json!({ "error": e })),
        Err(e) => problema(
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error": e.to_string()}),
        ),
    }
}

/// Rotas do assimilador (mesmo estado do registro de skills).
pub fn rotas() -> Router<SkillsState> {
    Router::new()
        .route("/skills/from-cli", post(post_from_cli))
        .route("/skills/:nome/assimilate", post(post_assimilate))
        .route("/skills/:nome/assimilate/porte", post(post_porte))
        .route("/skills/:nome/assimilate/instalar", post(post_instalar))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn py() -> Option<&'static str> {
        ["python3", "python"].into_iter().find(|p| {
            std::process::Command::new(p)
                .arg("--version")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        })
    }

    #[test]
    fn gravar_pede_consentimento_e_depois_porta_o_plugin() {
        let Some(py) = py() else {
            return;
        };
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let skill = tempfile::tempdir().unwrap();
        std::fs::copy(
            raiz.join("crates/zylos-assimilator/tests/fixtures/divisao/divisao.py"),
            skill.path().join("divisao.py"),
        )
        .unwrap();
        let dados = tempfile::tempdir().unwrap();
        let mut p = PedidoGravacao {
            programa: py.into(),
            args: vec!["divisao.py".into()],
            arquivos: vec!["divisao.py".into()],
            entradas: vec![
                json!({"a": 10, "b": 3}),
                json!({"a": 7, "b": 0}),
                json!({"a": 250, "b": 5}),
                json!({"a": 9, "b": 2, "avisar": true}),
            ],
            regras_http: vec![HttpResponseRule::nova("POST", "/alertas", 202, "{}")],
            fuzz: 24,
            consentir: false,
            so_inspecionar: true,
        };
        let (s, c) = gravar(skill.path(), dados.path(), "divisao", &p);
        assert_eq!(s, StatusCode::OK, "{c}");
        assert_eq!(c["entrada"]["precisa_consentimento"], true);
        p.so_inspecionar = false;
        let (s, c) = gravar(skill.path(), dados.path(), "divisao", &p);
        assert_eq!(s, StatusCode::CONFLICT, "{c}");
        assert!(c["entrada"]["sinais"].as_array().unwrap().len() >= 2);

        p.consentir = true;
        let (s, c) = gravar(skill.path(), dados.path(), "divisao", &p);
        assert_eq!(s, StatusCode::CREATED, "{c}");
        assert_eq!(c["casos"], 4);
        assert_eq!(c["selftest"]["confiavel"], true, "{c}");

        let plugin =
            std::fs::read(raiz.join("crates/zylos-sandbox/tests/plugins/divisao.wasm")).unwrap();
        let (s, c) = julgar_porte(
            dados.path(),
            &PedidoPorte {
                wasm_base64: base64::engine::general_purpose::STANDARD.encode(plugin),
            },
        );
        assert_eq!(s, StatusCode::OK);
        assert_eq!(c["aprovado"], true, "{c}");
        let auditoria = std::fs::read_to_string(dados.path().join("audit.jsonl")).unwrap();
        assert_eq!(auditoria.lines().count(), 2);

        // 33.12: cartão e instalação do candidato aprovado.
        let sha = c["candidato"].as_str().unwrap().to_string();
        let (resumo, args) = cartao("divisao", &c);
        assert!(resumo.contains("4/4 batem"), "{resumo}");
        assert_eq!(args["plugin_sha256"], json!(sha));
        let skills = tempfile::tempdir().unwrap();
        assert!(instalar(
            dados.path(),
            skills.path(),
            "divisao",
            &"0".repeat(64),
            "a1"
        )
        .is_err());
        let pasta = instalar(dados.path(), skills.path(), "divisao", &sha, "a1").unwrap();
        assert!(pasta.join("plugin.wasm").exists());
        let m: Value =
            serde_json::from_str(&std::fs::read_to_string(pasta.join("plugin.json")).unwrap())
                .unwrap();
        assert_eq!(m["nucleo"], false);
        assert_eq!(m["exemplos"][0], json!({"a": 10, "b": 3}));

        // 154: o robô acha e usa o plugin sem reiniciar o gateway.
        let f = zylos_ferramentas::plugins_instalados::PluginsInstalados::novo(vec![skills
            .path()
            .to_path_buf()]);
        let ctx = zylos_ferramentas::Contexto::default();
        let rodar = |a: Value| {
            tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(zylos_ferramentas::Ferramenta::executar(&f, a, &ctx))
        };
        let lista = rodar(json!({})).unwrap().dados.unwrap();
        assert_eq!(lista["plugins"][0]["nome"], "divisao");
        let r = rodar(json!({"nome": "divisao", "entrada": {"a": 10, "b": 3}})).unwrap();
        assert_eq!(r.dados.unwrap(), json!({"quociente": 3, "resto": 1}));
        // Arquivo trocado depois da aprovação não roda.
        std::fs::write(pasta.join("plugin.wasm"), b"outro").unwrap();
        assert!(rodar(json!({"nome": "divisao", "entrada": {}})).is_err());
        assert!(std::fs::read_to_string(pasta.join("PROMOCAO.md"))
            .unwrap()
            .contains("casos_gravados"));

        // Arquivo fora da pasta da skill é recusado.
        p.arquivos = vec!["../segredo".into()];
        let (s, _) = gravar(skill.path(), dados.path(), "divisao", &p);
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn from_cli_previa_e_cli_inexistente() {
        let (s, _) = skill_da_cli(
            None,
            &PedidoCli {
                binary: "zylos-nao-existe-42".into(),
                previa: true,
            },
        );
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
        if std::process::Command::new("git")
            .arg("--version")
            .output()
            .is_ok()
        {
            let dir = tempfile::tempdir().unwrap();
            let (s, c) = skill_da_cli(
                Some(dir.path()),
                &PedidoCli {
                    binary: "git".into(),
                    previa: false,
                },
            );
            assert_eq!(s, StatusCode::CREATED, "{c}");
            assert!(dir.path().join("cli/cli-git/SKILL.md").exists());
            let achadas = zylos_ferramentas::skills::descobrir(&[dir.path().to_path_buf()], None);
            assert!(
                achadas.iter().any(|s| s.nome == "cli-git"),
                "o agente enxerga a skill"
            );
        }
    }
}
