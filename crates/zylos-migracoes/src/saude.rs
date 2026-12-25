//! Saúde dos bancos SQLite do zylos (F57.2): o doutor confere cada banco com
//! `PRAGMA integrity_check` e, com `--curar`, copia com `VACUUM INTO`, refaz os índices e
//! troca, guardando o original; se não der, guarda o original e o programa recria. Só o
//! doutor conserta; o programa em uso só avisa ([`aviso`]). Ideia do db-heal do context-mode.

use rusqlite::OpenFlags;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Estado {
    /// `PRAGMA integrity_check` devolveu "ok".
    Ok,
    /// As primeiras (até 5) linhas que o integrity_check devolveu.
    Corrompido(Vec<String>),
    /// Nem abre como banco (cabeçalho estragado, "file is not a database").
    Ilegivel(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cura {
    Nada,
    Copiado { backup: PathBuf },
    Recriar { backup: PathBuf },
    EmUso,
}

#[derive(Debug)]
pub enum ErroSaude {
    Io(std::io::Error),
    Sqlite(rusqlite::Error),
}

impl fmt::Display for ErroSaude {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroSaude::Io(e) => write!(f, "erro de IO: {}", e),
            ErroSaude::Sqlite(e) => write!(f, "erro SQLite: {}", e),
        }
    }
}

impl std::error::Error for ErroSaude {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroSaude::Io(e) => Some(e),
            ErroSaude::Sqlite(e) => Some(e),
        }
    }
}

impl From<std::io::Error> for ErroSaude {
    fn from(e: std::io::Error) -> Self {
        ErroSaude::Io(e)
    }
}

impl From<rusqlite::Error> for ErroSaude {
    fn from(e: rusqlite::Error) -> Self {
        ErroSaude::Sqlite(e)
    }
}

pub fn conferir(banco: &Path) -> Estado {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = match rusqlite::Connection::open_with_flags(banco, flags) {
        Ok(c) => c,
        Err(e) => return Estado::Ilegivel(e.to_string()),
    };
    if let Err(e) = conn.busy_timeout(std::time::Duration::from_secs(2)) {
        return Estado::Ilegivel(e.to_string());
    }
    let mut stmt = match conn.prepare("PRAGMA integrity_check") {
        Ok(s) => s,
        Err(e) => return Estado::Ilegivel(e.to_string()),
    };
    let mut rows = match stmt.query([]) {
        Ok(r) => r,
        Err(e) => return Estado::Ilegivel(e.to_string()),
    };
    // Só "ok" sozinho é banco bom; erro ao ler a resposta ou resposta vazia não é.
    let mut erros = Vec::new();
    loop {
        let texto = match rows.next() {
            Ok(Some(linha)) => linha.get::<_, String>(0).unwrap_or_else(|e| e.to_string()),
            Ok(None) => break,
            Err(e) => {
                erros.push(e.to_string());
                break;
            }
        };
        if texto == "ok" && erros.is_empty() {
            return Estado::Ok;
        }
        erros.push(texto);
        if erros.len() == 5 {
            break;
        }
    }
    if erros.is_empty() {
        return Estado::Ilegivel("integrity_check não respondeu".to_string());
    }
    Estado::Corrompido(erros)
}

fn escapar_sql(caminho: &str) -> String {
    caminho.replace('\'', "''")
}

pub fn curar(banco: &Path, carimbo: &str) -> Result<Cura, ErroSaude> {
    if matches!(conferir(banco), Estado::Ok) {
        return Ok(Cura::Nada);
    }

    // Sem CREATE: banco que sumiu não vira um vazio aqui.
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = rusqlite::Connection::open_with_flags(banco, flags)?;
    conn.busy_timeout(std::time::Duration::from_millis(0))?;
    let em_uso = match conn.execute("BEGIN EXCLUSIVE", []) {
        Ok(_) => {
            let _ = conn.execute("COMMIT", []);
            false
        }
        Err(e) => {
            let codigo = e.sqlite_error_code();
            codigo == Some(rusqlite::ErrorCode::DatabaseBusy)
                || codigo == Some(rusqlite::ErrorCode::DatabaseLocked)
        }
    };
    drop(conn);
    if em_uso {
        return Ok(Cura::EmUso);
    }

    let copia = PathBuf::from(format!("{}.cura-{}", banco.display(), carimbo));
    // Primeiro a cópia inteira com `VACUUM INTO`; se ela não passa (página estragada),
    // a reconstrução tabela por tabela salva todas as linhas que ainda dá para ler.
    if !vacuum_copia(banco, &copia) && !reconstruir_copia(banco, &copia) {
        return recriar(banco, carimbo);
    }

    // O -wal/-shm antigos saem do lugar ANTES da troca (senão o SQLite reaplica o lixo na
    // cópia) e ficam junto do backup, sem apagar nada.
    let backup = guardar_original(banco, carimbo)?;
    if let Err(e) = fs::rename(&copia, banco) {
        devolver_original(banco, &backup);
        return Err(e.into());
    }

    Ok(Cura::Copiado { backup })
}

fn com_sufixo(p: &Path, sufixo: &str) -> PathBuf {
    PathBuf::from(format!("{}{sufixo}", p.display()))
}

fn apagar_copia(copia: &Path) {
    for sufixo in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(com_sufixo(copia, sufixo));
    }
}

/// `REINDEX` e depois `integrity_check` na `copia` já criada. A conexão fecha no fim, o que
/// leva o `-wal` da cópia para dentro dela.
fn conferir_copia(copia: &Path) -> bool {
    let Ok(c) = rusqlite::Connection::open(copia) else {
        return false;
    };
    c.execute_batch("REINDEX").is_ok()
        && c.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .is_ok_and(|s| s == "ok")
}

/// Teto de linhas lidas uma a uma numa tabela com página estragada.
const MAX_LINHAS_UMA_A_UMA: i64 = 2_000_000;

/// Reconstrói o banco na `copia` lendo o original: cria cada tabela (na ordem em que foram
/// criadas), copia as linhas (de uma vez; se a leitura quebrar, linha a linha pelo `rowid`,
/// pulando as que estão na página estragada), depois índices, gatilhos e visões, e a
/// `user_version` (a versão das migrações). Confere a cópia no fim.
fn reconstruir_copia(banco: &Path, copia: &Path) -> bool {
    apagar_copia(copia);
    let feito = reconstruir(banco, copia).is_ok() && conferir_copia(copia);
    if !feito {
        apagar_copia(copia);
    }
    feito
}

fn reconstruir(banco: &Path, copia: &Path) -> rusqlite::Result<()> {
    // CREATE só para o ATTACH poder criar a cópia (o banco já existe: conferido antes).
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE;
    let c = rusqlite::Connection::open_with_flags(banco, flags)?;
    c.execute_batch(&format!(
        "ATTACH DATABASE '{}' AS novo",
        escapar_sql(&copia.display().to_string())
    ))?;
    let itens: Vec<(String, String, String)> = c
        .prepare(
            "SELECT type, name, sql FROM main.sqlite_master \
             WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%' ORDER BY rowid",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (_, nome, sql) in itens.iter().filter(|(t, _, _)| t == "table") {
        if let Some(resto) = sql.strip_prefix("CREATE VIRTUAL TABLE ") {
            // As tabelas de apoio dela nascem junto e copiam as linhas depois.
            c.execute_batch(&format!("CREATE VIRTUAL TABLE novo.{resto}"))?;
            continue;
        }
        let resto = sql.strip_prefix("CREATE TABLE ").unwrap_or(sql);
        // Tabela de apoio de uma virtual já existe na cópia: só as linhas.
        let _ = c.execute_batch(&format!("CREATE TABLE novo.{resto}"));
        copiar_linhas(&c, nome);
    }
    for (_, _, sql) in itens.iter().filter(|(t, _, _)| t != "table") {
        let sql = ["INDEX", "UNIQUE INDEX", "TRIGGER", "VIEW"]
            .iter()
            .fold(sql.clone(), |s, k| {
                s.replacen(&format!("CREATE {k} "), &format!("CREATE {k} novo."), 1)
            });
        c.execute_batch(&sql)?;
    }
    let versao: i64 = c.query_row("PRAGMA main.user_version", [], |r| r.get(0))?;
    c.execute_batch(&format!("PRAGMA novo.user_version = {versao}"))?;
    c.execute_batch("DETACH DATABASE novo")
}

fn copiar_linhas(c: &rusqlite::Connection, tabela: &str) {
    let t = tabela.replace('"', "\"\"");
    let tudo = format!("INSERT OR REPLACE INTO novo.\"{t}\" SELECT * FROM main.\"{t}\"");
    if c.execute_batch(&tudo).is_ok() {
        return;
    }
    let Ok(maior) = c.query_row(&format!("SELECT max(rowid) FROM main.\"{t}\""), [], |r| {
        r.get::<_, Option<i64>>(0)
    }) else {
        return;
    };
    let uma =
        format!("INSERT OR REPLACE INTO novo.\"{t}\" SELECT * FROM main.\"{t}\" WHERE rowid = ?1");
    for id in 1..=maior.unwrap_or(0).min(MAX_LINHAS_UMA_A_UMA) {
        let _ = c.execute(&uma, [id]);
    }
}

/// Cópia lógica com `VACUUM INTO`, conferida.
fn vacuum_copia(banco: &Path, copia: &Path) -> bool {
    apagar_copia(copia);
    let sql = format!(
        "VACUUM INTO '{}'",
        escapar_sql(&copia.display().to_string())
    );
    let copiou = rusqlite::Connection::open_with_flags(banco, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .is_ok_and(|c| c.execute_batch(&sql).is_ok());
    if copiou && conferir_copia(copia) {
        return true;
    }
    apagar_copia(copia);
    false
}

fn recriar(banco: &Path, carimbo: &str) -> Result<Cura, ErroSaude> {
    let backup = guardar_original(banco, carimbo)?;
    Ok(Cura::Recriar { backup })
}

/// Renomeia de volta o banco e os `-wal`/`-shm` guardados por `guardar_original`.
fn devolver_original(banco: &Path, backup: &Path) {
    let _ = fs::rename(backup, banco);
    for sufixo in ["-wal", "-shm"] {
        let guardado = PathBuf::from(format!("{}{sufixo}", backup.display()));
        if guardado.exists() {
            let _ = fs::rename(&guardado, format!("{}{sufixo}", banco.display()));
        }
    }
}

/// Renomeia o banco para `<banco>.<carimbo>.bak` e o `-wal`/`-shm` para `<backup>-wal`/
/// `<backup>-shm` (o nome que o SQLite procura ao abrir o backup). Devolve o backup.
fn guardar_original(banco: &Path, carimbo: &str) -> Result<PathBuf, ErroSaude> {
    let backup = PathBuf::from(format!("{}.{}.bak", banco.display(), carimbo));
    fs::rename(banco, &backup)?;
    for sufixo in ["-wal", "-shm"] {
        let antigo = PathBuf::from(format!("{}{sufixo}", banco.display()));
        if antigo.exists() {
            if let Err(e) = fs::rename(&antigo, format!("{}{sufixo}", backup.display())) {
                devolver_original(banco, &backup);
                return Err(e.into());
            }
        }
    }
    Ok(backup)
}

pub fn guardar_orfaos(pasta: &Path, carimbo: &str) -> Result<Vec<PathBuf>, ErroSaude> {
    let mut movidos = Vec::new();
    let entradas = fs::read_dir(pasta)?;
    for entrada in entradas {
        let entrada = entrada?;
        let caminho = entrada.path();
        if !caminho.is_file() {
            continue;
        }
        let nome = match caminho.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        let base = if let Some(b) = nome.strip_suffix("-wal") {
            b
        } else if let Some(b) = nome.strip_suffix("-shm") {
            b
        } else {
            continue;
        };
        let banco = pasta.join(base);
        if banco.exists() {
            continue;
        }
        let destino_pasta = pasta.join(format!("orfao-{}", carimbo));
        fs::create_dir_all(&destino_pasta)?;
        let destino = destino_pasta.join(&nome);
        fs::rename(&caminho, &destino)?;
        movidos.push(destino);
    }
    Ok(movidos)
}

pub fn bancos(pasta: &Path) -> Vec<PathBuf> {
    let mut resultado = Vec::new();
    coletar_bancos(pasta, 0, &mut resultado);
    resultado.sort();
    resultado
}

fn coletar_bancos(dir: &Path, nivel: usize, resultado: &mut Vec<PathBuf>) {
    if nivel > 2 {
        return;
    }
    let entradas = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        if caminho.is_dir() {
            let nome = caminho.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !nome.starts_with("orfao-") {
                coletar_bancos(&caminho, nivel + 1, resultado);
            }
            continue;
        }
        if !caminho.is_file() {
            continue;
        }
        let nome = caminho.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if nome.ends_with(".bak") {
            continue;
        }
        if nome.ends_with(".db") || nome.ends_with(".sqlite") {
            resultado.push(caminho);
        }
    }
}

/// Para o programa em uso, que só avisa: `PRAGMA quick_check` só lendo. `None` se o banco
/// está bom ou não existe; senão o aviso para rodar o doutor.
pub fn aviso(banco: &Path) -> Option<String> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let c = rusqlite::Connection::open_with_flags(banco, flags).ok()?;
    let _ = c.busy_timeout(std::time::Duration::from_secs(2));
    let r = c.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0));
    if matches!(r.as_deref(), Ok("ok")) {
        return None;
    }
    Some(format!(
        "banco {} com defeito: rode zylos-cli doutor --curar",
        banco.display()
    ))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;

    fn dir_teste(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("zylos_saude_{}_{}", nome, std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn limpar(p: &Path) {
        let _ = fs::remove_dir_all(p);
    }

    #[test]
    fn banco_bom_conferir_e_curar() {
        let dir = dir_teste("bom");
        let banco = dir.join("teste.db");
        {
            let conn = rusqlite::Connection::open(&banco).unwrap();
            conn.execute_batch("CREATE TABLE t(a INTEGER); INSERT INTO t VALUES (1);")
                .unwrap();
        }
        assert_eq!(conferir(&banco), Estado::Ok);
        let cura = curar(&banco, "20261213-0000").unwrap();
        assert_eq!(cura, Cura::Nada);
        limpar(&dir);
    }

    #[test]
    fn banco_corrompido() {
        let dir = dir_teste("corrompido");
        let banco = dir.join("teste.db");
        {
            let conn = rusqlite::Connection::open(&banco).unwrap();
            conn.execute_batch(
                "CREATE TABLE t(id INTEGER PRIMARY KEY, val TEXT); CREATE INDEX idx_val ON t(val);",
            )
            .unwrap();
            for i in 0..500 {
                conn.execute(
                    "INSERT INTO t(id, val) VALUES (?1, ?2)",
                    rusqlite::params![i, format!("linha{}", i)],
                )
                .unwrap();
            }
        }

        // Zera a página-raiz do índice: só o índice se perde, então a cura
        // tem de devolver todas as linhas da tabela.
        let raiz: u64 = rusqlite::Connection::open(&banco)
            .unwrap()
            .query_row(
                "SELECT rootpage FROM sqlite_master WHERE name = 'idx_val'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let mut arquivo = fs::OpenOptions::new().write(true).open(&banco).unwrap();
        use std::io::{Seek, SeekFrom};
        arquivo.seek(SeekFrom::Start(4096 * (raiz - 1))).unwrap();
        arquivo.write_all(&[0u8; 4096]).unwrap();
        drop(arquivo);

        assert_ne!(conferir(&banco), Estado::Ok);

        let cura = curar(&banco, "20261213-0001").unwrap();
        let Cura::Copiado { backup } = &cura else {
            panic!("esperava Copiado, recebeu {cura:?}");
        };
        assert!(backup.exists());
        assert_eq!(conferir(&banco), Estado::Ok);
        let linhas: i64 = rusqlite::Connection::open(&banco)
            .unwrap()
            .query_row("SELECT count(*) FROM t", [], |r| r.get(0))
            .unwrap();
        assert_eq!(linhas, 500, "página zerada do índice não pode custar linha");
        limpar(&dir);
    }

    #[test]
    fn banco_em_uso() {
        let dir = dir_teste("emuso");
        let banco = dir.join("teste.db");
        {
            let conn = rusqlite::Connection::open(&banco).unwrap();
            conn.execute_batch("CREATE TABLE t(a INTEGER);").unwrap();
        }

        // corrompe para não dar Nada
        {
            let mut arquivo = fs::OpenOptions::new().write(true).open(&banco).unwrap();
            use std::io::{Seek, SeekFrom};
            arquivo.seek(SeekFrom::Start(4096 * 5)).unwrap();
            let zeros = vec![0u8; 4096];
            arquivo.write_all(&zeros).unwrap();
        }

        let trava = rusqlite::Connection::open(&banco).unwrap();
        trava.execute("BEGIN EXCLUSIVE", []).unwrap();

        let cura = curar(&banco, "20261213-0002").unwrap();
        assert_eq!(cura, Cura::EmUso);

        trava.execute("ROLLBACK", []).unwrap();
        drop(trava);
        limpar(&dir);
    }

    #[test]
    fn orfaos_wal_sem_banco() {
        let dir = dir_teste("orfaos");
        let wal = dir.join("x.db-wal");
        fs::write(&wal, b"dados wal").unwrap();

        let carimbo = "20261213-0003";
        let movidos = guardar_orfaos(&dir, carimbo).unwrap();
        assert_eq!(movidos.len(), 1);
        assert!(!wal.exists());

        let novo = dir.join(format!("orfao-{}/x.db-wal", carimbo));
        assert!(novo.exists());
        assert_eq!(fs::read(&novo).unwrap(), b"dados wal");
        limpar(&dir);
    }
}
