//! Promoção ao núcleo: prepara o pacote e abre o PR rascunho (F33 trilha B).
//!
//! Dois passos, só para administrador, nunca merge aqui: preparar o pacote e abrir o
//! cartão na caixa de aprovações; com o cartão aprovado, abrir o PR rascunho.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use axum::{
    extract::{Path as UrlPath, State},
    http::StatusCode,
    response::Response,
    routing::post,
    Json, Router,
};
use base64::Engine as _;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use zylos_assimilator::forca::{self, Livro};
use zylos_assimilator::porte_wasm::PorteWasm;
use zylos_assimilator::record::{ARQ_GRAVACAO, ARQ_HELDOUT};
use zylos_assimilator::rules::{auditar, Regras, ARQ_CONHECIDAS, ARQ_REGRAS};
use zylos_assimilator::selftest::selftest;
use zylos_assimilator::{gate, GateOpts, Recording};
use zylos_prs::forja::Forja;
use zylos_prs::git::GitLocal;
use zylos_prs::vazamento::varrer_bytes;

use crate::assimilador_api::{pasta_do_assimilador, problema, raizes};
use crate::identidade::IdentidadeAdmin;
use crate::prs_api::forja_e_git;
use crate::skills_api::{nome_valido, SkillsState};

const FERRAMENTA: &str = "skills.promover_ao_nucleo";
const MAX_FONTES: usize = 40;
const MAX_FONTES_BYTES: usize = 512 * 1024;
const MAX_PACOTE_BYTES: usize = 4 * 1024 * 1024;
const MAX_EXEMPLOS: usize = 3;
const CORTE_EXEMPLO: usize = 300;

/// Uma publicação por vez: dois cliques não abrem dois ramos.
static ABRINDO: Mutex<()> = Mutex::new(());

#[derive(Debug, Deserialize)]
pub struct PedidoPromover {
    pub fontes: Vec<Fonte>,
}

#[derive(Debug, Deserialize)]
pub struct Fonte {
    pub caminho: String,
    pub conteudo: String,
}

#[derive(Debug, Deserialize)]
pub struct PedidoAbrir {
    pub aprovacao_id: String,
}

#[derive(Debug, Clone)]
pub struct Pacote {
    pub skill: String,
    pub slug: String,
    pub plugin_sha256: String,
    pub dependencias: Vec<String>,
    pub arquivos: Vec<(String, Vec<u8>)>,
}

impl Pacote {
    pub fn sha256(&self) -> String {
        let mut h = Sha256::new();
        for (caminho, bytes) in &self.arquivos {
            h.update(caminho.as_bytes());
            h.update((bytes.len() as u64).to_le_bytes());
            h.update(bytes);
        }
        hex::encode(h.finalize())
    }
}

/// Minúsculas, `_` vira `-`, só `[a-z0-9-]`, começa por letra, até 50, sem `--`.
pub fn slug(nome: &str) -> Result<String, String> {
    let mut s = String::new();
    for c in nome.chars() {
        match c {
            'a'..='z' | '0'..='9' => s.push(c),
            'A'..='Z' => s.push(c.to_ascii_lowercase()),
            '_' | '-' => s.push('-'),
            _ => {}
        }
    }
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    let s = s.trim_matches('-').to_string();
    if !s.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return Err(format!("slug inválido para {nome}"));
    }
    if s.len() > 50 {
        return Err(format!("slug longo demais para {nome}"));
    }
    Ok(s)
}

/// `true` quando o texto traz um caminho do Windows com a letra do disco (`C:\Python312\python.exe`).
/// Pede mais uma pasta ou um ponto depois do primeiro nome, para não confundir com `a:\alfa`.
fn tem_caminho_do_windows(texto: &str) -> bool {
    let b = texto.as_bytes();
    (1..b.len()).any(|i| {
        let disco = b[i] == b':'
            && b[i - 1].is_ascii_alphabetic()
            && (i == 1 || !b[i - 2].is_ascii_alphanumeric())
            && matches!(b.get(i + 1), Some(b'\\' | b'/'));
        if !disco {
            return false;
        }
        let resto = texto[i + 1..].trim_start_matches(['\\', '/']);
        let fim = resto
            .find(|c: char| !c.is_alphanumeric() && !" ._-()~+".contains(c))
            .unwrap_or(resto.len());
        fim > 0 && (resto[fim..].starts_with(['\\', '/']) || resto[..fim].contains('.'))
    })
}

/// Lugares do JSON com caminho do Windows. Olha o texto já sem os escapes, porque no arquivo cru
/// `"a:\n"` é quebra de linha.
fn caminhos_no_json(onde: &str, v: &Value, achados: &mut Vec<String>) {
    match v {
        Value::String(s) if tem_caminho_do_windows(s) => achados.push(onde.to_string()),
        Value::Array(itens) => {
            for (i, item) in itens.iter().enumerate() {
                caminhos_no_json(&format!("{onde}[{i}]"), item, achados);
            }
        }
        Value::Object(campos) => {
            for (i, (chave, valor)) in campos.iter().enumerate() {
                // A chave com caminho não se repete na mensagem.
                if tem_caminho_do_windows(chave) {
                    achados.push(format!("{onde}, campo {}", i + 1));
                } else {
                    caminhos_no_json(&format!("{onde}.{chave}"), valor, achados);
                }
            }
        }
        _ => {}
    }
}

/// O pacote vai para um repositório que pode ser público: chave, e-mail ou caminho do computador
/// barra antes de a pessoa aprovar e de novo antes de publicar, para pegar pacote preparado por
/// uma versão mais antiga.
fn conferir_vazamentos(arquivos: &[(String, Vec<u8>)]) -> Result<(), String> {
    let mut vazamentos: Vec<String> = arquivos
        .iter()
        .flat_map(|(c, b)| varrer_bytes(c, b))
        .map(|a| format!("{}:{} ({:?})", a.arquivo, a.linha, a.tipo))
        .collect();
    for (caminho, bytes) in arquivos.iter().filter(|(c, _)| c.ends_with(".json")) {
        let v: Value = serde_json::from_slice(bytes)
            .map_err(|e| format!("{caminho} não é JSON válido: {e}"))?;
        let mut achados = Vec::new();
        caminhos_no_json("", &v, &mut achados);
        vazamentos.extend(
            achados
                .iter()
                .map(|a| format!("{caminho}{a} (caminho do Windows)")),
        );
    }
    if vazamentos.is_empty() {
        return Ok(());
    }
    vazamentos.truncate(10);
    Err(format!(
        "o pacote tem dado que não pode ir para o repositório: {} (caminho do computador na \
         gravação some gravando a skill de novo; dentro do .wasm, compilando com \
         --remap-path-prefix)",
        vazamentos.join(", ")
    ))
}

fn pasta_promocoes(pasta_dados: &Path) -> PathBuf {
    pasta_dados.join("promocoes")
}

fn gravar_pacote(pasta_dados: &Path, pacote: &Pacote) -> Result<String, String> {
    let sha = pacote.sha256();
    let mut arquivos = Vec::new();
    for (caminho, bytes) in &pacote.arquivos {
        arquivos.push(json!({
            "caminho": caminho,
            "conteudo_base64": base64::engine::general_purpose::STANDARD.encode(bytes),
        }));
    }
    let corpo = json!({
        "skill": pacote.skill,
        "slug": pacote.slug,
        "plugin_sha256": pacote.plugin_sha256,
        "dependencias": pacote.dependencias,
        "arquivos": arquivos,
    });
    let pasta = pasta_promocoes(pasta_dados);
    std::fs::create_dir_all(&pasta).map_err(|e| format!("criar promocoes: {e}"))?;
    std::fs::write(
        pasta.join(format!("{sha}.json")),
        serde_json::to_string(&corpo).map_err(|e| format!("serializar pacote: {e}"))?,
    )
    .map_err(|e| format!("gravar pacote: {e}"))?;
    Ok(sha)
}

fn carregar_pacote(pasta_dados: &Path, sha: &str) -> Result<Pacote, String> {
    if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("SHA do pacote inválido".into());
    }
    let texto = std::fs::read_to_string(pasta_promocoes(pasta_dados).join(format!("{sha}.json")))
        .map_err(|e| format!("pacote {sha} não encontrado: {e}"))?;
    let v: Value = serde_json::from_str(&texto).map_err(|e| format!("pacote inválido: {e}"))?;
    let mut arquivos = Vec::new();
    for a in v["arquivos"].as_array().ok_or("pacote sem arquivos")? {
        let caminho = a["caminho"]
            .as_str()
            .ok_or("arquivo sem caminho")?
            .to_string();
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(a["conteudo_base64"].as_str().ok_or("arquivo sem bytes")?)
            .map_err(|e| format!("base64 inválido em {caminho}: {e}"))?;
        arquivos.push((caminho, bytes));
    }
    let pacote = Pacote {
        skill: v["skill"].as_str().unwrap_or_default().to_string(),
        slug: v["slug"].as_str().unwrap_or_default().to_string(),
        plugin_sha256: v["plugin_sha256"].as_str().unwrap_or_default().to_string(),
        dependencias: v["dependencias"]
            .as_array()
            .map(|d| {
                d.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
        arquivos,
    };
    if pacote.sha256() != sha {
        return Err(format!("sha do pacote não confere: {sha}"));
    }
    Ok(pacote)
}

fn validar_caminho(caminho: &str) -> Result<(), String> {
    if caminho.is_empty() || caminho.starts_with('/') || caminho.contains('\\') {
        return Err(format!("caminho inválido: {caminho}"));
    }
    for parte in caminho.split('/') {
        if parte.is_empty() || parte == "." || parte == ".." {
            return Err(format!("caminho inválido: {caminho}"));
        }
    }
    let ok = caminho == "Cargo.toml"
        || caminho == "Cargo.lock"
        || caminho == "PORTE.toml"
        || (caminho.starts_with("src/") && caminho.ends_with(".rs"))
        || (caminho.starts_with("tests/") && caminho.ends_with(".rs"));
    if !ok {
        return Err(format!("caminho não permitido: {caminho}"));
    }
    Ok(())
}

fn ler_cargo_toml(texto: &str, slug: &str) -> Result<Vec<String>, String> {
    let v: toml::Value = texto
        .parse()
        .map_err(|e| format!("Cargo.toml inválido: {e}"))?;
    let nome = v
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(|n| n.as_str());
    if nome != Some(&format!("zylos-plugin-{slug}")) {
        return Err(format!("package.name deve ser zylos-plugin-{slug}"));
    }
    if v.get("build-dependencies").is_some() {
        return Err("build-dependencies não permitido".into());
    }
    if let Some(target) = v.get("target") {
        if let Some(tabela) = target.as_table() {
            for (chave, valor) in tabela {
                if chave.contains("build-dependencies") || valor.get("build-dependencies").is_some()
                {
                    return Err("build-dependencies em target não permitido".into());
                }
            }
        }
    }
    if v.get("package").and_then(|p| p.get("build")).is_some() {
        return Err("package.build não permitido".into());
    }
    if v.get("patch").is_some() || v.get("replace").is_some() {
        return Err("patch/replace não permitido".into());
    }
    if v.get("package").and_then(|p| p.get("links")).is_some() {
        return Err("package.links não permitido".into());
    }
    let mut deps = Vec::new();
    for secao in ["dependencies", "dev-dependencies"] {
        if let Some(tabela) = v.get(secao).and_then(|d| d.as_table()) {
            for (nome, valor) in tabela {
                if let Some(t) = valor.as_table() {
                    if t.contains_key("git") || t.contains_key("path") || t.contains_key("registry")
                    {
                        return Err(format!(
                            "dependência {nome} com git/path/registry não permitida"
                        ));
                    }
                }
                deps.push(nome.clone());
            }
        }
    }
    if !v.get("workspace").is_some_and(|w| w.is_table()) {
        return Err("[workspace] obrigatório".into());
    }
    let crate_type = v
        .get("lib")
        .and_then(|l| l.get("crate-type"))
        .and_then(|c| c.as_array());
    let tem_cdylib = crate_type.is_some_and(|arr| arr.iter().any(|x| x.as_str() == Some("cdylib")));
    if !tem_cdylib {
        return Err("lib.crate-type deve incluir cdylib".into());
    }
    Ok(deps)
}

/// A gravação que vai no pacote, sem a hora em que foi feita: gravar de novo a mesma coisa dá o
/// mesmo pacote, e "Abrir" devolve o PR que já existe em vez de criar outro (defeito 336).
fn gravacao_sem_hora(rec: &Recording) -> std::io::Result<Vec<u8>> {
    let mut rec = rec.clone();
    rec.gravado_em.clear();
    Ok(serde_json::to_vec_pretty(&rec)?)
}

/// Prepara o pacote e abre o cartão. Síncrona; chamada dentro de `spawn_blocking`.
pub fn preparar(
    pasta_dados: &Path,
    raizes_skills: &[PathBuf],
    nome: &str,
    fontes: Vec<Fonte>,
) -> Result<Pacote, String> {
    let slug = slug(nome)?;
    if fontes.len() < 2 || fontes.len() > MAX_FONTES {
        return Err(format!("fontes: entre 2 e {MAX_FONTES} arquivos"));
    }
    let mut vistos = HashSet::new();
    let mut total = 0usize;
    let mut por_caminho: Vec<(String, Vec<u8>)> = Vec::new();
    for f in &fontes {
        validar_caminho(&f.caminho)?;
        if !vistos.insert(f.caminho.to_ascii_lowercase()) {
            return Err(format!("caminho repetido: {}", f.caminho));
        }
        total += f.conteudo.len();
        if total > MAX_FONTES_BYTES {
            return Err("fontes passam de 512 KB no total".into());
        }
        por_caminho.push((f.caminho.clone(), f.conteudo.clone().into_bytes()));
    }
    // O navegador entrega os arquivos na ordem que quiser; a impressão digital do pacote não pode
    // mudar por isso (defeito 336).
    por_caminho.sort();
    let tem = |c: &str| por_caminho.iter().any(|(p, _)| p == c);
    if !tem("Cargo.toml") || !tem("Cargo.lock") || !tem("src/lib.rs") {
        return Err("obrigatórios: Cargo.toml, Cargo.lock e src/lib.rs".into());
    }
    let cargo = fontes
        .iter()
        .find(|f| f.caminho == "Cargo.toml")
        .map(|f| f.conteudo.as_str())
        .unwrap_or_default();
    let dependencias = ler_cargo_toml(cargo, &slug)?;

    let pasta_plugin = raizes_skills
        .iter()
        .map(|r| r.join("plugins").join(nome))
        .find(|p| p.join("plugin.json").is_file())
        .ok_or("o plugin não está instalado; instale antes de promover")?;
    let manifesto = std::fs::read_to_string(pasta_plugin.join("plugin.json"))
        .map_err(|e| format!("plugin instalado não encontrado: {e}"))?;
    let m: Value =
        serde_json::from_str(&manifesto).map_err(|e| format!("plugin.json inválido: {e}"))?;
    if m["skill"].as_str() != Some(nome) {
        return Err("plugin.json não é desta skill".into());
    }
    let plugin_sha256 = m["plugin_sha256"]
        .as_str()
        .ok_or("plugin.json sem plugin_sha256")?
        .to_string();
    let wasm = std::fs::read(pasta_plugin.join("plugin.wasm"))
        .map_err(|e| format!("plugin.wasm não encontrado: {e}"))?;
    let porte = PorteWasm::de_bytes(&wasm).map_err(|e| format!("plugin inválido: {e}"))?;
    if porte.sha256 != plugin_sha256 {
        return Err("SHA do plugin não confere com o manifesto".into());
    }

    let rec = Recording::carregar(pasta_dados).map_err(|e| format!("sem gravação: {e}"))?;
    if !rec.integra() {
        return Err("gravação não integra".into());
    }
    let regras = Regras::carregar(pasta_dados, &rec.skill).ok();
    let mut livro = Livro::carregar(&pasta_dados.join(forca::ARQ_PROVAS))
        .map_err(|e| format!("livro de provas: {e}"))?;
    livro.so_do_porte(&porte.sha256);
    let opts = GateOpts {
        proibidos: vec![pasta_dados.to_path_buf()],
        conhecidas: regras.map(|r| r.conhecidas().to_vec()).unwrap_or_default(),
        livro: Some(livro),
        // O mesmo que `tests/promovidos.rs` exige no repositório.
        exigir_caso_de_erro: true,
        ..Default::default()
    };
    if !selftest(&rec, &opts).confiavel() {
        return Err(
            "a gravação não serve de prova: o self-test não recusou os portes errados (falta um \
             caso que termina em erro?)"
                .into(),
        );
    }
    let g = gate(&rec, &porte, &opts);
    if !g.aprovado() {
        return Err(format!("portão reprovou: {}", g.resumo()));
    }

    let mut arquivos: Vec<(String, Vec<u8>)> = Vec::new();
    for (caminho, bytes) in &por_caminho {
        arquivos.push((
            format!("crates/zylos-sandbox/plugins/{slug}/{caminho}"),
            bytes.clone(),
        ));
    }
    arquivos.push((
        format!("crates/zylos-sandbox/tests/plugins/{slug}.wasm"),
        wasm.clone(),
    ));
    let manifesto_nucleo = json!({
        "skill": nome,
        "plugin_sha256": plugin_sha256,
        "exemplos": m["exemplos"].clone(),
    });
    arquivos.push((
        format!("crates/zylos-sandbox/tests/plugins/{slug}.json"),
        serde_json::to_string(&manifesto_nucleo)
            .map_err(|e| format!("manifesto: {e}"))?
            .into_bytes(),
    ));
    for (arquivo, obrigatorio) in [
        (ARQ_GRAVACAO, true),
        (ARQ_HELDOUT, true),
        (ARQ_REGRAS, false),
        (ARQ_CONHECIDAS, false),
    ] {
        let lido = if arquivo == ARQ_GRAVACAO {
            gravacao_sem_hora(&rec)
        } else {
            std::fs::read(pasta_dados.join(arquivo))
        };
        match lido {
            Ok(b) => arquivos.push((
                format!("crates/zylos-assimilator/tests/fixtures/promovidos/{slug}/{arquivo}"),
                b,
            )),
            Err(e) if obrigatorio => return Err(format!("{arquivo}: {e}")),
            Err(_) => {}
        }
    }
    conferir_vazamentos(&arquivos)?;
    let total_pacote: usize = arquivos.iter().map(|(_, b)| b.len()).sum();
    if total_pacote > MAX_PACOTE_BYTES {
        return Err("pacote passa de 4 MB".into());
    }
    let pacote = Pacote {
        skill: nome.to_string(),
        slug,
        plugin_sha256,
        dependencias,
        arquivos,
    };
    gravar_pacote(pasta_dados, &pacote)?;
    Ok(pacote)
}

/// As primeiras entradas gravadas, para a pessoa ver no cartão o que vai ficar público.
fn exemplos_da_gravacao(pacote: &Pacote) -> Vec<String> {
    pacote
        .arquivos
        .iter()
        .find(|(c, _)| c.ends_with(ARQ_GRAVACAO))
        .and_then(|(_, b)| serde_json::from_slice::<Value>(b).ok())
        .and_then(|v| v["cases"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .take(MAX_EXEMPLOS)
        .map(|c| {
            c["entrada"]
                .to_string()
                .chars()
                .take(CORTE_EXEMPLO)
                .collect()
        })
        .collect()
}

async fn post_promover(
    State(st): State<SkillsState>,
    quem: IdentidadeAdmin,
    UrlPath(nome): UrlPath<String>,
    Json(p): Json<PedidoPromover>,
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
            json!({"error": "a caixa de aprovações não está ligada"}),
        );
    };
    let dados = pasta_do_assimilador(&st, &nome);
    let nome2 = nome.clone();
    let pronto =
        tokio::task::spawn_blocking(move || preparar(&dados, &raizes(), &nome2, p.fontes)).await;
    let pacote = match pronto {
        Ok(Ok(p)) => p,
        Ok(Err(e)) => return problema(StatusCode::UNPROCESSABLE_ENTITY, json!({"error": e})),
        Err(e) => {
            return problema(
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({"error": e.to_string()}),
            )
        }
    };
    let sha = pacote.sha256();
    let arquivos: Vec<Value> = pacote
        .arquivos
        .iter()
        .map(|(c, b)| json!({"caminho": c, "bytes": b.len()}))
        .collect();
    let resumo = format!(
        "Promover o plugin {nome} ao núcleo: abrir um PR rascunho no repositório do zylos com {} \
         arquivos. As entradas e respostas gravadas ficam visíveis para quem vê o repositório. \
         Entrar no programa ainda depende do seu sim no PR.",
        arquivos.len()
    );
    let args = json!({
        "skill": pacote.skill,
        "slug": pacote.slug,
        "pacote_sha256": sha,
        "plugin_sha256": pacote.plugin_sha256,
        "arquivos": arquivos,
        "dependencias": pacote.dependencias,
        "exemplos": exemplos_da_gravacao(&pacote),
    });
    let pedido = zylos_approval::CreateApprovalRequest {
        bot_id: "assimilador".into(),
        tool_name: FERRAMENTA.into(),
        action_category: "deploy".into(),
        summary: resumo,
        arguments_json: args.to_string(),
        tenant: Some(quem.0.tenant.clone()),
        dono: Some(quem.0.dono.clone()),
        ..Default::default()
    };
    match store.do_tenant(&quem.0.tenant).create(pedido).await {
        Ok(id) => problema(
            StatusCode::CREATED,
            json!({"aprovacao_id": id, "arquivos": arquivos, "pacote_sha256": sha}),
        ),
        Err(e) => problema(
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error": e.to_string()}),
        ),
    }
}

/// Publica o ramo da promoção e devolve os caminhos que ele muda. Se uma tentativa anterior já
/// publicou o ramo e o PR não abriu, reaproveita. Síncrona; chamada dentro de `spawn_blocking`.
pub fn publicar(git: &GitLocal, pacote: &Pacote, ramo: &str) -> Result<Vec<String>, String> {
    conferir_vazamentos(&pacote.arquivos)?;
    let _vez = ABRINDO.lock().unwrap_or_else(|e| e.into_inner());
    let registro = "crates/zylos-ferramentas/src/plugins_promovidos.rs";
    let trilha = format!("docs/trackrecord.d/{}.md", ramo.replace('/', "-"));
    let mut caminhos: Vec<String> = pacote.arquivos.iter().map(|(c, _)| c.clone()).collect();
    caminhos.extend([registro.to_string(), trilha.clone()]);
    // `ramo_existe` já busca o remoto.
    if git.ramo_existe(ramo).map_err(|e| e.to_string())? {
        return Ok(caminhos);
    }
    let base = git.sha_remoto(&git.principal).map_err(|e| e.to_string())?;
    let pasta = format!("crates/zylos-sandbox/plugins/{}", pacote.slug);
    if git
        .existe_no_commit(&base, &pasta)
        .map_err(|e| e.to_string())?
    {
        return Err(format!("já existe um plugin {} no núcleo", pacote.slug));
    }
    let texto = git
        .ler_no_commit(&base, registro)
        .ok_or_else(|| format!("{registro} não está no ramo principal"))?;
    let texto = zylos_ferramentas::plugins_promovidos::acrescentar(&texto, &pacote.slug)?;
    let mut arquivos = pacote.arquivos.clone();
    arquivos.push((registro.to_string(), texto.into_bytes()));
    arquivos.push((
        trilha,
        format!(
            "### {} — 33.12: plugin {} promovido ao núcleo\n\n- 🟡 Porte `{}` aprovado pelo portão; \
             falta a revisão de outro modelo e o sim no PR.\n",
            chrono::Utc::now().format("%Y-%m-%d"),
            pacote.slug,
            pacote.plugin_sha256
        )
        .into_bytes(),
    ));
    git.publicar_ramo(
        ramo,
        &arquivos,
        &format!("feat(plugins): promove {} ao núcleo", pacote.slug),
    )
    .map_err(|e| e.to_string())?;
    Ok(caminhos)
}

async fn post_abrir(
    State(st): State<SkillsState>,
    quem: IdentidadeAdmin,
    UrlPath(nome): UrlPath<String>,
    Json(p): Json<PedidoAbrir>,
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
    if pedido.tool_name != FERRAMENTA || args["skill"] != json!(nome) {
        return problema(
            StatusCode::CONFLICT,
            json!({"error": "esta aprovação não é da promoção desta skill"}),
        );
    }
    if pedido.status != "approved" {
        return problema(
            StatusCode::CONFLICT,
            json!({"error": format!("a aprovação está {}", pedido.status), "status": pedido.status}),
        );
    }
    let sha = args["pacote_sha256"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let dados = pasta_do_assimilador(&st, &nome);
    let pacote = match carregar_pacote(&dados, &sha) {
        Ok(p) => p,
        Err(e) => return problema(StatusCode::CONFLICT, json!({"error": e})),
    };
    let ramo = format!("zylos/promover-{}-{}", pacote.slug, &sha[..8]);
    // Segundo clique: devolve o PR que já foi aberto.
    let guardado = pasta_promocoes(&dados).join(format!("{sha}.pr"));
    if let Some(n) = std::fs::read_to_string(&guardado)
        .ok()
        .and_then(|t| t.trim().parse::<u64>().ok())
    {
        return problema(StatusCode::OK, json!({"pr": n, "ramo": ramo}));
    }
    let (forja, git) = match forja_e_git() {
        Some(Ok(par)) => par,
        Some(Err(e)) => return problema(StatusCode::SERVICE_UNAVAILABLE, json!({"error": e})),
        None => {
            return problema(
                StatusCode::SERVICE_UNAVAILABLE,
                json!({"error": "a fila de PRs não está configurada (<dados>/prs/config.json)"}),
            )
        }
    };
    let (pacote2, ramo2) = (pacote.clone(), ramo.clone());
    let caminhos = match tokio::task::spawn_blocking(move || publicar(&git, &pacote2, &ramo2)).await
    {
        Ok(Ok(c)) => c,
        Ok(Err(e)) => return problema(StatusCode::CONFLICT, json!({"error": e})),
        Err(e) => {
            return problema(
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({"error": e.to_string()}),
            )
        }
    };
    let titulo = format!("feat(plugins): promove {} ao núcleo", pacote.slug);
    let pr = match forja
        .abrir_pr(&ramo, &titulo, &corpo_do_pr(&pacote, &caminhos), true)
        .await
    {
        Ok(n) => n,
        Err(e) => {
            return problema(
                StatusCode::BAD_GATEWAY,
                json!({"error": format!("o ramo {ramo} subiu, mas o PR não abriu: {e:?}")}),
            )
        }
    };
    if let Err(e) = std::fs::write(&guardado, pr.to_string()) {
        tracing::error!(erro = %e, "promoção: não guardei o número do PR");
    }
    if let Err(e) = auditar(
        &dados,
        &json!({
            "quando": chrono::Utc::now().to_rfc3339(),
            "acao": "promover_ao_nucleo",
            "aprovacao": p.aprovacao_id,
            "pacote_sha256": sha,
            "plugin_sha256": pacote.plugin_sha256,
            "pr": pr,
        }),
    ) {
        tracing::error!(erro = %e, "promoção: auditoria não gravou");
    }
    crate::canais_api::avisar(&format!("Abri o PR rascunho #{pr}: {titulo}")).await;
    problema(StatusCode::CREATED, json!({"pr": pr, "ramo": ramo}))
}

fn corpo_do_pr(pacote: &Pacote, caminhos: &[String]) -> String {
    let dependencias = if pacote.dependencias.is_empty() {
        "nenhuma".to_string()
    } else {
        pacote.dependencias.join(", ")
    };
    zylos_prs::olhar::gerar(caminhos)
        + &zylos_prs::auditavel::gerar(
            &format!("trazer o plugin {} para dentro do zylos", pacote.slug),
            &pacote.sha256(),
            zylos_prs::auditavel::Risco::Alto,
        )
        + &format!(
            "O portão aprovou o plugin instalado (`{}`) contra a gravação que vai neste PR.\n\n\
             **Dependências:** {dependencias}\n\n\
             ## O que conferir\n\n\
             - O teste `promovidos` do `zylos-assimilator` compila este código e passa no portão.\n\
             - As gravações em `tests/fixtures/promovidos/{}` não têm dado de pessoa.\n\
             - O código faz só o que a skill promete.\n",
            pacote.plugin_sha256, pacote.slug
        )
}

pub fn rotas() -> Router<SkillsState> {
    Router::new()
        .route("/skills/:nome/assimilate/promover", post(post_promover))
        .route("/skills/:nome/assimilate/promover/abrir", post(post_abrir))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::process::Command;

    fn git(cwd: &Path, args: &[&str]) -> String {
        let saida = Command::new("git")
            .args(["-c", "user.name=Teste", "-c", "user.email=teste@exemplo"])
            .args(args)
            .current_dir(cwd)
            .output()
            .expect("git");
        assert!(
            saida.status.success(),
            "git {:?}: {}",
            args,
            String::from_utf8_lossy(&saida.stderr)
        );
        String::from_utf8_lossy(&saida.stdout).trim().to_string()
    }

    #[test]
    fn slug_limpo() {
        assert_eq!(slug("Minha_Skill!").unwrap(), "minha-skill");
        assert_eq!(slug("a--b").unwrap(), "a-b");
        assert!(slug("123").is_err());
        assert!(slug("").is_err());
    }

    #[test]
    fn caminho_pessoal_dentro_do_wasm_aparece() {
        let mut wasm = b"\0asm\x01\xff\xfe".to_vec();
        wasm.extend(b"/home/fulana/.cargo/registry/src/lib.rs\0\xff");
        let achados = varrer_bytes("plugin.wasm", &wasm);
        assert_eq!(achados.len(), 1, "{achados:?}");

        // Os plugins que já estão no repositório não dão alarme falso.
        let pasta =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/zylos-sandbox/tests/plugins");
        for arquivo in std::fs::read_dir(pasta).unwrap() {
            let arquivo = arquivo.unwrap().path();
            if arquivo.extension().is_some_and(|e| e == "wasm") {
                let achados = varrer_bytes("", &std::fs::read(&arquivo).unwrap());
                assert!(achados.is_empty(), "{}: {achados:?}", arquivo.display());
            }
        }
    }

    /// Defeito 305: o caminho do Python ia no campo `original` da gravação.
    #[test]
    fn caminho_do_windows_na_gravacao_barra_o_pacote() {
        let pacote = |v: Value| vec![("g/recording.json".to_string(), v.to_string().into_bytes())];
        for caminho in [
            r"C:\Python312\python.exe",
            r"C:\python.exe",
            "D:/ferramentas/python.exe",
            r"C:\Users\fulana\python.exe",
            r"\\?\C:\Python312\python.exe",
        ] {
            let original = format!("processo: {caminho} adaptador.py");
            let erro = conferir_vazamentos(&pacote(json!({"original": original}))).unwrap_err();
            assert!(erro.contains("g/recording.json"), "{erro}");
            assert!(!erro.contains("python.exe"), "{erro}");
            let chave = json!({"casos": [{caminho: 1}]});
            let erro = conferir_vazamentos(&pacote(chave)).unwrap_err();
            assert!(!erro.contains("python.exe"), "{erro}");
        }
        for limpo in [
            "processo: python3 adaptador.py",
            "Opção a:\nsim. não",
            "https://exemplo.invalid/a/b.html",
            r"f:\mathbb{R}\to\mathbb{R}",
            "às 10:/12",
        ] {
            assert_eq!(conferir_vazamentos(&pacote(json!({"x": [limpo]}))), Ok(()));
        }
    }

    /// Defeito 336: o mesmo código e a mesma gravação dão o mesmo pacote.
    #[test]
    fn mesmo_porte_da_o_mesmo_pacote() {
        let nucleo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/zylos-sandbox");
        let tmp = tempfile::tempdir().unwrap();
        let instalado = tmp.path().join("skills/plugins/divisao");
        std::fs::create_dir_all(&instalado).unwrap();
        let wasm = std::fs::read(nucleo.join("tests/plugins/divisao.wasm")).unwrap();
        std::fs::write(instalado.join("plugin.wasm"), &wasm).unwrap();
        let sha = hex::encode(Sha256::digest(&wasm));
        let manifesto = json!({"skill": "divisao", "plugin_sha256": sha, "exemplos": []});
        std::fs::write(instalado.join("plugin.json"), manifesto.to_string()).unwrap();

        let dados = tmp.path().join("dados");
        let raizes = [tmp.path().join("skills")];
        let mut rec = zylos_assimilator::selftest::gravacao_de_referencia();
        let mut preparar_em = |hora: &str, ordem: [&str; 3]| {
            rec.gravado_em = hora.into();
            rec.salvar(&dados).unwrap();
            let fontes = ordem.map(|c| Fonte {
                caminho: c.into(),
                conteudo: std::fs::read_to_string(nucleo.join("plugins/divisao").join(c)).unwrap(),
            });
            preparar(&dados, &raizes, "divisao", fontes.into()).unwrap()
        };
        let um = preparar_em(
            "2026-12-30T10:00:00Z",
            ["Cargo.toml", "Cargo.lock", "src/lib.rs"],
        );
        let outro = preparar_em(
            "2026-12-31T11:00:00Z",
            ["src/lib.rs", "Cargo.toml", "Cargo.lock"],
        );
        assert_eq!(um.sha256(), outro.sha256());

        // Sem a hora, a gravação publicada continua inteira para o teste `promovidos` do CI.
        let (_, publicada) = um
            .arquivos
            .iter()
            .find(|(c, _)| c.ends_with(ARQ_GRAVACAO))
            .unwrap();
        std::fs::write(dados.join(ARQ_GRAVACAO), publicada).unwrap();
        assert!(Recording::carregar(&dados).unwrap().integra());
    }

    /// As gravações que já estão no repositório não dão alarme falso.
    #[test]
    fn gravacoes_do_repositorio_passam() {
        fn visitar(pasta: &Path, vistos: &mut usize) {
            for e in std::fs::read_dir(pasta).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    visitar(&p, vistos);
                } else if p.extension().is_some_and(|e| e == "json") {
                    let mut achados = Vec::new();
                    let v = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
                    caminhos_no_json("", &v, &mut achados);
                    assert!(achados.is_empty(), "{}: {achados:?}", p.display());
                    *vistos += 1;
                }
            }
        }
        let mut vistos = 0;
        visitar(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../crates/zylos-assimilator/tests/fixtures"),
            &mut vistos,
        );
        assert!(vistos > 10, "{vistos}");
    }

    #[test]
    fn cargo_toml_recusa_build_e_git_e_path() {
        let base = r#"
[package]
name = "zylos-plugin-minha-skill"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[workspace]

[dependencies]
serde = "1"
"#;
        assert!(ler_cargo_toml(base, "minha-skill").is_ok());
        let com_build = base.replace(
            "[dependencies]",
            "[build-dependencies]\nfoo = \"1\"\n\n[dependencies]",
        );
        assert!(ler_cargo_toml(&com_build, "minha-skill").is_err());
        let com_git = base.replace("serde = \"1\"", "serde = { git = \"https://exemplo\" }");
        assert!(ler_cargo_toml(&com_git, "minha-skill").is_err());
        let com_path = base.replace("serde = \"1\"", "serde = { path = \"../serde\" }");
        assert!(ler_cargo_toml(&com_path, "minha-skill").is_err());
    }

    #[test]
    fn caminho_recusa_parent_e_build_rs() {
        assert!(validar_caminho("../x").is_err());
        assert!(validar_caminho("build.rs").is_err());
        assert!(validar_caminho("src/lib.rs").is_ok());
    }

    #[test]
    fn sha_muda_com_um_byte() {
        let a = Pacote {
            skill: "s".into(),
            slug: "s".into(),
            plugin_sha256: "x".into(),
            dependencias: vec![],
            arquivos: vec![("a".into(), vec![1])],
        };
        let mut b = a.clone();
        b.arquivos[0].1 = vec![2];
        assert_ne!(a.sha256(), b.sha256());
    }

    #[test]
    fn publicar_num_repositorio_real() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let origin = tmp.path().join("origin.git");
        std::process::Command::new("git")
            .args(["init", "--bare", "-b", "master", &origin.to_string_lossy()])
            .status()
            .expect("init bare");
        let trabalho = tmp.path().join("trabalho");
        std::process::Command::new("git")
            .args([
                "clone",
                &origin.to_string_lossy(),
                &trabalho.to_string_lossy(),
            ])
            .status()
            .expect("clone");
        std::fs::create_dir_all(trabalho.join("crates/zylos-ferramentas/src")).expect("pasta");
        std::fs::write(
            trabalho.join("crates/zylos-ferramentas/src/plugins_promovidos.rs"),
            "pub const X: &[u8] = &[\n    // zylos:promovidos\n];\n",
        )
        .expect("registro");
        git(&trabalho, &["add", "."]);
        git(&trabalho, &["commit", "-m", "inicial"]);
        git(&trabalho, &["push", "origin", "master"]);
        let git_local = GitLocal::novo(trabalho.clone(), vec![]);
        let pacote = Pacote {
            skill: "minha-skill".into(),
            slug: "minha-skill".into(),
            plugin_sha256: "abc".into(),
            dependencias: vec![],
            arquivos: vec![
                (
                    "crates/zylos-sandbox/plugins/minha-skill/src/lib.rs".into(),
                    b"fn main() {}".to_vec(),
                ),
                // Defeito 314: `host@0.1.0`, dentro do componente, passava por e-mail.
                (
                    "crates/zylos-sandbox/tests/plugins/minha-skill.wasm".into(),
                    std::fs::read(concat!(
                        env!("CARGO_MANIFEST_DIR"),
                        "/../../crates/zylos-sandbox/tests/plugins/divisao.wasm"
                    ))
                    .expect("divisao.wasm"),
                ),
            ],
        };
        // Sem `zylos.repoPublico` no git, o repositório conta como público.
        assert!(matches!(
            zylos_prs::vazamento::visibilidade(&trabalho),
            zylos_prs::vazamento::Visibilidade::Publico
        ));
        let ramo = "zylos/promover-minha-skill-12345678";
        let caminhos = publicar(&git_local, &pacote, ramo).expect("primeira publicação");
        assert!(caminhos.iter().any(|c| c.contains("plugins/minha-skill")));
        let segunda = publicar(&git_local, &pacote, ramo).expect("segunda publicação não falha");
        assert_eq!(caminhos, segunda);

        // Caminho pessoal dentro do binário continua barrado, também na camada do git.
        let mut wasm = b"\0asm\x01\xff\xfe".to_vec();
        wasm.extend(b"/home/fulana/.cargo/registry/src/lib.rs\0host@0.1.0\0\xff");
        let erro = git_local
            .publicar_ramo("zylos/outro", &[("p/x.wasm".to_string(), wasm)], "x")
            .unwrap_err()
            .to_string();
        assert!(erro.contains("CaminhoPessoal"), "{erro}");
    }
}
