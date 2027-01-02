//! Agente de código (F11): entender o repositório, editar vários arquivos de uma vez,
//! trabalhar num ramo, enviar e abrir o pull request.
//!
//! - `codigo.mapa`: mapa de símbolos (funções, tipos, classes) com arquivo e linha, para o
//!   agente achar onde mexer sem ler tudo. Reconhece Rust, Python, JavaScript/TypeScript,
//!   Go, Java/Kotlin/C# e Ruby por padrões de linha.
//! - `codigo.ligacoes` e `codigo.impacto` (em `grafo.rs`): quem chama quem e raio de impacto.
//! - `arquivos.editar_varios`: várias trocas em vários arquivos, tudo ou nada.
//! - `git.ramo`: cria ou troca de ramo.
//! - `git.enviar`: `git push` do ramo atual (nunca força). Com `ZYLOS_GITHUB_TOKEN`, autentica
//!   no GitHub sem pôr a chave na linha de comando.
//! - `github.abrir_pr`: abre o pull request do ramo atual no repositório do `origin`.
//! - `github.comentar_pr`: publica uma revisão (comentários por linha e resumo) no pull request
//!   do ramo atual (F37.17).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use async_trait::async_trait;
use regex::Regex;
use serde_json::{json, Value};

use crate::arquivos::{raiz, resolver};
use crate::fora_do_laco::{conferir, fora_do_laco};
use crate::programador::{git, git_ok, pasta_arg, repositorio, rodar};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Pastas que nunca entram no mapa.
const IGNORADAS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "dist",
    "build",
    ".venv",
    "venv",
    "__pycache__",
    "vendor",
    ".next",
    ".zylos",
    ".idea",
    ".vscode",
];
const MAX_ARQUIVOS: usize = 3000;
const MAX_BYTES_ARQUIVO: u64 = 1024 * 1024;

/// Um símbolo achado: linha (1..), recuo, tipo e nome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Simbolo {
    pub linha: usize,
    pub recuo: usize,
    pub tipo: String,
    pub nome: String,
}

struct Padrao {
    re: Regex,
    /// Grupo do tipo, ou um tipo fixo.
    tipo: Result<usize, &'static str>,
    nome: usize,
}

fn p(re: &str, tipo: Result<usize, &'static str>, nome: usize) -> Padrao {
    Padrao {
        re: Regex::new(re).expect("padrão de símbolo válido"),
        tipo,
        nome,
    }
}

fn padroes(ext: &str) -> Option<&'static [Padrao]> {
    static RUST: OnceLock<Vec<Padrao>> = OnceLock::new();
    static PY: OnceLock<Vec<Padrao>> = OnceLock::new();
    static JS: OnceLock<Vec<Padrao>> = OnceLock::new();
    static GO: OnceLock<Vec<Padrao>> = OnceLock::new();
    static JVM: OnceLock<Vec<Padrao>> = OnceLock::new();
    static RB: OnceLock<Vec<Padrao>> = OnceLock::new();
    let v = match ext {
        "rs" => RUST.get_or_init(|| {
            vec![
                p(
                    r#"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:(?:async|unsafe|const|extern\s+"[^"]*")\s+)*(fn|struct|enum|trait|mod|type|union)\s+([A-Za-z_][A-Za-z0-9_]*)"#,
                    Ok(1),
                    2,
                ),
                p(r"^\s*impl(?:<[^{]*?>)?\s+([^{;]+?)\s*(?:where\b[^{]*)?\{?\s*$", Err("impl"), 1),
                p(r"^\s*macro_rules!\s*([A-Za-z_][A-Za-z0-9_]*)", Err("macro"), 1),
            ]
        }),
        "py" => PY.get_or_init(|| {
            vec![p(r"^\s*(?:async\s+)?(def|class)\s+([A-Za-z_]\w*)", Ok(1), 2)]
        }),
        "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" => JS.get_or_init(|| {
            vec![
                p(
                    r"^\s*(?:export\s+)?(?:default\s+)?(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(function\*?|class|interface|type|enum)\s+([A-Za-z_$][\w$]*)",
                    Ok(1),
                    2,
                ),
                p(
                    r"^\s*(?:export\s+)?(?:const|let|var)\s+([A-Za-z_$][\w$]*)\s*(?::[^=]+)?=\s*(?:async\s*)?(?:function\b|\([^)]*\)\s*(?::[^=]+)?=>|[A-Za-z_$][\w$]*\s*=>)",
                    Err("function"),
                    1,
                ),
                p(
                    r"^\s+(?:public\s+|private\s+|protected\s+|static\s+|async\s+|get\s+|set\s+)*([A-Za-z_$][\w$]*)\s*\([^)]*\)\s*(?::[^{]+)?\{\s*$",
                    Err("method"),
                    1,
                ),
            ]
        }),
        "go" => GO.get_or_init(|| {
            vec![
                p(r"^func\s+(?:\([^)]*\)\s*)?([A-Za-z_]\w*)", Err("func"), 1),
                p(r"^type\s+([A-Za-z_]\w*)\s+(struct|interface)", Ok(2), 1),
            ]
        }),
        "java" | "kt" | "cs" | "scala" => JVM.get_or_init(|| {
            vec![p(
                r"^\s*(?:(?:public|private|protected|internal|static|final|abstract|sealed|data|open|partial)\s+)*(class|interface|enum|record|object|struct)\s+([A-Za-z_]\w*)",
                Ok(1),
                2,
            )]
        }),
        "rb" => RB.get_or_init(|| {
            vec![p(r"^\s*(def|class|module)\s+([A-Za-z_][\w.?!]*)", Ok(1), 2)]
        }),
        _ => return None,
    };
    Some(v.as_slice())
}

const PALAVRAS_RESERVADAS: &[&str] = &[
    "if", "for", "while", "switch", "catch", "return", "function",
];

/// Os símbolos de um arquivo, pela extensão. `None` = linguagem que o mapa não conhece.
pub fn simbolos(ext: &str, texto: &str) -> Option<Vec<Simbolo>> {
    let ps = padroes(ext)?;
    let mut out = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        if linha.len() > 400 {
            continue;
        }
        for pd in ps {
            if let Some(c) = pd.re.captures(linha) {
                let nome = c.get(pd.nome).map(|m| m.as_str().trim()).unwrap_or("");
                if nome.is_empty() || PALAVRAS_RESERVADAS.contains(&nome) {
                    continue;
                }
                let tipo = match pd.tipo {
                    Ok(g) => c.get(g).map(|m| m.as_str()).unwrap_or("?").to_string(),
                    Err(t) => t.to_string(),
                };
                out.push(Simbolo {
                    linha: i + 1,
                    recuo: linha.len() - linha.trim_start().len(),
                    tipo,
                    nome: nome.split_whitespace().collect::<Vec<_>>().join(" "),
                });
                break;
            }
        }
    }
    Some(out)
}

fn ignorada(nome: &str) -> bool {
    IGNORADAS.contains(&nome)
}

macro_rules! ferramenta {
    ($tipo:ident, $nome:expr, $desc:expr, $esquema:expr, $efeito:expr $(, $metodo:ident($($arg:expr),*))* $(,)?) => {
        pub struct $tipo {
            perfil: Perfil,
        }
        impl Default for $tipo {
            fn default() -> Self {
                $tipo {
                    perfil: Perfil::novo($nome, $desc, $esquema, $efeito)$(.$metodo($($arg),*))*,
                }
            }
        }
    };
}

ferramenta!(
    Mapa,
    "codigo.mapa",
    "Mapa do código: funções, tipos e classes de cada arquivo, com a linha. Use antes de \
     ler arquivos para achar onde mexer. 'consulta' filtra pelo nome do símbolo.",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string", "description": "Pasta. Padrão: raiz do espaço."},
            "consulta": {"type": "string", "maxLength": 200},
            "max": {"type": "integer", "minimum": 10, "maximum": 3000}
        },
        "additionalProperties": false
    }),
    Efeito::Leitura
);

#[async_trait]
impl Ferramenta for Mapa {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (raiz, pasta) = pasta_arg(&a, ctx)?;
        let consulta = a
            .get("consulta")
            .and_then(Value::as_str)
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty());
        let max = a.get("max").and_then(Value::as_u64).unwrap_or(600) as usize;
        let filtro = consulta.clone();
        let (por_arquivo, total, cortado) = fora_do_laco(&ctx.cancelar, move |cancelar| {
            let mut por_arquivo: BTreeMap<String, (usize, Vec<Simbolo>)> = BTreeMap::new();
            let mut arquivos = 0usize;
            let mut total = 0usize;
            let mut cortado = false;
            let andar = walkdir::WalkDir::new(&pasta)
                .follow_links(false)
                .sort_by_file_name()
                .into_iter()
                .filter_entry(|e| e.depth() == 0 || !ignorada(&e.file_name().to_string_lossy()));
            for e in andar.flatten() {
                conferir(cancelar)?;
                if !e.file_type().is_file() {
                    continue;
                }
                let Some(ext) = e.path().extension().and_then(|x| x.to_str()) else {
                    continue;
                };
                let ext = ext.to_ascii_lowercase();
                if padroes(&ext).is_none() {
                    continue;
                }
                arquivos += 1;
                if arquivos > MAX_ARQUIVOS {
                    cortado = true;
                    break;
                }
                if e.metadata().map(|m| m.len()).unwrap_or(0) > MAX_BYTES_ARQUIVO {
                    continue;
                }
                let Ok(texto) = std::fs::read_to_string(e.path()) else {
                    continue;
                };
                let mut ss = simbolos(&ext, &texto).unwrap_or_default();
                if let Some(q) = &filtro {
                    ss.retain(|s| s.nome.to_lowercase().contains(q.as_str()));
                    if ss.is_empty() {
                        continue;
                    }
                }
                let rel = e
                    .path()
                    .strip_prefix(&raiz)
                    .unwrap_or(e.path())
                    .to_string_lossy()
                    .replace('\\', "/");
                if total + ss.len() > max {
                    ss.truncate(max.saturating_sub(total));
                    cortado = true;
                }
                total += ss.len();
                por_arquivo.insert(rel, (texto.lines().count(), ss));
                if total >= max {
                    cortado = true;
                    break;
                }
            }
            Ok((por_arquivo, total, cortado))
        })
        .await?;
        let mut t = String::new();
        let mut dados = Vec::new();
        for (arq, (linhas, ss)) in &por_arquivo {
            t.push_str(&format!("{arq} ({linhas} linhas)\n"));
            let base = ss.iter().map(|s| s.recuo).min().unwrap_or(0);
            for s in ss {
                let rec = " ".repeat(2 + (s.recuo.saturating_sub(base) / 4).min(6) * 2);
                t.push_str(&format!("{rec}{} {} {}\n", s.linha, s.tipo, s.nome));
            }
            dados.push(json!({
                "arquivo": arq,
                "linhas": linhas,
                "simbolos": ss.iter().map(|s| json!({"linha": s.linha, "tipo": s.tipo, "nome": s.nome})).collect::<Vec<_>>(),
            }));
        }
        if por_arquivo.is_empty() {
            t = if consulta.is_some() {
                "Nenhum símbolo com esse nome.".into()
            } else {
                "Nenhum arquivo de código reconhecido aqui.".into()
            };
        }
        if cortado {
            t.push_str(&format!(
                "[mapa cortado em {total} símbolos; use 'consulta' ou 'caminho' para ver o resto]\n"
            ));
        }
        Ok(Saida::texto(t.trim_end().to_string()).com_dados(json!({
            "arquivos": dados,
            "simbolos": total,
            "cortado": cortado,
        })))
    }
}

ferramenta!(
    EditarVarios,
    "arquivos.editar_varios",
    "Várias edições em um ou mais arquivos, tudo ou nada: se uma falhar, nenhum arquivo muda. \
     Cada edição troca um trecho exato ('antigo' por 'novo') ou cria o arquivo com 'conteudo'.",
    json!({
        "type": "object",
        "properties": {
            "edicoes": {
                "type": "array",
                "minItems": 1,
                "maxItems": 100,
                "items": {
                    "type": "object",
                    "properties": {
                        "caminho": {"type": "string"},
                        "antigo": {"type": "string", "minLength": 1},
                        "novo": {"type": "string"},
                        "todas": {"type": "boolean"},
                        "conteudo": {"type": "string", "description": "Cria ou substitui o arquivo inteiro."}
                    },
                    "required": ["caminho"],
                    "additionalProperties": false
                }
            }
        },
        "required": ["edicoes"],
        "additionalProperties": false
    }),
    Efeito::EscritaLocal,
    que_grava(&["edicoes"])
);

#[async_trait]
impl Ferramenta for EditarVarios {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let edicoes = a["edicoes"].as_array().cloned().unwrap_or_default();
        // Via armazém: lê/escreve pela camada virtual (sobreposição ou disco).
        if let Some(arm) = &ctx.armazem {
            // rel → (original opcional, texto atual)
            let mut arquivos: BTreeMap<String, (Option<String>, String)> = BTreeMap::new();
            let mut erros = Vec::new();
            let mut trocas: BTreeMap<String, usize> = BTreeMap::new();
            for (i, e) in edicoes.iter().enumerate() {
                let n = i + 1;
                let rel = e["caminho"].as_str().unwrap_or("");
                // Validação de caminho via armazém.
                if let Err(err) = arm.metadados(rel) {
                    erros.push(format!("edição {n}: {err}"));
                    continue;
                }
                if !arquivos.contains_key(rel) {
                    let bytes: Vec<u8> = arm.ler(rel).unwrap_or_default();
                    let texto = match String::from_utf8(bytes) {
                        Ok(t) => t,
                        Err(_) => {
                            erros.push(format!("edição {n}: {rel} não é texto UTF-8"));
                            continue;
                        }
                    };
                    let original = if texto.is_empty() {
                        None
                    } else {
                        Some(texto.clone())
                    };
                    arquivos.insert(rel.to_string(), (original, texto));
                }
                let Some(entrada) = arquivos.get_mut(rel) else {
                    continue;
                };
                let texto = &mut entrada.1;
                if let Some(c) = e.get("conteudo").and_then(Value::as_str) {
                    if e.get("antigo").is_some() {
                        erros.push(format!(
                            "edição {n}: use 'conteudo' ou 'antigo'/'novo', não os dois"
                        ));
                        continue;
                    }
                    if let Err(err) = crate::arquivos::recusar_zerar(rel, c, texto.len() as u64) {
                        erros.push(format!("edição {n}: {err}"));
                        continue;
                    }
                    *texto = c.to_string();
                    *trocas.entry(rel.to_string()).or_default() += 1;
                    continue;
                }
                let (Some(antigo), Some(novo)) = (
                    e.get("antigo").and_then(Value::as_str),
                    e.get("novo").and_then(Value::as_str),
                ) else {
                    erros.push(format!(
                        "edição {n}: falta 'antigo' e 'novo' (ou 'conteudo')"
                    ));
                    continue;
                };
                let todas = e.get("todas").and_then(Value::as_bool).unwrap_or(false);
                let vezes = texto.matches(antigo).count();
                if vezes == 0 {
                    erros.push(format!(
                        "edição {n}: o trecho antigo não aparece em {rel} (confira espaços e quebras de linha)"
                    ));
                    continue;
                }
                if vezes > 1 && !todas {
                    erros.push(format!(
                        "edição {n}: o trecho aparece {vezes} vezes em {rel}; inclua mais contexto ou use todas = true"
                    ));
                    continue;
                }
                *texto = if todas {
                    texto.replace(antigo, novo)
                } else {
                    texto.replacen(antigo, novo, 1)
                };
                *trocas.entry(rel.to_string()).or_default() += if todas { vezes } else { 1 };
            }
            if !erros.is_empty() {
                return Err(ErroFerramenta::falhou(format!(
                    "nada foi alterado. {}",
                    erros.join("; ")
                )));
            }
            // Grava tudo ou nada via armazém. Se uma escrita falhar, reverte as anteriores.
            let mut escritos: Vec<(String, Option<String>)> = Vec::new();
            for (rel, (original, novo)) in &arquivos {
                if let Err(err) = arm.escrever(rel, novo.as_bytes()) {
                    for (r, o) in &escritos {
                        let _ = match o {
                            Some(t) => arm.escrever(r, t.as_bytes()),
                            None => arm.apagar(r).map(|_| ()),
                        };
                    }
                    return Err(ErroFerramenta::falhou(format!(
                        "não deu para gravar {rel}: {err}; nada foi alterado"
                    )));
                }
                escritos.push((rel.clone(), original.clone()));
            }
            let lista: Vec<String> = trocas
                .iter()
                .map(|(a, n)| format!("{a} ({n} troca(s))"))
                .collect();
            let novos: Vec<&str> = arquivos
                .values()
                .filter(|v| v.0.is_none())
                .map(|(_, _)| "")
                .collect();
            let novos_rel: Vec<&str> = arquivos
                .iter()
                .filter(|(_, (o, _))| o.is_none())
                .map(|(r, _)| r.as_str())
                .collect();
            let _ = novos;
            let diffs: Vec<String> = arquivos
                .iter()
                .filter_map(|(rel, (original, novo))| match original {
                    Some(antes) if antes != novo => {
                        Some(crate::diff::unificado(rel, Some(antes), novo))
                    }
                    _ => None,
                })
                .collect();
            let resumo = format!(
                "Editei {} arquivo(s): {}.",
                arquivos.len(),
                lista.join(", ")
            );
            return Ok(Saida::texto(crate::diff::anexar(resumo, &diffs))
                .com_dados(json!({"arquivos": trocas, "criados": novos_rel})));
        }
        // Fallback: disco direto (comportamento anterior).
        let raiz = raiz(ctx)?;
        let mut arquivos: BTreeMap<std::path::PathBuf, (String, Option<String>, String)> =
            BTreeMap::new();
        let mut erros = Vec::new();
        let mut trocas: BTreeMap<String, usize> = BTreeMap::new();
        for (i, e) in edicoes.iter().enumerate() {
            let n = i + 1;
            let rel = e["caminho"].as_str().unwrap_or("");
            let p = match resolver(&raiz, rel) {
                Ok(p) => p,
                Err(err) => {
                    erros.push(format!("edição {n}: {err}"));
                    continue;
                }
            };
            if p.is_dir() {
                erros.push(format!("edição {n}: {rel} é uma pasta"));
                continue;
            }
            if !arquivos.contains_key(&p) {
                let original = std::fs::read_to_string(&p).ok();
                if p.exists() && original.is_none() {
                    erros.push(format!("edição {n}: {rel} não é texto"));
                    continue;
                }
                let atual = original.clone().unwrap_or_default();
                arquivos.insert(p.clone(), (rel.to_string(), original, atual));
            }
            let Some(entrada) = arquivos.get_mut(&p) else {
                continue;
            };
            let texto = &mut entrada.2;
            if let Some(c) = e.get("conteudo").and_then(Value::as_str) {
                if e.get("antigo").is_some() {
                    erros.push(format!(
                        "edição {n}: use 'conteudo' ou 'antigo'/'novo', não os dois"
                    ));
                    continue;
                }
                if let Err(err) = crate::arquivos::recusar_zerar(rel, c, texto.len() as u64) {
                    erros.push(format!("edição {n}: {err}"));
                    continue;
                }
                *texto = c.to_string();
                *trocas.entry(rel.to_string()).or_default() += 1;
                continue;
            }
            let (Some(antigo), Some(novo)) = (
                e.get("antigo").and_then(Value::as_str),
                e.get("novo").and_then(Value::as_str),
            ) else {
                erros.push(format!(
                    "edição {n}: falta 'antigo' e 'novo' (ou 'conteudo')"
                ));
                continue;
            };
            let todas = e.get("todas").and_then(Value::as_bool).unwrap_or(false);
            let vezes = texto.matches(antigo).count();
            if vezes == 0 {
                erros.push(format!(
                    "edição {n}: o trecho antigo não aparece em {rel} (confira espaços e quebras de linha)"
                ));
                continue;
            }
            if vezes > 1 && !todas {
                erros.push(format!(
                    "edição {n}: o trecho aparece {vezes} vezes em {rel}; inclua mais contexto ou use todas = true"
                ));
                continue;
            }
            *texto = if todas {
                texto.replace(antigo, novo)
            } else {
                texto.replacen(antigo, novo, 1)
            };
            *trocas.entry(rel.to_string()).or_default() += if todas { vezes } else { 1 };
        }
        if !erros.is_empty() {
            return Err(ErroFerramenta::falhou(format!(
                "nada foi alterado. {}",
                erros.join("; ")
            )));
        }
        let mut feitos: Vec<(&std::path::PathBuf, &Option<String>)> = Vec::new();
        for (p, (rel, original, novo)) in &arquivos {
            crate::pontos::guardar_antes(&ctx.id_execucao, &raiz, p);
            let r = p
                .parent()
                .map(std::fs::create_dir_all)
                .unwrap_or(Ok(()))
                .and_then(|_| crate::arquivos::gravar(p, novo.as_bytes()));
            if let Err(err) = r {
                for (q, o) in feitos {
                    let _ = match o {
                        Some(t) => crate::arquivos::gravar(q, t.as_bytes()),
                        None => std::fs::remove_file(q),
                    };
                }
                return Err(ErroFerramenta::falhou(format!(
                    "não deu para gravar {rel}: {err}; nada foi alterado"
                )));
            }
            feitos.push((p, original));
        }
        let lista: Vec<String> = trocas
            .iter()
            .map(|(a, n)| format!("{a} ({n} troca(s))"))
            .collect();
        let novos: Vec<&str> = arquivos
            .values()
            .filter(|v| v.1.is_none())
            .map(|v| v.0.as_str())
            .collect();
        let diffs: Vec<String> = arquivos
            .values()
            .filter_map(|(rel, original, novo)| match original {
                Some(antes) if antes != novo => {
                    Some(crate::diff::unificado(rel, Some(antes), novo))
                }
                _ => None,
            })
            .collect();
        let saida = Saida::texto(crate::diff::anexar(
            format!(
                "Editei {} arquivo(s): {}.",
                arquivos.len(),
                lista.join(", ")
            ),
            &diffs,
        ))
        .com_dados(json!({"arquivos": trocas, "criados": novos}));
        let gravados: Vec<std::path::PathBuf> = arquivos.keys().cloned().collect();
        let saida = crate::lsp::anexar_nota(saida, &raiz, &gravados).await;
        Ok(crate::previa::anexar_nota(saida, ctx).await)
    }
}

/// Nome de ramo aceitável (o `git check-ref-format` confere o resto).
fn ramo_ok(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 200
        && !n.starts_with('-')
        && n.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '/' | '-' | '_' | '.'))
}

ferramenta!(
    Ramo,
    "git.ramo",
    "Cria o ramo (a partir do atual) ou troca para ele, se já existe.",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string"},
            "nome": {"type": "string", "minLength": 1, "maxLength": 200}
        },
        "required": ["nome"],
        "additionalProperties": false
    }),
    Efeito::EscritaLocal
);

#[async_trait]
impl Ferramenta for Ramo {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (raiz, pasta) = pasta_arg(&a, ctx)?;
        let nome = a["nome"].as_str().unwrap_or("").trim();
        if !ramo_ok(nome) {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "nome de ramo {nome:?} inválido"
            )));
        }
        if repositorio(&pasta, &raiz, ctx).await?.is_none() {
            return Err(ErroFerramenta::falhou("a pasta não é um repositório git"));
        }
        git_ok(&pasta, &raiz, &["check-ref-format", "--branch", nome], ctx).await?;
        let existe = rodar(
            git(
                &pasta,
                &raiz,
                &[
                    "rev-parse",
                    "--verify",
                    "--quiet",
                    &format!("refs/heads/{nome}"),
                ],
            ),
            ctx,
            Duration::from_secs(30),
        )
        .await?
        .codigo
            == Some(0);
        if existe {
            git_ok(&pasta, &raiz, &["switch", "-q", nome], ctx).await?;
        } else {
            crate::guarda_envio::recusar_outra_tarefa(&pasta, &raiz, nome, ctx).await?;
            git_ok(&pasta, &raiz, &["switch", "-q", "-c", nome], ctx).await?;
        }
        Ok(Saida::texto(format!(
            "{} o ramo {nome}.",
            if existe { "Troquei para" } else { "Criei" }
        ))
        .com_dados(json!({"ramo": nome, "novo": !existe})))
    }
}

/// Configuração do GitHub: `ZYLOS_GITHUB_TOKEN` e `ZYLOS_GITHUB_API` (padrão a pública).
#[derive(Clone, Default)]
pub struct OpcoesGithub {
    pub token: Option<String>,
    pub api: String,
    /// Só para testes: aceita `origin` em qualquer servidor (não só github.com).
    pub qualquer_servidor: bool,
}

impl std::fmt::Debug for OpcoesGithub {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpcoesGithub")
            .field("token", &self.token.as_ref().map(|_| "***"))
            .field("api", &self.api)
            .finish()
    }
}

impl OpcoesGithub {
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let v = |k: &str| {
            ambiente(k)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        OpcoesGithub {
            token: v("ZYLOS_GITHUB_TOKEN").or_else(|| v("GITHUB_TOKEN")),
            api: v("ZYLOS_GITHUB_API").unwrap_or_else(|| "https://api.github.com".into()),
            qualquer_servidor: false,
        }
    }

    pub(crate) fn esconder(&self, t: &str) -> String {
        match &self.token {
            Some(k) if !k.is_empty() => t.replace(k.as_str(), "***"),
            _ => t.to_string(),
        }
    }
}

/// `dono/repo` de uma URL do `origin` no GitHub (https ou ssh).
pub fn dono_repo(url: &str, qualquer_servidor: bool) -> Option<(String, String)> {
    let u = url.trim().trim_end_matches('/');
    let resto = if let Some(r) = u.strip_prefix("git@github.com:") {
        r
    } else if let Some(r) = u
        .strip_prefix("https://github.com/")
        .or_else(|| u.strip_prefix("ssh://git@github.com/"))
    {
        r
    } else if qualquer_servidor {
        let sem = u.split_once("://").map(|x| x.1).unwrap_or(u);
        // No Windows o caminho de um remoto local usa `\`.
        let partes: Vec<&str> = sem.split(['/', '\\']).collect();
        if partes.len() < 3 {
            return None;
        }
        return Some((
            partes[partes.len() - 2].to_string(),
            partes[partes.len() - 1]
                .trim_end_matches(".git")
                .to_string(),
        ));
    } else {
        return None;
    };
    let (d, r) = resto.split_once('/')?;
    let r = r.trim_end_matches(".git");
    (!d.is_empty() && !r.is_empty() && !r.contains('/')).then(|| (d.to_string(), r.to_string()))
}

async fn ramo_atual(pasta: &Path, raiz: &Path, ctx: &Contexto) -> Result<String, ErroFerramenta> {
    let r = git_ok(pasta, raiz, &["symbolic-ref", "--short", "HEAD"], ctx).await?;
    Ok(r.trim().to_string())
}

pub struct Enviar {
    perfil: Perfil,
    op: OpcoesGithub,
}

impl Enviar {
    pub fn novo(op: OpcoesGithub) -> Self {
        Enviar {
            perfil: Perfil::novo(
                "git.enviar",
                "Envia (git push) o ramo atual para o remoto e o deixa como upstream. Nunca força.",
                json!({
                    "type": "object",
                    "properties": {
                        "caminho": {"type": "string"},
                        "remoto": {"type": "string", "maxLength": 100}
                    },
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            ),
            op,
        }
    }
}

impl Enviar {
    /// O GitHub diz que o repositório é privado? Sem resposta, trata como público.
    async fn repositorio_privado(&self, url: &str) -> bool {
        let (Some(token), Some((dono, repo))) =
            (&self.op.token, dono_repo(url, self.op.qualquer_servidor))
        else {
            return false;
        };
        let api = self.op.api.trim_end_matches('/');
        let resposta = reqwest::Client::new()
            .get(format!("{api}/repos/{dono}/{repo}"))
            .header("User-Agent", "zylos-agente")
            .bearer_auth(token)
            .timeout(Duration::from_secs(20))
            .send()
            .await;
        let Ok(resposta) = resposta else {
            return false;
        };
        let dados: Value = resposta.json().await.unwrap_or(Value::Null);
        dados["private"] == true
    }
}

#[async_trait]
impl Ferramenta for Enviar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (raiz, pasta) = pasta_arg(&a, ctx)?;
        let remoto = a.get("remoto").and_then(Value::as_str).unwrap_or("origin");
        if !ramo_ok(remoto) || remoto.contains('/') {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "remoto {remoto:?} inválido"
            )));
        }
        let ramo = ramo_atual(&pasta, &raiz, ctx).await?;
        let url = git_ok(&pasta, &raiz, &["remote", "get-url", remoto], ctx)
            .await?
            .trim()
            .to_string();
        let privado = self.repositorio_privado(&url).await;
        crate::guarda_envio::conferir_envio(&pasta, &raiz, remoto, &ramo, privado, ctx).await?;
        let mut c = git(&pasta, &raiz, &["push", "-u", remoto, &ramo]);
        if let Some(t) = &self.op.token {
            if url.starts_with("https://") {
                // A chave vai por variável de ambiente do git, não pelos argumentos.
                use base64::Engine;
                let b =
                    base64::engine::general_purpose::STANDARD.encode(format!("x-access-token:{t}"));
                let host = url
                    .split("://")
                    .nth(1)
                    .and_then(|r| r.split('/').next())
                    .unwrap_or("github.com");
                c.env("GIT_CONFIG_COUNT", "1")
                    .env(
                        "GIT_CONFIG_KEY_0",
                        format!("http.https://{host}/.extraheader"),
                    )
                    .env("GIT_CONFIG_VALUE_0", format!("AUTHORIZATION: basic {b}"));
            }
        }
        let r = rodar(c, ctx, Duration::from_secs(300)).await?;
        let saida = self.op.esconder(&format!("{}{}", r.saida, r.erro));
        if r.codigo != Some(0) {
            return Err(ErroFerramenta::falhou(format!(
                "git push falhou: {}",
                saida.trim()
            )));
        }
        Ok(Saida::texto(format!(
            "Enviei o ramo {ramo} para {remoto}.\n{}",
            saida.trim()
        ))
        .com_dados(json!({"ramo": ramo, "remoto": remoto})))
    }
}

pub struct AbrirPr {
    perfil: Perfil,
    op: OpcoesGithub,
    cliente: reqwest::Client,
}

impl AbrirPr {
    pub fn novo(op: OpcoesGithub) -> Self {
        AbrirPr {
            perfil: Perfil::novo(
                "github.abrir_pr",
                "Abre um pull request do ramo atual no repositório do 'origin' (GitHub). \
                 Envie o ramo antes com git.enviar.",
                json!({
                    "type": "object",
                    "properties": {
                        "caminho": {"type": "string"},
                        "titulo": {"type": "string", "minLength": 1, "maxLength": 250},
                        "corpo": {"type": "string", "maxLength": 60000},
                        "base": {"type": "string", "maxLength": 200, "description": "Ramo de destino. Padrão: o principal do repositório."},
                        "rascunho": {"type": "boolean"}
                    },
                    "required": ["titulo"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            ),
            op,
            cliente: reqwest::Client::builder()
                .user_agent("zylos-agente")
                .timeout(Duration::from_secs(60))
                .build()
                .unwrap_or_default(),
        }
    }
}

// Registra o recibo de saída antes de enviar dados da pessoa.
fn recibo_saida(url: &str, corpo: &[u8], chave: &str) -> std::result::Result<(), String> {
    let destino =
        zylos_egress::recibo::Destino::de_url(zylos_egress::recibo::TipoDestino::Conector, url);
    let consentimento = zylos_egress::recibo::Consentimento::Configuracao {
        chave: chave.to_string(),
    };
    if let Err(b) = zylos_egress::recibo::registrar(&destino, corpo, consentimento) {
        return Err(format!("saída bloqueada antes do envio: {b:?}"));
    }
    Ok(())
}

#[async_trait]
impl Ferramenta for AbrirPr {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let Some(token) = &self.op.token else {
            return Err(ErroFerramenta::falhou(
                "sem ZYLOS_GITHUB_TOKEN: não dá para abrir pull request",
            ));
        };
        let (raiz, pasta) = pasta_arg(&a, ctx)?;
        let url = git_ok(&pasta, &raiz, &["remote", "get-url", "origin"], ctx).await?;
        let Some((dono, repo)) = dono_repo(&url, self.op.qualquer_servidor) else {
            return Err(ErroFerramenta::falhou(format!(
                "o origin ({}) não é um repositório do GitHub",
                sem_credencial(&url)
            )));
        };
        let ramo = ramo_atual(&pasta, &raiz, ctx).await?;
        let api = self.op.api.trim_end_matches('/');
        let pedir = |r: reqwest::RequestBuilder| {
            r.bearer_auth(token)
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28")
        };
        let base = match a
            .get("base")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
        {
            Some(b) => b.trim().to_string(),
            None => {
                let r = pedir(self.cliente.get(format!("{api}/repos/{dono}/{repo}")))
                    .send()
                    .await
                    .map_err(|e| ErroFerramenta::falhou(self.op.esconder(&e.to_string())))?;
                let v: Value = r.json().await.unwrap_or(Value::Null);
                v["default_branch"].as_str().unwrap_or("main").to_string()
            }
        };
        if base == ramo {
            return Err(ErroFerramenta::falhou(format!(
                "o ramo atual já é a base ({base}); crie um ramo com git.ramo"
            )));
        }
        let titulo = a["titulo"].as_str().unwrap_or("").trim();
        let texto = a.get("corpo").and_then(Value::as_str).unwrap_or("");
        crate::guarda_envio::recusar_outra_tarefa(&pasta, &raiz, &ramo, ctx).await?;
        let conforme =
            crate::guarda_envio::corpo_conforme(&pasta, &raiz, &base, titulo, texto, ctx).await?;
        // Onde o documento de conceitos vale, quem tira do rascunho é a fila, depois da revisão.
        let rascunho =
            conforme.is_some() || a.get("rascunho").and_then(Value::as_bool).unwrap_or(true);
        let corpo = json!({
            "title": titulo,
            "body": conforme.as_deref().unwrap_or(texto),
            "head": ramo,
            "base": base,
            "draft": rascunho,
        });
        let url_pr = format!("{api}/repos/{dono}/{repo}/pulls");
        let bytes_corpo =
            serde_json::to_vec(&corpo).map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
        recibo_saida(&url_pr, &bytes_corpo, "integracao:github").map_err(ErroFerramenta::falhou)?;
        let r = pedir(self.cliente.post(&url_pr))
            .header("content-type", "application/json")
            .body(bytes_corpo)
            .send()
            .await
            .map_err(|e| ErroFerramenta::falhou(self.op.esconder(&e.to_string())))?;
        let status = r.status();
        let v: Value = r.json().await.unwrap_or(Value::Null);
        if !status.is_success() {
            let m = v["message"].as_str().unwrap_or("sem detalhe");
            let erros = v["errors"].to_string();
            return Err(ErroFerramenta::falhou(
                self.op
                    .esconder(&format!("o GitHub recusou ({status}): {m} {erros}")),
            ));
        }
        let link = v["html_url"].as_str().unwrap_or("").to_string();
        if conforme.is_some() {
            crate::guarda_envio::marcar_ramo_da_tarefa(&pasta, &raiz, &ramo, ctx).await;
        }
        let como = if rascunho { " como rascunho" } else { "" };
        Ok(Saida::texto(format!(
            "Abri o pull request #{}{como} ({ramo} → {base}): {link}",
            v["number"]
        ))
        .com_dados(json!({"numero": v["number"], "url": link, "ramo": ramo, "base": base})))
    }
}

/// A URL do remoto sem usuário e senha (`https://u:token@host/x` → `https://host/x`), para
/// mensagens.
pub fn sem_credencial(url: &str) -> String {
    let u = url.trim();
    match (u.find("://"), u.rfind('@')) {
        (Some(i), Some(j)) if j > i + 3 && !u[i + 3..j].contains('/') => {
            format!("{}{}", &u[..i + 3], &u[j + 1..])
        }
        _ => u.to_string(),
    }
}

/// Rodapé de tudo o que o zylos publica num PR.
pub const RODAPE_PR: &str = "\n\n---\n_Revisão feita pelo zylos_";

/// Lê e confere os comentários por linha de `github.comentar_pr`.
pub fn comentarios_de(a: &Value) -> Result<Vec<Value>, ErroFerramenta> {
    let Some(lista) = a.get("comentarios").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    if lista.len() > 50 {
        return Err(ErroFerramenta::ArgumentosInvalidos(
            "no máximo 50 comentários por revisão".into(),
        ));
    }
    lista
        .iter()
        .map(|c| {
            let arq = c["arquivo"].as_str().unwrap_or("").trim();
            let linha = c["linha"].as_u64().unwrap_or(0);
            let texto = c["texto"].as_str().unwrap_or("").trim();
            let ok_arq = !arq.is_empty()
                && arq.len() <= 400
                && !arq.starts_with('/')
                && !arq.contains('\\')
                && !arq.split('/').any(|p| p == ".." || p.is_empty());
            if !ok_arq || linha == 0 || texto.is_empty() {
                return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                    "comentário inválido (arquivo relativo, linha >= 1 e texto): {c}"
                )));
            }
            Ok(json!({"path": arq, "line": linha, "side": "RIGHT", "body": texto}))
        })
        .collect()
}

pub struct ComentarPr {
    perfil: Perfil,
    op: OpcoesGithub,
    cliente: reqwest::Client,
}

impl ComentarPr {
    pub fn novo(op: OpcoesGithub) -> Self {
        ComentarPr {
            perfil: Perfil::novo(
                "github.comentar_pr",
                "Publica uma revisão no pull request do ramo atual (ou no número dado): um resumo \
                 e, se quiser, comentários em linhas do diff.",
                json!({
                    "type": "object",
                    "properties": {
                        "caminho": {"type": "string"},
                        "numero": {"type": "integer", "minimum": 1, "description": "Número do PR. Padrão: o PR aberto do ramo atual."},
                        "corpo": {"type": "string", "minLength": 1, "maxLength": 60000},
                        "comentarios": {
                            "type": "array",
                            "maxItems": 50,
                            "items": {
                                "type": "object",
                                "properties": {
                                    "arquivo": {"type": "string"},
                                    "linha": {"type": "integer", "minimum": 1},
                                    "texto": {"type": "string", "maxLength": 10000}
                                },
                                "required": ["arquivo", "linha", "texto"],
                                "additionalProperties": false
                            }
                        }
                    },
                    "required": ["corpo"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            ),
            op,
            cliente: reqwest::Client::builder()
                .user_agent("zylos-agente")
                .timeout(Duration::from_secs(60))
                .build()
                .unwrap_or_default(),
        }
    }
}

#[async_trait]
impl Ferramenta for ComentarPr {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let Some(token) = &self.op.token else {
            return Err(ErroFerramenta::falhou(
                "sem ZYLOS_GITHUB_TOKEN: não dá para comentar no pull request",
            ));
        };
        let comentarios = comentarios_de(&a)?;
        let corpo = format!("{}{RODAPE_PR}", a["corpo"].as_str().unwrap_or("").trim());
        let (raiz, pasta) = pasta_arg(&a, ctx)?;
        let url = git_ok(&pasta, &raiz, &["remote", "get-url", "origin"], ctx).await?;
        let Some((dono, repo)) = dono_repo(&url, self.op.qualquer_servidor) else {
            return Err(ErroFerramenta::falhou(format!(
                "o origin ({}) não é um repositório do GitHub",
                sem_credencial(&url)
            )));
        };
        let api = self.op.api.trim_end_matches('/');
        let pedir = |r: reqwest::RequestBuilder| {
            r.bearer_auth(token)
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28")
        };
        let erro = |e: reqwest::Error| ErroFerramenta::falhou(self.op.esconder(&e.to_string()));
        let numero = match a.get("numero").and_then(Value::as_u64) {
            Some(n) => n,
            None => {
                let ramo = ramo_atual(&pasta, &raiz, ctx).await?;
                let r = pedir(self.cliente.get(format!("{api}/repos/{dono}/{repo}/pulls")))
                    .query(&[
                        ("head", format!("{dono}:{ramo}")),
                        ("state", "open".into()),
                        ("sort", "created".into()),
                        ("direction", "desc".into()),
                    ])
                    .send()
                    .await
                    .map_err(erro)?;
                let v: Value = r.json().await.unwrap_or(Value::Null);
                match v.get(0).and_then(|p| p["number"].as_u64()) {
                    Some(n) => n,
                    None => {
                        return Err(ErroFerramenta::falhou(format!(
                            "o ramo {ramo} não tem pull request aberto"
                        )))
                    }
                }
            }
        };
        let (rota, corpo_req) = if comentarios.is_empty() {
            (
                format!("{api}/repos/{dono}/{repo}/issues/{numero}/comments"),
                json!({"body": corpo}),
            )
        } else {
            (
                format!("{api}/repos/{dono}/{repo}/pulls/{numero}/reviews"),
                json!({"event": "COMMENT", "body": corpo, "comments": comentarios}),
            )
        };
        let bytes_comentario =
            serde_json::to_vec(&corpo_req).map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
        recibo_saida(&rota, &bytes_comentario, "integracao:github")
            .map_err(ErroFerramenta::falhou)?;
        let r = pedir(self.cliente.post(rota))
            .header("content-type", "application/json")
            .body(bytes_comentario)
            .send()
            .await
            .map_err(erro)?;
        let mut status = r.status();
        let mut v: Value = r.json().await.unwrap_or(Value::Null);
        let mut em_linha = comentarios.len();
        // Linha fora do diff faz o GitHub recusar a revisão inteira (422): os comentários vão
        // para o corpo de um comentário comum.
        if status == reqwest::StatusCode::UNPROCESSABLE_ENTITY && !comentarios.is_empty() {
            let lista: String = comentarios
                .iter()
                .map(|c| {
                    format!(
                        "\n- `{}:{}`: {}",
                        c["path"].as_str().unwrap_or(""),
                        c["line"],
                        c["body"].as_str().unwrap_or("")
                    )
                })
                .collect();
            let texto = format!(
                "{}\n{lista}{RODAPE_PR}",
                a["corpo"].as_str().unwrap_or("").trim()
            );
            let rota_fallback = format!("{api}/repos/{dono}/{repo}/issues/{numero}/comments");
            let corpo_fallback = json!({"body": texto});
            let bytes_fallback = serde_json::to_vec(&corpo_fallback)
                .map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
            recibo_saida(&rota_fallback, &bytes_fallback, "integracao:github")
                .map_err(ErroFerramenta::falhou)?;
            let r = pedir(self.cliente.post(rota_fallback))
                .header("content-type", "application/json")
                .body(bytes_fallback)
                .send()
                .await
                .map_err(erro)?;
            status = r.status();
            v = r.json().await.unwrap_or(Value::Null);
            em_linha = 0;
        }
        if !status.is_success() {
            let m = v["message"].as_str().unwrap_or("sem detalhe");
            return Err(ErroFerramenta::falhou(self.op.esconder(&format!(
                "o GitHub recusou ({status}): {m} {}",
                v["errors"]
            ))));
        }
        let link = v["html_url"].as_str().unwrap_or("").to_string();
        Ok(Saida::texto(format!(
            "Publiquei a revisão no PR #{numero} ({em_linha} comentário(s) em linha): {link}"
        ))
        .com_dados(json!({"numero": numero, "url": link, "comentarios": em_linha})))
    }
}

/// As ferramentas locais do agente de código (sem rede).
pub fn locais() -> Vec<Arc<dyn Ferramenta>> {
    // 37.18: diagnósticos, definição e referências pelo servidor de linguagem.
    let mut v = crate::lsp::todas();
    v.extend(locais_sem_lsp());
    v
}

fn locais_sem_lsp() -> Vec<Arc<dyn Ferramenta>> {
    let mut v: Vec<Arc<dyn Ferramenta>> = vec![
        Arc::new(Mapa::default()),
        Arc::new(EditarVarios::default()),
        Arc::new(crate::patch::AplicarPatch::default()),
        Arc::new(Ramo::default()),
    ];
    v.extend(crate::grafo::ferramentas());
    v
}

/// `git.enviar`, `github.abrir_pr` e `github.comentar_pr`.
pub fn remotas(op: OpcoesGithub) -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Enviar::novo(op.clone())),
        Arc::new(AbrirPr::novo(op.clone())),
        Arc::new(ComentarPr::novo(op.clone())),
        Arc::new(crate::gh::Gh::novo(op)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(d: &Path) -> Contexto {
        Contexto {
            id_execucao: "t".into(),
            pasta_trabalho: Some(d.to_path_buf()),
            ..Default::default()
        }
    }

    #[test]
    fn acha_simbolos_por_linguagem() {
        let rs = "pub struct Conta {\n    saldo: i64,\n}\n\nimpl Conta {\n    pub async fn depositar(&mut self) {}\n}\nimpl Display for Conta {\n}\nmacro_rules! oi { () => {} }\npub(crate) fn solta() {}\n";
        let s = simbolos("rs", rs).unwrap();
        let v: Vec<(usize, &str, &str)> = s
            .iter()
            .map(|s| (s.linha, s.tipo.as_str(), s.nome.as_str()))
            .collect();
        assert_eq!(
            v,
            [
                (1, "struct", "Conta"),
                (5, "impl", "Conta"),
                (6, "fn", "depositar"),
                (8, "impl", "Display for Conta"),
                (10, "macro", "oi"),
                (11, "fn", "solta"),
            ]
        );
        let py =
            "class Pedido:\n    def total(self):\n        pass\nasync def baixar():\n    pass\n";
        let n: Vec<String> = simbolos("py", py)
            .unwrap()
            .into_iter()
            .map(|s| s.nome)
            .collect();
        assert_eq!(n, ["Pedido", "total", "baixar"]);
        let ts = "export default class Carrinho {\n  adicionar(item: Item): void {\n    if (x) {\n  }\n}\nexport const somar = (a: number) => a;\ninterface Item {}\n";
        let n: Vec<String> = simbolos("ts", ts)
            .unwrap()
            .into_iter()
            .map(|s| s.nome)
            .collect();
        assert_eq!(n, ["Carrinho", "adicionar", "somar", "Item"]);
        let go = "func (c *Conta) Depositar(v int) {\n}\ntype Conta struct {\n}\nfunc main() {}\n";
        let n: Vec<String> = simbolos("go", go)
            .unwrap()
            .into_iter()
            .map(|s| s.nome)
            .collect();
        assert_eq!(n, ["Depositar", "Conta", "main"]);
        assert!(simbolos("txt", "x").is_none());
    }

    #[tokio::test]
    async fn comentar_pr_confere_os_comentarios() {
        let ok = comentarios_de(&json!({"comentarios": [
            {"arquivo": "src/lib.rs", "linha": 10, "texto": "estoura com vazio"}
        ]}))
        .unwrap();
        assert_eq!(ok[0]["path"], "src/lib.rs");
        assert_eq!(ok[0]["side"], "RIGHT");
        for ruim in [
            json!({"arquivo": "../fora", "linha": 1, "texto": "x"}),
            json!({"arquivo": "/abs", "linha": 1, "texto": "x"}),
            json!({"arquivo": "a.rs", "linha": 0, "texto": "x"}),
            json!({"arquivo": "a.rs", "linha": 3, "texto": " "}),
        ] {
            assert!(comentarios_de(&json!({"comentarios": [ruim]})).is_err());
        }
        assert!(comentarios_de(&json!({})).unwrap().is_empty());
        assert_eq!(
            sem_credencial("https://eu:segredo@github.com/a/b.git"),
            "https://github.com/a/b.git"
        );
        assert_eq!(
            sem_credencial("git@github.com:a/b.git"),
            "git@github.com:a/b.git"
        );
        let sem_token = ComentarPr::novo(OpcoesGithub {
            token: None,
            api: "http://127.0.0.1:9".into(),
            qualquer_servidor: true,
        });
        let d = tempfile::tempdir().unwrap();
        assert!(sem_token
            .executar(json!({"corpo": "oi"}), &ctx(d.path()))
            .await
            .is_err());
    }

    #[tokio::test]
    async fn mapa_ignora_pastas_de_build_e_filtra() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("src")).unwrap();
        std::fs::create_dir_all(d.path().join("target/debug")).unwrap();
        std::fs::create_dir_all(d.path().join("node_modules/x")).unwrap();
        std::fs::write(
            d.path().join("src/lib.rs"),
            "pub fn soma() {}\npub fn subtrai() {}\n",
        )
        .unwrap();
        std::fs::write(d.path().join("target/debug/gerado.rs"), "fn lixo() {}\n").unwrap();
        std::fs::write(d.path().join("node_modules/x/i.js"), "function lixo() {}\n").unwrap();
        let s = Mapa::default()
            .executar(json!({}), &ctx(d.path()))
            .await
            .unwrap();
        let dados = s.dados.unwrap();
        assert_eq!(dados["simbolos"], 2, "{dados}");
        assert_eq!(dados["arquivos"][0]["arquivo"], "src/lib.rs");
        let s = Mapa::default()
            .executar(json!({"consulta": "SUB"}), &ctx(d.path()))
            .await
            .unwrap();
        assert_eq!(s.dados.unwrap()["simbolos"], 1);
    }

    #[tokio::test]
    async fn editar_varios_e_tudo_ou_nada() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("a.txt"), "um dois\n").unwrap();
        std::fs::write(d.path().join("b.txt"), "três\n").unwrap();
        let c = ctx(d.path());
        let ruim = json!({"edicoes": [
            {"caminho": "a.txt", "antigo": "um", "novo": "1"},
            {"caminho": "b.txt", "antigo": "não existe", "novo": "x"}
        ]});
        let e = EditarVarios::default()
            .executar(ruim, &c)
            .await
            .unwrap_err();
        assert!(e.to_string().contains("edição 2"), "{e}");
        assert_eq!(
            std::fs::read_to_string(d.path().join("a.txt")).unwrap(),
            "um dois\n"
        );
        let bom = json!({"edicoes": [
            {"caminho": "a.txt", "antigo": "um", "novo": "1"},
            {"caminho": "a.txt", "antigo": "dois", "novo": "2"},
            {"caminho": "b.txt", "antigo": "três", "novo": "3"},
            {"caminho": "novo/c.txt", "conteudo": "quatro"}
        ]});
        let s = EditarVarios::default().executar(bom, &c).await.unwrap();
        assert_eq!(
            std::fs::read_to_string(d.path().join("a.txt")).unwrap(),
            "1 2\n"
        );
        assert_eq!(
            std::fs::read_to_string(d.path().join("b.txt")).unwrap(),
            "3\n"
        );
        assert_eq!(
            std::fs::read_to_string(d.path().join("novo/c.txt")).unwrap(),
            "quatro"
        );
        assert_eq!(s.dados.unwrap()["arquivos"]["a.txt"], 2);
        // 304: conteúdo vazio não zera um arquivo que tem algo, no disco nem pelo armazém.
        let pelo_armazem = Contexto {
            armazem: Some(Arc::new(crate::armazem::Sobreposicao::novo(
                d.path().canonicalize().unwrap(),
            ))),
            ..ctx(d.path())
        };
        for c in [&c, &pelo_armazem] {
            let vazio = json!({"edicoes": [{"caminho": "a.txt", "conteudo": ""}]});
            let e = EditarVarios::default()
                .executar(vazio, c)
                .await
                .unwrap_err();
            assert!(e.to_string().contains("nada mudou"), "{e}");
        }
        let fora = json!({"edicoes": [{"caminho": "../x", "conteudo": "y"}]});
        assert!(EditarVarios::default().executar(fora, &c).await.is_err());
    }

    #[test]
    fn dono_e_repo_do_origin() {
        let d = |u| dono_repo(u, false);
        assert_eq!(
            d("https://github.com/ana/app.git"),
            Some(("ana".into(), "app".into()))
        );
        assert_eq!(
            d("git@github.com:ana/app.git"),
            Some(("ana".into(), "app".into()))
        );
        assert_eq!(
            d("https://github.com/ana/app/"),
            Some(("ana".into(), "app".into()))
        );
        assert_eq!(d("https://gitlab.com/ana/app.git"), None);
        assert_eq!(d("https://github.com/ana"), None);
        assert_eq!(
            dono_repo("http://127.0.0.1:9/git/ana/app.git", true),
            Some(("ana".into(), "app".into()))
        );
        assert_eq!(
            dono_repo(r"C:\Temp\.tmpX\ana/app.git", true),
            Some(("ana".into(), "app".into()))
        );
    }

    #[test]
    fn ramo_valido() {
        assert!(ramo_ok("fix/conta-negativa"));
        assert!(!ramo_ok("-x"));
        assert!(!ramo_ok("a b"));
        assert!(!ramo_ok(""));
    }

    #[test]
    fn token_nao_aparece_no_debug() {
        let op = OpcoesGithub {
            token: Some("ghp_segredo".into()),
            api: "x".into(),
            qualquer_servidor: false,
        };
        assert!(!format!("{op:?}").contains("segredo"));
        assert_eq!(op.esconder("falhou com ghp_segredo"), "falhou com ***");
    }
}
