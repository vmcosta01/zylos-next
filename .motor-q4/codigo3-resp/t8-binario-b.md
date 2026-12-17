<!-- modelo: gpt-6-astra -->
¦ /// Roda o subcomando `medir`: grava cada `Medida` em JSONL assim que ela termina.
¦ /// Campos de `ArgsMedir`: endereco, modelo, chave_env, corpus, enchimentos,
¦ /// categorias, saida (`String`/`Option<String>`), limite (`Option<usize>`),
¦ /// rodadas e aquecimento (`u32`).
¦ async fn cmd_medir(args: ArgsMedir) -> Result<(), String> {
¦ ····use std::io::Write;
¦ ····use std::time::Duration;
¦ ····let enchimentos = lista_usize(&args.enchimentos)?;
¦ ····if enchimentos.is_empty() {
¦ ········return Err("informe ao menos um enchimento".to_string());
¦ ····}
¦ ····let categorias: Vec<String> = args¦ ········.categorias¦ ········.as_deref()
¦ ········.unwrap_or("")
¦ ········.split(',')
¦ ········.map(|c| c.trim().to_string())
¦ ········.filter(|c| !c.is_empty())
¦ ········.collect();
¦ ····let tarefas: Vec<_> = ler_corpus(&args.corpus)?
¦ ········.into_iter()
¦ ········.filter(|t| categorias.is_empty() || categorias.iter().any(|c| c.as_str() == t.categoria.as_str()))
¦ ········.take(args.limite.unwrap_or(usize::MAX))¦ ········.collect();
¦ ····if tarefas.is_empty() {
¦ ········return Err("o corpus não tem tarefas para essas categorias".to_string());
¦ ····}
¦ ····let chave = match args.chave_env.as_deref() {
¦ ········Some(nome) => Some(
¦ ············std::env::var(nome)
¦ ················.map_err(|_| format!("a variável {} não está definida", nome))?,
¦ ········),
¦ ········None => None,
¦ ····};
¦ ····let alvo = Alvo {
¦ ········endereco: args.endereco.clone(),
¦ ········modelo: args.modelo.clone(),
¦ ········chave,
¦ ····};
¦ ····let cliente = zylos_pensar::reqwest::Client::builder()
¦ ········.timeout(Duration::from_secs(1800))
¦ ········.build()
¦ ········.map_err(|e| format!("não deu para criar o cliente HTTP: {e}"))?;
¦ ····let caminho = std::path::Path::new(&args.saida);
¦ ····let mut arquivo = std::fs::OpenOptions::new()¦ ········.create(true)
¦ ········.append(true)¦ ········.open(caminho)
¦ ········.map_err(|e| format!("não deu para abrir {}: {e}", caminho.display()))?;
¦ ····let taxa = |m: &Medida| -> f64 {
¦ ········let v = serde_json::to_value(m).ok()?;
¦ ········["palavras_por_segundo", "palavras_por_s", "velocidade"]
¦ ············.iter()
¦ ············.filter_map(|k| v.get(*k).and_then(|x| x.as_f64()))
¦ ············.next()
¦ ····};
¦ ····let total = enchimentos.len() * tarefas.len();
¦ ····let mut passo = 0usize;
¦ ····let mut medidas: Vec<Medida> = Vec::new();
¦ ····for enchimento in &enchimentos {
¦ ········for tarefa in &tarefas {
¦ ············for aquecimento in [true, false] {
¦ ················let rodadas = if aquecimento { args.aquecimento } else { args.rodadas };
¦ ················for i in 0..rodadas {
¦ ····················let medida =
¦ ························medicao::medir(&cliente, &alvo, tarefa, *enchimento, i + 1, aquecimento).await;
¦ ····················let linha = serde_json::to_string(&medida)
¦ ························.map_err(|e| format!("falha ao serializar a medida: {e}"))?;
¦ ····················arquivo¦ ························.write_all(linha.as_bytes())¦ ························.and_then(|_| arquivo.write_all(b"\n"))¦ ························.and_then(|_| arquivo.flush())
¦ ························.map_err(|e| format!("falha ao gravar {}: {e}", caminho.display()))?;
¦ ····················passo += 1;
¦ ····················let ritmo = taxa(&medida);
¦ ····················medidas.push(medida);
¦ ····················eprintln!("[{passo}/{total}] {} enchimento {}: {ritmo:.1} palavras/s", tarefa.id, enchimento);¦ ················}
¦ ············}
¦ ········}
¦ ····}
¦ ····println!("{}", resumir(&medidas).em_markdown());
¦ ····Ok(())
¦ }

— gpt-6-astra via GhostCLI · entrada 1033 / saída 6030 tokens
