//! F103.8: mede se o modelo separa pedido simples de trabalho complexo, com a mesma pergunta que
//! o agente faz.
//!
//! `preparo_medida pedidos DIR` grava um `NN.md` por linha de `evals/preparo/pedidos.jsonl`, para
//! mandar a um modelo; `preparo_medida notas DIR` lê as respostas `NN.*` e mostra o placar.

use std::path::{Path, PathBuf};

use zylos_agente::preparo::{guia, ler_escolhas, pedido_ao_modelo, triar, Triagem};

/// O `assunto` é `nao` no pedido simples, que não pode render pergunta.
#[derive(serde::Deserialize)]
struct Caso {
    pedido: String,
    assunto: String,
}

fn casos() -> Result<Vec<Caso>, String> {
    let arquivo =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../evals/preparo/pedidos.jsonl");
    let texto = std::fs::read_to_string(&arquivo).map_err(|e| e.to_string())?;
    texto
        .lines()
        .map(|l| serde_json::from_str(l).map_err(|e| e.to_string()))
        .collect()
}

fn resposta(dir: &Path, n: &str) -> Option<String> {
    let achado = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|x| Some(x.ok()?.path()))
        .find(|p| {
            p.file_name()
                .is_some_and(|f| f.to_string_lossy().starts_with(&format!("{n}.")))
        })?;
    std::fs::read_to_string(achado).ok()
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [modo, dir] = args.as_slice() else {
        return Err("uso: preparo_medida pedidos|notas DIR".into());
    };
    let dir = Path::new(dir);
    let (mut certos, mut a_toa, mut perdidos, mut guias, mut lidos) = (0, 0, 0, 0, 0);
    for (i, c) in casos()?.iter().enumerate() {
        let n = format!("{:02}", i + 1);
        if modo == "pedidos" {
            std::fs::write(dir.join(format!("{n}.md")), pedido_ao_modelo(&c.pedido, ""))
                .map_err(|e| e.to_string())?;
            continue;
        }
        // O que a triagem resolve sozinha nem chega ao modelo.
        let r = match triar(&c.pedido) {
            Triagem::Simples | Triagem::Direto => "nenhuma".to_string(),
            _ => match resposta(dir, &n) {
                Some(r) => r,
                None => {
                    println!("{n} sem resposta: {}", c.pedido);
                    continue;
                }
            },
        };
        lidos += 1;
        let complexo = ler_escolhas(&r).is_ok_and(|l| !l.is_empty());
        let esperado = c.assunto != "nao";
        match (complexo, esperado) {
            (true, false) => a_toa += 1,
            (false, true) => perdidos += 1,
            _ => certos += 1,
        }
        if complexo != esperado {
            println!("{n} errou: {} -> {}", c.pedido, r.replace('\n', " | "));
        }
        let com_guia = !matches!(c.assunto.as_str(), "nao" | "jogo" | "outro");
        if guia(&r).is_some() == com_guia {
            guias += 1;
        } else {
            println!("{n} guia errado: {}", c.pedido);
        }
    }
    if modo != "pedidos" {
        println!("{lidos} lidos: {certos} certos, {a_toa} perguntas à toa, {perdidos} complexos que passaram, {guias} com o guia certo");
    }
    Ok(())
}
