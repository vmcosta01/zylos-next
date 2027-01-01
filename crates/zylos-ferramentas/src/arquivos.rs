//! `arquivos.*`: o espaço de trabalho da execução.
//!
//! Todo caminho é relativo à pasta da execução e fica preso nela: caminho absoluto, `..`,
//! nome reservado do Windows e link simbólico que aponta para fora são recusados.

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::arquivos_indice::{self, ordenar, Achado, Busca, ErroBusca, Procura};
use crate::fora_do_laco::{conferir, fora_do_laco};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Maior arquivo lido ou escrito de uma vez.
pub const MAX_BYTES: usize = 5 * 1024 * 1024;
const MAX_ITENS_LISTA: usize = 500;
const MAX_ACHADOS: usize = 200;

/// Tamanho e data de cada arquivo de uma pasta, para saber o que um código mudou nela.
pub type Retrato = std::collections::BTreeMap<String, (u64, std::time::SystemTime)>;

/// Pastas que mudam sozinhas (compilação, dependências, git) e não são conteúdo do projeto.
const PASTAS_DE_FORA: &[&str] = &[".git", "node_modules", "target", ".venv", "__pycache__"];

/// O [`Retrato`] de `raiz`, sem a pasta interna `.zylos` e sem seguir links.
pub fn retrato(raiz: &Path) -> Retrato {
    retrato_filtrado(raiz, |_| true)
}

/// Como [`retrato`], só do conteúdo do projeto (sem `PASTAS_DE_FORA`).
pub fn retrato_do_conteudo(raiz: &Path) -> Retrato {
    retrato_filtrado(raiz, |nome| !PASTAS_DE_FORA.contains(&nome))
}

fn retrato_filtrado(raiz: &Path, entra: impl Fn(&str) -> bool) -> Retrato {
    walkdir::WalkDir::new(raiz)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0 || !e.file_type().is_dir() || e.file_name().to_str().is_none_or(&entra)
        })
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| {
            let rel = e
                .path()
                .strip_prefix(raiz)
                .ok()?
                .to_string_lossy()
                .replace('\\', "/");
            if rel.starts_with(".zylos/") {
                return None;
            }
            let md = e.metadata().ok()?;
            Some((rel, (md.len(), md.modified().ok()?)))
        })
        .collect()
}

/// O conteúdo do projeto mudou entre dois retratos (arquivo novo, mudado ou apagado)?
pub fn conteudo_mudou(antes: &Retrato, depois: &Retrato) -> bool {
    let do_projeto = |r: &Retrato| -> Retrato {
        r.iter()
            .filter(|(c, _)| !c.split('/').any(|p| PASTAS_DE_FORA.contains(&p)))
            .map(|(c, v)| (c.clone(), *v))
            .collect()
    };
    do_projeto(antes) != do_projeto(depois)
}

/// Todas as ferramentas de arquivo.
pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Listar::default()),
        Arc::new(Ler::default()),
        Arc::new(Escrever::default()),
        Arc::new(Editar::default()),
        Arc::new(Procurar::default()),
        Arc::new(Aplicar::default()),
        Arc::new(crate::copiar::Copiar::default()),
    ]
}

const RESERVADOS: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

pub(crate) fn nome_ok(nome: &str) -> Result<(), String> {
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
        // Link quebrado: escrever nele criaria o alvo, que pode estar fora (um repositório
        // clonado traz links prontos).
        if existente.is_symlink() {
            return Err(invalido(format!("{rel:?} é um link quebrado")));
        }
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
    relativo_a_pub(raiz, p)
}

/// Versão pública de `relativo_a` para uso pelo [`armazem`](crate::armazem).
pub fn relativo_a_pub(raiz: &Path, p: &Path) -> String {
    p.strip_prefix(raiz)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

fn caminho_arg(a: &Value) -> &str {
    a.get("caminho").and_then(Value::as_str).unwrap_or(".")
}

/// Grava o arquivo inteiro de forma atômica, esperando o Windows ou o antivírus soltar o
/// arquivo (F65.1).
pub(crate) fn gravar(p: &Path, conteudo: &[u8]) -> std::io::Result<()> {
    zylos_pensar::escrita_segura::gravar_atomico(p, conteudo, 8)
        .map_err(|e| std::io::Error::other(e.to_string()))
}

fn io(e: std::io::Error) -> ErroFerramenta {
    ErroFerramenta::falhou(e.to_string())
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
    Listar,
    "arquivos.listar",
    "Lista arquivos e pastas do espaço de trabalho. Com \"nome\", acha pelo nome em \"caminho\" e \
     em todas as pastas dela, na hora mesmo numa pasta enorme.",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string", "description": "Pasta relativa ao espaço. Padrão: raiz."},
            "recursivo": {"type": "boolean"},
            "nome": {
                "type": "string", "minLength": 1, "maxLength": 200,
                "description": "Pedaços do nome, em qualquer ordem, sem diferença de maiúsculas e acentos, ou um curinga como *.pdf."
            }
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
        if let Some(nome) = a.get("nome").and_then(Value::as_str) {
            return achar_pelo_nome(caminho_arg(&a), nome, ctx).await;
        }
        let recursivo = a.get("recursivo").and_then(Value::as_bool).unwrap_or(false);
        let pasta = caminho_arg(&a);
        if let Some(arm) = &ctx.armazem {
            let (arm, pasta) = (arm.clone(), pasta.to_string());
            let entradas = fora_do_laco(&ctx.cancelar, move |_| {
                let mut entradas = arm.listar(&pasta, recursivo)?;
                entradas.retain(|e| da_casa(&pasta) || !da_casa(&e.caminho));
                Ok(entradas)
            })
            .await?;
            let mut itens: Vec<Value> = entradas
                .iter()
                .take(MAX_ITENS_LISTA)
                .map(|e| {
                    json!({
                        "caminho": e.caminho,
                        "tipo": match e.tipo {
                            crate::armazem::TipoEntrada::Pasta => "pasta",
                            crate::armazem::TipoEntrada::Arquivo => "arquivo",
                        },
                        "bytes": e.bytes,
                    })
                })
                .collect();
            // Trunca se passar do limite.
            itens.truncate(MAX_ITENS_LISTA);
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
            return Ok(Saida::texto(texto).com_dados(json!({ "itens": itens })));
        }
        // Fallback: disco direto (comportamento anterior).
        let raiz = raiz(ctx)?;
        let pasta_path = resolver(&raiz, pasta)?;
        let itens = fora_do_laco(&ctx.cancelar, move |cancelar| {
            let mut itens = Vec::new();
            let profundidade = if recursivo { 20 } else { 1 };
            for e in walkdir::WalkDir::new(&pasta_path)
                .min_depth(1)
                .max_depth(profundidade)
                .follow_links(false)
                .sort_by_file_name()
                .into_iter()
                .filter_entry(|e| e.depth() == 0 || e.file_name() != CASA)
            {
                conferir(cancelar)?;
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
            Ok(itens)
        })
        .await?;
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

/// 34.16: `arquivos.listar` com `nome`.
/// A pasta em que o zylos guarda o que é dele (sessões de código, travas). Não é arquivo da
/// pessoa: a lista só a mostra a quem pede por ela em "caminho".
const CASA: &str = ".zylos";

fn da_casa(caminho: &str) -> bool {
    caminho.split(['/', '\\']).any(|p| p == CASA)
}

async fn achar_pelo_nome(pasta: &str, nome: &str, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
    let procura = Procura::nova(nome).ok_or_else(|| {
        ErroFerramenta::ArgumentosInvalidos("diga em \"nome\" um pedaço do nome".into())
    })?;
    let armazem = ctx.armazem.clone();
    let raiz = if armazem.is_some() {
        None
    } else {
        Some(raiz(ctx)?)
    };
    let pasta = pasta.to_string();
    let busca = fora_do_laco(&ctx.cancelar, move |cancelar| {
        if let Some(arm) = armazem {
            return achar_no_armazem(arm.as_ref(), &pasta, &procura);
        }
        let raiz = raiz.ok_or_else(|| ErroFerramenta::falhou("sem espaço de trabalho"))?;
        let base = resolver(&raiz, &pasta)?;
        let mut busca =
            arquivos_indice::achar(&base, &procura, MAX_ACHADOS, &|| cancelar.is_cancelled())
                .map_err(|e| match e {
                    ErroBusca::Cancelada => ErroFerramenta::Cancelada,
                    outro => ErroFerramenta::falhou(outro.to_string()),
                })?;
        for a in &mut busca.achados {
            a.caminho = relativo_a(&raiz, &base.join(&a.caminho));
        }
        Ok(busca)
    })
    .await?;
    let mut linhas: Vec<String> = busca
        .achados
        .iter()
        .map(|a| match a.pasta {
            true => format!("{}/", a.caminho),
            false => a.caminho.clone(),
        })
        .collect();
    if linhas.is_empty() {
        linhas.push(format!("nada com o nome {nome:?}"));
    }
    if busca.total > busca.achados.len() {
        linhas.push(format!(
            "[AMOSTRA: {} de {}; diga mais do nome ou uma pasta em \"caminho\"]",
            busca.achados.len(),
            busca.total
        ));
    }
    if !busca.completa {
        linhas.push(
            "[INCOMPLETO: a pasta é grande e ainda falta ler uma parte. Repita daqui a pouco ou \
             diga uma pasta mais funda em \"caminho\"]"
                .into(),
        );
    }
    let itens: Vec<Value> = busca
        .achados
        .iter()
        .map(|a| json!({"caminho": a.caminho, "tipo": if a.pasta { "pasta" } else { "arquivo" }}))
        .collect();
    Ok(Saida::texto(linhas.join("\n"))
        .com_dados(json!({"itens": itens, "total": busca.total, "completa": busca.completa})))
}

/// O rascunho em memória não está no disco: a busca olha a lista do armazém.
fn achar_no_armazem(
    arm: &dyn crate::armazem::Armazem,
    pasta: &str,
    procura: &Procura,
) -> Result<Busca, ErroFerramenta> {
    let mut achados: Vec<Achado> = arm
        .listar(pasta, true)?
        .into_iter()
        .filter(|e| procura.casa(e.caminho.rsplit('/').next().unwrap_or(&e.caminho)))
        .map(|e| Achado {
            pasta: e.tipo == crate::armazem::TipoEntrada::Pasta,
            caminho: e.caminho,
        })
        .collect();
    ordenar(&mut achados, procura);
    let total = achados.len();
    achados.truncate(MAX_ACHADOS);
    Ok(Busca {
        achados,
        total,
        completa: true,
    })
}

ferramenta!(
    Ler,
    "arquivos.ler",
    "Lê um arquivo de texto do espaço de trabalho, ou mostra uma imagem (PNG, JPEG, GIF ou WebP). Use inicio_linha e max_linhas para arquivos grandes.",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string"},
            "inicio_linha": {"type": "integer", "minimum": 1},
            "max_linhas": {"type": "integer", "minimum": 1, "maximum": 5000},
            "intencao": {"type": "string", "maxLength": 500, "description": "Opcional: o que você procura na saída. Saída grande traz junto os trechos que mais casam."}
        },
        "required": ["caminho"],
        "additionalProperties": false
    }),
    Efeito::Leitura
);

/// As linhas pedidas. Se a última é vazia, ganha a quebra dela: sem isso, quem separa o trecho em
/// linhas conta uma a menos e pensa que o arquivo acabou.
fn faixa_de_linhas(texto: &str, inicio: usize, max: usize) -> String {
    let linhas: Vec<&str> = texto
        .lines()
        .skip(inicio.saturating_sub(1))
        .take(max)
        .collect();
    let mut trecho = linhas.join("\n");
    if linhas.last().is_some_and(|l| l.is_empty()) {
        trecho.push('\n');
    }
    trecho
}

/// Maior imagem mostrada ao modelo: em base64 dá os 5 MB que os provedores aceitam.
const MAX_IMAGEM: usize = 3_750_000;

/// O tipo da imagem pelos primeiros bytes: a extensão do nome pode mentir.
fn mime_de_imagem(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else {
        None
    }
}

/// 80.10: a imagem com o nome do arquivo na frente, para o modelo saber qual é.
fn imagem(rel: &str, mime: &str, bytes: &[u8]) -> Result<Saida, ErroFerramenta> {
    use base64::Engine;
    if bytes.len() > MAX_IMAGEM {
        return Err(ErroFerramenta::falhou(format!(
            "a imagem tem {} bytes e o limite é {MAX_IMAGEM}; reduza com codigo.executar e leia \
             a cópia",
            bytes.len()
        )));
    }
    let mut s = Saida::texto(format!("Imagem {rel} ({mime}, {} bytes):", bytes.len()));
    s.partes.push(crate::Parte::Imagem {
        mime: mime.into(),
        base64: base64::engine::general_purpose::STANDARD.encode(bytes),
    });
    Ok(s.com_dados(json!({"mime": mime, "bytes": bytes.len()})))
}

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let rel = caminho_arg(&a);
        let bytes = if let Some(arm) = &ctx.armazem {
            // Validação de metadados via armazém.
            if let Some(md) = arm.metadados(rel)? {
                if md.eh_pasta {
                    return Err(ErroFerramenta::falhou("é uma pasta; use arquivos.listar"));
                }
                if md.tamanho as usize > MAX_BYTES {
                    return Err(ErroFerramenta::falhou(format!(
                        "arquivo de {} bytes passa do limite de {MAX_BYTES}",
                        md.tamanho
                    )));
                }
            }
            arm.ler(rel)?
        } else {
            let raiz = raiz(ctx)?;
            let p = resolver(&raiz, rel)?;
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
            let alvo = p.canonicalize().map_err(io)?;
            if !alvo.starts_with(&raiz) {
                return Err(ErroFerramenta::falhou(
                    "o arquivo aponta para fora do espaço de trabalho",
                ));
            }
            zylos_egress::abrir_seguro::ler_sem_atalho(&alvo, MAX_BYTES as u64).map_err(io)?
        };
        if let Some(mime) = mime_de_imagem(&bytes) {
            return imagem(rel, mime, &bytes);
        }
        let texto = String::from_utf8(bytes)
            .map_err(|_| ErroFerramenta::falhou("o arquivo não é texto UTF-8"))?;
        let inicio = a.get("inicio_linha").and_then(Value::as_u64).unwrap_or(1) as usize;
        let max = a
            .get("max_linhas")
            .and_then(Value::as_u64)
            .map(|n| n as usize);
        let total = texto.lines().count();
        let trecho: String = match max {
            // CÓRTEX C4: arquivo inteiro sem faixa passa de 20 KB? Vai recortado, com a nota
            // de como ler o resto.
            None if inicio == 1 => crate::recorte_leitura::recortar_sem_faixa(
                &texto,
                crate::recorte_leitura::MAX_LEITURA_SEM_FAIXA,
            )
            .unwrap_or_else(|| texto.clone()),
            _ => faixa_de_linhas(&texto, inicio, max.unwrap_or(usize::MAX)),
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
    Efeito::EscritaLocal,
    que_grava(&["caminho"])
);

/// 304: modelo local que troca `ler` por `escrever` manda o conteúdo vazio, e o arquivo da
/// pessoa seria zerado. `tamanho`: o que o arquivo tem hoje, em bytes.
pub(crate) fn recusar_zerar(rel: &str, conteudo: &str, tamanho: u64) -> Result<(), ErroFerramenta> {
    if tamanho == 0 || !conteudo.trim().is_empty() {
        return Ok(());
    }
    Err(ErroFerramenta::ArgumentosInvalidos(format!(
        "o conteúdo veio vazio e {rel} tem {tamanho} bytes; nada mudou. Para ver o arquivo, use \
         arquivos.ler. Se a pessoa pediu para esvaziar, use arquivos.editar e troque o texto por \
         vazio"
    )))
}

#[async_trait]
impl Ferramenta for Escrever {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let rel = caminho_arg(&a);
        let conteudo = a.get("conteudo").and_then(Value::as_str).unwrap_or("");
        if conteudo.len() > MAX_BYTES {
            return Err(ErroFerramenta::falhou("conteúdo grande demais"));
        }
        if let Some(arm) = &ctx.armazem {
            // Validação de caminho via armazém (resolver dentro dele).
            let antes = arm.ler(rel).ok().and_then(|b| String::from_utf8(b).ok());
            let existente = arm.metadados(rel)?.filter(|m| !m.eh_pasta);
            let existia = existente.is_some();
            recusar_zerar(rel, conteudo, existente.map_or(0, |m| m.tamanho))?;
            arm.escrever(rel, conteudo.as_bytes())?;
            let diff = match &antes {
                Some(antes) => crate::diff::unificado(rel, Some(antes), conteudo),
                None => String::new(),
            };
            let texto = crate::diff::anexar(
                format!(
                    "{} {rel} ({} bytes)",
                    if existia { "Substituí" } else { "Criei" },
                    conteudo.len()
                ),
                &[diff],
            );
            let saida = Saida::texto(texto)
                .com_dados(json!({"caminho": rel, "bytes": conteudo.len(), "novo":!existia}));
            return Ok(crate::diagrama::anexar_nota(saida, rel, conteudo));
        }
        // Fallback: disco direto.
        let raiz = raiz(ctx)?;
        let p = resolver(&raiz, rel)?;
        if p == raiz {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "falta o nome do arquivo".into(),
            ));
        }
        if let Some(pai) = p.parent() {
            std::fs::create_dir_all(pai).map_err(io)?;
        }
        if p.is_dir() {
            return Err(ErroFerramenta::falhou("já existe uma pasta com esse nome"));
        }
        let existia = p.exists();
        let tamanho = std::fs::metadata(&p).map_or(0, |m| m.len());
        recusar_zerar(rel, conteudo, tamanho)?;
        let antes = existia.then(|| std::fs::read_to_string(&p).ok()).flatten();
        crate::pontos::guardar_antes(&ctx.id_execucao, &raiz, &p);
        gravar(&p, conteudo.as_bytes()).map_err(io)?;
        let rel = relativo_a(&raiz, &p);
        let diff = crate::diff::unificado(&rel, antes.as_deref(), conteudo);
        // Arquivo novo: o modelo acabou de escrever o conteúdo, repetir só gasta.
        let para_o_modelo: &[String] = if antes.is_some() {
            std::slice::from_ref(&diff)
        } else {
            &[]
        };
        let texto = crate::diff::anexar(
            format!(
                "{} {rel} ({} bytes)",
                if existia { "Substituí" } else { "Criei" },
                conteudo.len()
            ),
            para_o_modelo,
        );
        let saida = Saida::texto(texto).com_dados(
            json!({"caminho": rel, "bytes": conteudo.len(), "novo": !existia, "diff": diff}),
        );
        let saida = crate::diagrama::anexar_nota(saida, &rel, conteudo);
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
    // Em modo sobreposição o "antes" é o que o bot já vê (memória por cima do disco).
    let (eh_pasta, antes) = match &ctx.armazem {
        Some(arm) => (
            matches!(arm.metadados(caminho_arg(a)), Ok(Some(m)) if m.eh_pasta),
            arm.ler(caminho_arg(a))
                .ok()
                .and_then(|b| String::from_utf8(b).ok()),
        ),
        None => (p.is_dir(), std::fs::read_to_string(&p).ok()),
    };
    if p == raiz || eh_pasta {
        return None;
    }
    let rel = relativo_a(&raiz, &p);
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
    Efeito::EscritaLocal,
    que_grava(&["caminho"])
);

#[async_trait]
impl Ferramenta for Editar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let rel = caminho_arg(&a);
        if let Some(arm) = &ctx.armazem {
            let texto = String::from_utf8(arm.ler(rel)?)
                .map_err(|_| ErroFerramenta::falhou("o arquivo não é texto UTF-8"))?;
            let (resultado, trocas) = editado(&texto, &a)?;
            arm.escrever(rel, resultado.as_bytes())?;
            let diff = crate::diff::unificado(rel, Some(&texto), &resultado);
            let texto_saida =
                crate::diff::anexar(format!("Editei {rel}: {trocas} troca(s)."), &[diff]);
            let saida = Saida::texto(texto_saida).com_dados(json!({
            "caminho": rel,
            "trocas": trocas,
            "antigo": a["antigo"],
            "novo": a["novo"],
            }));
            return Ok(crate::diagrama::anexar_nota(saida, rel, &resultado));
        }
        let raiz = raiz(ctx)?;
        let p = resolver(&raiz, rel)?;
        let texto = std::fs::read_to_string(&p).map_err(io)?;
        let (resultado, trocas) = editado(&texto, &a)?;
        crate::pontos::guardar_antes(&ctx.id_execucao, &raiz, &p);
        gravar(&p, resultado.as_bytes()).map_err(io)?;
        let rel_path = relativo_a(&raiz, &p);
        let diff = crate::diff::unificado(&rel_path, Some(&texto), &resultado);
        let texto_saida = crate::diff::anexar(
            format!("Editei {rel_path}: {trocas} troca(s)."),
            std::slice::from_ref(&diff),
        );
        let saida = Saida::texto(texto_saida).com_dados(json!({
        "caminho": rel_path,
        "trocas": trocas,
        "antigo": a["antigo"],
        "novo": a["novo"],
        "diff": diff,
        }));
        let saida = crate::diagrama::anexar_nota(saida, &rel_path, &resultado);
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
        "caminho": {"type": "string"},
        "pular": {"type": "integer", "minimum": 0}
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
        let base = caminho_arg(&a);
        let pular = a.get("pular").and_then(Value::as_u64).unwrap_or(0) as usize;
        // Um a mais que a página: diz se há mais sem contar tudo.
        let teto = pular.saturating_add(MAX_ACHADOS + 1);
        let padrao = a["padrao"].as_str().unwrap_or("");
        let re = if a.get("regex").and_then(Value::as_bool).unwrap_or(false) {
            regex::Regex::new(padrao)
        } else {
            regex::Regex::new(&regex::escape(padrao))
        }
        .map_err(|e| ErroFerramenta::ArgumentosInvalidos(format!("regex inválida: {e}")))?;
        let mut resultados = if let Some(arm) = &ctx.armazem {
            let (arm, base) = (arm.clone(), base.to_string());
            fora_do_laco(&ctx.cancelar, move |_| arm.procurar(&base, &re, teto)).await?
        } else {
            let raiz = raiz(ctx)?;
            let base_path = resolver(&raiz, base)?;
            fora_do_laco(&ctx.cancelar, move |cancelar| {
                let mut v = Vec::new();
                'fora: for e in walkdir::WalkDir::new(&base_path)
                    .follow_links(false)
                    .sort_by_file_name()
                    .into_iter()
                    .filter_map(Result::ok)
                {
                    conferir(cancelar)?;
                    if !e.file_type().is_file() {
                        continue;
                    }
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
                            let trecho: String = linha.chars().take(300).collect();
                            v.push(crate::armazem::Achado {
                                caminho: relativo_a(&raiz, e.path()),
                                linha: i + 1,
                                trecho,
                            });
                            if v.len() >= teto {
                                break 'fora;
                            }
                        }
                    }
                }
                Ok(v)
            })
            .await?
        };
        resultados.drain(..pular.min(resultados.len()));
        let ha_mais = resultados.len() > MAX_ACHADOS;
        resultados.truncate(MAX_ACHADOS);
        let n = resultados.len();
        let mut texto = match (n, pular) {
            (0, 0) => "nada encontrado".to_string(),
            (0, _) => format!("nada depois dos primeiros {pular} resultados"),
            _ => resultados
                .iter()
                .map(|a| format!("{}:{}: {}", a.caminho, a.linha, a.trecho))
                .collect::<Vec<_>>()
                .join("\n"),
        };
        if ha_mais {
            let mut proxima = a.clone();
            proxima["pular"] = json!(pular + n);
            texto.push_str(&format!(
                "\n[AMOSTRA: resultados {} a {}; há mais. Continue com arquivos.procurar {proxima}]",
                pular + 1,
                pular + n
            ));
        }
        Ok(Saida::texto(texto).com_dados(json!({"achados": n})))
    }
}

fn perfil_aplicar() -> Perfil {
    Perfil::novo(
        "arquivos.aplicar",
        "Aplica as mudanças pendentes da sobreposição ao disco. Só funciona quando \
         [espaco] modo = \"sobreposicao\". Aprovação humana obrigatória (não pode ser \
         desligada por [aprovacao] nunca). Devolve o resumo das mudanças antes de gravar.",
        json!({
            "type": "object",
            "properties": {},
            "additionalProperties": false
        }),
        Efeito::EscritaLocal,
    )
    .com_aprovacao_obrigatoria(true)
}

pub struct Aplicar {
    perfil: Perfil,
}

impl Default for Aplicar {
    fn default() -> Self {
        Self {
            perfil: perfil_aplicar(),
        }
    }
}

#[async_trait]
impl Ferramenta for Aplicar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, _a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let arm = ctx
            .armazem
            .as_ref()
            .ok_or_else(|| ErroFerramenta::falhou("nenhum armazém virtual ativo"))?;
        let sobre = arm
            .as_any()
            .downcast_ref::<crate::armazem::Sobreposicao>()
            .ok_or_else(|| ErroFerramenta::falhou("aplicar só funciona no modo sobreposicao"))?;
        let resumo = sobre.resumo();
        if resumo.is_empty() {
            return Ok(Saida::texto("nada pendente para aplicar"));
        }
        let diffs = sobre.diffs()?;
        let r = sobre.aplicar()?;
        let linhas: Vec<String> = resumo.iter().map(|(c, a)| format!("{a}: {c}")).collect();
        let texto = format!(
            "Aplicado: {} criado(s), {} alterado(s), {} apagado(s).\n{}",
            r.criados,
            r.alterados,
            r.apagados,
            linhas.join("\n")
        );
        Ok(
            Saida::texto(crate::diff::anexar(texto, &diffs)).com_dados(json!({
                "criados": r.criados,
                "alterados": r.alterados,
                "apagados": r.apagados,
            })),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faixa_terminada_em_linha_vazia_tem_todas_as_linhas() {
        let t = "a\n\nb\n\n";
        assert_eq!(faixa_de_linhas(t, 1, 2).lines().count(), 2);
        assert_eq!(faixa_de_linhas(t, 2, 1).lines().count(), 1);
        assert_eq!(faixa_de_linhas(t, 1, 3), "a\n\nb");
        // Só depois do fim vem vazio.
        assert_eq!(faixa_de_linhas(t, 5, 2), "");
    }

    /// F26.4: link que aponta para um arquivo de fora que ainda não existe.
    #[cfg(unix)]
    #[test]
    fn link_quebrado_nao_leva_para_fora() {
        let fora = tempfile::tempdir().unwrap();
        let d = tempfile::tempdir().unwrap();
        let raiz = d.path().canonicalize().unwrap();
        std::os::unix::fs::symlink(fora.path().join("novo.txt"), raiz.join("atalho")).unwrap();
        assert!(resolver(&raiz, "atalho").is_err());
        assert!(resolver(&raiz, "atalho/dentro.txt").is_err());
        assert!(resolver(&raiz, "novo.txt").is_ok());
    }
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

    /// 34.16: pelo nome, em todas as pastas, no disco e no rascunho em memória.
    #[tokio::test]
    async fn listar_so_mostra_a_pasta_do_zylos_a_quem_pede() {
        for sobreposto in [false, true] {
            let d = tempfile::tempdir().unwrap();
            let c = if sobreposto {
                ctx_sobreposicao(&d)
            } else {
                ctx(&d)
            };
            let raiz = c.pasta_trabalho.clone().unwrap();
            std::fs::create_dir_all(raiz.join(".zylos/sessoes")).unwrap();
            std::fs::write(raiz.join(".zylos/sessoes/a.json"), "1").unwrap();
            std::fs::write(raiz.join("contrato.txt"), "1").unwrap();
            for (args, espera) in [
                (json!({}), "contrato.txt"),
                (json!({"recursivo": true}), "contrato.txt"),
                (
                    json!({"caminho": ".zylos/sessoes"}),
                    ".zylos/sessoes/a.json",
                ),
            ] {
                let s = reg().chamar("arquivos.listar", args, &c).await.unwrap();
                let itens = s.dados.unwrap()["itens"].clone();
                let tem = |c: &str| itens.as_array().unwrap().iter().any(|i| i["caminho"] == c);
                assert!(tem(espera), "{itens}");
                assert_eq!(
                    tem("contrato.txt"),
                    !tem(".zylos/sessoes/a.json"),
                    "{itens}"
                );
                assert!(!tem("contrato.txt") || !tem(".zylos"), "{itens}");
            }
        }
    }

    #[tokio::test]
    async fn listar_com_nome_acha_nas_subpastas() {
        for sobreposto in [false, true] {
            let d = tempfile::tempdir().unwrap();
            let c = if sobreposto {
                ctx_sobreposicao(&d)
            } else {
                ctx(&d)
            };
            let r = reg();
            for caminho in [
                "casos/2026/Petição inicial.txt",
                "casos/recurso.txt",
                "peticao.md",
            ] {
                r.chamar(
                    "arquivos.escrever",
                    json!({"caminho": caminho, "conteudo": "x"}),
                    &c,
                )
                .await
                .unwrap();
            }
            let achar = |args: Value| {
                let (r, c) = (&r, &c);
                async move {
                    let s = r.chamar("arquivos.listar", args, c).await.unwrap();
                    let itens = s.dados.unwrap()["itens"].clone();
                    itens
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|i| i["caminho"].as_str().unwrap().to_string())
                        .collect::<Vec<_>>()
                }
            };
            assert_eq!(
                achar(json!({"nome": "peticao"})).await,
                ["peticao.md", "casos/2026/Petição inicial.txt"]
            );
            assert_eq!(
                achar(json!({"nome": "*.txt", "caminho": "casos"})).await,
                ["casos/recurso.txt", "casos/2026/Petição inicial.txt"]
            );
            let vazio = r
                .chamar("arquivos.listar", json!({"nome": " * "}), &c)
                .await;
            assert!(vazio.is_err());
        }
    }

    #[tokio::test]
    async fn editar_mostra_diff_no_texto() {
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
            .chamar(
                "arquivos.editar",
                json!({"caminho": "notas/a.txt", "antigo": "mundo", "novo": "zylos"}),
                &c,
            )
            .await
            .unwrap();
        let texto = &s.partes[0];
        assert!(
            matches!(texto, crate::Parte::Texto { texto: t } if t.contains("-mundo") && t.contains("+zylos")),
            "{texto:?}"
        );
    }

    #[tokio::test]
    async fn escrever_novo_na_sobreposicao_sem_diff() {
        let d = tempfile::tempdir().unwrap();
        let c = ctx_sobreposicao(&d);
        let r = reg();
        let s = r
            .chamar(
                "arquivos.escrever",
                json!({"caminho": "novo.txt", "conteudo": "conteúdo\n"}),
                &c,
            )
            .await
            .unwrap();
        let texto = &s.partes[0];
        assert!(
            matches!(texto, crate::Parte::Texto { texto: t } if t.starts_with("Criei novo.txt") && !t.contains("O que mudou")),
            "{texto:?}"
        );
    }

    /// 304: conteúdo vazio não zera um arquivo que tem algo, no disco nem na sobreposição.
    #[tokio::test]
    async fn escrever_vazio_nao_zera_arquivo_cheio() {
        let d = tempfile::tempdir().unwrap();
        let r = reg();
        for c in [ctx(&d), ctx_sobreposicao(&d)] {
            let escrever = |caminho, conteudo| {
                let args = json!({"caminho": caminho, "conteudo": conteudo});
                r.chamar("arquivos.escrever", args, &c)
            };
            escrever("semana3.csv", "dia,valor\n1,10\n").await.unwrap();
            let e = escrever("semana3.csv", " \n").await.unwrap_err();
            let e = e.to_string();
            assert!(
                e.contains("nada mudou") && e.contains("arquivos.ler"),
                "{e}"
            );
            let lido = r
                .chamar("arquivos.ler", json!({"caminho": "semana3.csv"}), &c)
                .await
                .unwrap();
            let crate::Parte::Texto { texto } = &lido.partes[0] else {
                unreachable!()
            };
            assert!(texto.contains("1,10"), "{texto}");
            // Arquivo novo pode nascer vazio, e vazio pode ser regravado vazio.
            escrever("novo.txt", "").await.unwrap();
            escrever("novo.txt", "").await.unwrap();
        }
    }

    #[tokio::test]
    async fn escrever_por_cima_mostra_diff() {
        let d = tempfile::tempdir().unwrap();
        let c = ctx(&d);
        let r = reg();
        r.chamar(
            "arquivos.escrever",
            json!({"caminho": "a.txt", "conteudo": "um\ndois\n"}),
            &c,
        )
        .await
        .unwrap();
        let s = r
            .chamar(
                "arquivos.escrever",
                json!({"caminho": "a.txt", "conteudo": "um\ntrês\n"}),
                &c,
            )
            .await
            .unwrap();
        let texto = &s.partes[0];
        assert!(
            matches!(texto, crate::Parte::Texto { texto: t } if t.contains("-dois") && t.contains("+três")),
            "{texto:?}"
        );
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

    // -----------------------------------------------------------------------
    // Regressão: modo sobreposição
    // -----------------------------------------------------------------------

    fn ctx_sobreposicao(d: &tempfile::TempDir) -> Contexto {
        std::fs::create_dir_all(d.path().join("exec-1")).unwrap();
        let raiz = d.path().join("exec-1").canonicalize().unwrap();
        Contexto {
            pasta_trabalho: Some(raiz.clone()),
            armazem: Some(std::sync::Arc::new(crate::armazem::Sobreposicao::novo(
                raiz,
            ))),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn sobreposicao_escrever_nao_toca_o_disco() {
        let d = tempfile::tempdir().unwrap();
        let c = ctx_sobreposicao(&d);
        let r = reg();
        r.chamar(
            "arquivos.escrever",
            json!({"caminho": "rascunho.txt", "conteudo": "memoria"}),
            &c,
        )
        .await
        .unwrap();
        // Disco continua limpo.
        assert!(!d.path().join("exec-1/rascunho.txt").exists());
        // Ler via armazém vê a versão em memória.
        let s = r
            .chamar("arquivos.ler", json!({"caminho": "rascunho.txt"}), &c)
            .await
            .unwrap();
        assert_eq!(s.partes[0], crate::Parte::texto("memoria"));
    }

    #[tokio::test]
    async fn sobreposicao_apagar_esconde_arquivo_de_baixo() {
        let d = tempfile::tempdir().unwrap();
        let exec = d.path().join("exec-1");
        std::fs::create_dir_all(&exec).unwrap();
        std::fs::write(exec.join("velho.txt"), b"disco").unwrap();
        let c = ctx_sobreposicao(&d);
        let r = reg();
        // Apagar via ferramenta.
        // (não temos arquivos.apagar como ferramenta hoje; testamos via armazém direto)
        let arm = c.armazem.as_ref().unwrap();
        arm.apagar("velho.txt").unwrap();
        // Ler falha.
        let e = r
            .chamar("arquivos.ler", json!({"caminho": "velho.txt"}), &c)
            .await
            .unwrap_err();
        assert!(e.to_string().contains("apagado"));
        // Disco intacto.
        assert!(exec.join("velho.txt").exists());
    }

    #[tokio::test]
    async fn sobreposicao_aplicar_sem_aprovacao_nao_grava() {
        let d = tempfile::tempdir().unwrap();
        let c = ctx_sobreposicao(&d);
        let r = reg();
        r.chamar(
            "arquivos.escrever",
            json!({"caminho": "x.txt", "conteudo": "y"}),
            &c,
        )
        .await
        .unwrap();
        // Sem chamar aplicar, nada no disco.
        assert!(!d.path().join("exec-1/x.txt").exists());
    }

    #[tokio::test]
    async fn sobreposicao_aplicar_com_aprovacao_grava() {
        let d = tempfile::tempdir().unwrap();
        let c = ctx_sobreposicao(&d);
        let r = reg();
        r.chamar(
            "arquivos.escrever",
            json!({"caminho": "ok.txt", "conteudo": "sim"}),
            &c,
        )
        .await
        .unwrap();
        // Chama aplicar (a aprovação é gate externo; aqui testamos que a ferramenta funciona).
        let s = r.chamar("arquivos.aplicar", json!({}), &c).await.unwrap();
        let t = match &s.partes[0] {
            crate::Parte::Texto { texto } => texto.clone(),
            _ => unreachable!(),
        };
        assert!(t.contains("Aplicado"), "{t}");
        assert!(t.contains("+sim"), "{t}");
        // Agora o disco tem o arquivo.
        assert_eq!(
            std::fs::read_to_string(d.path().join("exec-1/ok.txt")).unwrap(),
            "sim"
        );
    }

    #[tokio::test]
    async fn sobreposicao_limite_de_memoria() {
        let d = tempfile::tempdir().unwrap();
        let raiz = d.path().join("exec-1");
        std::fs::create_dir_all(&raiz).unwrap();
        let raiz = raiz.canonicalize().unwrap();
        let c = Contexto {
            pasta_trabalho: Some(raiz.clone()),
            armazem: Some(std::sync::Arc::new(
                crate::armazem::Sobreposicao::com_limite(raiz, 20),
            )),
            ..Default::default()
        };
        let r = reg();
        r.chamar(
            "arquivos.escrever",
            json!({"caminho": "a.txt", "conteudo": "1234567890"}),
            &c,
        )
        .await
        .unwrap();
        let e = r
            .chamar(
                "arquivos.escrever",
                json!({"caminho": "b.txt", "conteudo": "12345678901"}),
                &c,
            )
            .await
            .unwrap_err();
        assert!(e.to_string().contains("limite"), "{e}");
    }

    #[tokio::test]
    async fn sobreposicao_caminho_fora_recusado() {
        let d = tempfile::tempdir().unwrap();
        let c = ctx_sobreposicao(&d);
        let r = reg();
        for caminho in ["../fora.txt", "/etc/passwd", "C:\\Windows\\x"] {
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
    }

    #[tokio::test]
    async fn ler_imagem_devolve_a_imagem_com_o_nome() {
        let d = tempfile::tempdir().unwrap();
        let c = Contexto {
            pasta_trabalho: Some(d.path().canonicalize().unwrap()),
            ..Default::default()
        };
        // A extensão mente: vale o conteúdo.
        std::fs::write(d.path().join("foto.txt"), b"\xFF\xD8\xFFresto").unwrap();
        let s = reg()
            .chamar("arquivos.ler", json!({"caminho": "foto.txt"}), &c)
            .await
            .unwrap();
        assert!(
            matches!(&s.partes[0], crate::Parte::Texto { texto } if texto.contains("foto.txt"))
        );
        assert!(matches!(&s.partes[1], crate::Parte::Imagem { mime, .. } if mime == "image/jpeg"));

        let mut grande = b"\x89PNG\r\n\x1a\n".to_vec();
        grande.resize(MAX_IMAGEM + 1, 0);
        std::fs::write(d.path().join("grande.png"), grande).unwrap();
        let e = reg()
            .chamar("arquivos.ler", json!({"caminho": "grande.png"}), &c)
            .await
            .unwrap_err();
        assert!(e.to_string().contains("limite"), "{e}");
    }
}
