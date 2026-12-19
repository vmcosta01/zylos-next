//! F18.4: backup e restauração da pasta de dados.
//!
//! O backup é um `.zip` com:
//! - cada banco (`*.db`) copiado com `VACUUM INTO` (cópia consistente com o gateway rodando);
//! - os outros arquivos da pasta (bots, fluxos, `cofre.senha`, configurações), menos o que é
//!   cache ou se baixa de novo (`modelos/`, `runtimes/`, `espacos/`, `backups/`, `atualizacao/`, logs, `-wal`
//!   e `-shm`);
//! - `manifesto.json`: formato, versão do zylos, data e o `user_version` de cada banco.
//!
//! O `.zip` leva o `cofre.senha` (sem ela o cofre não abre na restauração): guarde o backup
//! como se guarda a senha.
//!
//! Restaurar confere o manifesto, recusa backup de uma versão mais nova do zylos (downgrade
//! dos bancos), guarda a pasta atual ao lado (`<pasta>.antes-<data>`) e só então extrai.
//! Restaurar é com o gateway parado: `zylos-gateway dados restaurar <arquivo.zip>`.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Formato do manifesto.
pub const FORMATO: u32 = 1;
const MANIFESTO: &str = "manifesto.json";
const PASTAS_FORA: &[&str] = &[
    "modelos",
    "runtimes",
    "espacos",
    "backups",
    "logs",
    "tmp",
    // F20.6: binários novos que o zylos-daemon vai instalar (centenas de MB, se baixam de novo).
    "atualizacao",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Banco {
    pub nome: String,
    pub user_version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Manifesto {
    pub formato: u32,
    pub versao_zylos: String,
    pub criado_em: String,
    pub bancos: Vec<Banco>,
    pub arquivos: usize,
}

fn fora(rel: &Path) -> bool {
    let s = rel.to_string_lossy();
    if s.ends_with("-wal") || s.ends_with("-shm") || s.ends_with("-journal") {
        return true;
    }
    rel.components()
        .next()
        .is_some_and(|c| PASTAS_FORA.contains(&c.as_os_str().to_string_lossy().as_ref()))
}

fn arquivos(raiz: &Path, dir: &Path, v: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        let t = e.file_type()?;
        let p = e.path();
        let rel = p.strip_prefix(raiz).unwrap_or(&p).to_path_buf();
        if t.is_symlink() || fora(&rel) {
            continue;
        }
        if t.is_dir() {
            arquivos(raiz, &p, v)?;
        } else if t.is_file() {
            v.push(rel);
        }
    }
    Ok(())
}

fn nome_zip(rel: &Path) -> String {
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// `<pasta>/backups/zylos-<AAAAMMDD-HHMMSS>.zip`.
pub fn destino_padrao(pasta: &Path) -> PathBuf {
    let ts = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    pasta.join("backups").join(format!("zylos-{ts}.zip"))
}

/// Cria o backup de `pasta` em `destino` (um `.zip`).
pub fn fazer(pasta: &Path, destino: &Path) -> Result<Manifesto, String> {
    let mut lista = Vec::new();
    arquivos(pasta, pasta, &mut lista).map_err(|e| format!("{}: {e}", pasta.display()))?;
    lista.sort();
    let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
    if let Some(m) = destino.parent() {
        std::fs::create_dir_all(m).map_err(|e| e.to_string())?;
    }
    let f = std::fs::File::create(destino).map_err(|e| format!("{}: {e}", destino.display()))?;
    let mut z = zip::ZipWriter::new(f);
    let op = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .large_file(true);
    let mut bancos = Vec::new();
    let mut n = 0;
    for rel in &lista {
        let origem = pasta.join(rel);
        // O próprio destino pode estar dentro da pasta (backups/ fica fora, mas por garantia).
        if origem == destino {
            continue;
        }
        let eh_banco = rel.extension().is_some_and(|x| x == "db");
        let ler_de = if eh_banco {
            let copia = tmp.path().join(format!("b{n}.db"));
            let c = rusqlite::Connection::open_with_flags(
                &origem,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )
            .map_err(|e| format!("{}: {e}", rel.display()))?;
            c.busy_timeout(std::time::Duration::from_secs(5))
                .map_err(|e| e.to_string())?;
            c.execute("VACUUM INTO ?1", [copia.to_string_lossy()])
                .map_err(|e| format!("{}: {e}", rel.display()))?;
            let uv: i64 = c
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap_or(0);
            bancos.push(Banco {
                nome: nome_zip(rel),
                user_version: uv,
            });
            copia
        } else {
            origem
        };
        z.start_file(nome_zip(rel), op).map_err(|e| e.to_string())?;
        let mut r = std::fs::File::open(&ler_de).map_err(|e| format!("{}: {e}", rel.display()))?;
        std::io::copy(&mut r, &mut z).map_err(|e| e.to_string())?;
        n += 1;
    }
    let m = Manifesto {
        formato: FORMATO,
        versao_zylos: env!("CARGO_PKG_VERSION").into(),
        criado_em: chrono::Utc::now().to_rfc3339(),
        bancos,
        arquivos: n,
    };
    z.start_file(MANIFESTO, op).map_err(|e| e.to_string())?;
    z.write_all(&serde_json::to_vec_pretty(&m).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    z.finish().map_err(|e| e.to_string())?;
    Ok(m)
}

/// 63.18: pasta dos marcadores de verificação, dentro da pasta de dados.
pub fn pasta_marcadores(pasta: &Path) -> PathBuf {
    pasta.join("marcadores")
}

/// Nome da verificação do backup no marcador.
pub const VERIFICACAO_BACKUP: &str = "backup";

/// 63.18: faz o backup, confere que o `.zip` abre com o mesmo manifesto e grava o marcador
/// (verificou ok ou verificou e falhou). Sem marcador recente, a saúde detalhada avisa.
pub fn fazer_e_marcar(pasta: &Path, destino: &Path) -> Result<Manifesto, String> {
    let r = fazer(pasta, destino).and_then(|m| {
        let lido = manifesto(destino)?;
        if lido == m {
            Ok(m)
        } else {
            Err("o manifesto lido de volta do backup não bate com o gravado".into())
        }
    });
    let estado = zylos_sentinel::marcador::Estado::Verificou { ok: r.is_ok() };
    if let Err(e) =
        zylos_sentinel::marcador::gravar(&pasta_marcadores(pasta), VERIFICACAO_BACKUP, estado)
    {
        tracing::warn!("não gravei o marcador do backup: {e}");
    }
    r
}

/// `a.b.c[-x]` → (a, b, c); o que não for número conta 0.
fn versao(v: &str) -> (u64, u64, u64) {
    let base = v.split(['-', '+']).next().unwrap_or("");
    let mut p = base.split('.').map(|x| x.parse::<u64>().unwrap_or(0));
    (
        p.next().unwrap_or(0),
        p.next().unwrap_or(0),
        p.next().unwrap_or(0),
    )
}

/// Lê só o manifesto do backup.
pub fn manifesto(arquivo: &Path) -> Result<Manifesto, String> {
    let f = std::fs::File::open(arquivo).map_err(|e| format!("{}: {e}", arquivo.display()))?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| format!("não é um backup do zylos: {e}"))?;
    let mut s = String::new();
    z.by_name(MANIFESTO)
        .map_err(|_| "backup sem manifesto.json".to_string())?
        .read_to_string(&mut s)
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| format!("manifesto inválido: {e}"))
}

/// Restaura `arquivo` em `pasta`. A pasta atual (se existir e não estiver vazia) vai para
/// `<pasta>.antes-<data>`; devolve esse caminho.
pub fn restaurar(arquivo: &Path, pasta: &Path) -> Result<(Manifesto, Option<PathBuf>), String> {
    let m = manifesto(arquivo)?;
    if m.formato > FORMATO {
        return Err(format!(
            "backup no formato {} (este zylos lê até o {FORMATO}); atualize o zylos",
            m.formato
        ));
    }
    if versao(&m.versao_zylos) > versao(env!("CARGO_PKG_VERSION")) {
        return Err(format!(
            "backup da versão {} do zylos, mais nova que esta ({}): restaurar voltaria os \
             bancos para trás; atualize o zylos primeiro",
            m.versao_zylos,
            env!("CARGO_PKG_VERSION")
        ));
    }
    let f = std::fs::File::open(arquivo).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    // Extrai ao lado e troca no fim: uma falha no meio não deixa a pasta pela metade.
    let mae = pasta.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(mae).map_err(|e| e.to_string())?;
    let nova = tempfile::Builder::new()
        .prefix(".zylos-restaurando-")
        .tempdir_in(mae)
        .map_err(|e| e.to_string())?;
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        let nome = e.name().map_err(|e| e.to_string())?.into_owned();
        if nome == MANIFESTO || e.is_dir() {
            continue;
        }
        let Some(rel) = e.enclosed_name() else {
            return Err(format!("caminho recusado no backup: {nome}"));
        };
        let alvo = nova.path().join(rel);
        if let Some(p) = alvo.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let mut w = std::fs::File::create(&alvo).map_err(|e| e.to_string())?;
        std::io::copy(&mut e, &mut w).map_err(|e| e.to_string())?;
    }
    let antes = if pasta.exists()
        && std::fs::read_dir(pasta)
            .map(|mut d| d.next().is_some())
            .unwrap_or(false)
    {
        let a = PathBuf::from(format!(
            "{}.antes-{}",
            pasta.display(),
            chrono::Utc::now().format("%Y%m%d-%H%M%S")
        ));
        std::fs::rename(pasta, &a).map_err(|e| format!("guardar a pasta atual: {e}"))?;
        Some(a)
    } else {
        let _ = std::fs::remove_dir(pasta);
        None
    };
    let nova = nova.keep();
    std::fs::rename(&nova, pasta).map_err(|e| format!("pôr a pasta restaurada no lugar: {e}"))?;
    Ok((m, antes))
}

/// F18.4: `zylos-gateway dados backup [saida.zip]` e `zylos-gateway dados restaurar <arquivo.zip>`.
/// Devolve `None` se os argumentos não são deste comando (o gateway sobe normal), ou o código
/// de saída. Restaurar pede o gateway parado: a pasta antiga vira `<pasta>.antes-<data>`.
pub fn linha_de_comando(args: &[String]) -> Option<i32> {
    if args.first().map(String::as_str) != Some("dados") {
        return None;
    }
    let pasta = zylos_pensar::casa_zylos(&|n| std::env::var(n).ok());
    let r = match (args.get(1).map(String::as_str), args.get(2)) {
        (Some("backup"), saida) => {
            let destino = saida
                .map(PathBuf::from)
                .unwrap_or_else(|| destino_padrao(&pasta));
            fazer_e_marcar(&pasta, &destino).map(|m| {
                format!(
                    "backup feito: {} ({} bancos, {} arquivos)",
                    destino.display(),
                    m.bancos.len(),
                    m.arquivos
                )
            })
        }
        (Some("restaurar"), Some(arq)) => restaurar(Path::new(arq), &pasta).map(|(m, antes)| {
            let antes = antes
                .map(|a| format!("; a pasta anterior ficou em {}", a.display()))
                .unwrap_or_default();
            format!(
                "restaurado em {} (backup da versão {}){antes}",
                pasta.display(),
                m.versao_zylos
            )
        }),
        _ => Err(
            "uso: zylos-gateway dados backup [saida.zip] | dados restaurar <arquivo.zip>".into(),
        ),
    };
    Some(match r {
        Ok(msg) => {
            println!("{msg}");
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pasta_com_dados(d: &Path) {
        let c = rusqlite::Connection::open(d.join("metas.db")).unwrap();
        c.query_row("PRAGMA journal_mode=WAL", [], |_| Ok(()))
            .unwrap();
        c.execute_batch(
            "PRAGMA user_version = 3; CREATE TABLE t(x); INSERT INTO t VALUES ('lançar a 2.0');",
        )
        .unwrap();
        std::fs::create_dir_all(d.join("bots/analista")).unwrap();
        std::fs::write(d.join("bots/analista/bot.toml"), "provedor = \"x\"\n").unwrap();
        std::fs::create_dir_all(d.join("modelos")).unwrap();
        std::fs::write(d.join("modelos/grande.onnx"), vec![0u8; 1024]).unwrap();
        // A conexão fica aberta (com o -wal cheio) durante o backup, como no gateway.
        std::mem::forget(c);
    }

    #[test]
    fn backup_deixa_marcador_e_a_saude_so_aceita_o_recente() {
        let a = tempfile::tempdir().unwrap();
        pasta_com_dados(a.path());
        let agora = chrono::Utc::now();
        // Sem backup ainda: sem prova, alerta.
        let v = crate::saude::verificacoes(a.path(), agora);
        assert_eq!(v["backup"]["reason"], "marcador_ausente", "{v}");
        fazer_e_marcar(a.path(), &a.path().join("backups/z.zip")).unwrap();
        let v = crate::saude::verificacoes(a.path(), agora + chrono::Duration::minutes(1));
        assert_eq!(v["backup"]["reason"], "verificou", "{v}");
        let velho = agora + chrono::Duration::days(crate::saude::BACKUP_IDADE_MAXIMA_DIAS + 1);
        let v = crate::saude::verificacoes(a.path(), velho);
        assert_eq!(v["backup"]["reason"], "verificacao_parou", "{v}");
        // Backup que falha deixa marcador de falha.
        assert!(fazer_e_marcar(a.path(), Path::new("/proc/nao/da/z.zip")).is_err());
        let v = crate::saude::verificacoes(a.path(), agora + chrono::Duration::minutes(2));
        assert_eq!(v["backup"]["reason"], "verificacao_falhou", "{v}");
    }

    #[test]
    fn backup_e_restauracao_entre_duas_pastas() {
        let a = tempfile::tempdir().unwrap();
        pasta_com_dados(a.path());
        let zip = a.path().join("backups/zylos.zip");
        let m = fazer(a.path(), &zip).unwrap();
        assert_eq!(m.formato, FORMATO);
        assert_eq!(
            m.bancos,
            vec![Banco {
                nome: "metas.db".into(),
                user_version: 3
            }]
        );
        assert_eq!(m.arquivos, 2, "banco e bot; modelos/ e backups/ ficam fora");
        assert_eq!(manifesto(&zip).unwrap(), m);

        let b = tempfile::tempdir().unwrap();
        let destino = b.path().join("dados");
        std::fs::create_dir_all(&destino).unwrap();
        std::fs::write(destino.join("velho.txt"), "x").unwrap();
        let (_, antes) = restaurar(&zip, &destino).unwrap();
        let antes = antes.expect("a pasta anterior fica guardada");
        assert!(antes.join("velho.txt").is_file());
        assert!(!destino.join("velho.txt").exists());
        assert!(destino.join("bots/analista/bot.toml").is_file());
        assert!(!destino.join("modelos").exists());
        let c = rusqlite::Connection::open(destino.join("metas.db")).unwrap();
        let x: String = c.query_row("SELECT x FROM t", [], |r| r.get(0)).unwrap();
        assert_eq!(x, "lançar a 2.0");
        let uv: i64 = c
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(uv, 3);
    }

    #[test]
    fn recusa_backup_de_versao_mais_nova() {
        let a = tempfile::tempdir().unwrap();
        pasta_com_dados(a.path());
        let zip = a.path().join("b.zip");
        fazer(a.path(), &zip).unwrap();
        // Reescreve o manifesto com uma versão do futuro.
        let mut m = manifesto(&zip).unwrap();
        m.versao_zylos = "99.0.0".into();
        let novo = a.path().join("futuro.zip");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&novo).unwrap());
        z.start_file(MANIFESTO, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(&serde_json::to_vec(&m).unwrap()).unwrap();
        z.finish().unwrap();
        let destino = a.path().join("restaurado");
        let e = restaurar(&novo, &destino).unwrap_err();
        assert!(e.contains("mais nova"), "{e}");
        assert!(!destino.exists(), "nada mudou");
    }

    #[test]
    fn recusa_caminho_para_fora() {
        let a = tempfile::tempdir().unwrap();
        let zip = a.path().join("mau.zip");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&zip).unwrap());
        let op = zip::write::SimpleFileOptions::default();
        z.start_file(MANIFESTO, op).unwrap();
        z.write_all(
            &serde_json::to_vec(&Manifesto {
                formato: 1,
                versao_zylos: "0.0.1".into(),
                criado_em: String::new(),
                bancos: vec![],
                arquivos: 1,
            })
            .unwrap(),
        )
        .unwrap();
        z.start_file("../fora.txt", op).unwrap();
        z.write_all(b"x").unwrap();
        z.finish().unwrap();
        let e = restaurar(&zip, &a.path().join("d")).unwrap_err();
        assert!(e.contains("recusado"), "{e}");
        assert!(!a.path().join("fora.txt").exists());
    }

    #[test]
    fn compara_versoes() {
        assert!(versao("1.10.0") > versao("1.9.9"));
        assert_eq!(versao("1.1.0-beta.1"), (1, 1, 0));
    }
}
