¦ === BUSCAR/TROCAR crates/zylos-live-comm/src/triage.rs ===
¦ use chrono::{DateTime, Utc};
¦ use serde::{Deserialize, Serialize};
¦ use std::collections::HashMap;
===
¦ use chrono::{DateTime, Utc};
¦ use serde::{Deserialize, Serialize};
¦ use std::collections::HashMap;
¦ use std::sync::atomic::{AtomicU64, Ordering};
¦¦ use zylos_decisor::{Caso, Opcao, Ponto};
¦ 
¦ static CONTADOR_SOMBRA: AtomicU64 = AtomicU64::new(0);
¦ 
¦ /// Monta o caso de sombra para a etapa 2 (modelo) da triagem.
¦ ///
¦ /// As opções são as variantes de [`TriageVerdict`] (id = `to_db()`),¦ /// e o estado resume assunto, remetente, rótulos, iniciador e o
¦ /// começo do corpo (≤ 800 caracteres), já mascarado antes de sair
¦ /// da máquina. O id é o id do item, ou um contador quando ele é
¦ /// vazio.
¦ fn caso_para_sombra(input: &TriageInput, verdict: &TriageVerdict) -> Caso {
¦ let id = if input.id.is_empty() {
¦ format!(
¦ "{}-{}",
¦  Ponto::TriagemMensagens.rotulo(),
¦ CONTADOR_SOMBRA.fetch_add(1, Ordering::Relaxed)
¦ )
¦ } else {
¦  input.id.clone()
¦  };
¦ let inicio_corpo: String = input.body.chars().take(800).collect();
¦ let estado = format!(¦  "Assunto: {}\nRemetente: {}\nRótulos: {:?}\nIniciador: {} ({})\n\nCorpo (início):\n{}",
¦  input.subject,
¦  input.sender,
¦ input.labels,
¦ input.initiator.label(),
¦ input.initiator.detail(),
¦ inicio_corpo
¦ );
¦ let estado: String = estado.chars().take(2000).collect();
¦  Caso {
¦ id,
¦ ponto: Ponto::TriagemMensagens,
¦  estado,
¦ opcoes: vec![
¦ Opcao {
¦  id: TriageVerdict::CanWait.to_db(),
¦  descricao: "Pode esperar: seguro adiar, sem atenção imediata".to_string(),
¦  },
¦ Opcao {
¦ id: TriageVerdict::NeedsYou.to_db(),
¦    descricao: "Precisa de você: requer decisão ou atenção humana".to_string(),
¦  },
¦ Opcao {
¦ id: TriageVerdict::AutoHandle(String::new()).to_db(),
¦  descricao: "Tratar automaticamente: ação automática (arquivar, rotular etc.)".to_string(),
¦ },
¦ Opcao {
¦  id: TriageVerdict::Escalate(String::new()).to_db(),
¦  descricao: "Escalar: encaminhar para uma pessoa ou equipe específica".to_string(),
¦ },
¦  ],
¦ }
¦ }
>>>TROCAR
¦ === BUSCAR/TROCAR crates/zylos-live-comm/src/triage.rs ===
¦ let (verdict, confidence, reasoning) = model.classify(input)?;
¦ 
¦ let decision = TriageDecision {
===
¦ let (verdict, confidence, reasoning) = model.classify(input)?;
¦ 
¦ if zylos_decisor::sombra::ativa() {
¦ let caso = caso_para_sombra(input, &verdict);
¦  zylos_decisor::sombra::observar(caso, &verdict.to_db());
¦ }
¦ 
¦ let decision = TriageDecision {
>>>TROCAR
¦ === BUSCAR/TROCAR crates/zylos-live-comm/src/triage.rs ===
¦ #[test]
¦ fn test_notification_rule() {
===
¦ #[test]
¦ fn test_caso_para_sombra_valido() {
¦ let input = make_input("s1", "Assunto de teste", "remetente@co.com", &["inbox"]);
¦ let caso = caso_para_sombra(&input, &TriageVerdict::NeedsYou);
¦   assert!(caso.validar().is_ok());
¦  assert_eq!(caso.ponto, Ponto::TriagemMensagens);
¦  assert_eq!(caso.id, "s1");
¦ assert!(caso.estado.contains("Assunto de teste"));
¦ assert!(caso.estado.contains("remetente@co.com"));
¦ assert!(caso.estado.contains("inbox"));¦ assert!(caso
¦ .opcoes
¦ .iter()
¦   .any(|opcao| opcao.id == TriageVerdict::NeedsYou.to_db()));
¦ }
¦ 
¦ #[test]
¦ fn test_notification_rule() {
>>>TROCAR

— gpt-6-astra via GhostCLI · entrada 13144 / saída 1054 tokens