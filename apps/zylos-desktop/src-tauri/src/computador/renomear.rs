//! Renomear vários arquivos de uma vez, tudo ou nada (105.4). Cada um passa por um nome
//! provisório: assim trocar os nomes de dois arquivos entre si, ou só as maiúsculas, funciona.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub const MAX_TROCAS: usize = 200;

#[derive(Debug)]
pub struct Falha {
    pub erro: String,
    /// Tudo voltou ao nome antigo.
    pub desfeito: bool,
    /// O arquivo (pelo nome antigo) que não deixou trocar. `None` = a pessoa parou.
    pub preso: Option<PathBuf>,
}

/// O Windows não separa maiúsculas de minúsculas; a conferência vale igual em todo sistema.
fn chave(p: &Path) -> String {
    p.to_string_lossy().to_lowercase()
}

fn nome(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn conferir(pares: &[(PathBuf, PathBuf)]) -> Result<(), String> {
    if pares.is_empty() || pares.len() > MAX_TROCAS {
        return Err(format!("mande de 1 a {MAX_TROCAS} trocas"));
    }
    let (mut origens, mut destinos) = (HashSet::new(), HashSet::new());
    for (de, para) in pares {
        if de == para {
            return Err(format!("\"{}\" já tem esse nome", nome(de)));
        }
        if de.parent() != para.parent() {
            return Err(format!("\"{}\" sairia da pasta", nome(de)));
        }
        if !origens.insert(chave(de)) {
            return Err(format!("\"{}\" aparece duas vezes", nome(de)));
        }
        if !destinos.insert(chave(para)) {
            return Err(format!(
                "dois arquivos ficariam com o nome \"{}\"",
                nome(para)
            ));
        }
    }
    for (_, para) in pares {
        if para.symlink_metadata().is_ok() && !origens.contains(&chave(para)) {
            return Err(format!(
                "já existe \"{}\" na pasta e nada é sobrescrito",
                nome(para)
            ));
        }
    }
    Ok(())
}

fn provisorio(de: &Path) -> PathBuf {
    de.with_file_name(format!(".zylos-renomeando-{:016x}", rand::random::<u64>()))
}

/// Troca os nomes. `mover` nunca sobrescreve; `seguir` falso = a pessoa parou.
pub fn aplicar(
    pares: &[(PathBuf, PathBuf)],
    mover: &dyn Fn(&Path, &Path) -> std::io::Result<()>,
    seguir: &dyn Fn() -> bool,
) -> Result<(), Falha> {
    let limpo = |erro| Falha {
        erro,
        desfeito: true,
        preso: None,
    };
    conferir(pares).map_err(limpo)?;
    let provisorios: Vec<PathBuf> = pares.iter().map(|(de, _)| provisorio(de)).collect();
    // Primeiro todos saem do nome antigo; depois todos recebem o novo.
    let ida = pares
        .iter()
        .zip(&provisorios)
        .map(|((de, _), t)| (de, de, t));
    let volta = pares
        .iter()
        .zip(&provisorios)
        .map(|((de, para), t)| (de, t, para));
    let mut feitos: Vec<(&PathBuf, &PathBuf)> = Vec::new();
    let mut falha = None;
    for (antigo, de, para) in ida.chain(volta) {
        if !seguir() {
            falha = Some(limpo("parei antes de terminar".into()));
            break;
        }
        if let Err(e) = mover(de, para) {
            falha = Some(Falha {
                erro: format!("não deu para renomear \"{}\": {e}", nome(antigo)),
                desfeito: true,
                preso: Some(antigo.clone()),
            });
            break;
        }
        feitos.push((de, para));
    }
    let Some(mut falha) = falha else {
        return Ok(());
    };
    for (de, para) in feitos.into_iter().rev() {
        // Um que não volta não impede os outros de voltar.
        if let Err(e) = mover(para, de) {
            falha.desfeito = false;
            falha.erro.push_str(&format!(
                "; \"{}\" não voltou a \"{}\": {e}",
                nome(para),
                nome(de)
            ));
        }
    }
    Err(falha)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn mover(de: &Path, para: &Path) -> std::io::Result<()> {
        if para.symlink_metadata().is_ok() {
            return Err(std::io::ErrorKind::AlreadyExists.into());
        }
        std::fs::rename(de, para)
    }

    /// Cria arquivos com o próprio nome dentro e devolve os pares.
    fn cena(d: &Path, trocas: &[(&str, &str)]) -> Vec<(PathBuf, PathBuf)> {
        for (de, _) in trocas {
            std::fs::write(d.join(de), de).unwrap();
        }
        trocas
            .iter()
            .map(|(de, para)| (d.join(de), d.join(para)))
            .collect()
    }

    /// `nome=conteúdo` de tudo que há na pasta.
    fn estado(d: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(d)
            .unwrap()
            .map(|e| e.unwrap().path())
            .map(|p| format!("{}={}", nome(&p), std::fs::read_to_string(&p).unwrap()))
            .collect();
        v.sort();
        v
    }

    #[test]
    fn troca_varios_circulo_e_so_maiuscula() {
        let d = tempfile::tempdir().unwrap();
        let pares = cena(d.path(), &[("a", "b"), ("b", "a"), ("c", "C"), ("d", "e")]);
        aplicar(&pares, &mover, &|| true).unwrap();
        assert_eq!(estado(d.path()), ["C=c", "a=b", "b=a", "e=d"]);
    }

    #[test]
    fn nome_ocupado_ou_repetido_nao_mexe_em_nada() {
        let d = tempfile::tempdir().unwrap();
        cena(d.path(), &[("a", ""), ("b", ""), ("ocupado", "")]);
        let p = |n: &str| d.path().join(n);
        for (trocas, motivo) in [
            (vec![(p("a"), p("x")), (p("b"), p("ocupado"))], "já existe"),
            (vec![(p("a"), p("x")), (p("b"), p("X"))], "dois arquivos"),
            (vec![(p("a"), p("x")), (p("a"), p("y"))], "duas vezes"),
            (vec![(p("a"), p("a"))], "já tem"),
            (vec![(p("a"), p("sub").join("a"))], "sairia"),
            (vec![], "de 1 a"),
        ] {
            let f = aplicar(&trocas, &mover, &|| true).unwrap_err();
            assert!(f.desfeito && f.erro.contains(motivo), "{f:?}");
            assert_eq!(estado(d.path()), ["a=a", "b=b", "ocupado=ocupado"]);
        }
    }

    /// Falha ou parada em qualquer passo devolve todos os nomes antigos.
    #[test]
    fn falha_em_qualquer_passo_desfaz_tudo() {
        for passo in 0..6 {
            for parar in [false, true] {
                let d = tempfile::tempdir().unwrap();
                let pares = cena(d.path(), &[("a", "b"), ("b", "a"), ("c", "d")]);
                let (n, falhou) = (Cell::new(0), Cell::new(false));
                let f = aplicar(
                    &pares,
                    &|de, para| {
                        if !parar && !falhou.get() && n.get() == passo {
                            falhou.set(true);
                            return Err(std::io::ErrorKind::PermissionDenied.into());
                        }
                        n.set(n.get() + 1);
                        mover(de, para)
                    },
                    &|| !parar || n.get() < passo,
                )
                .unwrap_err();
                assert!(f.desfeito, "{f:?}");
                assert_eq!(f.preso.is_none(), parar);
                assert_eq!(estado(d.path()), ["a=a", "b=b", "c=c"]);
            }
        }
    }

    #[test]
    fn o_que_nao_volta_e_dito_e_os_outros_voltam() {
        let d = tempfile::tempdir().unwrap();
        let pares = cena(d.path(), &[("a", "x"), ("b", "y")]);
        let f = aplicar(
            &pares,
            &|de, para| {
                // "b" não sai do lugar, e "a" não consegue voltar.
                if de.ends_with("b") || para.ends_with("a") {
                    return Err(std::io::ErrorKind::PermissionDenied.into());
                }
                mover(de, para)
            },
            &|| true,
        )
        .unwrap_err();
        assert!(
            !f.desfeito && f.erro.contains("não voltou a \"a\""),
            "{f:?}"
        );
        assert_eq!(f.preso, Some(d.path().join("b")));
    }
}
