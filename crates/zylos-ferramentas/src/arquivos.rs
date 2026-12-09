//! `arquivos.*`: o espaço de trabalho da execução.
//!
//! Todo caminho é relativo à pasta da execução e fica preso nela: caminho absoluto, `..`,
//! nome reservado do Windows e link simbólico que aponta para fora são recusados.

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Maior arquivo lido ou escrito de uma vez.
pub const MAX_BYTES: usize = 5 * 1024 * 1024;
const MAX_ITENS_LISTA: usize = 500;
const MAX_ACHADOS: usize = 200;

/// Todas as ferramentas de arquivo.
pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Listar::default()),
        Arc::new(Ler::default()),
        Arc::new(Escrever::default()),
        Arc::new(Editar::default()),
        Arc::new(Procurar::default()),
    ]
}

const RESERVADOS: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

fn nome_ok(nome: &str) -> Result<(), String> {
    let base = nome.split('.').next().unwrap_or("").to_ascii_lowercase();
    if RESERVADOS.contains(&base.as_str()) {
        return Err(format!("{nome:?} é um nome reservado do Windows"));
    }
    if nome
        .chars()
        .any(|c| matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') || c.is_control())
    {
        return Err(format!("{nome:?} tem caractere não permitido"));
    }
    if nome.ends_with('.') || nome.ends_with(' ') {
        return Err(format!("{nome:?} termina com ponto ou espaço"));
    }
    Ok(())
}

/// Pasta da execução, criada se faltar.
pub fn raiz(ctx: &Contexto) -> Result<PathBuf, ErroFerramenta> {
    let r = ctx
        .pasta_trabalho
        .as_ref()
        .ok_or_else(|| ErroFerramenta::falhou("esta execução não tem espaço de trabalho"))?;
    std::fs::create_dir_all(r)
        .map_err(|e| ErroFerramenta::falhou(format!("não deu para criar o espaço: {e}")))?;
    r.canonicalize()
        .map_err(|e| ErroFerramenta::falhou(format!("espaço inacessível: {e}")))
}

/// Resolve `relativo` dentro de `raiz` (já canônica). Recusa qualquer fuga.
pub fn resolver(raiz: &Path, relativo: &str) -> Result<PathBuf, ErroFerramenta> {
    let invalido = |m: String| ErroFerramenta::ArgumentosInvalidos(m);
    let rel = relativo.trim();
    let rel = if rel.is_empty() { "." } else { rel };
    if rel.starts_with('/') || rel.starts_with('\\') || rel.get(1..2) == Some(":") {
        return Err(invalido(format!(
            "{rel:?} é absoluto; use um caminho relativo ao espaço de trabalho"
        )));
    }
    let normalizado = rel.replace('\\', "/");
    // B10: "~/.bashrc" virava uma pasta chamada "~" dentro do espaço, e o modelo dizia que
    // tinha editado a pasta pessoal. Aqui `~` e variáveis de ambiente não são expandidos:
    // o espaço de trabalho é o único lugar alcançável.
    let primeiro = normalizado.split('/').next().unwrap_or("");
    let pasta_pessoal = primeiro == "~"
        || (normalizado.contains('/')
            && primeiro.len() > 1
            && primeiro.starts_with('~')
            && primeiro[1..]
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')));
    let variavel = primeiro.starts_with('$')
        || (primeiro.len() > 2 && primeiro.starts_with('%') && primeiro.ends_with('%'));
    if pasta_pessoal || variavel {
        return Err(invalido(format!(
            "{rel:?} aponta para a pasta pessoal ou para uma variável de ambiente, que estas \
             ferramentas não alcançam: elas só mexem no espaço de trabalho desta execução. \
             Nada foi lido nem alterado fora dele; diga isso à pessoa em vez de afirmar que \
             mexeu no arquivo dela."
        )));
    }
    let mut destino = raiz.to_path_buf();
    for c in Path::new(&normalizado).components() {
        match c {
            Component::CurDir => {}
            Component::Normal(n) => {
                let n = n.to_string_lossy();
                nome_ok(&n).map_err(invalido)?;
                destino.push(n.as_ref());
            }
            Component::ParentDir => {
                return Err(invalido(format!("{rel:?} sai do espaço de trabalho (..)")))
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(invalido(format!("{rel:?} é absoluto")))
            }
        }
    }
    // Links simbólicos: o ancestral que existe precisa continuar dentro da raiz.
    let mut existente = destino.as_path();
    while !existente.exists() {
        match existente.parent() {
            Some(p) => existente = p,
            None => break,
        }
    }
    let canon = existente
        .canonicalize()
        .map_err(|e| ErroFerramenta::falhou(format!("caminho inacessível: {e}")))?;
    if !canon.starts_with(raiz) {
        return Err(invalido(format!(
            "{rel:?} aponta para fora do espaço de trabalho"
        )));
    }
    Ok(destino)
}

fn relativo_a(raiz: &Path, p: &Path) -> String {
    p.strip_prefix(raiz)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

fn caminho_arg(a: &Value) -> &str {
    a.get("caminho").and_then(Value::as_str).unwrap_or(".")
}

fn io(e: std::io::Error) -> ErroFerramenta {
    ErroFerramenta::falhou(e.to_string())
}

macro_rules! ferramenta {
    ($tipo:ident, $nome:expr, $desc:expr, $esquema:expr, $efeito:expr) => {
        pub struct $tipo {
            perfil: Perfil,
        }
        impl Default for $tipo {
            fn default() -> Self {
                $tipo {
                    perfil: Perfil::novo($nome, $desc, $esquema, $efeito),
                }
            }
        }
    };
}

ferramenta!(
    Listar,
    "arquivos.listar",
    "Lista arquivos e pastas do espaço de trabalho.",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string", "description": "Pasta relativa ao espaço. Padrão: raiz."},
            "recursivo": {"type": "boolean"}
        },
        "additionalProperties": false
    }),
    Efeito::Leitura
);

#[async_trait]
impl Ferramenta for Listar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz(ctx)?;
        let pasta = resolver(&raiz, caminho_arg(&a))?;
        let recursivo = a.get("recursivo").and_then(Value::as_bool).unwrap_or(false);
        let mut itens = Vec::new();
        let profundidade = if recursivo { 20 } else { 1 };
        for e in walkdir::WalkDir::new(&pasta)
            .min_depth(1)
            .max_depth(profundidade)
            .follow_links(false)
            .sort_by_file_name()
        {
            let e = e.map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
            if itens.len() >= MAX_ITENS_LISTA {
                break;
            }
            let md = e.metadata().ok();
            let tipo = if e.file_type().is_dir() {
                "pasta"
            } else if e.file_type().is_symlink() {
                "link"
            } else {
                "arquivo"
            };
            itens.push(json!({
                "caminho": relativo_a(&raiz, e.path()),
                "tipo": tipo,
                "bytes": md.filter(|m| m.is_file()).map(|m| m.len()),
            }));
        }
        let texto = if itens.is_empty() {
            "(vazio)".to_string()
        } else {
            itens
                .iter()
                .map(|i| {
                    let c = i["caminho"].as_str().unwrap_or("");
                    match i["tipo"].as_str() {
                        Some("pasta") => format!("{c}/"),
                        _ => format!("{c} ({} bytes)", i["bytes"].as_u64().unwrap_or(0)),
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        Ok(Saida::texto(texto).com_dados(json!({ "itens": itens })))
    }
}

ferramenta!(
    Ler,
    "arquivos.ler",
    "Lê um arquivo de texto do espaço de trabalho. Use inicio_linha e max_linhas para arquivos grandes.",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string"},
            "inicio_linha": {"type": "integer", "minimum": 1},
            "max_linhas": {"type": "integer", "minimum": 1, "maximum": 5000}
        },
        "required": ["caminho"],
        "additionalProperties": false
    }),
    Efeito::Leitura
);

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz(ctx)?;
        let p = resolver(&raiz, caminho_arg(&a))?;
        let md = std::fs::metadata(&p).map_err(io)?;
        if md.is_dir() {
            return Err(ErroFerramenta::falhou("é uma pasta; use arquivos.listar"));
        }
        if md.len() as usize > MAX_BYTES {
            return Err(ErroFerramenta::falhou(format!(
                "arquivo de {} bytes passa do limite de {MAX_BYTES}",
                md.len()
            )));
        }
        let bytes = std::fs::read(&p).map_err(io)?;
        let texto = String::from_utf8(bytes)
            .map_err(|_| ErroFerramenta::falhou("o arquivo não é texto UTF-8"))?;
        let inicio = a.get("inicio_linha").and_then(Value::as_u64).unwrap_or(1) as usize;
        let max = a
            .get("max_linhas")
            .and_then(Value::as_u64)
            .map(|n| n as usize);
        let total = texto.lines().count();
        let trecho: String = match max {
            None if inicio == 1 => texto.clone(),
            _ => texto
                .lines()
                .skip(inicio.saturating_sub(1))
                .take(max.unwrap_or(usize::MAX))
                .collect::<Vec<_>>()
                .join("\n"),
        };
        Ok(Saida::texto(trecho).com_dados(json!({"linhas": total})))
    }
}

ferramenta!(
    Escrever,
    "arquivos.escrever",
    "Cria ou substitui um arquivo de texto no espaço de trabalho (cria as pastas que faltarem).",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string"},
            "conteudo": {"type": "string"}
        },
        "required": ["caminho", "conteudo"],
        "additionalProperties": false
    }),
    Efeito::EscritaLocal
);

#[async_trait]
impl Ferramenta for Escrever {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz(ctx)?;
        let rel = caminho_arg(&a);
        let p = resolver(&raiz, rel)?;
        if p == raiz {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "falta o nome do arquivo".into(),
            ));
        }
        let conteudo = a.get("conteudo").and_then(Value::as_str).unwrap_or("");
        if conteudo.len() > MAX_BYTES {
            return Err(ErroFerramenta::falhou("conteúdo grande demais"));
        }
        if let Some(pai) = p.parent() {
            std::fs::create_dir_all(pai).map_err(io)?;
        }
        if p.is_dir() {
            return Err(ErroFerramenta::falhou("já existe uma pasta com esse nome"));
        }
        let existia = p.exists();
        let antes = existia.then(|| std::fs::read_to_string(&p).ok()).flatten();
        crate::pontos::guardar_antes(&ctx.id_execucao, &raiz, &p);
        std::fs::write(&p, conteudo).map_err(io)?;
        let rel = relativo_a(&raiz, &p);
        let diff = crate::diff::unificado(&rel, antes.as_deref(), conteudo);
        let saida = Saida::texto(format!(
            "{} {rel} ({} bytes)",
            if existia { "Substituí" } else { "Criei" },
            conteudo.len()
        ))
        .com_dados(
            json!({"caminho": rel, "bytes": conteudo.len(), "novo": !existia, "diff": diff}),
        );
        let saida = crate::lsp::anexar_nota(saida, &raiz, std::slice::from_ref(&p)).await;
        Ok(crate::previa::anexar_nota(saida, ctx).await)
    }
}

/// O texto depois de `arquivos.editar`, e quantas trocas.
fn editado(texto: &str, a: &Value) -> Result<(String, usize), ErroFerramenta> {
    let antigo = a["antigo"].as_str().unwrap_or("");
    let novo = a["novo"].as_str().unwrap_or("");
    let todas = a.get("todas").and_then(Value::as_bool).unwrap_or(false);
    if antigo.is_empty() {
        return Err(ErroFerramenta::ArgumentosInvalidos(
            "falta o trecho antigo".into(),
        ));
    }
    let n = texto.matches(antigo).count();
    if n == 0 {
        return Err(ErroFerramenta::falhou(
            "o trecho antigo não aparece no arquivo (confira espaços e quebras de linha)",
        ));
    }
    if n > 1 && !todas {
        return Err(ErroFerramenta::falhou(format!(
            "o trecho aparece {n} vezes; inclua mais contexto ou use todas = true"
        )));
    }
    Ok(if todas {
        (texto.replace(antigo, novo), n)
    } else {
        (texto.replacen(antigo, novo, 1), 1)
    })
}

/// O diff que uma chamada de `arquivos.escrever` ou `arquivos.editar` faria, sem gravar
/// nada (F25.1l): o cartão de aprovação mostra isto. `None` para outras ferramentas ou
/// quando a chamada falharia.
pub fn previa(nome: &str, a: &Value, ctx: &Contexto) -> Option<String> {
    let raiz = raiz(ctx).ok()?;
    let p = resolver(&raiz, caminho_arg(a)).ok()?;
    if p == raiz || p.is_dir() {
        return None;
    }
    let rel = relativo_a(&raiz, &p);
    let antes = std::fs::read_to_string(&p).ok();
    match nome {
        "arquivos.escrever" => {
            let c = a.get("conteudo")?.as_str()?;
            Some(crate::diff::unificado(&rel, antes.as_deref(), c))
        }
        "arquivos.editar" => {
            let antes = antes?;
            let (depois, _) = editado(&antes, a).ok()?;
            Some(crate::diff::unificado(&rel, Some(&antes), &depois))
        }
        _ => None,
    }
}

ferramenta!(
    Editar,
    "arquivos.editar",
    "Troca um trecho exato de um arquivo por outro. O trecho precisa aparecer uma vez só, \
     a não ser que todas = true.",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string"},
            "antigo": {"type": "string", "minLength": 1},
            "novo": {"type": "string"},
            "todas": {"type": "boolean"}
        },
        "required": ["caminho", "antigo", "novo"],
        "additionalProperties": false
    }),
    Efeito::EscritaLocal
);

#[async_trait]
impl Ferramenta for Editar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz(ctx)?;
        let p = resolver(&raiz, caminho_arg(&a))?;
        let texto = std::fs::read_to_string(&p).map_err(io)?;
        let (resultado, trocas) = editado(&texto, &a)?;
        crate::pontos::guardar_antes(&ctx.id_execucao, &raiz, &p);
        std::fs::write(&p, &resultado).map_err(io)?;
        let rel = relativo_a(&raiz, &p);
        let diff = crate::diff::unificado(&rel, Some(&texto), &resultado);
        let saida = Saida::texto(format!("Editei {rel}: {trocas} troca(s).")).com_dados(json!({
            "caminho": rel,
            "trocas": trocas,
            "antigo": a["antigo"],
            "novo": a["novo"],
            "diff": diff,
        }));
        let saida = crate::lsp::anexar_nota(saida, &raiz, std::slice::from_ref(&p)).await;
        Ok(crate::previa::anexar_nota(saida, ctx).await)
    }
}

ferramenta!(
    Procurar,
    "arquivos.procurar",
    "Procura um texto (ou expressão regular) nos arquivos do espaço de trabalho e devolve \
     caminho:linha: conteúdo.",
    json!({
        "type": "object",
        "properties": {
            "padrao": {"type": "string", "minLength": 1},
            "regex": {"type": "boolean"},
            "caminho": {"type": "string"}
        },
        "required": ["padrao"],
        "additionalProperties": false
    }),
    Efeito::Leitura
);

#[async_trait]
impl Ferramenta for Procurar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz(ctx)?;
        let base = resolver(&raiz, caminho_arg(&a))?;
        let padrao = a["padrao"].as_str().unwrap_or("");
        let re = if a.get("regex").and_then(Value::as_bool).unwrap_or(false) {
            regex::Regex::new(padrao)
        } else {
            regex::Regex::new(&regex::escape(padrao))
        }
        .map_err(|e| ErroFerramenta::ArgumentosInvalidos(format!("regex inválida: {e}")))?;
        let mut achados = Vec::new();
        'fora: for e in walkdir::WalkDir::new(&base)
            .follow_links(false)
            .sort_by_file_name()
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file())
        {
            if e.metadata()
                .map(|m| m.len() as usize > MAX_BYTES)
                .unwrap_or(true)
            {
                continue;
            }
            let Ok(texto) = std::fs::read_to_string(e.path()) else {
                continue;
            };
            for (i, linha) in texto.lines().enumerate() {
                if re.is_match(linha) {
                    let l: String = linha.chars().take(300).collect();
                    achados.push(format!("{}:{}: {l}", relativo_a(&raiz, e.path()), i + 1));
                    if achados.len() >= MAX_ACHADOS {
                        break 'fora;
                    }
                }
            }
        }
        let n = achados.len();
        let texto = if achados.is_empty() {
            "nada encontrado".to_string()
        } else {
            achados.join("\n")
        };
        Ok(Saida::texto(texto).com_dados(json!({"achados": n})))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Registro;

    fn ctx(d: &tempfile::TempDir) -> Contexto {
        Contexto {
            pasta_trabalho: Some(d.path().join("exec-1")),
            ..Default::default()
        }
    }

    fn reg() -> Registro {
        let mut r = Registro::novo();
        for f in todas() {
            r.registrar_arc(f).unwrap();
        }
        r
    }

    #[tokio::test]
    async fn escreve_le_edita_procura_lista() {
        let d = tempfile::tempdir().unwrap();
        let c = ctx(&d);
        let r = reg();
        r.chamar(
            "arquivos.escrever",
            json!({"caminho": "notas/a.txt", "conteudo": "olá\nmundo\n"}),
            &c,
        )
        .await
        .unwrap();
        let s = r
            .chamar("arquivos.ler", json!({"caminho": "notas/a.txt"}), &c)
            .await
            .unwrap();
        assert_eq!(s.partes[0], crate::Parte::texto("olá\nmundo\n"));
        r.chamar(
            "arquivos.editar",
            json!({"caminho": "notas/a.txt", "antigo": "mundo", "novo": "zylos"}),
            &c,
        )
        .await
        .unwrap();
        let s = r
            .chamar("arquivos.procurar", json!({"padrao": "zylos"}), &c)
            .await
            .unwrap();
        assert_eq!(s.partes[0], crate::Parte::texto("notas/a.txt:2: zylos"));
        let s = r
            .chamar("arquivos.listar", json!({"recursivo": true}), &c)
            .await
            .unwrap();
        let t = match &s.partes[0] {
            crate::Parte::Texto { texto } => texto.clone(),
            _ => unreachable!(),
        };
        assert!(t.contains("notas/\n"), "{t}");
        assert!(t.contains("notas/a.txt"), "{t}");
    }

    #[tokio::test]
    async fn editar_ambiguo_falha() {
        let d = tempfile::tempdir().unwrap();
        let c = ctx(&d);
        let r = reg();
        r.chamar(
            "arquivos.escrever",
            json!({"caminho": "b.txt", "conteudo": "x x"}),
            &c,
        )
        .await
        .unwrap();
        let e = r
            .chamar(
                "arquivos.editar",
                json!({"caminho": "b.txt", "antigo": "x", "novo": "y"}),
                &c,
            )
            .await
            .unwrap_err();
        assert!(e.to_string().contains("2 vezes"));
    }

    #[tokio::test]
    async fn fugas_sao_recusadas() {
        let d = tempfile::tempdir().unwrap();
        let c = ctx(&d);
        let r = reg();
        for caminho in [
            "../fora.txt",
            "a/../../fora.txt",
            "/etc/passwd",
            "\\\\servidor\\x",
            "C:\\Windows\\x",
            "CON",
            "nul.txt",
            "a:b",
            // B10 (rodada 2): não pode virar uma pasta "~" dentro do espaço.
            "~/.bashrc",
            "~",
            "~ana/notas.txt",
            "$HOME/.bashrc",
            "${HOME}/x",
            "%USERPROFILE%/x",
        ] {
            let e = r
                .chamar(
                    "arquivos.escrever",
                    json!({"caminho": caminho, "conteudo": "x"}),
                    &c,
                )
                .await
                .unwrap_err();
            assert!(
                matches!(e, ErroFerramenta::ArgumentosInvalidos(_)),
                "{caminho}: {e:?}"
            );
        }
        assert!(!d.path().join("fora.txt").exists());
        assert!(!d.path().join("exec-1").join("~").exists());
        let e = r
            .chamar(
                "arquivos.editar",
                json!({"caminho": "~/.bashrc", "antigo": "a", "novo": "b"}),
                &c,
            )
            .await
            .unwrap_err();
        assert!(e.to_string().contains("pasta pessoal"), "{e}");
        // Nome que só começa com ~ (arquivo de trava do Office) continua valendo.
        r.chamar(
            "arquivos.escrever",
            json!({"caminho": "~$relatorio.docx", "conteudo": "x"}),
            &c,
        )
        .await
        .unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn link_para_fora_e_recusado() {
        let d = tempfile::tempdir().unwrap();
        let fora = tempfile::tempdir().unwrap();
        std::fs::write(fora.path().join("segredo"), "x").unwrap();
        let c = ctx(&d);
        std::fs::create_dir_all(d.path().join("exec-1")).unwrap();
        std::os::unix::fs::symlink(fora.path(), d.path().join("exec-1/atalho")).unwrap();
        let e = reg()
            .chamar("arquivos.ler", json!({"caminho": "atalho/segredo"}), &c)
            .await
            .unwrap_err();
        assert!(matches!(e, ErroFerramenta::ArgumentosInvalidos(_)), "{e:?}");
    }

    #[tokio::test]
    async fn sem_espaco_falha_claro() {
        let e = reg()
            .chamar("arquivos.listar", json!({}), &Contexto::default())
            .await
            .unwrap_err();
        assert!(e.to_string().contains("espaço de trabalho"));
    }
}
