//! F93.3 e F93.25 a 93.28: peças no Blender e no Sculta, jogos no Godot e modelo 3D menor.
//! O bot escreve a cena ou o jogo; o programa instalado roda preso pelo sandbox nativo (sem
//! rede, só a pasta da execução).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use zylos_sandbox::executor::ResultadoExecucao;
use zylos_sandbox::executor_nativo::{ExecutorNativo, PedidoPrograma};

use crate::{arquivos, Contexto, ErroFerramenta, Ferramenta, Parte, Saida};

mod blender;
mod compactar;
mod exame;
mod godot;
mod jogadas;
mod pecas;
mod personagem;
mod sculta;

const MAX_IMAGEM: usize = 5 * 1024 * 1024;

pub fn ferramentas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(blender::Blender::nova()),
        Arc::new(sculta::Sculta::nova()),
        Arc::new(personagem::Criar::nova()),
        Arc::new(compactar::Compactar::nova()),
        Arc::new(godot::Godot::nova()),
    ]
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

fn falha_de_arquivo(e: std::io::Error) -> ErroFerramenta {
    ErroFerramenta::falhou(format!("não consegui preparar os arquivos: {e}"))
}

fn raiz(ctx: &Contexto) -> Result<PathBuf, ErroFerramenta> {
    std::path::absolute(arquivos::raiz(ctx)?).map_err(falha_de_arquivo)
}

/// O arquivo novo que o programa vai criar, com a pasta dele pronta.
fn arquivo_novo(
    raiz: &Path,
    relativo: &str,
    extensoes: &[&str],
) -> Result<PathBuf, ErroFerramenta> {
    let p = arquivos::resolver(raiz, relativo)?;
    let ext = p
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    if !extensoes.contains(&ext.as_str()) {
        return Err(invalido(format!(
            "{relativo} precisa terminar em .{}",
            extensoes.join(", .")
        )));
    }
    if p.exists() {
        return Err(invalido(format!(
            "{relativo} já existe: escolha outro nome"
        )));
    }
    if let Some(pasta) = p.parent() {
        std::fs::create_dir_all(pasta).map_err(falha_de_arquivo)?;
    }
    Ok(p)
}

/// O arquivo que o programa criou, resolvido de novo: o roteiro pode ter posto no lugar um
/// atalho para fora da pasta, e quem lê daqui em diante não está no sandbox.
fn criado(raiz: &Path, relativo: &str) -> Option<PathBuf> {
    arquivos::resolver(raiz, relativo)
        .ok()
        .filter(|p| p.is_file())
}

async fn rodar(
    programa: &Path,
    argumentos: Vec<OsString>,
    raiz: &Path,
    minutos: u64,
    memoria_gb: u64,
) -> Result<ResultadoExecucao, ErroFerramenta> {
    let pedido = PedidoPrograma {
        programa: programa.into(),
        argumentos,
        pasta_trabalho: raiz.into(),
        tempo_limite: Duration::from_secs(minutos * 60),
        memoria_bytes: memoria_gb << 30,
    };
    let r = ExecutorNativo::do_ambiente(&|k| std::env::var(k).ok())
        .rodar_programa(&pedido)
        .await
        .map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
    match &r.motivo_morte {
        Some(motivo) => Err(ErroFerramenta::falhou(format!(
            "o programa foi parado: {motivo}"
        ))),
        None => Ok(r),
    }
}

/// Põe a imagem na resposta, para o bot ver o que fez.
fn mostrar(saida: &mut Saida, png: &[u8]) {
    if png.len() <= MAX_IMAGEM {
        saida.partes.push(Parte::Imagem {
            mime: "image/png".into(),
            base64: base64::engine::general_purpose::STANDARD.encode(png),
        });
    }
}

/// O fim do que o programa escreveu, para o erro que não tem formato conhecido.
fn ultimas_linhas(r: &ResultadoExecucao) -> String {
    let texto = format!("{}\n{}", r.saida.trim(), r.erros.trim());
    let linhas: Vec<&str> = texto.lines().filter(|l| !l.trim().is_empty()).collect();
    linhas[linhas.len().saturating_sub(15)..].join("\n")
}

/// O que o roteiro ou o jogo imprimiu, sem as linhas do próprio programa.
fn impresso(saida: &str, do_programa: &[&str]) -> String {
    let linhas: Vec<&str> = saida
        .lines()
        .filter(|l| !l.trim().is_empty() && !do_programa.iter().any(|p| l.starts_with(p)))
        .collect();
    let texto: String = linhas.join("\n").chars().take(2000).collect();
    match texto.is_empty() {
        true => texto,
        false => format!("\nImprimiu:\n{texto}"),
    }
}
