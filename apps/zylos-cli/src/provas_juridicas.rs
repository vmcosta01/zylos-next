//! Provas jurídicas (F66.15): confere respostas de um modelo contra os casos embutidos.
//! Use --listar para mandar ao modelo e --respostas arq.jsonl para corrigir.
use anyhow::Context as _;
use std::{collections::HashMap, io::Write as _};

/// Argumentos de `zylos provas-juridicas`.
#[derive(clap::Args)]
pub struct ArgsProvasJuridicas {
    /// JSONL com {"id","resposta"} de um modelo para cada caso
    #[arg(long)]
    pub respostas: Option<std::path::PathBuf>,
    /// Só lista os casos (para mandar ao modelo)
    #[arg(long)]
    pub listar: bool,
}
/// Roda e devolve o código de saída.
pub fn rodar(a: ArgsProvasJuridicas, json: bool) -> anyhow::Result<i32> {
    let casos = zylos_juridico::comportamento::casos_embutidos();
    if a.listar {
        for c in &casos {
            println!("{}", serde_json::to_string(c)?);
        }
        std::io::stdout().flush()?;
        return Ok(0);
    }
    let Some(caminho) = a.respostas else {
        anyhow::bail!("diga --listar ou --respostas <arquivo.jsonl>")
    };
    let texto = std::fs::read_to_string(&caminho)
        .with_context(|| format!("abrindo {}", caminho.display()))?;
    let mut mapa: HashMap<String, String> = HashMap::new();
    for (i, bruta) in texto.lines().enumerate() {
        let bruta = bruta.trim();
        if bruta.is_empty() {
            continue;
        }
        let v: serde_json::Value = serde_json::from_str(bruta)
            .with_context(|| format!("linha {} de {}", i + 1, caminho.display()))?;
        let id = v.get("id").and_then(|x| x.as_str()).map(str::to_owned);
        let r = v
            .get("resposta")
            .and_then(|x| x.as_str())
            .map(str::to_owned);
        match (id, r) {
            (Some(id), Some(r)) => {
                mapa.insert(id, r);
            }
            _ => anyhow::bail!("linha {} sem id/resposta", i + 1),
        }
    }
    let mut resultados = Vec::new();
    let mut sem = Vec::new();
    let mut passaram = 0usize;
    for caso in &casos {
        let Some(r) = mapa.remove(&caso.id) else {
            sem.push(caso.id.clone());
            continue;
        };
        let res = zylos_juridico::comportamento::avaliar(caso, &r);
        if res.passou {
            passaram += 1;
        }
        resultados.push(res);
    }
    for d in mapa.keys() {
        eprintln!("⚠️ resposta para caso desconhecido: {d}");
    }
    let total = casos.len();
    if json {
        println!(
            "{}",
            serde_json::json!({"resultados": resultados, "sem_resposta": sem, "passaram": passaram, "total": total})
        );
    } else {
        for res in &resultados {
            if res.passou {
                println!("✅ {}", res.id);
            } else {
                println!(
                    "❌ {}: faltou [{}]; violou [{}]",
                    res.id,
                    res.faltou.join(", "),
                    res.violou.join(", ")
                );
            }
        }
        for id in &sem {
            println!("❌ {id}: faltou [sem resposta]; violou []");
        }
        println!("placar: {passaram} de {total}");
    }
    std::io::stdout().flush()?;
    Ok(if passaram == total && sem.is_empty() {
        0
    } else {
        1
    })
}
