//! 63.1: fotografia da pasta de trabalho antes e depois de um agente externo.
//!
//! "Saiu com sucesso mas não mexeu em nada" é falha, e só dá para mandar a tarefa a outro
//! provedor quando ficar provado que nada foi tocado. A fotografia guarda caminho, tamanho,
//! data de modificação e se é link (o link é lido como link, sem seguir), com teto de nós:
//! passou do teto, a fotografia fica "cortada" e não prova nada.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::SystemTime;

/// Teto padrão de arquivos e pastas lidos.
pub const MAX_NOS: usize = 20_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub tamanho: u64,
    pub modificado: Option<SystemTime>,
    pub link: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Fotografia {
    pub itens: BTreeMap<String, Item>,
    /// Passou do teto de nós: não prova nada.
    pub cortada: bool,
}

impl Fotografia {
    /// Tira a fotografia de `pasta` (sem `.git`), até `max_nos` entradas.
    pub fn tirar(pasta: &Path, max_nos: usize) -> Fotografia {
        let mut f = Fotografia::default();
        let mut pilha = vec![pasta.to_path_buf()];
        while let Some(dir) = pilha.pop() {
            // Pasta que não se lê deixa a fotografia incompleta: não prova nada.
            let Ok(entradas) = std::fs::read_dir(&dir) else {
                f.cortada = true;
                continue;
            };
            for e in entradas.flatten() {
                if e.file_name() == ".git" {
                    continue;
                }
                if f.itens.len() >= max_nos {
                    f.cortada = true;
                    return f;
                }
                let caminho = e.path();
                let Ok(meta) = std::fs::symlink_metadata(&caminho) else {
                    f.cortada = true;
                    continue;
                };
                let rel = caminho
                    .strip_prefix(pasta)
                    .unwrap_or(&caminho)
                    .to_string_lossy()
                    .replace('\\', "/");
                let link = meta.file_type().is_symlink();
                if meta.is_dir() && !link {
                    pilha.push(caminho);
                }
                f.itens.insert(
                    rel,
                    Item {
                        tamanho: if meta.is_dir() { 0 } else { meta.len() },
                        modificado: meta.modified().ok(),
                        link,
                    },
                );
            }
        }
        f
    }

    /// Caminhos criados, apagados ou mudados entre `self` (antes) e `depois`.
    pub fn diferencas(&self, depois: &Fotografia) -> Vec<String> {
        let mut v: Vec<String> = self
            .itens
            .iter()
            .filter(|(k, a)| depois.itens.get(*k) != Some(a))
            .map(|(k, _)| k.clone())
            .collect();
        v.extend(
            depois
                .itens
                .keys()
                .filter(|k| !self.itens.contains_key(*k))
                .cloned(),
        );
        v.sort();
        v
    }

    /// Prova que nada foi tocado: as duas fotografias inteiras e iguais.
    /// Fotografia que não pôde ser tirada: nunca prova "nada tocado".
    pub fn sem_prova() -> Fotografia {
        Fotografia {
            cortada: true,
            ..Fotografia::default()
        }
    }

    /// Compara caminho, tamanho e data de modificação (não o conteúdo): uma reescrita do
    /// mesmo tamanho dentro da resolução do relógio do disco passaria. Nos discos de hoje a
    /// data tem nanossegundos; é prova de "não mexeu", não auditoria de conteúdo.
    pub fn nada_tocado(&self, depois: &Fotografia) -> bool {
        !self.cortada && !depois.cortada && self.itens == depois.itens
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mudanca_criacao_e_teto() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("a.txt"), "1").unwrap();
        std::fs::create_dir_all(d.path().join(".git")).unwrap();
        std::fs::write(d.path().join(".git/x"), "ignorado").unwrap();
        let antes = Fotografia::tirar(d.path(), MAX_NOS);
        let igual = Fotografia::tirar(d.path(), MAX_NOS);
        assert!(antes.nada_tocado(&igual));
        std::fs::write(d.path().join("a.txt"), "12").unwrap();
        std::fs::write(d.path().join("b.txt"), "novo").unwrap();
        let depois = Fotografia::tirar(d.path(), MAX_NOS);
        assert!(!antes.nada_tocado(&depois));
        assert_eq!(antes.diferencas(&depois), vec!["a.txt", "b.txt"]);
        // Com teto estourado, não prova nada.
        let cortada = Fotografia::tirar(d.path(), 1);
        assert!(cortada.cortada && !cortada.nada_tocado(&cortada));
    }

    #[cfg(unix)]
    #[test]
    fn link_e_lido_como_link() {
        let d = tempfile::tempdir().unwrap();
        let fora = tempfile::tempdir().unwrap();
        std::fs::write(fora.path().join("alvo"), "x").unwrap();
        std::os::unix::fs::symlink(fora.path(), d.path().join("l")).unwrap();
        let f = Fotografia::tirar(d.path(), MAX_NOS);
        assert!(f.itens["l"].link);
        assert!(!f.itens.contains_key("l/alvo"), "não segue o link");
    }

    #[test]
    fn pasta_que_nao_se_le_nao_prova_nada() {
        let f = Fotografia::tirar(Path::new("/nao/existe/pasta-63-1"), MAX_NOS);
        assert!(f.cortada);
        assert!(!f.nada_tocado(&f.clone()));
        assert!(!Fotografia::sem_prova().nada_tocado(&Fotografia::sem_prova()));
    }
}
