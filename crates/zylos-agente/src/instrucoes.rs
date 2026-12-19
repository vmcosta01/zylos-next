//! F37.2: instruções de projeto em arquivo, como o `CLAUDE.md` do Claude Code.
//!
//! O agente que trabalha numa pasta fixa (um repositório já aprovado) lê as regras que o próprio
//! repositório escreveu para agentes:
//!
//! - no começo: `<casa>/ZYLOS.md` (do usuário), depois na raiz `AGENTS.md`, `CLAUDE.md`,
//!   `ZYLOS.md`, `.zylos/ZYLOS.md` e `ZYLOS.local.md` (o último vence), e as regras de
//!   `.zylos/regras/` (ou `.claude/rules/`) sem `caminhos:`;
//! - ao tocar um caminho: os mesmos nomes nas subpastas até ele, do geral ao específico, e as
//!   regras cujo `caminhos:` casa com ele;
//! - `@caminho` importa outro arquivo (até [`MAX_IMPORTACAO`] níveis);
//! - um cabeçalho `modo:` (antes, depois, envolver, trocar com `secao:`) diz como o arquivo
//!   entra em cima dos anteriores (F60.8, [`crate::camadas`]).
//!
//! Nada sai da raiz (nem por link simbólico); a casa só serve para o arquivo do usuário e para
//! importações `@~/...`. Cada arquivo entra uma vez por execução (`carregadas`).

use std::path::{Component, Path, PathBuf};

use serde_json::Value;

use crate::camadas::{compor, ler_modo, Camada, Composto, Modo};

/// Os nomes lidos em cada pasta, nesta ordem: o último vence num conflito.
pub const NOMES: [&str; 5] = [
    "AGENTS.md",
    "CLAUDE.md",
    "ZYLOS.md",
    ".zylos/ZYLOS.md",
    "ZYLOS.local.md",
];
/// Pastas com regras por caminho (`*.md`, com cabeçalho `caminhos:` ou `paths:`).
pub const PASTAS_DE_REGRAS: [&str; 2] = [".zylos/regras", ".claude/rules"];
pub const MAX_ARQUIVO: usize = 40_000;
pub const MAX_TOTAL: usize = 120_000;
pub const MAX_IMPORTACAO: usize = 4;
/// Por toque (uma chamada de ferramenta): o que passa disso fica para o próximo toque.
pub const MAX_POR_TOQUE: usize = 40_000;
/// Pastas cujos arquivos de instrução nunca são lidos: são de terceiros ou gerados.
pub const PASTAS_DE_FORA: [&str; 12] = [
    "node_modules",
    "vendor",
    "target",
    ".git",
    "dist",
    "build",
    "third_party",
    ".venv",
    "venv",
    "__pycache__",
    ".cargo",
    "site-packages",
];
/// Padrão de `caminhos:` maior que isto, com mais chaves ou mais padrões é ignorado.
const MAX_PADRAO: usize = 256;
const MAX_CHAVES_POR_PADRAO: usize = 4;
const MAX_PADROES_POR_REGRA: usize = 32;
/// Padrões por regra depois de expandir `{a,b}`.
const MAX_PADROES_EXPANDIDOS: usize = 128;
/// Teto de arquivos de regra lidos (repositório estranho com milhares de `.md`).
const MAX_REGRAS: usize = 200;

/// O pedido de `zylos instrucoes iniciar`: o bot lê o repositório e escreve o primeiro arquivo.
pub const PEDIDO_INICIAR: &str = "Escreva o arquivo ZYLOS.md na raiz desta pasta, com as \
instruções que um agente precisa para trabalhar neste repositório. Antes, leia o que existe: \
README, arquivos de build e de dependências (Cargo.toml, package.json, pyproject.toml, go.mod e \
afins), a configuração de CI, os AGENTS.md/CLAUDE.md que já existirem e o mapa do código \
(codigo.mapa). O ZYLOS.md deve ter, curto e em tópicos: o que o projeto é; como compilar, \
testar e rodar o lint (os comandos exatos); a organização das pastas; as convenções de código \
e de commit que você viu de fato; e cuidados (o que não mexer, segredos, arquivos gerados). \
Não invente: só o que você confirmou nos arquivos. Se já houver AGENTS.md ou CLAUDE.md, não \
repita o conteúdo deles: importe com @AGENTS.md ou @CLAUDE.md e escreva só o que falta. Se o \
ZYLOS.md já existir, proponha melhorias em vez de apagar.";

/// De onde vêm as instruções de uma execução.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Origens {
    /// A pasta fixa (repositório aprovado).
    pub raiz: Option<PathBuf>,
    /// A pasta de dados do zylos: `<casa>/ZYLOS.md` vale para todo repositório.
    pub casa: Option<PathBuf>,
}

/// Por que um arquivo entrou.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Motivo {
    Usuario,
    Raiz,
    Subpasta,
    Regra { caminhos: Vec<String> },
    Importado { por: String },
    Aviso,
}

/// Um arquivo de instrução lido (ou um aviso do que ficou de fora).
#[derive(Debug, Clone, serde::Serialize)]
pub struct Fonte {
    /// Relativo à raiz com `/`, ou `~/...` para a casa.
    pub caminho: String,
    pub motivo: Motivo,
    pub texto: String,
}

/// O que entra no começo da execução. Sem `raiz`, só o arquivo do usuário. Os arquivos com
/// cabeçalho `modo:` entram em camadas (F60.8, veja [`crate::camadas`]).
pub fn do_inicio(
    raiz: Option<&Path>,
    casa: Option<&Path>,
    carregadas: &mut Vec<String>,
) -> Vec<Fonte> {
    compor_fontes(lidas_no_inicio(raiz, casa, carregadas)).0
}

/// A pilha do começo da execução: o que ficou de cada camada e o relatório (qual venceu,
/// qual ficou escondida). Para `zylos instrucoes pilha`.
pub fn pilha_do_inicio(raiz: Option<&Path>, casa: Option<&Path>) -> (Vec<Fonte>, Composto) {
    compor_fontes(lidas_no_inicio(raiz, casa, &mut Vec::new()))
}

/// Aplica os modos de camada às fontes, na ordem em que foram lidas. Cada pedaço do
/// resultado mantém o caminho e o motivo do arquivo de onde veio.
pub fn compor_fontes(fontes: Vec<Fonte>) -> (Vec<Fonte>, Composto) {
    let mut origem = Vec::with_capacity(fontes.len());
    let mut lista = Vec::with_capacity(fontes.len());
    for f in fontes {
        let (modo, texto) = if f.motivo == Motivo::Aviso {
            (Modo::Depois, f.texto)
        } else {
            ler_modo(&f.texto)
        };
        lista.push(Camada {
            origem: f.caminho.clone(),
            modo,
            texto,
            // O arquivo do usuário e o que ele importa da casa.
            protegida: f.motivo == Motivo::Usuario || f.caminho.starts_with("~/"),
        });
        origem.push((f.caminho, f.motivo));
    }
    let composto = compor(lista);
    let fontes = composto
        .pedacos
        .iter()
        .filter(|p| !p.texto.trim().is_empty())
        .map(|p| Fonte {
            caminho: origem[p.camada].0.clone(),
            motivo: origem[p.camada].1.clone(),
            texto: p.texto.clone(),
        })
        .collect();
    (fontes, composto)
}

fn lidas_no_inicio(
    raiz: Option<&Path>,
    casa: Option<&Path>,
    carregadas: &mut Vec<String>,
) -> Vec<Fonte> {
    let mut l = Leitor::novo(raiz, casa, carregadas);
    if let Some(c) = l.casa.clone() {
        l.arquivo(&c.join("ZYLOS.md"), Motivo::Usuario, 0, &c);
    }
    if let Some(r) = l.raiz.clone() {
        l.pasta(&r, Motivo::Raiz);
        for regra in regras(&r) {
            if regra.caminhos.is_empty() {
                l.regra(&regra);
            }
        }
    }
    l.fim()
}

/// O que passa a valer porque o agente tocou estes caminhos (relativos à raiz ou absolutos
/// dentro dela). Caminho fora da raiz é ignorado.
pub fn ao_tocar(
    raiz: &Path,
    casa: Option<&Path>,
    tocados: &[String],
    carregadas: &mut Vec<String>,
) -> Vec<Fonte> {
    let mut l = Leitor::novo(Some(raiz), casa, carregadas);
    l.limite = MAX_POR_TOQUE;
    let Some(r) = l.raiz.clone() else {
        return Vec::new();
    };
    let relativos: Vec<PathBuf> = tocados.iter().filter_map(|t| relativo(&r, t)).collect();
    if relativos.is_empty() {
        return Vec::new();
    }
    for rel in &relativos {
        // As pastas do caminho, da mais geral para a mais específica (a raiz já entrou).
        let alvo = r.join(rel);
        let ate = if alvo.is_dir() {
            rel.clone()
        } else {
            rel.parent().map(Path::to_path_buf).unwrap_or_default()
        };
        let mut atual = r.clone();
        for c in ate.components() {
            if let Component::Normal(n) = c {
                // Pasta de terceiros (dependências, build, git): o que tem dentro não é regra
                // do projeto e pode ter sido baixado agora mesmo. Para aqui.
                if PASTAS_DE_FORA.contains(&n.to_string_lossy().as_ref()) {
                    break;
                }
                atual.push(n);
                l.pasta(&atual, Motivo::Subpasta);
            }
        }
    }
    let todas = regras(&r);
    if todas.iter().any(|g| !g.caminhos.is_empty()) {
        let textos: Vec<String> = relativos.iter().map(|p| com_barras(p)).collect();
        for regra in todas.iter().filter(|g| !g.caminhos.is_empty()) {
            if textos.iter().any(|t| regra.casa(t)) {
                l.regra(regra);
            }
        }
    }
    // As camadas valem dentro do mesmo toque: o que já foi entregue ao modelo não se desfaz.
    compor_fontes(l.fim()).0
}

/// Os caminhos nos argumentos de uma ferramenta: os textos (ou listas de textos) das chaves
/// `caminho`, `caminhos`, `arquivo`, `arquivos` e `pasta`, em qualquer nível.
/// No máximo quantos caminhos uma chamada de ferramenta entrega para as instruções por toque.
const MAX_CAMINHOS_TOCADOS: usize = 256;

pub fn caminhos_nos_argumentos(args: &Value) -> Vec<String> {
    const CHAVES: [&str; 5] = ["caminho", "caminhos", "arquivo", "arquivos", "pasta"];
    let mut out = Vec::new();
    fn textos(v: &Value, out: &mut Vec<String>) {
        if out.len() >= MAX_CAMINHOS_TOCADOS {
            return;
        }
        match v {
            Value::String(s) if !s.trim().is_empty() => out.push(s.trim().to_string()),
            Value::Array(a) => a.iter().for_each(|x| textos(x, out)),
            _ => {}
        }
    }
    fn andar(v: &Value, out: &mut Vec<String>, prof: usize) {
        if prof > 8 || out.len() >= MAX_CAMINHOS_TOCADOS {
            return;
        }
        match v {
            Value::Object(m) => {
                // Nas ferramentas `git.*`, `arquivos` é relativo à pasta do
                // repositório em `caminho`, não à raiz do espaço.
                let base = m
                    .get("caminho")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|b| !b.is_empty());
                for (k, x) in m {
                    if let (Some(b), "arquivos") = (base, k.as_str()) {
                        let mut rel = Vec::new();
                        textos(x, &mut rel);
                        let cabe = MAX_CAMINHOS_TOCADOS.saturating_sub(out.len());
                        out.extend(rel.into_iter().take(cabe).map(|r| juntar(b, &r)));
                    } else if CHAVES.contains(&k.as_str()) {
                        textos(x, out);
                    }
                    andar(x, out, prof + 1);
                }
            }
            Value::Array(a) => a.iter().for_each(|x| andar(x, out, prof + 1)),
            _ => {}
        }
    }
    andar(args, &mut out, 0);
    out.dedup();
    out
}

/// `arquivo` relativo a `base`; absoluto fica como está.
fn juntar(base: &str, arquivo: &str) -> String {
    let b = arquivo.as_bytes();
    let unidade = b.len() >= 2
        && b[0].is_ascii_alphabetic()
        && b[1] == b':'
        && matches!(b.get(2), None | Some(b'/' | b'\\'));
    let absoluto = arquivo.starts_with('/') || arquivo.starts_with('\\') || unidade;
    let base = base.trim_end_matches(['/', '\\']);
    if absoluto || base.is_empty() || base == "." {
        arquivo.to_string()
    } else {
        format!("{base}/{}", arquivo.strip_prefix("./").unwrap_or(arquivo))
    }
}

/// O texto para o modelo. Vazio sem fontes.
pub fn bloco(fontes: &[Fonte], cabecalho: bool) -> String {
    if fontes.is_empty() {
        return String::new();
    }
    let mut s = String::new();
    if cabecalho {
        s.push_str(
            "\n\n# Instruções do projeto\n\nSiga estas instruções do repositório. Arquivos mais \
             específicos (subpasta, regra de caminho) valem mais que os gerais.",
        );
    }
    for f in fontes {
        s.push_str(&format!(
            "\n\n<instrucoes origem=\"{}\">\n{}\n</instrucoes>",
            limpar_origem(&f.caminho),
            neutralizar_cerca(&f.texto)
        ));
    }
    s
}

/// Ninguém abre nem fecha a cerca `<instrucoes>` de dentro do texto (qualquer caixa, com
/// espaços): o `<` vira `&lt;`.
fn neutralizar_cerca(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut resto = t;
    while let Some(i) = resto.find('<') {
        out.push_str(&resto[..i]);
        let depois = resto[i + 1..].trim_start();
        let depois = depois.strip_prefix('/').unwrap_or(depois).trim_start();
        // Qualquer nome que comece por `instru` (sem diferenciar maiúsculas) é tratado como a
        // cerca: cobre `<instruções>`, `<INSTRUÇÕES>`, `</ Instrucao>`. `instru` é ASCII, então
        // os 6 primeiros bytes nunca cortam um caractere quando batem.
        let eh_cerca = depois
            .get(..6)
            .is_some_and(|x| x.eq_ignore_ascii_case("instru"));
        out.push_str(if eh_cerca { "&lt;" } else { "<" });
        resto = &resto[i + 1..];
    }
    out.push_str(resto);
    out
}

/// O caminho no atributo `origem`: sem aspas, `<`, `>` nem caracteres de controle.
fn limpar_origem(c: &str) -> String {
    c.chars()
        .filter(|ch| !ch.is_control() && !matches!(ch, '"' | '<' | '>'))
        .collect()
}

struct Leitor<'a> {
    raiz: Option<PathBuf>,
    casa: Option<PathBuf>,
    carregadas: &'a mut Vec<String>,
    fontes: Vec<Fonte>,
    total: usize,
    limite: usize,
    estourou: bool,
}

impl<'a> Leitor<'a> {
    fn novo(raiz: Option<&Path>, casa: Option<&Path>, carregadas: &'a mut Vec<String>) -> Self {
        Leitor {
            raiz: raiz.and_then(|r| r.canonicalize().ok()),
            casa: casa.and_then(|c| c.canonicalize().ok()),
            carregadas,
            fontes: Vec::new(),
            total: 0,
            limite: MAX_TOTAL,
            estourou: false,
        }
    }

    fn fim(mut self) -> Vec<Fonte> {
        if self.estourou {
            self.fontes.push(Fonte {
                caminho: "(limite)".into(),
                motivo: Motivo::Aviso,
                texto: format!(
                    "Algumas instruções ficaram de fora: passaram de {} bytes de uma vez.",
                    self.limite
                ),
            });
        }
        self.fontes
    }

    fn pasta(&mut self, pasta: &Path, motivo: Motivo) {
        let Some(r) = self.raiz.clone() else { return };
        for n in NOMES {
            self.arquivo(&pasta.join(n), motivo.clone(), 0, &r);
        }
    }

    fn regra(&mut self, r: &Regra) {
        if self.ja_tem(&r.chave) {
            return;
        }
        let motivo = Motivo::Regra {
            caminhos: r.caminhos.clone(),
        };
        let Some(raiz) = self.raiz.clone() else {
            return;
        };
        self.guardar(
            &r.arquivo,
            r.chave.clone(),
            r.corpo.clone(),
            motivo,
            0,
            &raiz,
        );
    }

    fn ja_tem(&self, chave: &str) -> bool {
        self.carregadas.iter().any(|c| c == chave)
    }

    /// Lê um arquivo que, depois de resolvidos os links, tem de ficar dentro de `arvore` (a
    /// raiz para os do repositório, a casa para os do usuário): um link no repositório que
    /// aponta para a casa (onde ficam cofre e chaves) é recusado.
    fn arquivo(&mut self, caminho: &Path, motivo: Motivo, prof: usize, arvore: &Path) {
        let Ok(canonico) = caminho.canonicalize() else {
            return;
        };
        if !canonico.is_file() || !canonico.starts_with(arvore) {
            return;
        }
        let chave = canonico.to_string_lossy().into_owned();
        if self.ja_tem(&chave) {
            return;
        }
        let Some(texto) = ler(&canonico) else {
            return;
        };
        self.guardar(&canonico, chave, texto, motivo, prof, arvore);
    }

    fn guardar(
        &mut self,
        arquivo: &Path,
        chave: String,
        texto: String,
        m: Motivo,
        prof: usize,
        arvore: &Path,
    ) {
        if texto.trim().is_empty() {
            return;
        }
        // Não coube: não marca, para entrar num próximo toque.
        if self.total + texto.len() > self.limite {
            self.estourou = true;
            return;
        }
        // Marca antes de importar: um ciclo a → b → a para aqui.
        self.carregadas.push(chave);
        self.total += texto.len();
        let nome = self.exibir(arquivo);
        let imports = if prof < MAX_IMPORTACAO {
            importacoes(&texto)
        } else {
            Vec::new()
        };
        self.fontes.push(Fonte {
            caminho: nome.clone(),
            motivo: m,
            texto,
        });
        let dir = arquivo.parent().map(Path::to_path_buf).unwrap_or_default();
        // Só um arquivo da casa importa com `@~/`; do repositório, nunca (senão um AGENTS.md
        // qualquer puxaria o cofre). Importado fica na mesma árvore de quem importou.
        let da_casa = self.casa.as_deref() == Some(arvore);
        for i in imports {
            let alvo = match i.strip_prefix("~/") {
                Some(resto) if da_casa => arvore.join(resto),
                Some(_) => continue,
                None => dir.join(&i),
            };
            self.arquivo(
                &alvo,
                Motivo::Importado { por: nome.clone() },
                prof + 1,
                arvore,
            );
        }
    }

    fn exibir(&self, p: &Path) -> String {
        if let Some(r) = &self.raiz {
            if let Ok(rel) = p.strip_prefix(r) {
                return com_barras(rel);
            }
        }
        if let Some(c) = &self.casa {
            if let Ok(rel) = p.strip_prefix(c) {
                return format!("~/{}", com_barras(rel));
            }
        }
        p.display().to_string()
    }
}

/// Lê UTF-8 e corta em [`MAX_ARQUIVO`] numa fronteira de caractere.
fn ler(p: &Path) -> Option<String> {
    use std::io::Read;
    let tamanho = std::fs::metadata(p).ok()?.len();
    let mut bytes = Vec::new();
    // Lê no máximo um pouco além do corte: arquivo gigante não vai inteiro para a memória.
    std::fs::File::open(p)
        .ok()?
        .take(MAX_ARQUIVO as u64 + 4)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() <= MAX_ARQUIVO {
        return String::from_utf8(bytes).ok();
    }
    // Corta numa fronteira de caractere (até 3 bytes de continuação para trás).
    let mut fim = MAX_ARQUIVO;
    while fim > 0 && (bytes[fim] & 0xC0) == 0x80 {
        fim -= 1;
    }
    bytes.truncate(fim);
    let mut t = String::from_utf8(bytes).ok()?;
    t.push_str(&format!(
        "\n[cortado: o arquivo tem {tamanho} bytes; só os primeiros {fim} entraram]"
    ));
    Some(t)
}

fn com_barras(p: &Path) -> String {
    p.components()
        .filter_map(|c| match c {
            Component::Normal(n) => Some(n.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// O caminho tocado relativo à raiz (canônica), sem sair dela. `None` se sai.
fn relativo(raiz: &Path, tocado: &str) -> Option<PathBuf> {
    let p = Path::new(tocado);
    let rel = if p.is_absolute() {
        // Pode não existir ainda (arquivo novo): canonicaliza o que existir do começo e põe
        // o resto de volta.
        let mut base = p.to_path_buf();
        let mut resto = Vec::new();
        let canon = loop {
            if let Ok(c) = base.canonicalize() {
                break c;
            }
            resto.push(base.file_name()?.to_os_string());
            if !base.pop() {
                return None;
            }
        };
        let mut c = canon;
        for n in resto.into_iter().rev() {
            c.push(n);
        }
        c.strip_prefix(raiz).ok()?.to_path_buf()
    } else {
        p.to_path_buf()
    };
    let mut limpo = PathBuf::new();
    for c in rel.components() {
        match c {
            Component::Normal(n) => limpo.push(n),
            Component::CurDir => {}
            Component::ParentDir => {
                if !limpo.pop() {
                    return None;
                }
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    // Link simbólico no meio que leva para fora: a pasta existente mais funda tem de ficar
    // dentro da raiz.
    let mut existente = raiz.join(&limpo);
    while !existente.exists() {
        if !existente.pop() {
            return None;
        }
    }
    existente
        .canonicalize()
        .ok()?
        .starts_with(raiz)
        .then_some(limpo)
}

/// Os `@caminho` de um texto, fora de blocos de código e de trechos entre crases.
fn importacoes(texto: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cerca = false;
    for linha in texto.lines() {
        if linha.trim_start().starts_with("```") {
            cerca = !cerca;
            continue;
        }
        if cerca {
            continue;
        }
        // Tira os trechos entre crases simples.
        let mut sem_crase = String::new();
        let mut dentro = false;
        for ch in linha.chars() {
            if ch == '`' {
                dentro = !dentro;
                sem_crase.push(' ');
            } else if !dentro {
                sem_crase.push(ch);
            }
        }
        for token in sem_crase.split_whitespace() {
            let Some(resto) = token.strip_prefix('@') else {
                continue;
            };
            let resto = resto.trim_end_matches([',', ';', ')', ']']);
            let resto = resto.strip_suffix('.').unwrap_or(resto);
            if resto.is_empty() || resto.contains('@') || resto.contains("://") {
                continue;
            }
            // Só o que parece arquivo: tem extensão ou barra (evita "@fulano").
            if !(resto.contains('.') || resto.contains('/')) {
                continue;
            }
            if !out.iter().any(|x| x == resto) {
                out.push(resto.to_string());
            }
        }
    }
    out
}

struct Regra {
    arquivo: PathBuf,
    chave: String,
    caminhos: Vec<String>,
    padroes: Vec<glob::Pattern>,
    corpo: String,
}

impl Regra {
    fn casa(&self, rel: &str) -> bool {
        let op = glob::MatchOptions {
            // Windows e macOS não diferenciam maiúsculas: `SRC/a.rs` é o mesmo que `src/a.rs`.
            case_sensitive: !cfg!(any(windows, target_os = "macos")),
            require_literal_separator: true,
            require_literal_leading_dot: false,
        };
        self.padroes.iter().any(|p| p.matches_with(rel, op))
    }
}

/// As regras de `.zylos/regras/` e `.claude/rules/` (recursivo, só dentro da raiz).
fn regras(raiz: &Path) -> Vec<Regra> {
    let mut arquivos = Vec::new();
    for p in PASTAS_DE_REGRAS {
        coletar_md(&raiz.join(p), &mut arquivos, 0);
    }
    arquivos.sort();
    arquivos.truncate(MAX_REGRAS);
    arquivos
        .into_iter()
        .filter_map(|a| {
            let c = a.canonicalize().ok()?;
            if !c.starts_with(raiz) {
                return None;
            }
            let texto = ler(&c)?;
            let (caminhos, corpo) = cabecalho(&texto);
            let padroes = caminhos
                .iter()
                .take(MAX_PADROES_POR_REGRA)
                .filter(|p| {
                    p.len() <= MAX_PADRAO && p.matches('{').count() <= MAX_CHAVES_POR_PADRAO
                })
                .flat_map(|p| expandir_chaves(p))
                // Teto de padrões por regra depois de expandir as chaves (32 × 64 seria demais).
                .take(MAX_PADROES_EXPANDIDOS)
                .filter_map(|p| {
                    // Padrão escrito com `\` (estilo Windows) casa com o caminho, que usa `/`.
                    let p = p.replace('\\', "/");
                    glob::Pattern::new(p.trim_start_matches("./")).ok()
                })
                .collect();
            Some(Regra {
                chave: c.to_string_lossy().into_owned(),
                arquivo: c,
                caminhos,
                padroes,
                corpo,
            })
        })
        .collect()
}

fn coletar_md(dir: &Path, out: &mut Vec<PathBuf>, prof: usize) {
    if prof > 6 || out.len() >= MAX_REGRAS {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        if out.len() >= MAX_REGRAS {
            return;
        }
        let p = e.path();
        let Ok(t) = e.file_type() else { continue };
        if t.is_dir() {
            coletar_md(&p, out, prof + 1);
        } else if p.extension().is_some_and(|x| x == "md") {
            out.push(p);
        }
    }
}

/// Separa o cabeçalho `---` do corpo e lê `caminhos:`/`paths:` (lista YAML simples ou em
/// colchetes). Sem cabeçalho, o texto todo é o corpo.
fn cabecalho(texto: &str) -> (Vec<String>, String) {
    let t = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let mut linhas = t.lines();
    if linhas.next().map(str::trim) != Some("---") {
        return (Vec::new(), t.to_string());
    }
    let mut cab = Vec::new();
    let mut fechou = false;
    for l in linhas.by_ref() {
        if l.trim() == "---" {
            fechou = true;
            break;
        }
        cab.push(l);
    }
    if !fechou {
        return (Vec::new(), t.to_string());
    }
    let corpo = linhas.collect::<Vec<_>>().join("\n");
    let mut caminhos = Vec::new();
    let mut na_lista = false;
    for l in cab {
        let s = l.trim();
        if let Some(v) = s
            .strip_prefix("caminhos:")
            .or_else(|| s.strip_prefix("paths:"))
        {
            let v = v.trim();
            na_lista = v.is_empty();
            if let Some(dentro) = v.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
                caminhos.extend(
                    dividir_fora_de_chaves(dentro)
                        .into_iter()
                        .map(|x| sem_aspas(&x))
                        .filter(|x| !x.is_empty()),
                );
            } else if !v.is_empty() {
                caminhos.push(sem_aspas(v));
            }
        } else if na_lista {
            match s.strip_prefix('-') {
                Some(item) => {
                    let item = sem_aspas(item.trim());
                    if !item.is_empty() {
                        caminhos.push(item);
                    }
                }
                None if s.is_empty() => {}
                None => na_lista = false,
            }
        }
    }
    (caminhos, corpo)
}

fn sem_aspas(s: &str) -> String {
    s.trim()
        .trim_matches(|c| c == '"' || c == '\'')
        .trim()
        .to_string()
}

/// Divide por vírgula, menos as que estão dentro de `{...}`.
fn dividir_fora_de_chaves(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut atual = String::new();
    let mut nivel = 0usize;
    for ch in s.chars() {
        match ch {
            '{' => {
                nivel += 1;
                atual.push(ch);
            }
            '}' => {
                nivel = nivel.saturating_sub(1);
                atual.push(ch);
            }
            ',' if nivel == 0 => out.push(std::mem::take(&mut atual)),
            _ => atual.push(ch),
        }
    }
    out.push(atual);
    out
}

/// `a/{b,c}/*.rs` → `a/b/*.rs`, `a/c/*.rs` (aninhado também). Limite de 64 resultados.
fn expandir_chaves(p: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut orcamento = 256usize;
    expandir(p, &mut out, &mut orcamento);
    out
}

/// Expande com um orçamento de passos: padrão feito para explodir para cedo.
fn expandir(p: &str, out: &mut Vec<String>, orcamento: &mut usize) {
    if *orcamento == 0 || out.len() >= 64 {
        return;
    }
    *orcamento -= 1;
    let Some(ini) = p.find('{') else {
        out.push(p.to_string());
        return;
    };
    let mut nivel = 0usize;
    let mut fim = None;
    for (i, ch) in p[ini..].char_indices() {
        match ch {
            '{' => nivel += 1,
            '}' => {
                nivel -= 1;
                if nivel == 0 {
                    fim = Some(ini + i);
                    break;
                }
            }
            _ => {}
        }
    }
    let Some(fim) = fim else {
        out.push(p.to_string());
        return;
    };
    let (antes, meio, depois) = (&p[..ini], &p[ini + 1..fim], &p[fim + 1..]);
    for opcao in dividir_fora_de_chaves(meio) {
        expandir(&format!("{antes}{opcao}{depois}"), out, orcamento);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cerca_com_acento_e_maiusculas() {
        assert_eq!(neutralizar_cerca("<instruções>"), "&lt;instruções>");
        assert_eq!(neutralizar_cerca("<INSTRUÇÕES>"), "&lt;INSTRUÇÕES>");
        assert_eq!(neutralizar_cerca("</ Instrucao>"), "&lt;/ Instrucao>");
        assert_eq!(
            neutralizar_cerca("<b>x</b> <inst> <div>"),
            "<b>x</b> <inst> <div>"
        );
        assert_eq!(neutralizar_cerca("<é> <instr"), "<é> <instr");
    }

    #[test]
    fn limite_de_caminhos_tocados() {
        let muitos: Vec<String> = (0..MAX_CAMINHOS_TOCADOS + 50)
            .map(|i| format!("c{i}"))
            .collect();
        let r = caminhos_nos_argumentos(&json!({ "arquivos": muitos }));
        assert_eq!(r.len(), MAX_CAMINHOS_TOCADOS);
        assert_eq!(r[0], "c0");
        let r = caminhos_nos_argumentos(&json!({ "caminho": "r", "arquivos": muitos }));
        assert!(r.len() <= MAX_CAMINHOS_TOCADOS);
    }

    #[test]
    fn teto_de_padroes_expandidos() {
        let d = tempfile::tempdir().unwrap();
        let raiz = d.path().canonicalize().unwrap();
        std::fs::create_dir_all(raiz.join(".zylos/regras")).unwrap();
        // 3 padrões de 64 combinações cada (192) passam do teto.
        let p = "  - {a,b,c,d}/{e,f,g,h}/{i,j,k,l}/*.rs\n";
        std::fs::write(
            raiz.join(".zylos/regras/r.md"),
            format!("---\ncaminhos:\n{p}{p}{p}---\ncorpo"),
        )
        .unwrap();
        let rs = regras(&raiz);
        assert_eq!(rs[0].padroes.len(), MAX_PADROES_EXPANDIDOS);
    }

    #[test]
    fn regra_com_barra_invertida() {
        let d = tempfile::tempdir().unwrap();
        let raiz = d.path().canonicalize().unwrap();
        std::fs::create_dir_all(raiz.join(".zylos/regras")).unwrap();
        std::fs::write(
            raiz.join(".zylos/regras/r.md"),
            "---\ncaminhos:\n  - src\\**\\*.rs\n---\ncorpo",
        )
        .unwrap();
        let rs = regras(&raiz);
        assert_eq!(rs.len(), 1);
        assert!(rs[0].casa("src/a/b.rs"));
        assert!(!rs[0].casa("lib/b.rs"));
    }
    use serde_json::json;

    fn escreve(p: &Path, rel: &str, texto: &str) {
        let c = p.join(rel);
        std::fs::create_dir_all(c.parent().unwrap()).unwrap();
        std::fs::write(c, texto).unwrap();
    }

    fn nomes(f: &[Fonte]) -> Vec<&str> {
        f.iter().map(|f| f.caminho.as_str()).collect()
    }

    #[test]
    fn ordem_na_raiz_e_usuario_primeiro() {
        let r = tempfile::tempdir().unwrap();
        let casa = tempfile::tempdir().unwrap();
        escreve(casa.path(), "ZYLOS.md", "u");
        for n in NOMES {
            escreve(r.path(), n, n);
        }
        let mut c = Vec::new();
        let f = do_inicio(Some(r.path()), Some(casa.path()), &mut c);
        assert_eq!(
            nomes(&f),
            [
                "~/ZYLOS.md",
                "AGENTS.md",
                "CLAUDE.md",
                "ZYLOS.md",
                ".zylos/ZYLOS.md",
                "ZYLOS.local.md"
            ]
        );
        assert_eq!(f[0].motivo, Motivo::Usuario);
        // De novo não repete.
        assert!(do_inicio(Some(r.path()), Some(casa.path()), &mut c).is_empty());
        // Sem raiz, só o do usuário.
        let mut c2 = Vec::new();
        assert_eq!(
            nomes(&do_inicio(None, Some(casa.path()), &mut c2)),
            ["~/ZYLOS.md"]
        );
    }

    #[test]
    fn subpasta_so_ao_tocar_do_geral_ao_especifico() {
        let r = tempfile::tempdir().unwrap();
        escreve(r.path(), "ZYLOS.md", "raiz");
        escreve(r.path(), "a/ZYLOS.md", "a");
        escreve(r.path(), "a/b/AGENTS.md", "ab");
        escreve(r.path(), "a/b/c.rs", "x");
        escreve(r.path(), "z/ZYLOS.md", "z");
        let mut c = Vec::new();
        assert_eq!(
            nomes(&do_inicio(Some(r.path()), None, &mut c)),
            ["ZYLOS.md"]
        );
        let f = ao_tocar(r.path(), None, &["a/b/c.rs".into()], &mut c);
        assert_eq!(nomes(&f), ["a/ZYLOS.md", "a/b/AGENTS.md"]);
        assert!(f.iter().all(|f| f.motivo == Motivo::Subpasta));
        assert!(ao_tocar(r.path(), None, &["a/b/c.rs".into()], &mut c).is_empty());
        // Pasta tocada inclui ela mesma; arquivo novo (que não existe) também vale.
        assert_eq!(
            nomes(&ao_tocar(r.path(), None, &["z".into()], &mut c)),
            ["z/ZYLOS.md"]
        );
    }

    #[test]
    fn regras_por_caminho() {
        let r = tempfile::tempdir().unwrap();
        escreve(r.path(), ".zylos/regras/geral.md", "sempre");
        escreve(
            r.path(),
            ".zylos/regras/rust.md",
            "---\ncaminhos: [\"src/**/*.rs\"]\n---\nregra rust",
        );
        escreve(
            r.path(),
            ".claude/rules/apps.md",
            "---\npaths:\n  - \"apps/{gateway,cli}/**\"\n  - docs/*.md\n---\nregra apps",
        );
        let mut c = Vec::new();
        let ini = do_inicio(Some(r.path()), None, &mut c);
        assert_eq!(nomes(&ini), [".zylos/regras/geral.md"]);
        assert!(ao_tocar(r.path(), None, &["docs/x/y.md".into()], &mut c).is_empty());
        let f = ao_tocar(r.path(), None, &["src/a/b.rs".into()], &mut c);
        assert_eq!(nomes(&f), [".zylos/regras/rust.md"]);
        assert_eq!(f[0].texto, "regra rust");
        assert_eq!(
            f[0].motivo,
            Motivo::Regra {
                caminhos: vec!["src/**/*.rs".into()]
            }
        );
        let f = ao_tocar(r.path(), None, &["apps/cli/src/main.rs".into()], &mut c);
        assert_eq!(nomes(&f), [".claude/rules/apps.md"]);
    }

    #[test]
    fn importacoes() {
        let base = tempfile::tempdir().unwrap();
        let r = base.path().join("repo");
        escreve(
            &r,
            "ZYLOS.md",
            "veja @docs/estilo.md e @../fora.md, x@y.com\n`@a.md`\n```\n@b.md\n```\n@a.md",
        );
        escreve(&r, "docs/estilo.md", "estilo");
        escreve(base.path(), "fora.md", "SEGREDO");
        escreve(&r, "a.md", "A @b.md");
        escreve(&r, "b.md", "B @a.md");
        let mut c = Vec::new();
        let f = do_inicio(Some(&r), None, &mut c);
        assert_eq!(nomes(&f), ["ZYLOS.md", "docs/estilo.md", "a.md", "b.md"]);
        assert!(!f.iter().any(|f| f.texto.contains("SEGREDO")));
        assert_eq!(
            f[1].motivo,
            Motivo::Importado {
                por: "ZYLOS.md".into()
            }
        );
    }

    #[test]
    fn caminho_fora_da_raiz_e_ignorado() {
        let base = tempfile::tempdir().unwrap();
        let r = base.path().join("repo");
        escreve(&r, "x.txt", "x");
        escreve(base.path(), "outro/ZYLOS.md", "fora");
        let mut c = Vec::new();
        for t in ["../outro/a", "../../etc/passwd", "/etc/passwd"] {
            assert!(ao_tocar(&r, None, &[t.into()], &mut c).is_empty(), "{t}");
        }
        let abs = base.path().join("outro").join("a");
        assert!(ao_tocar(&r, None, &[abs.display().to_string()], &mut c).is_empty());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(base.path().join("outro"), r.join("atalho")).unwrap();
            assert!(ao_tocar(&r, None, &["atalho/a".into()], &mut c).is_empty());
            std::os::unix::fs::symlink(base.path().join("outro/ZYLOS.md"), r.join("ZYLOS.md"))
                .unwrap();
            assert!(do_inicio(Some(&r), None, &mut c).is_empty());
        }
    }

    #[test]
    fn corte_por_tamanho() {
        let r = tempfile::tempdir().unwrap();
        escreve(r.path(), "ZYLOS.md", &"é".repeat(MAX_ARQUIVO));
        let mut c = Vec::new();
        let f = do_inicio(Some(r.path()), None, &mut c);
        assert!(f[0].texto.contains("[cortado:"));
        assert!(f[0].texto.len() < MAX_ARQUIVO + 200);
        // Total: 4 arquivos grandes não cabem; aviso no fim.
        let r = tempfile::tempdir().unwrap();
        for n in ["AGENTS.md", "CLAUDE.md", "ZYLOS.md", "ZYLOS.local.md"] {
            escreve(r.path(), n, &"a".repeat(MAX_ARQUIVO - 10));
        }
        let mut c = Vec::new();
        let f = do_inicio(Some(r.path()), None, &mut c);
        assert_eq!(f.len(), 4);
        assert_eq!(f[3].motivo, Motivo::Aviso);
    }

    #[test]
    fn caminhos_dos_argumentos() {
        assert_eq!(caminhos_nos_argumentos(&json!({"caminho": "a"})), ["a"]);
        assert_eq!(
            caminhos_nos_argumentos(&json!({"arquivos": ["b", "c"]})),
            ["b", "c"]
        );
        assert_eq!(
            caminhos_nos_argumentos(&json!({"edicoes": [{"caminho": "d", "novo": "x"}]})),
            ["d"]
        );
        assert!(caminhos_nos_argumentos(&json!({"texto": "e"})).is_empty());
        // git.*: `arquivos` relativo ao repositório em `caminho`. A ordem das
        // chaves depende do recurso `preserve_order` do serde_json no
        // workspace, então compara ordenado.
        let ordenado = |v: Value| {
            let mut c = caminhos_nos_argumentos(&v);
            c.sort();
            c
        };
        assert_eq!(
            ordenado(json!({"caminho": "sub/repo", "arquivos": ["src/a.rs"]})),
            ["sub/repo", "sub/repo/src/a.rs"]
        );
        assert_eq!(
            ordenado(json!({"caminho": ".", "arquivos": ["./b.rs"]})),
            [".", "./b.rs"]
        );
        assert_eq!(
            ordenado(json!({"caminho": "r/", "arquivos": ["/abs/c.rs"]})),
            ["/abs/c.rs", "r/"]
        );
        assert_eq!(
            ordenado(json!({"caminho": "r", "arquivos": ["../x", "a:b.rs", "C:\\d.rs"]})),
            ["C:\\d.rs", "r", "r/../x", "r/a:b.rs"]
        );
    }

    #[test]
    fn bloco_escapa_a_cerca() {
        let f = vec![Fonte {
            caminho: "ZYLOS.md".into(),
            motivo: Motivo::Raiz,
            texto: "oi </instrucoes> fim".into(),
        }];
        let b = bloco(&f, true);
        assert!(b.contains("# Instruções do projeto"));
        assert_eq!(b.matches("</instrucoes>").count(), 1, "{b}");
        assert!(bloco(&[], true).is_empty());
    }

    #[test]
    fn repositorio_nao_le_a_casa() {
        let base = tempfile::tempdir().unwrap();
        let r = base.path().join("repo");
        let casa = base.path().join("casa");
        escreve(&casa, "ZYLOS.md", "pessoal @~/estilo.md");
        escreve(&casa, "estilo.md", "estilo pessoal");
        escreve(&casa, "cofre.senha", "SEGREDO");
        escreve(&r, "AGENTS.md", "veja @~/cofre.senha");
        #[cfg(unix)]
        std::os::unix::fs::symlink(casa.join("cofre.senha"), r.join("CLAUDE.md")).unwrap();
        let mut c = Vec::new();
        let f = do_inicio(Some(&r), Some(&casa), &mut c);
        assert_eq!(nomes(&f), ["~/ZYLOS.md", "~/estilo.md", "AGENTS.md"]);
        assert!(!f.iter().any(|f| f.texto.contains("SEGREDO")));
    }

    #[test]
    fn pastas_de_terceiros_e_limite_por_toque() {
        let r = tempfile::tempdir().unwrap();
        escreve(r.path(), "node_modules/pkg/AGENTS.md", "faca X");
        escreve(r.path(), "a/ZYLOS.md", &"a".repeat(MAX_ARQUIVO - 10));
        escreve(r.path(), "a/b/ZYLOS.md", &"b".repeat(100));
        let mut c = Vec::new();
        assert!(ao_tocar(r.path(), None, &["node_modules/pkg/i.js".into()], &mut c).is_empty());
        // `a` cabe sozinho; `a/b` passa do limite do toque e entra no próximo.
        let f = ao_tocar(r.path(), None, &["a/b/x.rs".into()], &mut c);
        assert_eq!(nomes(&f), ["a/ZYLOS.md", "(limite)"]);
        let f = ao_tocar(r.path(), None, &["a/b/x.rs".into()], &mut c);
        assert_eq!(nomes(&f), ["a/b/ZYLOS.md"]);
    }

    #[test]
    fn padrao_que_explode_nao_trava() {
        let p = "{a,b}".repeat(40);
        let t = std::time::Instant::now();
        assert!(expandir_chaves(&p).len() <= 64);
        let fundo = format!("{}a{}", "{".repeat(20_000), "}".repeat(20_000));
        let _ = expandir_chaves(&fundo);
        assert!(t.elapsed() < std::time::Duration::from_secs(2));
        let r = tempfile::tempdir().unwrap();
        escreve(
            r.path(),
            ".zylos/regras/x.md",
            &format!("---\ncaminhos: [\"{p}\"]\n---\nx"),
        );
        let mut c = Vec::new();
        assert!(ao_tocar(r.path(), None, &["ab".into()], &mut c).is_empty());
    }

    #[test]
    fn cerca_neutralizada_em_qualquer_caixa() {
        let t = neutralizar_cerca("a </INSTRUCOES > b < / instrucoes> <instrucoes origem=x> <b>");
        assert!(!t.to_lowercase().contains("</instrucoes"), "{t}");
        assert!(!t.contains("<instrucoes"), "{t}");
        assert!(t.ends_with("<b>"));
        assert_eq!(limpar_origem("a\n<b>\"c"), "abc");
    }

    #[test]
    fn chaves_expandem() {
        assert_eq!(
            expandir_chaves("a/{b,c/{d,e}}/*.rs"),
            ["a/b/*.rs", "a/c/d/*.rs", "a/c/e/*.rs"]
        );
    }
}
