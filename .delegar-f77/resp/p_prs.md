¦ === BUSCAR/TROCAR crates/zylos-prs/src/triagem.rs ===
¦ <<<BUSCAR
¦ use crate::ciclo::Config;
¦ use crate::estado::Estado;
¦ use crate::forja::Forja;
¦ use crate::modelo::{Check, EstadoCheck, Pr};
¦ use serde::Serialize;
¦ ===
¦ use std::sync::atomic::{AtomicU64, Ordering};
¦ 
¦ use crate::ciclo::Config;
¦ use crate::estado::Estado;
¦ use crate::forja::Forja;
¦ use crate::modelo::{Check, EstadoCheck, Pr};
¦ use serde::Serialize;
¦ use zylos_decisor::sombra;
¦ use zylos_decisor::{Caso, Opcao, Ponto};
¦ >>>TROCAR
¦ === BUSCAR/TROCAR crates/zylos-prs/src/triagem.rs ===
¦ <<<BUSCAR
¦ /// Classifica um PR. Check cancelado não é falha.
¦ pub fn classificar(s: &Situacao) -> Precisa {
¦ let algum = |e: &[EstadoCheck]| s.checks.iter().any(|c| e.contains(&c.estado));
¦ if s.pr.rascunho {
¦ Precisa::Rascunho
¦ } else if algum(&[EstadoCheck::Vermelho, EstadoCheck::TempoEsgotado]) {
¦ Precisa::CiVermelho¦ } else if s.conflito {
¦  Precisa::Conflito
¦ } else if algum(&[EstadoCheck::Rodando]) {
¦ Precisa::CiRodando
¦ } else if s.revisao_pendente {
¦ Precisa::RevisaoPendente
¦  } else if!s.tem_sim {
¦ Precisa::EsperandoSim
¦ } else {
¦ Precisa::ProntoParaFila¦ }
¦ }
¦ ===
¦ /// Classifica um PR. Check cancelado não é falha.
¦ pub fn classificar(s: &Situacao) -> Precisa {
¦ let algum = |e: &[EstadoCheck]| s.checks.iter().any(|c| e.contains(&c.estado));
¦ let resultado = if s.pr.rascunho {
¦ Precisa::Rascunho
¦ } else if algum(&[EstadoCheck::Vermelho, EstadoCheck::TempoEsgotado]) {
¦ Precisa::CiVermelho
¦ } else if s.conflito {
¦ Precisa::Conflito
¦ } else if algum(&[EstadoCheck::Rodando]) {
¦ Precisa::CiRodando
¦ } else if s.revisao_pendente {
¦ Precisa::RevisaoPendente
¦ } else if!s.tem_sim {
¦ Precisa::EsperandoSim
¦ } else {
¦  Precisa::ProntoParaFila
¦ };
¦ if sombra::ativa() {
¦   sombra::observar(caso_para_sombra(s, resultado), resultado.nome());
¦ }¦ resultado
¦ }
¦ ¦ /// Contador de casos de sombra sem identificador próprio.
¦ static CONTADOR_SOMBRA: AtomicU64 = AtomicU64::new(0);
¦ 
¦ /// Monta o caso de sombra da triagem de um PR, sem mudar a decisão.
¦ fn caso_para_sombra(s: &Situacao, escolha: Precisa) -> Caso {
¦  let mut checks = Vec::with_capacity(s.checks.len());
¦ for c in &s.checks {
¦   checks.push(format!("{}={:?}", c.nome, c.estado));
¦ }
¦ let estado = format!(
¦ "PR #{}; rascunho={}; conflito={}; revisao_pendente={}; tem_sim={}; checks=[{}]",¦ s.pr.numero,¦ s.pr.rascunho,¦ s.conflito,
¦ s.revisao_pendente,
¦  s.tem_sim,
¦  checks.join(", ")
¦ );
¦ let estado: String = estado.chars().take(2000).collect();
¦ let id = format!("triagem_prs-{}", s.pr.numero);
¦ let _ = &CONTADOR_SOMBRA;
¦ Caso {
¦ id,
¦ ponto: Ponto::TriagemPrs,
¦ estado,
¦  opcoes: vec![
¦ Opcao {
¦    id: "ci_vermelho".to_string(),
¦ descricao: "CI vermelho".to_string(),
¦ },
¦ Opcao {
¦ id: "conflito".to_string(),
¦  descricao: "Conflito".to_string(),
¦ },
¦ Opcao {
¦ id: "revisao_pendente".to_string(),
¦  descricao: "Revisão pendente".to_string(),
¦  },
¦ Opcao {
¦  id: "esperando_sim".to_string(),
¦  descricao: "Esperando o sim".to_string(),
¦ },
¦ Opcao {
¦  id: "ci_rodando".to_string(),
¦ descricao: "CI rodando".to_string(),
¦ },
¦ Opcao {
¦  id: "pronto_para_fila".to_string(),
¦  descricao: "Pronto para a fila".to_string(),
¦ },
¦ Opcao {
¦ id: "rascunho".to_string(),
¦ descricao: "Rascunho".to_string(),
¦  },
¦  ],
¦ }
¦ }
¦ >>>TROCAR
¦ === BUSCAR/TROCAR crates/zylos-prs/src/triagem.rs ===
¦ <<<BUSCAR
¦ #[test]
¦ fn chave_do_resumo_diario_nao_repete_no_mesmo_dia() {
¦ ===
¦ #[test]
¦  fn caso_para_sombra_e_valido_e_tem_a_escolha_entre_as_opcoes() {
¦  let s = situacao(pr(42, "exemplo", "2026-12-14"));
¦ let caso = caso_para_sombra(&s, Precisa::ProntoParaFila);
¦   assert!(caso.validar().is_ok());
¦ assert_eq!(caso.ponto, Ponto::TriagemPrs);
¦  assert!(caso.opcoes.iter().any(|o| o.id == "pronto_para_fila"));
¦ assert!(caso.opcoes.iter().any(|o| o.id == "rascunho"));
¦ assert!(caso.estado.chars().count() <= 2000);
¦ }
¦ ¦ #[test]
¦ fn chave_do_resumo_diario_nao_repete_no_mesmo_dia() {
¦ >>>TROCAR

— gpt-6-astra via GhostCLI · entrada 8327 / saída 1441 tokens