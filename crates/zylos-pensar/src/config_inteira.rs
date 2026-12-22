//! F60.13: arquivo de configuração vale inteiro ou não vale.
//!
//! Para arquivos declarativos que o zylos relê enquanto roda (porta do GitHub, quem pode pedir,
//! e os que vierem): se o arquivo novo tem qualquer erro, ele inteiro é ignorado, a última
//! versão válida continua valendo e sai um aviso (uma vez por conteúdo ruim). Nada vale pela
//! metade: quem lê o arquivo recusa campo desconhecido e valida tudo antes de devolver.

use std::sync::{Arc, Mutex};

/// O que vale agora e, se o arquivo novo foi recusado, por quê.
pub struct Leitura<T> {
    /// A versão em vigor: a nova se válida, senão a última válida (ou nada).
    pub valor: Option<Arc<T>>,
    /// Aviso em português, só na primeira vez que um conteúdo ruim aparece.
    pub aviso: Option<String>,
}

struct Estado<T> {
    valida: Option<Arc<T>>,
    ultimo_ruim: Option<String>,
}

/// Guarda a última versão válida de um arquivo.
pub struct UltimaValida<T> {
    estado: Mutex<Estado<T>>,
}

impl<T> Default for UltimaValida<T> {
    fn default() -> Self {
        Self::nova()
    }
}

impl<T> UltimaValida<T> {
    pub const fn nova() -> Self {
        Self {
            estado: Mutex::new(Estado {
                valida: None,
                ultimo_ruim: None,
            }),
        }
    }

    /// Lê `caminho` e aplica: arquivo ausente esquece a versão válida; outro erro de leitura
    /// (permissão, disco) conta como arquivo ruim e mantém a última válida.
    pub fn ler(
        &self,
        nome: &str,
        caminho: &std::path::Path,
        ler: impl FnOnce(&str) -> Result<T, String>,
    ) -> Leitura<T> {
        match std::fs::read_to_string(caminho) {
            Ok(texto) => self.aplicar(nome, Some(&texto), ler),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => self.aplicar(nome, None, ler),
            Err(e) => {
                let motivo = format!("não consegui ler: {e}");
                self.aplicar(nome, Some(&motivo), |_| Err(motivo.clone()))
            }
        }
    }

    /// Aplica o texto atual do arquivo `nome` (`None` = o arquivo não existe, e então nada
    /// vale). `ler` valida o arquivo inteiro.
    pub fn aplicar(
        &self,
        nome: &str,
        texto: Option<&str>,
        ler: impl FnOnce(&str) -> Result<T, String>,
    ) -> Leitura<T> {
        let mut e = self.estado.lock().unwrap_or_else(|p| p.into_inner());
        let Some(texto) = texto else {
            e.valida = None;
            e.ultimo_ruim = None;
            return Leitura {
                valor: None,
                aviso: None,
            };
        };
        match ler(texto) {
            Ok(v) => {
                let v = Arc::new(v);
                e.valida = Some(Arc::clone(&v));
                e.ultimo_ruim = None;
                Leitura {
                    valor: Some(v),
                    aviso: None,
                }
            }
            Err(erro) => {
                let novo = e.ultimo_ruim.as_deref() != Some(texto);
                e.ultimo_ruim = Some(texto.to_string());
                let consequencia = if e.valida.is_some() {
                    "continua valendo a versão anterior"
                } else {
                    "nada dele vale até ser corrigido"
                };
                Leitura {
                    valor: e.valida.clone(),
                    aviso: novo
                        .then(|| format!("{nome} ignorado inteiro ({erro}); {consequencia}")),
                }
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn numero(t: &str) -> Result<u32, String> {
        t.trim()
            .parse()
            .map_err(|_| format!("\"{}\" não é número", t.trim()))
    }

    #[test]
    fn invalido_mantem_a_anterior_e_avisa_uma_vez() {
        let g = UltimaValida::nova();
        let l = g.aplicar("a.toml", Some("1"), numero);
        assert_eq!(l.valor.as_deref(), Some(&1));
        assert!(l.aviso.is_none());

        let l = g.aplicar("a.toml", Some("x"), numero);
        assert_eq!(l.valor.as_deref(), Some(&1));
        let aviso = l.aviso.unwrap();
        assert!(aviso.contains("a.toml ignorado inteiro"), "{aviso}");
        assert!(
            aviso.contains("continua valendo a versão anterior"),
            "{aviso}"
        );
        assert!(g.aplicar("a.toml", Some("x"), numero).aviso.is_none());
        assert!(g.aplicar("a.toml", Some("y"), numero).aviso.is_some());

        assert_eq!(
            g.aplicar("a.toml", Some("2"), numero).valor.as_deref(),
            Some(&2)
        );
    }

    #[test]
    fn sem_versao_anterior_nada_vale_e_sem_arquivo_esquece() {
        let g = UltimaValida::nova();
        let l = g.aplicar("a.toml", Some("x"), numero);
        assert!(l.valor.is_none());
        assert!(l.aviso.unwrap().contains("nada dele vale"));
        g.aplicar("a.toml", Some("3"), numero);
        assert!(g.aplicar("a.toml", None, numero).valor.is_none());
        assert!(g.aplicar("a.toml", Some("x"), numero).valor.is_none());
    }

    #[test]
    fn ler_do_disco_distingue_ausente_de_ilegivel() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.toml");
        let g = UltimaValida::nova();
        std::fs::write(&p, "4").unwrap();
        assert_eq!(g.ler("a.toml", &p, numero).valor.as_deref(), Some(&4));
        // Uma pasta no lugar do arquivo: erro de leitura, não ausência.
        std::fs::remove_file(&p).unwrap();
        std::fs::create_dir(&p).unwrap();
        let l = g.ler("a.toml", &p, numero);
        assert_eq!(l.valor.as_deref(), Some(&4));
        assert!(l.aviso.unwrap().contains("não consegui ler"));
        std::fs::remove_dir(&p).unwrap();
        assert!(g.ler("a.toml", &p, numero).valor.is_none());
    }
}
