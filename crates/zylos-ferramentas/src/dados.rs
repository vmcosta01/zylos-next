//! Perguntar aos dados (F47.8): `dados.perguntar` roda uma consulta SQL **só de leitura** num
//! arquivo SQLite, CSV ou TSV do espaço de trabalho, mostra a consulta e devolve um painel HTML
//! autocontido para publicar como artefato (42.14).
//!
//! Leitura garantida em três camadas: um único comando, `Statement::readonly()` e a conexão
//! aberta só para leitura com `PRAGMA query_only`.
//!
//! Postgres (`banco`): o endereço com usuário e senha fica numa variável de ambiente
//! `ZYLOS_DADOS_PG_<NOME>` que quem opera define; o agente só passa o nome e nunca vê a senha.
//! A consulta roda numa transação `READ ONLY` com `statement_timeout`, que é sempre desfeita.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use rusqlite::types::{Value as ValorSql, ValueRef};
use rusqlite::{Connection, OpenFlags};
use serde_json::{json, Value};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Maior CSV/TSV carregado na memória.
const MAX_CSV_BYTES: u64 = 50 * 1024 * 1024;
/// Linhas de amostra no gráfico do painel.
const MAX_BARRAS: usize = 30;
/// Uma consulta que passa disto é interrompida (WITH RECURSIVE sem fim, junção gigante).
#[cfg(not(test))]
const TEMPO_LIMITE: std::time::Duration = std::time::Duration::from_secs(20);
#[cfg(test)]
const TEMPO_LIMITE: std::time::Duration = std::time::Duration::from_secs(1);
/// Texto de uma célula acima disto é cortado.
const MAX_CELULA: usize = 1000;

type Resultado = (Vec<String>, Vec<Vec<String>>, bool);

pub struct Perguntar {
    perfil: Perfil,
}

impl Default for Perguntar {
    fn default() -> Self {
        Self::novo()
    }
}

impl Perguntar {
    pub fn novo() -> Self {
        Perguntar {
            perfil: Perfil::novo(
                "dados.perguntar",
                "Responde uma pergunta sobre um arquivo de dados do espaço de trabalho (.sqlite, \
                 .sqlite3, .db, .csv ou .tsv) ou um banco Postgres configurado (`banco`) com UMA \
                 consulta SQL só de leitura que você escreve. CSV/TSV vira a tabela `dados`. \
                 Mostra a consulta e devolve `painel_html` para publicar com \
                 projeto.publicar_artefato.",
                json!({
                    "type": "object",
                    "properties": {
                        "arquivo": {"type": "string", "description": "Caminho relativo ao espaço de trabalho (ou use `banco`)"},
                        "banco": {"type": "string", "pattern": "^[a-z0-9_]{1,32}$", "description": "Nome de um banco Postgres configurado pela variável ZYLOS_DADOS_PG_<NOME> (ou use `arquivo`)"},
                        "pergunta": {"type": "string", "description": "A pergunta da pessoa, em palavras"},
                        "sql": {"type": "string", "description": "Um único SELECT (ou WITH ... SELECT) que responde à pergunta"},
                        "max_linhas": {"type": "integer", "minimum": 1, "maximum": 500, "description": "Padrão 50"}
                    },
                    "required": ["pergunta", "sql"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for Perguntar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let texto = |k: &str| a[k].as_str().unwrap_or_default().trim().to_string();
        let (arquivo, banco, pergunta) = (texto("arquivo"), texto("banco"), texto("pergunta"));
        if arquivo.is_empty() == banco.is_empty() {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "passe `arquivo` ou `banco` (um dos dois)".into(),
            ));
        }
        let max = a["max_linhas"].as_u64().unwrap_or(50).clamp(1, 500) as usize;
        let recusa = |e: String| {
            ErroFerramenta::ArgumentosInvalidos(format!("só consultas de leitura: {e}"))
        };
        let sql = um_so_comando(&texto("sql")).map_err(recusa)?.to_string();
        let (colunas, linhas, cortado) = if banco.is_empty() {
            consultar_no_espaco(ctx, &arquivo, &sql, max).await?
        } else {
            seguro_no_postgres(&sql).map_err(recusa)?;
            let url = endereco_do_banco(&banco).map_err(ErroFerramenta::ArgumentosInvalidos)?;
            tokio::time::timeout(TEMPO_LIMITE * 2, consultar_postgres(&url, &sql, max))
                .await
                .map_err(|_| ErroFerramenta::falhou("o banco não respondeu a tempo"))?
                .map_err(|e| ErroFerramenta::falhou(format!("banco {banco}: {e}")))?
        };
        responder(&pergunta, &sql, max, colunas, linhas, cortado)
    }
}

async fn consultar_no_espaco(
    ctx: &Contexto,
    arquivo: &str,
    sql: &str,
    max: usize,
) -> Result<Resultado, ErroFerramenta> {
    {
        let raiz = crate::arquivos::raiz(ctx)?;
        let caminho = crate::arquivos::resolver(&raiz, arquivo)?;
        if !caminho.is_file() {
            return Err(ErroFerramenta::falhou(format!(
                "arquivo não encontrado: {arquivo}"
            )));
        }
        let sql2 = sql.to_string();
        tokio::task::spawn_blocking(move || consultar_arquivo(&caminho, &sql2, max))
            .await
            .map_err(|e| ErroFerramenta::falhou(format!("a consulta parou: {e}")))?
            .map_err(ErroFerramenta::ArgumentosInvalidos)
    }
}

fn responder(
    pergunta: &str,
    sql: &str,
    max: usize,
    colunas: Vec<String>,
    linhas: Vec<Vec<String>>,
    cortado: bool,
) -> Result<Saida, ErroFerramenta> {
    {
        let mut t = format!("Pergunta: {pergunta}\nConsulta (só leitura):\n```sql\n{sql}\n```\n");
        t.push_str(&tabela_markdown(&colunas, &linhas));
        if cortado {
            t.push_str(&format!("(mais linhas cortadas; mostrando {max})\n"));
        }
        t.push_str(
            "\nPara mostrar como painel, publique `painel_html` com projeto.publicar_artefato.",
        );
        let painel_html = painel(pergunta, sql, &colunas, &linhas);
        Ok(Saida::texto(t).com_dados(json!({
            "consulta": sql,
            "colunas": colunas,
            "linhas": linhas,
            "cortado": cortado,
            "painel_html": painel_html,
        })))
    }
}

/// Prefixo da variável de ambiente com o endereço de um banco Postgres (`postgres://...`).
pub const PREFIXO_PG: &str = "ZYLOS_DADOS_PG_";

/// Nome da variável de um banco: `vendas` → `ZYLOS_DADOS_PG_VENDAS`. Só `[a-z0-9_]`, até 32.
pub fn variavel_do_banco(nome: &str) -> Result<String, String> {
    let ok = !nome.is_empty()
        && nome.len() <= 32
        && nome
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !ok {
        return Err(format!(
            "nome de banco inválido: {nome:?} (use letras minúsculas, números e _)"
        ));
    }
    Ok(format!("{PREFIXO_PG}{}", nome.to_ascii_uppercase()))
}

fn endereco_do_banco(nome: &str) -> Result<String, String> {
    let var = variavel_do_banco(nome)?;
    match std::env::var(&var) {
        Ok(u) if u.starts_with("postgres://") || u.starts_with("postgresql://") => Ok(u),
        Ok(_) => Err(format!("{var} não é um endereço postgres://")),
        Err(_) => Err(format!(
            "o banco {nome:?} não está configurado: quem opera o zylos define {var} com o \
             endereço postgres:// (de preferência um usuário só de leitura)"
        )),
    }
}

/// Roda `sql` numa transação só de leitura, com tempo limite, e desfaz no fim. Usa o protocolo
/// simples do Postgres, em que todo valor chega como texto.
async fn consultar_postgres(url: &str, sql: &str, max: usize) -> Result<Resultado, String> {
    use futures::StreamExt;
    use sqlx::{Column, Connection, Row};
    let mut conn = sqlx::PgConnection::connect(url)
        .await
        .map_err(|e| format!("não conectou: {}", sem_senha(&e.to_string(), url)))?;
    // A sessão inteira fica só de leitura e com tempo limite, não só a transação: mesmo que
    // algo escapasse da transação, o próximo comando continuaria preso às duas regras.
    let inicio = format!(
        "SET SESSION CHARACTERISTICS AS TRANSACTION READ ONLY; SET statement_timeout = {}; BEGIN READ ONLY",
        TEMPO_LIMITE.as_millis()
    );
    sqlx::raw_sql(sqlx::AssertSqlSafe(inicio))
        .execute(&mut conn)
        .await
        .map_err(|e| {
            format!(
                "não abriu a transação de leitura: {}",
                sem_senha(&e.to_string(), url)
            )
        })?;
    let mut colunas = Vec::new();
    let mut linhas = Vec::new();
    let mut cortado = false;
    let r: Result<(), String> = async {
        let mut rows = sqlx::raw_sql(sqlx::AssertSqlSafe(sql.to_string())).fetch(&mut conn);
        while let Some(row) = rows.next().await {
            let row = row.map_err(|e| {
                // 57014 = consulta cancelada (aqui, pelo statement_timeout).
                let cancelada = e
                    .as_database_error()
                    .and_then(|d| d.code())
                    .is_some_and(|c| c == "57014");
                let t = e.to_string();
                if cancelada || t.contains("statement timeout") {
                    format!(
                        "a consulta passou de {} s e foi interrompida",
                        TEMPO_LIMITE.as_secs()
                    )
                } else {
                    format!("falhou: {t}")
                }
            })?;
            if colunas.is_empty() {
                colunas = row.columns().iter().map(|c| c.name().to_string()).collect();
            }
            if linhas.len() == max {
                cortado = true;
                break;
            }
            let mut v = Vec::with_capacity(colunas.len());
            for i in 0..colunas.len() {
                let t: Option<String> = row
                    .try_get_unchecked(i)
                    .map_err(|e| format!("falhou: {e}"))?;
                v.push(t.map(|s| cortar(&s)).unwrap_or_default());
            }
            linhas.push(v);
        }
        Ok(())
    }
    .await;
    // Desfaz sempre; a conexão fecha em seguida.
    let _ = sqlx::raw_sql(sqlx::AssertSqlSafe("ROLLBACK".to_string()))
        .execute(&mut conn)
        .await;
    let _ = conn.close().await;
    r.map(|()| (colunas, linhas, cortado))
        .map_err(|e| sem_senha(&e, url))
}

/// Funções do Postgres que saem da transação só de leitura (outra conexão, arquivos do
/// servidor, outros processos) ou prendem o banco.
pub const FUNCOES_PROIBIDAS: [&str; 12] = [
    "dblink",
    "lo_export",
    "lo_import",
    "pg_read_file",
    "pg_read_binary_file",
    "pg_ls_dir",
    "pg_stat_file",
    "pg_terminate_backend",
    "pg_cancel_backend",
    "pg_advisory",
    "pg_sleep",
    "set_config",
];

/// Regras a mais para o Postgres, que recebe o texto pelo protocolo simples (vários comandos
/// num texto só): sem comentários, `$$` e `\`, que o separador de [`um_so_comando`] não
/// entende e poderiam esconder um `;` seguido de COMMIT; e sem as [`FUNCOES_PROIBIDAS`].
pub fn seguro_no_postgres(sql: &str) -> Result<(), String> {
    for proibido in ["--", "/*", "$", "\\"] {
        if sql.contains(proibido) {
            return Err(format!("no Postgres, sem {proibido:?} na consulta"));
        }
    }
    let baixo = sql.to_ascii_lowercase();
    if let Some(f) = FUNCOES_PROIBIDAS.iter().find(|f| baixo.contains(*f)) {
        return Err(format!("no Postgres, a função {f} não é aceita"));
    }
    Ok(())
}

/// Tira a senha do endereço de uma mensagem de erro, se ela aparecer.
fn sem_senha(msg: &str, url: &str) -> String {
    match url::Url::parse(url)
        .ok()
        .and_then(|u| u.password().map(str::to_string))
    {
        Some(s) if !s.is_empty() => {
            // A senha pode aparecer como está no endereço ou já decodificada (`%40` → `@`).
            let crua = urlencoding_decode(&s);
            msg.replace(&s, "***").replace(&crua, "***")
        }
        _ => msg.to_string(),
    }
}

fn urlencoding_decode(s: &str) -> String {
    url::form_urlencoded::parse(format!("x={}", s.replace('+', "%2B")).as_bytes())
        .next()
        .map(|(_, v)| v.into_owned())
        .unwrap_or_else(|| s.to_string())
}

pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    vec![Arc::new(Perguntar::novo())]
}

/// Tira espaços e `;` do fim e recusa se ainda houver `;` fora de aspas (um comando só) ou se
/// o comando não for SELECT, WITH ou VALUES.
pub fn um_so_comando(sql: &str) -> Result<&str, String> {
    let s = sql
        .trim()
        .trim_end_matches(|c: char| c == ';' || c.is_whitespace());
    if s.is_empty() {
        return Err("consulta vazia".into());
    }
    let mut aspas: Option<char> = None;
    for c in s.chars() {
        match (aspas, c) {
            // `''` e `""` escapados fecham e reabrem: o resultado é o mesmo.
            (Some(q), _) if c == q => aspas = None,
            (Some(_), _) => {}
            (None, '\'' | '"') => aspas = Some(c),
            (None, ';') => return Err("um comando por vez; nada depois do primeiro ';'".into()),
            _ => {}
        }
    }
    if aspas.is_some() {
        return Err("aspas sem fechamento".into());
    }
    // PRAGMA e ATTACH também passam em `readonly()`; só SELECT, WITH e VALUES entram.
    let primeira = s
        .split(|c: char| !c.is_ascii_alphabetic())
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !matches!(primeira.as_str(), "select" | "with" | "values") {
        return Err(format!("comece com SELECT ou WITH, não {primeira:?}"));
    }
    Ok(s)
}

fn consultar_arquivo(caminho: &PathBuf, sql: &str, max: usize) -> Result<Resultado, String> {
    let ext = caminho
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let conn = match ext.as_str() {
        "csv" | "tsv" => carregar_csv(caminho, if ext == "tsv" { Some('\t') } else { None })?,
        "sqlite" | "sqlite3" | "db" => Connection::open_with_flags(
            caminho,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|e| format!("não abriu o banco: {e}"))?,
        _ => {
            return Err(format!(
                "formato .{ext} não aceito (use .sqlite, .db, .csv ou .tsv)"
            ))
        }
    };
    conn.pragma_update(None, "query_only", true)
        .map_err(|e| format!("não travou a leitura: {e}"))?;
    // Vigia: passado o tempo limite, interrompe a consulta (a thread não fica presa).
    let interromper = conn.get_interrupt_handle();
    let (fim, esperar) = std::sync::mpsc::channel::<()>();
    let vigia = std::thread::spawn(move || {
        if esperar.recv_timeout(TEMPO_LIMITE).is_err() {
            interromper.interrupt();
        }
    });
    let r = rodar(&conn, sql, max).map_err(|e| {
        if matches!(ext.as_str(), "csv" | "tsv") && e.contains("no such table") {
            format!("{e}. A tabela do arquivo se chama `dados`")
        } else {
            e
        }
    });
    let _ = fim.send(());
    let _ = vigia.join();
    r.map_err(|e| {
        if e.contains("interrupted") {
            format!(
                "a consulta passou de {} s e foi interrompida",
                TEMPO_LIMITE.as_secs()
            )
        } else {
            e
        }
    })
}

fn rodar(conn: &Connection, sql: &str, max: usize) -> Result<Resultado, String> {
    let mut stmt = conn
        .prepare(sql)
        .map_err(|e| format!("consulta inválida: {e}"))?;
    if !stmt.readonly() {
        return Err("a consulta muda dados; use SELECT".into());
    }
    let colunas: Vec<String> = stmt.column_names().map(str::to_string).collect();
    let mut linhas = Vec::new();
    let mut rows = stmt.query([]).map_err(|e| format!("falhou: {e}"))?;
    while let Some(row) = rows.next().map_err(|e| format!("falhou: {e}"))? {
        if linhas.len() == max {
            return Ok((colunas, linhas, true));
        }
        let mut v = Vec::with_capacity(colunas.len());
        for i in 0..colunas.len() {
            v.push(valor_texto(
                row.get_ref(i).map_err(|e| format!("falhou: {e}"))?,
            ));
        }
        linhas.push(v);
    }
    Ok((colunas, linhas, false))
}

/// Texto de célula com no máximo [`MAX_CELULA`] caracteres.
fn cortar(t: &str) -> String {
    match t.char_indices().nth(MAX_CELULA) {
        Some((i, _)) => format!("{}… (cortado)", &t[..i]),
        None => t.to_string(),
    }
}

fn valor_texto(v: ValueRef<'_>) -> String {
    match v {
        ValueRef::Null => String::new(),
        ValueRef::Integer(i) => i.to_string(),
        ValueRef::Real(f) => {
            let s = format!("{f:.6}");
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        }
        ValueRef::Text(t) => cortar(&String::from_utf8_lossy(t)),
        ValueRef::Blob(b) => format!("(blob {} bytes)", b.len()),
    }
}

/// CSV/TSV numa tabela `dados` em memória, que também atende pelo nome do arquivo sem a extensão
/// (`vendas.csv` → `vendas`); número vira número, o resto texto.
fn carregar_csv(caminho: &Path, sep: Option<char>) -> Result<Connection, String> {
    let tamanho = std::fs::metadata(caminho)
        .map_err(|e| format!("não leu: {e}"))?
        .len();
    if tamanho > MAX_CSV_BYTES {
        return Err(format!("arquivo de {tamanho} bytes; o limite é 50 MB"));
    }
    let bruto = std::fs::read(caminho).map_err(|e| format!("não leu: {e}"))?;
    let texto = String::from_utf8_lossy(&bruto);
    let texto = texto.trim_start_matches('\u{feff}');
    let sep = sep.unwrap_or_else(|| {
        let primeira = texto.lines().next().unwrap_or_default();
        if primeira.matches(';').count() > primeira.matches(',').count() {
            ';'
        } else {
            ','
        }
    });
    let mut registros = ler_csv(texto, sep).into_iter();
    let cabecalho = registros.next().ok_or("arquivo vazio")?;
    let nomes = nomes_de_coluna(&cabecalho);
    let mut conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
    let defs: Vec<String> = nomes
        .iter()
        .map(|n| format!("\"{}\"", n.replace('"', "\"\"")))
        .collect();
    conn.execute(&format!("CREATE TABLE dados ({})", defs.join(", ")), [])
        .map_err(|e| format!("não criou a tabela: {e}"))?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let marcas = vec!["?"; nomes.len()].join(", ");
        let mut ins = tx
            .prepare(&format!("INSERT INTO dados VALUES ({marcas})"))
            .map_err(|e| e.to_string())?;
        for r in registros {
            let valores = (0..nomes.len()).map(|i| valor_csv(r.get(i).map_or("", String::as_str)));
            ins.execute(rusqlite::params_from_iter(valores))
                .map_err(|e| format!("não carregou uma linha: {e}"))?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;
    if let Some(nome) = caminho.file_stem().and_then(|n| n.to_str()) {
        // O SQLite recusa nome reservado ou igual a `dados`; aí fica só `dados`.
        let nome = nome.replace('"', "\"\"");
        let _ = conn.execute(
            &format!("CREATE VIEW \"{nome}\" AS SELECT * FROM dados"),
            [],
        );
    }
    Ok(conn)
}

/// Vazio vira `coluna_N`; repetido ganha `_2`, `_3`...
fn nomes_de_coluna(cabecalho: &[String]) -> Vec<String> {
    let mut nomes: Vec<String> = Vec::with_capacity(cabecalho.len());
    for (i, n) in cabecalho.iter().enumerate() {
        let base = match n.trim() {
            "" => format!("coluna_{}", i + 1),
            t => t.to_string(),
        };
        let mut nome = base.clone();
        let mut k = 2;
        while nomes.iter().any(|x| x.eq_ignore_ascii_case(&nome)) {
            nome = format!("{base}_{k}");
            k += 1;
        }
        nomes.push(nome);
    }
    nomes
}

fn valor_csv(celula: &str) -> ValorSql {
    let t = celula.trim();
    if let Ok(i) = t.parse::<i64>() {
        return ValorSql::Integer(i);
    }
    match t.parse::<f64>() {
        Ok(f) if f.is_finite() => ValorSql::Real(f),
        _ => ValorSql::Text(celula.to_string()),
    }
}

/// Registros de um CSV: aspas duplas, `""` escapado e quebra de linha dentro de aspas.
pub fn ler_csv(texto: &str, sep: char) -> Vec<Vec<String>> {
    let mut registros = Vec::new();
    let (mut registro, mut campo) = (Vec::new(), String::new());
    let (mut aspas, mut tem_algo) = (false, false);
    let mut cs = texto.chars().peekable();
    while let Some(c) = cs.next() {
        if aspas {
            match c {
                '"' if cs.peek() == Some(&'"') => {
                    cs.next();
                    campo.push('"');
                }
                '"' => aspas = false,
                _ => campo.push(c),
            }
            continue;
        }
        match c {
            '"' => {
                aspas = true;
                tem_algo = true;
            }
            '\r' | '\n' => {
                if c == '\r' && cs.peek() == Some(&'\n') {
                    cs.next();
                }
                if tem_algo || !registro.is_empty() {
                    registro.push(std::mem::take(&mut campo));
                    registros.push(std::mem::take(&mut registro));
                }
                tem_algo = false;
            }
            _ if c == sep => {
                registro.push(std::mem::take(&mut campo));
                tem_algo = true;
            }
            _ => {
                campo.push(c);
                tem_algo = true;
            }
        }
    }
    if tem_algo || !registro.is_empty() {
        registro.push(campo);
        registros.push(registro);
    }
    registros
}

fn tabela_markdown(colunas: &[String], linhas: &[Vec<String>]) -> String {
    let linha = |v: &[String]| {
        let celulas: Vec<String> = v
            .iter()
            .map(|s| s.replace('|', "\\|").replace('\n', " "))
            .collect();
        format!("| {} |\n", celulas.join(" | "))
    };
    let mut t = linha(colunas);
    t.push_str(&format!("|{}\n", " --- |".repeat(colunas.len())));
    for l in linhas {
        t.push_str(&linha(l));
    }
    t
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Página autocontida (sem script nem rede): a pergunta, a consulta, a tabela e, com 2
/// colunas e a segunda numérica, um gráfico de barras em SVG.
pub fn painel(pergunta: &str, sql: &str, colunas: &[String], linhas: &[Vec<String>]) -> String {
    let mut g = format!(
        "<!DOCTYPE html>\n<html lang=\"pt-BR\">\n<head>\n<meta charset=\"utf-8\">\n<title>{p}</title>\n\
         <style>body{{font-family:system-ui,sans-serif;margin:2rem;color:#1f2933}}\
         pre{{background:#eef1f4;padding:.75rem;border-radius:6px;overflow-x:auto}}\
         table{{border-collapse:collapse}}th,td{{border:1px solid #d3d9de;padding:.3rem .6rem;text-align:left}}\
         th{{background:#eef1f4}}</style>\n</head>\n<body>\n<h1>{p}</h1>\n\
         <h2>Consulta</h2>\n<pre><code>{q}</code></pre>\n",
        p = esc(pergunta),
        q = esc(sql)
    );
    if let Some(barras) = barras(colunas, linhas) {
        let maior = barras.iter().fold(0f64, |m, (_, v)| m.max(v.abs()));
        let altura = barras.len() * 26 + 10;
        g.push_str(&format!(
            "<h2>Gráfico</h2>\n<svg width=\"640\" height=\"{altura}\" role=\"img\" aria-label=\"{}\" \
             xmlns=\"http://www.w3.org/2000/svg\">\n",
            esc(&colunas[1])
        ));
        for (i, (rotulo, v)) in barras.iter().enumerate() {
            let y = 5 + i * 26;
            let w = if maior > 0.0 {
                (v.abs() / maior * 400.0).round()
            } else {
                0.0
            };
            g.push_str(&format!(
                "<text x=\"0\" y=\"{t}\" font-size=\"12\">{r}</text>\
                 <rect x=\"160\" y=\"{y}\" width=\"{w}\" height=\"18\" fill=\"#3b82f6\"/>\
                 <text x=\"{x}\" y=\"{t}\" font-size=\"12\">{v}</text>\n",
                t = y + 14,
                r = esc(rotulo),
                x = 166.0 + w,
                v = esc(&valor_texto(ValueRef::Real(*v)))
            ));
        }
        g.push_str("</svg>\n");
    }
    g.push_str("<h2>Resultado</h2>\n<table>\n<tr>");
    for c in colunas {
        g.push_str(&format!("<th>{}</th>", esc(c)));
    }
    g.push_str("</tr>\n");
    for l in linhas {
        g.push_str("<tr>");
        for v in l {
            g.push_str(&format!("<td>{}</td>", esc(v)));
        }
        g.push_str("</tr>\n");
    }
    g.push_str("</table>\n</body>\n</html>\n");
    g
}

fn barras(colunas: &[String], linhas: &[Vec<String>]) -> Option<Vec<(String, f64)>> {
    if colunas.len() != 2 || linhas.is_empty() {
        return None;
    }
    linhas
        .iter()
        .take(MAX_BARRAS)
        .map(|l| {
            Some((
                l[0].clone(),
                l[1].trim().parse::<f64>().ok().filter(|f| f.is_finite())?,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(dir: &tempfile::TempDir) -> Contexto {
        Contexto {
            pasta_trabalho: Some(dir.path().to_path_buf()),
            ..Default::default()
        }
    }

    #[test]
    fn postgres_recusa_comentario_e_funcao_que_escapa() {
        assert!(seguro_no_postgres("select a from t where b = 'x'").is_ok());
        assert!(seguro_no_postgres("select 1 -- '\n; commit").is_err());
        assert!(seguro_no_postgres("select 1 /* ; */").is_err());
        assert!(seguro_no_postgres("select $$;commit$$").is_err());
        assert!(seguro_no_postgres("select DBLINK_EXEC('x', 'y')").is_err());
        assert!(seguro_no_postgres("select pg_read_file('/etc/passwd')").is_err());
        assert_eq!(
            sem_senha("erro a%40b e a@b", "postgres://u:a%40b@h/d"),
            "erro *** e ***"
        );
    }

    #[test]
    fn um_so_comando_aceita_e_recusa() {
        assert_eq!(um_so_comando("select 1;  "), Ok("select 1"));
        assert_eq!(um_so_comando("select ';' as x"), Ok("select ';' as x"));
        assert!(um_so_comando("select 1; drop table t").is_err());
        assert!(um_so_comando("select 'abc").is_err());
    }

    #[test]
    fn ler_csv_aspas_e_quebras() {
        let t = "a;b\n\"x;y\";\"di\"\"z\"\n1;\"linha\nnova\"\n";
        assert_eq!(
            ler_csv(t, ';'),
            vec![
                vec!["a", "b"],
                vec!["x;y", "di\"z"],
                vec!["1", "linha\nnova"]
            ]
        );
    }

    #[tokio::test]
    async fn csv_vira_tabela_e_gera_painel() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("vendas.csv"),
            "mes,total\njan,10\nfev,30\nmar,20\n",
        )
        .unwrap();
        let s = Perguntar::novo()
.executar(json!({"arquivo": "vendas.csv", "pergunta": "Qual mês vendeu mais?", "sql": "select mes, total from dados order by total desc limit 1"}), &ctx(&dir))
.await
.unwrap();
        let dados = s.dados.unwrap();
        assert_eq!(dados["linhas"], json!([["fev", "30"]]));
        let painel = dados["painel_html"].as_str().unwrap();
        assert!(painel.contains("<svg"), "{painel}");
        assert!(painel.contains("select mes"));
        assert!(!painel.contains("<script"));
    }

    /// O modelo costuma chamar a tabela pelo nome do arquivo (F80.8): as duas formas valem.
    #[tokio::test]
    async fn csv_atende_pelo_nome_do_arquivo() {
        let dir = tempfile::tempdir().unwrap();
        for nome in [
            "vendas.csv",
            "vendas 2026-a.csv",
            "Dados.csv",
            "sqlite_x.csv",
        ] {
            std::fs::write(
                dir.path().join(nome),
                "regiao,valor\nSul,10\nSul,5\nNorte,7\n",
            )
            .unwrap();
        }
        let soma = |arquivo: &str, tabela: &str| {
            let sql = format!("SELECT SUM(valor) FROM {tabela} WHERE regiao = 'Sul'");
            let pedido = json!({"arquivo": arquivo, "pergunta": "x", "sql": sql});
            let contexto = ctx(&dir);
            async move { Perguntar::novo().executar(pedido, &contexto).await }
        };
        let casos = [
            ("vendas.csv", "vendas"),
            ("vendas.csv", "dados"),
            ("vendas 2026-a.csv", "\"vendas 2026-a\""),
            ("Dados.csv", "dados"),
            ("sqlite_x.csv", "dados"),
        ];
        for (arquivo, tabela) in casos {
            let s = soma(arquivo, tabela).await.unwrap();
            assert_eq!(
                s.dados.unwrap()["linhas"],
                json!([["15"]]),
                "{arquivo} {tabela}"
            );
        }
        let e = soma("vendas.csv", "compras").await.unwrap_err().to_string();
        assert!(e.contains("se chama `dados`"), "{e}");
        assert!(!e.contains("só consultas de leitura"), "{e}");
    }

    #[tokio::test]
    async fn sqlite_barra_escrita() {
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("b.db");
        {
            let conn = Connection::open(&caminho).unwrap();
            conn.execute_batch("create table t(x); insert into t values (1);")
                .unwrap();
        }
        let p = Perguntar::novo();
        for sql in [
            "delete from t",
            "insert into t values (2)",
            "select 1; delete from t",
            "attach database 'x.db' as y",
            "pragma query_only = off",
        ] {
            let r = p
                .executar(
                    json!({"arquivo": "b.db", "pergunta": "x", "sql": sql}),
                    &ctx(&dir),
                )
                .await;
            assert!(r.is_err(), "{sql} deveria ser barrado");
        }
        let s = p
            .executar(
                json!({"arquivo": "b.db", "pergunta": "x", "sql": "select x from t"}),
                &ctx(&dir),
            )
            .await
            .unwrap();
        assert_eq!(s.dados.unwrap()["linhas"], json!([["1"]]));
        let conn = Connection::open(&caminho).unwrap();
        let n: i64 = conn
            .query_row("select count(*) from t", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 1);
    }

    #[tokio::test]
    async fn consulta_sem_fim_e_interrompida() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.csv"), "x\n1\n").unwrap();
        let inicio = std::time::Instant::now();
        let sql = "with recursive c(n) as (select 1 union all select n + 1 from c) select count(*) from c";
        let r = Perguntar::novo()
            .executar(
                json!({"arquivo": "a.csv", "pergunta": "x", "sql": sql}),
                &ctx(&dir),
            )
            .await;
        assert!(format!("{:?}", r.unwrap_err()).contains("interrompida"));
        assert!(inicio.elapsed() < TEMPO_LIMITE * 2);
    }

    #[test]
    fn celula_enorme_e_cortada() {
        let longo = "a".repeat(MAX_CELULA + 5);
        let v = valor_texto(ValueRef::Text(longo.as_bytes()));
        assert!(v.ends_with("… (cortado)") && v.len() < MAX_CELULA + 20);
    }

    #[test]
    fn nome_do_banco_vira_variavel() {
        assert_eq!(
            variavel_do_banco("vendas_2").unwrap(),
            "ZYLOS_DADOS_PG_VENDAS_2"
        );
        for ruim in ["", "Vendas", "a-b", "a b", &"x".repeat(33)] {
            assert!(variavel_do_banco(ruim).is_err(), "{ruim}");
        }
        assert_eq!(
            sem_senha(
                "falhou para postgres://u:s3gr3do@h/db",
                "postgres://u:s3gr3do@h/db"
            ),
            "falhou para postgres://u:***@h/db"
        );
    }

    #[tokio::test]
    async fn arquivo_ou_banco_um_dos_dois() {
        let dir = tempfile::tempdir().unwrap();
        let f = Perguntar::novo();
        for a in [
            json!({"pergunta": "p", "sql": "select 1"}),
            json!({"arquivo": "a.csv", "banco": "x", "pergunta": "p", "sql": "select 1"}),
        ] {
            let e = f.executar(a, &ctx(&dir)).await.unwrap_err().to_string();
            assert!(e.contains("um dos dois"), "{e}");
        }
        let e = f
            .executar(
                json!({"banco": "nao_configurado_xyz", "pergunta": "p", "sql": "select 1"}),
                &ctx(&dir),
            )
            .await
            .unwrap_err()
            .to_string();
        assert!(e.contains("ZYLOS_DADOS_PG_NAO_CONFIGURADO_XYZ"), "{e}");
    }

    /// Precisa de um Postgres de teste: `ZYLOS_TESTE_PG_URL=postgres://...` com a tabela
    /// `vendas(id int, regiao text, valor numeric)` e as linhas (1,sul,10.5), (2,norte,20),
    /// (3,sul,NULL). Sem a variável, o teste não faz nada.
    #[tokio::test]
    async fn postgres_so_leitura_com_tempo_limite() {
        let Ok(url) = std::env::var("ZYLOS_TESTE_PG_URL") else {
            return;
        };
        std::env::set_var("ZYLOS_DADOS_PG_TESTE", &url);
        let dir = tempfile::tempdir().unwrap();
        let f = Perguntar::novo();
        let pergunta = |sql: &str| json!({"banco": "teste", "pergunta": "quanto por região?", "sql": sql, "max_linhas": 1});
        let r = f
            .executar(
                pergunta("select regiao, sum(valor) as total from vendas group by regiao order by regiao"),
                &ctx(&dir),
            )
            .await
            .unwrap();
        let d = r.dados.unwrap();
        assert_eq!(d["colunas"], json!(["regiao", "total"]));
        assert_eq!(d["linhas"], json!([["norte", "20"]]));
        assert_eq!(d["cortado"], true);
        // NULL vira célula vazia.
        let r = f
            .executar(
                pergunta("select valor from vendas where id = 3"),
                &ctx(&dir),
            )
            .await
            .unwrap();
        assert_eq!(r.dados.unwrap()["linhas"], json!([[""]]));
        // CTE que apaga passa no filtro de texto, mas a transação só de leitura barra.
        let e = f
            .executar(
                pergunta("with x as (delete from vendas returning id) select * from x"),
                &ctx(&dir),
            )
            .await
            .unwrap_err()
            .to_string();
        assert!(e.contains("read-only"), "{e}");
        let e = f
            .executar(pergunta("select pg_sleep(5)"), &ctx(&dir))
            .await
            .unwrap_err()
            .to_string();
        assert!(e.contains("pg_sleep"), "{e}");
        let e = f
            .executar(
                pergunta("select count(*) from generate_series(1, 100000000000)"),
                &ctx(&dir),
            )
            .await
            .unwrap_err()
            .to_string();
        assert!(e.contains("interrompida"), "{e}");
        let r = f
            .executar(pergunta("select count(*) from vendas"), &ctx(&dir))
            .await
            .unwrap();
        assert_eq!(r.dados.unwrap()["linhas"], json!([["3"]]));
    }

    #[tokio::test]
    async fn caminho_fora_do_espaco_da_erro() {
        let dir = tempfile::tempdir().unwrap();
        let r = Perguntar::novo()
            .executar(
                json!({"arquivo": "../fora.csv", "pergunta": "x", "sql": "select 1"}),
                &ctx(&dir),
            )
            .await;
        assert!(r.is_err());
    }
}
