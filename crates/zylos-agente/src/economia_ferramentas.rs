//! Economia por ferramenta e subagente (44.7).
//!
//! Cada chamada de ferramenta registra quantos bytes a ferramenta produziu e quantos foram
//! ao modelo (depois do depósito do CCR, do corte, das cercas, das notas e do recibo), mais o
//! preço do token de entrada do modelo da execução. [`relatorio`] soma por ferramenta (e por
//! subagente, em `agente.delegar`) e o total é a soma exata das linhas.
//!
//! A diferença é por envio: o resultado volta a cada volta enquanto ficar no contexto, então o
//! ganho real é maior. Tokens = bytes / 4, a mesma estimativa de [`crate::tokens_estimados`].
//! Só texto conta; imagens ficam de fora.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use zylos_pensar::conversa::{Parte, UsoConversa};

use crate::{Execucao, Passo, Precificador};

/// O que uma chamada produziu e o que foi ao modelo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Bytes {
    pub produzidos: u64,
    pub enviados: u64,
    /// Preço de um token de entrada do modelo, quando a tabela de preços o conhece.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usd_por_token: Option<f64>,
}

impl Bytes {
    /// Tokens poupados neste envio; negativo quando notas e recibo somaram mais do que o
    /// corte tirou.
    pub fn diferenca_tokens(&self) -> i64 {
        (self.produzidos as i64 - self.enviados as i64) / 4
    }
}

/// Bytes de texto das partes (imagens não contam).
pub fn bytes_texto(partes: &[Parte]) -> u64 {
    partes
        .iter()
        .map(|p| match p {
            Parte::Texto { texto } => texto.len() as u64,
            _ => 0,
        })
        .sum()
}

/// Preço de um token de entrada do modelo, pela tabela de preços.
pub fn usd_por_token(p: &dyn Precificador, provedor: &str, modelo: &str) -> Option<f64> {
    let uso = UsoConversa {
        entrada: 1_000_000,
        ..Default::default()
    };
    p.custo_usd(provedor, modelo, &uso).map(|c| c / 1e6)
}

/// Uma linha do relatório: uma ferramenta, um subagente ou o total.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Linha {
    pub chave: String,
    pub chamadas: u32,
    pub produzidos: u64,
    pub enviados: u64,
    pub diferenca_tokens: i64,
    /// `None` quando nenhuma chamada da linha tinha preço.
    pub diferenca_usd: Option<f64>,
}

impl Linha {
    fn somar(
        &mut self,
        chamadas: u32,
        produzidos: u64,
        enviados: u64,
        tokens: i64,
        usd: Option<f64>,
    ) {
        self.chamadas += chamadas;
        self.produzidos += produzidos;
        self.enviados += enviados;
        self.diferenca_tokens += tokens;
        if let Some(u) = usd {
            *self.diferenca_usd.get_or_insert(0.0) += u;
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Relatorio {
    /// Da que mais poupou para a que menos poupou.
    pub linhas: Vec<Linha>,
    pub total: Linha,
}

/// O relatório de uma execução. Passo gravado antes da 44.7 (sem `bytes`) fica de fora.
pub fn relatorio(e: &Execucao) -> Relatorio {
    relatorio_de(&e.passos)
}

fn relatorio_de(passos: &[Passo]) -> Relatorio {
    let mut por_chave: BTreeMap<String, Linha> = BTreeMap::new();
    for p in passos {
        let Some(f) = p.ferramenta() else { continue };
        let Some(b) = f.bytes else { continue };
        let chave = if f.nome == zylos_ferramentas::DELEGAR {
            match f.argumentos["perfil"].as_str() {
                Some(perfil) => format!("subagente {perfil}"),
                None => "subagente".into(),
            }
        } else {
            f.nome
        };
        let tokens = b.diferenca_tokens();
        let usd = b.usd_por_token.map(|u| tokens as f64 * u);
        por_chave
            .entry(chave.clone())
            .or_insert_with(|| Linha {
                chave,
                ..Default::default()
            })
            .somar(1, b.produzidos, b.enviados, tokens, usd);
    }
    let mut linhas: Vec<Linha> = por_chave.into_values().collect();
    linhas.sort_by(|a, b| {
        b.diferenca_tokens
            .cmp(&a.diferenca_tokens)
            .then_with(|| a.chave.cmp(&b.chave))
    });
    let mut total = Linha {
        chave: "total".into(),
        ..Default::default()
    };
    for l in &linhas {
        total.somar(
            l.chamadas,
            l.produzidos,
            l.enviados,
            l.diferenca_tokens,
            l.diferenca_usd,
        );
    }
    Relatorio { linhas, total }
}

/// Tabela curta para o terminal (`zylos-cli doutor --economia`).
pub fn texto(r: &Relatorio) -> String {
    if r.linhas.is_empty() {
        return "nenhuma chamada com contagem de bytes\n".into();
    }
    let mut s = String::from("ferramenta | chamadas | bytes produzidos | bytes enviados | tokens poupados | US$ poupados\n");
    for l in r.linhas.iter().chain([&r.total]) {
        let usd = l
            .diferenca_usd
            .map_or("—".to_string(), |u| format!("{u:.4}"));
        s.push_str(&format!(
            "{} | {} | {} | {} | {} | {usd}\n",
            l.chave, l.chamadas, l.produzidos, l.enviados, l.diferenca_tokens
        ));
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::TipoPasso;
    use serde_json::{json, Value};

    fn passo(detalhe: Value) -> Passo {
        Passo {
            numero: 1,
            tipo: TipoPasso::Ferramenta,
            inicio: chrono::Utc::now(),
            fim: None,
            uso: None,
            custo_usd: None,
            detalhe,
        }
    }

    fn chamada(
        nome: &str,
        argumentos: Value,
        produzidos: u64,
        enviados: u64,
        usd: Option<f64>,
    ) -> Passo {
        passo(json!({
            "nome": nome,
            "argumentos": argumentos,
            "bytes": Bytes { produzidos, enviados, usd_por_token: usd },
        }))
    }

    #[test]
    fn total_e_a_soma_das_linhas_e_delegar_vira_subagente() {
        let r = relatorio_de(&[
            chamada("arquivos.ler", json!({}), 40_000, 2_000, Some(0.000003)),
            chamada("arquivos.ler", json!({}), 1_000, 1_000, Some(0.000003)),
            chamada(
                "agente.delegar",
                json!({"perfil": "pesquisador"}),
                8_000,
                4_000,
                None,
            ),
            chamada("web.ler", json!({}), 100, 500, None),
            passo(json!({"nome": "antiga"})),
        ]);
        let chaves: Vec<&str> = r.linhas.iter().map(|l| l.chave.as_str()).collect();
        assert_eq!(chaves, ["arquivos.ler", "subagente pesquisador", "web.ler"]);
        assert_eq!(r.linhas[0].chamadas, 2);
        assert_eq!(r.linhas[0].diferenca_tokens, 9_500);
        assert_eq!(r.linhas[2].diferenca_tokens, -100);
        assert_eq!(r.linhas[1].diferenca_usd, None);
        assert_eq!(r.total.chamadas, 4);
        assert_eq!(r.total.produzidos, 49_100);
        assert_eq!(r.total.enviados, 7_500);
        assert_eq!(r.total.diferenca_tokens, 9_500 + 1_000 - 100);
        let usd = r.total.diferenca_usd.unwrap();
        assert!((usd - 0.0285).abs() < 1e-9, "{usd}");
    }

    #[test]
    fn sem_contagem_diz_que_nao_ha() {
        let r = relatorio_de(&[passo(json!({"nome": "arquivos.ler"}))]);
        assert_eq!(texto(&r), "nenhuma chamada com contagem de bytes\n");
    }
}
