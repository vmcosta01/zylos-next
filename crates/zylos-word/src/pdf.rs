//! PDF de um documento pelo programa que há no computador: Word no Windows, ou LibreOffice.

use std::ffi::OsStr;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conversor {
    Word,
    LibreOffice(PathBuf),
}

/// No Windows tenta o Microsoft Word; em qualquer sistema, o LibreOffice
/// (variável ZYLOS_SOFFICE, PATH, e os lugares comuns do Windows, Linux e macOS).
pub fn conversores(ambiente: &dyn Fn(&str) -> Option<String>) -> Vec<Conversor> {
    let mut lista: Vec<Conversor> = Vec::new();
    if cfg!(windows) {
        lista.push(Conversor::Word);
    }
    if let Some(caminho) = ambiente("ZYLOS_SOFFICE") {
        let caminho = caminho.trim();
        if !caminho.is_empty() {
            lista.push(Conversor::LibreOffice(PathBuf::from(caminho)));
        }
    }
    if let Some(caminho) = no_path("soffice") {
        lista.push(Conversor::LibreOffice(caminho));
    }
    for lugar in lugares_comuns() {
        if lugar.is_file() {
            lista.push(Conversor::LibreOffice(lugar));
        }
    }
    let mut unicos: Vec<Conversor> = Vec::new();
    for conversor in lista {
        if !unicos.contains(&conversor) {
            unicos.push(conversor);
        }
    }
    unicos
}

fn no_path(nome: &str) -> Option<PathBuf> {
    let nomes: Vec<String> = if cfg!(windows) {
        vec![nome.to_string(), format!("{nome}.exe")]
    } else {
        vec![nome.to_string()]
    };
    let dirs = std::env::var_os("PATH")?;
    std::env::split_paths(&dirs)
        .flat_map(|dir| nomes.iter().map(move |nome| dir.join(nome)))
        .find(|candidato| candidato.is_file())
}

fn lugares_comuns() -> Vec<PathBuf> {
    let mut lista: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for variavel in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(base) = std::env::var_os(variavel) {
                lista.push(
                    PathBuf::from(base)
                        .join("LibreOffice")
                        .join("program")
                        .join("soffice.exe"),
                );
            }
        }
    } else if cfg!(target_os = "macos") {
        lista.push(PathBuf::from(
            "/Applications/LibreOffice.app/Contents/MacOS/soffice",
        ));
    } else {
        lista.push(PathBuf::from("/usr/bin/soffice"));
        lista.push(PathBuf::from("/usr/local/bin/soffice"));
        lista.push(PathBuf::from("/opt/libreoffice/program/soffice"));
    }
    lista
}

/// Converte e devolve os bytes do PDF. Tenta cada conversor em ordem; erro junta
/// os motivos e termina com "abra o arquivo no Word e salve como PDF".
/// O segundo item é um aviso quando o LibreOffice converteu um .docx.
pub fn para_pdf(
    origem: &Path,
    conversores: &[Conversor],
    limite: Duration,
) -> anyhow::Result<(Vec<u8>, Option<String>)> {
    if conversores.is_empty() {
        return Err(anyhow::anyhow!(
            "nenhum conversor encontrado: abra o arquivo no Word e salve como PDF"
        ));
    }
    let extensao = origem
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("bin")
        .to_string();
    let pasta = tempfile::tempdir()
        .map_err(|e| anyhow::anyhow!("não consegui criar pasta temporária: {e}"))?;
    let entrada = pasta.path().join(format!("entrada.{extensao}"));
    let saida = pasta.path().join("entrada.pdf");
    fs::copy(origem, &entrada).map_err(|e| {
        anyhow::anyhow!("não consegui copiar o arquivo para a pasta temporária: {e}")
    })?;
    let mut motivos: Vec<String> = Vec::new();
    for conversor in conversores {
        match tentar(conversor, &entrada, &saida, limite) {
            Ok((bytes, aviso)) => return Ok((bytes, aviso)),
            Err(motivo) if motivo == "PENDENTE" => {
                return Err(anyhow::anyhow!(
                    "o documento tem alterações ou comentários pendentes: aceite ou remova antes de converter"
                ));
            }
            Err(motivo) => motivos.push(motivo),
        }
    }
    let mut texto = String::from("não consegui converter o arquivo");
    for motivo in &motivos {
        texto.push_str("\n- ");
        texto.push_str(motivo);
    }
    texto.push_str("\nabra o arquivo no Word e salve como PDF");
    Err(anyhow::anyhow!(texto))
}

fn tentar(
    conversor: &Conversor,
    entrada: &Path,
    saida: &Path,
    limite: Duration,
) -> Result<(Vec<u8>, Option<String>), String> {
    let pasta = entrada.parent().unwrap_or(Path::new("."));
    // Sobra de um conversor que falhou não pode passar por resultado deste.
    let _ = fs::remove_file(saida);
    let mut comando = match conversor {
        Conversor::LibreOffice(caminho) => {
            let mut cmd = Command::new(caminho);
            cmd.arg("--headless")
                .arg("--norestore")
                .arg(format!(
                    "-env:UserInstallation={}",
                    url_arquivo(&pasta.join("perfil"))
                ))
                .arg("--convert-to")
                .arg("pdf")
                .arg("--outdir")
                .arg(pasta)
                .arg(entrada);
            cmd
        }
        Conversor::Word => {
            let script = pasta.join("converter.ps1");
            fs::write(&script, SCRIPT_WORD)
                .map_err(|e| format!("não consegui gravar o script do Word: {e}"))?;
            let mut cmd = Command::new("powershell.exe");
            cmd.arg("-NoProfile")
                .arg("-NonInteractive")
                .arg("-ExecutionPolicy")
                .arg("Bypass")
                .arg("-File")
                .arg(&script)
                .env("ZYLOS_ENTRADA", entrada)
                .env("ZYLOS_SAIDA", saida);
            cmd
        }
    };
    comando
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        comando.creation_flags(0x08000000);
    }
    let mut filho = comando
        .spawn()
        .map_err(|e| format!("não consegui iniciar o conversor: {e}"))?;
    let stdout = ler_em_thread(filho.stdout.take());
    let stderr = ler_em_thread(filho.stderr.take());
    let inicio = Instant::now();
    loop {
        match filho.try_wait() {
            Ok(Some(status)) => {
                let _ = stdout.join();
                let dados_erro = stderr.join().unwrap_or_default();
                if !status.success() {
                    let fim = String::from_utf8_lossy(&dados_erro);
                    let fim = fim.trim();
                    if status.code() == Some(3) {
                        return Err("PENDENTE".to_string());
                    }
                    let mut motivo = format!(
                        "o conversor terminou com erro (código {})",
                        status.code().unwrap_or(-1)
                    );
                    if !fim.is_empty() {
                        let fim: String = fim.chars().take(400).collect();
                        motivo.push_str(": ");
                        motivo.push_str(&fim);
                    }
                    return Err(motivo);
                }
                break;
            }
            Ok(None) => {
                if inicio.elapsed() >= limite {
                    let _ = filho.kill();
                    let _ = filho.wait();
                    let _ = stdout.join();
                    let _ = stderr.join();
                    return Err(format!(
                        "tempo limite de {} ms estourado",
                        limite.as_millis()
                    ));
                }
                thread::sleep(Duration::from_millis(100));
            }
            Err(e) => {
                let _ = filho.kill();
                let _ = filho.wait();
                let _ = stdout.join();
                let _ = stderr.join();
                return Err(format!("erro ao esperar o conversor: {e}"));
            }
        }
    }
    let bytes = fs::read(saida).map_err(|e| format!("o conversor não gerou o PDF: {e}"))?;
    if !bytes.starts_with(b"%PDF-") {
        return Err("a saída do conversor não é um PDF".to_string());
    }
    let aviso = match conversor {
        Conversor::LibreOffice(_) if entrada.extension().and_then(OsStr::to_str) == Some("docx") => {
            Some("convertido pelo LibreOffice: confira a paginação e se não há marcas de revisão no PDF".to_string())
        }
        _ => None,
    };
    Ok((bytes, aviso))
}

fn ler_em_thread<R: Read + Send + 'static>(fluxo: Option<R>) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut dados = Vec::new();
        if let Some(mut f) = fluxo {
            let _ = f.read_to_end(&mut dados);
        }
        dados
    })
}

const SCRIPT_WORD: &str = r#"
$ErrorActionPreference = 'Stop'
$word = $null
$doc = $null
try {
    $word = New-Object -ComObject Word.Application
    $word.Visible = $false
    $word.DisplayAlerts = 0
    $word.AutomationSecurity = 3
    $doc = $word.Documents.Open($env:ZYLOS_ENTRADA, $false, $true)
    if ($doc.Revisions.Count -gt 0 -or $doc.Comments.Count -gt 0) {
        [Console]::Error.WriteLine('PENDENTE')
        exit 3
    }
    $doc.ExportAsFixedFormat($env:ZYLOS_SAIDA, 17)
} catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 1
} finally {
    if ($doc -ne $null) { $doc.Close($false) }
    if ($word -ne $null) { $word.Quit() }
}
"#;

fn url_arquivo(caminho: &Path) -> String {
    let texto: String = caminho
        .to_string_lossy()
        .replace('\\', "/")
        .bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b':' | b'.' | b'_' | b'-' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect();
    if cfg!(windows) {
        format!("file:///{texto}")
    } else {
        format!("file://{texto}")
    }
}

#[cfg(all(test, unix))]
mod testes {
    use super::*;
    use std::fs;
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::time::Duration;

    fn pdf_falso() -> Vec<u8> {
        b"%PDF-1.4\n% falso\n".to_vec()
    }

    fn escrever_executavel(pasta: &Path, nome: &str, conteudo: &str) -> PathBuf {
        let caminho = pasta.join(nome);
        // Outro processo grava: um arquivo aberto aqui para escrita passaria aos filhos
        // dos testes vizinhos, e rodá-lo daria "Text file busy".
        let mut filho = std::process::Command::new("sh")
            .args(["-c", "cat > \"$0\""])
            .arg(&caminho)
            .stdin(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut entrada = filho.stdin.take().unwrap();
        entrada.write_all(conteudo.as_bytes()).unwrap();
        drop(entrada);
        assert!(filho.wait().unwrap().success());
        let mut perms = fs::metadata(&caminho).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&caminho, perms).unwrap();
        caminho
    }

    fn origem_docx(pasta: &Path) -> PathBuf {
        let origem = pasta.join("documento.docx");
        fs::write(&origem, b"conteudo").unwrap();
        origem
    }

    #[test]
    fn conversor_falso_copia_pdf_com_aviso() {
        let pasta = tempfile::tempdir().unwrap();
        let pdf = pasta.path().join("modelo.pdf");
        fs::write(&pdf, pdf_falso()).unwrap();
        let script = escrever_executavel(
            pasta.path(),
            "falso.sh",
            "#!/bin/sh\noutdir=\"\"\nwhile [ $# -gt 0 ]; do case \"$1\" in --outdir) shift; outdir=\"$1\";; esac; shift; done\ncp \"$(dirname \"$0\")/modelo.pdf\" \"$outdir/entrada.pdf\"\n",
        );
        let origem = origem_docx(pasta.path());
        let (bytes, aviso) = para_pdf(
            &origem,
            &[Conversor::LibreOffice(script)],
            Duration::from_secs(10),
        )
        .unwrap();
        assert_eq!(bytes, pdf_falso());
        assert_eq!(
            aviso.as_deref(),
            Some("convertido pelo LibreOffice: confira a paginação e se não há marcas de revisão no PDF")
        );
    }

    #[test]
    fn falha_mostra_o_stderr() {
        let pasta = tempfile::tempdir().unwrap();
        let script = escrever_executavel(
            pasta.path(),
            "falha.sh",
            "#!/bin/sh\necho 'falhou por motivo inventado' >&2\nexit 1\n",
        );
        let origem = origem_docx(pasta.path());
        let erro = para_pdf(
            &origem,
            &[Conversor::LibreOffice(script)],
            Duration::from_secs(10),
        )
        .unwrap_err();
        assert!(erro.to_string().contains("falhou por motivo inventado"));
        assert!(erro.to_string().contains("salve como PDF"));
    }

    #[test]
    fn dorme_e_estoura_o_limite_curto() {
        let pasta = tempfile::tempdir().unwrap();
        let script = escrever_executavel(pasta.path(), "dorme.sh", "#!/bin/sh\nexec sleep 30\n");
        let origem = origem_docx(pasta.path());
        let erro = para_pdf(
            &origem,
            &[Conversor::LibreOffice(script)],
            Duration::from_millis(300),
        )
        .unwrap_err();
        assert!(erro.to_string().contains("tempo limite"));
    }

    #[test]
    fn saida_que_nao_e_pdf_da_erro() {
        let pasta = tempfile::tempdir().unwrap();
        let script = escrever_executavel(
            pasta.path(),
            "texto.sh",
            "#!/bin/sh\noutdir=\"\"\nwhile [ $# -gt 0 ]; do case \"$1\" in --outdir) shift; outdir=\"$1\";; esac; shift; done\nprintf 'não é pdf' > \"$outdir/entrada.pdf\"\n",
        );
        let origem = origem_docx(pasta.path());
        let erro = para_pdf(
            &origem,
            &[Conversor::LibreOffice(script)],
            Duration::from_secs(10),
        )
        .unwrap_err();
        assert!(erro.to_string().contains("não é um PDF"));
    }

    #[test]
    fn nenhum_conversor_pede_salvar_no_word() {
        let pasta = tempfile::tempdir().unwrap();
        let origem = origem_docx(pasta.path());
        let erro = para_pdf(&origem, &[], Duration::from_secs(10)).unwrap_err();
        assert!(erro.to_string().contains("salve como PDF"));
    }

    #[test]
    fn segundo_conversor_e_tentado_quando_o_primeiro_falha() {
        let pasta = tempfile::tempdir().unwrap();
        let pdf = pasta.path().join("modelo.pdf");
        fs::write(&pdf, pdf_falso()).unwrap();
        let primeiro = escrever_executavel(
            pasta.path(),
            "primeiro.sh",
            "#!/bin/sh\necho 'primeiro falhou' >&2\nexit 1\n",
        );
        let segundo = escrever_executavel(
            pasta.path(),
            "segundo.sh",
            "#!/bin/sh\noutdir=\"\"\nwhile [ $# -gt 0 ]; do case \"$1\" in --outdir) shift; outdir=\"$1\";; esac; shift; done\ncp \"$(dirname \"$0\")/modelo.pdf\" \"$outdir/entrada.pdf\"\n",
        );
        let origem = origem_docx(pasta.path());
        let (bytes, aviso) = para_pdf(
            &origem,
            &[
                Conversor::LibreOffice(primeiro),
                Conversor::LibreOffice(segundo),
            ],
            Duration::from_secs(10),
        )
        .unwrap();
        assert_eq!(bytes, pdf_falso());
        assert!(aviso.is_some());
    }

    #[test]
    fn nome_estranho_nao_aparece_nos_argumentos() {
        let pasta = tempfile::tempdir().unwrap();
        let script = escrever_executavel(
            pasta.path(),
            "grava.sh",
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$(dirname \"$0\")/args.txt\"\noutdir=\"\"\nwhile [ $# -gt 0 ]; do case \"$1\" in --outdir) shift; outdir=\"$1\";; esac; shift; done\nprintf '%%PDF-1.4\\n' > \"$outdir/entrada.pdf\"\n",
        );
        let nome = "-petição \"com aspas\" e espaços.docx";
        let origem = pasta.path().join(nome);
        fs::write(&origem, b"conteudo").unwrap();
        let (bytes, _) = para_pdf(
            &origem,
            &[Conversor::LibreOffice(script)],
            Duration::from_secs(10),
        )
        .unwrap();
        assert!(bytes.starts_with(b"%PDF-"));
        let args = fs::read_to_string(pasta.path().join("args.txt")).unwrap();
        assert!(!args.contains("petição"));
        assert!(!args.contains("aspas"));
        assert!(args.contains("entrada.docx"));
    }

    #[test]
    fn url_arquivo_usa_barras_normais() {
        let caminho = PathBuf::from("/tmp/pasta/perfil");
        assert_eq!(url_arquivo(&caminho), "file:///tmp/pasta/perfil");
    }
}
