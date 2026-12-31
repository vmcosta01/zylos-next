//! A banca da F83.4 e da F83.7: `pedidos <pasta>` grava as instruções dos 12 contratos e das 5
//! propostas; `conferir <pasta> [acervo]` lê as respostas `<id>*.resposta.md` e grava os
//! relatórios que o juiz compara com o gabarito.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use zylos_juridico::verificar::Acervo;
use zylos_minutas::{conferencia, linhas_de_texto, mecanica, montar, proposta, revisao};

type Resultado<T> = Result<T, Box<dyn Error>>;

fn main() -> Resultado<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["pedidos", pasta] => pedidos(Path::new(pasta)),
        ["conferir", pasta] => conferir(Path::new(pasta), None),
        ["conferir", pasta, acervo] => conferir(
            Path::new(pasta),
            Some(&Acervo::carregar(Path::new(acervo))?),
        ),
        _ => Err("uso: banca_contratos pedidos <pasta> | conferir <pasta> [acervo]".into()),
    }
}

fn dados() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/dados")
}

fn textos(pasta: &Path, fim: &str) -> Resultado<Vec<(String, String)>> {
    let mut saida = Vec::new();
    for entrada in fs::read_dir(pasta)? {
        let caminho = entrada?.path();
        let nome = caminho.file_name().unwrap_or_default().to_string_lossy();
        if let Some(id) = nome.strip_suffix(fim) {
            saida.push((id.to_string(), fs::read_to_string(&caminho)?));
        }
    }
    saida.sort();
    Ok(saida)
}

fn gabarito() -> Resultado<Vec<serde_json::Value>> {
    Ok(serde_json::from_str(&fs::read_to_string(
        dados().join("gabarito.json"),
    )?)?)
}

fn pedidos(pasta: &Path) -> Resultado<()> {
    let gabarito = gabarito()?;
    for (id, contrato) in textos(&dados().join("contratos"), ".txt")? {
        let caso = gabarito.iter().find(|c| c["id"] == id.as_str());
        let lado = caso.and_then(|c| c["lado"].as_str());
        let achados = mecanica::conferir(&linhas_de_texto(&contrato));
        fs::write(
            pasta.join(format!("{id}.md")),
            revisao::pedido(&contrato, lado, &achados),
        )?;
    }
    for (id, texto) in textos(&dados().join("propostas"), ".txt")? {
        fs::write(pasta.join(format!("p{id}.md")), proposta::pedido(&texto))?;
    }
    Ok(())
}

fn conferir(pasta: &Path, acervo: Option<&Acervo>) -> Resultado<()> {
    let contratos = textos(&dados().join("contratos"), ".txt")?;
    let propostas = textos(&dados().join("propostas"), ".txt")?;
    for (nome, resposta) in textos(pasta, ".resposta.md")? {
        let de = |lista: &[(String, String)], nome: &str| {
            let achado = lista.iter().find(|(id, _)| nome.starts_with(id.as_str()));
            achado.map(|(_, texto)| texto.clone())
        };
        let saida = if let Some(texto) = nome.strip_prefix('p').and_then(|n| de(&propostas, n)) {
            proposta::ler(&resposta).map(|campos| {
                let c = proposta::conferir(&texto, &campos);
                format!("{}\n\n{}", montar::minuta(&c), montar::relatorio(&c))
            })
        } else if let Some(texto) = de(&contratos, &nome) {
            revisao::ler(&resposta).map(|r| {
                let mut c = conferencia::conferir(r, &texto, acervo);
                conferencia::conferir_cobertura(&mut c, &linhas_de_texto(&texto));
                conferencia::relatorio(&c)
            })
        } else {
            continue;
        };
        match saida {
            Ok(texto) => fs::write(pasta.join(format!("{nome}.relatorio.md")), texto)?,
            Err(motivo) => println!("{nome}: {motivo}"),
        }
    }
    Ok(())
}
