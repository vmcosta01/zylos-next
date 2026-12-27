//! De quem é uma pasta: só quem a marcou pode apagá-la (F39.31).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Marca de dono de uma pasta, gravada ao lado dela.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dono {
    pub tipo: String,
    pub id: String,
    pub criado_em: String,
}

/// Erros de posse. Nada é apagado quando um erro é devolvido.
#[derive(Debug, Error)]
pub enum ErroPosse {
    /// A pasta não tem marca de dono.
    #[error("sem marca de dono em {0:?}: nada foi apagado")]
    SemMarca(PathBuf),
    /// A marca pertence a outro dono.
    #[error("a pasta {pasta:?} pertence a {tipo}/{id}: nada foi apagado")]
    DeOutro {
        pasta: PathBuf,
        tipo: String,
        id: String,
    },
    /// A pasta ou a marca é um link simbólico, ou não é o que devia ser.
    #[error("a pasta ou a marca de {0:?} é um link simbólico ou não é o que devia ser: nada foi apagado")]
    Link(PathBuf),
    /// A marca não pôde ser lida ou não é válida.
    #[error("a marca de {pasta:?} não pôde ser lida ({causa}): nada foi apagado")]
    Ilegivel { pasta: PathBuf, causa: String },
    /// Erro de entrada e saída.
    #[error("erro de entrada e saída em {caminho:?}: {fonte}")]
    Io {
        caminho: PathBuf,
        #[source]
        fonte: std::io::Error,
    },
}

/// Caminho da marca de dono de `pasta`: `/x/abc` vira `/x/abc.dono.json`.
fn caminho_marca(pasta: &Path) -> PathBuf {
    let mut nome = pasta
        .file_name()
        .map(|nome| nome.to_os_string())
        .unwrap_or_default();
    nome.push(".dono.json");
    pasta.with_file_name(nome)
}

/// Lê a marca de `pasta`, sem seguir links simbólicos.
fn ler_marca(pasta: &Path) -> Result<Option<Dono>, ErroPosse> {
    let marca = caminho_marca(pasta);
    let metadados = match fs::symlink_metadata(&marca) {
        Ok(metadados) => metadados,
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(fonte) => {
            return Err(ErroPosse::Io {
                caminho: marca,
                fonte,
            })
        }
    };
    if metadados.file_type().is_symlink() || !metadados.is_file() {
        return Err(ErroPosse::Link(pasta.to_path_buf()));
    }
    let conteudo = fs::read_to_string(&marca).map_err(|fonte| ErroPosse::Io {
        caminho: marca,
        fonte,
    })?;
    let dono: Dono = serde_json::from_str(&conteudo).map_err(|erro| ErroPosse::Ilegivel {
        pasta: pasta.to_path_buf(),
        causa: erro.to_string(),
    })?;
    Ok(Some(dono))
}

/// Apaga a marca de `pasta`, se ainda está lá.
fn tirar_marca(pasta: &Path) -> Result<(), ErroPosse> {
    let marca = caminho_marca(pasta);
    match fs::remove_file(&marca) {
        Ok(()) => Ok(()),
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(fonte) => Err(ErroPosse::Io {
            caminho: marca,
            fonte,
        }),
    }
}

/// Confere a marca de `pasta` com `tipo` e `id`, sem apagar nada.
fn conferir_marca(pasta: &Path, tipo: &str, id: &str) -> Result<(), ErroPosse> {
    match ler_marca(pasta)? {
        None => Err(ErroPosse::SemMarca(pasta.to_path_buf())),
        Some(dono) if dono.tipo == tipo && dono.id == id => Ok(()),
        Some(dono) => Err(ErroPosse::DeOutro {
            pasta: pasta.to_path_buf(),
            tipo: dono.tipo,
            id: dono.id,
        }),
    }
}

/// Grava a marca de `pasta` com `tipo` e `id`.
///
/// Se já existe marca do mesmo tipo e id, devolve `Ok`. Se existe marca de
/// outro dono, devolve `DeOutro` e não sobrescreve.
pub fn marcar(pasta: &Path, tipo: &str, id: &str) -> Result<(), ErroPosse> {
    match ler_marca(pasta)? {
        Some(dono) if dono.tipo == tipo && dono.id == id => return Ok(()),
        Some(dono) => {
            return Err(ErroPosse::DeOutro {
                pasta: pasta.to_path_buf(),
                tipo: dono.tipo,
                id: dono.id,
            })
        }
        None => {}
    }
    let marca = caminho_marca(pasta);
    let dono = Dono {
        tipo: tipo.to_string(),
        id: id.to_string(),
        criado_em: Utc::now().to_rfc3339(),
    };
    let conteudo = serde_json::to_string(&dono).map_err(|erro| ErroPosse::Ilegivel {
        pasta: pasta.to_path_buf(),
        causa: erro.to_string(),
    })?;
    let mut arquivo = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&marca)
        .map_err(|fonte| ErroPosse::Io {
            caminho: marca.clone(),
            fonte,
        })?;
    arquivo
        .write_all(conteudo.as_bytes())
        .map_err(|fonte| ErroPosse::Io {
            caminho: marca.clone(),
            fonte,
        })?;
    arquivo.sync_all().map_err(|fonte| ErroPosse::Io {
        caminho: marca,
        fonte,
    })?;
    Ok(())
}

/// Confere que a marca de `pasta` é de `tipo` e `id`.
///
/// Uma pasta que não existe, mas tem a marca certa, também confere: a
/// pasta pode ter saído por outro meio e a marca ainda estar lá.
pub fn conferir(pasta: &Path, tipo: &str, id: &str) -> Result<(), ErroPosse> {
    let metadados = match fs::symlink_metadata(pasta) {
        Ok(metadados) => metadados,
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => {
            return conferir_marca(pasta, tipo, id)
        }
        Err(fonte) => {
            return Err(ErroPosse::Io {
                caminho: pasta.to_path_buf(),
                fonte,
            })
        }
    };
    if metadados.file_type().is_symlink() || !metadados.is_dir() {
        return Err(ErroPosse::Link(pasta.to_path_buf()));
    }
    conferir_marca(pasta, tipo, id)
}

/// Apaga a pasta e, só depois, a marca de `pasta`.
///
/// A marca só sai depois da pasta: se a operação cair no meio, a retomada
/// ainda sabe de quem a pasta era.
pub fn apagar(pasta: &Path, tipo: &str, id: &str) -> Result<(), ErroPosse> {
    conferir(pasta, tipo, id)?;
    match fs::symlink_metadata(pasta) {
        Ok(metadados) if metadados.is_dir() => {
            if fs::remove_dir_all(pasta).is_err() {
                // No Windows o git deixa arquivos somente-leitura que
                // barram a remoção. Tira o somente-leitura e tenta de novo.
                if cfg!(windows) {
                    tirar_somente_leitura(pasta);
                }
                fs::remove_dir_all(pasta).map_err(|fonte| ErroPosse::Io {
                    caminho: pasta.to_path_buf(),
                    fonte,
                })?;
            }
        }
        Ok(_) => {
            return Err(ErroPosse::Link(pasta.to_path_buf()));
        }
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => {}
        Err(fonte) => {
            return Err(ErroPosse::Io {
                caminho: pasta.to_path_buf(),
                fonte,
            })
        }
    }
    tirar_marca(pasta)
}

/// Apaga só a marca de `pasta`; a pasta já saiu por outro meio.
pub fn esquecer(pasta: &Path, tipo: &str, id: &str) -> Result<(), ErroPosse> {
    conferir(pasta, tipo, id)?;
    tirar_marca(pasta)
}

/// Deixa o caminho `pasta` livre.
///
/// Sem pasta, devolve `Ok(None)` e tira a marca que for nossa. Com a
/// marca certa, apaga a pasta e devolve `Ok(None)`. Sem marca ou de outro
/// dono, não apaga nada: renomeia a pasta (e a marca, se houver) para um
/// irmão `<nome>.guardada-<AAAAMMDD-HHMMSS-mmm>` e devolve esse caminho.
pub fn abrir_espaco(pasta: &Path, tipo: &str, id: &str) -> Result<Option<PathBuf>, ErroPosse> {
    let existe = match fs::symlink_metadata(pasta) {
        Ok(_) => true,
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => false,
        Err(fonte) => {
            return Err(ErroPosse::Io {
                caminho: pasta.to_path_buf(),
                fonte,
            })
        }
    };
    if !existe {
        // Marca ilegível sem pasta é de quem caiu ao gravá-la: não guarda nada.
        if matches!(
            conferir_marca(pasta, tipo, id),
            Ok(()) | Err(ErroPosse::Ilegivel { .. })
        ) {
            tirar_marca(pasta)?;
        }
        return Ok(None);
    }
    match conferir(pasta, tipo, id) {
        Ok(()) => {
            apagar(pasta, tipo, id)?;
            Ok(None)
        }
        Err(ErroPosse::SemMarca(_) | ErroPosse::DeOutro { .. } | ErroPosse::Ilegivel { .. }) => {
            let guardada = caminho_guardada(pasta);
            let marca = caminho_marca(pasta);
            let marca_guardada = caminho_marca(&guardada);
            // A marca vai antes: uma queda no meio deixa a pasta sem marca, que a próxima vez
            // guarda; uma marca alheia sem pasta prenderia o caminho para sempre.
            let tem_marca = fs::symlink_metadata(&marca).is_ok();
            if tem_marca {
                fs::rename(&marca, &marca_guardada).map_err(|fonte| ErroPosse::Io {
                    caminho: marca.clone(),
                    fonte,
                })?;
            }
            fs::rename(pasta, &guardada).map_err(|fonte| {
                if tem_marca {
                    let _ = fs::rename(&marca_guardada, &marca);
                }
                ErroPosse::Io {
                    caminho: pasta.to_path_buf(),
                    fonte,
                }
            })?;
            Ok(Some(guardada))
        }
        Err(erro) => Err(erro),
    }
}

/// Caminho irmão `<nome>.guardada-<AAAAMMDD-HHMMSS-mmm>` de `pasta`.
fn caminho_guardada(pasta: &Path) -> PathBuf {
    let agora = Utc::now();
    let sufixo = agora.format("%Y%m%d-%H%M%S-%3f").to_string();
    let mut nome = pasta
        .file_name()
        .map(|nome| nome.to_os_string())
        .unwrap_or_default();
    nome.push(format!(".guardada-{sufixo}"));
    pasta.with_file_name(nome)
}

/// Tira o somente-leitura de `pasta` e de tudo dentro dela, sem seguir
/// links simbólicos. Só no Windows: no Unix isso abriria a escrita a todos, e quem decide se
/// dá para apagar um arquivo é a pasta dele.
#[expect(
    clippy::permissions_set_readonly_false,
    reason = "só roda no Windows, onde isto não abre a escrita a todos"
)]
fn tirar_somente_leitura(pasta: &Path) {
    let mut pilha = vec![pasta.to_path_buf()];
    while let Some(caminho) = pilha.pop() {
        let metadados = match fs::symlink_metadata(&caminho) {
            Ok(metadados) => metadados,
            Err(_) => continue,
        };
        if metadados.file_type().is_symlink() {
            continue;
        }
        if metadados.is_dir() {
            if let Ok(entradas) = fs::read_dir(&caminho) {
                pilha.extend(entradas.flatten().map(|entrada| entrada.path()));
            }
        }
        let mut permissoes = metadados.permissions();
        if permissoes.readonly() {
            permissoes.set_readonly(false);
            let _ = fs::set_permissions(&caminho, permissoes);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn escrever(pasta: &Path, nome: &str, conteudo: &[u8]) {
        fs::write(pasta.join(nome), conteudo).expect("escreve arquivo");
    }

    #[test]
    fn apagar_sem_marca_falha_e_pasta_fica() {
        let tmp = tempfile::tempdir().expect("cria pasta temporária");
        let pasta = tmp.path().join("abc");
        fs::create_dir_all(&pasta).expect("cria pasta");
        escrever(&pasta, "dado.txt", b"conteudo");

        let erro = apagar(&pasta, "agente", "um").expect_err("sem marca deve falhar");
        assert!(matches!(erro, ErroPosse::SemMarca(_)));
        assert!(pasta.join("dado.txt").exists());
    }

    #[test]
    fn marca_de_outro_id_falha() {
        let tmp = tempfile::tempdir().expect("cria pasta temporária");
        let pasta = tmp.path().join("abc");
        fs::create_dir_all(&pasta).expect("cria pasta");
        marcar(&pasta, "agente", "um").expect("marca");

        let erro = conferir(&pasta, "agente", "dois").expect_err("id diferente deve falhar");
        match erro {
            ErroPosse::DeOutro { tipo, id, .. } => {
                assert_eq!(tipo, "agente");
                assert_eq!(id, "um");
            }
            outro => panic!("esperava DeOutro, veio {outro:?}"),
        }
        assert!(pasta.exists());
    }

    #[test]
    fn marca_certa_apaga_pasta_e_marca() {
        let tmp = tempfile::tempdir().expect("cria pasta temporária");
        let pasta = tmp.path().join("abc");
        fs::create_dir_all(&pasta).expect("cria pasta");
        escrever(&pasta, "dado.txt", b"conteudo");
        marcar(&pasta, "agente", "um").expect("marca");

        apagar(&pasta, "agente", "um").expect("apaga");

        assert!(!pasta.exists());
        assert!(!caminho_marca(&pasta).exists());
    }

    #[test]
    fn abrir_espaco_guarda_pasta_alheia_com_conteudo() {
        let tmp = tempfile::tempdir().expect("cria pasta temporária");
        let pasta = tmp.path().join("abc");
        fs::create_dir_all(&pasta).expect("cria pasta");
        escrever(&pasta, "dado.txt", b"conteudo alheio");
        marcar(&pasta, "agente", "outro").expect("marca de outro");

        let guardada = abrir_espaco(&pasta, "agente", "um")
            .expect("abre espaço")
            .expect("deve guardar a pasta");

        assert!(!pasta.exists());
        assert!(guardada.exists());
        assert_eq!(
            fs::read(guardada.join("dado.txt")).expect("lê dado guardado"),
            b"conteudo alheio"
        );
        assert!(caminho_marca(&guardada).exists());
    }

    #[test]
    fn marca_cortada_por_uma_queda_nao_prende_o_caminho() {
        let tmp = tempfile::tempdir().expect("cria pasta temporária");
        let pasta = tmp.path().join("abc");
        fs::write(caminho_marca(&pasta), b"").expect("marca cortada");
        assert_eq!(abrir_espaco(&pasta, "agente", "um").expect("abre"), None);
        marcar(&pasta, "agente", "um").expect("marca de novo");

        fs::write(caminho_marca(&pasta), b"{").expect("marca cortada");
        fs::create_dir_all(&pasta).expect("cria pasta");
        escrever(&pasta, "dado.txt", b"conteudo");
        let guardada = abrir_espaco(&pasta, "agente", "um")
            .expect("abre")
            .expect("guarda");
        assert!(guardada.join("dado.txt").exists());
        assert!(!caminho_marca(&pasta).exists());
    }

    #[test]
    fn abrir_espaco_sem_pasta_devolve_none() {
        let tmp = tempfile::tempdir().expect("cria pasta temporária");
        let pasta = tmp.path().join("abc");
        assert_eq!(abrir_espaco(&pasta, "agente", "um").expect("abre"), None);
    }

    #[test]
    fn esquecer_apaga_so_a_marca() {
        let tmp = tempfile::tempdir().expect("cria pasta temporária");
        let pasta = tmp.path().join("abc");
        fs::create_dir_all(&pasta).expect("cria pasta");
        marcar(&pasta, "agente", "um").expect("marca");

        esquecer(&pasta, "agente", "um").expect("esquece");

        assert!(pasta.exists());
        assert!(!caminho_marca(&pasta).exists());
    }
}
