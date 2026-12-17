<!-- modelo: gpt-6-astra -->
¦ #[cfg(test)]
¦ mod testes {
¦ use super::*;
¦
¦ fn quase(obtido: Option<f64>, esperado: f64) {
¦ let valor = obtido.unwrap_or(f64::NAN);
¦ assert!((valor - esperado).abs() < 1e-9, "esperado {esperado}, veio {obtido:?}");
¦  }
¦
¦ #[test]
¦  fn tres_pedacos_com_linha_cortada_e_usage() {
¦ let mut leitor = Leitor::novo();
¦  leitor.alimentar("data: {\"choices\":[{\"delta\":{\"content\":\"Olá\"}}]}\n", 100.0);
¦ leitor.alimentar("data: {\"choices\":[{\"delta\":{\"cont", 140.0);
¦   leitor.alimentar(¦   "ent\":\" mundo\"}]}\ndata: [DONE]\n\ndata: {\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":5}}\n",
¦ 300.0,
¦ );
¦ let t = leitor.terminar(300.0);
¦  assert_eq!(t.texto, "Olá mundo");
¦  assert_eq!(t.raciocinio, "");
¦  assert_eq!(t.ttft_ms, Some(100.0));
¦  assert_eq!(t.total_ms, 300.0);
¦ assert_eq!(t.tokens_entrada, Some(7));
¦ assert_eq!(t.tokens_saida, Some(5));
¦  assert_eq!(t.prefill_ms, Some(100.0));
¦ assert_eq!(t.geracao_ms, Some(200.0));
¦ quase(t.prefill_tok_s(), 70.0);
¦  quase(t.geracao_tok_s(), 25.0);
¦  }
¦
¦ #[test]
¦  fn timings_do_llama_cpp_manda() {
¦ let mut leitor = Leitor::novo();
¦  leitor.alimentar("data: {\"choices\":[{\"delta\":{\"content\":\"oi\"}}]}\n", 50.0);
¦  leitor.alimentar(
¦ "data: {\"timings\":{\"prompt_n\":12,\"prompt_ms\":240.0,\"predicted_n\":6,\"predicted_ms\":300.0},\"usage\":{\"prompt_tokens\":99,\"completion_tokens\":99}}\n",
¦   400.0,
¦ );
¦ let t = leitor.terminar(400.0);
¦  assert_eq!(t.texto, "oi");
¦  assert_eq!(t.ttft_ms, Some(50.0));
¦  assert_eq!(t.tokens_entrada, Some(12));
¦ assert_eq!(t.tokens_saida, Some(6));
¦ assert_eq!(t.prefill_ms, Some(240.0));
¦ assert_eq!(t.geracao_ms, Some(300.0));
¦ assert_eq!(t.total_ms, 400.0);
¦  quase(t.prefill_tok_s(), 50.0);
¦  quase(t.geracao_tok_s(), 20.0);
¦  }
¦
¦ #[test]
¦  fn raciocinio_separa_do_texto() {
¦ let mut leitor = Leitor::novo();
¦  leitor.alimentar("data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"pensando\"}}]}\n", 80.0);
¦  leitor.alimentar("data: {\"choices\":[{\"delta\":{\"reasoning\":\" rápido\"}}]}\n", 90.0);
¦  leitor.alimentar("data: {\"choices\":[{\"delta\":{\"content\":\"resposta\"}}]}\n", 120.0);
¦ let t = leitor.terminar(120.0);
¦ assert_eq!(t.raciocinio, "pensando rápido");
¦  assert_eq!(t.texto, "resposta");
¦  assert_eq!(t.ttft_ms, Some(80.0));
¦ assert_eq!(t.geracao_ms, Some(40.0));
¦  }
¦
¦ #[test]
¦  fn sem_conteudo_nao_ha_ttft_nem_taxas() {
¦ let mut leitor = Leitor::novo();
¦  leitor.alimentar("data: {\"usage\":{\"prompt_tokens\":3}}\n", 250.0);
¦ let t = leitor.terminar(250.0);
¦  assert_eq!(t.ttft_ms, None);
¦ assert_eq!(t.texto, "");
¦  assert!(t.prefill_tok_s().is_none());
¦  assert!(t.geracao_tok_s().is_none());
¦  }
¦
¦ #[test]
¦  fn done_e_comentarios_sao_ignorados() {
¦ let mut leitor = Leitor::novo();
¦  leitor.alimentar(": keep-alive\n\ndata: [DONE]\n", 10.0);
¦  leitor.alimentar("data: {\"choices\":[{\"delta\":{\"content\":\"fim\"}}]}\ndata: [DONE]\n", 30.0);
¦ let t = leitor.terminar(30.0);
¦  assert_eq!(t.texto, "fim");
¦  assert_eq!(t.ttft_ms, Some(30.0));
¦ assert_eq!(t.total_ms, 30.0);
¦  assert!(t.geracao_tok_s().is_none());
¦  }
¦
¦ #[test]¦  fn taxas_none_com_ms_nao_positivo() {
¦ let t = Tempos {
¦  ttft_ms: Some(0.0),
¦  total_ms: 0.0,
¦  tokens_entrada: Some(4),
¦  tokens_saida: Some(2),
¦  prefill_ms: Some(0.0),
¦  geracao_ms: Some(-1.0),
¦  texto: String::new(),
¦  raciocinio: String::new(),
¦ };
¦ assert!(t.prefill_tok_s().is_none());
¦ assert!(t.geracao_tok_s().is_none());
¦ }
¦ }

— gpt-6-astra via GhostCLI · entrada 917 / saída 6332 tokens
