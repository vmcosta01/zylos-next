//! Capturas das execuções (F25.1m), para o visor quadro a quadro estilo rerun.
//!
//! Toda imagem que uma ferramenta devolve (tela do navegador, do computador, do celular) vai
//! para um arquivo, e o passo ganha `detalhe.capturas` com os nomes. O visor do cockpit lê a
//! lista (`GET /execucoes/:id/quadros`) e mostra quadro a quadro, com a linha do tempo dos
//! passos e as métricas no mesmo eixo.
//!
//! Layout: `<raiz>/<execução>/<passo com 5 dígitos>-<n>.<png|jpg|webp|gif>`.

use std::io;
use std::path::{Path, PathBuf};

use base64::Engine;
use zylos_pensar::conversa::Parte;

/// Imagens maiores que isto (já decodificadas) não são guardadas.
pub const MAX_IMAGEM: usize = 8 * 1024 * 1024;
/// Quadros por execução; os que passarem ficam só na conversa.
pub const MAX_QUADROS: usize = 2_000;

fn extensao(mime: &str) -> Option<&'static str> {
    Some(match mime {
        "image/png" => "png",
        "image/jpeg" | "image/jpg" => "jpg",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => return None,
    })
}

/// O tipo do arquivo pela extensão (para servir de volta).
pub fn mime_de(arquivo: &str) -> &'static str {
    match arquivo.rsplit('.').next().unwrap_or("") {
        "jpg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => "image/png",
    }
}

/// Id de execução que pode virar pasta.
fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Nome de arquivo que este módulo gera (e só esse pode ser lido de volta).
pub fn nome_valido(n: &str) -> bool {
    let Some((base, ext)) = n.rsplit_once('.') else {
        return false;
    };
    let Some((passo, k)) = base.split_once('-') else {
        return false;
    };
    matches!(ext, "png" | "jpg" | "webp" | "gif")
        && passo.len() == 5
        && passo.chars().all(|c| c.is_ascii_digit())
        && !k.is_empty()
        && k.len() <= 4
        && k.chars().all(|c| c.is_ascii_digit())
}

fn pasta(raiz: &Path, execucao: &str) -> io::Result<PathBuf> {
    if !id_valido(execucao) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "id de execução inválido",
        ));
    }
    Ok(raiz.join(execucao))
}

/// Guarda as imagens das partes de um passo. Devolve os nomes, na ordem.
pub fn guardar(raiz: &Path, execucao: &str, passo: u32, partes: &[Parte]) -> Vec<String> {
    let imagens: Vec<(&str, &str)> = partes
        .iter()
        .filter_map(|p| match p {
            Parte::Imagem { mime, base64 } => Some((mime.as_str(), base64.as_str())),
            _ => None,
        })
        .collect();
    if imagens.is_empty() {
        return Vec::new();
    }
    let Ok(dir) = pasta(raiz, execucao) else {
        return Vec::new();
    };
    if std::fs::create_dir_all(&dir).is_err() {
        return Vec::new();
    }
    let ja = std::fs::read_dir(&dir).map(|d| d.count()).unwrap_or(0);
    let mut nomes = Vec::new();
    for (k, (mime, b64)) in imagens.into_iter().enumerate() {
        if ja + nomes.len() >= MAX_QUADROS {
            break;
        }
        // Grande demais já em base64: nem decodifica.
        if b64.len() > MAX_IMAGEM / 3 * 4 + 8 {
            continue;
        }
        let Some(ext) = extensao(mime) else { continue };
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64) else {
            continue;
        };
        if bytes.is_empty() || bytes.len() > MAX_IMAGEM {
            continue;
        }
        let nome = format!("{passo:05}-{}.{ext}", k + 1);
        if std::fs::write(dir.join(&nome), &bytes).is_ok() {
            nomes.push(nome);
        }
    }
    nomes
}

/// Lê um quadro guardado.
pub fn ler(raiz: &Path, execucao: &str, arquivo: &str) -> io::Result<Vec<u8>> {
    if !nome_valido(arquivo) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "nome de quadro inválido",
        ));
    }
    let caminho = pasta(raiz, execucao)?.join(arquivo);
    // Confere o tamanho no disco antes de ler, para não carregar um arquivo enorme.
    if std::fs::metadata(&caminho)?.len() > MAX_IMAGEM as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "quadro maior que o limite permitido",
        ));
    }
    std::fs::read(caminho)
}

/// Apaga os quadros com mais de `idade`, de todas as execuções. Devolve quantos.
pub fn apagar_antigas(raiz: &Path, idade: std::time::Duration) -> usize {
    let pastas = std::fs::read_dir(raiz).into_iter().flatten().flatten();
    let mut apagadas = 0;
    // `file_type` não segue atalho: só pastas de verdade.
    for p in pastas.filter(|p| p.file_type().is_ok_and(|t| t.is_dir())) {
        for arq in std::fs::read_dir(p.path()).into_iter().flatten().flatten() {
            let velho = arq
                .metadata()
                .and_then(|m| m.modified())
                .is_ok_and(|m| m.elapsed().is_ok_and(|i| i >= idade));
            if velho
                && nome_valido(&arq.file_name().to_string_lossy())
                && std::fs::remove_file(arq.path()).is_ok()
            {
                apagadas += 1;
            }
        }
        // Só sai se ficou vazia.
        let _ = std::fs::remove_dir(p.path());
    }
    apagadas
}

/// Apaga os quadros de uma execução (quando ela é apagada).
pub fn apagar(raiz: &Path, execucao: &str) -> io::Result<()> {
    let p = pasta(raiz, execucao)?;
    match std::fs::remove_dir_all(p) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        r => r,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarda_le_e_recusa_o_que_nao_e_quadro() {
        let d = tempfile::tempdir().unwrap();
        let b64 = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
        let partes = vec![
            Parte::texto("tela"),
            Parte::Imagem {
                mime: "image/png".into(),
                base64: b64(b"\x89PNG um"),
            },
            Parte::Imagem {
                mime: "image/jpeg".into(),
                base64: b64(b"jpg dois"),
            },
            Parte::Imagem {
                mime: "image/svg+xml".into(),
                base64: b64(b"<svg/>"),
            },
            Parte::Imagem {
                mime: "image/png".into(),
                base64: "não é base64!".into(),
            },
        ];
        let n = guardar(d.path(), "exec-1", 7, &partes);
        assert_eq!(n, vec!["00007-1.png", "00007-2.jpg"]);
        assert_eq!(
            ler(d.path(), "exec-1", "00007-1.png").unwrap(),
            b"\x89PNG um"
        );
        assert_eq!(mime_de("00007-2.jpg"), "image/jpeg");
        assert!(guardar(d.path(), "exec-1", 8, &[Parte::texto("só texto")]).is_empty());
        assert!(guardar(d.path(), "../fora", 1, &partes).is_empty());
        for ruim in [
            "../x.png",
            "00007-1.txt",
            "7-1.png",
            "00007-.png",
            "00007-1.png/..",
            "a",
        ] {
            assert!(ler(d.path(), "exec-1", ruim).is_err(), "{ruim}");
        }
        assert!(ler(d.path(), "..", "00007-1.png").is_err());
        apagar(d.path(), "exec-1").unwrap();
        assert!(ler(d.path(), "exec-1", "00007-1.png").is_err());
        apagar(d.path(), "exec-1").unwrap();
    }

    #[test]
    fn apaga_so_os_quadros_que_passaram_da_idade() {
        let d = tempfile::tempdir().unwrap();
        let imagem = Parte::Imagem {
            mime: "image/png".into(),
            base64: "iVBORw0KGgo=".into(),
        };
        assert_eq!(
            guardar(d.path(), "e1", 1, std::slice::from_ref(&imagem)).len(),
            1
        );
        assert_eq!(guardar(d.path(), "e2", 1, &[imagem]).len(), 1);
        std::fs::write(d.path().join("e2").join("nota.txt"), "x").unwrap();
        let hora = std::time::Duration::from_secs(3600);
        assert_eq!(apagar_antigas(d.path(), hora), 0);
        assert_eq!(apagar_antigas(d.path(), std::time::Duration::ZERO), 2);
        assert!(!d.path().join("e1").exists());
        assert!(d.path().join("e2").join("nota.txt").exists());
    }

    #[test]
    fn recusa_base64_grande_e_arquivo_acima_do_limite() {
        let d = tempfile::tempdir().unwrap();
        let partes = vec![Parte::Imagem {
            mime: "image/png".into(),
            base64: "A".repeat(MAX_IMAGEM / 3 * 4 + 9),
        }];
        assert!(guardar(d.path(), "exec-2", 1, &partes).is_empty());
        let dir = d.path().join("exec-3");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("00001-1.png"), vec![0u8; MAX_IMAGEM + 1]).unwrap();
        let err = ler(d.path(), "exec-3", "00001-1.png").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }
}
