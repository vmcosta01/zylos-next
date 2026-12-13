//! `zylos-cli problema`: monta o relatório de problema sem dados pessoais (F57.6).
//!
//! Só mostra (ou grava num arquivo). Nada é enviado: o repositório é público e quem decide
//! colar na issue é a pessoa, depois de ler.

use std::io::Read;

use anyhow::Context;
use zylos_egress::relatorio::{Limpeza, Relatorio};

const ONDE: &str = "https://github.com/vmcosta01/zylos-next/issues/new";

/// `erro`: caminho de um arquivo com a mensagem, `-` para ler da entrada, ou o próprio texto.
pub fn rodar(
    comando: &str,
    erro: &str,
    passos: &[String],
    saida: Option<&str>,
    json: bool,
) -> anyhow::Result<()> {
    let texto_erro = ler_erro(erro)?;
    let limpeza = Limpeza::desta_maquina();
    let mut r = Relatorio::novo(
        &limpeza,
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        comando,
        &texto_erro,
    );
    for p in passos {
        r.passo(&limpeza, p);
    }
    let texto = r.texto();
    if let Some(caminho) = saida {
        std::fs::write(caminho, &texto).with_context(|| format!("gravando {caminho}"))?;
    }
    if json {
        println!(
            "{}",
            serde_json::json!({"codigo": r.codigo(), "texto": texto, "enviado": false})
        );
    } else {
        println!("{texto}");
        println!(
            "---\nNada foi enviado. Leia o texto acima e, se quiser, cole numa issue nova: {ONDE}"
        );
    }
    Ok(())
}

fn ler_erro(erro: &str) -> anyhow::Result<String> {
    if erro == "-" {
        let mut s = String::new();
        std::io::stdin()
            .read_to_string(&mut s)
            .context("lendo a entrada")?;
        return Ok(s);
    }
    let p = std::path::Path::new(erro);
    if p.is_file() {
        return std::fs::read_to_string(p).with_context(|| format!("lendo {erro}"));
    }
    Ok(erro.to_string())
}
