use crate::estatistica::{
    bootstrap_mediana, comparar_velocidade, mcnemar_exato, Intervalo, Tendencia, LIMITE_REGRESSAO,
};
use crate::medicao::Medida;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Reamostras do bootstrap da mediana.
const REAMOSTRAS: usize = 1000;
/// Semente fixa: mesma entrada, mesma saída.
const SEMENTE: u64 = 7;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Grupo {
    pub enchimento_tokens: usize,
    pub medidas: usize,
    pub erros: usize,
    pub acertos: usize,
    pub prefill_tok_s: Option<Intervalo>,
    pub geracao_tok_s: Option<Intervalo>,
    pub ttft_ms: Option<Intervalo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resumo {
    pub grupos: Vec<Grupo>,
    pub acertos_por_categoria: Vec<(String, usize, usize)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comparacao {
    pub so_a_acertou: u64,
    pub so_b_acertou: u64,
    pub valor_p: f64,
    /// Pares (tarefa, contexto, rodada) que os dois lados mediram sem erro.
    pub pares: u64,
    pub velocidade: Vec<(usize, Tendencia, Tendencia)>,
}

/// Mediana com bootstrap; lista vazia vira `None`.
fn mediana_de(valores: &[f64]) -> Option<Intervalo> {
    if valores.is_empty() {
        None
    } else {
        bootstrap_mediana(valores, REAMOSTRAS, SEMENTE)
    }
}

pub fn resumir(medidas: &[Medida]) -> Resumo {
    #[derive(Default)]
    struct Acumula {
        medidas: usize,
        erros: usize,
        acertos: usize,
        prefill: Vec<f64>,
        geracao: Vec<f64>,
        ttft: Vec<f64>,
    }
    let mut grupos: BTreeMap<usize, Acumula> = BTreeMap::new();
    let mut por_categoria: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for m in medidas.iter().filter(|m| !m.aquecimento) {
        let falhou = m.erro.is_some();
        let bom = !falhou && m.acertou;
        let acumula = grupos.entry(m.enchimento_tokens).or_default();
        acumula.medidas += 1;
        if falhou {
            acumula.erros += 1;
        }
        if bom {
            acumula.acertos += 1;
        }
        if !falhou {
            if let Some(v) = m.tempos.prefill_tok_s() {
                acumula.prefill.push(v);
            }
            if let Some(v) = m.tempos.geracao_tok_s() {
                acumula.geracao.push(v);
            }
            if let Some(v) = m.tempos.ttft_ms {
                acumula.ttft.push(v);
            }
        }
        if m.enchimento_tokens == 0 {
            let entrada = por_categoria.entry(m.categoria.clone()).or_insert((0, 0));
            entrada.1 += 1;
            if bom {
                entrada.0 += 1;
            }
        }
    }
    let grupos = grupos
        .into_iter()
        .map(|(enchimento_tokens, a)| Grupo {
            enchimento_tokens,
            medidas: a.medidas,
            erros: a.erros,
            acertos: a.acertos,
            prefill_tok_s: mediana_de(&a.prefill),
            geracao_tok_s: mediana_de(&a.geracao),
            ttft_ms: mediana_de(&a.ttft),
        })
        .collect();
    let acertos_por_categoria = por_categoria
        .into_iter()
        .map(|(c, (a, t))| (c, a, t))
        .collect();
    Resumo {
        grupos,
        acertos_por_categoria,
    }
}

/// Velocidades por enchimento, ignorando aquecimento e medidas com erro.
fn velocidades(medidas: &[Medida]) -> BTreeMap<usize, (Vec<f64>, Vec<f64>)> {
    let mut mapa: BTreeMap<usize, (Vec<f64>, Vec<f64>)> = BTreeMap::new();
    for m in medidas
        .iter()
        .filter(|m| !m.aquecimento && m.erro.is_none())
    {
        let entrada = mapa.entry(m.enchimento_tokens).or_default();
        if let Some(v) = m.tempos.prefill_tok_s() {
            entrada.0.push(v);
        }
        if let Some(v) = m.tempos.geracao_tok_s() {
            entrada.1.push(v);
        }
    }
    mapa
}

pub fn comparar(a: &[Medida], b: &[Medida]) -> Comparacao {
    type Chave = (String, usize, u32);
    let resultado = |medidas: &[Medida]| {
        // medida com erro (queda, tempo esgotado) não entra no pareamento
        let mut mapa: BTreeMap<Chave, bool> = BTreeMap::new();
        for m in medidas
            .iter()
            .filter(|m| !m.aquecimento && m.erro.is_none())
        {
            mapa.insert((m.tarefa.clone(), m.enchimento_tokens, m.rodada), m.acertou);
        }
        mapa
    };
    let (mapa_a, mapa_b) = (resultado(a), resultado(b));
    let mut chaves: Vec<Chave> = mapa_a.keys().chain(mapa_b.keys()).cloned().collect();
    chaves.sort();
    chaves.dedup();
    let (mut so_a, mut so_b, mut pares) = (0u64, 0u64, 0u64);
    for chave in &chaves {
        let par = (mapa_a.get(chave), mapa_b.get(chave));
        if let (Some(_), Some(_)) = par {
            pares += 1;
        }
        match par {
            (Some(x), Some(y)) if x != y => {
                if *x {
                    so_a += 1;
                } else {
                    so_b += 1;
                }
            }
            _ => {}
        }
    }
    let valor_p = mcnemar_exato(so_a, so_b);
    let (va, vb) = (velocidades(a), velocidades(b));
    let velocidade = va
        .iter()
        .filter_map(|(enchimento, (prefill_a, geracao_a))| {
            let (prefill_b, geracao_b) = vb.get(enchimento)?;
            Some((
                *enchimento,
                comparar_velocidade(prefill_a, prefill_b, LIMITE_REGRESSAO),
                comparar_velocidade(geracao_a, geracao_b, LIMITE_REGRESSAO),
            ))
        })
        .collect();
    Comparacao {
        so_a_acertou: so_a,
        so_b_acertou: so_b,
        valor_p,
        pares,
        velocidade,
    }
}
/// Valor-p para a tabela: "—" sem pares, "< 0.001" quando muito pequeno.
fn valor_p_texto(pares: u64, valor_p: f64) -> String {
    if pares == 0 || !valor_p.is_finite() {
        "—".to_string()
    } else if valor_p < 0.001 {
        "< 0.001".to_string()
    } else {
        format!("{valor_p:.3}")
    }
}

/// Número com uma casa decimal; "—" quando faltar ou não for finito.
fn uma_casa(valor: Option<f64>) -> String {
    match valor {
        Some(v) if v.is_finite() => format!("{:.1}", v),
        _ => "—".to_string(),
    }
}

/// Mediana do intervalo bootstrap, com uma casa decimal; "—" se faltar.
fn mediana_uma_casa(interv: Option<&Intervalo>) -> String {
    match interv {
        Some(i) => uma_casa(Some(i.mediana)),
        None => "—".to_string(),
    }
}

/// Linha de tabela para um grupo, já com o total de medidas em "acertos/total".
fn linha_grupo(g: &Grupo) -> String {
    format!(
        "| {} | {} | {} | {} | {}/{} |",
        g.enchimento_tokens,
        mediana_uma_casa(g.prefill_tok_s.as_ref()),
        mediana_uma_casa(g.geracao_tok_s.as_ref()),
        mediana_uma_casa(g.ttft_ms.as_ref()),
        g.acertos,
        g.medidas
    )
}

/// Palavra que descreve a tendência de velocidade.
fn tendencia_palavra(tendencia: &Tendencia) -> &'static str {
    match tendencia {
        Tendencia::Melhorou => "melhorou",
        Tendencia::Piorou => "piorou",
        _ => "igual",
    }
}

/// Linha da tabela de velocidades da comparação.
fn linha_velocidade(enchimento: usize, prefill: &Tendencia, geracao: &Tendencia) -> String {
    format!(
        "| {} | {} | {} |",
        enchimento,
        tendencia_palavra(prefill),
        tendencia_palavra(geracao)
    )
}

impl Resumo {
    /// Tabela curta em português: contexto, velocidades e acertos.
    pub fn em_markdown(&self) -> String {
        let mut saida = String::new();
        saida.push_str("## Resumo por contexto\n\n");
        saida.push_str(
            "| contexto | leitura (tokens/s) | geração (tokens/s) | 1º token (ms) | acertos |\n",
        );
        saida.push_str("| --- | --- | --- | --- | --- |\n");
        if self.grupos.is_empty() {
            saida.push_str("| — | — | — | — | — |\n");
        } else {
            for grupo in &self.grupos {
                saida.push_str(&linha_grupo(grupo));
                saida.push('\n');
            }
        }
        saida.push('\n');
        saida.push_str("### Acertos por categoria\n\n");
        saida.push_str("| categoria | acertos | total |\n");
        saida.push_str("| --- | --- | --- |\n");
        if self.acertos_por_categoria.is_empty() {
            saida.push_str("| — | — | — |\n");
        } else {
            for (categoria, acertos, total) in &self.acertos_por_categoria {
                saida.push_str(&format!("| {categoria} | {acertos} | {total} |\n"));
            }
        }
        saida
    }
}

impl Comparacao {
    /// McNemar no topo e tabela de tendências de velocidade por contexto.
    pub fn em_markdown(&self) -> String {
        let mut saida = String::new();
        saida.push_str("## Comparação\n\n");
        saida.push_str(&format!(
            "| pares medidos | só A acertou | só B acertou | valor-p |\n| --- | --- | --- | --- |\n| {} | {} | {} | {} |\n\n",
            self.pares,
            self.so_a_acertou,
            self.so_b_acertou,
            valor_p_texto(self.pares, self.valor_p)
        ));
        if self.pares == 0 {
            saida.push_str("sem dados: nenhum par medido sem erro dos dois lados\n\n");
        } else if self.valor_p < 0.05 {
            saida.push_str("diferença de qualidade significativa\n\n");
        } else {
            saida.push_str("sem diferença de qualidade significativa\n\n");
        }
        saida.push_str("| contexto | leitura (tokens/s) | geração (tokens/s) |\n");
        saida.push_str("| --- | --- | --- |\n");
        if self.velocidade.is_empty() {
            saida.push_str("| — | — | — |\n");
        } else {
            for (enchimento, prefill, geracao) in &self.velocidade {
                saida.push_str(&linha_velocidade(*enchimento, prefill, geracao));
                saida.push('\n');
            }
        }
        saida
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    use crate::leitura::Tempos;

    fn medida(enchimento: usize, rodada: u32, acertou: bool) -> Medida {
        Medida {
            tarefa: "somar".to_string(),
            categoria: "mat".to_string(),
            rodada,
            aquecimento: false,
            enchimento_tokens: enchimento,
            tempos: Tempos {
                tokens_entrada: Some(1000),
                prefill_ms: Some(500.0),
                tokens_saida: Some(500),
                geracao_ms: Some(250.0),
                ttft_ms: Some(12.0),
                ..Tempos::default()
            },
            acertou,
            erro: None,
            temperatura: 0.0,
            semente: 7,
        }
    }

    #[test]
    fn resumir_ignora_aquecimento_e_separa_erros() {
        let mut aquecimento = medida(0, 1, true);
        aquecimento.aquecimento = true;
        let mut com_erro = medida(0, 2, false);
        com_erro.erro = Some("falhou".to_string());
        com_erro.tempos.prefill_ms = Some(50_000.0);
        let mut sem_ttft = medida(128, 1, true);
        sem_ttft.tempos.ttft_ms = None;
        let res = resumir(&[aquecimento, medida(0, 1, true), com_erro, sem_ttft]);
        assert_eq!(res.grupos.len(), 2);
        let g0 = &res.grupos[0];
        assert_eq!(g0.enchimento_tokens, 0);
        assert_eq!(g0.medidas, 2);
        assert_eq!(g0.erros, 1);
        assert_eq!(g0.acertos, 1);
        let intervalo = g0.prefill_tok_s.expect("prefill presente");
        assert!(intervalo.baixo <= intervalo.mediana && intervalo.mediana <= intervalo.alto);
        assert!(
            intervalo.mediana >= 2000.0,
            "medida com erro não entra na velocidade"
        );
        assert!(res.grupos[1].ttft_ms.is_none());
        assert_eq!(res.acertos_por_categoria, vec![("mat".to_string(), 1, 2)]);
        let md = res.em_markdown();
        assert!(md.contains("contexto") && md.contains('—'));
    }

    #[test]
    fn comparar_conta_discordantes_e_lista_velocidade() {
        let a: Vec<Medida> = (0..4).map(|r| medida(0, r, r == 0)).collect();
        let b: Vec<Medida> = (0..4).map(|r| medida(0, r, r != 0)).collect();
        let c = comparar(&a, &b);
        assert_eq!(c.so_a_acertou, 1);
        assert_eq!(c.so_b_acertou, 3);
        assert!((c.valor_p - 0.625).abs() < 1e-9);
        assert_eq!(c.velocidade.len(), 1);
        assert_eq!(c.velocidade[0].0, 0);
        let md = c.em_markdown();
        assert!(md.contains("contexto") && md.contains("0.625"));
        assert!(md.contains("igual") && md.contains("sem diferença de qualidade significativa"));
    }

    #[test]
    fn comparacao_anuncia_diferenca_significativa() {
        let a: Vec<Medida> = (0..6).map(|r| medida(64, r, false)).collect();
        let b: Vec<Medida> = (0..6).map(|r| medida(64, r, true)).collect();
        let c = comparar(&a, &b);
        assert_eq!(c.so_b_acertou, 6);
        assert!(c.valor_p < 0.05);
        let md = c.em_markdown();
        assert!(
            md.contains("diferença de qualidade significativa") && !md.contains("sem diferença")
        );
    }

    #[test]
    fn comparar_ignora_aquecimento() {
        let mut um = medida(0, 9, true);
        um.aquecimento = true;
        let mut outro = medida(0, 9, true);
        outro.aquecimento = true;
        let c = comparar(&[um], &[outro]);
        assert!(c.velocidade.is_empty());
        assert_eq!(c.so_a_acertou, 0);
        assert_eq!(c.so_b_acertou, 0);
        assert_eq!(c.pares, 0);
    }

    #[test]
    fn medida_com_erro_nao_conta_como_derrota() {
        let a: Vec<Medida> = (0..3).map(|r| medida(0, r, true)).collect();
        let mut b: Vec<Medida> = (0..3).map(|r| medida(0, r, false)).collect();
        for m in &mut b {
            m.erro = Some("tempo esgotado".to_string());
        }
        let c = comparar(&a, &b);
        assert_eq!((c.pares, c.so_a_acertou, c.so_b_acertou), (0, 0, 0));
        assert!(c.em_markdown().contains("sem dados"));
    }
}
