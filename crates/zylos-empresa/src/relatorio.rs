//! Relatório semanal da empresa (F25.1h): o que foi feito, o que espera aprovação, o que
//! falhou, o gasto da semana contra o orçamento e o avanço de cada meta.
//!
//! [`relatorio`] monta o relatório dos 7 dias que terminam em `fim`; o gateway grava um por
//! semana (`relatorios/AAAA-Wss.md`) e serve qualquer período pela API.

use std::collections::BTreeMap;

use chrono::{DateTime, Datelike, Duration, Utc};
use serde_json::{json, Value};

use crate::{mes_de, Empresa, Gastos, Quadro, Situacao};

/// Rótulo ISO da semana de `t` (`2026-W49`).
pub fn semana_de(t: DateTime<Utc>) -> String {
    let s = t.iso_week();
    format!("{}-W{:02}", s.year(), s.week())
}

fn data(s: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

fn titulo_cargo(e: &Empresa, id: &str) -> String {
    e.cargo(id)
        .map(|c| c.titulo.clone())
        .unwrap_or_else(|| id.to_string())
}

/// O relatório dos 7 dias até `fim` (JSON com `markdown` pronto para mostrar).
pub fn relatorio(e: &Empresa, q: &Quadro, g: &Gastos, fim: DateTime<Utc>) -> Value {
    let inicio = fim - Duration::days(7);
    let na_semana = |s: &str| data(s).is_some_and(|d| d > inicio && d <= fim);
    let item = |t: &crate::Tarefa| {
        json!({
            "id": t.id, "titulo": t.titulo, "cargo": t.cargo,
            "custo_usd": t.custo_usd, "meta": t.meta,
        })
    };
    let com = |s: Situacao| -> Vec<Value> {
        q.tarefas
            .iter()
            .filter(|t| t.situacao == s && na_semana(&t.atualizada_em))
            .map(item)
            .collect()
    };
    let feitas = com(Situacao::Feita);
    let falharam: Vec<Value> = q
        .tarefas
        .iter()
        .filter(|t| {
            matches!(t.situacao, Situacao::Falhou | Situacao::Recusada)
                && na_semana(&t.atualizada_em)
        })
        .map(|t| {
            let mut v = item(t);
            v["erro"] = json!(t.erro);
            v["situacao"] = serde_json::to_value(t.situacao).unwrap_or(Value::Null);
            v
        })
        .collect();
    // O que espera alguém não depende de quando mudou.
    let aguardando: Vec<Value> = q
        .tarefas
        .iter()
        .filter(|t| t.situacao == Situacao::Aguardando)
        .map(item)
        .collect();
    let abertas = q
        .tarefas
        .iter()
        .filter(|t| matches!(t.situacao, Situacao::Aberta | Situacao::Fazendo))
        .count();
    let criadas = q.tarefas.iter().filter(|t| na_semana(&t.criada_em)).count();

    let mut por_cargo: BTreeMap<String, f64> = BTreeMap::new();
    for l in g.lancamentos.iter().filter(|l| na_semana(&l.em)) {
        *por_cargo.entry(l.cargo.clone()).or_default() += l.usd;
    }
    let gasto_semana: f64 = por_cargo.values().sum();
    let mes = mes_de(fim);
    let gasto_mes = g.total(&mes, None);

    let metas: Vec<Value> = q
        .metas
        .iter()
        .map(|m| {
            let dela: Vec<_> = q.tarefas.iter().filter(|t| t.meta == Some(m.id)).collect();
            let feitas = dela
                .iter()
                .filter(|t| t.situacao == Situacao::Feita)
                .count();
            json!({
                "id": m.id, "texto": m.texto, "tarefas": dela.len(), "feitas": feitas,
                "cumprida": !dela.is_empty() && feitas == dela.len(),
            })
        })
        .collect();

    let mut md = format!(
        "# Relatório semanal: {}\n\n{} a {}\n\n",
        e.nome,
        inicio.format("%d/%m/%Y"),
        fim.format("%d/%m/%Y")
    );
    if !e.missao.is_empty() {
        md.push_str(&format!("Missão: {}\n\n", e.missao));
    }
    md.push_str(&format!(
        "## Resumo\n\n- {} tarefa(s) feita(s), {} criada(s), {} em andamento.\n- {} esperando aprovação, {} falharam ou foram recusadas.\n- Gasto da semana: US$ {:.4}. No mês: US$ {:.4}{}.\n\n",
        feitas.len(),
        criadas,
        abertas,
        aguardando.len(),
        falharam.len(),
        gasto_semana,
        gasto_mes,
        e.orcamento_mensal_usd
            .map(|o| format!(" de US$ {o:.2}"))
            .unwrap_or_default()
    ));
    if !metas.is_empty() {
        md.push_str("## Metas\n\n");
        for m in &metas {
            md.push_str(&format!(
                "- {} {}: {} de {} tarefa(s)\n",
                if m["cumprida"] == true { "✅" } else { "⏳" },
                m["texto"].as_str().unwrap_or_default(),
                m["feitas"],
                m["tarefas"]
            ));
        }
        md.push('\n');
    }
    let secao = |md: &mut String, titulo: &str, l: &[Value]| {
        if l.is_empty() {
            return;
        }
        md.push_str(&format!("## {titulo}\n\n"));
        for t in l {
            md.push_str(&format!(
                "- #{} {} ({})\n",
                t["id"],
                t["titulo"].as_str().unwrap_or_default(),
                titulo_cargo(e, t["cargo"].as_str().unwrap_or_default())
            ));
        }
        md.push('\n');
    };
    secao(&mut md, "Feitas", &feitas);
    secao(&mut md, "Esperando aprovação", &aguardando);
    secao(&mut md, "Falharam ou recusadas", &falharam);
    if !por_cargo.is_empty() {
        md.push_str("## Gasto por cargo\n\n");
        for (c, v) in &por_cargo {
            md.push_str(&format!("- {}: US$ {v:.4}\n", titulo_cargo(e, c)));
        }
    }
    json!({
        "empresa": e.nome,
        "semana": semana_de(fim),
        "inicio": inicio.to_rfc3339(),
        "fim": fim.to_rfc3339(),
        "feitas": feitas,
        "aguardando": aguardando,
        "falharam": falharam,
        "criadas": criadas,
        "abertas": abertas,
        "gasto_semana_usd": gasto_semana,
        "gasto_por_cargo": por_cargo,
        "gasto_mes_usd": gasto_mes,
        "orcamento_mensal_usd": e.orcamento_mensal_usd,
        "metas": metas,
        "markdown": md,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Gastos, TarefaNova};

    #[test]
    fn relatorio_da_semana() {
        let e = crate::tests::redacao();
        let mut q = Quadro::default();
        let m = q.nova_meta("Publicar 2 posts");
        let cargo = e.cargos[1].id.clone();
        let nova = |t: &str| TarefaNova {
            titulo: t.into(),
            descricao: String::new(),
            cargo: cargo.clone(),
            precisa_aprovacao: false,
            depende_de: vec![],
        };
        let a = q.adicionar(&e, nova("Post 1"), Some(m)).unwrap();
        let b = q.adicionar(&e, nova("Post 2"), Some(m)).unwrap();
        q.mudar(a, Situacao::Feita);
        q.mudar(b, Situacao::Aguardando);
        let mut g = Gastos::default();
        g.lancar(&mes_de(Utc::now()), &cargo, 0.25, Some(a));
        let r = relatorio(&e, &q, &g, Utc::now() + Duration::seconds(5));
        assert_eq!(r["feitas"].as_array().unwrap().len(), 1);
        assert_eq!(r["aguardando"].as_array().unwrap().len(), 1);
        assert_eq!(r["metas"][0]["feitas"], 1);
        assert_eq!(r["metas"][0]["cumprida"], false);
        assert!((r["gasto_semana_usd"].as_f64().unwrap() - 0.25).abs() < 1e-9);
        let md = r["markdown"].as_str().unwrap();
        assert!(
            md.contains("1 tarefa(s) feita(s)") && md.contains("Post 2"),
            "{md}"
        );
        // Uma semana depois, nada foi feito nela.
        let r = relatorio(&e, &q, &g, Utc::now() + Duration::days(8));
        assert!(r["feitas"].as_array().unwrap().is_empty());
        assert_eq!(r["gasto_semana_usd"], 0.0);
        assert_eq!(
            semana_de("2026-12-02T10:00:00Z".parse().unwrap()),
            "2026-W49"
        );
    }
}
