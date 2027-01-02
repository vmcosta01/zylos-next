//! O bot joga o próprio jogo: `jogadas` do `godot.rodar` (93.29).

use std::path::Path;

use serde::Deserialize;
use serde_json::{json, Value};

use super::{falha_de_arquivo, invalido, ultimas_linhas};
use crate::ErroFerramenta;
use zylos_sandbox::executor::{caminho_simples, ResultadoExecucao};

const ROTEIRO: &str = include_str!("jogadas.gd");
const MARCA: &str = "ZYLOS_JOGADAS ";
const MAX_JOGADAS: usize = 100;
const MAX_SEGUNDOS: f64 = 120.0;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Jogada {
    tecla: Option<String>,
    segurar: Option<String>,
    soltar: Option<String>,
    clicar: Option<[f64; 2]>,
    esperar: Option<f64>,
    conferir: Option<String>,
    #[serde(default)]
    segundos: f64,
    #[serde(default)]
    ate: f64,
}

pub(super) struct Jogadas {
    plano: Value,
    segundos: f64,
}

pub(super) fn esquema() -> Value {
    json!({
        "type": "array",
        "minItems": 1,
        "maxItems": MAX_JOGADAS,
        "description": "Joga o jogo, um passo por item: {\"tecla\":\"Right\",\"segundos\":1}, \
            {\"segurar\":\"Right\"}, {\"soltar\":\"Right\"}, {\"clicar\":[x,y]}, {\"esperar\":0.5} \
            ou {\"conferir\":\"pontos == 3\",\"ate\":5}, conta feita no nó raiz da cena, que \
            espera até 5 s para dar certo. Depois da última tecla, confira. Teste ganhar, \
            perder e recomeçar",
        "items": { "type": "object" }
    })
}

impl Jogadas {
    pub(super) fn ler(plano: &Value) -> Result<Option<Self>, ErroFerramenta> {
        if plano.is_null() {
            return Ok(None);
        }
        let lista: Vec<Jogada> = serde_json::from_value(plano.clone())
            .map_err(|e| invalido(format!("`jogadas` com erro: {e}")))?;
        if lista.is_empty() || lista.len() > MAX_JOGADAS {
            return Err(invalido(format!(
                "`jogadas` vai de 1 a {MAX_JOGADAS} itens"
            )));
        }
        let mut total = 0.0;
        let mut conferida = false;
        for (i, j) in lista.iter().enumerate() {
            let mexe = [
                j.tecla.is_some(),
                j.segurar.is_some(),
                j.soltar.is_some(),
                j.clicar.is_some(),
            ];
            let outras = [j.esperar.is_some(), j.conferir.is_some()];
            if mexe.iter().chain(&outras).filter(|t| **t).count() != 1 {
                return Err(invalido(format!(
                    "a jogada {} precisa de uma ação só: tecla, segurar, soltar, clicar, esperar \
                     ou conferir",
                    i + 1
                )));
            }
            for s in [j.segundos, j.ate, j.esperar.unwrap_or(0.0)] {
                if !(0.0..=MAX_SEGUNDOS).contains(&s) {
                    return Err(invalido(format!("tempo inválido na jogada {}", i + 1)));
                }
                total += s;
            }
            // Soltar a tecla depois de conferir não pede outra conferência.
            conferida = match (j.conferir.is_some(), mexe.contains(&true)) {
                (true, _) => true,
                (_, true) if j.soltar.is_none() => false,
                _ => conferida,
            };
        }
        if !conferida {
            return Err(invalido(
                "falta conferir o resultado depois da última tecla ou clique",
            ));
        }
        if total > MAX_SEGUNDOS {
            return Err(invalido(format!(
                "as jogadas somam {total:.0} s; o máximo é {MAX_SEGUNDOS:.0}"
            )));
        }
        Ok(Some(Self {
            plano: plano.clone(),
            segundos: total + lista.len() as f64 * 0.2,
        }))
    }

    /// Grava o roteiro e o plano em `pasta` e devolve os argumentos do Godot.
    pub(super) fn preparar(&self, pasta: &Path) -> Result<Vec<String>, ErroFerramenta> {
        let (roteiro, plano) = (pasta.join("jogadas.gd"), pasta.join("jogadas.json"));
        std::fs::write(&roteiro, ROTEIRO)
            .and_then(|()| std::fs::write(&plano, self.plano.to_string()))
            .map_err(falha_de_arquivo)?;
        // O jogo pode travar a espera; o limite em quadros encerra de qualquer jeito.
        let quadros = ((self.segundos + 10.0) * 60.0).ceil() as u64;
        Ok(vec![
            "--headless".into(),
            "--fixed-fps".into(),
            "60".into(),
            "--quit-after".into(),
            quadros.to_string(),
            "--script".into(),
            caminho_simples(&roteiro),
            "--".into(),
            caminho_simples(&plano),
        ])
    }

    /// A frase para o bot, ou o erro com a jogada que falhou.
    pub(super) fn resultado(&self, r: &ResultadoExecucao) -> Result<String, ErroFerramenta> {
        let dito = r
            .saida
            .lines()
            .rev()
            .find_map(|l| l.strip_prefix(MARCA))
            .and_then(|l| serde_json::from_str::<Value>(l).ok());
        let Some(dito) = dito else {
            return Err(ErroFerramenta::falhou(format!(
                "o jogo fechou antes de terminar as jogadas:\n{}",
                ultimas_linhas(r)
            )));
        };
        let feitas = dito["feitas"].as_f64().unwrap_or_default() as usize;
        let motivo = dito["motivo"].as_str().unwrap_or_default();
        if motivo.is_empty() {
            return Ok(format!("As {feitas} jogadas deram certo."));
        }
        Err(ErroFerramenta::falhou(format!(
            "a jogada {} não deu certo, {}: {motivo}.\nNa cena: {}",
            feitas + 1,
            self.plano[feitas],
            dito["cena"].as_str().unwrap_or_default()
        )))
    }
}

/// Tira da saída do jogo a linha que é nossa.
pub(super) fn sem_marca(saida: &str) -> String {
    saida
        .lines()
        .filter(|l| !l.starts_with(MARCA))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn plano_sem_conferir_no_fim_e_recusado() {
        let erro = |v: Value| match Jogadas::ler(&v) {
            Err(e) => e.to_string(),
            Ok(_) => String::new(),
        };
        assert!(erro(json!([{ "tecla": "Space" }])).contains("falta conferir"));
        assert!(
            erro(json!([{ "conferir": "true" }, { "tecla": "Space" }, { "esperar": 1 }]))
                .contains("falta conferir")
        );
        assert!(erro(json!([{ "tecla": "A", "esperar": 1 }])).contains("uma ação só"));
        assert!(erro(json!([{ "pular": 1 }])).contains("jogadas"));
        assert!(erro(json!([{ "conferir": "true", "ate": 500 }])).contains("tempo inválido"));
        assert!(erro(json!([
            { "segurar": "Right" }, { "conferir": "pontos > 0", "ate": 5 }, { "soltar": "Right" }
        ]))
        .is_empty());
        assert!(Jogadas::ler(&Value::Null).unwrap().is_none());
    }
}
