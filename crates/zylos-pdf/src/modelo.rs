//! Modelo de leitura no próprio computador, para a página que o tesseract leu mal (F114.4).
//!
//! É o `llama-mtmd-cli`, do llama.cpp, aberto para uma página e fechado em seguida: não abre porta,
//! não usa a internet nem a placa de vídeo, e não deixa memória ocupada. Nasce desligado, e só liga
//! quando `ZYLOS_OCR_MODELO` aponta a pasta com o programa e os dois arquivos `.gguf`.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, TryLockError};
use std::time::{Duration, Instant};

use image::{imageops, GrayImage};

/// Memória que fica para o resto do computador.
const FOLGA_DE_MEMORIA: u64 = 4 << 30;
/// Uma página que passa disto é abandonada.
const LIMITE: Duration = Duration::from_secs(600);
/// Largura da página entregue ao modelo. Maior, a leitura demora muitas vezes mais e não melhora.
const LARGURA: u32 = 1000;

/// O que o modelo fez com a página.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Releitura {
    Lida(String),
    /// Não serviu: vale a leitura do tesseract.
    Fica(String),
    /// Faltou tempo ou memória agora: vale tentar de novo mais tarde.
    Depois(String),
}

#[derive(Debug, Clone)]
pub struct Modelo {
    programa: PathBuf,
    pesos: PathBuf,
    olhos: PathBuf,
    /// Memória que precisa estar livre para abrir o modelo.
    memoria: u64,
}

impl Modelo {
    /// A pasta traz o `llama-mtmd-cli` e dois `.gguf`: o do modelo e o dos olhos dele, com
    /// `mmproj` no nome.
    pub fn da_pasta(pasta: &Path) -> Result<Self, String> {
        let itens = std::fs::read_dir(pasta)
            .map_err(|e| format!("a pasta do modelo de leitura não abriu: {e}"))?;
        let (mut pesos, mut olhos) = (Vec::new(), Vec::new());
        for caminho in itens.flatten().map(|i| i.path()) {
            let nome = caminho.file_name().unwrap_or_default();
            let nome = nome.to_string_lossy().to_lowercase();
            if nome.ends_with(".gguf") {
                let lista = if nome.contains("mmproj") {
                    &mut olhos
                } else {
                    &mut pesos
                };
                lista.push(caminho);
            }
        }
        let programa = pasta.join(format!("llama-mtmd-cli{}", std::env::consts::EXE_SUFFIX));
        match (programa.is_file(), &pesos[..], &olhos[..]) {
            (true, [pesos], [olhos]) => {
                let tamanho = |c: &PathBuf| c.metadata().map_or(0, |m| m.len());
                Ok(Self {
                    programa,
                    pesos: pesos.clone(),
                    olhos: olhos.clone(),
                    // Aberto, o GLM-OCR ocupou 2,2 vezes o tamanho dos arquivos.
                    memoria: FOLGA_DE_MEMORIA + (tamanho(pesos) + tamanho(olhos)) * 9 / 4,
                })
            }
            _ => Err(
                "a pasta do modelo de leitura precisa ter o llama-mtmd-cli, um .gguf do modelo e \
                 um .gguf com mmproj no nome"
                    .into(),
            ),
        }
    }

    /// Lê a página. `firmes` são as letras que o tesseract leu com certeza: o modelo que devolve
    /// muito menos que isso pulou parte da página.
    pub(crate) fn ler(&self, pagina: &GrayImage, firmes: usize, prazo: Instant) -> Releitura {
        // Dois modelos abertos ao mesmo tempo não cabem na memória.
        static VEZ: Mutex<()> = Mutex::new(());
        // Quanto levou a última página, em segundos.
        static DEMORA: AtomicU64 = AtomicU64::new(90);
        let _vez = loop {
            match VEZ.try_lock() {
                Ok(vez) => break vez,
                Err(TryLockError::Poisoned(e)) => break e.into_inner(),
                Err(TryLockError::WouldBlock) if Instant::now() < prazo => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(TryLockError::WouldBlock) => {
                    return Releitura::Depois("o modelo estava ocupado".into())
                }
            }
        };
        let falta = prazo.saturating_duration_since(Instant::now());
        if falta < Duration::from_secs(DEMORA.load(Ordering::Relaxed)) {
            return Releitura::Depois("não havia tempo para mais uma página".into());
        }
        if memoria_livre() < self.memoria {
            return Releitura::Depois("faltou memória livre para abrir o modelo".into());
        }
        let inicio = Instant::now();
        let lido = self.rodar(pagina, prazo.min(inicio + LIMITE));
        let levou = inicio.elapsed().as_secs();
        match lido {
            Ok(Some(texto)) => {
                DEMORA.store(levou.max(1), Ordering::Relaxed);
                match conferir(&texto, firmes) {
                    Ok(()) => Releitura::Lida(texto),
                    Err(e) => Releitura::Fica(e.into()),
                }
            }
            Ok(None) if levou >= LIMITE.as_secs() => {
                Releitura::Fica("o modelo demorou demais nesta página".into())
            }
            Ok(None) => {
                // Assim a próxima chamada, com o mesmo tempo, não repete a espera à toa.
                DEMORA.store(levou + levou / 2, Ordering::Relaxed);
                Releitura::Depois("o tempo acabou no meio da página".into())
            }
            Err(e) => Releitura::Fica(e),
        }
    }

    /// O texto que o modelo escreveu, ou `None` se ele não terminou até `fim`.
    fn rodar(&self, pagina: &GrayImage, fim: Instant) -> Result<Option<String>, String> {
        let falhou = |e: std::io::Error| format!("o modelo de leitura não abriu: {e}");
        // A cópia da página some do disco ao sair daqui.
        let pasta = tempfile::tempdir().map_err(falhou)?;
        let imagem = pasta.path().join("pagina.png");
        let (l, a) = pagina.dimensions();
        let menor = (l > LARGURA).then(|| {
            let altura = (u64::from(a) * u64::from(LARGURA) / u64::from(l)).max(1) as u32;
            imageops::resize(pagina, LARGURA, altura, imageops::FilterType::CatmullRom)
        });
        menor
            .as_ref()
            .unwrap_or(pagina)
            .save(&imagem)
            .map_err(|e| format!("a página não foi entregue ao modelo: {e}"))?;
        let mut comando = Command::new(&self.programa);
        comando
            .arg("-m")
            .arg(&self.pesos)
            .arg("--mmproj")
            .arg(&self.olhos)
            .arg("--image")
            .arg(&imagem)
            .args(["-p", "OCR:", "--temp", "0", "-c", "8192", "-n", "4096"])
            // Fora da placa de vídeo, e cedendo a vez aos outros programas.
            .args(["-ngl", "0", "--no-mmproj-offload", "--prio", "-1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut aberto = Aberto(comando.spawn().map_err(falhou)?);
        let saida = aberto.0.stdout.take();
        let leitura = std::thread::spawn(move || {
            let mut texto = Vec::new();
            saida.map(|mut s| s.read_to_end(&mut texto));
            String::from_utf8_lossy(&texto).trim().to_string()
        });
        let situacao = loop {
            match aberto.0.try_wait().map_err(falhou)? {
                Some(s) => break s,
                None if Instant::now() >= fim => return Ok(None),
                None => std::thread::sleep(Duration::from_millis(50)),
            }
        };
        if !situacao.success() {
            return Err(format!("o modelo de leitura parou com erro ({situacao})"));
        }
        let texto = leitura.join();
        texto
            .map(Some)
            .map_err(|_| "a resposta do modelo se perdeu".into())
    }
}

/// O programa aberto, que é encerrado quando ninguém mais espera por ele.
struct Aberto(Child);

impl Drop for Aberto {
    fn drop(&mut self) {
        // Erro aqui é o programa já ter terminado.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn memoria_livre() -> u64 {
    let mut sistema = sysinfo::System::new();
    sistema.refresh_memory();
    sistema.available_memory()
}

/// Modelo que se perde repete o mesmo trecho até o limite, ou pula parte da página.
fn conferir(texto: &str, firmes: usize) -> Result<(), &'static str> {
    const FIM: usize = 40;
    let letras = texto.chars().filter(|c| c.is_alphanumeric()).count();
    if letras == 0 || letras * 10 < firmes * 7 {
        return Err("o modelo pulou parte da página");
    }
    let inicio = texto.char_indices().rev().nth(FIM).map_or(0, |(i, _)| i);
    if inicio > 0 && texto.matches(&texto[inicio..]).count() >= 4 {
        return Err("o modelo se perdeu e repetiu o mesmo trecho");
    }
    Ok(())
}

#[cfg(all(test, unix, not(miri)))]
mod testes {
    use super::*;

    /// Um `llama-mtmd-cli` de mentira, que roda `corpo`.
    fn modelo(pasta: &Path, corpo: &str) -> Modelo {
        for nome in ["leitor.gguf", "mmproj-leitor.gguf"] {
            std::fs::write(pasta.join(nome), "").unwrap();
        }
        // Aberto para escrita por este processo, rodá-lo poderia dar "Text file busy".
        let gravou = Command::new("sh")
            .args([
                "-c",
                "printf '#!/bin/sh\n%s' \"$2\" > \"$1\" && chmod 755 \"$1\"",
                "sh",
            ])
            .arg(pasta.join("llama-mtmd-cli"))
            .arg(corpo)
            .status();
        assert!(gravou.unwrap().success());
        let mut m = Modelo::da_pasta(pasta).unwrap();
        assert!(m.memoria >= FOLGA_DE_MEMORIA);
        m.memoria = 0;
        m
    }

    fn ler(corpo: &str, firmes: usize, segundos: u64) -> Releitura {
        let pasta = tempfile::tempdir().unwrap();
        let prazo = Instant::now() + Duration::from_secs(segundos);
        modelo(pasta.path(), corpo).ler(&GrayImage::new(2000, 10), firmes, prazo)
    }

    #[test]
    fn a_pagina_vai_ao_modelo_e_o_texto_volta() {
        // O programa de mentira só responde se recebeu um PNG e ficou fora da placa de vídeo.
        let corpo = r#"case "$*" in *"-ngl 0 --no-mmproj-offload"*) ;; *) exit 1;; esac
            while [ "$1" != --image ]; do shift; done
            head -c 4 "$2" | grep -q PNG && echo " Total 1.483,54 ""#;
        assert_eq!(ler(corpo, 9, 900), Releitura::Lida("Total 1.483,54".into()));
    }

    #[test]
    fn o_que_o_modelo_errou_nao_entra() {
        let fica = |corpo: &str, firmes| match ler(corpo, firmes, 900) {
            Releitura::Fica(motivo) => motivo,
            outra => panic!("{outra:?}"),
        };
        assert!(fica("echo Total", 100).contains("pulou"));
        assert!(fica("exit 3", 0).contains("erro"));
        let repetido = "for i in 1 2 3 4 5 6 7 8 9; do echo 'o mesmo trecho, de novo e de novo, sem fim'; done";
        assert!(fica(repetido, 0).contains("repetiu"));
    }

    #[test]
    fn sem_tempo_ou_memoria_fica_para_depois() {
        assert!(matches!(ler("echo Total", 0, 0), Releitura::Depois(_)));
        let pasta = tempfile::tempdir().unwrap();
        let mut m = modelo(pasta.path(), "echo Total");
        m.memoria = u64::MAX;
        let prazo = Instant::now() + Duration::from_secs(900);
        let lida = m.ler(&GrayImage::new(9, 9), 0, prazo);
        assert!(matches!(lida, Releitura::Depois(e) if e.contains("memória")));
    }

    #[test]
    fn o_programa_lento_e_encerrado() {
        let pasta = tempfile::tempdir().unwrap();
        let m = modelo(pasta.path(), "exec sleep 60");
        let inicio = Instant::now();
        let fim = inicio + Duration::from_millis(300);
        assert_eq!(m.rodar(&GrayImage::new(9, 9), fim), Ok(None));
        assert!(inicio.elapsed() < Duration::from_secs(20));
    }

    #[test]
    fn pasta_incompleta_diz_o_que_falta() {
        let pasta = tempfile::tempdir().unwrap();
        let erro = Modelo::da_pasta(pasta.path()).unwrap_err();
        assert!(erro.contains("mmproj"), "{erro}");
    }
}
