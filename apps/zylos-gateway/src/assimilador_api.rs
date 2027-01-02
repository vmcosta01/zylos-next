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
//!   devolve o que viu (para a tela pedir o consentimento). Cada item de `arquivos` mantém a
//!   subpasta ao rodar. Se todos os casos dão erro, `422` e nada é guardado.
//! - `POST /skills/:nome/assimilate/porte` `{ "wasm_base64": "..." }`: roda o portão contra o
//!   plugin enviado e grava uma linha em `audit.jsonl`. Se passar, guarda o candidato pelo SHA e
//!   abre um pedido na caixa única de aprovações (`skills.instalar_plugin`, categoria `deploy`,
//!   que nenhuma regra aprova sozinha), com o resultado do portão no cartão (33.12).
//! - `POST /skills/:nome/assimilate/instalar` `{ "aprovacao_id": "..." }`: só com o pedido
//!   aprovado, copia o candidato (conferindo o SHA) para `<pasta de skills>/plugins/<nome>/`,
//!   com `plugin.json` e `PROMOCAO.md` (rascunho do PR que traria o código ao núcleo). O
//!   plugin nunca entra no núcleo sozinho.
//! - `POST /skills/:nome/assimilate/promover` e `.../promover/abrir`: promoção ao núcleo por
//!   PR rascunho (ver `promocao_nucleo`).

use std::path::{Path, PathBuf};

use axum::{
    extract::{DefaultBodyLimit, Path as UrlPath, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use base64::Engine as _;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_assimilator::entrada;
use zylos_assimilator::forca::{self, Evidencia, Livro, NivelProva};
use zylos_assimilator::inventario::{self, Item, Mudanca};
use zylos_assimilator::original::caminho_interno;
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
/// O plugin chega em base64, que ocupa um terço a mais. Sem isto valeriam os 2 MB do axum (358).
const MAX_CORPO_PORTE: usize = MAX_WASM / 3 * 4 + 1024 * 1024;

pub(crate) fn problema(status: StatusCode, corpo: Value) -> Response {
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

pub(crate) fn pasta_do_assimilador(st: &SkillsState, nome: &str) -> PathBuf {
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
        let mut corpo = json!({ "entrada": v });
        match mudancas(pasta_skill, pasta_dados) {
            Ok(Some(m)) => corpo["mudancas"] = m,
            Ok(None) => {}
            Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, json!({"error": e})),
        }
        return (StatusCode::OK, corpo);
    }
    if precisa {
        if !p.consentir {
            let mut corpo =
                json!({"error": "precisa de consentimento para este conteúdo", "entrada": vista});
            match mudancas(pasta_skill, pasta_dados) {
                Ok(Some(m)) => corpo["mudancas"] = m,
                Ok(None) => {}
                Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, json!({"error": e})),
            }
            return (StatusCode::CONFLICT, corpo);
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
        if !caminho_interno(rel) {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": format!("arquivo fora da skill: {a}")}),
            );
        }
        original = original.com_arquivo_em(pasta_skill.join(rel), rel);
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
    if rec.tudo_falhou() {
        // Não troca uma gravação boa por esta.
        let erro = rec.cases.first().map(|c| json!(c.resultado));
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({
                "error": "todos os casos deram erro, então a gravação não mostra o que a skill faz e não foi guardada; confira se `programa` e `args` estão certos e se `arquivos` tem o script e tudo o que ele importa",
                "primeiro_erro": erro,
                "entrada": vista,
            }),
        );
    }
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
    if let Err(err) = gravar_inventario(pasta_skill, pasta_dados) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error": err.to_string()}),
        );
    }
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
    let mut livro = match Livro::carregar(&pasta_dados.join(forca::ARQ_PROVAS)) {
        Ok(l) => l,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({"error": e.to_string()}),
            )
        }
    };
    livro.so_do_porte(&porte.sha256);
    let opts = GateOpts {
        proibidos: vec![pasta_dados.to_path_buf()],
        conhecidas: regras.map(|r| r.conhecidas().to_vec()).unwrap_or_default(),
        livro: Some(livro),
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
    "provas": match &g.livro {
    Some(l) => json!({"resumo": l.resumo(), "pendentes": l.pendentes()}),
    None => Value::Null,
    },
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

pub(crate) fn raizes() -> Vec<PathBuf> {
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

/// As dependências que a skill declara, conferidas no OSV. Chamar dentro de `spawn_blocking`.
fn conferir_dependencias(pasta: &Path) -> Result<entrada::Decisao, String> {
    let deps = entrada::dependencias_da_pasta(pasta).map_err(|e| e.to_string())?;
    let osv = zylos_ferramentas::osv::Osv::do_ambiente(&|k| std::env::var(k).ok())?;
    Ok(tokio::runtime::Handle::current().block_on(osv.conferir(&deps)))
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
        // 32.9: gravar roda o código da skill; pacote malicioso declarado por ela barra antes.
        let osv = match conferir_dependencias(&skill.pasta) {
            Ok(d) if d.bloqueada => {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    json!({"error": d.linhas().join("; "), "osv": d}),
                )
            }
            Ok(d) => d,
            Err(e) => return (StatusCode::UNPROCESSABLE_ENTITY, json!({"error": e})),
        };
        let (status, mut corpo) = gravar(&skill.pasta, &dados, &nome, &p);
        if corpo["entrada"].is_object() {
            corpo["entrada"]["osv"] = json!(osv);
        }
        (status, corpo)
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

async fn get_provas(
    State(st): State<SkillsState>,
    _quem: IdentidadeAdmin,
    UrlPath(nome): UrlPath<String>,
) -> Response {
    if !nome_valido(&nome) {
        return problema(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "nome inválido"}),
        );
    }
    let dados = pasta_do_assimilador(&st, &nome);
    let (status, corpo) = match tokio::task::spawn_blocking(move || ler_provas(&dados)).await {
        Ok(r) => r,
        Err(e) => {
            return problema(
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({"error": e.to_string()}),
            )
        }
    };
    problema(status, corpo)
}

async fn post_provas(
    State(st): State<SkillsState>,
    _quem: IdentidadeAdmin,
    UrlPath(nome): UrlPath<String>,
    Json(p): Json<PedidoProva>,
) -> Response {
    if !nome_valido(&nome) {
        return problema(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "nome inválido"}),
        );
    }
    let dados = pasta_do_assimilador(&st, &nome);
    let (status, corpo) = match tokio::task::spawn_blocking(move || anotar_prova(&dados, &p)).await
    {
        Ok(r) => r,
        Err(e) => {
            return problema(
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({"error": e.to_string()}),
            )
        }
    };
    problema(status, corpo)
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
            let store = store.do_tenant(&quem.0.tenant);
            match store.create(pedido).await {
                Ok(id) => {
                    st.avisos().criado(&store, &id).await;
                    corpo["aprovacao_id"] = json!(id);
                }
                Err(e) => corpo["aprovacao_erro"] = json!(e.to_string()),
            }
        }
    }
    problema(status, corpo)
}

#[derive(Debug, Deserialize)]
pub struct PedidoProva {
    pub comportamento: String,
    #[serde(default)]
    pub exigido: Option<NivelProva>,
    /// Casos da gravação que exercitam o comportamento (obrigatório no nível `Teste`).
    #[serde(default)]
    pub casos: Vec<String>,
    #[serde(default)]
    pub evidencia: Option<Evidencia>,
}

static TRAVA: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Declara um nível exigido ou anota uma evidência no livro de provas.
/// Devolve `(status, corpo)`.
pub fn anotar_prova(pasta_dados: &Path, p: &PedidoProva) -> (StatusCode, Value) {
    let _trava = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
    if p.comportamento.is_empty() || p.comportamento.chars().count() > 200 {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "comportamento vazio ou maior que 200 caracteres"}),
        );
    }
    if p.exigido.is_none() && p.evidencia.is_none() && p.casos.is_empty() {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "faltou dizer exigido, casos ou evidencia"}),
        );
    }
    if let Some(e) = &p.evidencia {
        if e.nivel == NivelProva::Teste {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": "prova de teste só o portão dá"}),
            );
        }
        if e.fonte.is_empty() {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": "fonte vazia"}),
            );
        }
        match &e.porte {
            Some(sha) if sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit()) => {}
            _ => {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    json!({"error": "porte ausente ou não é 64 hexadecimais"}),
                )
            }
        }
    }
    let mut livro = match Livro::carregar(&pasta_dados.join(forca::ARQ_PROVAS)) {
        Ok(l) => l,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({"error": e.to_string()}),
            )
        }
    };
    if let Some(nivel) = p.exigido {
        livro.exigir(&p.comportamento, nivel);
    }
    if !p.casos.is_empty() {
        if let Err(erro) = ligar_casos(pasta_dados, &mut livro, p) {
            return (StatusCode::UNPROCESSABLE_ENTITY, json!({"error": erro}));
        }
    }
    let sem_quem_prove = livro
        .comportamentos
        .get(&p.comportamento)
        .is_some_and(|c| c.exigido == NivelProva::Teste && c.casos.is_empty());
    if p.exigido.is_some() && sem_quem_prove {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "nível Teste pede os casos da gravação que provam o comportamento (campo casos)"}),
        );
    }
    if let Some(e) = &p.evidencia {
        if !livro.comportamentos.contains_key(&p.comportamento) {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": "comportamento não declarado"}),
            );
        }
        if let Err(e) = livro.anotar(&p.comportamento, e.clone()) {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": e.to_string()}),
            );
        }
    }
    if let Err(e) = livro.gravar(&pasta_dados.join(forca::ARQ_PROVAS)) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error": e.to_string()}),
        );
    }
    auditar_ou_avisar(
        pasta_dados,
        &json!({"quando": chrono::Utc::now().to_rfc3339(), "acao": "prova", "comportamento": p.comportamento, "exigido": p.exigido, "casos": p.casos, "evidencia": p.evidencia}),
    );
    (
        StatusCode::OK,
        json!({"livro": livro, "resumo": livro.resumo(), "pendentes": livro.pendentes()}),
    )
}

/// Liga o comportamento aos casos da gravação; caso que não existe é recusado.
fn ligar_casos(pasta_dados: &Path, livro: &mut Livro, p: &PedidoProva) -> Result<(), String> {
    let rec = Recording::carregar(pasta_dados)
        .map_err(|e| format!("sem gravação para conferir os casos: {e}"))?;
    if let Some(id) = p
        .casos
        .iter()
        .find(|id| !rec.cases.iter().chain(&rec.heldout).any(|c| c.id == **id))
    {
        return Err(format!("o caso {id:?} não existe na gravação"));
    }
    let comportamento = livro
        .comportamentos
        .get_mut(&p.comportamento)
        .ok_or("comportamento não declarado")?;
    comportamento.casos = p.casos.clone();
    Ok(())
}

/// Lê o livro de provas gravado. Devolve `(status, corpo)`.
pub fn ler_provas(pasta_dados: &Path) -> (StatusCode, Value) {
    let _trava = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
    match Livro::carregar(&pasta_dados.join(forca::ARQ_PROVAS)) {
        Ok(livro) => (
            StatusCode::OK,
            json!({"livro": livro, "resumo": livro.resumo(), "pendentes": livro.pendentes()}),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error": e.to_string()}),
        ),
    }
}

fn gravar_inventario(pasta_skill: &Path, pasta_dados: &Path) -> zylos_assimilator::Res<()> {
    let itens = inventario::inventariar(pasta_skill)?;
    std::fs::write(
        pasta_dados.join("inventario.json"),
        serde_json::to_string_pretty(&itens)?,
    )?;
    Ok(())
}

/// Compara o inventário gravado com o atual da pasta da skill.
/// `None` quando ainda não há inventário gravado.
fn mudancas(pasta_skill: &Path, pasta_dados: &Path) -> Result<Option<Value>, String> {
    let caminho = pasta_dados.join("inventario.json");
    if !caminho.exists() {
        return Ok(None);
    }
    let texto = std::fs::read_to_string(&caminho).map_err(|e| e.to_string())?;
    let antes: Vec<Item> = serde_json::from_str(&texto).map_err(|e| e.to_string())?;
    let depois = inventario::inventariar(pasta_skill).map_err(|e| e.to_string())?;
    let mudancas = inventario::comparar(&antes, &depois);
    let lista: Vec<String> = mudancas
        .iter()
        .filter_map(|m| match m {
            Mudanca::Igual => None,
            Mudanca::Movido { de, para } => Some(format!("movido: {de} para {para}")),
            Mudanca::Alterado { caminho } => Some(format!("alterado: {caminho}")),
            Mudanca::Novo { caminho } => Some(format!("novo: {caminho}")),
            Mudanca::Sumiu { caminho } => Some(format!("sumiu: {caminho}")),
            Mudanca::MovidoEAlterado { de, para, .. } => {
                Some(format!("movido e alterado: {de} para {para}"))
            }
        })
        .take(50)
        .collect();
    Ok(Some(json!({
        "resumo": inventario::resumo(&mudancas),
        "lista": lista,
    })))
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
        .route(
            "/skills/:nome/assimilate/porte",
            post(post_porte).layer(DefaultBodyLimit::max(MAX_CORPO_PORTE)),
        )
        .route("/skills/:nome/assimilate/instalar", post(post_instalar))
        .route(
            "/skills/:nome/assimilate/provas",
            axum::routing::get(get_provas).post(post_provas),
        )
        .merge(crate::promocao_nucleo::rotas())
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
        // Promoção ao núcleo: o mesmo porte, com o código-fonte, vira um pacote conferido.
        let fontes = |cargo: &dyn Fn(String) -> String| {
            let base = raiz.join("crates/zylos-sandbox/plugins/divisao");
            ["Cargo.toml", "Cargo.lock", "src/lib.rs"]
                .map(|c| {
                    let conteudo = std::fs::read_to_string(base.join(c)).unwrap();
                    crate::promocao_nucleo::Fonte {
                        caminho: c.into(),
                        conteudo: if c == "Cargo.toml" {
                            cargo(conteudo)
                        } else {
                            conteudo
                        },
                    }
                })
                .into()
        };
        let preparar = |f| {
            crate::promocao_nucleo::preparar(
                dados.path(),
                &[skills.path().to_path_buf()],
                "divisao",
                f,
            )
        };
        let pacote = preparar(fontes(&|c| c)).unwrap();
        assert_eq!(pacote.plugin_sha256, sha);
        assert_eq!(pacote.dependencias, ["serde_json", "wit-bindgen"]);
        let e = preparar(fontes(&|c| format!("# fulano@empresa.com.br\n{c}"))).unwrap_err();
        assert!(e.contains("não pode ir para o repositório"), "{e}");
        // Arquivo trocado depois da aprovação não roda.
        std::fs::write(pasta.join("plugin.wasm"), b"outro").unwrap();
        assert!(rodar(json!({"nome": "divisao", "entrada": {}})).is_err());
        assert!(std::fs::read_to_string(pasta.join("PROMOCAO.md"))
            .unwrap()
            .contains("casos_gravados"));

        // 193: script em subpasta roda no mesmo lugar, e importa o vizinho dele.
        let sub = skill.path().join("scripts");
        std::fs::create_dir(&sub).unwrap();
        std::fs::rename(skill.path().join("divisao.py"), sub.join("conta.py")).unwrap();
        std::fs::write(sub.join("roda.py"), "import conta\n").unwrap();
        p.args = vec!["scripts/roda.py".into()];
        p.arquivos = vec!["scripts/roda.py".into(), "scripts/conta.py".into()];
        let (s, c) = gravar(skill.path(), dados.path(), "divisao", &p);
        assert_eq!(s, StatusCode::CREATED, "{c}");
        assert_eq!(c["selftest"]["confiavel"], true, "{c}");

        // Quando tudo falha, a gravação é recusada e a boa continua lá.
        let boa = std::fs::read(dados.path().join("recording.json")).unwrap();
        p.arquivos = vec!["scripts/conta.py".into()];
        let (s, c) = gravar(skill.path(), dados.path(), "divisao", &p);
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{c}");
        assert!(c["primeiro_erro"]["erro"].is_string(), "{c}");
        assert_eq!(
            std::fs::read(dados.path().join("recording.json")).unwrap(),
            boa
        );

        // Arquivo fora da pasta da skill é recusado.
        p.arquivos = vec!["../segredo".into()];
        let (s, _) = gravar(skill.path(), dados.path(), "divisao", &p);
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn anotar_prova_declara_recusa_e_grava() {
        let dados = tempfile::tempdir().unwrap();
        let caminho = dados.path().join(forca::ARQ_PROVAS);
        let (s, c) = anotar_prova(
            dados.path(),
            &PedidoProva {
                comportamento: "soma".into(),
                exigido: Some(NivelProva::AppRodando),
                casos: vec![],
                evidencia: None,
            },
        );
        assert_eq!(s, StatusCode::OK, "{c}");
        assert_eq!(c["resumo"], "0 provados, 0 refutados, 1 incertos");
        assert_eq!(c["pendentes"], json!(["soma"]));
        assert!(caminho.exists());
        let (s, c) = anotar_prova(
            dados.path(),
            &PedidoProva {
                comportamento: "soma".into(),
                exigido: None,
                casos: vec![],
                evidencia: Some(Evidencia {
                    nivel: NivelProva::Teste,
                    favoravel: true,
                    fonte: "portão".into(),
                    porte: None,
                }),
            },
        );
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{c}");
        assert_eq!(c["error"], "prova de teste só o portão dá");
        let (s, c) = anotar_prova(
            dados.path(),
            &PedidoProva {
                comportamento: "soma".into(),
                exigido: None,
                casos: vec![],
                evidencia: Some(Evidencia {
                    nivel: NivelProva::AppRodando,
                    favoravel: true,
                    fonte: "rodou".into(),
                    porte: Some("abc".into()),
                }),
            },
        );
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{c}");
        assert_eq!(c["error"], "porte ausente ou não é 64 hexadecimais");
        let (s, c) = anotar_prova(
            dados.path(),
            &PedidoProva {
                comportamento: "soma".into(),
                exigido: None,
                casos: vec![],
                evidencia: Some(Evidencia {
                    nivel: NivelProva::AppRodando,
                    favoravel: true,
                    fonte: "rodou".into(),
                    porte: Some("a".repeat(64)),
                }),
            },
        );
        assert_eq!(s, StatusCode::OK, "{c}");
        assert_eq!(c["resumo"], "1 provados, 0 refutados, 0 incertos");
        assert_eq!(c["pendentes"], json!([]));
        let lido = Livro::carregar(&caminho).unwrap();
        assert_eq!(lido.comportamentos["soma"].evidencias.len(), 1);
    }

    #[test]
    fn nivel_teste_pede_casos_que_existem() {
        let dados = tempfile::tempdir().unwrap();
        let rec = zylos_assimilator::selftest::gravacao_de_referencia();
        rec.salvar(dados.path()).unwrap();
        let declarar = |casos: Vec<String>| {
            anotar_prova(
                dados.path(),
                &PedidoProva {
                    comportamento: "divide".into(),
                    exigido: Some(NivelProva::Teste),
                    casos,
                    evidencia: None,
                },
            )
        };
        let (s, _) = declarar(vec![]);
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
        let (s, c) = declarar(vec!["nao-existe".into()]);
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{c}");
        assert!(!dados.path().join(forca::ARQ_PROVAS).exists());
        let caso = rec.cases[0].id.clone();
        let (s, c) = declarar(vec![caso.clone()]);
        assert_eq!(s, StatusCode::OK, "{c}");
        let lido = Livro::carregar(&dados.path().join(forca::ARQ_PROVAS)).unwrap();
        assert_eq!(lido.comportamentos["divide"].casos, [caso]);
    }

    #[test]
    fn mudancas_renomeado_e_editado() {
        let skill = tempfile::tempdir().unwrap();
        let dados = tempfile::tempdir().unwrap();
        std::fs::write(skill.path().join("a.py"), "a = 1\nb = 2\nc = 3\nd = 4\n").unwrap();
        assert!(gravar_inventario(skill.path(), dados.path()).is_ok());
        std::fs::remove_file(skill.path().join("a.py")).unwrap();
        std::fs::write(skill.path().join("b.py"), "a = 1\nb = 2\nc = 3\nd = 5\n").unwrap();
        let m = mudancas(skill.path(), dados.path()).unwrap().unwrap();
        assert_eq!(
            m["resumo"],
            "0 iguais, 0 movidos, 0 alterados, 1 movidos e alterados, 0 novos, 0 sumiram"
        );
        assert_eq!(m["lista"], json!(["movido e alterado: a.py para b.py"]));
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
