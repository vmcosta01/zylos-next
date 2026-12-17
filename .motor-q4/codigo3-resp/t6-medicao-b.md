<!-- modelo: gpt-6-astra -->
¦ /// Tempo em milissegundos desde o envio do pedido.
¦ fn milis(desde: &std::time::Instant) -> f64 {
¦ desde.elapsed().as_secs_f64() * 1000.0
¦ }
¦
¦ /// Corta um texto longo para caber no campo de erro da medida.
¦ fn curta(texto: &str) -> String {
¦  texto.chars().take(160).collect()
¦ }
¦
¦ /// Medida pronta quando a rodada nem chegou a bom termo (rede ou HTTP ruim).
¦ fn sem_sucesso(
¦ tarefa: &Tarefa,
¦ enchimento_tokens: usize,
¦ rodada: u32,
¦  aquecimento: bool,¦ motivo: &str,
¦ ) -> Medida {
¦ Medida {
¦ tarefa: tarefa.id.clone(),
¦ categoria: tarefa.categoria.clone(),
¦ rodada,
¦ aquecimento,
¦ enchimento_tokens,
¦ tempos: Leitor::novo().terminar(0.0),
¦ acertou: false,
¦ erro: Some(curta(motivo)),
¦ }
¦ }
¦
¦ /// Manda o pedido ao alvo e cronometra a chegada de cada pedaço da resposta.
¦ pub async fn medir(
¦  cliente: &zylos_pensar::reqwest::Client,
¦ alvo: &Alvo,
¦ tarefa: &Tarefa,
¦ enchimento_tokens: usize,
¦ rodada: u32,
¦  aquecimento: bool,
¦ ) -> Medida {
¦ let url = format!("{}{}", alvo.endereco.trim_end_matches('/'), "/chat/completions");¦ let corpo = corpo_do_pedido(alvo, tarefa, &contexto_de_agente(enchimento_tokens));
¦ let pedido = cliente.post(&url);
¦ let pedido = match alvo.chave.as_deref() {
¦ Some(chave) if!chave.is_empty() => pedido.bearer_auth(chave),
¦ _ => pedido,
¦ };
¦ let desde = std::time::Instant::now();
¦ let mut resposta = match pedido.json(&corpo).send().await {
¦ Ok(enviada) => enviada,
¦ Err(reves) => return sem_sucesso(tarefa, enchimento_tokens, rodada, aquecimento, &reves.to_string()),
¦ };
¦ if !resposta.status().is_success() {
¦ let estado = resposta.status().as_u16();
¦ let texto = resposta.text().await.unwrap_or_default();
¦ let motivo = format!("{estado}: {texto}");
¦ return sem_sucesso(tarefa, enchimento_tokens, rodada, aquecimento, &motivo);
¦ }
¦ let mut leitor = Leitor::novo();
¦ let mut erro: Option<String> = None;
¦ while let Some(pedaco) = resposta.chunk().await {
¦ match pedaco {
¦ Ok(bytes) => leitor.alimentar(&String::from_utf8_lossy(&bytes), milis(&desde)),
¦  Err(reves) => {
¦  erro = Some(curta(&reves.to_string()));¦  break;
¦   }
¦ }
¦ }
¦ let tempos = leitor.terminar(milis(&desde));
¦ let acertou = erro.is_none() && tarefa.verificador.confere(&tempos.texto);
¦ Medida {
¦ tarefa: tarefa.id.clone(),
¦ categoria: tarefa.categoria.clone(),
¦ rodada,
¦ aquecimento,
¦ enchimento_tokens,
¦ tempos,
¦ acertou,
¦ erro,
¦ }
¦ }

— gpt-6-astra via GhostCLI · entrada 1023 / saída 3456 tokens
