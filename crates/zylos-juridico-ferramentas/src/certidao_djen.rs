//! A certidão em PDF de cada comunicação do DJEN (F85.4), com o SHA-256 num `.json` ao lado. A
//! primeira cópia guardada vale para sempre: nunca é sobrescrita, e a alterada no disco é erro.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use zylos_juridico::djen::Comunicacao;
use zylos_juridico::hashes::sha256_hex;

use crate::consulta_djen::Api;
use crate::djen;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Certidao {
    pub hash: String,
    pub sha256: String,
    pub bytes: u64,
    pub baixada_em: String,
}

#[derive(Debug)]
pub struct Guardada {
    pub certidao: Certidao,
    pub caminho: PathBuf,
    pub nova: bool,
}

fn nome_arquivo(c: &Comunicacao) -> String {
    match c.id {
        Some(id) => format!("djen-{id}.pdf"),
        None => {
            let hash = c.hash.as_deref().unwrap_or("");
            let resumo = sha256_hex(hash.as_bytes());
            format!("djen-{}.pdf", &resumo[..16.min(resumo.len())])
        }
    }
}

fn caminho_pdf(pasta: &Path, c: &Comunicacao) -> PathBuf {
    pasta.join(nome_arquivo(c))
}

fn caminho_json(pasta: &Path, c: &Comunicacao) -> PathBuf {
    let nome = nome_arquivo(c);
    let nome_json = nome.replace(".pdf", ".json");
    pasta.join(nome_json)
}

/// A já guardada, com o SHA-256 conferido; PDF que mudou no disco é erro, nunca é trocado.
pub fn guardada(pasta: &Path, c: &Comunicacao) -> Result<Option<Guardada>> {
    let caminho_pdf = caminho_pdf(pasta, c);
    let caminho_json = caminho_json(pasta, c);
    if !caminho_pdf.exists() {
        return Ok(None);
    }
    if !caminho_json.exists() {
        return Err(anyhow::anyhow!(
            "há um PDF sem o registro ao lado em {}",
            caminho_pdf.display()
        ));
    }
    let texto = fs::read_to_string(&caminho_json)
        .with_context(|| format!("não deu para ler {}", caminho_json.display()))?;
    let certidao: Certidao = serde_json::from_str(&texto).with_context(|| {
        format!(
            "o registro {} não veio no formato esperado",
            caminho_json.display()
        )
    })?;
    let bytes = fs::read(&caminho_pdf)
        .with_context(|| format!("não deu para ler {}", caminho_pdf.display()))?;
    if sha256_hex(&bytes) != certidao.sha256 {
        return Err(anyhow::anyhow!(
            "o PDF guardado em {} não confere com o registro",
            caminho_pdf.display()
        ));
    }
    Ok(Some(Guardada {
        certidao,
        caminho: caminho_pdf,
        nova: false,
    }))
}

/// Baixa e guarda a certidão; se já há uma guardada, devolve essa sem consultar.
pub async fn guardar(api: &Api, pasta: &Path, c: &Comunicacao) -> Result<Guardada> {
    if let Some(ja) = guardada(pasta, c)? {
        return Ok(ja);
    }
    let hash = c
        .hash
        .as_deref()
        .filter(|h| !h.is_empty())
        .context("esta publicação não traz o código da certidão")?;
    let bytes = api.certidao(hash).await?;
    gravar_nova(pasta, c, hash, &bytes)
}

/// O `.json` vai primeiro e o PDF por último: um PDF no disco sempre tem o registro ao lado.
fn gravar_nova(pasta: &Path, c: &Comunicacao, hash: &str, bytes: &[u8]) -> Result<Guardada> {
    fs::create_dir_all(pasta).with_context(|| format!("criando {}", pasta.display()))?;
    let trava = fs::File::create(pasta.join("certidoes.lock"))?;
    trava.lock().context("trancando a pasta das certidões")?;
    if let Some(ja) = guardada(pasta, c)? {
        return Ok(ja);
    }
    let certidao = Certidao {
        hash: hash.to_string(),
        sha256: sha256_hex(bytes),
        bytes: bytes.len() as u64,
        baixada_em: chrono::Utc::now().to_rfc3339(),
    };
    djen::gravar_atomico(
        &caminho_json(pasta, c),
        &serde_json::to_vec_pretty(&certidao)?,
    )?;
    let caminho = caminho_pdf(pasta, c);
    let mut pdf = tempfile::NamedTempFile::new_in(pasta)?;
    pdf.write_all(bytes)?;
    pdf.as_file().sync_all()?;
    pdf.persist_noclobber(&caminho)
        .with_context(|| format!("guardando {}", caminho.display()))?;
    Ok(Guardada {
        certidao,
        caminho,
        nova: true,
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn comunicacao(id: Option<u64>, hash: Option<&str>) -> Comunicacao {
        Comunicacao {
            id,
            hash: hash.map(|h| h.to_string()),
            ..Default::default()
        }
    }

    async fn servidor(responder: Arc<dyn Fn() -> (u16, String) + Send + Sync>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut fluxo, _)) = listener.accept().await {
                let responder = Arc::clone(&responder);
                tokio::spawn(async move {
                    let mut buffer = Vec::new();
                    let mut linha = [0u8; 4096];
                    loop {
                        match fluxo.read(&mut linha).await {
                            Ok(0) | Err(_) => break,
                            Ok(n) => {
                                buffer.extend_from_slice(&linha[..n]);
                                if buffer.windows(4).any(|w| w == b"\r\n\r\n") {
                                    break;
                                }
                            }
                        }
                    }
                    let (status, corpo) = responder();
                    let resposta = format!(
                        "HTTP/1.1 {status} OK\r\ncontent-type: application/pdf\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corpo}",
                        corpo.len()
                    );
                    let _ = fluxo.write_all(resposta.as_bytes()).await;
                });
            }
        });
        format!("http://{endereco}")
    }

    #[tokio::test]
    async fn baixar_duas_vezes_faz_um_pedido_so_e_nao_muda() {
        let chamadas = Arc::new(Mutex::new(0u32));
        let responder: Arc<dyn Fn() -> (u16, String) + Send + Sync> = Arc::new({
            let chamadas = Arc::clone(&chamadas);
            move || {
                let mut n = chamadas.lock().unwrap();
                *n += 1;
                if *n == 1 {
                    (200, "%PDF-1.4 primeiro".to_string())
                } else {
                    (200, "%PDF-1.4 segundo".to_string())
                }
            }
        });
        let url = servidor(responder).await;
        let api = crate::consulta_djen::Api::simulada(&url, 2).unwrap();
        let pasta = tempfile::tempdir().unwrap();
        let c = comunicacao(Some(42), Some("abc123"));
        let primeira = guardar(&api, pasta.path(), &c).await.unwrap();
        assert!(primeira.nova);
        let segunda = guardar(&api, pasta.path(), &c).await.unwrap();
        assert!(!segunda.nova);
        assert_eq!(*chamadas.lock().unwrap(), 1);
        let bytes = fs::read(pasta.path().join("djen-42.pdf")).unwrap();
        assert_eq!(bytes, b"%PDF-1.4 primeiro");
    }

    #[tokio::test]
    async fn pagina_de_erro_com_status_200_nao_e_guardada() {
        let responder: Arc<dyn Fn() -> (u16, String) + Send + Sync> =
            Arc::new(|| (200, "<html>erro</html>".to_string()));
        let url = servidor(responder).await;
        let api = crate::consulta_djen::Api::simulada(&url, 2).unwrap();
        let pasta = tempfile::tempdir().unwrap();
        let c = comunicacao(Some(7), Some("abc123"));
        let erro = guardar(&api, pasta.path(), &c).await.unwrap_err();
        assert!(format!("{erro:#}").contains("PDF"));
        assert!(!pasta.path().join("djen-7.pdf").exists());
    }

    #[tokio::test]
    async fn hash_invalido_nao_gera_pedido() {
        let chamadas = Arc::new(Mutex::new(0u32));
        let responder: Arc<dyn Fn() -> (u16, String) + Send + Sync> = Arc::new({
            let chamadas = Arc::clone(&chamadas);
            move || {
                *chamadas.lock().unwrap() += 1;
                (200, "%PDF-1.4".to_string())
            }
        });
        let url = servidor(responder).await;
        let api = crate::consulta_djen::Api::simulada(&url, 2).unwrap();
        let pasta = tempfile::tempdir().unwrap();
        let c = comunicacao(Some(9), Some("../x"));
        let erro = guardar(&api, pasta.path(), &c).await.unwrap_err();
        assert!(format!("{erro:#}").contains("inválido"));
        assert_eq!(*chamadas.lock().unwrap(), 0);
    }

    #[tokio::test]
    async fn pdf_alterado_no_disco_e_erro_e_continua_como_esta() {
        let responder: Arc<dyn Fn() -> (u16, String) + Send + Sync> =
            Arc::new(|| (200, "%PDF-1.4 original".to_string()));
        let url = servidor(responder).await;
        let api = crate::consulta_djen::Api::simulada(&url, 2).unwrap();
        let pasta = tempfile::tempdir().unwrap();
        let c = comunicacao(Some(11), Some("abc123"));
        guardar(&api, pasta.path(), &c).await.unwrap();
        fs::write(pasta.path().join("djen-11.pdf"), b"%PDF-1.4 adulterado").unwrap();
        let erro = guardada(pasta.path(), &c).unwrap_err();
        assert!(format!("{erro:#}").contains("não confere"));
        assert_eq!(
            fs::read(pasta.path().join("djen-11.pdf")).unwrap(),
            b"%PDF-1.4 adulterado"
        );
    }
}
