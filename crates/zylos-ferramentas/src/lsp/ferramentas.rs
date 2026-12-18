//! Ferramentas de código apoiadas em LSP: diagnósticos, definição e referências.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::{
    arquivos::{raiz, resolver},
    lsp::{cliente::Severidade, posicao, servidores, ClienteLsp, Diagnostico},
    Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida,
};

const MAX_DIAGNOSTICOS: usize = 60;
const MAX_REFERENCIAS: usize = 200;
const MAX_LINHAS_NOTA: usize = 20;
const LINHA_MAXIMO: usize = 200;

fn severidade_texto(s: Severidade) -> &'static str {
    match s {
        Severidade::Erro => "erro",
        Severidade::Aviso => "aviso",
        Severidade::Info => "info",
        Severidade::Dica => "dica",
    }
}

/// Uma linha por diagnóstico: `caminho:linha:col severidade[código]: mensagem (fonte)`.
fn formatar(rel: &str, d: &Diagnostico) -> String {
    let mensagem = d.mensagem.lines().next().unwrap_or("");
    let codigo = d
        .codigo
        .as_deref()
        .map(|c| format!("[{c}]"))
        .unwrap_or_default();
    let fonte = d
        .fonte
        .as_deref()
        .map(|f| format!(" ({f})"))
        .unwrap_or_default();
    format!(
        "{}:{}:{} {}{}: {}{}",
        rel,
        d.linha,
        d.coluna,
        severidade_texto(d.severidade),
        codigo,
        mensagem,
        fonte
    )
}

/// Caminho relativo ao espaço com `/`, ou marcado como fora do espaço.
/// Caminho relativo ao espaço com `/`. O servidor pode devolver o caminho escrito de outro
/// jeito (no Windows: nome curto 8.3, letra do disco minúscula), então tenta também com os
/// dois caminhos resolvidos e, no Windows, sem diferença de maiúsculas.
fn relativo(espaco: &Path, caminho: &Path) -> Option<String> {
    let barra = |p: &Path| p.to_string_lossy().replace('\\', "/");
    if let Ok(rel) = caminho.strip_prefix(espaco) {
        return Some(barra(rel));
    }
    let (e, c) = (
        std::fs::canonicalize(espaco).ok()?,
        std::fs::canonicalize(caminho).ok()?,
    );
    if let Ok(rel) = c.strip_prefix(&e) {
        return Some(barra(rel));
    }
    if cfg!(windows) {
        let (e, c) = (barra(&e).to_lowercase(), barra(&c));
        let base = format!("{}/", e.trim_end_matches('/'));
        if c.to_lowercase().starts_with(&base) {
            return Some(c[base.len()..].to_string());
        }
    }
    None
}

fn local_rel(espaco: &Path, caminho: &Path) -> String {
    match relativo(espaco, caminho) {
        Some(rel) => rel,
        None => format!(
            "(fora do espaço) {}",
            caminho
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        ),
    }
}

/// Extrai posições 0-based de null, Location, Location[] e LocationLink[].
fn locais(v: &Value) -> Vec<(PathBuf, u32, u32)> {
    let itens: Vec<Value> = match v {
        Value::Null => vec![],
        Value::Array(a) => a.clone(),
        outro => vec![outro.clone()],
    };
    let mut saida = Vec::new();
    for item in itens {
        let (uri, inicio) = if let Some(uri) = item.get("uri").and_then(|u| u.as_str()) {
            match item.get("range").and_then(|r| r.get("start")) {
                Some(p) => (uri, p.clone()),
                None => continue,
            }
        } else if let Some(uri) = item.get("targetUri").and_then(|u| u.as_str()) {
            let alvo = item
                .get("targetSelectionRange")
                .or_else(|| item.get("targetRange"))
                .and_then(|r| r.get("start"));
            match alvo {
                Some(p) => (uri, p.clone()),
                None => continue,
            }
        } else {
            continue;
        };
        let caminho = match url::Url::parse(uri)
            .ok()
            .and_then(|u| u.to_file_path().ok())
        {
            Some(p) => p,
            None => continue,
        };
        let linha = inicio.get("line").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let coluna = inicio
            .get("character")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;
        saida.push((caminho, linha, coluna));
    }
    saida
}

/// Maior arquivo que as ferramentas do LSP leem (4 MiB): um caminho que aponta para um
/// binário ou um arquivo enorme não pode encher a memória do agente.
const LIMITE_LEITURA: u64 = 4 * 1024 * 1024;

/// Lê o arquivo como texto, recusando o que passa de [`LIMITE_LEITURA`].
async fn ler_limitado(caminho: &Path) -> std::io::Result<String> {
    let tamanho = tokio::fs::metadata(caminho).await?.len();
    if tamanho > LIMITE_LEITURA {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("arquivo grande demais ({tamanho} bytes; o limite é {LIMITE_LEITURA})"),
        ));
    }
    // Lê com teto também: o arquivo pode crescer entre o metadata e a leitura.
    use tokio::io::AsyncReadExt;
    let mut bytes = Vec::new();
    tokio::fs::File::open(caminho)
        .await?
        .take(LIMITE_LEITURA + 1)
        .read_to_end(&mut bytes)
        .await?;
    if bytes.len() as u64 > LIMITE_LEITURA {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("arquivo grande demais (o limite é {LIMITE_LEITURA} bytes)"),
        ));
    }
    String::from_utf8(bytes).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

/// Formata uma posição `{local}:{linha}:{col} | {texto da linha}` com o texto já lido.
fn formatar_local_com_texto(
    espaco: &Path,
    caminho: &Path,
    texto: Option<&str>,
    linha: u32,
    col: u32,
) -> String {
    let local = local_rel(espaco, caminho);
    let texto_linha = texto.map(|t| {
        let linha_txt = posicao::linha_de(t, linha);
        let col_char = posicao::utf16_para_char(linha_txt, col) as usize;
        let trecho: String = linha_txt
            .chars()
            .skip(col_char)
            .take(LINHA_MAXIMO)
            .collect();
        trecho.trim().to_string()
    });
    match texto_linha {
        Some(t) if !t.is_empty() => format!("{}:{}:{} | {}", local, linha + 1, col + 1, t),
        _ => format!("{}:{}:{}", local, linha + 1, col + 1),
    }
}

/// [`formatar_local_com_texto`] lendo o arquivo (com limite).
async fn formatar_local(espaco: &Path, caminho: &Path, linha: u32, col: u32) -> String {
    let texto = ler_limitado(caminho).await.ok();
    formatar_local_com_texto(espaco, caminho, texto.as_deref(), linha, col)
}

fn caminho_do_argumento(raiz_proj: &Path, a: &Value) -> Result<PathBuf, ErroFerramenta> {
    let bruto = a.get("caminho").and_then(|v| v.as_str()).ok_or_else(|| {
        ErroFerramenta::ArgumentosInvalidos("campo 'caminho' é obrigatório".into())
    })?;
    resolver(raiz_proj, bruto)
}

fn inteiro(a: &Value, campo: &str, minimo: u32) -> Result<u32, ErroFerramenta> {
    let v = a.get(campo).and_then(|v| v.as_u64()).ok_or_else(|| {
        ErroFerramenta::ArgumentosInvalidos(format!("campo '{campo}' deve ser inteiro"))
    })?;
    let v = u32::try_from(v).map_err(|_| {
        ErroFerramenta::ArgumentosInvalidos(format!("campo '{campo}' grande demais"))
    })?;
    if v < minimo {
        return Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "campo '{campo}' deve ser ≥ {minimo}"
        )));
    }
    Ok(v)
}

// ---------------------------------------------------------------------------
// codigo.diagnosticos
// ---------------------------------------------------------------------------

pub struct Diagnosticos {
    perfil: Perfil,
}

impl Default for Diagnosticos {
    fn default() -> Self {
        let mut perfil = Perfil::novo(
            "codigo.diagnosticos",
            "Obtém erros e avisos do servidor de linguagem para um arquivo.",
            json!({
                "type": "object",
                "properties": {
                    "caminho": {"type": "string", "description": "Caminho do arquivo relativo ao espaço."},
                    "espera_s": {"type": "integer", "minimum": 1, "maximum": 120, "description": "Segundos esperando os diagnósticos."}
                },
                "required": ["caminho"],
                "additionalProperties": false
            }),
            Efeito::Leitura,
        );
        perfil.tempo_limite = Duration::from_secs(120);
        Self { perfil }
    }
}

#[async_trait]
impl Ferramenta for Diagnosticos {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz_proj = raiz(ctx)?;
        let caminho = caminho_do_argumento(&raiz_proj, &a)?;
        let espera_s = a
            .get("espera_s")
            .and_then(|v| v.as_u64())
            .unwrap_or(30)
            .clamp(1, 120);
        let texto = ler_limitado(&caminho).await.map_err(|e| {
            ErroFerramenta::falhou(format!("falha ao ler {}: {e}", caminho.display()))
        })?;
        let (cliente, _servidor) = servidores::cliente_para(&raiz_proj, &caminho)
            .await
            .map_err(ErroFerramenta::falhou)?;
        let rel = local_rel(&raiz_proj, &caminho);
        let id = _servidor.id_linguagem;
        let lista = cliente
            .diagnosticos(
                &caminho,
                &texto,
                id,
                Duration::from_secs(espera_s),
                Duration::from_secs(2),
            )
            .await
            .map_err(ErroFerramenta::falhou)?;
        if lista.is_empty() {
            return Ok(Saida::texto(format!("Nenhum erro ou aviso em {rel}.")));
        }
        let total = lista.len();
        let mut linhas: Vec<String> = lista
            .iter()
            .take(MAX_DIAGNOSTICOS)
            .map(|d| formatar(&rel, d))
            .collect();
        if total > MAX_DIAGNOSTICOS {
            linhas.push(format!("... e mais {}", total - MAX_DIAGNOSTICOS));
        }
        Ok(Saida::texto(linhas.join("\n")).com_dados(json!(lista)))
    }
}

// ---------------------------------------------------------------------------
// codigo.definicao
// ---------------------------------------------------------------------------

pub struct Definicao {
    perfil: Perfil,
}

impl Default for Definicao {
    fn default() -> Self {
        let mut perfil = Perfil::novo(
            "codigo.definicao",
            "Vai à definição do símbolo em uma posição do arquivo.",
            json!({
                "type": "object",
                "properties": {
                    "caminho": {"type": "string", "description": "Caminho do arquivo relativo ao espaço."},
                    "linha": {"type": "integer", "minimum": 1, "description": "Linha 1-based."},
                    "coluna": {"type": "integer", "minimum": 1, "description": "Coluna 1-based, em caracteres."}
                },
                "required": ["caminho", "linha", "coluna"],
                "additionalProperties": false
            }),
            Efeito::Leitura,
        );
        perfil.tempo_limite = Duration::from_secs(120);
        Self { perfil }
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "repassa cliente, documento, método, parâmetros e posição do LSP"
)]
async fn pedir_posicoes(
    cliente: &Arc<ClienteLsp>,
    caminho: &Path,
    texto: &str,
    id: &str,
    metodo: &str,
    params_extra: Value,
    linha_1: u32,
    coluna_1: u32,
) -> Result<Value, ErroFerramenta> {
    // O servidor precisa do texto atual do disco antes de responder sobre posições.
    cliente
        .sincronizar(caminho, texto, id)
        .await
        .map_err(ErroFerramenta::falhou)?;
    let linha_0 = linha_1.saturating_sub(1);
    let linha_txt = posicao::linha_de(texto, linha_0);
    let col = posicao::char_para_utf16(linha_txt, coluna_1.saturating_sub(1));
    let uri = url::Url::from_file_path(caminho)
        .map_err(|_| ErroFerramenta::falhou("caminho inválido para URI"))?
        .to_string();
    let mut params = json!({
        "textDocument": {"uri": uri},
        "position": {"line": linha_0, "character": col}
    });
    if let Value::Object(extra) = params_extra {
        if let Value::Object(base) = &mut params {
            base.extend(extra);
        }
    }
    cliente
        .pedir(metodo, params, Duration::from_secs(60))
        .await
        .map_err(ErroFerramenta::falhou)
}

#[async_trait]
impl Ferramenta for Definicao {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz_proj = raiz(ctx)?;
        let caminho = caminho_do_argumento(&raiz_proj, &a)?;
        let linha = inteiro(&a, "linha", 1)?;
        let coluna = inteiro(&a, "coluna", 1)?;
        let texto = ler_limitado(&caminho).await.map_err(|e| {
            ErroFerramenta::falhou(format!("falha ao ler {}: {e}", caminho.display()))
        })?;
        let (cliente, servidor) = servidores::cliente_para(&raiz_proj, &caminho)
            .await
            .map_err(ErroFerramenta::falhou)?;
        let resposta = pedir_posicoes(
            &cliente,
            &caminho,
            &texto,
            servidor.id_linguagem,
            "textDocument/definition",
            json!({}),
            linha,
            coluna,
        )
        .await?;
        let achados = locais(&resposta);
        if achados.is_empty() {
            return Ok(Saida::texto("Nenhuma definição encontrada."));
        }
        let mut linhas = Vec::new();
        for (destino, l, c) in achados {
            linhas.push(formatar_local(&raiz_proj, &destino, l, c).await);
        }
        Ok(Saida::texto(linhas.join("\n")))
    }
}

// ---------------------------------------------------------------------------
// codigo.referencias
// ---------------------------------------------------------------------------

pub struct Referencias {
    perfil: Perfil,
}

impl Default for Referencias {
    fn default() -> Self {
        let mut perfil = Perfil::novo(
            "codigo.referencias",
            "Encontra referências ao símbolo em uma posição do arquivo.",
            json!({
                "type": "object",
                "properties": {
                    "caminho": {"type": "string", "description": "Caminho do arquivo relativo ao espaço."},
                    "linha": {"type": "integer", "minimum": 1, "description": "Linha 1-based."},
                    "coluna": {"type": "integer", "minimum": 1, "description": "Coluna 1-based, em caracteres."},
                    "incluir_declaracao": {"type": "boolean", "description": "Incluir a declaração (padrão true)."}
                },
                "required": ["caminho", "linha", "coluna"],
                "additionalProperties": false
            }),
            Efeito::Leitura,
        );
        perfil.tempo_limite = Duration::from_secs(120);
        Self { perfil }
    }
}

#[async_trait]
impl Ferramenta for Referencias {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz_proj = raiz(ctx)?;
        let caminho = caminho_do_argumento(&raiz_proj, &a)?;
        let linha = inteiro(&a, "linha", 1)?;
        let coluna = inteiro(&a, "coluna", 1)?;
        let incluir = a
            .get("incluir_declaracao")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let texto = ler_limitado(&caminho).await.map_err(|e| {
            ErroFerramenta::falhou(format!("falha ao ler {}: {e}", caminho.display()))
        })?;
        let (cliente, servidor) = servidores::cliente_para(&raiz_proj, &caminho)
            .await
            .map_err(ErroFerramenta::falhou)?;
        let resposta = pedir_posicoes(
            &cliente,
            &caminho,
            &texto,
            servidor.id_linguagem,
            "textDocument/references",
            json!({"context": {"includeDeclaration": incluir}}),
            linha,
            coluna,
        )
        .await?;
        let mut achados = locais(&resposta);
        if achados.is_empty() {
            return Ok(Saida::texto("Nenhuma referência encontrada."));
        }
        achados.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        let total = achados.len();
        let mut linhas = Vec::new();
        // Cada arquivo é lido uma vez só, mesmo com muitas referências nele.
        let mut lidos: std::collections::HashMap<PathBuf, Option<String>> =
            std::collections::HashMap::new();
        for (destino, l, c) in achados.iter().take(MAX_REFERENCIAS) {
            if !lidos.contains_key(destino) {
                let texto = ler_limitado(destino).await.ok();
                lidos.insert(destino.clone(), texto);
            }
            let texto = lidos.get(destino).and_then(|t| t.as_deref());
            linhas.push(formatar_local_com_texto(&raiz_proj, destino, texto, *l, *c));
        }
        if total > MAX_REFERENCIAS {
            linhas.push(format!("... e mais {}", total - MAX_REFERENCIAS));
        }
        Ok(Saida::texto(linhas.join("\n")))
    }
}

pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Diagnosticos::default()),
        Arc::new(Definicao::default()),
        Arc::new(Referencias::default()),
    ]
}

/// Nota pós-edição: erros que os servidores viram nos arquivos alterados.
pub async fn nota_pos_edicao(espaco: &Path, arquivos: &[PathBuf]) -> Option<String> {
    let espera_s: u64 = std::env::var("ZYLOS_LSP_ESPERA_EDICAO_S")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20);
    let espera = Duration::from_secs(espera_s.clamp(1, 120));
    let mut linhas: Vec<String> = Vec::new();
    for arquivo in arquivos {
        if linhas.len() >= MAX_LINHAS_NOTA {
            break;
        }
        let ext = arquivo
            .extension()
            .map(|e| e.to_string_lossy().to_string())
            .unwrap_or_default();
        let Some(servidor) = servidores::servidor_para(&ext) else {
            continue;
        };
        // Sem marcador de projeto (Cargo.toml, package.json...) o servidor não tem o que
        // analisar: não vale subir um processo nem esperar.
        if !tem_marcador(espaco, arquivo, servidor.marcadores) {
            continue;
        }
        let cliente = servidores::cliente_para(espaco, arquivo)
            .await
            .ok()
            .map(|(c, _)| c);
        let Some(cliente) = cliente else { continue };
        if let Ok(texto) = ler_limitado(arquivo).await {
            if let Ok(lista) = cliente
                .diagnosticos(
                    arquivo,
                    &texto,
                    servidor.id_linguagem,
                    espera,
                    Duration::from_secs(2),
                )
                .await
            {
                for d in lista {
                    if d.severidade != Severidade::Erro {
                        continue;
                    }
                    if linhas.len() >= MAX_LINHAS_NOTA {
                        break;
                    }
                    let rel = local_rel(espaco, arquivo);
                    linhas.push(formatar(&rel, &d));
                }
            }
        }
    }
    if linhas.is_empty() {
        None
    } else {
        Some(format!(
            "\n\nErros que o servidor de linguagem viu depois desta edição (corrija antes de seguir):\n{}",
            linhas.join("\n")
        ))
    }
}

/// Algum marcador do projeto entre a pasta do arquivo e o espaço (inclusive)?
fn tem_marcador(espaco: &Path, arquivo: &Path, marcadores: &[&str]) -> bool {
    let mut atual = arquivo.parent();
    while let Some(p) = atual {
        if !p.starts_with(espaco) {
            return false;
        }
        if marcadores.iter().any(|m| p.join(m).is_file()) {
            return true;
        }
        if p == espaco {
            return false;
        }
        atual = p.parent();
    }
    false
}

/// Junta à saída de uma ferramenta que grava arquivos os erros que o servidor de linguagem
/// viu depois da gravação (37.18). `ZYLOS_LSP_APOS_EDITAR=desligado` desliga só isto.
pub async fn anexar_nota(mut saida: Saida, espaco: &Path, arquivos: &[PathBuf]) -> Saida {
    let desligado = std::env::var("ZYLOS_LSP_APOS_EDITAR")
        .map(|v| {
            matches!(
                v.to_ascii_lowercase().as_str(),
                "desligado" | "0" | "nao" | "não" | "off"
            )
        })
        .unwrap_or(false);
    if desligado {
        return saida;
    }
    if let Some(nota) = nota_pos_edicao(espaco, arquivos).await {
        saida
            .partes
            .push(zylos_pensar::conversa::Parte::texto(nota));
    }
    saida
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn ler_limitado_recusa_arquivo_grande() {
        let pasta = std::env::temp_dir().join(format!("zylos-lsp-ler-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).expect("pasta");
        let pequeno = pasta.join("p.txt");
        std::fs::write(&pequeno, "oi").expect("pequeno");
        assert_eq!(ler_limitado(&pequeno).await.expect("lê"), "oi");
        let grande = pasta.join("g.bin");
        let f = std::fs::File::create(&grande).expect("grande");
        f.set_len(LIMITE_LEITURA + 1).expect("tamanho");
        let erro = ler_limitado(&grande).await.expect_err("recusa");
        assert_eq!(erro.kind(), std::io::ErrorKind::InvalidData);
        let _ = std::fs::remove_dir_all(&pasta);
    }
    use std::ops::Not;

    fn diag(sev: Severidade, msg: &str, codigo: Option<&str>, fonte: Option<&str>) -> Diagnostico {
        Diagnostico {
            linha: 12,
            coluna: 5,
            severidade: sev,
            mensagem: msg.into(),
            codigo: codigo.map(String::from),
            fonte: fonte.map(String::from),
        }
    }

    #[test]
    fn formatacao_com_e_sem_codigo_fonte() {
        let d = diag(
            Severidade::Erro,
            "tipo incompatível\nlinha 2",
            Some("E0308"),
            Some("rustc"),
        );
        assert_eq!(
            formatar("a.rs", &d),
            "a.rs:12:5 erro[E0308]: tipo incompatível (rustc)"
        );
        let d = diag(Severidade::Aviso, "variável não usada", None, None);
        assert_eq!(formatar("a.rs", &d), "a.rs:12:5 aviso: variável não usada");
    }

    #[test]
    fn chave_uri_igual_para_grafias_diferentes() {
        use crate::lsp::cliente::chave_uri;
        let p = std::env::temp_dir().join("a.rs");
        let u = url::Url::from_file_path(&p).unwrap().to_string();
        assert_eq!(
            chave_uri(&u),
            chave_uri(&u.replace(':', "%3A").replacen("%3A", ":", 1))
        );
        assert_eq!(chave_uri("untitled:x"), "untitled:x");
        #[cfg(windows)]
        assert_eq!(
            chave_uri("file:///c%3A/a/B.rs"),
            chave_uri("file:///C:/a/b.rs")
        );
    }

    #[test]
    fn locais_aceita_todos_formatos() {
        // Caminho absoluto de verdade na plataforma (no Windows, `/p/x.rs` não vira uri `file:`).
        let base = std::env::temp_dir();
        let (x, y) = (base.join("x.rs"), base.join("y.rs"));
        let ux = url::Url::from_file_path(&x).unwrap().to_string();
        let uy = url::Url::from_file_path(&y).unwrap().to_string();
        let loc = json!({"uri": ux, "range": {"start": {"line": 2, "character": 3}, "end": {}}});
        let link = json!({"targetUri": uy, "targetSelectionRange": {"start": {"line": 4, "character": 1}}});
        assert!(locais(&Value::Null).is_empty());
        assert_eq!(locais(&loc), vec![(x.clone(), 2, 3)]);
        assert_eq!(locais(&json!([loc.clone()])), vec![(x, 2, 3)]);
        let r = locais(&json!([link]));
        assert_eq!(r, vec![(y, 4, 1)]);
    }

    #[test]
    fn local_rel_dentro_e_fora() {
        let espaco = Path::new("/esp");
        assert_eq!(
            local_rel(espaco, &PathBuf::from("/esp/src/main.rs")),
            "src/main.rs"
        );
        assert_eq!(
            local_rel(espaco, &PathBuf::from("/outra/lib.rs")),
            "(fora do espaço) lib.rs"
        );
    }

    #[test]
    fn esquemas_validos() {
        for f in todas() {
            let p = f.perfil();
            assert_eq!(p.efeito, Efeito::Leitura);
            assert_eq!(p.esquema.get("additionalProperties"), Some(&json!(false)));
            assert!(p.esquema.get("required").is_some());
            assert!(p
                .esquema
                .get("properties")
                .and_then(|v| v.as_object())
                .unwrap()
                .is_empty()
                .not());
        }
    }
}
