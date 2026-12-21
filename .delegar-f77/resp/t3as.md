¦ === BUSCAR/TROCAR crates/zylos-agente/src/roteador.rs ===
¦ <<<BUSCAR
· use std::collections::HashMap;
· use std::sync::atomic::{AtomicUsize, Ordering};
· use std::sync::{Arc, LazyLock, Mutex};
· use std::time::{Duration, Instant};
¦ ===
· use std::collections::HashMap;
· use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
·use std::sync::{Arc, LazyLock, Mutex};
· use std::time::{Duration, Instant};
¦ >>>TROCAR
¦ === BUSCAR/TROCAR crates/zylos-agente/src/roteador.rs ===
¦ <<<BUSCAR
· /// A ordem em que tentar os modelos nesta volta.
· pub fn ordem(&self, mensagens: &[Mensagem]) -> Vec<usize> {
· let mut idx: Vec<usize> = (0..self.opcoes.len()).collect();· let custo = |i: &usize| self.opcoes[*i].custo_volta.unwrap_or(f64::INFINITY);·  let por_custo = |v: &mut Vec<usize>| {
·  v.sort_by(|a, b| {
·  custo(a)
·   .partial_cmp(&custo(b))· .unwrap_or(std::cmp::Ordering::Equal)
· })
· };
·  match self.politica {
·  Politica::Ordem => {}
·  Politica::Recompensa => {
·  if let Some(frente) = self.escolha_da_rota(mensagens) {
·   idx.retain(|i| *i!= frente);
·  idx.insert(0, frente);
· }
· }
·  Politica::Custo => por_custo(&mut idx),
·   Politica::Tarefa if volta_leve(mensagens) => por_custo(&mut idx),
· Politica::Tarefa => {}
·  Politica::Latencia => {
·    let lat = |i: &usize| {
·    saude(&chave(&*self.opcoes[*i].cerebro))
·   .latencia_ms
·    .unwrap_or(-1.0)
· };
·   idx.sort_by(|a, b| {
·  lat(a)
·  .partial_cmp(&lat(b))
· .unwrap_or(std::cmp::Ordering::Equal)· });
· }
·  }
·  // Quem caiu há pouco vai para o fim (estável: mantém a ordem entre os de lado).
· let agora = Instant::now();
·  idx.sort_by_key(|i| {
·  saude(&chave(&*self.opcoes[*i].cerebro))
· .fora_ate
·   .is_some_and(|t| t > agora)
·  });
·  idx
· }
¦ ===
· /// A ordem em que tentar os modelos nesta volta.
· pub fn ordem(&self, mensagens: &[Mensagem]) -> Vec<usize> {
· let mut idx: Vec<usize> = (0..self.opcoes.len()).collect();
· let custo = |i: &usize| self.opcoes[*i].custo_volta.unwrap_or(f64::INFINITY);
· let por_custo = |v: &mut Vec<usize>| {
· v.sort_by(|a, b| {
·  custo(a)
·.partial_cmp(&custo(b))·.unwrap_or(std::cmp::Ordering::Equal)
· })
· };
· match self.politica {
· Politica::Ordem => {}
· Politica::Recompensa => {
· if let Some(frente) = self.escolha_da_rota(mensagens) {
· idx.retain(|i| *i!= frente);
· idx.insert(0, frente);
· }
· }
· Politica::Custo => por_custo(&mut idx),
· Politica::Tarefa if volta_leve(mensagens) => por_custo(&mut idx),
· Politica::Tarefa => {}
· Politica::Latencia => {
·  let lat = |i: &usize| {
· saude(&chave(&*self.opcoes[*i].cerebro))
· .latencia_ms
· .unwrap_or(-1.0)
· };
· idx.sort_by(|a, b| {
· lat(a)
· .partial_cmp(&lat(b))
·.unwrap_or(std::cmp::Ordering::Equal)
· });
· }
· }
· // Quem caiu há pouco vai para o fim (estável: mantém a ordem entre os de lado).
· let agora = Instant::now();
·  idx.sort_by_key(|i| {
· saude(&chave(&*self.opcoes[*i].cerebro))
· .fora_ate
· .is_some_and(|t| t > agora)
·    });
·  if zylos_decisor::sombra::ativa() && idx.len() >= 2 {
·   self.observa_sombra(&idx, mensagens);
·  }
· idx
·   }
·
· /// Monta o caso de sombra do roteador: as opções são os modelos
·  /// configurados (id = nome curto do provedor/modelo, com sufixo de
· /// índice quando dois forem iguais) e a escolha da regra é o
· /// primeiro da ordem devolvida. Só é chamado quando a sombra está
· /// ativa e há 2 ou mais opções.
· fn observa_sombra(&self, ordem: &[usize], mensagens: &[Mensagem]) {
· let mut vistos: Vec<String> = Vec::with_capacity(ordem.len());
· let mut opcoes: Vec<zylos_decisor::Opcao> = Vec::with_capacity(ordem.len());
· for (pos, &i) in ordem.iter().enumerate() {
·  let base = chave(&*self.opcoes[i].cerebro);
· let id = if vistos.contains(&base) {
·    format!("{base}#{pos}")· } else {
·   base.clone()
· };
·  vistos.push(id.clone());· let custo = self.opcoes[i]
·  .custo_volta
·   .map(|c| format!("custo de volta: US$ {c:.4}"))
· .unwrap_or_else(|| "custo desconhecido".to_string());
·   let latencia = saude(&chave(&*self.opcoes[i].cerebro))
·  .latencia_ms
·   .map(|ms| format!("latência média: {ms:.0} ms"))
·  .unwrap_or_else(|| "latência desconhecida".to_string());
· opcoes.push(zylos_decisor::Opcao {· id,
·  descricao: format!("{custo}; {latencia}"),
· });
· }
·  let escolha = opcoes
· .first()
·  .map(|o| o.id.clone())
· .unwrap_or_default();
· let estado = format!(
·  "política: {}; volta leve: {}",
·   self.politica.rotulo(),
· volta_leve(mensagens)
·  );
· let caso = zylos_decisor::Caso {
· id: format!("roteador-{}", CONTADOR_SOMBRA.fetch_add(1, Ordering::Relaxed)),
· ponto: zylos_decisor::Ponto::Roteador,
·  estado: estado.chars().take(2000).collect(),· opcoes,
· };
·  zylos_decisor::sombra::observar(caso, &escolha);
· }
¦ >>>TROCAR
¦ === BUSCAR/TROCAR crates/zylos-agente/src/roteador.rs ===
¦ <<<BUSCAR
· /// A saúde dos modelos é da instalação inteira, não da execução: quando um modelo cai, ele
· /// fica de lado por [`PAUSA_APOS_QUEDA`] e as próximas execuções nem tentam (não esperam o
· /// tempo esgotar de novo). Se todos estiverem de lado, tenta assim mesmo.
·
· use std::collections::HashMap;¦ ===
· /// A saúde dos modelos é da instalação inteira, não da execução: quando um modelo cai, ele
· /// fica de lado por [`PAUSA_APOS_QUEDA`] e as próximas execuções nem tentam (não esperam o
· /// tempo esgotar de novo). Se todos estiverem de lado, tenta assim mesmo.
·
· /// Contador de casos de sombra do roteador (ids estáveis por processo).
· static CONTADOR_SOMBRA: AtomicU64 = AtomicU64::new(0);
·
· use std::collections::HashMap;
¦ >>>TROCAR
¦ === BUSCAR/TROCAR crates/zylos-agente/src/roteador.rs ===
¦ <<<BUSCAR
· impl Politica {
· pub fn de_texto(s: &str) -> Option<Self> {
·  Some(match s.trim().to_lowercase().as_str() {
·  "ordem" | "" => Politica::Ordem,
· "custo" => Politica::Custo,·  "latencia" | "latência" => Politica::Latencia,
· "tarefa" => Politica::Tarefa,
· "recompensa" => Politica::Recompensa,
·  _ => return None,
· })
· }
· }
¦ ===
· impl Politica {
· pub fn de_texto(s: &str) -> Option<Self> {
· Some(match s.trim().to_lowercase().as_str() {
· "ordem" | "" => Politica::Ordem,
· "custo" => Politica::Custo,
· "latencia" | "latência" => Politica::Latencia,
· "tarefa" => Politica::Tarefa,
· "recompensa" => Politica::Recompensa,
· _ => return None,
· })
· }
·
· /// Rótulo curto da política, para o estado do caso de sombra.
· fn rotulo(&self) -> &'static str {
· match self {
·  Politica::Ordem => "ordem",
·  Politica::Custo => "custo",
· Politica::Latencia => "latencia",
· Politica::Tarefa => "tarefa",
· Politica::Recompensa => "recompensa",
·  }
· }
· }
¦ >>>TROCAR
¦ === BUSCAR/TROCAR crates/zylos-agente/src/roteador.rs ===
¦ <<<BUSCAR
· #[test]· fn recompensa_sem_historico_segue_a_ordem() {
¦ ===
· #[test]
·  fn sombra_roteador_caso_valido() {
· let (a, b) = (
·  Falso::novo("sombra-a", false),
·  Falso::novo("sombra-b", false),
· );
·  let r = CerebroRoteado::novo(
·  vec![opcao(a, None), opcao(b, None)],
·   Politica::Ordem,
· );
·  let ordem = r.ordem(&oi());
· assert_eq!(ordem.len(), 2);
· let caso = r.caso_para_sombra(&ordem, &oi());
·   assert!(caso.validar().is_ok());
·  assert_eq!(caso.ponto, zylos_decisor::Ponto::Roteador);
· assert_eq!(caso.opcoes.len(), 2);· assert!(caso
·  .opcoes
·  .iter()
·  .any(|o| o.id == "sombra-a/m" && o.descricao.contains("custo desconhecido")));
· assert!(caso
·.opcoes
· .iter()
· .any(|o| o.id == "sombra-b/m" && o.descricao.contains("latência desconhecida")));
·  assert_eq!(caso.escolha_da_regra(), "sombra-a/m");
· }
·
· #[test]
· fn recompensa_sem_historico_segue_a_ordem() {
¦ >>>TROCAR

— claude-sonnet-5-5 via GhostCLI · entrada 21393 / saída 2688 tokens