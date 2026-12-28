//! O que a extensão fez nas páginas (87.9): uma linha antes de agir e outra depois.
//!
//! O valor digitado nunca entra: não há campo para ele.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use super::acesso::recusar;
use super::estado::ExtensaoState;
use crate::identidade::Identidade;

/// Linhas guardadas no arquivo.
const ARQUIVO: &str = "acoes.jsonl";
/// Arquivo de rotação, por cima do anterior.
const ARQUIVO_ANTIGO: &str = "acoes-antigas.jsonl";
/// Tamanho em que o arquivo vira o antigo.
const LIMITE_BYTES: u64 = 5 * 1024 * 1024;
/// Quantas linhas o GET devolve.
const MAX_LINHAS: usize = 100;
/// Tamanho máximo de cada texto, em caracteres.
const MAX_TEXTO: usize = 200;

static TRAVA: Mutex<()> = Mutex::new(());

/// Corpo de `POST /extensao/registro`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Registro {
    volta: u64,
    ordem: u64,
    fase: Fase,
    acao: String,
    controle: String,
    site: String,
    sim: bool,
    desfecho: Option<String>,
}

/// Fase da linha: intenção antes do clique, desfecho depois.
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Fase {
    Intencao,
    Desfecho,
}

/// Linha guardada no arquivo.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
struct Linha {
    volta: u64,
    ordem: u64,
    fase: Fase,
    acao: String,
    controle: String,
    site: String,
    sim: bool,
    desfecho: Option<String>,
    quando: DateTime<Utc>,
    quem: String,
}

/// Acrescenta uma linha e responde 204.
pub(crate) async fn post_registro(
    State(st): State<ExtensaoState>,
    quem: Identidade,
    Json(r): Json<Registro>,
) -> Response {
    match acrescentar(st.pasta(), &r, &quem.dono) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(motivo) => recusar(StatusCode::INTERNAL_SERVER_ERROR, "registro", &motivo),
    }
}

/// Devolve as 100 últimas linhas, da mais nova para a mais velha.
pub(crate) async fn get_registro(State(st): State<ExtensaoState>) -> Response {
    match ler(st.pasta()) {
        Ok(acoes) => Json(serde_json::json!({ "acoes": acoes })).into_response(),
        Err(motivo) => recusar(StatusCode::INTERNAL_SERVER_ERROR, "registro", &motivo),
    }
}

/// Acrescenta uma linha, com `quando` e `quem` postos pelo servidor.
fn acrescentar(pasta: &Path, r: &Registro, quem: &str) -> Result<(), String> {
    let _trava = TRAVA.lock().unwrap_or_else(PoisonError::into_inner);
    fs::create_dir_all(pasta).map_err(|e| format!("criar pasta: {e}"))?;
    let caminho = pasta.join(ARQUIVO);
    if let Ok(meta) = fs::metadata(&caminho) {
        if meta.len() > LIMITE_BYTES {
            fs::rename(&caminho, pasta.join(ARQUIVO_ANTIGO))
                .map_err(|e| format!("renomear arquivo antigo: {e}"))?;
        }
    }
    let mut arq = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&caminho)
        .map_err(|e| format!("abrir arquivo: {e}"))?;
    let linha = Linha {
        volta: r.volta,
        ordem: r.ordem,
        fase: r.fase,
        acao: cortar(&r.acao),
        controle: cortar(&r.controle),
        site: cortar(&r.site),
        sim: r.sim,
        desfecho: r.desfecho.as_deref().map(cortar),
        quando: Utc::now(),
        quem: quem.to_string(),
    };
    // Uma escrita só: linha pela metade estragaria a seguinte.
    let texto = serde_json::to_string(&linha).map_err(|e| format!("montar linha: {e}"))? + "\n";
    arq.write_all(texto.as_bytes())
        .map_err(|e| format!("escrever linha: {e}"))?;
    arq.sync_data()
        .map_err(|e| format!("confirmar escrita: {e}"))?;
    Ok(())
}

/// Lê o arquivo e devolve as 100 últimas linhas, da mais nova para a mais velha.
fn ler(pasta: &Path) -> Result<Vec<Linha>, String> {
    let _trava = TRAVA.lock().unwrap_or_else(PoisonError::into_inner);
    let caminho = pasta.join(ARQUIVO);
    let bytes = match fs::read(&caminho) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("ler arquivo: {e}")),
    };
    let texto = String::from_utf8_lossy(&bytes);
    let linhas = texto.lines().rev();
    Ok(linhas
        .filter_map(|l| serde_json::from_str(l).ok())
        .take(MAX_LINHAS)
        .collect())
}

/// Uma linha de até 200 caracteres.
fn cortar(texto: &str) -> String {
    let junto = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    junto.chars().take(MAX_TEXTO).collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use tempfile::tempdir;

    fn registro(acao: &str) -> Registro {
        Registro {
            volta: 1,
            ordem: 1,
            fase: Fase::Intencao,
            acao: acao.to_string(),
            controle: "botão".to_string(),
            site: "a.com".to_string(),
            sim: false,
            desfecho: None,
        }
    }

    #[test]
    fn acrescenta_e_le_da_mais_nova_para_a_mais_velha() {
        let dir = tempdir().unwrap();
        acrescentar(dir.path(), &registro("clicar"), "ana").unwrap();
        acrescentar(dir.path(), &registro("preencher"), "ana").unwrap();
        let linhas = ler(dir.path()).unwrap();
        assert_eq!(linhas.len(), 2);
        assert_eq!(linhas[0].acao, "preencher");
        assert_eq!(linhas[1].acao, "clicar");
        assert_eq!(linhas[0].quem, "ana");
        assert!(linhas[0].quando.timestamp() > 0);
    }

    #[test]
    fn linha_estragada_e_pulada() {
        let dir = tempdir().unwrap();
        fs::create_dir_all(dir.path()).unwrap();
        fs::write(
            dir.path().join(ARQUIVO),
            "não é json\n{\"volta\":1,\"ordem\":1,\"fase\":\"intencao\",\"acao\":\"clicar\",\"controle\":\"x\",\"site\":\"a.com\",\"sim\":false,\"desfecho\":null,\"quando\":\"2026-01-01T00:00:00Z\",\"quem\":\"ana\"}\n",
        )
        .unwrap();
        let linhas = ler(dir.path()).unwrap();
        assert_eq!(linhas.len(), 1);
        assert_eq!(linhas[0].acao, "clicar");
    }

    #[test]
    fn corta_texto_e_tira_quebra_de_linha() {
        let longo = "a".repeat(250);
        assert_eq!(cortar(&longo).chars().count(), MAX_TEXTO);
        assert_eq!(cortar("um\ndois\rtrês"), "um dois três");
    }

    #[test]
    fn arquivo_grande_vira_o_antigo() {
        let dir = tempdir().unwrap();
        fs::create_dir_all(dir.path()).unwrap();
        fs::write(
            dir.path().join(ARQUIVO),
            "x".repeat(LIMITE_BYTES as usize + 1),
        )
        .unwrap();
        fs::write(dir.path().join(ARQUIVO_ANTIGO), "antigo").unwrap();
        acrescentar(dir.path(), &registro("clicar"), "ana").unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join(ARQUIVO_ANTIGO)).unwrap(),
            "x".repeat(LIMITE_BYTES as usize + 1)
        );
        let linhas = ler(dir.path()).unwrap();
        assert_eq!(linhas.len(), 1);
        assert_eq!(linhas[0].acao, "clicar");
    }

    #[test]
    fn devolve_no_maximo_cem() {
        let dir = tempdir().unwrap();
        for i in 0..105 {
            let mut r = registro(&format!("acao-{i}"));
            r.ordem = i;
            acrescentar(dir.path(), &r, "ana").unwrap();
        }
        let linhas = ler(dir.path()).unwrap();
        assert_eq!(linhas.len(), MAX_LINHAS);
        assert_eq!(linhas[0].acao, "acao-104");
    }
}
