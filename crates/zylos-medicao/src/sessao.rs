use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

use crate::recall;

#[derive(Error, Debug)]
pub enum ErroSessao {
    #[error("linha {numero} invalida: {motivo}")]
    LinhaInvalida { numero: usize, motivo: String },
    #[error("json invalido: {0}")]
    Json(String),
}

// Cada linha JSONL e um unico objeto plano com campos opcionais.
// O tipo da linha e decidido pelos campos presentes: se tokens_entrada esta presente e uma linha de uso,
// caso contrario e uma linha de resposta.
#[derive(Debug, Deserialize)]
struct LinhaRaw {
    braco: String,
    tarefa: String,
    #[serde(default)]
    modelo: Option<String>,
    #[serde(default)]
    tokens_entrada: Option<u64>,
    #[serde(default)]
    tokens_saida: Option<u64>,
    #[serde(default)]
    tokens_cache_lidos: Option<u64>,
    #[serde(default)]
    custo_usd: Option<f64>,
    #[serde(default)]
    resposta_final: Option<String>,
    #[serde(default)]
    esperados: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrecoModelo {
    pub entrada_por_milhao: f64,
    pub saida_por_milhao: f64,
    pub cache_lido_por_milhao: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TabelaPrecos(pub HashMap<String, PrecoModelo>);

impl TabelaPrecos {
    pub fn de_json(json: &str) -> Result<Self, ErroSessao> {
        serde_json::from_str(json).map_err(|e| ErroSessao::Json(e.to_string()))
    }
}

#[derive(Debug, Default)]
struct Acumulado {
    tokens_entrada: u64,
    tokens_saida: u64,
    tokens_cache: u64,
    custo: Option<f64>,
    resposta: Option<String>,
    esperados: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct LadoTarefa {
    pub tokens_entrada: u64,
    pub tokens_saida: u64,
    pub tokens_total: u64,
    pub custo: Option<f64>,
    pub recall: f64,
}

#[derive(Debug, Serialize)]
pub struct ResumoTarefa {
    pub tarefa: String,
    pub vanilla: LadoTarefa,
    pub zylos: LadoTarefa,
    pub reducao_tokens_pct: f64,
}

#[derive(Debug, Serialize)]
pub struct Relatorio {
    pub tarefas: Vec<ResumoTarefa>,
    pub incompletas: Vec<String>,
    /// Tarefas em que algum braço ficou abaixo do limiar de acerto: aparecem na tabela, mas não
    /// entram nos totais (errar gastando pouco não é economia).
    pub falharam: Vec<String>,
    pub total_vanilla_tokens: u64,
    pub total_zylos_tokens: u64,
    pub total_reducao_pct: f64,
    pub total_vanilla_custo: Option<f64>,
    pub total_zylos_custo: Option<f64>,
    pub aprovado: bool,
}

impl Relatorio {
    pub fn markdown(&self) -> String {
        let mut s = String::new();
        s.push_str("# Relatorio de Medicao\n\n");
        // Os totais cobrem apenas as tarefas que os dois bracos acertaram.
        s.push_str("| Tarefa | Vanilla Tokens | Zylos Tokens | Reducao % | Vanilla Custo | Zylos Custo | Vanilla Recall | Zylos Recall |\n");
        s.push_str("|---|---|---|---|---|---|---|---|\n");
        for r in &self.tarefas {
            let cv = formatar_custo(r.vanilla.custo);
            let cz = formatar_custo(r.zylos.custo);
            s.push_str(&format!(
                "| {} | {} | {} | {:.2} | {} | {} | {:.4} | {:.4} |\n",
                r.tarefa,
                r.vanilla.tokens_total,
                r.zylos.tokens_total,
                r.reducao_tokens_pct,
                cv,
                cz,
                r.vanilla.recall,
                r.zylos.recall
            ));
        }
        s.push_str(&format!(
            "\n**Totais (somente tarefas que os dois lados acertaram):** Vanilla {} tokens, Zylos {} tokens, Reducao {:.2}%\n\n",
            self.total_vanilla_tokens, self.total_zylos_tokens, self.total_reducao_pct
        ));
        if !self.falharam.is_empty() {
            s.push_str(&format!(
                "**Fora dos totais, por erro em algum lado:** {}\n\n",
                self.falharam.join(", ")
            ));
        }
        s.push_str("Medido em sessao completa a partir do usage devolvido pelo provedor; tarefas incompletas ficam de fora.\n");
        s
    }
}

fn formatar_custo(c: Option<f64>) -> String {
    match c {
        Some(v) => format!("{v:.6}"),
        None => "sem preco".to_string(),
    }
}

fn somar_custo(acum: &mut Option<f64>, novo: Option<f64>) {
    match (*acum, novo) {
        (Some(a), Some(b)) => *acum = Some(a + b),
        (None, Some(b)) => *acum = Some(b),
        (Some(_), None) | (None, None) => {}
    }
}

fn construir_lado(acc: &Acumulado, precos: &TabelaPrecos, modelo: &Option<String>) -> LadoTarefa {
    let total = acc.tokens_entrada + acc.tokens_saida;
    let custo = acc.custo.or_else(|| {
        modelo.as_ref().and_then(|m| precos.0.get(m)).map(|p| {
            (acc.tokens_entrada as f64 * p.entrada_por_milhao
                + acc.tokens_saida as f64 * p.saida_por_milhao
                + acc.tokens_cache as f64 * p.cache_lido_por_milhao)
                / 1_000_000.0
        })
    });
    let (ach, tot) = recall::recall(acc.resposta.as_deref().unwrap_or(""), &acc.esperados);
    LadoTarefa {
        tokens_entrada: acc.tokens_entrada,
        tokens_saida: acc.tokens_saida,
        tokens_total: total,
        custo,
        recall: recall::taxa(ach, tot),
    }
}

pub fn relatorio(
    linhas: &str,
    precos: &TabelaPrecos,
    limiar_recall: f64,
) -> Result<Relatorio, ErroSessao> {
    let mut tarefas: HashMap<String, HashMap<String, Acumulado>> = HashMap::new();
    let mut modelos: HashMap<String, Option<String>> = HashMap::new();

    for (idx, linha) in linhas.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        let num = idx + 1;
        let raw: LinhaRaw = serde_json::from_str(linha).map_err(|e| ErroSessao::LinhaInvalida {
            numero: num,
            motivo: e.to_string(),
        })?;

        let braco = raw.braco;
        let tarefa = raw.tarefa;
        let chave = format!("{tarefa}|{braco}");
        let acc = tarefas.entry(tarefa).or_default().entry(braco).or_default();

        if let Some(m) = raw.modelo {
            modelos.insert(chave, Some(m));
        }
        if let Some(v) = raw.tokens_entrada {
            acc.tokens_entrada += v;
        }
        if let Some(v) = raw.tokens_saida {
            acc.tokens_saida += v;
        }
        if let Some(v) = raw.tokens_cache_lidos {
            acc.tokens_cache += v;
        }
        somar_custo(&mut acc.custo, raw.custo_usd);
        if let Some(r) = raw.resposta_final {
            acc.resposta = Some(r);
        }
        if let Some(e) = raw.esperados {
            acc.esperados.extend(e);
        }
    }

    let mut resumos = Vec::new();
    let mut incompletas = Vec::new();
    let mut falharam = Vec::new();
    let mut tv_tokens = 0u64;
    let mut tz_tokens = 0u64;
    let mut tv_custo = None;
    let mut tz_custo = None;
    let mut aprovado = true;

    let mut chaves: Vec<_> = tarefas.keys().cloned().collect();
    chaves.sort();

    for t in chaves {
        let lados = &tarefas[&t];
        if !lados.contains_key("vanilla") || !lados.contains_key("zylos") {
            incompletas.push(t);
            continue;
        }
        let av = lados.get("vanilla").unwrap();
        let az = lados.get("zylos").unwrap();
        let mv = modelos
            .get(&format!("{t}|vanilla"))
            .and_then(|o| o.as_ref())
            .cloned();
        let mz = modelos
            .get(&format!("{t}|zylos"))
            .and_then(|o| o.as_ref())
            .cloned();

        let lv = construir_lado(av, precos, &mv);
        let lz = construir_lado(az, precos, &mz);

        if lz.recall < limiar_recall {
            aprovado = false;
        }

        let red = if lv.tokens_total > 0 {
            (lv.tokens_total as f64 - lz.tokens_total as f64) / lv.tokens_total as f64 * 100.0
        } else {
            0.0
        };

        if lv.recall < limiar_recall || lz.recall < limiar_recall {
            falharam.push(t.clone());
        } else {
            tv_tokens += lv.tokens_total;
            tz_tokens += lz.tokens_total;
            somar_custo(&mut tv_custo, lv.custo);
            somar_custo(&mut tz_custo, lz.custo);
        }

        resumos.push(ResumoTarefa {
            tarefa: t,
            vanilla: lv,
            zylos: lz,
            reducao_tokens_pct: red,
        });
    }

    let red_total = if tv_tokens > 0 {
        (tv_tokens as f64 - tz_tokens as f64) / tv_tokens as f64 * 100.0
    } else {
        0.0
    };

    Ok(Relatorio {
        tarefas: resumos,
        incompletas,
        falharam,
        total_vanilla_tokens: tv_tokens,
        total_zylos_tokens: tz_tokens,
        total_reducao_pct: red_total,
        total_vanilla_custo: tv_custo,
        total_zylos_custo: tz_custo,
        aprovado,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn precos_vazio() -> TabelaPrecos {
        TabelaPrecos::default()
    }

    #[test]
    fn duas_tarefas_sinteticas() {
        let jsonl = r#"{"braco":"vanilla","tarefa":"t1","modelo":"m1","tokens_entrada":100,"tokens_saida":50}
{"braco":"zylos","tarefa":"t1","modelo":"m1","tokens_entrada":80,"tokens_saida":40}
{"braco":"vanilla","tarefa":"t1","resposta_final":"use log aqui","esperados":["log"]}
{"braco":"zylos","tarefa":"t1","resposta_final":"use log aqui","esperados":["log"]}
{"braco":"vanilla","tarefa":"t2","modelo":"m1","tokens_entrada":200,"tokens_saida":100}
{"braco":"zylos","tarefa":"t2","modelo":"m1","tokens_entrada":150,"tokens_saida":80}
{"braco":"vanilla","tarefa":"t2","resposta_final":"ok","esperados":["log"]}
{"braco":"zylos","tarefa":"t2","resposta_final":"log ok","esperados":["log"]}"#;
        let r = relatorio(jsonl, &precos_vazio(), 0.9).unwrap();
        assert_eq!(r.tarefas.len(), 2);
        assert!(r.aprovado);

        // t1: vanilla=150, zylos=120, reducao=20%, recall ambos=1.0
        let t1 = &r.tarefas[0];
        assert_eq!(t1.tarefa, "t1");
        assert_eq!(t1.vanilla.tokens_total, 150);
        assert_eq!(t1.zylos.tokens_total, 120);
        assert!((t1.reducao_tokens_pct - 20.0).abs() < 1e-9);
        assert!((t1.vanilla.recall - 1.0).abs() < 1e-9);
        assert!((t1.zylos.recall - 1.0).abs() < 1e-9);

        // t2: vanilla=300, zylos=230, reducao~23.33%, recall vanilla=0.0 zylos=1.0
        let t2 = &r.tarefas[1];
        assert_eq!(t2.tarefa, "t2");
        assert_eq!(t2.vanilla.tokens_total, 300);
        assert_eq!(t2.zylos.tokens_total, 230);
        assert!((t2.reducao_tokens_pct - 70.0 / 3.0).abs() < 1e-9);
        assert!((t2.vanilla.recall - 0.0).abs() < 1e-9);
        assert!((t2.zylos.recall - 1.0).abs() < 1e-9);

        // 165: o vanilla errou a t2, entao so a t1 entra nos totais
        assert_eq!(r.falharam, ["t2"]);
        assert_eq!(r.total_vanilla_tokens, 150);
        assert_eq!(r.total_zylos_tokens, 120);
        assert!((r.total_reducao_pct - 20.0).abs() < 1e-9);
        assert!(r.markdown().contains("por erro em algum lado:** t2"));
    }

    #[test]
    fn custo_none_sem_preco() {
        let jsonl = r#"{"braco":"vanilla","tarefa":"t1","modelo":"desconhecido","tokens_entrada":10,"tokens_saida":5}
{"braco":"zylos","tarefa":"t1","modelo":"desconhecido","tokens_entrada":8,"tokens_saida":4}
{"braco":"vanilla","tarefa":"t1","resposta_final":"x","esperados":[]}
{"braco":"zylos","tarefa":"t1","resposta_final":"x","esperados":[]}"#;
        let r = relatorio(jsonl, &precos_vazio(), 0.5).unwrap();
        assert!(r.tarefas[0].vanilla.custo.is_none());
    }

    #[test]
    fn erro_com_numero_da_linha() {
        let jsonl = "invalido";
        let err = relatorio(jsonl, &precos_vazio(), 0.5).unwrap_err();
        match err {
            ErroSessao::LinhaInvalida { numero, .. } => assert_eq!(numero, 1),
            _ => panic!("esperado linha invalida"),
        }
    }

    #[test]
    fn tarefa_incompleta_fica_de_fora() {
        let jsonl = r#"{"braco":"vanilla","tarefa":"t1","modelo":"m","tokens_entrada":10,"tokens_saida":5}"#;
        let r = relatorio(jsonl, &precos_vazio(), 0.5).unwrap();
        assert!(r.tarefas.is_empty());
        assert_eq!(r.incompletas, vec!["t1"]);
    }
}
