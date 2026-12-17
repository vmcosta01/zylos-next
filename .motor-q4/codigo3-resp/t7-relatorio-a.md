<!-- modelo: gpt-6-astra -->
¦ use crate::estatistica::{
¦ ··bootstrap_mediana,
¦ ··comparar_velocidade,
¦ ··mcnemar_exato,
¦ ··Intervalo,
¦ ··Tendencia,
¦ ··LIMITE_REGRESSAO,
¦ };
¦ use crate::medicao::Medida;
¦ use serde::{Deserialize, Serialize};
¦ use std::collections::BTreeMap;
¦
¦ /// Reamostras do bootstrap da mediana.
¦ const REAMOSTRAS: usize = 1000;
¦ /// Semente fixa: mesma entrada, mesma saída.¦ const SEMENTE: u64 = 7;
¦
¦ #[derive(Debug, Clone, Serialize, Deserialize)]
¦ pub struct Grupo {
¦ ··pub enchimento_tokens: usize,
¦ ··pub medidas: usize,
¦ ··pub erros: usize,
¦ ··pub acertos: usize,
¦ ··pub prefill_tok_s: Option<Intervalo>,
¦ ··pub geracao_tok_s: Option<Intervalo>,
¦ ··pub ttft_ms: Option<Intervalo>,¦ }
¦
¦ #[derive(Debug, Clone, Serialize, Deserialize)]
¦ pub struct Resumo {
¦ ··pub grupos: Vec<Grupo>,
¦ ··pub acertos_por_categoria: Vec<(String, usize, usize)>,
¦ }
¦
¦ #[derive(Debug, Clone, Serialize, Deserialize)]¦ pub struct Comparacao {
¦ ··pub so_a_acertou: u64,
¦ ··pub so_b_acertou: u64,
¦ ··pub valor_p: f64,
¦ ··pub velocidade: Vec<(usize, Tendencia, Tendencia)>,¦ }
¦
¦ /// Mediana com bootstrap; lista vazia vira `None`.
¦ fn mediana_de(valores: &[f64]) -> Option<Intervalo> {
¦ ··if valores.is_empty() {
¦ ····None
¦ ··} else {
¦ ····bootstrap_mediana(valores, REAMOSTRAS, SEMENTE)
¦ ··}
¦ }
¦
¦ pub fn resumir(medidas: &[Medida]) -> Resumo {
¦ ··#[derive(Default)]
¦ ··struct Acumula {
¦ ····medidas: usize,
¦ ····erros: usize,
¦ ····acertos: usize,
¦ ····prefill: Vec<f64>,
¦ ····geracao: Vec<f64>,
¦ ····ttft: Vec<f64>,
¦ ··}
¦ ··let mut grupos: BTreeMap<usize, Acumula> = BTreeMap::new();
¦ ··let mut por_categoria: BTreeMap<String, (usize, usize)> = BTreeMap::new();
¦ ··for m in medidas.iter().filter(|m| !m.aquecimento) {
¦ ····let falhou = m.erro.is_some();
¦ ····let bom = !falhou && m.acertou;
¦ ····let acumula = grupos.entry(m.enchimento_tokens).or_default();
¦ ····acumula.medidas += 1;
¦ ····if falhou {
¦ ······acumula.erros += 1;
¦ ····}¦ ····if bom {
¦ ······acumula.acertos += 1;
¦ ····}
¦ ····if!falhou {
¦ ······if let Some(v) = m.tempos.prefill_tok_s() {
¦ ········acumula.prefill.push(v);
¦ ······}
¦ ······if let Some(v) = m.tempos.geracao_tok_s() {
¦ ········acumula.geracao.push(v);
¦ ······}
¦ ······if let Some(v) = m.tempos.ttft_ms {
¦ ········acumula.ttft.push(v);¦ ······}
¦ ····}
¦ ····if m.enchimento_tokens == 0 {
¦ ······let entrada = por_categoria.entry(m.categoria.clone()).or_insert((0, 0));
¦ ······entrada.1 += 1;
¦ ······if bom {
¦ ········entrada.0 += 1;¦ ······}
¦ ····}
¦ ··}
¦ ··let grupos = grupos¦ ····into_iter()¦ ····.map(|(enchimento_tokens, a)| Grupo {
¦ ······enchimento_tokens,
¦ ······medidas: a.medidas,¦ ······erros: a.erros,
¦ ······acertos: a.acertos,
¦ ······prefill_tok_s: mediana_de(&a.prefill),
¦ ······geracao_tok_s: mediana_de(&a.geracao),
¦ ······ttft_ms: mediana_de(&a.ttft),
¦ ····})
¦ ····.collect();
¦ ··let acertos_por_categoria =
¦ ····por_categoria.into_iter().map(|(c, (a, t))| (c, a, t)).collect();
¦ ··Resumo {
¦ ····grupos,
¦ ····acertos_por_categoria,¦ ··}
¦ }
¦
¦ /// Velocidades por enchimento, ignorando aquecimento e medidas com erro.
¦ fn velocidades(medidas: &[Medida]) -> BTreeMap<usize, (Vec<f64>, Vec<f64>)> {
¦ ··let mut mapa: BTreeMap<usize, (Vec<f64>, Vec<f64>)> = BTreeMap::new();
¦ ··for m in medidas.iter().filter(|m| !m.aquecimento && m.erro.is_none()) {
¦ ····let entrada = mapa.entry(m.enchimento_tokens).or_default();
¦ ····if let Some(v) = m.tempos.prefill_tok_s() {
¦ ······entrada.0.push(v);
¦ ····}
¦ ····if let Some(v) = m.tempos.geracao_tok_s() {
¦ ······entrada.1.push(v);
¦ ····}
¦ ··}
¦ ··mapa
¦ }
¦
¦ pub fn comparar(a: &[Medida], b: &[Medida]) -> Comparacao {
¦ ··type Chave = (String, usize, u32);
¦ ··let resultado = |medidas: &[Medida]| {
¦ ····let mut mapa: BTreeMap<Chave, bool> = BTreeMap::new();
¦ ····for m in medidas.iter().filter(|m| !m.aquecimento) {
¦ ······let bom = m.erro.is_none() && m.acertou;
¦ ······mapa.insert((m.tarefa.clone(), m.enchimento_tokens, m.rodada), bom);¦ ····}
¦ ····mapa
¦ ··};
¦ ··let (mapa_a, mapa_b) = (resultado(a), resultado(b));
¦ ··let mut chaves: Vec<Chave> = mapa_a.keys().chain(mapa_b.keys()).cloned().collect();
¦ ··chaves.sort();
¦ ··let (mut so_a, mut so_b) = (0u64, 0u64);
¦ ··for chave in &chaves {
¦ ····match (mapa_a.get(chave), mapa_b.get(chave)) {
¦ ······(Some(x), Some(y)) if x != y => {
¦ ········if *x {
¦ ··········so_a += 1;
¦ ········} else {
¦ ··········so_b += 1;
¦ ········}
¦ ······}¦ ······_ => {}
¦ ····}
¦ ··}
¦ ··let valor_p = mcnemar_exato(so_a, so_b);
¦ ··let (va, vb) = (velocidades(a), velocidades(b));
¦ ··let velocidade = va
¦ ····iter()
¦ ····.filter_map(|(enchimento, (prefill_a, geracao_a))| {
¦ ······let (prefill_b, geracao_b) = vb.get(enchimento)?;
¦ ······Some((¦ ········*enchimento,
¦ ········comparar_velocidade(prefill_a, prefill_b, LIMITE_REGRESSAO),
¦ ········comparar_velocidade(geracao_a, geracao_b, LIMITE_REGRESSAO),
¦ ······))
¦ ····})
¦ ····.collect();
¦ ··Comparacao {
¦ ····so_a_acertou: so_a,
¦ ····so_b_acertou: so_b,
¦ ····valor_p,
¦ ····velocidade,
¦ ··}
¦ }

— gpt-6-astra via GhostCLI · entrada 1055 / saída 4924 tokens
