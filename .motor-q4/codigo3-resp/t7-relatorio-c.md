<!-- modelo: gpt-6-astra -->
¦ #[cfg(test)]
¦ mod testes {
¦ ·use super::*;
¦¦ ·fn medida(enchimento: usize, rodada: u32, acertou: bool) -> Medida {
¦ ··Medida {
¦ ··tarefa: "somar".to_string(),
¦ ··categoria: "mat".to_string(),
¦ ··rodada,
¦ ··aquecimento: false,
¦ ··enchimento_tokens: enchimento,
¦ ··tempos: Tempos {
¦ ··tokens_entrada: 1000.0,
¦ ··prefill_ms: 500.0,¦ ··tokens_saida: 500.0,
¦ ··geracao_ms: 250.0,
¦ ··ttft_ms: Some(12.0),
¦ ··},
¦ ··acertou,
¦ ··erro: None,
¦ ·}
¦ ·}
¦
¦ #[test]
¦ fn resumir_ignora_aquecimento_e_separa_erros() {
¦ ·let mut aquecimento = medida(0, 1, true);
¦ ·aquecimento.aquecimento = true;
¦ ·let mut com_erro = medida(0, 2, false);¦ ·com_erro.erro = Some("falhou".to_string());
¦ ·com_erro.tempos.prefill_ms = 50_000.0;
¦ ·let mut sem_ttft = medida(128, 1, true);
¦ ·sem_ttft.tempos.ttft_ms = None;
¦ ·let res = resumir(&[aquecimento, medida(0, 1, true), com_erro, sem_ttft]);
¦ ·assert_eq!(res.grupos.len(), 2);
¦ ·let g0 = &res.grupos[0];
¦ ·assert_eq!(g0.enchimento_tokens, 0);
¦ ·assert_eq!(g0.medidas, 2);
¦ ·assert_eq!(g0.erros, 1);
¦ ·assert_eq!(g0.acertos, 1);
¦ ·let intervalo = g0.prefill_tok_s.expect("prefill presente");
¦ ·assert!(intervalo.baixo <= intervalo.mediana && intervalo.mediana <= intervalo.alto);
¦ ·assert!(intervalo.mediana >= 2000.0, "medida com erro não entra na velocidade");¦ ·assert!(res.grupos[1].ttft_ms.is_none());
¦ ·assert_eq!(res.acertos_por_categoria, vec![("mat".to_string(), 1, 2)]);¦ ·let md = res.em_markdown();
¦ ·assert!(md.contains("contexto") && md.contains('—'));
¦ }
¦
¦ #[test]
¦ fn comparar_conta_discordantes_e_lista_velocidade() {
¦ ·let a: Vec<Medida> = (0..4).map(|r| medida(0, r, r == 0)).collect();¦ ·let b: Vec<Medida> = (0..4).map(|r| medida(0, r, r!= 0)).collect();
¦ ·let c = comparar(&a, &b);
¦ ·assert_eq!(c.so_a_acertou, 1);
¦ ·assert_eq!(c.so_b_acertou, 3);
¦ ·assert!(c.valor_p > 0.0 && c.valor_p <= 1.0);
¦ ·assert_eq!(c.velocidade.len(), 1);
¦ ·assert_eq!(c.velocidade[0].0, 0);
¦ ·let md = c.em_markdown();
¦ ·assert!(md.contains("contexto") && md.contains(&format!("{:.3}", c.valor_p)));
¦ ·assert!(["piorou", "igual", "melhorou"].iter().any(|p| md.contains(p)));
¦ }
¦
¦ #[test]
¦ fn comparacao_anuncia_diferenca_significativa() {
¦ ·let a: Vec<Medida> = (0..6).map(|r| medida(64, r, false)).collect();¦ ·let b: Vec<Medida> = (0..6).map(|r| medida(64, r, true)).collect();
¦ ·let c = comparar(&a, &b);
¦ ·assert_eq!(c.so_b_acertou, 6);
¦ ·assert!(c.valor_p < 0.05);
¦ ·assert!(c.em_markdown().contains("significativa"));
¦ }
¦
¦ #[test]
¦ fn comparar_ignora_aquecimento() {
¦ ·let mut um = medida(0, 9, true);
¦ ·um.aquecimento = true;
¦ ·let mut outro = medida(0, 9, true);
¦ ·outro.aquecimento = true;
¦ ·let c = comparar(&[um], &[outro]);
¦ ·assert!(c.velocidade.is_empty());
¦ ·assert_eq!(c.so_a_acertou, 0);
¦ ·assert_eq!(c.so_b_acertou, 0);
¦ }
¦ }

— gpt-6-astra via GhostCLI · entrada 1049 / saída 7601 tokens
