//! `zylos resumo --meses N` (F47.7, "Meu mês"): o resumo do período vindo de
//! `GET /api/v1/resumo`, em texto ou JSON.

use anyhow::{bail, Context, Result};
use serde_json::Value;

pub async fn rodar(base: &str, json: bool, meses: u32) -> Result<()> {
    let url = format!("{}/api/v1/resumo?meses={meses}", base.trim_end_matches('/'));
    let r = crate::http::cliente(std::time::Duration::from_secs(60))?
        .get(url)
        .send()
        .await
        .context("não deu para falar com o gateway")?;
    let ok = r.status().is_success();
    let t = r.text().await.context("resposta do gateway ilegível")?;
    let v: Value = serde_json::from_str(&t).unwrap_or(Value::Null);
    if !ok {
        bail!("{}", v["detail"].as_str().unwrap_or(&t).trim());
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&v)?);
    } else {
        print!("{}", texto(&v));
    }
    Ok(())
}

/// Aceita só 1, 3, 6 ou 12.
pub fn meses(s: &str) -> Result<u32, String> {
    match s.parse::<u32>() {
        Ok(n @ (1 | 3 | 6 | 12)) => Ok(n),
        _ => Err("use 1, 3, 6 ou 12".into()),
    }
}

/// O resumo em palavras.
pub fn texto(v: &Value) -> String {
    let n = |k: &str| v[k].as_u64().unwrap_or(0);
    let meses = n("meses");
    let mut s = format!(
        "Seus últimos {meses} {}: {} execuções em {} conversas.\n",
        if meses == 1 { "mês" } else { "meses" },
        n("execucoes"),
        n("conversas"),
    );
    if let (Some(d), Some(h)) = (v["dia_de_pico"].as_str(), v["hora_de_pico"].as_u64()) {
        s.push_str(&format!("Mais movimento: {d}, por volta das {h}h.\n"));
    }
    let pares = |k: &str| -> Vec<(String, f64)> {
        v[k].as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|p| Some((p[0].as_str()?.to_string(), p[1].as_f64()?)))
                    .collect()
            })
            .unwrap_or_default()
    };
    let temas = pares("temas");
    if !temas.is_empty() {
        s.push_str("Temas:\n");
        for (t, p) in temas {
            s.push_str(&format!("  {t}: {p:.1}%\n"));
        }
    }
    s.push_str(&format!(
        "Custo: US$ {:.2}\n",
        v["custo_total_usd"].as_f64().unwrap_or(0.0)
    ));
    for (b, c) in pares("custo_por_bot") {
        s.push_str(&format!("  {b}: US$ {c:.2}\n"));
    }
    if let Some(a) = v["sugestoes"].as_array() {
        for x in a.iter().filter_map(Value::as_str) {
            s.push_str(&format!("Sugestão: {x}\n"));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_periodos_validos() {
        assert_eq!(meses("6"), Ok(6));
        assert!(meses("2").is_err());
        assert!(meses("x").is_err());
    }

    #[test]
    fn texto_do_resumo() {
        let v = serde_json::json!({
            "meses": 1, "execucoes": 4, "conversas": 2,
            "dia_de_pico": "terça", "hora_de_pico": 9,
            "temas": [["código", 75.0], ["outros", 25.0]],
            "custo_total_usd": 1.5, "custo_por_bot": [["dev", 1.5]],
            "sugestoes": ["Faça X."]
        });
        let t = texto(&v);
        assert!(t.starts_with("Seus últimos 1 mês: 4 execuções em 2 conversas."));
        assert!(t.contains("terça, por volta das 9h"));
        assert!(t.contains("  código: 75.0%"));
        assert!(t.contains("  dev: US$ 1.50"));
        assert!(t.contains("Sugestão: Faça X."));
    }
}
