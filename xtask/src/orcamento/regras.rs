//! F59.2, parte pura do orçamento de desempenho: lê `docs/orcamentos.toml`, compara as medidas
//! com alvo × (1 + margem) e escreve o TSV. Sem processos nem rede, para testar direto.

use anyhow::{bail, Result};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Conteúdo de `docs/orcamentos.toml`, já validado.
#[derive(Deserialize, Debug)]
pub struct Orcamentos {
    /// Fração (0 a 1) da CPU da máquina ocupada por outros acima da qual a rodada não vale.
    pub carga_maxima: f64,
    /// Quantas rodadas tentar quando a máquina está ocupada.
    pub tentativas: u32,
    pub metricas: BTreeMap<String, Metrica>,
}

/// Uma métrica com alvo e margem relativa tolerada.
#[derive(Deserialize, Debug)]
pub struct Metrica {
    pub alvo: f64,
    pub margem: f64,
    pub descricao: String,
}

impl Metrica {
    /// Valor máximo aceito: o alvo mais a margem.
    pub fn limite(&self) -> f64 {
        self.alvo * (1.0 + self.margem)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Situacao {
    Dentro,
    Acima,
    Faltou,
}

impl Situacao {
    pub fn texto(&self) -> &'static str {
        match self {
            Situacao::Dentro => "dentro",
            Situacao::Acima => "ACIMA",
            Situacao::Faltou => "faltou",
        }
    }
}

#[derive(Debug)]
pub struct Linha {
    pub metrica: String,
    pub valor: Option<f64>,
    pub alvo: f64,
    pub limite: f64,
    pub situacao: Situacao,
}

/// Lê o TOML e confere os números declarados.
pub fn ler(texto: &str) -> Result<Orcamentos> {
    let orc: Orcamentos = toml::from_str(texto)?;
    if orc.carga_maxima <= 0.0 || orc.carga_maxima > 1.0 {
        bail!("carga_maxima deve ficar entre 0 (exclusive) e 1");
    }
    if orc.tentativas < 1 {
        bail!("tentativas deve ser pelo menos 1");
    }
    if orc.metricas.is_empty() {
        bail!("o orçamento precisa de pelo menos uma métrica");
    }
    for (nome, m) in &orc.metricas {
        if m.alvo <= 0.0 {
            bail!("métrica {nome}: alvo precisa ser maior que zero");
        }
        if m.margem < 0.0 {
            bail!("métrica {nome}: margem negativa");
        }
    }
    Ok(orc)
}

/// Uma linha por métrica do orçamento; métrica sem medida também reprova.
pub fn avaliar(orc: &Orcamentos, medidas: &BTreeMap<String, f64>) -> Vec<Linha> {
    orc.metricas
        .iter()
        .map(|(nome, m)| {
            let valor = medidas.get(nome).copied();
            let limite = m.limite();
            let situacao = match valor {
                None => Situacao::Faltou,
                Some(v) if v > limite => Situacao::Acima,
                Some(_) => Situacao::Dentro,
            };
            Linha {
                metrica: nome.clone(),
                valor,
                alvo: m.alvo,
                limite,
                situacao,
            }
        })
        .collect()
}

pub fn reprovou(linhas: &[Linha]) -> bool {
    linhas.iter().any(|l| l.situacao != Situacao::Dentro)
}

pub const CABECALHO_TSV: &str = "data\ttentativa\tmetrica\tvalor\talvo\tlimite\tsituacao";

/// Uma linha de TSV por métrica, com 1 casa decimal e valor vazio quando faltou.
pub fn tsv(data: &str, tentativa: u32, linhas: &[Linha]) -> String {
    let mut s = String::new();
    for l in linhas {
        let valor = l.valor.map(|v| format!("{v:.1}")).unwrap_or_default();
        s.push_str(&format!(
            "{data}\t{tentativa}\t{}\t{valor}\t{:.1}\t{:.1}\t{}\n",
            l.metrica,
            l.alvo,
            l.limite,
            l.situacao.texto()
        ));
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    const EXEMPLO: &str = "\
carga_maxima = 0.5
tentativas = 3

[metricas.gateway_pronto_ms]
alvo = 1500.0
margem = 0.25
descricao = \"do início do processo até GET /api/v1/health responder 200\"
";

    fn medidas(v: f64) -> BTreeMap<String, f64> {
        BTreeMap::from([("gateway_pronto_ms".to_string(), v)])
    }

    #[test]
    fn le_o_exemplo_e_calcula_o_limite() {
        let orc = ler(EXEMPLO).unwrap();
        assert_eq!((orc.carga_maxima, orc.tentativas), (0.5, 3));
        assert_eq!(orc.metricas["gateway_pronto_ms"].limite(), 1875.0);
    }

    #[test]
    fn acima_do_limite_reprova_e_igual_passa() {
        let orc = ler(EXEMPLO).unwrap();
        let linhas = avaliar(&orc, &medidas(1875.1));
        assert_eq!(linhas[0].situacao, Situacao::Acima);
        assert!(reprovou(&linhas));
        assert!(!reprovou(&avaliar(&orc, &medidas(1875.0))));
    }

    #[test]
    fn metrica_sem_medida_reprova() {
        let orc = ler(EXEMPLO).unwrap();
        let linhas = avaliar(&orc, &BTreeMap::new());
        assert_eq!(linhas[0].situacao, Situacao::Faltou);
        assert!(reprovou(&linhas));
    }

    #[test]
    fn margem_negativa_da_erro_com_o_nome() {
        let toml = EXEMPLO.replace("margem = 0.25", "margem = -0.1");
        let erro = ler(&toml).unwrap_err().to_string();
        assert!(erro.contains("gateway_pronto_ms"), "{erro}");
    }

    #[test]
    fn tsv_tem_7_colunas_e_valor_vazio_quando_faltou() {
        let orc = ler(EXEMPLO).unwrap();
        let s = tsv("2026-12-15", 1, &avaliar(&orc, &BTreeMap::new()));
        assert_eq!(
            s,
            "2026-12-15\t1\tgateway_pronto_ms\t\t1500.0\t1875.0\tfaltou\n"
        );
        assert_eq!(CABECALHO_TSV.split('\t').count(), 7);
    }
}
