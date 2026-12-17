<!-- modelo: claude-sonnet-5-5 -->
# Decompilador — leitura do material coletado (HN, parte 1/1)

**Aviso de honestidade primeiro:** este único arquivo `decompilador__hn.json` traz apenas **títulos, URLs, pontos e datas**. Não há um único número de desempenho (KLD, PPL, tokens/s, RAM, benchmark) em nenhum dos 6 itens. Os únicos números disponíveis são pontos de HN e datas. Não vou fabricar métricas.

## 1) Técnicas/ideias concretas que aparecem

- **LLM4Decompile** (`albertan017/LLM4Decompile`, **412 pontos**, 2024‑03‑17) — é o item dominante do lote: ~4× o próximo do ranking. Título: "Decompiling Binary Code with LLM". O material não diz quais modelos, datasets ou acertos ele mede.
- **Differential testing + LLM para conversão de código** (post `reorchestrate.com/posts/your-binary-is-no-longer-safe-conversion/`, Show HN, **2 pontos**, 2026‑02‑23) — a ideia explícita do título é usar LLMs *e* teste diferencial para converter código, ou seja, validar a conversão por comportamento, não por leitura.
- **LLMs navegando saída de decompilador** (Ask HN, **105 pontos**, 2025‑01‑02) — 105 pontos é o segundo melhor sinal do lote. O tema ("traversing decompiler output") indica que o gargalo percebido pela comunidade é **navegar/consultar pseudocódigo longo**, não só gerar.- **Alternativa hobby a IDA Pro** (Ask HN, **4 pontos**, 2025‑08‑24) e **questão de legalidade de reverse engineering com LLMs** (Ask HN, **4 pontos**, 2026‑11‑08) — demanda/compliance, não técnica.
- **Port de OSRS parcialmente desofuscado para LWJGL 3** (`stevefan1999-personal/void-client`, branch `feat/native-to-java-port`, Show HN, **1 ponto**, 2026‑05‑01) — caso real de codebase grande e desofuscada sendo convertida, mas como projeto manual/assistido, não pipeline automático.
## 2) O que funciona de verdade (e o que falhou)

Com **só títulos** não há como afirmar funcionalidade. O que a base permite dizer, e só isso:

- **Funciona como referência consolidada:** LLM4Decompile, por ser o único com tração mensurável (412 pontos).
- **Falhou:** nada comprovadamente. Itens com 1–4 pontos (OSRS, differential testing, hobby‑IDA, legal) são *baixo sinal*, não fracasso — podem ser só data ruim ou pergunta de nicho.- **O que este lote NÃO cobre e o zylos precisa buscar:** o material citado no brief (r/LocalLLaMA, resumos arXiv, comentários de HN) **não veio**. Sem ele, não existe base para dizer KLD/PPL/RAM de nada. A data "2026‑11‑08" do item 3 parece inconsistente — trate o JSON como material bruto, não curado.

## 3) O que o zylos deveria copiar/combinar

- **Copiar LLM4Decompile como âncora** de dados/avaliação em vez de reinventar: é o único ponto de ancoragem validado pela comunidade neste lote.
- **Combinar decompilação + teste diferencial** (ideia do post da reorchestrate): essa é a jogada de maior alavancagem para o nosso caso, porque o teste diferencial é **verificável**. Um MoE de ~3B ativos erra mais que um modelo grande; se o gate de aceite for "binário equivalente sob entrada X", erro vira rejeição barata em vez de resposta errada publicada.
- **Usar o roteador para triagem de função**, não para "decidir a resposta": classificar cada função (wrapper de libc, cópia/memset, dispatch por switch, literal/string, constante) e mandar cada classe ao especialista rascunhista certo. Isso casa com a economia do A3B: só ~3B ativos por função.
- **Copiar a lição do fio de 105 pontos** (navegação de saída): construir camada de índice/resumo sobre a pseudocódigo — funções, chamadas, loops — em vez de despejar o binário inteiro no contexto. Para um modelo 4‑bit com contexto curto, isso vale mais que apertar quantização.
- **Rascunho especulativo:** plausível, mas **sem validação neste material**. Tratar como experimento interno com métrica própria (taxa de aceite), não como recurso herdado.

## 4) Hype / que não serve para o nosso PC

- **"Um prompt faz o decompilador completo"**: o caso OSRS (`void-client`) mostra desofuscação por etapas, parcialmente manual. Automatizar de ponta a ponta é hype.
- **"Cabe na RTX 3050 6 GB"**: nenhum número aqui sustenta isso — nem RAM, nem VRAM, nem bandwidth. Qualquer afirmação de "35B em 6 GB" é chute; é tarefa de coleta separada.
- **Substituir IDA Pro** como meta de produto: 4 pontos; dentro deste lote é nicho, não demanda.
- **Fio de legalidade** (4 pontos): risco de compliance a considerar no design (logs, proveniência), não técnica de modelo.

**Prioridade de coleta:** buscar o lote 2 (r/LocalLLaMA + arXiv) especificamente para métricas; sem elas, este plano é arquitetura, não evidência.

— claude-sonnet-5-5 via GhostCLI · entrada 811 / saída 3166 tokens
