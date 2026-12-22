//! F62.11: os exemplos dos guias rodam. Cada bloco marcado num guia passa pelo mesmo
//! carregador que o zylos usa de verdade; um guia desatualizado reprova aqui.
//!
//! Marcas (na cerca do bloco; o GitHub continua colorindo como TOML):
//! - ```` ```toml bot ````: um `bot.toml` (ou um pedaço dele; sem `provedor`, entra um de mentira);
//! - ```` ```toml provedores ````: um `~/.zylos/provedores.toml`.

use std::fs;
use std::path::{Path, PathBuf};

fn docs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs")
}

/// Blocos com a cerca ```` ```<info> ```` de um markdown, com a linha da cerca.
fn blocos(texto: &str, info: &str) -> Vec<(usize, String)> {
    let mut achados = Vec::new();
    let mut atual: Option<(usize, String)> = None;
    for (i, linha) in texto.lines().enumerate() {
        let cerca = linha.trim();
        match atual.as_mut() {
            None if cerca.strip_prefix("```") == Some(info) => atual = Some((i + 1, String::new())),
            Some(_) if cerca.starts_with("```") => achados.extend(atual.take()),
            Some((_, b)) => {
                b.push_str(linha);
                b.push('\n');
            }
            None => {}
        }
    }
    achados
}

fn carregar_bot(bloco: &str) -> Result<(), String> {
    let bloco = if bloco
        .lines()
        .any(|l| l.trim_start().starts_with("provedor "))
    {
        bloco.to_string()
    } else {
        format!("provedor = \"exemplo\"\n{bloco}")
    };
    let d = tempfile::tempdir().map_err(|e| e.to_string())?;
    let pasta = d.path().join("guia");
    fs::create_dir(&pasta).map_err(|e| e.to_string())?;
    fs::write(pasta.join("bot.toml"), bloco).map_err(|e| e.to_string())?;
    fs::write(pasta.join("ALMA.md"), "Exemplo de guia.").map_err(|e| e.to_string())?;
    zylos_pensar::bots::carregar(d.path(), "guia")
        .map(|_| ())
        .map_err(|e| format!("{e:?}"))
}

fn carregar_provedores(bloco: &str) -> Result<(), String> {
    zylos_pensar::provedores::Catalogo::carregar(Some(bloco)).map(|_| ())
}

/// Roda o carregador em todo bloco marcado de `docs/*.md`; devolve (conferidos, erros).
fn conferir(info: &str, carregar: fn(&str) -> Result<(), String>) -> (usize, Vec<String>) {
    let mut conferidos = 0;
    let mut erros = Vec::new();
    let mut guias: Vec<_> = fs::read_dir(docs())
        .expect("docs/")
        .map(|e| e.expect("entrada").path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    guias.sort();
    for guia in guias {
        let texto = fs::read_to_string(&guia).expect("guia");
        for (linha, bloco) in blocos(&texto, info) {
            conferidos += 1;
            if let Err(e) = carregar(&bloco) {
                let nome = guia.file_name().unwrap_or_default().to_string_lossy();
                erros.push(format!("docs/{nome}:{linha}: {e}"));
            }
        }
    }
    (conferidos, erros)
}

#[test]
fn configuracoes_de_bot_dos_guias_carregam() {
    let (conferidos, erros) = conferir("toml bot", carregar_bot);
    assert!(erros.is_empty(), "{}", erros.join("\n"));
    // Pega a marca sumindo de todos os blocos (o teste passaria sem conferir nada).
    assert!(
        conferidos >= 15,
        "só {conferidos} blocos `toml bot` nos guias"
    );
}

#[test]
fn fichas_de_provedor_dos_guias_carregam() {
    let (conferidos, erros) = conferir("toml provedores", carregar_provedores);
    assert!(erros.is_empty(), "{}", erros.join("\n"));
    assert!(
        conferidos >= 2,
        "só {conferidos} blocos `toml provedores` nos guias"
    );
}

#[test]
fn bloco_com_campo_errado_reprova() {
    assert!(carregar_bot("[limites]\nmax_passo = 3\n").is_err());
    assert!(carregar_bot("[limites]\nmax_passos = 3\n").is_ok());
    let md = "a\n```toml bot\nx = 1\n```\n```toml\ny = 2\n```\n";
    assert_eq!(blocos(md, "toml bot"), vec![(2, "x = 1\n".to_string())]);
}
