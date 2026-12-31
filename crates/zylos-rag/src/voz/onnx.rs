//! A biblioteca do ONNX Runtime, que o Kitten e o loudr usam. É baixada pela pessoa junto com a
//! voz e aberta na hora: nada dela vem na compilação.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::embeddings_onnx::{garantir_arquivos, pasta_modelos, ArquivoModelo};
use crate::voz::{falhou, gravar, ErroVoz};

const URL: &str = "https://github.com/microsoft/onnxruntime/releases/download/v1.27.0";

struct Pacote {
    arquivo: ArquivoModelo,
    /// O caminho da biblioteca dentro do pacote.
    dentro: &'static str,
    biblioteca: &'static str,
}

/// O pacote deste sistema; `None` onde estas vozes não funcionam.
const PACOTE: Option<Pacote> = if cfg!(all(windows, target_arch = "x86_64")) {
    Some(Pacote {
        arquivo: ArquivoModelo {
            nome: "pacote.zip",
            remoto: "onnxruntime-win-x64-1.27.0.zip",
            sha256: "c5c81710938e68079ff1a192b04897faabe4b43830d48f39f27ecd4e16138bfc",
            bytes: 77_086_915,
        },
        dentro: "onnxruntime-win-x64-1.27.0/lib/onnxruntime.dll",
        biblioteca: "onnxruntime.dll",
    })
} else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
    Some(Pacote {
        arquivo: ArquivoModelo {
            nome: "pacote.tgz",
            remoto: "onnxruntime-linux-x64-1.27.0.tgz",
            sha256: "547e40a48f1fe73e3f812d7c88a948612c23f896b91e4e2ee1e232d7b468246f",
            bytes: 8_831_605,
        },
        dentro: "onnxruntime-linux-x64-1.27.0/lib/libonnxruntime.so.1.27.0",
        biblioteca: "libonnxruntime.so",
    })
} else {
    None
};
const SEM_PACOTE: &str = "esta voz só funciona em Windows ou Linux de 64 bits (x64)";

pub fn pasta(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    pasta_modelos(ambiente).join("onnxruntime-1.27.0")
}

pub fn presente(pasta: &Path) -> bool {
    PACOTE.is_some_and(|p| pasta.join(p.biblioteca).is_file())
}

/// Baixa o pacote, conferindo o SHA-256, e guarda só a biblioteca.
pub async fn baixar(pasta: &Path) -> Result<(), String> {
    let p = PACOTE.ok_or(SEM_PACOTE)?;
    if presente(pasta) {
        return Ok(());
    }
    garantir_arquivos("onnxruntime", pasta, URL, true, &[p.arquivo]).await?;
    let pasta = pasta.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let pacote = pasta.join(p.arquivo.nome);
        let bytes = std::fs::read(&pacote).map_err(|e| format!("{}: {e}", pacote.display()))?;
        let biblioteca = if p.arquivo.nome.ends_with(".zip") {
            crate::formatos::arquivo_do_zip(&bytes, p.dentro)?
        } else {
            arquivo_do_tgz(&bytes, p.dentro)?
        };
        gravar(&pasta.join(p.biblioteca), &biblioteca)?;
        let _ = std::fs::remove_file(&pacote);
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

fn arquivo_do_tgz(tgz: &[u8], caminho: &str) -> Result<Vec<u8>, String> {
    let ruim = |e: std::io::Error| format!("pacote do ONNX Runtime: {e}");
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(tgz));
    for entrada in tar.entries().map_err(ruim)? {
        let mut entrada = entrada.map_err(ruim)?;
        if entrada.path().is_ok_and(|p| p == Path::new(caminho)) {
            let mut conteudo = Vec::new();
            std::io::Read::read_to_end(&mut entrada, &mut conteudo).map_err(ruim)?;
            return Ok(conteudo);
        }
    }
    Err(format!("{caminho} não veio no pacote do ONNX Runtime"))
}

/// Abre a biblioteca, uma vez por processo.
pub fn ligar(pasta: &Path) -> Result<(), ErroVoz> {
    static LIGADA: OnceLock<Result<(), ErroVoz>> = OnceLock::new();
    let p = PACOTE.ok_or_else(|| ErroVoz::Falta(SEM_PACOTE.into()))?;
    if !presente(pasta) {
        return Err(super::nao_baixada());
    }
    LIGADA
        .get_or_init(|| {
            let biblioteca = pasta.join(p.biblioteca);
            // O `loudkit` só acha a biblioteca por esta variável.
            if std::env::var_os("ORT_DYLIB_PATH").is_none() {
                std::env::set_var("ORT_DYLIB_PATH", &biblioteca);
            }
            // As versões oficiais mandam dados de uso para a Microsoft no Windows.
            let _ = ort::init_from(&biblioteca)
                .map_err(falhou)?
                .with_name("zylos")
                .with_telemetry(false)
                .commit();
            Ok(())
        })
        .clone()
}
