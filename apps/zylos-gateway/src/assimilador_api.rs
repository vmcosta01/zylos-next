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
//!   plugin `wasm32-wasip2` enviado e grava uma linha em `audit.jsonl`. O que é aprovado aqui
//!   ainda não entra no núcleo: isso é por PR aprovado pelo Victor (33.12).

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
    let _ = auditar(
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
    let _ = auditar(
        pasta_dados,
        &json!({"quando": chrono::Utc::now().to_rfc3339(), "acao": "portao", "resultado": corpo}),
    );
    (StatusCode::OK, corpo)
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
        let Some(skill) = zylos_ferramentas::skills::descobrir(&raizes())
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
    _quem: IdentidadeAdmin,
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
    match tokio::task::spawn_blocking(move || julgar_porte(&dados, &p)).await {
        Ok((s, c)) => problema(s, c),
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
            let achadas = zylos_ferramentas::skills::descobrir(&[dir.path().to_path_buf()]);
            assert!(
                achadas.iter().any(|s| s.nome == "cli-git"),
                "o agente enxerga a skill"
            );
        }
    }
}
