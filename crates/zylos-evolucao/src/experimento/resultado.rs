//! O resultado do comando medido (F98.2): linhas da saída, arquivos e bancos SQLite viram um
//! texto só, que a [`zylos_medicao::resultado::Regua`] confere com o do original.

use std::fmt::Write as _;
use std::path::Path;

use rusqlite::{types::ValueRef, Connection, OpenFlags};
use sha2::{Digest, Sha256};

use super::alvo::Alvo;

/// Apaga o que a execução anterior gravou: um comando que deixa de gravar não pode passar com o
/// arquivo velho.
pub fn limpar(alvo: &Alvo, raiz: &Path) -> Result<(), String> {
    let bancos = alvo
        .bancos_resultado
        .iter()
        .flat_map(|b| [format!("{b}-wal"), format!("{b}-shm")]);
    for rel in alvo.gravados().cloned().chain(bancos) {
        match std::fs::remove_file(raiz.join(&rel)) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("não consegui apagar o resultado antigo {rel}: {e}")),
        }
    }
    Ok(())
}

/// Junta o resultado de uma execução num texto e apaga os arquivos dele.
pub fn colher(alvo: &Alvo, raiz: &Path, stdout: &str) -> Result<String, String> {
    let mut t = String::new();
    if let Some(prefixo) = &alvo.prefixo_resultado {
        for l in stdout.lines().filter(|l| l.trim().starts_with(prefixo)) {
            t.push_str(l.trim());
            t.push('\n');
        }
    }
    for rel in &alvo.arquivos_resultado {
        let bytes = std::fs::read(raiz.join(rel))
            .map_err(|e| format!("o comando não gravou o resultado {rel}: {e}"))?;
        let _ = writeln!(t, "arquivo {rel}");
        match String::from_utf8(bytes) {
            Ok(texto) => {
                t.push_str(&texto);
                t.push('\n');
            }
            Err(e) => {
                let _ = writeln!(t, "sha256 {}", hex::encode(Sha256::digest(e.as_bytes())));
            }
        }
    }
    for rel in &alvo.bancos_resultado {
        let _ = writeln!(t, "banco {rel}");
        despejar(&raiz.join(rel), &mut t)
            .map_err(|e| format!("não consegui ler o banco de resultado {rel}: {e}"))?;
    }
    limpar(alvo, raiz)?;
    Ok(t)
}

/// Escreve o conteúdo do banco: cada tabela com o que a cria e as linhas ordenadas, para a ordem
/// de gravação não contar.
fn despejar(banco: &Path, t: &mut String) -> rusqlite::Result<()> {
    let c = Connection::open_with_flags(banco, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    let tabelas: Vec<(String, String)> = c
        .prepare(
            "SELECT name, coalesce(sql, '') FROM sqlite_schema \
             WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )?
        .query_map([], |l| Ok((l.get(0)?, l.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (nome, sql) in tabelas {
        let _ = writeln!(t, "tabela {}", uma_linha(&sql));
        let mut q = c.prepare(&format!("SELECT * FROM \"{}\"", nome.replace('"', "\"\"")))?;
        let colunas = q.column_count();
        let mut linhas = Vec::new();
        let mut cursor = q.query([])?;
        while let Some(l) = cursor.next()? {
            let mut texto = String::new();
            for i in 0..colunas {
                let _ = match l.get_ref(i)? {
                    ValueRef::Null => write!(texto, "|nulo"),
                    ValueRef::Integer(v) => write!(texto, "|{v}"),
                    ValueRef::Real(v) => write!(texto, "|{v:?}"),
                    ValueRef::Text(v) => {
                        write!(texto, "|{}", uma_linha(&String::from_utf8_lossy(v)))
                    }
                    ValueRef::Blob(v) => {
                        write!(texto, "|sha256 {}", hex::encode(Sha256::digest(v)))
                    }
                };
            }
            linhas.push(texto);
        }
        linhas.sort();
        for l in linhas {
            t.push_str(&l);
            t.push('\n');
        }
    }
    Ok(())
}

/// Escapa a quebra de linha, para um valor não virar duas linhas.
fn uma_linha(v: &str) -> String {
    v.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn alvo(extra: &str) -> Alvo {
        toml::from_str(&format!(
            "nome = \"t\"\nobjetivo = \"t\"\ncomando = [\"x\"]\nprefixo_nota = \"nota:\"\n\
             direcao = \"menor\"\neditaveis = [\"src/\"]\n{extra}"
        ))
        .unwrap()
    }

    #[test]
    fn junta_linhas_e_arquivos_e_apaga() {
        let d = tempfile::tempdir().unwrap();
        let a = alvo("prefixo_resultado = \"r:\"\narquivos_resultado = [\"s.txt\", \"s.bin\"]");
        std::fs::write(d.path().join("s.txt"), "dois").unwrap();
        std::fs::write(d.path().join("s.bin"), [0xff, 0xfe]).unwrap();
        let t = colher(&a, d.path(), "nota: 1\n r: 5\nlixo").unwrap();
        assert!(
            t.starts_with("r: 5\narquivo s.txt\ndois\narquivo s.bin\nsha256 "),
            "{t}"
        );
        assert!(!t.contains("nota") && !t.contains("lixo"));
        assert!(!d.path().join("s.txt").exists());
        // Não gravou de novo: é falha, não resultado vazio.
        assert!(colher(&a, d.path(), "").unwrap_err().contains("s.txt"));
    }

    #[test]
    fn banco_ignora_a_ordem_e_ve_a_diferenca() {
        let d = tempfile::tempdir().unwrap();
        let a = alvo("bancos_resultado = [\"b.db\"]");
        let gravar = |valores: &str| {
            let c = Connection::open(d.path().join("b.db")).unwrap();
            c.execute_batch(&format!(
                "PRAGMA journal_mode = WAL; CREATE TABLE n (t TEXT, v REAL); \
                 INSERT INTO n VALUES {valores};"
            ))
            .unwrap();
            drop(c);
            colher(&a, d.path(), "").unwrap()
        };
        let um = gravar("('a', 1.5), ('b\nc', NULL)");
        assert!(um.contains("|a|1.5\n|b\\nc|nulo\n"), "{um}");
        assert_eq!(um, gravar("('b\nc', NULL), ('a', 1.5)"));
        assert_ne!(um, gravar("('a', 1.5)"));
    }
}
