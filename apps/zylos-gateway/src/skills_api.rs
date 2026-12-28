//! Registro de contratos de skills: guarda e lista o que o Editor de Skills salva, numa pasta do
//! gateway (`ZYLOS_SKILLS_DIR`, padrão `<pasta de dados>/contratos-skills`), um arquivo JSON por skill.
//!
//! ## Endpoints (sob `/api/v1`)
//! - `GET    /skills/contracts`         lista `{ contracts: [{ name, description, category, updated_at }] }`
//! - `GET    /skills/contracts/:name`   a skill completa, com o `yaml`
//! - `POST   /skills/contracts`         cria ou atualiza `{ name, description, category, yaml }`
//! - `DELETE /skills/contracts/:name`   apaga
//! - `GET    /skills/instaladas`        as skills que os agentes usam de verdade (pastas com
//!   `SKILL.md` ou `skill.json`, as mesmas de `skills.listar`): `{ skills: [{ nome, descricao, pasta }] }`
//! - `GET    /skills/instaladas/:nome`  uma delas com as instruções (`conteudo`, até 60 KB)
//! - `POST   /skills/from-cli`, `POST /skills/:nome/assimilate`, `POST /skills/:nome/assimilate/porte`:
//!   o assimilador da F33 (ver `assimilador_api`)
//!
//! Ao atualizar uma skill, a versão anterior fica em `<nome>.json.<data-hora>.bak` (as `MAX_BACKUPS`
//! mais recentes): o editor ainda não recarrega os passos de uma skill salva, então salvar de novo
//! pode empobrecer o YAML, e estes arquivos são a rede de segurança (um só `.bak` era sobrescrito
//! pelo segundo Save e o original se perdia). Se a cópia falhar, o Save falha: não se sobrescreve
//! sem reserva. Eles não aparecem na listagem.
//!
//! O gateway só guarda: o YAML é do editor (que o valida na tela); aqui não é executado nem
//! interpretado. Nomes só aceitam letras, dígitos, `.`, `_`, `-` e espaço, sem ponto inicial (o nome
//! vira nome de arquivo); a escrita é atômica (arquivo temporário + renomear); há limite de tamanho
//! e de quantidade.

use std::path::{Path, PathBuf};

use crate::identidade::Identidade;
use crate::identidade::IdentidadeAdmin;
use axum::{
    extract::{Path as UrlPath, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};

const MAX_SKILLS: usize = 500;
const MAX_YAML: usize = 64 * 1024;
const MAX_DESC: usize = 2000;
const MAX_CATEGORIA: usize = 60;
const MAX_NOME: usize = 100;
/// Versões anteriores guardadas por skill.
const MAX_BACKUPS: usize = 10;

#[derive(Clone)]
pub struct SkillsState {
    dir: PathBuf,
    /// Caixa única de aprovações (F15): o assimilador pede aqui para instalar um plugin.
    aprovacoes: Option<std::sync::Arc<zylos_approval::ApprovalStore>>,
    avisos: crate::caixa_aprovacoes::Avisos,
}

impl SkillsState {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            aprovacoes: None,
            avisos: Default::default(),
        }
    }

    pub fn com_aprovacoes(mut self, store: std::sync::Arc<zylos_approval::ApprovalStore>) -> Self {
        self.aprovacoes = Some(store);
        self
    }

    /// Avisa as telas abertas do pedido que o assimilador põe na caixa.
    pub fn com_avisos(mut self, avisos: crate::caixa_aprovacoes::Avisos) -> Self {
        self.avisos = avisos;
        self
    }

    pub fn avisos(&self) -> &crate::caixa_aprovacoes::Avisos {
        &self.avisos
    }

    pub fn aprovacoes(&self) -> Option<&std::sync::Arc<zylos_approval::ApprovalStore>> {
        self.aprovacoes.as_ref()
    }

    /// A pasta onde ficam os contratos (e `assimilador/`).
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Pasta de `ZYLOS_SKILLS_DIR` (padrão `<pasta de dados>/contratos-skills`).
    pub fn do_ambiente() -> Self {
        Self::new(crate::dados::caminho_ou(
            "ZYLOS_SKILLS_DIR",
            "contratos-skills",
        ))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Skill {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub yaml: String,
    #[serde(default)]
    pub updated_at: String,
}

/// Nome seguro (vira nome de arquivo): sem barra, sem `..`, sem ponto inicial.
pub fn nome_valido(n: &str) -> bool {
    !n.is_empty()
        && n.chars().count() <= MAX_NOME
        && !n.starts_with('.')
        && !n.ends_with(' ')
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ' '))
}

fn caminho(dir: &Path, nome: &str) -> Option<PathBuf> {
    nome_valido(nome).then(|| dir.join(format!("{nome}.json")))
}

fn problema(status: StatusCode, titulo: &str) -> Response {
    (status, Json(serde_json::json!({ "error": titulo }))).into_response()
}

/// Confere o que o cliente mandou; devolve o motivo em palavras se não serve.
pub fn validar(s: &Skill) -> Result<(), &'static str> {
    if !nome_valido(&s.name) {
        return Err("nome inválido: use letras sem acento, dígitos, ponto, hífen, sublinhado e espaço (até 100)");
    }
    if s.description.chars().count() > MAX_DESC {
        return Err("descrição longa demais (até 2000 caracteres)");
    }
    if s.category.chars().count() > MAX_CATEGORIA || s.category.chars().any(char::is_control) {
        return Err("categoria inválida (até 60 caracteres, sem controle)");
    }
    if s.yaml.len() > MAX_YAML {
        return Err("yaml grande demais (até 64 KB)");
    }
    Ok(())
}

fn ler(dir: &Path, nome: &str) -> Option<Skill> {
    let p = caminho(dir, nome)?;
    // Não segue link simbólico.
    if !std::fs::symlink_metadata(&p).ok()?.is_file() {
        return None;
    }
    serde_json::from_slice(&std::fs::read(&p).ok()?).ok()
}

fn listar(dir: &Path) -> Vec<Skill> {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut skills: Vec<Skill> = entradas
        .filter_map(Result::ok)
        .filter_map(|e| {
            let nome = e.file_name().into_string().ok()?;
            let base = nome.strip_suffix(".json")?;
            ler(dir, base)
        })
        .collect();
    skills.sort_by_key(|s| s.name.to_lowercase());
    skills.truncate(MAX_SKILLS);
    skills
}

/// Existe uma skill cujo nome é igual a `nome` ignorando maiúsculas, mas não idêntico?
fn colide_por_maiusculas(dir: &Path, nome: &str) -> bool {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return false;
    };
    entradas
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|f| f.strip_suffix(".json").map(str::to_string))
        .any(|existente| existente != nome && existente.to_lowercase() == nome.to_lowercase())
}

/// Copia o arquivo atual para `<nome>.json.<data-hora>.bak` e apaga as reservas mais antigas além
/// de `MAX_BACKUPS`. Erro aqui impede o Save: sem reserva não se sobrescreve.
fn guardar_reserva(dir: &Path, nome: &str, atual: &Path) -> Result<(), String> {
    let prefixo = format!("{nome}.json.");
    let marca = chrono::Utc::now().format("%Y%m%dT%H%M%S%9f");
    std::fs::copy(atual, dir.join(format!("{prefixo}{marca}.bak")))
        .map_err(|e| format!("reserva falhou: {e}"))?;
    let mut reservas: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|f| f.starts_with(&prefixo) && f.ends_with(".bak"))
        .collect();
    reservas.sort();
    let sobra = reservas.len().saturating_sub(MAX_BACKUPS);
    for velha in reservas.into_iter().take(sobra) {
        let _ = std::fs::remove_file(dir.join(velha));
    }
    Ok(())
}

async fn get_contracts(State(st): State<SkillsState>, _quem: Identidade) -> Response {
    let dir = st.dir.clone();
    match tokio::task::spawn_blocking(move || listar(&dir)).await {
        Ok(skills) => {
            let resumo: Vec<_> = skills
                .into_iter()
                .map(|s| {
                    serde_json::json!({
                        "name": s.name,
                        "description": s.description,
                        "category": s.category,
                        "updated_at": s.updated_at,
                    })
                })
                .collect();
            Json(serde_json::json!({ "contracts": resumo })).into_response()
        }
        Err(_) => problema(
            StatusCode::INTERNAL_SERVER_ERROR,
            "falha ao listar as skills",
        ),
    }
}

async fn get_contract(
    State(st): State<SkillsState>,
    _quem: Identidade,
    UrlPath(nome): UrlPath<String>,
) -> Response {
    let dir = st.dir.clone();
    match tokio::task::spawn_blocking(move || ler(&dir, &nome)).await {
        Ok(Some(s)) => Json(s).into_response(),
        _ => problema(StatusCode::NOT_FOUND, "skill não encontrada"),
    }
}

async fn post_contract(
    State(st): State<SkillsState>,
    _quem: IdentidadeAdmin,
    Json(mut s): Json<Skill>,
) -> Response {
    if let Err(m) = validar(&s) {
        return problema(StatusCode::UNPROCESSABLE_ENTITY, m);
    }
    s.updated_at = chrono::Utc::now().to_rfc3339();
    let dir = st.dir.clone();
    let r = tokio::task::spawn_blocking(move || -> Result<bool, String> {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let destino = caminho(&dir, &s.name).ok_or("nome inválido")?;
        // "Deploy" e "deploy" viram o MESMO arquivo no Windows/macOS: recusa o nome que só difere
        // por maiúsculas de uma skill que já existe, em qualquer sistema (o comportamento não
        // pode depender de onde o gateway roda).
        if colide_por_maiusculas(&dir, &s.name) {
            return Err(
                "colisao: já existe uma skill com esse nome (maiúsculas não diferenciam)".into(),
            );
        }
        let novo = !destino.exists();
        if novo && listar(&dir).len() >= MAX_SKILLS {
            return Err("limite de skills atingido".into());
        }
        // Atualização: guarda a versão anterior numa cópia nova (nunca sobrescreve outra reserva).
        if !novo {
            guardar_reserva(&dir, &s.name, &destino)?;
        }
        // Escrita atômica: arquivo temporário na mesma pasta, depois renomeia por cima.
        let tmp = dir.join(format!(".{}.tmp", uuid::Uuid::new_v4()));
        std::fs::write(
            &tmp,
            serde_json::to_vec_pretty(&s).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &destino).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            e.to_string()
        })?;
        Ok(novo)
    })
    .await;
    match r {
        Ok(Ok(novo)) => {
            let status = if novo {
                StatusCode::CREATED
            } else {
                StatusCode::OK
            };
            (status, Json(serde_json::json!({ "saved": true }))).into_response()
        }
        Ok(Err(e)) if e.starts_with("colisao") => problema(
            StatusCode::CONFLICT,
            "já existe uma skill com esse nome (maiúsculas não diferenciam)",
        ),
        Ok(Err(e)) if e.contains("limite") => {
            problema(StatusCode::CONFLICT, "limite de skills atingido")
        }
        _ => problema(
            StatusCode::INTERNAL_SERVER_ERROR,
            "falha ao guardar a skill",
        ),
    }
}

async fn delete_contract(
    State(st): State<SkillsState>,
    _quem: IdentidadeAdmin,
    UrlPath(nome): UrlPath<String>,
) -> Response {
    let Some(p) = caminho(&st.dir, &nome) else {
        return problema(StatusCode::UNPROCESSABLE_ENTITY, "nome inválido");
    };
    let r = tokio::task::spawn_blocking(move || -> std::io::Result<()> {
        if !std::fs::symlink_metadata(&p)?.is_file() {
            return Err(std::io::ErrorKind::NotFound.into());
        }
        std::fs::remove_file(&p)
    })
    .await;
    match r {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err(e)) if e.kind() == std::io::ErrorKind::NotFound => {
            problema(StatusCode::NOT_FOUND, "skill não encontrada")
        }
        _ => problema(StatusCode::INTERNAL_SERVER_ERROR, "falha ao apagar a skill"),
    }
}

/// Pastas onde os agentes procuram skills (as mesmas da ferramenta `skills.listar`).
fn raizes_dos_agentes() -> Vec<PathBuf> {
    zylos_ferramentas::skills::raizes_do_ambiente(&|k| std::env::var(k).ok())
}

const MAX_INSTRUCOES: usize = 60_000;

/// A lista de `GET /skills/instaladas` para estas pastas.
/// Só as skills globais e as do inquilino `tenant` (as de outro inquilino ficam de fora).
fn listar_instaladas(raizes: &[PathBuf], tenant: &str) -> serde_json::Value {
    let lista: Vec<serde_json::Value> = zylos_ferramentas::skills::descobrir(raizes, Some(tenant))
        .iter()
        .map(|s| {
            serde_json::json!({
                "nome": s.nome,
                "descricao": s.descricao,
                "pasta": s.pasta.display().to_string(),
            })
        })
        .collect();
    serde_json::json!({
        "skills": lista,
        "pastas": raizes.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
    })
}

/// Uma skill com as instruções (cortadas em `MAX_INSTRUCOES`), se existir nestas pastas.
fn ler_instalada(raizes: &[PathBuf], tenant: &str, nome: &str) -> Option<serde_json::Value> {
    let s = zylos_ferramentas::skills::descobrir(raizes, Some(tenant))
        .into_iter()
        .find(|s| s.nome == nome)?;
    let mut conteudo = std::fs::read_to_string(&s.arquivo).unwrap_or_default();
    if conteudo.len() > MAX_INSTRUCOES {
        let mut corte = MAX_INSTRUCOES;
        while !conteudo.is_char_boundary(corte) {
            corte -= 1;
        }
        conteudo.truncate(corte);
    }
    Some(serde_json::json!({
        "nome": s.nome,
        "descricao": s.descricao,
        "pasta": s.pasta.display().to_string(),
        "conteudo": conteudo,
    }))
}

/// `GET /skills/instaladas` — as skills instaladas que os agentes enxergam.
async fn get_instaladas(quem: Identidade) -> Response {
    let raizes = raizes_dos_agentes();
    let corpo = tokio::task::spawn_blocking(move || listar_instaladas(&raizes, &quem.tenant))
        .await
        .unwrap_or_else(|_| serde_json::json!({"skills": [], "pastas": []}));
    Json(corpo).into_response()
}

/// `GET /skills/instaladas/:nome` — a skill com as instruções.
async fn get_instalada(quem: Identidade, UrlPath(nome): UrlPath<String>) -> Response {
    let raizes = raizes_dos_agentes();
    let achada = tokio::task::spawn_blocking(move || ler_instalada(&raizes, &quem.tenant, &nome))
        .await
        .ok()
        .flatten();
    match achada {
        Some(corpo) => Json(corpo).into_response(),
        None => problema(StatusCode::NOT_FOUND, "skill não encontrada"),
    }
}

/// Pedido de prévia ou de instalação de uma skill de fora (F51.5 no cockpit).
#[derive(Debug, Deserialize)]
struct PedidoImportar {
    /// URL `https://` de um repositório git (pasta do servidor não é aceita aqui).
    fonte: String,
    /// Nome ou caminho relativo da skill, quando a fonte é um catálogo.
    #[serde(default)]
    nome: Option<String>,
    /// Só na instalação: a impressão que a prévia mostrou.
    #[serde(default)]
    impressao: Option<String>,
    /// Só na instalação: a pessoa confirmou a licença copyleft.
    #[serde(default)]
    aceitar_copyleft: bool,
}

/// Faz a prévia da skill achada em `pasta` e, se o pedido traz a impressão, instala em `raiz`.
/// Puro de rede: a rota já abriu (clonou) a fonte, e `conferir` é a consulta ao OSV (32.9).
fn previa_ou_instalar(
    pasta: &Path,
    pedido: &PedidoImportar,
    raiz: &Path,
    hosts: &[String],
    conferir: impl FnOnce(&mut zylos_ferramentas::skills_importar::Previa),
) -> Result<serde_json::Value, String> {
    use zylos_ferramentas::skills_importar as imp;
    let origem = imp::achar(pasta, pedido.nome.as_deref())?;
    let mut p = imp::previa(&origem, raiz, hosts)?;
    conferir(&mut p);
    let corpo = serde_json::json!({
        "nome": p.nome,
        "descricao": p.descricao,
        "instrucoes": p.instrucoes,
        "ferramentas": p.ferramentas,
        "modelo": p.modelo,
        "subagente": p.subagente,
        "licenca": p.licenca,
        "licenca_copyleft": p.licenca_copyleft,
        "substitui": p.substitui,
        "veredito": p.varredura.veredito,
        "scripts": p.varredura.scripts,
        "avisos": p.avisos(),
        "bloqueada": p.bloqueada(),
        "impressao": p.impressao,
        "instalada": pedido.impressao.is_some(),
    });
    let Some(vista) = pedido.impressao.as_deref() else {
        return Ok(corpo);
    };
    if vista != p.impressao {
        return Err("a skill mudou depois da prévia; veja a prévia de novo".into());
    }
    if p.licenca_copyleft && !pedido.aceitar_copyleft {
        return Err("licença copyleft: confirme antes de instalar".into());
    }
    imp::instalar(&p, &pedido.fonte, raiz)?;
    Ok(corpo)
}

/// `POST /skills/importar` — prévia (sem `impressao`) ou instalação (com a `impressao` da
/// prévia) de uma skill de um repositório git. Só administrador: instalar muda o que os
/// agentes do servidor carregam.
async fn post_importar(_quem: IdentidadeAdmin, Json(pedido): Json<PedidoImportar>) -> Response {
    let raizes = raizes_dos_agentes();
    // Uma importação por vez: duas instalações juntas brigariam pela pasta e pelo skills.lock.
    static VEZ: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let r = tokio::task::spawn_blocking(move || {
        let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
        let ambiente = |k: &str| std::env::var(k).ok();
        let teto = zylos_ferramentas::skills_importar::teto_do_clone(&ambiente);
        let fonte = zylos_ferramentas::skills_importar::abrir_fonte(&pedido.fonte, false, teto)?;
        let raiz = raizes
            .iter()
            .find(|r| r.is_dir())
            .or(raizes.first())
            .cloned()
            .ok_or_else(|| "nenhuma pasta de skills configurada".to_string())?;
        let hosts = zylos_ferramentas::skills::hosts_aceitos(&ambiente);
        let osv = zylos_ferramentas::osv::Osv::do_ambiente(&ambiente)?;
        let rt = tokio::runtime::Handle::current();
        previa_ou_instalar(&fonte.pasta, &pedido, &raiz, &hosts, |p| {
            rt.block_on(zylos_ferramentas::skills_importar::conferir_dependencias(
                p, &osv,
            ))
        })
    })
    .await;
    match r {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => problema(StatusCode::UNPROCESSABLE_ENTITY, &e),
        Err(_) => problema(
            StatusCode::INTERNAL_SERVER_ERROR,
            "falha ao importar a skill",
        ),
    }
}

/// Roteador com estado próprio (vira `Router<()>` para o `.merge`).
pub fn create_skills_router(state: SkillsState) -> Router {
    Router::new()
        .route("/skills/contracts", get(get_contracts).post(post_contract))
        .route(
            "/skills/contracts/:name",
            get(get_contract).delete(delete_contract),
        )
        .route("/skills/instaladas", get(get_instaladas))
        .route("/skills/instaladas/:nome", get(get_instalada))
        .route("/skills/importar", axum::routing::post(post_importar))
        .merge(crate::assimilador_api::rotas())
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(nome: &str) -> Skill {
        Skill {
            name: nome.into(),
            description: "d".into(),
            category: "c".into(),
            yaml: "name: x\n".into(),
            updated_at: String::new(),
        }
    }

    #[test]
    fn nomes_e_limites() {
        assert!(validar(&skill("Hello World")).is_ok());
        for ruim in ["", ".env", "..", "a/b", "a\\b", "é", "fim "] {
            assert!(validar(&skill(ruim)).is_err(), "{ruim:?}");
        }
        let mut s = skill("ok");
        s.yaml = "x".repeat(MAX_YAML + 1);
        assert!(validar(&s).is_err());
        s.yaml.clear();
        s.description = "x".repeat(MAX_DESC + 1);
        assert!(validar(&s).is_err());
        s.description.clear();
        s.category = "linha\nquebrada".into();
        assert!(validar(&s).is_err());
    }

    #[test]
    fn instaladas_listam_e_leem_as_pastas_dos_agentes() {
        let d = tempfile::tempdir().unwrap();
        let pasta = d.path().join("resumir");
        std::fs::create_dir_all(&pasta).unwrap();
        std::fs::write(
            pasta.join("SKILL.md"),
            format!(
                "---\nname: resumir\ndescription: Resume textos\n---\n{}",
                "é".repeat(MAX_INSTRUCOES)
            ),
        )
        .unwrap();
        std::fs::create_dir_all(d.path().join("vazia")).unwrap();
        let raizes = vec![d.path().to_path_buf()];

        let l = listar_instaladas(&raizes, "local");
        let skills = l["skills"].as_array().unwrap();
        assert_eq!(skills.len(), 1, "{l}");
        assert_eq!(skills[0]["nome"], "resumir");
        assert_eq!(skills[0]["descricao"], "Resume textos");
        assert_eq!(l["pastas"][0], d.path().display().to_string());

        let s = ler_instalada(&raizes, "local", "resumir").unwrap();
        let c = s["conteudo"].as_str().unwrap();
        assert!(c.starts_with("---\nname: resumir"));
        assert!(c.len() <= MAX_INSTRUCOES, "corta em {MAX_INSTRUCOES}");
        assert!(ler_instalada(&raizes, "local", "vazia").is_none());
        assert!(ler_instalada(&raizes, "local", "nao-existe").is_none());
    }
    #[test]
    fn importar_mostra_previa_e_so_instala_com_a_impressao_certa() {
        let fonte = tempfile::tempdir().unwrap();
        let raiz = tempfile::tempdir().unwrap();
        let s = fonte.path().join("resumir");
        std::fs::create_dir_all(&s).unwrap();
        std::fs::write(
            s.join("SKILL.md"),
            "---\nname: resumir\ndescription: Resume textos\nlicense: MIT\n---\nResuma.\n",
        )
        .unwrap();
        let mut pedido = PedidoImportar {
            fonte: "https://exemplo.invalid/skills.git".into(),
            nome: Some("resumir".into()),
            impressao: None,
            aceitar_copyleft: false,
        };
        let v = previa_ou_instalar(fonte.path(), &pedido, raiz.path(), &[], |_| ()).unwrap();
        assert_eq!(v["nome"], "resumir");
        assert_eq!(v["licenca"], "MIT");
        assert_eq!(v["bloqueada"], false);
        assert!(!raiz.path().join("resumir").exists(), "prévia não grava");
        pedido.impressao = Some("sha256:outra".into());
        assert!(previa_ou_instalar(fonte.path(), &pedido, raiz.path(), &[], |_| ()).is_err());
        pedido.impressao = v["impressao"].as_str().map(String::from);
        let malicioso = |p: &mut zylos_ferramentas::skills_importar::Previa| {
            p.osv.bloqueada = true;
        };
        assert!(previa_ou_instalar(fonte.path(), &pedido, raiz.path(), &[], malicioso).is_err());
        let v = previa_ou_instalar(fonte.path(), &pedido, raiz.path(), &[], |_| ()).unwrap();
        assert_eq!(v["instalada"], true);
        assert!(raiz.path().join("resumir/zylos-origem.json").is_file());
    }
}
