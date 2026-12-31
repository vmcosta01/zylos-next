//! Trocar uma pasta por outra sem perder a de antes se algo falhar no meio (F39.51).

use std::path::{Path, PathBuf};

/// Renomeações que voltam atrás se a operação não concluir.
///
/// Cada [`Troca::mover`] é anotado. Se a `Troca` cair sem
/// [`Troca::concluir`], o `Drop` desfaz as renomeações em ordem inversa,
/// também em pânico.
#[derive(Default)]
pub struct Troca {
    feitos: Vec<(PathBuf, PathBuf)>,
}

impl Troca {
    /// Cria uma troca vazia.
    pub fn nova() -> Self {
        Self::default()
    }

    /// Renomeia `de` para `para` e anota a renomeação.
    ///
    /// Se `para` já existe, devolve `AlreadyExists` e não renomeia nada.
    pub fn mover(&mut self, de: &Path, para: &Path) -> std::io::Result<()> {
        if para.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!("{para:?} já existe"),
            ));
        }
        std::fs::rename(de, para)?;
        self.feitos.push((de.to_path_buf(), para.to_path_buf()));
        Ok(())
    }

    /// Vale as renomeações: nada volta.
    pub fn concluir(mut self) {
        self.feitos.clear();
    }
}

impl Drop for Troca {
    fn drop(&mut self) {
        for (de, para) in self.feitos.iter().rev() {
            if let Err(erro) = std::fs::rename(para, de) {
                eprintln!(
                    "zylos-posse: retorno de {para:?} para {de:?} falhou ({erro}); o dado ficou em {para:?}"
                );
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use std::panic;

    fn escrever(pasta: &Path, nome: &str, conteudo: &[u8]) {
        fs::write(pasta.join(nome), conteudo).expect("escreve arquivo");
    }

    #[test]
    fn sem_concluir_devolve_conteudo_original() {
        let tmp = tempfile::tempdir().expect("cria pasta temporária");
        let origem = tmp.path().join("origem");
        fs::create_dir_all(&origem).expect("cria origem");
        escrever(&origem, "dado.txt", b"conteudo original");
        let destino = tmp.path().join("destino");

        {
            let mut troca = Troca::nova();
            troca.mover(&origem, &destino).expect("move");
            assert!(destino.exists());
        }

        assert!(origem.exists());
        assert!(!destino.exists());
        assert_eq!(
            fs::read(origem.join("dado.txt")).expect("lê dado de volta"),
            b"conteudo original"
        );
    }

    #[test]
    fn com_panico_no_meio_devolve_conteudo_original() {
        let tmp = tempfile::tempdir().expect("cria pasta temporária");
        let origem = tmp.path().join("origem");
        fs::create_dir_all(&origem).expect("cria origem");
        escrever(&origem, "dado.txt", b"conteudo original");
        let destino = tmp.path().join("destino");

        let resultado = panic::catch_unwind(panic::AssertUnwindSafe(|| {
            let mut troca = Troca::nova();
            troca.mover(&origem, &destino).expect("move");
            panic!("falha no meio da operação");
        }));
        assert!(resultado.is_err());

        assert!(origem.exists());
        assert!(!destino.exists());
        assert_eq!(
            fs::read(origem.join("dado.txt")).expect("lê dado de volta"),
            b"conteudo original"
        );
    }

    #[test]
    fn concluir_vale_as_renomeacoes() {
        let tmp = tempfile::tempdir().expect("cria pasta temporária");
        let origem = tmp.path().join("origem");
        fs::create_dir_all(&origem).expect("cria origem");
        escrever(&origem, "dado.txt", b"conteudo");
        let destino = tmp.path().join("destino");

        let mut troca = Troca::nova();
        troca.mover(&origem, &destino).expect("move");
        troca.concluir();

        assert!(!origem.exists());
        assert!(destino.exists());
        assert_eq!(
            fs::read(destino.join("dado.txt")).expect("lê dado"),
            b"conteudo"
        );
    }

    #[test]
    fn mover_recusa_destino_existente() {
        let tmp = tempfile::tempdir().expect("cria pasta temporária");
        let origem = tmp.path().join("origem");
        fs::create_dir_all(&origem).expect("cria origem");
        let destino = tmp.path().join("destino");
        fs::create_dir_all(&destino).expect("cria destino");

        let mut troca = Troca::nova();
        let erro = troca.mover(&origem, &destino).expect_err("destino existe");
        assert_eq!(erro.kind(), std::io::ErrorKind::AlreadyExists);
        assert!(origem.exists());
    }
}
