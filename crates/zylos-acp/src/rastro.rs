//! Rastro do fio por sessão (F59.11, completa 37.16): com `ZYLOS_RASTRO_FIO=<pasta>`, cada
//! sessão de protocolo (ACP, cliente MCP por stdio e por HTTP, cliente A2A) grava tudo o que vai e vem num arquivo
//! `<protocolo>-<sessão>.jsonl` da pasta, uma linha por mensagem:
//! `{"ms": <hora unix em ms>, "dir": "saiu"|"chegou", "linha": "<mensagem como foi no fio>"}`.
//! Desligado (o normal), não custa nada.
//!
//! O rastro guarda as mensagens como estão, inclusive conteúdo de arquivos e respostas de
//! ferramentas: é para depurar na própria máquina, não para mandar a ninguém.
//!
//! Também conta os métodos que o outro lado pediu e o zylos não atende ([`contar_falta`]):
//! a sessão responde erro tipado (-32601) e segue viva, e a contagem diz o que falta
//! implementar ([`metodos_que_faltam`]).
//!
//! Ideia de rokartur/rscode (Apache-2.0, `EXTHOST_TRACE` e o fallback de
//! `exthost/src/session.rs`), sem código copiado.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Variável de ambiente com a pasta do rastro.
pub const VARIAVEL: &str = "ZYLOS_RASTRO_FIO";

static SESSOES: AtomicU64 = AtomicU64::new(0);
static FALTAS: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());
/// Pasta escolhida pelo próprio processo, no lugar da variável (testes e configuração).
static PASTA: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);

// peça solta: os testes de zylos-a2a e zylos-ferramentas ligam o rastro sem mexer no ambiente
/// Liga (`Some`) ou desliga (`None`) o rastro para as sessões abertas daqui em diante, no
/// lugar de [`VARIAVEL`].
pub fn usar_pasta(pasta: Option<std::path::PathBuf>) {
    if let Ok(mut p) = PASTA.lock() {
        *p = pasta;
    }
}

/// O arquivo de rastro de uma sessão.
#[derive(Debug)]
pub struct Rastro {
    arquivo: Mutex<std::fs::File>,
}

impl Rastro {
    /// Abre o rastro se `ZYLOS_RASTRO_FIO` estiver ligado (ou [`usar_pasta`]); senão `None`. Falha ao criar o
    /// arquivo vira aviso no log (a sessão segue sem rastro).
    pub fn do_ambiente(protocolo: &str, nome: &str) -> Option<Arc<Rastro>> {
        let escolhida = PASTA.lock().ok().and_then(|p| p.clone());
        let pasta = match escolhida {
            Some(p) => p,
            None => std::env::var_os(VARIAVEL).filter(|p| !p.is_empty())?.into(),
        };
        match Rastro::em(&pasta, protocolo, nome) {
            Ok(r) => Some(r),
            Err(e) => {
                tracing::warn!(erro = %e, "rastro do fio não abriu; sessão segue sem rastro");
                None
            }
        }
    }

    /// Abre `<pasta>/<protocolo>-<nome>-<pid>-<n>.jsonl` (o nome só com letras, números, `-`
    /// e `_`).
    pub fn em(pasta: &Path, protocolo: &str, nome: &str) -> std::io::Result<Arc<Rastro>> {
        std::fs::create_dir_all(pasta)?;
        let nome: String = nome
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .take(60)
            .collect();
        let n = SESSOES.fetch_add(1, Ordering::Relaxed);
        let arquivo = pasta.join(format!(
            "{protocolo}-{nome}-{}-{n}.jsonl",
            std::process::id()
        ));
        let arquivo = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(arquivo)?;
        Ok(Arc::new(Rastro {
            arquivo: Mutex::new(arquivo),
        }))
    }

    /// O zylos mandou esta linha.
    pub fn saiu(&self, linha: &str) {
        self.gravar("saiu", linha);
    }

    /// O outro lado mandou esta linha.
    pub fn chegou(&self, linha: &str) {
        self.gravar("chegou", linha);
    }

    fn gravar(&self, dir: &str, linha: &str) {
        let ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let registro = serde_json::json!({"ms": ms, "dir": dir, "linha": linha});
        if let Ok(mut f) = self.arquivo.lock() {
            // Rastro é ajuda para depurar: erro de disco não derruba a sessão.
            let _ = writeln!(f, "{registro}");
        }
    }
}

/// Conta um método que o outro lado pediu e o zylos não atende (`protocolo:método`).
pub fn contar_falta(protocolo: &str, metodo: &str) {
    tracing::info!(protocolo, metodo, "método que o zylos ainda não atende");
    if let Ok(mut f) = FALTAS.lock() {
        *f.entry(format!("{protocolo}:{metodo}")).or_insert(0) += 1;
    }
}

/// Quantas vezes cada método não atendido foi pedido, desde que o processo subiu.
pub fn metodos_que_faltam() -> BTreeMap<String, u64> {
    FALTAS.lock().map(|f| f.clone()).unwrap_or_default()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn grava_as_duas_direcoes_numa_linha_cada() {
        let dir = tempfile::tempdir().unwrap();
        let r = Rastro::em(dir.path(), "acp", "claude code/1").unwrap();
        r.saiu(r#"{"id":1}"#);
        r.chegou("linha\ncom quebra");
        let arquivos: Vec<_> = std::fs::read_dir(dir.path()).unwrap().flatten().collect();
        assert_eq!(arquivos.len(), 1);
        let nome = arquivos[0].file_name().to_string_lossy().into_owned();
        assert!(nome.starts_with("acp-claude_code_1-"), "{nome}");
        let texto = std::fs::read_to_string(arquivos[0].path()).unwrap();
        let linhas: Vec<serde_json::Value> = texto
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(linhas.len(), 2);
        assert_eq!(linhas[0]["dir"], "saiu");
        assert_eq!(linhas[1]["linha"], "linha\ncom quebra");
    }

    #[test]
    fn contagem_sobe() {
        let antes = metodos_que_faltam().get("teste:x/y").copied().unwrap_or(0);
        contar_falta("teste", "x/y");
        contar_falta("teste", "x/y");
        assert_eq!(metodos_que_faltam()["teste:x/y"], antes + 2);
    }
}
