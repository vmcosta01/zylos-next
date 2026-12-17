<!-- modelo: gpt-6-astra -->
¦ /// Número com uma casa decimal; "—" quando faltar ou não for finito.
¦ fn uma_casa(valor: Option<f64>) -> String {
¦ ···· match valor {
¦ ······· Some(v) if v.is_finite() => format!("{:.1}", v),
¦ ······· _ => "—".to_string(),
¦ ·· }
¦ }
¦
¦ /// Mediana do intervalo bootstrap, com uma casa decimal; "—" se faltar.
¦ fn mediana_uma_casa(interv: Option<&Intervalo>) -> String {
¦ ···· match interv {
¦ ······· Some(i) => uma_casa(Some(i.mediana)),
¦ ······· None => "—".to_string(),
¦ ·· }
¦ }
¦
¦ /// Linha de tabela para um grupo, já com o total de medidas em "acertos/total".
¦ fn linha_grupo(g: &Grupo) -> String {
¦ ···· format!(
¦ ······· "| {} | {} | {} | {} | {}/{} |",
¦ ······· g.enchimento_tokens,
¦ ······· mediana_uma_casa(g.prefill_tok_s.as_ref()),
¦ ······· mediana_uma_casa(g.geracao_tok_s.as_ref()),
¦ ······· mediana_uma_casa(g.ttft_ms.as_ref()),
¦ ······· g.acertos,¦ ······· g.medidas
¦ ·· )
¦ }
¦
¦ /// Palavra que descreve a tendência de velocidade.
¦ fn tendencia_palavra(tendencia: &Tendencia) -> &'static str {
¦ ···· match tendencia {
¦ ······· Tendencia::Melhorou => "melhorou",
¦ ······· Tendencia::Piorou => "piorou",
¦ ······· _ => "igual",
¦ ·· }
¦ }
¦
¦ /// Linha da tabela de velocidades da comparação.
¦ fn linha_velocidade(enchimento: usize, prefill: &Tendencia, geracao: &Tendencia) -> String {
¦ ···· format!(
¦ ······· "| {} | {} | {} |",
¦ ······· enchimento,
¦ ······· tendencia_palavra(prefill),
¦ ······· tendencia_palavra(geracao)
¦ ·· )
¦ }
¦
¦ impl Resumo {
¦ ···· /// Tabela curta em português: contexto, velocidades e acertos.
¦ ···· pub fn em_markdown(&self) -> String {¦ ······· let mut saida = String::new();
¦ ······· saida.push_str("## Resumo por contexto\n\n");
¦ ······· saida.push_str("| contexto | leitura (palavras/s) | geração (palavras/s) | 1ª palavra (ms) | acertos |\n");
¦ ······· saida.push_str("| --- | --- | --- | --- | --- |\n");
¦ ······· if self.grupos.is_empty() {
¦ ·········· saida.push_str("| — | — | — | — | — |\n");
¦ ······· } else {
¦ ·········· for grupo in &self.grupos {
¦ ············· saida.push_str(&linha_grupo(grupo));
¦ ············· saida.push('\n');
¦ ·········· }
¦ ······· }
¦ ······· saida.push('\n');
¦ ······· saida.push_str("### Acertos por categoria\n\n");
¦ ······· saida.push_str("| categoria | acertos | total |\n");
¦ ······· saida.push_str("| --- | --- | --- |\n");
¦ ······· if self.acertos_por_categoria.is_empty() {
¦ ·········· saida.push_str("| — | — | — |\n");
¦ ······· } else {
¦ ·········· for (categoria, acertos, total) in &self.acertos_por_categoria {
¦ ············· saida
¦ ················ .push_str(&format!("| {} | {}/{} | — |", categoria, acertos, total));¦ ················ push('\n');
¦ ·········· }
¦ ······· }
¦ ······· saida
¦ ·· }
¦ }
¦¦ impl Comparacao {
¦ ···· /// McNemar no topo e tabela de tendências de velocidade por contexto.
¦ ···· pub fn em_markdown(&self) -> String {
¦ ······· let mut saida = String::new();
¦ ······· saida.push_str("## Comparação\n\n");
¦ ······· saida.push_str(&format!(
¦ ·········· "| só A acertou | só B acertou | valor-p |\n| --- | --- | --- |\n| {} | {} | {:.3} |\n\n",
¦ ·········· self.so_a_acertou, self.so_b_acertou, self.valor_p¦ ······· ));
¦ ······· if self.valor_p < 0.05 {
¦ ·········· saida.push_str("diferença de qualidade significativa\n\n");
¦ ······· }
¦ ······· saida.push_str("| contexto | leitura (palavras/s) | geração (palavras/s) |\n");
¦ ······· saida.push_str("| --- | --- | --- |\n");
¦ ······· if self.velocidade.is_empty() {
¦ ·········· saida.push_str("| — | — | — |\n");
¦ ······· } else {
¦ ·········· for (enchimento, prefill, geracao) in &self.velocidade {
¦ ············· saida.push_str(&linha_velocidade(*enchimento, prefill, geracao));
¦ ············· saida.push('\n');
¦ ·········· }
¦ ······· }
¦ ······· saida
¦ ·· }
¦ }

— gpt-6-astra via GhostCLI · entrada 1058 / saída 2696 tokens
