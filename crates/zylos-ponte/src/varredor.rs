//! Onde o dado mora (F73.2): olha a pasta do programa sem executar nada dele.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::time::{Duration, Instant};

use serde::Serialize;
use walkdir::WalkDir;

use crate::conexoes;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Motor {
    SqlServer,
    Firebird,
    SqlAnywhere,
    Btrieve,
    AccessAntigo,
    AccessNovo,
    Dbase,
    Sqlite,
    Postgres,
    Mysql,
    Cache,
    Oracle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Forca {
    Pista,
    Provavel,
    Certa,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rastro {
    pub motor: Motor,
    pub forca: Forca,
    pub onde: String,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Conexao {
    pub onde: String,
    pub motor: Option<Motor>,
    pub servidor: Option<String>,
    pub banco: Option<String>,
    pub usuario: Option<String>,
    pub tem_senha: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Achado {
    pub rastros: Vec<Rastro>,
    pub conexoes: Vec<Conexao>,
    pub executaveis: Vec<String>,
    pub vistas: usize,
    pub nao_vistas: Vec<String>,
    pub completo: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limites {
    pub entradas: usize,
    pub profundidade: usize,
    pub prazo: Duration,
}

impl Default for Limites {
    fn default() -> Self {
        Self {
            entradas: 50_000,
            profundidade: 12,
            prazo: Duration::from_secs(20),
        }
    }
}

const MAX_LISTA: usize = 50;
const MAX_ASSINATURAS: usize = 5_000;
const MAX_CONFIG: u64 = 1024 * 1024;

/// Anda pela pasta sem seguir links. Estourou um limite: `completo` fica `false`, e quem chama
/// diz "não terminei de olhar", nunca "não tem".
pub fn varrer(pasta: &Path, l: &Limites) -> io::Result<Achado> {
    let inicio = Instant::now();
    let mut achado = Achado {
        rastros: Vec::new(),
        conexoes: Vec::new(),
        executaveis: Vec::new(),
        vistas: 0,
        nao_vistas: Vec::new(),
        completo: true,
    };
    std::fs::read_dir(pasta)?;
    let mut assinaturas = 0;
    let andar = WalkDir::new(pasta)
        .min_depth(1)
        .max_depth(l.profundidade)
        .sort_by_file_name();
    for entrada in andar {
        if achado.vistas >= l.entradas || inicio.elapsed() >= l.prazo {
            achado.completo = false;
            break;
        }
        achado.vistas += 1;
        let entrada = match entrada {
            Ok(e) => e,
            Err(e) => {
                achado.completo = false;
                if achado.nao_vistas.len() < MAX_LISTA {
                    achado
                        .nao_vistas
                        .push(e.path().map_or_else(String::new, |p| relativo(pasta, p)));
                }
                continue;
            }
        };
        let caminho = entrada.path();
        if entrada.file_type().is_dir() {
            // O limite de profundidade corta calado: aqui ele aparece.
            achado.completo &= entrada.depth() < l.profundidade;
            continue;
        }
        if !entrada.file_type().is_file() {
            continue;
        }
        let onde = relativo(pasta, caminho);
        let ext = extensao(caminho);
        match ext.as_str() {
            "exe" if achado.executaveis.len() < MAX_LISTA => achado.executaveis.push(onde.clone()),
            "ini" | "config" | "udl" | "cfg" | "conf" | "properties" | "xml" | "json" => {
                achado.ler_config(caminho, &onde);
            }
            _ => {}
        }
        let pelo_nome = pelo_nome(caminho, &ext);
        let tamanho = entrada.metadata().map_or(0, |m| m.len());
        // Muito programa dá a extensão dele ao banco (`loja.fossil`): o tamanho em páginas entrega.
        let paginado = tamanho > 0 && tamanho % 512 == 0;
        let vale_abrir = pelo_nome.is_some()
            || (tamanho >= 512 && matches!(ext.as_str(), "" | "db" | "dat" | "data"))
            || (paginado && !matches!(ext.as_str(), "exe" | "dll" | "ocx" | "bpl" | "msi"));
        let mut pela_assinatura = None;
        if vale_abrir {
            if assinaturas < MAX_ASSINATURAS {
                assinaturas += 1;
                pela_assinatura = assinatura(caminho, &ext);
            } else {
                achado.completo = false;
            }
        }
        // O conteúdo vale mais que o nome.
        let (motor, forca, motivo) = match (pela_assinatura, pelo_nome) {
            (Some(Motor::Dbase), Some((Motor::Oracle, _))) => (
                Motor::Oracle,
                Forca::Provavel,
                "arquivo de dados com control01.ctl ao lado",
            ),
            (Some(m), _) => (m, Forca::Certa, "o começo do arquivo é deste banco"),
            (None, Some((m, motivo))) => (m, Forca::Provavel, motivo),
            (None, None) => continue,
        };
        achado.rastros.push(Rastro {
            motor,
            forca,
            onde,
            motivo: motivo.to_string(),
        });
    }
    Ok(achado)
}

fn relativo(pasta: &Path, p: &Path) -> String {
    p.strip_prefix(pasta)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

fn extensao(p: &Path) -> String {
    p.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

/// Existe um vizinho com um destes nomes, em maiúsculas ou minúsculas?
fn ao_lado(p: &Path, nomes: &[&str]) -> bool {
    nomes.iter().any(|n| {
        [
            n.to_string(),
            n.to_ascii_lowercase(),
            n.to_ascii_uppercase(),
        ]
        .iter()
        .any(|n| p.with_file_name(n).is_file())
    })
}

/// O motor que uma extensão promete.
pub(crate) fn da_extensao(ext: &str) -> Option<Motor> {
    Some(match ext {
        "mdf" | "ndf" | "ldf" => Motor::SqlServer,
        "fdb" | "gdb" => Motor::Firebird,
        "btr" => Motor::Btrieve,
        "mdb" => Motor::AccessAntigo,
        "accdb" => Motor::AccessNovo,
        "dbf" => Motor::Dbase,
        "sqlite" | "sqlite3" | "db3" => Motor::Sqlite,
        "ibd" | "frm" | "myd" => Motor::Mysql,
        _ => return None,
    })
}

fn pelo_nome(p: &Path, ext: &str) -> Option<(Motor, &'static str)> {
    let nome = p.file_name()?.to_string_lossy().to_ascii_lowercase();
    match nome.as_str() {
        "pg_version" => return Some((Motor::Postgres, "pasta de dados do Postgres")),
        "ibdata1" => return Some((Motor::Mysql, "arquivo de dados do MySQL")),
        "cache.dat" | "iris.dat" => return Some((Motor::Cache, "arquivo de dados do Caché")),
        "tnsnames.ora" => return Some((Motor::Oracle, "configuração do cliente Oracle")),
        _ => {}
    }
    if nome.ends_with("-wal") || nome.ends_with("-shm") {
        return Some((Motor::Sqlite, "arquivo que só o SQLite cria"));
    }
    match ext {
        "db" => {
            let log = p.with_extension("log");
            ao_lado(p, &[&log.file_name()?.to_string_lossy()])
                .then_some((Motor::SqlAnywhere, "arquivo .db com .log de mesmo nome"))
        }
        "dat" => ao_lado(p, &["FILE.DDF", "FIELD.DDF"])
            .then_some((Motor::Btrieve, "FILE.DDF ou FIELD.DDF na pasta")),
        "dbf" if ao_lado(p, &["control01.ctl"]) => {
            Some((Motor::Oracle, "control01.ctl na mesma pasta"))
        }
        _ => da_extensao(ext).map(|m| (m, "extensão do arquivo")),
    }
}

fn assinatura(p: &Path, ext: &str) -> Option<Motor> {
    let mut b = Vec::new();
    File::open(p).ok()?.take(4096).read_to_end(&mut b).ok()?;
    let u16_em = |i: usize| Some(u16::from_le_bytes([*b.get(i)?, *b.get(i + 1)?]));
    if b.starts_with(b"SQLite format 3\0") {
        return Some(Motor::Sqlite);
    }
    if b.get(4..)?.starts_with(b"Standard Jet DB\0") {
        return Some(Motor::AccessAntigo);
    }
    if b.get(4..)?.starts_with(b"Standard ACE DB\0") {
        return Some(Motor::AccessNovo);
    }
    let (pagina, ods) = (u16_em(0x10)?, u16_em(0x12)?);
    if b[0] == 1
        && matches!(pagina, 1024 | 2048 | 4096 | 8192 | 16384 | 32768)
        && ods & 0x8000 != 0
        && (10..=14).contains(&(ods & 0x7FF))
    {
        return Some(Motor::Firebird);
    }
    match ext {
        "mdf" | "ndf" if b[..2] == [0x01, 0x0F] => Some(Motor::SqlServer),
        "dbf"
            if matches!(b[0], 0x03 | 0x30..=0x32 | 0x83 | 0x8B | 0xF5 | 0xFB)
                && (1..=12).contains(&b[2])
                && (1..=31).contains(&b[3])
                && u16_em(8)? >= 33 =>
        {
            Some(Motor::Dbase)
        }
        _ => None,
    }
}

impl Achado {
    fn ler_config(&mut self, caminho: &Path, onde: &str) {
        let mut b = Vec::new();
        let lido = File::open(caminho).and_then(|f| f.take(MAX_CONFIG + 1).read_to_end(&mut b));
        if lido.is_err() || b.len() as u64 > MAX_CONFIG {
            self.completo = false;
            return;
        }
        for c in conexoes::no_texto(onde, &conexoes::decodificar(&b)) {
            if let Some(motor) = c.motor {
                self.rastros.push(Rastro {
                    motor,
                    forca: Forca::Provavel,
                    onde: onde.to_string(),
                    motivo: "configuração do programa".to_string(),
                });
            }
            if !self.conexoes.contains(&c) {
                self.conexoes.push(c);
            }
        }
    }

    /// A maior certeza de cada motor, as mais fortes primeiro.
    pub fn motores(&self) -> Vec<(Motor, Forca)> {
        let mut mapa: BTreeMap<Motor, Forca> = BTreeMap::new();
        for r in &self.rastros {
            let e = mapa.entry(r.motor).or_insert(r.forca);
            if r.forca > *e {
                *e = r.forca;
            }
        }
        let mut v: Vec<(Motor, Forca)> = mapa.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        v
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn pasta() -> TempDir {
        TempDir::new().unwrap()
    }

    fn arquivo(dir: &Path, nome: &str, bytes: &[u8]) {
        let p = dir.join(nome);
        if let Some(pai) = p.parent() {
            fs::create_dir_all(pai).unwrap();
        }
        fs::write(p, bytes).unwrap();
    }

    fn sqlite() -> Vec<u8> {
        let mut v = b"SQLite format 3\0".to_vec();
        v.resize(512, 0);
        v
    }

    fn jet() -> Vec<u8> {
        let mut v = vec![0u8; 512];
        v[4..20].copy_from_slice(b"Standard Jet DB\0");
        v
    }

    fn ace() -> Vec<u8> {
        let mut v = vec![0u8; 512];
        v[4..20].copy_from_slice(b"Standard ACE DB\0");
        v
    }

    fn firebird() -> Vec<u8> {
        let mut v = vec![0u8; 512];
        v[0] = 0x01;
        v[0x10..0x12].copy_from_slice(&1024u16.to_le_bytes());
        v[0x12..0x14].copy_from_slice(&(0x8000u16 | 12).to_le_bytes());
        v
    }

    fn mdf() -> Vec<u8> {
        let mut v = vec![0u8; 512];
        v[0] = 0x01;
        v[1] = 0x0F;
        v
    }

    fn dbase() -> Vec<u8> {
        let mut v = vec![0u8; 512];
        v[0] = 0x03;
        v[2] = 1;
        v[3] = 1;
        v[8..0x0A].copy_from_slice(&64u16.to_le_bytes());
        v
    }

    fn tem(achado: &Achado, motor: Motor, forca: Forca) -> bool {
        achado
            .rastros
            .iter()
            .any(|r| r.motor == motor && r.forca == forca)
    }

    #[test]
    fn assinaturas() {
        let d = pasta();
        arquivo(d.path(), "a.sqlite", &sqlite());
        arquivo(d.path(), "b.mdb", &jet());
        arquivo(d.path(), "c.accdb", &ace());
        arquivo(d.path(), "d.fdb", &firebird());
        arquivo(d.path(), "e.mdf", &mdf());
        arquivo(d.path(), "f.dbf", &dbase());
        let a = varrer(d.path(), &Limites::default()).unwrap();
        assert!(tem(&a, Motor::Sqlite, Forca::Certa));
        assert!(tem(&a, Motor::AccessAntigo, Forca::Certa));
        assert!(tem(&a, Motor::AccessNovo, Forca::Certa));
        assert!(tem(&a, Motor::Firebird, Forca::Certa));
        assert!(tem(&a, Motor::SqlServer, Forca::Certa));
        assert!(tem(&a, Motor::Dbase, Forca::Certa));
    }

    #[test]
    fn db_com_log_eh_sqlanywhere() {
        let d = pasta();
        arquivo(d.path(), "x.db", &[0u8; 512]);
        arquivo(d.path(), "x.log", &[0u8; 16]);
        let a = varrer(d.path(), &Limites::default()).unwrap();
        assert!(tem(&a, Motor::SqlAnywhere, Forca::Provavel));
    }

    #[test]
    fn dbf_oracle_com_control() {
        let d = pasta();
        arquivo(d.path(), "sub/control01.ctl", b"");
        arquivo(d.path(), "sub/tabela.dbf", &[0u8; 512]);
        let a = varrer(d.path(), &Limites::default()).unwrap();
        assert_eq!(a.motores(), [(Motor::Oracle, Forca::Provavel)]);
    }

    #[test]
    fn banco_com_a_extensao_do_programa() {
        let d = pasta();
        arquivo(d.path(), "loja.fossil", &sqlite());
        arquivo(d.path(), "texto.fossil", &[b'a'; 512]);
        let a = varrer(d.path(), &Limites::default()).unwrap();
        let achados: Vec<_> = a
            .rastros
            .iter()
            .map(|r| (r.motor, r.onde.as_str()))
            .collect();
        assert_eq!(achados, [(Motor::Sqlite, "loja.fossil")]);
    }

    #[test]
    fn mdb_que_e_sqlite() {
        let d = pasta();
        arquivo(d.path(), "falso.mdb", &sqlite());
        let a = varrer(d.path(), &Limites::default()).unwrap();
        assert!(tem(&a, Motor::Sqlite, Forca::Certa));
        assert_eq!(a.rastros.len(), 1);
    }

    #[test]
    fn limite_de_entradas() {
        let d = pasta();
        for i in 0..10 {
            arquivo(d.path(), &format!("f{i}.txt"), b"x");
        }
        let l = Limites {
            entradas: 3,
            ..Default::default()
        };
        let a = varrer(d.path(), &l).unwrap();
        assert!(!a.completo);
    }

    #[test]
    fn config_com_conexao() {
        let d = pasta();
        arquivo(
            d.path(),
            "app.ini",
            b"Provider=SQLNCLI11;Server=localhost;Database=meu;User Id=sa;Password=x",
        );
        let a = varrer(d.path(), &Limites::default()).unwrap();
        assert!(!a.conexoes.is_empty());
        assert!(tem(&a, Motor::SqlServer, Forca::Provavel));
    }
}
