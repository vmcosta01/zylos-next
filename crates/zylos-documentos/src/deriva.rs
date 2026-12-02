//! 33.16: auditor de deriva entre documento e código.
//!
//! Um documento deriva quando cita algo que o código não tem mais: um arquivo, uma linha além
//! do fim do arquivo, um pacote do workspace, um binário (`--bin`), um comando do `cargo xtask`,
//! uma rota do gateway ou uma referência de runbook. Tudo é conferido sem rede e sem compilar:
//! lendo os `Cargo.toml`, o `xtask/src/main.rs` e as chamadas `.route(` do gateway.
//!
//! Só entram os documentos que descrevem o sistema como ele é hoje (operacionais, contratos,
//! regras do agente, guias e README de pacote). Plano, trackrecord, auditorias, handoffs e
//! histórico citam arquivos que existiam na época, e isso não é deriva.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::familia::Tipo;
use crate::indice::{Documento, Indice};

/// O que o documento cita e não existe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoDeriva {
    /// Caminho de arquivo ou pasta do repositório.
    Caminho,
    /// `arquivo.rs:N` com N além do fim do arquivo.
    Linha,
    /// `cargo ... -p X` com X fora do workspace.
    Pacote,
    /// `cargo run -p X --bin Y` com Y que X não tem.
    Binario,
    /// `cargo xtask Z` com Z que o xtask não conhece.
    Xtask,
    /// `/api/v1/...` que o gateway não serve.
    Rota,
    /// `playbook_ref`, `related_playbooks` ou `runbook_refs` de um runbook YAML.
    Referencia,
    /// Runbook YAML sem o `.md` com o mesmo nome.
    SemPar,
}

impl TipoDeriva {
    pub fn nome(self) -> &'static str {
        match self {
            TipoDeriva::Caminho => "caminho",
            TipoDeriva::Linha => "linha",
            TipoDeriva::Pacote => "pacote",
            TipoDeriva::Binario => "binário",
            TipoDeriva::Xtask => "xtask",
            TipoDeriva::Rota => "rota",
            TipoDeriva::Referencia => "referência",
            TipoDeriva::SemPar => "sem par",
        }
    }
}

/// Erro quebra quem segue o documento; aviso pode ser falso positivo (rota montada por
/// `nest`, YAML sem `.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gravidade {
    Erro,
    Aviso,
}

/// Uma deriva achada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Achado {
    pub documento: String,
    /// Linha (1 em diante) onde a citação aparece.
    pub linha: usize,
    pub tipo: TipoDeriva,
    pub gravidade: Gravidade,
    /// O texto citado.
    pub referencia: String,
    pub detalhe: String,
}

impl Achado {
    /// Identidade estável (sem linha), usada na linha de base da catraca.
    pub fn digital(&self) -> String {
        format!(
            "{}|{}|{}",
            self.documento,
            self.tipo.nome(),
            self.referencia
        )
    }
}

/// O relatório inteiro.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Relatorio {
    pub documentos_auditados: usize,
    pub achados: Vec<Achado>,
}

impl Relatorio {
    pub fn erros(&self) -> usize {
        self.achados
            .iter()
            .filter(|a| a.gravidade == Gravidade::Erro)
            .count()
    }

    pub fn avisos(&self) -> usize {
        self.achados.len() - self.erros()
    }

    /// Contagem por tipo.
    pub fn por_tipo(&self) -> BTreeMap<TipoDeriva, usize> {
        let mut m = BTreeMap::new();
        for a in &self.achados {
            *m.entry(a.tipo).or_insert(0) += 1;
        }
        m
    }

    /// Erros que não estão na linha de base (a catraca: deriva nova falha o CI).
    pub fn novos_erros<'a>(&'a self, base: &BTreeSet<String>) -> Vec<&'a Achado> {
        self.achados
            .iter()
            .filter(|a| a.gravidade == Gravidade::Erro && !base.contains(&a.digital()))
            .collect()
    }

    /// Linha de base: as digitais dos erros de hoje, uma por linha, em ordem.
    pub fn linha_de_base(&self) -> String {
        let set: BTreeSet<String> = self
            .achados
            .iter()
            .filter(|a| a.gravidade == Gravidade::Erro)
            .map(Achado::digital)
            .collect();
        let mut s = String::from(
            "# Deriva conhecida entre documento e código (cargo xtask deriva --base).\n\
             # Cada linha é documento|tipo|referência. A catraca falha quando aparece erro\n\
             # que não está aqui; corrigir um documento tira a linha na próxima --base.\n",
        );
        for d in set {
            s.push_str(&d);
            s.push('\n');
        }
        s
    }

    /// O relatório em markdown, agrupado por documento.
    pub fn markdown(&self) -> String {
        let mut s = String::from("# Deriva entre documento e código\n\n");
        s.push_str(&format!(
            "Gerado por `cargo xtask deriva`. {} documentos auditados, {} erros e {} avisos.\n\n",
            self.documentos_auditados,
            self.erros(),
            self.avisos()
        ));
        s.push_str("| Tipo | Quantos |\n|---|---|\n");
        for (t, n) in self.por_tipo() {
            s.push_str(&format!("| {} | {n} |\n", t.nome()));
        }
        let mut por_doc: BTreeMap<&str, Vec<&Achado>> = BTreeMap::new();
        for a in &self.achados {
            por_doc.entry(&a.documento).or_default().push(a);
        }
        for (doc, l) in por_doc {
            s.push_str(&format!("\n## `{doc}`\n\n"));
            for a in l {
                let g = if a.gravidade == Gravidade::Erro {
                    "erro"
                } else {
                    "aviso"
                };
                s.push_str(&format!(
                    "- linha {}: {} ({}) `{}`: {}\n",
                    a.linha,
                    a.tipo.nome(),
                    g,
                    a.referencia,
                    a.detalhe
                ));
            }
        }
        s
    }
}

/// Lê a linha de base gravada por [`Relatorio::linha_de_base`].
pub fn ler_linha_de_base(texto: &str) -> BTreeSet<String> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// Documentos que descrevem o sistema como ele é hoje.
pub fn deve_auditar(t: Tipo) -> bool {
    use Tipo::*;
    matches!(
        t,
        Runbook
            | RunbookYaml
            | Playbook
            | Sop
            | Pop
            | Pot
            | Soar
            | Prd
            | Arquitetura
            | DesignSystem
            | Jornada
            | Seguranca
            | Spec
            | Estrutura
            | RegrasDoAgente
            | Guia
            | Pacote
    )
}

/// O que o código tem: pacotes e binários, comandos do xtask e rotas do gateway.
#[derive(Debug, Clone, Default)]
pub struct Codigo {
    /// Pacote -> binários.
    pub pacotes: BTreeMap<String, BTreeSet<String>>,
    pub xtask: BTreeSet<String>,
    /// Rotas normalizadas (sem `/api/v1`, parâmetros viram `:`).
    pub rotas: BTreeSet<String>,
    /// Pastas dos pacotes do workspace.
    pub pastas: Vec<String>,
}

fn re(s: &'static OnceLock<Regex>, padrao: &str) -> &'static Regex {
    s.get_or_init(|| Regex::new(padrao).expect("regex válida"))
}

fn binarios(pasta: &Path, nome: &str, manifesto: &toml::Value) -> BTreeSet<String> {
    let mut b = BTreeSet::new();
    if pasta.join("src/main.rs").exists() {
        b.insert(nome.to_string());
    }
    if let Ok(it) = std::fs::read_dir(pasta.join("src/bin")) {
        for e in it.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "rs") {
                if let Some(s) = p.file_stem() {
                    b.insert(s.to_string_lossy().to_string());
                }
            } else if p.join("main.rs").exists() {
                b.insert(e.file_name().to_string_lossy().to_string());
            }
        }
    }
    if let Some(bins) = manifesto.get("bin").and_then(|v| v.as_array()) {
        for x in bins {
            if let Some(n) = x.get("name").and_then(|n| n.as_str()) {
                b.insert(n.to_string());
            }
        }
    }
    b
}

/// Rota normalizada: sem `/api/v1` ou `/api`, sem `/` no fim, parâmetros (`:x`, `{x}`, `<x>`)
/// viram `:`.
pub fn normalizar_rota(r: &str) -> String {
    let r = r.split(['?', '#']).next().unwrap_or(r);
    let r = r
        .strip_prefix("/api/v1")
        .or_else(|| r.strip_prefix("/api"))
        .unwrap_or(r);
    let partes: Vec<String> = r
        .split('/')
        .filter(|p| !p.is_empty())
        .map(|p| {
            if p.starts_with(':') || p.starts_with('{') || p.starts_with('<') || p.starts_with('*')
            {
                ":".to_string()
            } else {
                p.to_string()
            }
        })
        .collect();
    format!("/{}", partes.join("/"))
}

fn arquivos_rs(pasta: &Path, saida: &mut Vec<std::path::PathBuf>) {
    let Ok(it) = std::fs::read_dir(pasta) else {
        return;
    };
    for e in it.flatten() {
        let p = e.path();
        if p.is_dir() {
            arquivos_rs(&p, saida);
        } else if p.extension().is_some_and(|x| x == "rs") {
            saida.push(p);
        }
    }
}

impl Codigo {
    /// Lê o workspace da raiz.
    pub fn ler(raiz: &Path) -> Codigo {
        let mut c = Codigo::default();
        let raiz_toml: toml::Value = std::fs::read_to_string(raiz.join("Cargo.toml"))
            .ok()
            .and_then(|t| t.parse().ok())
            .unwrap_or(toml::Value::Table(Default::default()));
        let membros: Vec<String> = raiz_toml
            .get("workspace")
            .and_then(|w| w.get("members"))
            .and_then(|m| m.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        for m in membros {
            let pasta = raiz.join(&m);
            c.pastas.push(m.clone());
            let Some(manifesto) = std::fs::read_to_string(pasta.join("Cargo.toml"))
                .ok()
                .and_then(|t| t.parse::<toml::Value>().ok())
            else {
                continue;
            };
            let Some(nome) = manifesto
                .get("package")
                .and_then(|p| p.get("name"))
                .and_then(|n| n.as_str())
                .map(str::to_string)
            else {
                continue;
            };
            let b = binarios(&pasta, &nome, &manifesto);
            c.pacotes.insert(nome, b);
        }
        // Comandos do xtask: os padrões `"a" | "b" =>` do `match` do main.
        static XT: OnceLock<Regex> = OnceLock::new();
        let rx = re(
            &XT,
            r#"((?:"[a-z][a-z0-9-]*"\s*\|\s*)*"[a-z][a-z0-9-]*")\s*=>"#,
        );
        static ASPAS: OnceLock<Regex> = OnceLock::new();
        let ra = re(&ASPAS, r#""([a-z][a-z0-9-]*)""#);
        if let Ok(main) = std::fs::read_to_string(raiz.join("xtask/src/main.rs")) {
            for cap in rx.captures_iter(&main) {
                for a in ra.captures_iter(&cap[1]) {
                    c.xtask.insert(a[1].to_string());
                }
            }
        }
        // Rotas do gateway: o primeiro argumento de `.route(` e de `.nest(`.
        static RT: OnceLock<Regex> = OnceLock::new();
        let rr = re(
            &RT,
            r#"\.(?:route|nest|nest_service|route_service)\(\s*"([^"]+)""#,
        );
        let mut fontes = Vec::new();
        arquivos_rs(&raiz.join("apps/zylos-gateway/src"), &mut fontes);
        for f in fontes {
            if let Ok(t) = std::fs::read_to_string(&f) {
                for cap in rr.captures_iter(&t) {
                    c.rotas.insert(normalizar_rota(&cap[1]));
                }
            }
        }
        c
    }

    /// A rota existe, igual ou como prefixo de uma rota servida (área citada: `/api/v1/soar`),
    /// ou cabe numa rota montada por `nest` (rota servida é prefixo da citada).
    pub fn tem_rota(&self, citada: &str) -> bool {
        let n = normalizar_rota(citada);
        if n == "/" {
            return true;
        }
        let casa = |a: &str, b: &str| {
            let a: Vec<&str> = a.split('/').filter(|x| !x.is_empty()).collect();
            let b: Vec<&str> = b.split('/').filter(|x| !x.is_empty()).collect();
            a.len() <= b.len()
                && a.iter()
                    .zip(&b)
                    .all(|(x, y)| x == y || *x == ":" || *y == ":")
        };
        self.rotas
            .iter()
            .any(|r| casa(&n, r) || casa(r, &n) && r != "/")
    }
}

fn eh_fronteira(c: Option<char>) -> bool {
    match c {
        None => true,
        Some(c) => {
            !(c.is_alphanumeric() || c == '/' || c == '.' || c == '_' || c == '-' || c == '~')
        }
    }
}

/// Linha de um deslocamento no texto (1 em diante).
fn linha_de(texto: &str, pos: usize) -> usize {
    texto[..pos].bytes().filter(|b| *b == b'\n').count() + 1
}

fn achado(
    doc: &Documento,
    linha: usize,
    tipo: TipoDeriva,
    gravidade: Gravidade,
    referencia: &str,
    detalhe: impl Into<String>,
) -> Achado {
    Achado {
        documento: doc.caminho.clone(),
        linha,
        tipo,
        gravidade,
        referencia: referencia.to_string(),
        detalhe: detalhe.into(),
    }
}

/// Saída de build e modelos de texto (`crates/zylos-your-crate`, `evals/audits/fN-audit.md`).
fn eh_modelo_ou_gerado(c: &str) -> bool {
    c.split('/').any(|p| {
        crate::catalogo::IGNORADAS.contains(&p)
            || p.contains("your")
            || p.contains("seu-")
            || p.contains("XXX")
            || p.contains("NNN")
            || p.starts_with("fN")
            || p.contains("-fN")
    })
}

/// `tests/x.rs` citado num guia costuma ser o `tests/` de algum pacote.
fn em_algum_pacote(raiz: &Path, codigo: &Codigo, citado: &str) -> Option<std::path::PathBuf> {
    if !(citado.starts_with("tests/") || citado.starts_with("examples/")) {
        return None;
    }
    codigo
        .pastas
        .iter()
        .map(|p| raiz.join(p).join(citado))
        .find(|p| p.exists())
}

/// Resolve um caminho citado: a partir da raiz ou da pasta do documento.
fn resolve(raiz: &Path, doc: &str, citado: &str) -> Option<std::path::PathBuf> {
    let direto = raiz.join(citado);
    if direto.exists() {
        return Some(direto);
    }
    let pasta = Path::new(doc).parent().unwrap_or(Path::new(""));
    let rel = raiz.join(pasta).join(citado);
    rel.exists().then_some(rel)
}

/// Audita um texto (markdown ou YAML) de um documento.
pub fn auditar_texto(raiz: &Path, codigo: &Codigo, doc: &Documento, texto: &str) -> Vec<Achado> {
    let mut v = Vec::new();
    let mut vistos: BTreeSet<(TipoDeriva, String)> = BTreeSet::new();
    let mut por = |a: Achado, v: &mut Vec<Achado>| {
        if vistos.insert((a.tipo, a.referencia.clone())) {
            v.push(a);
        }
    };

    // 1. Caminhos do repositório, com linha opcional.
    static CAM: OnceLock<Regex> = OnceLock::new();
    let rc = re(
        &CAM,
        r"((?:crates|apps|xtask|examples|tests|playbooks|runbooks|docs|scripts|skills|specs|evals|\.github)/[A-Za-z0-9_\-./]*[A-Za-z0-9_\-])(?::(\d+)(?:-(\d+))?)?",
    );
    for cap in rc.captures_iter(texto) {
        let m = cap.get(0).expect("match");
        let antes = texto[..m.start()].chars().next_back();
        let depois = texto[m.end()..].chars().next();
        if !eh_fronteira(antes) {
            continue;
        }
        // Padrões e modelos (`crates/*/src`, `docs/handoffs/HANDOFF_<fase>.md`) não são caminhos;
        // nem palavra com acento cortada no meio (`crates/diretório`).
        if matches!(depois, Some('*' | '<' | '{' | '[' | '$' | '…'))
            || matches!(depois, Some(c) if c.is_alphanumeric())
            || m.as_str().contains("..")
        {
            continue;
        }
        let citado = &cap[1];
        if eh_modelo_ou_gerado(citado) {
            continue;
        }
        let linha = linha_de(texto, m.start());
        match resolve(raiz, &doc.caminho, citado).or_else(|| em_algum_pacote(raiz, codigo, citado))
        {
            None => por(
                achado(
                    doc,
                    linha,
                    TipoDeriva::Caminho,
                    Gravidade::Erro,
                    citado,
                    "o arquivo ou pasta não existe",
                ),
                &mut v,
            ),
            Some(p) => {
                if let Some(n) = cap.get(3).or(cap.get(2)) {
                    let n: usize = n.as_str().parse().unwrap_or(0);
                    let total = std::fs::read_to_string(&p)
                        .map(|t| t.lines().count())
                        .unwrap_or(usize::MAX);
                    if n > total {
                        por(
                            achado(
                                doc,
                                linha,
                                TipoDeriva::Linha,
                                Gravidade::Erro,
                                &m.as_str().to_string(),
                                format!("o arquivo tem {total} linhas"),
                            ),
                            &mut v,
                        );
                    }
                }
            }
        }
    }

    // 2. Comandos do cargo: pacote, binário e xtask.
    static CARGO: OnceLock<Regex> = OnceLock::new();
    let rcargo = re(
        &CARGO,
        r"cargo\s+(?:\+\S+\s+)?(run|build|test|check|clippy|bench|doc|tauri|xtask)\b([^\n`|;&]*)",
    );
    static PKG: OnceLock<Regex> = OnceLock::new();
    let rpkg = re(&PKG, r"(?:^|\s)(?:-p|--package)[\s=]+([A-Za-z0-9_\-]+)");
    static BIN: OnceLock<Regex> = OnceLock::new();
    let rbin = re(&BIN, r"(?:^|\s)--bin[\s=]+([A-Za-z0-9_\-]+)");
    for cap in rcargo.captures_iter(texto) {
        let m = cap.get(0).expect("match");
        let linha = linha_de(texto, m.start());
        let sub = &cap[1];
        // Só até o `--` que separa os argumentos do programa.
        let args = cap[2].split(" -- ").next().unwrap_or("");
        if sub == "xtask" {
            let cmd = args.split_whitespace().next().unwrap_or("");
            if !cmd.is_empty()
                && !cmd.starts_with('-')
                && cmd.chars().all(|c| c.is_ascii_lowercase() || c == '-')
                && !codigo.xtask.is_empty()
                && !codigo.xtask.contains(cmd)
            {
                por(
                    achado(
                        doc,
                        linha,
                        TipoDeriva::Xtask,
                        Gravidade::Erro,
                        &format!("cargo xtask {cmd}"),
                        "o xtask não tem este comando",
                    ),
                    &mut v,
                );
            }
            continue;
        }
        let pacote = rpkg.captures(args).map(|c| c[1].to_string());
        if let Some(p) = &pacote {
            match codigo.pacotes.get(p) {
                None => por(
                    achado(
                        doc,
                        linha,
                        TipoDeriva::Pacote,
                        Gravidade::Erro,
                        p,
                        "o pacote não está no workspace",
                    ),
                    &mut v,
                ),
                Some(bins) => {
                    if let Some(b) = rbin.captures(args) {
                        if !bins.contains(&b[1]) {
                            por(
                                achado(
                                    doc,
                                    linha,
                                    TipoDeriva::Binario,
                                    Gravidade::Erro,
                                    &format!("{p} --bin {}", &b[1]),
                                    if bins.is_empty() {
                                        "o pacote não tem binário".to_string()
                                    } else {
                                        format!(
                                            "binários do pacote: {}",
                                            bins.iter().cloned().collect::<Vec<_>>().join(", ")
                                        )
                                    },
                                ),
                                &mut v,
                            );
                        }
                    }
                }
            }
        }
    }

    // 3. Rotas do gateway.
    static ROTA: OnceLock<Regex> = OnceLock::new();
    let rrota = re(
        &ROTA,
        r"/api(?:/v1)?/[A-Za-z0-9_\-/:{}<>.]*[A-Za-z0-9_\-}>]",
    );
    if !codigo.rotas.is_empty() {
        for m in rrota.find_iter(texto) {
            let antes = texto[..m.start()].chars().next_back();
            if matches!(antes, Some(c) if c.is_alphanumeric() || c == '.' || c == '_') {
                continue; // parte de uma URL de outro serviço
            }
            if !codigo.tem_rota(m.as_str()) {
                por(
                    achado(
                        doc,
                        linha_de(texto, m.start()),
                        TipoDeriva::Rota,
                        Gravidade::Aviso,
                        m.as_str(),
                        "o gateway não serve esta rota",
                    ),
                    &mut v,
                );
            }
        }
    }
    v
}

/// Referências e par de um runbook YAML.
fn auditar_yaml(raiz: &Path, doc: &Documento, texto: &str) -> Vec<Achado> {
    let mut v = Vec::new();
    if doc.pares.is_empty() {
        v.push(achado(
            doc,
            1,
            TipoDeriva::SemPar,
            Gravidade::Aviso,
            &doc.titulo,
            "não há runbook .md com o mesmo nome em runbooks/ ou docs/runbooks/",
        ));
    }
    let Ok(y) = serde_yaml::from_str::<serde_yaml::Value>(texto) else {
        return v;
    };
    let meta = &y["metadata"];
    let mut refs: Vec<String> = Vec::new();
    if let Some(r) = meta["playbook_ref"].as_str() {
        refs.push(r.to_string());
    }
    for k in ["related_playbooks", "runbook_refs"] {
        if let Some(l) = meta[k].as_sequence() {
            refs.extend(l.iter().filter_map(|x| x.as_str().map(str::to_string)));
        }
    }
    for r in refs {
        let alvo = r.split('#').next().unwrap_or(&r);
        if alvo.is_empty() || alvo.starts_with("http") {
            continue;
        }
        let pasta = Path::new(&doc.caminho).parent().unwrap_or(Path::new(""));
        if !raiz.join(pasta).join(alvo).exists() && !raiz.join(alvo).exists() {
            let linha = texto.find(&r).map(|p| linha_de(texto, p)).unwrap_or(1);
            v.push(achado(
                doc,
                linha,
                TipoDeriva::Referencia,
                Gravidade::Erro,
                &r,
                "o documento citado não existe",
            ));
        }
    }
    v
}

/// Audita um documento do índice.
pub fn auditar_documento(raiz: &Path, codigo: &Codigo, doc: &Documento) -> Vec<Achado> {
    let Ok(texto) = std::fs::read_to_string(raiz.join(&doc.caminho)) else {
        return Vec::new();
    };
    auditar_conteudo(raiz, codigo, doc, &texto)
}

/// Audita um conteúdo como se fosse o do documento (usado pelo portão da correção para
/// recusar uma correção que cria deriva).
pub fn auditar_conteudo(raiz: &Path, codigo: &Codigo, doc: &Documento, texto: &str) -> Vec<Achado> {
    let mut v = auditar_texto(raiz, codigo, doc, texto);
    if doc.tipo == Tipo::RunbookYaml {
        v.extend(auditar_yaml(raiz, doc, texto));
    }
    v.sort_by(|a, b| a.linha.cmp(&b.linha).then(a.tipo.cmp(&b.tipo)));
    v
}

/// Audita todos os documentos que descrevem o sistema como ele é hoje.
pub fn auditar(raiz: &Path, indice: &Indice) -> Relatorio {
    let codigo = Codigo::ler(raiz);
    let mut r = Relatorio::default();
    for d in indice.documentos.iter().filter(|d| deve_auditar(d.tipo)) {
        r.documentos_auditados += 1;
        r.achados.extend(auditar_documento(raiz, &codigo, d));
    }
    r.achados.sort_by(|a, b| {
        a.documento
            .cmp(&b.documento)
            .then(a.linha.cmp(&b.linha))
            .then(a.tipo.cmp(&b.tipo))
    });
    r
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::familia;

    fn escrever(raiz: &Path, rel: &str, conteudo: &str) {
        let p = raiz.join(rel);
        std::fs::create_dir_all(p.parent().expect("pai")).expect("pasta");
        std::fs::write(p, conteudo).expect("gravar");
    }

    fn repo() -> tempfile::TempDir {
        let d = tempfile::tempdir().expect("tmp");
        let r = d.path();
        escrever(
            r,
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/zylos-a\", \"apps/zylos-gateway\", \"xtask\"]\n",
        );
        escrever(
            r,
            "crates/zylos-a/Cargo.toml",
            "[package]\nname = \"zylos-a\"\n",
        );
        escrever(
            r,
            "crates/zylos-a/src/lib.rs",
            "pub fn a() {}\n// 2\n// 3\n",
        );
        escrever(r, "crates/zylos-a/src/bin/ferramenta.rs", "fn main() {}\n");
        escrever(
            r,
            "apps/zylos-gateway/Cargo.toml",
            "[package]\nname = \"zylos-gateway\"\n",
        );
        escrever(
            r,
            "apps/zylos-gateway/src/main.rs",
            "fn r() { Router::new().route(\"/soar/events/:id\", get(x)).route(\n  \"/documentos\", get(y)); }\n",
        );
        escrever(r, "xtask/Cargo.toml", "[package]\nname = \"xtask\"\n");
        escrever(
            r,
            "xtask/src/main.rs",
            "match c { \"links\" => a(), \"indice\" | \"deriva\" => b(), _ => {} }\n",
        );
        d
    }

    fn doc(rel: &str) -> Documento {
        let (tipo, familia) = familia::classificar(rel);
        Documento {
            caminho: rel.into(),
            titulo: rel.into(),
            tipo,
            familia,
            autonomia: familia::autonomia(tipo),
            secao: 0,
            pares: Vec::new(),
            etiquetas: Vec::new(),
        }
    }

    #[test]
    fn acha_cada_tipo_de_deriva() {
        let d = repo();
        let r = d.path();
        let c = Codigo::ler(r);
        assert!(c.pacotes["zylos-a"].contains("ferramenta"));
        assert!(c.pacotes["zylos-gateway"].contains("zylos-gateway"));
        assert!(c.xtask.contains("deriva"));
        let md = "# R\n\
            Veja `crates/zylos-a/src/lib.rs:2` e `crates/zylos-a/src/lib.rs:40`.\n\
            O antigo `crates/zylos-b/src/x.rs` saiu.\n\
            Padrão `crates/*/src` e modelo `docs/handoffs/HANDOFF_<fase>.md` não contam.\n\
            ```\ncargo run -p zylos-a --bin ferramenta\ncargo run -p zylos-a --bin sumiu -- --bin outro\n\
            cargo test -p zylos-c\ncargo xtask deriva --base\ncargo xtask voar\n```\n\
            Rotas: GET /api/v1/soar/events/abc, /api/v1/documentos, /api/v1/nada/aqui, https://x.com/api/v1/fora\n";
        let a = auditar_texto(r, &c, &doc("runbooks/rb-x.md"), md);
        let tipos: Vec<(TipoDeriva, &str)> =
            a.iter().map(|x| (x.tipo, x.referencia.as_str())).collect();
        assert_eq!(
            tipos,
            vec![
                (TipoDeriva::Linha, "crates/zylos-a/src/lib.rs:40"),
                (TipoDeriva::Caminho, "crates/zylos-b/src/x.rs"),
                (TipoDeriva::Binario, "zylos-a --bin sumiu"),
                (TipoDeriva::Pacote, "zylos-c"),
                (TipoDeriva::Xtask, "cargo xtask voar"),
                (TipoDeriva::Rota, "/api/v1/nada/aqui"),
            ],
            "{a:#?}"
        );
        assert_eq!(a[1].linha, 3);
    }

    #[test]
    fn yaml_sem_par_e_referencia_quebrada() {
        let d = repo();
        let r = d.path();
        escrever(r, "playbooks/deploy.md", "# Deploy\n");
        let y = "metadata:\n  name: x\n  playbook_ref: \"../../../playbooks/deploy.md\"\n  related_playbooks:\n    - \"../../../playbooks/sumiu.md\"\n";
        escrever(r, "docs/soar/runbooks/x.runbook.yaml", y);
        let c = Codigo::ler(r);
        let a = auditar_conteudo(r, &c, &doc("docs/soar/runbooks/x.runbook.yaml"), y);
        let tipos: Vec<TipoDeriva> = a.iter().map(|x| x.tipo).collect();
        assert_eq!(
            tipos,
            vec![TipoDeriva::SemPar, TipoDeriva::Referencia],
            "{a:#?}"
        );
        assert_eq!(a[1].referencia, "../../../playbooks/sumiu.md");
    }

    #[test]
    fn catraca_so_reclama_do_que_e_novo() {
        let a = |r: &str| Achado {
            documento: "runbooks/a.md".into(),
            linha: 1,
            tipo: TipoDeriva::Caminho,
            gravidade: Gravidade::Erro,
            referencia: r.into(),
            detalhe: String::new(),
        };
        let antes = Relatorio {
            documentos_auditados: 1,
            achados: vec![a("crates/x")],
        };
        let base = ler_linha_de_base(&antes.linha_de_base());
        let depois = Relatorio {
            documentos_auditados: 1,
            achados: vec![a("crates/x"), a("crates/y")],
        };
        let novos = depois.novos_erros(&base);
        assert_eq!(novos.len(), 1);
        assert_eq!(novos[0].referencia, "crates/y");
    }

    #[test]
    fn rota_normalizada() {
        assert_eq!(
            normalizar_rota("/api/v1/soar/events/{id}"),
            "/soar/events/:"
        );
        assert_eq!(normalizar_rota("/api/health?x=1"), "/health");
    }
}
