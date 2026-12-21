=== ARQUIVO crates/zylos-decisor/src/lib.rs ===
¦ //! Núcleo do decisor do zylos-next.
¦ //!
¦ //! Um decisor não escreve texto livre: recebe um [`Caso`] com opções fixas e
¦ //! devolve uma [`Distribuicao`] de probabilidades sobre essas opções.
¦ //! Neste passo só existem os tipos e a trait; ainda não há rede.
¦ 
¦ useasync_trait::async_trait;
¦ use serde::{Deserialize, Serialize};
¦ use std::fmt;
¦ 
¦ pub mod chat;
¦ pub mod portao;
¦ pub mod registro;
¦ pub mod sombra;
¦ 
¦ /// Máximo de caracteres aceitos no campo `estado` de um [`Caso`].
¦ pub const LIMITE_ESTADO: usize = 8000;
¦ 
¦ /// Ponto de decisão do sistema.
¦ #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
¦ #[serde(rename_all = "snake_case")]
¦ pub enum Ponto {
¦ /// Roteador de mensagens.
¦ Roteador,
¦ /// Juiz de qualidade.
¦ Juiz,
¦ /// Injeção de contexto.
¦ Injecao,
¦ /// Triagem de mensagens.
¦ TriagemMensagens,
¦ /// Triagem de pull requests.
¦  TriagemPrs,
¦ /// Avaliação de risco de comando.
¦ RiscoComando,
¦ }
¦ 
¦ impl Ponto {
¦ /// Rótulo legível do ponto.
¦ pub fn rotulo(&self) -> &'static str {
¦ match self {
¦ Self::Roteador => "roteador",
¦ Self::Juiz => "juiz",
¦  Self::Injecao => "injecao",
¦ Self::TriagemMensagens => "triagem_mensagens",
¦ Self::TriagemPrs => "triagem_prs",
¦  Self::RiscoComando => "risco_comando",
¦  }
¦ }
¦ 
¦ /// Indica se o decisor pode decidir sozinho neste ponto.
¦ ///
¦ /// `false` para Juiz, Injecao e RiscoComando: ali o decisor só soma
¦ /// opinião, nunca decide sozinho.
¦ pub fn pode_mandar(&self) -> bool {
¦ !matches!(self, Self::Juiz | Self::Injecao | Self::RiscoComando)
¦ }
¦ }
¦ 
¦ /// Uma opção fixa oferecida a um [`Caso`].
¦ #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
¦ pub struct Opcao {
¦ /// Identificador único da opção.
¦ pub id: String,¦  /// Descrição legível da opção.
¦ pub descricao: String,¦ }
¦ 
¦ /// Um caso de decisão: um ponto, um estado e as opções fixas.
¦ #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
¦ pub struct Caso {
¦ /// Identificador do caso.
¦ pub id: String,
¦ /// Ponto de decisão.
¦  pub ponto: Ponto,
¦ /// Estado textual apresentado ao decisor.
¦ pub estado: String,
¦ /// Opções fixas entre as quais o decisor escolhe.
¦ pub opcoes: Vec<Opcao>,
¦ }
¦ 
¦ impl Caso {
¦ /// Valida o caso: pelo menos 2 opções, ids não vazios e sem repetir,
¦ /// e estado com no máximo [`LIMITE_ESTADO`] caracteres.
¦ pub fn validar(&self) -> Result<(), ErroDecisor> {
¦ if self.opcoes.len() < 2 {
¦ return Err(ErroDecisor::CasoInvalido(format!(
¦  "pelo menos 2 opções são necessárias, recebido {}",
¦  self.opcoes.len()
¦  )));
¦ }
¦ let mut vistos: Vec<&str> = Vec::with_capacity(self.opcoes.len());
¦ for opcao in &self.opcoes {
¦ if opcao.id.is_empty() {
¦ return Err(ErroDecisor::CasoInvalido(
¦   "id de opção não pode ser vazio".to_string(),¦ ));
¦ }
¦  if vistos.contains(&opcao.id.as_str()) {
¦ return Err(ErroDecisor::CasoInvalido(format!(
¦  "id de opção repetido: {}",
¦  opcao.id
¦ )));
¦ }
¦ vistos.push(opcao.id.as_str());
¦ }
¦ if self.estado.chars().count() > LIMITE_ESTADO {
¦ return Err(ErroDecisor::CasoInvalido(format!(
¦  "estado excede {} caracteres",
¦  self.estado.chars().count()
¦  )));
¦ }
¦  Ok(())
¦ }
¦ }
¦ 
¦ /// Distribuição de probabilidades sobre as opções de um [`Caso`].
¦ ///
¦ /// Invariante: as entradas estão na ordem das opções do caso e as
¦ /// probabilidades somam 1.
¦ #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
¦ pub struct Distribuicao(Vec<(String, f64)>);
¦ 
¦ impl Distribuicao {
¦ /// Constrói uma distribuição a partir de pares `(id, probabilidade)`.
¦  ///
¦ /// Rejeita NaN, infinito, valores negativos, ids fora das opções e
¦  /// soma zero. Opções ausentes valem 0. Normaliza para somar 1 e
¦ /// guarda na ordem de `opcoes`.
¦ pub fn nova(pares: Vec<(String, f64)>, opcoes: &[Opcao]) -> Result<Self, ErroDecisor> {
¦ let mut soma = 0.0_f64;
¦ let mut vistos: Vec<&str> = Vec::with_capacity(pares.len());¦  for (id, prob) in &pares {
¦ if vistos.contains(&id.as_str()) {
¦ return Err(ErroDecisor::RespostaInvalida(format!(
¦  "id de opção repetido: {id}"
¦ )));
¦ }
¦ vistos.push(id.as_str());
¦ if prob.is_nan() {
¦ return Err(ErroDecisor::RespostaInvalida(format!(
¦   "probabilidade NaN para a opção {id}"
¦ )));
¦ }
¦ if prob.is_infinite() {
¦ return Err(ErroDecisor::RespostaInvalida(format!(
¦ "probabilidade infinita para a opção {id}"
¦ )));
¦ }
¦  if *prob < 0.0 {
¦ return Err(ErroDecisor::RespostaInvalida(format!(
¦ "probabilidade negativa para a opção {id}: {prob}"
¦ )));
¦ }
¦ if !opcoes.iter().any(|opcao| opcao.id == *id) {
¦ return Err(ErroDecisor::RespostaInvalida(format!(
¦   "opção desconhecida: {id}"
¦ )));
¦  }
¦ soma += *prob;
¦ }
¦ if soma == 0.0 {
¦ return Err(ErroDecisor::RespostaInvalida(¦  "soma das probabilidades é zero".to_string(),
¦ ));
¦ }
¦  let mut normalizada = Vec::with_capacity(opcoes.len());
¦ for opcao in opcoes {
¦ let prob = pares
¦  .iter()
¦    .find(|(id, _)| id == &opcao.id)
¦  .map(|(_, p)| *p)
¦  .unwrap_or(0.0);
¦ normalizada.push((opcao.id.clone(), prob / soma));
¦ }
¦  Ok(Self(normalizada))¦ }
¦ 
¦  /// Id da opção com maior probabilidade; em empate, a primeira.
¦ pub fn escolha(&self) -> &str {
¦ let mut melhor: Option<&(String, f64)> = None;
¦  for entrada in &self.0 {
¦ match melhor {
¦ None => melhor = Some(entrada),
¦   Some(atual) if entrada.1 > atual.1 => melhor = Some(entrada),
¦ _ => {}
¦ }
¦ }
¦ match melhor {
¦  Some((id, _)) => id.as_str(),
¦  None => "",
¦ }
¦ }
¦ 
¦ /// Probabilidade de uma opção; 0 se o id não estiver presente.
¦ pub fn prob(&self, id: &str) -> f64 {
¦ self.0
¦ .iter()
¦  .find(|(opcao_id, _)| opcao_id == id)
¦  .map(|(_, prob)| *prob)
¦  .unwrap_or(0.0)
¦  }
¦ 
¦ /// Pares `(id, probabilidade)` na ordem das opções.
¦ pub fn pares(&self) -> &[(String, f64)] {
¦  &self.0
¦ }
¦ }
¦ ¦ /// Erros do decisor.
¦ #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
¦ pub enum ErroDecisor {
¦ /// O caso é inválido.
¦ CasoInvalido(String),¦ /// A resposta do decisor é inválida.
¦ RespostaInvalida(String),
¦ /// O decisor está indisponível.
¦  Indisponivel(String),
¦ }
¦ 
¦ impl fmt::Display for ErroDecisor {
¦ fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
¦ match self {
¦  Self::CasoInvalido(msg) => write!(f, "caso inválido: {msg}"),
¦ Self::RespostaInvalida(msg) => write!(f, "resposta inválida: {msg}"),
¦ Self::Indisponivel(msg) => write!(f, "decisor indisponível: {msg}"),
¦ }
¦ }
¦ }
¦ 
¦ impl std::error::Error for ErroDecisor {}
¦ 
¦ /// Um decisor: escolhe entre opções fixas e devolve probabilidades.
¦ #[async_trait]
¦ pub trait Decisor: Send + Sync {
¦ /// Nome do decisor.
¦  fn nome(&self) -> &str;
¦ 
¦ /// Decide o caso, devolvendo uma distribuição sobre suas opções.
¦ async fn decidir(&self, caso: &Caso) -> Result<Distribuicao, ErroDecisor>;
¦ }
¦ 
¦ /// Modo de operação do decisor.
¦ ///
¦ /// Ainda não existe modo "manda": trocar uma regra só depois do portão
¦ /// (77.4).
¦ #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
¦ #[serde(rename_all = "snake_case")]¦ pub enum Modo {
¦ /// Desligado.
¦ #[default]
¦ Desligado,
¦  /// Sombra: registra o que decidiria, sem aplicar.
¦  Sombra,
¦ }
¦ 
¦ impl Modo {
¦ /// Converte texto em modo, sem diferenciar maiúsculas.¦  ///
¦ /// Aceita "desligado", "off" e "0" para [`Modo::Desligado`], e
¦ /// "sombra" para [`Modo::Sombra`].
¦  pub fn de_texto(texto: &str) -> Option<Self> {
¦ match texto.to_ascii_lowercase().as_str() {
¦ "desligado" | "off" | "0" => Some(Self::Desligado),
¦ "sombra" => Some(Self::Sombra),
¦ _ => None,
¦  }
¦ }
¦ }
=== ARQUIVO crates/zylos-decisor/src/portao.rs ===
¦ //! Portão de decisão: compara o decisor com a regra de hoje, por ponto.
¦ //!
¦ //! Só entram exemplos com sombra. O veredito decide se a regra pode ser
¦ //! trocada pelo decisor, se fica só como opinião ou se ainda faltam dados.
¦ ¦ use crate::registro::Exemplo;
¦ use crate::{Distribuicao, Ponto};
¦ use serde::Serialize;
¦ ¦ /// Limite inferior de uma faixa de confiança do ECE.
¦ const FAIXAS_ECE: usize = 10;
¦ ¦ /// Regras do portão: quantos casos, margem de acerto e piora por opção.
¦ #[derive(Debug, Clone, PartialEq, Serialize)]
¦ pub struct Regras {
¦ /// Mínimo de casos com sombra para julgar um ponto.
¦ pub minimo_casos: usize,
¦ /// Margem de acerto que o decisor precisa superar a regra.
¦ pub margem_acerto: f64,
¦ /// Piora máxima de acerto permitida por opção.¦ pub piora_max_por_opcao: f64,
¦ }
¦ 
¦ impl Default for Regras {
¦ fn default() -> Self {
¦ Self {
¦  minimo_casos: 200,
¦   margem_acerto: 0.02,
¦  piora_max_por_opcao: 0.0,
¦  }
¦  }
¦ }
¦ ¦ /// Placar de um ponto: acertos, Brier e ECE da regra e do decisor.
¦ #[derive(Debug, Clone, PartialEq, Serialize)]
¦ pub struct Placar {
¦ /// Ponto avaliado.
¦ pub ponto: Ponto,
¦ /// Número de casos com sombra.
¦ pub casos: usize,
¦ /// Fração de acertos da regra.
¦ pub acerto_regra: f64,
¦ /// Fração de acertos do decisor.
¦  pub acerto_decisor: f64,
¦ /// Brier médio do decisor.
¦ pub brier_decisor: f64,
¦ /// Brier médio da regra.
¦  pub brier_regra: f64,
¦ /// ECE do decisor.
¦ pub ece_decisor: f64,
¦ /// Por opção: `(opção certa, acerto da regra, acerto do decisor)`.
¦ pub por_opcao: Vec<(String, f64, f64)>,
¦ }
¦ 
¦ /// Veredito do portão para um ponto.
¦ #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]¦ pub enum Veredito {
¦ /// Ainda faltam dados para julgar.
¦ PoucosDados,
¦ /// Manter a regra atual.
¦ Manter,
¦ /// Pode trocar para o decisor.
¦ Trocar,¦ /// Só opinião: o decisor não manda neste ponto.
¦  SoOpiniao,
¦ }
¦ ¦ /// Ordem estável dos pontos, na ordem do enum [`Ponto`].¦ fn ordem_ponto(ponto: Ponto) -> usize {
¦ match ponto {
¦  Ponto::Roteador => 0,
¦ Ponto::Juiz => 1,
¦ Ponto::Injecao => 2,
¦  Ponto::TriagemMensagens => 3,
¦  Ponto::TriagemPrs => 4,
¦   Ponto::RiscoComando => 5,
¦  }
¦ }
¦ 
¦ /// Calcula os placares, agrupando os exemplos por ponto.
¦ ///
¦ /// Só entram exemplos com `sombra` `Some`. Os placares saem na ordem
¦ /// estável do enum [`Ponto`].
¦ pub fn placares(exemplos: &[Exemplo]) -> Vec<Placar> {
¦ let mut grupos: Vec<(Ponto, Vec<&Exemplo>)> = Vec::new();
¦ for exemplo in exemplos {
¦  let Some(sombra) = &exemplo.sombra else {
¦  continue;
¦ };
¦  let Some(grupo) = grupos.iter_mut().find(|(ponto, _)| *ponto == exemplo.caso.ponto) else {
¦   grupos.push((exemplo.caso.ponto, Vec::new()));
¦  grupos.last_mut().unwrap().1.push(exemplo);
¦  continue;
¦ };
¦ grupo.1.push(exemplo);
¦ }
¦ let mut placares: Vec<Placar> = grupos
¦ .into_iter()
¦ .map(|(ponto, exemplos)| placar(ponto, &exemplos))¦ .collect();
¦ placares.sort_by_key(|placar| ordem_ponto(placar.ponto));
¦  placares
¦ }
¦ 
¦ /// Monta o placar de um ponto a partir dos exemplos com sombra.
¦ fn placar(ponto: Ponto, exemplos: &[&Exemplo]) -> Placar {
¦ let mut acertos_regra = 0usize;
¦ let mut acertos_decisor = 0usize;
¦ let mut soma_brier_decisor = 0.0_f64;
¦ let mut soma_brier_regra = 0.0_f64;¦  let mut por_opcao: Vec<(String, usize, usize, usize)> = Vec::new();
¦ let mut faixas: Vec<(usize, usize, f64)> = vec![(0, 0, 0.0); FAIXAS_ECE];
¦ for exemplo in exemplos {
¦  let sombra = match &exemplo.sombra {
¦ Some(sombra) => sombra,
¦  None => continue,
¦ };
¦  let acerto_regra = exemplo.escolha_da_regra == exemplo.opcao_certa;
¦ let acerto_decisor = sombra.escolha() == exemplo.opcao_certa;
¦ if acerto_regra {
¦  acertos_regra += 1;
¦ }
¦ if acerto_decisor {
¦ acertos_decisor += 1;
¦ }
¦ soma_brier_decisor += brier(sombra, &exemplo.opcao_certa);
¦ soma_brier_regra += brier_regra(&exemplo.escolha_da_regra, &exemplo.opcao_certa);¦ let entrada = por_opcao¦ .iter_mut()
¦   .find(|(opcao, _, _, _)| opcao == &exemplo.opcao_certa)
¦  .map(|entrada| entrada);¦ match entrada {
¦ Some(entrada) => {
¦  entrada.1 += 1;
¦ if acerto_regra {
¦ entrada.2 += 1;
¦ }
¦ if acerto_decisor {
¦ entrada.3 += 1;
¦ }
¦ }
¦  None => {
¦  por_opcao.push((
¦  exemplo.opcao_certa.clone(),
¦  1,
¦  if acerto_regra { 1 } else { 0 },
¦ if acerto_decisor { 1 } else { 0 },
¦ ));
¦ }
¦  }
¦ let confianca = sombra.escolha_confiante();
¦   let faixa = (confianca * FAIXAS_ECE as f64).floor() as usize;
¦  let faixa = faixa.min(FAIXAS_ECE - 1);
¦  faixas[faixa].0 += 1;
¦ if acerto_decisor {
¦   faixas[faixa].1 += 1;
¦ }
¦  faixas[faixa].2 += confianca;
¦ }
¦ let casos = exemplos.len();
¦ let acerto_regra = if casos == 0 {
¦ 0.0
¦ } else {
¦  acertos_regra as f64 / casos as f64
¦ };
¦ let acerto_decisor = if casos == 0 {
¦ 0.0
¦ } else {
¦ acertos_decisor as f64 / casos as f64
¦ };
¦ let brier_decisor = if casos == 0 {
¦ 0.0
¦ } else {
¦ soma_brier_decisor / casos as f64
¦ };
¦ let brier_regra = if casos == 0 {
¦ 0.0
¦ } else {
¦ soma_brier_regra / casos as f64
¦ };
¦ let ece_decisor = ece(&faixas, casos);
¦ let por_opcao = por_opcao
¦ .into_iter()
¦  .map(|(opcao, total, acertos_regra, acertos_decisor)| {
¦  (
¦ opcao,
¦  if total == 0 {
¦ 0.0
¦ } else {
¦ acertos_regra as f64 / total as f64
¦ },
¦  if total == 0 {
¦  0.0
¦ } else {
¦  acertos_decisor as f64 / total as f64
¦ },
¦  )
¦ })
¦  .collect();
¦ Placar {
¦ ponto,
¦ casos,
¦  acerto_regra,
¦ acerto_decisor,
¦  brier_decisor,
¦ brier_regra,
¦ ece_decisor,
¦  por_opcao,
¦ }
¦ }
¦ ¦ /// Brier multiclasse de uma distribuição contra a opção certa.
¦ fn brier(distribuicao: &Distribuicao, opcao_certa: &str) -> f64 {
¦ let mut soma = 0.0_f64;¦ for (id, prob) in distribuicao.pares() {
¦ let alvo = if id == opcao_certa { 1.0 } else { 0.0 };
¦   soma += (prob - alvo) * (prob - alvo);
¦ }
¦ soma
¦ }
¦ ¦ /// Brier da regra: 1 na opção escolhida e 0 nas demais.
¦ fn brier_regra(escolha: &str, opcao_certa: &str) -> f64 {
¦ if escolha == opcao_certa {
¦ 0.0
¦  } else {
¦   2.0
¦ }
¦ }
¦ ¦ /// ECE com 10 faixas pela confiança máxima do decisor.
¦ fn ece(faixas: &[(usize, usize, f64)], casos: usize) -> f64 {
¦ if casos == 0 {
¦ return 0.0;
¦  }
¦ let mut erro = 0.0_f64;
¦  for (total, acertos, soma_confianca) in faixas {
¦ if *total == 0 {
¦ continue;
¦ }
¦  let confianca_media = soma_confianca / *total as f64;
¦ let acerto = *acertos as f64 / *total as f64;
¦ erro += (confianca_media - acerto).abs() * *total as f64 / casos as f64;
¦ }
¦ erro
¦ }
¦ 
¦ /// Decide o veredito de um placar segundo as regras do portão.
¦ pub fn veredito(p: &Placar, r: &Regras) -> Veredito {
¦ if p.casos < r.minimo_casos {
¦  return Veredito::PoucosDados;
¦ }
¦ let acerto_ok = p.acerto_decisor >= p.acerto_regra + r.margem_acerto;
¦ let brier_ok = p.brier_decisor <= p.brier_regra;
¦ let piora_ok = p.por_opcao.iter().all(|(_, acerto_regra, acerto_decisor)| {
¦ acerto_decisor >= acerto_regra - r.piora_max_por_opcao
¦ });
¦ if acerto_ok && brier_ok && piora_ok {
¦ if p.ponto.pode_mandar() {
¦  Veredito::Trocar
¦ } else {
¦  Veredito::SoOpiniao
¦ }
¦ } else {
¦  Veredito::Manter
¦ }
¦ }
¦ ¦ /// Texto simples em português, uma linha por ponto.
¦ pub fn relatorio(placares: &[Placar], r: &Regras) -> String {
¦ let mut linhas = Vec::new();
¦ for placar in placares {
¦  let veredito = veredito(placar, r);
¦ let texto = match veredito {
¦  Veredito::PoucosDados => "poucos dados",
¦  Veredito::Manter => "manter a regra",
¦  Veredito::Trocar => "pode trocar",
¦  Veredito::SoOpiniao => "só opinião (segurança)",
¦ };
¦  linhas.push(format!(
¦  "{}: {} casos, acerto regra {:.1}%, decisor {:.1}%, brier regra {:.3}, decisor {:.3}, ece {:.3} -> {}",
¦   placar.ponto.rotulo(),
¦  placar.casos,
¦ placar.acerto_regra * 100.0,
¦  placar.acerto_decisor * 100.0,
¦  placar.brier_regra,
¦ placar.brier_decisor,
¦   placar.ece_decisor,
¦  texto
¦ ));
¦ }
¦  linhas.join("\n")¦ }
¦ 
¦ #[cfg(test)]
¦ mod testes {
¦ use super::*;
¦ use crate::registro::Exemplo;
¦ use crate::{Caso, Distribuicao, Opcao};
¦ 
¦ fn opcoes() -> Vec<Opcao> {
¦  vec![
¦ Opcao {
¦  id: "a".to_string(),
¦  descricao: "opção a".to_string(),
¦ },
¦ Opcao {
¦ id: "b".to_string(),
¦  descricao: "opção b".to_string(),
¦  },
¦  ]
¦ }
¦ ¦ fn exemplo(ponto: Ponto, regra: &str, decisor: &str, certa: &str) -> Exemplo {
¦ let caso = Caso {
¦ id: "caso".to_string(),
¦ ponto,¦ estado: "estado".to_string(),
¦  opcoes: opcoes(),
¦ };
¦  let sombra = Distribuicao::nova(
¦ vec![
¦  ("a".to_string(), if decisor == "a" { 0.9 } else { 0.1 }),
¦ ("b".to_string(), if decisor == "b" { 0.9 } else { 0.1 }),
¦   ],
¦  &opcoes(),
¦  )
¦ .unwrap();
¦ Exemplo {
¦ caso,
¦  escolha_da_regra: regra.to_string(),
¦ sombra: Some(sombra),
¦ opcao_certa: certa.to_string(),
¦  fonte: "teste".to_string(),
¦  }
¦ }
¦ 
¦ fn regras() -> Regras {
¦ Regras {
¦  minimo_casos: 2,
¦   margem_acerto: 0.0,
¦ piora_max_por_opcao: 0.0,
¦ }
¦  }
¦ ¦ #[test]
¦ fn decisor_ganha_troca() {
¦ let exemplos = vec![
¦  exemplo(Ponto::Roteador, "a", "a", "a"),
¦ exemplo(Ponto::Roteador, "b", "a", "a"),
¦ ];
¦ let placares = placares(&exemplos);
¦  assert_eq!(placares.len(), 1);
¦  assert_eq!(veredito(&placares[0], &regras()), Veredito::Trocar);
¦ }
¦ ¦ #[test]
¦ fn empate_mantem() {
¦ let exemplos = vec![
¦ exemplo(Ponto::Roteador, "a", "a", "a"),
¦ exemplo(Ponto::Roteador, "b", "b", "b"),
¦ ];
¦ let placares = placares(&exemplos);
¦ assert_eq!(veredito(&placares[0], &regras()), Veredito::Manter);
¦ }
¦ 
¦ #[test]¦ fn ponto_de_seguranca_so_opiniao() {
¦ let exemplos = vec![
¦   exemplo(Ponto::Juiz, "a", "a", "a"),
¦  exemplo(Ponto::Juiz, "b", "a", "a"),
¦ ];
¦ let placares = placares(&exemplos);
¦  assert_eq!(placares[0].ponto, Ponto::Juiz);
¦ assert_eq!(veredito(&placares[0], &regras()), Veredito::SoOpiniao);
¦ }
¦ ¦ #[test]¦ fn poucos_casos() {
¦ let exemplos = vec![exemplo(Ponto::Roteador, "a", "a", "a")];
¦ let placares = placares(&exemplos);
¦ assert_eq!(veredito(&placares[0], &regras()), Veredito::PoucosDados);
¦ }
¦ 
¦  #[test]
¦ fn piora_numa_opcao_mantem() {
¦ let exemplos = vec![
¦ exemplo(Ponto::Roteador, "a", "a", "a"),
¦  exemplo(Ponto::Roteador, "b", "a", "b"),
¦ ];
¦ let placares = placares(&exemplos);
¦ assert_eq!(veredito(&placares[0], &regras()), Veredito::Manter);
¦ }
¦ ¦ #[test]
¦ fn brier_regra_perfeita_zero() {
¦  let exemplos = vec![
¦ exemplo(Ponto::Roteador, "a", "a", "a"),
¦  exemplo(Ponto::Roteador, "b", "b", "b"),
¦ ];
¦ let placares = placares(&exemplos);
¦ assert_eq!(placares[0].brier_regra, 0.0);
¦ }
¦ 
¦ #[test]
¦  fn ece_calibrado_quase_zero() {
¦  let mut exemplos = Vec::new();
¦ for _ in 0..10 {
¦  exemplos.push(exemplo(Ponto::Roteador, "a", "a", "a"));
¦ }
¦ let placares = placares(&exemplos);
¦ assert!(placares[0].ece_decisor < 0.2);
¦ }
¦ }


— claude-sonnet-5-5 via GhostCLI · entrada 3630 / saída 6640 tokens
