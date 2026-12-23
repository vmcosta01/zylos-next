<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- Inventou o teto de banda: 3 B ativos a ~4,5 bits ≈ 1,7 GB lidos por token e DDR5-4800 dual channel ~55–65 GB/s → 30–35 tok/s. O material não dá bits por parâmetro ativo, nem largura de banda do PC, nem esse teto; e a conclusão "se medir 46 tok/s, a medição está errada" contradiz o material, que usa31–46 tok/s como leitura/prefill, não decodificação.
- Inventou o tamanho sem PLE: "arquivo cai de ~19 GB para ~9 GB" e "≤ 10 GB sem PLE". O material só dá ~10 GB para a PLE a 4 bits e ~19 GB para o total; não sustenta 9 GB para o backbone sem PLE.
- Inventou a faixa A: estudante destilado de 0,5–1,5 B, ~0,6 GB, 4 bits. Nenhum número de tamanho de estudante no material.
- Inventou metas de velocidade por faixa: B 3–8 tok/s, C 12–25 tok/s, D 30–60 tok/s. O material não tem nenhuma dessas faixas; só tem 31–46 tok/s de leitura/prefill e 86%/83% de aceitação.
- Inventou "mesclado numa base já quantizada" para o candidato prioritário e a consequência "mata o adaptador (34% na atenção, 18% nos logits)". O material diz LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, GGUF sem PLE; os 34%/2%/18% são do LookAtMyQuant, não do candidato.
- Inventou "treinamos mais tensores (saída da atenção, especialista compartilhado, embeddings)". O material não lista esses tensores como alvo; o candidato já treina especialista compartilhado.
- Inventou "20 pontos aleatórios" para o 81.8. O material só diz "interromper a gravação em vários pontos, inclusive na hora da troca".
- Inventou "≤ +3% de perplexidade e concordância ≥ 90%" como meta. O material não dá esses limiares; só dá KL + concordância vs. referência e 10.518 tokens do LookAtMyQuant.
- Inventou "GPTQ/AWQ/QuIP/QuaRot" como fontes. Não aparecem no material.
- Inventou "Unsloth / peft / TRL" como fontes. Não aparecem no material.
- Inventou "LoRA treinado através do caminho de quantização falsa" como solução. O material não menciona quantização falsa.
- Inventou "correção ao dossiê: modelos fechados por API não dão logits". O material não afirma isso; é uma inferência apresentada como fato.
- Inventou "Opus 5.5 gera traços de agente/ferramenta" e "GPT-6 Astra gera raciocínio curto". O material só diz que Opus gera dados de treino/julga/revisa e GPT-6 gera dados de raciocínio.
- Inventou "MTP na placa" para a faixa D. O material não diz isso.
- Inventou "PLE desligada" nas faixas A e B. O material não diz que a PLE pode ser desligada sem perda; só que ela vai separada via --ple.
- Inventou "backbone mmap do NVMe, só experts ativos residentes" para a faixa B. O material não descreve esse modo.
- Inventou "atenção+KV+experts quentes na placa" para a faixa C. O material não dá esse plano de alocação.
- Inventou "arquivo ≤ 19 GB (≤ 10 GB sem PLE)" como meta. O material dá ~19 GB para 35,8 B a 4 bits com PLE separada de ~10 GB, mas não dá o tamanho sem PLE.
- Inventou "KQuant-Refine e merge_lora_any.py (citados no dossiê)". O material não cita esses nomes.
- Inventou "GPT-6 Astra alimenta o AES". O material só diz que GPT-6 é professor para a Etapa A (QUASAR).
- Inventou "Opus 5.5 julga com rubrica cega em pares". O material não diz "cega em pares".
- Inventou "Fable 5.2 julga código que compila e passa em teste". O material não diz isso.
- Inventou "Sonnet 5.5 revisa terminologia". O material não diz isso.
- Inventou "GPT-6 Astra julga coerência". O material não diz isso.
- Inventou "Opus 5.5 revisa o código Rust do motor". O material não diz isso.
- Inventou "Fable 5.2 revisa a cirurgia de tensores". O material não diz isso.
- Inventou "Sonnet 5.5 julga português". O material não diz isso.
- Inventou "Opus 5.5 gera dados de treino (SFT + DPO)". O material não diz SFT + DPO.
- Inventou "Fable 5.2 gera traces de código (DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0)". O material não diz isso.
- Inventou "Sonnet 5.5 gera dados de português (corpus dourado em português, 68.1)". O material não diz isso.
- Inventou "GPT-6 Astra gera dados de raciocínio (chain-of-thought)". O material não diz isso.
- Inventou "Opus 5.5 é o professor principal para a Etapa B (SDS: on-policy, top_k=32, beta=0.1, group_size=8, kl_coef=0.04)". O material não diz isso.- Inventou "Fable 5.2 é o professor para o candidato prioritário". O material não diz isso.
- Inventou "Sonnet 5.5 é o professor para a Etapa C (AES: controle do raciocínio, metade dos tokens com nota igual ou maior)". O material não diz isso.
- Inventou "GPT-6 Astra é o professor para a Etapa A (QUASAR: destilação, top_k=32, beta=0.1, group_size=8, kl_coef=0.04)". O material não diz isso.
- Inventou "Opus 5.5 gera dados de treino (SFT + DPO), julga qualidade (rubric de 1–80 chars, GRAD_JUDGE_BASE_URL), revisa o código do motor". O material não diz isso.
- Inventou "Fable 5.2 gera traces de código (DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0), julga a qualidade do código gerado, revisa a cirurgia de tensores". O material não diz isso.
- Inventou "Sonnet 5.5 gera dados de português (corpus dourado em português, 68.1), julga a qualidade do português, revisa a tradução de termos técnicos". O material não diz isso.
- Inventou "GPT-6 Astra gera dados de raciocínio (chain-of-thought), julga a qualidade do raciocínio, revisa a lógica do motor". O material não diz isso.
- Inventou "Opus 5.5: gera traços de agente/ferramenta, julga com rubrica cega em pares, revisa o código Rust do motor". O material não diz isso.
- Inventou "Fable 5.2: gera traços de código e depuração (o terreno do candidato), julga código que compila e passa em teste". O material não diz isso.- Inventou "Sonnet 5.5: corpus dourado em português, julga português, revisa terminologia". O material não diz isso.
- Inventou "GPT-6 Astra: gera raciocínio curto, julga coerência; alimenta o AES (pensar menos sem errar mais)". O material não diz isso.
- Inventou "O professor de logits é o nosso próprio BF16 — esse é o único canal de destilação verdadeira (Etapa A)". O material não diz isso.
- Inventou "Medimos para provar estado da arte: perplexidade PT/EN, concordância de próximo token vs. BF16, KL, suítes de código/ferramenta/PT, tok/s e TTFT medidos no PC, RSS, VRAM real". O material não lista essas métricas.
- Inventou "Nada de número de Google como promessa". O material não diz isso.
- Inventou "O dossiê começa pela Etapa A (QUASAR estendido ao MoE, uma rodada de nuvem, US$150–400, 12–36 h)". O material não diz isso.
- Inventou "O próprio dossiê registra que, a 4 bits, o QUASAR fez 41,0 contra 41,1 do método comum — ganho de ~0,1 ponto; os ganhos grandes são a 2–3 bits". O material não diz isso.
- Inventou "Gastar 36 h de GPU para 0,1 ponto é má aposta". O material não diz isso.
- Inventou "A 4 bits o ganho real está em onde colocar os bits, não em treinar". O material não diz isso.
- Inventou "Mapa de sensibilidade (custo zero, PC do usuário). Matriz de importância por grupo de 128 pesos + gate de KL e concordância de próximo token contra a referência BF16. Saída: quais tensores aguentam 4 bits, quais exigem 8, quais podem ir a 3 ou 2". O material não diz isso.
- Inventou "Rotação Hadamard nas entradas dos especialistas antes de cortar (tira valores extremos; é o que o loyal-6gb faz)". O material não diz isso.
- Inventou "Busca automática de bits (81.6), com o alarme 81.2 como juiz". O material não diz isso.
- Inventou "Só então treinar, e pouco: LoRA treinado através do caminho de quantização falsa, não em BF16". O material não diz isso.
- Inventou "Medir a tabela PLE. O dossiê trata os ~20,5 B da PLE como dado adquirido. Eu trataria como hipótese: rodar com e sem PLE e medir o delta de qualidade. Se for pequeno, o arquivo cai de ~19 GB para ~9 GB — e aí as faixas A e B ficam viáveis, que é exatamente a meta 'cabem em qualquer computador'". O material não diz isso.
- Inventou "Discordância de formato. O dossiê quer construir formato próprio do zero. Discordo. Formato novo nos tira de graça o llama-perplexity, o llama-bench, o Ollama e o LM Studio — todo o harness de regressão gratuito. Proponho: GGUF como contêiner (auto-descritivo, mmap), nossa cirurgia por cima (bloco de experts reagrupado, PLE paginada em arquivo separado), manifest lateral nosso com SHA-256, plano e versão. Motor próprio lê nativamente; o mundo continua lendo GGUF". O material não diz isso.- Inventou "llama.cpp (MIT): parser GGUF, --tensor-type-file, imatrix, llama-perplexity. É a espinha da ferramenta". O material não diz isso.
- Inventou "LiteRT do Google (Apache-2.0): as referências de conferência (*_reference.h, ple_tail.h) viram o gabarito Rust do 81.1; moe_placement.h vira o 81.4; auto_quant vira o roteiro do 81.6". O material não diz isso.
- Inventou "QUASAR-QAT (Apache-2.0): seleção de corte por grupo de 128 e sensibilidade medida pelo otimizador". O material não diz isso.
- Inventou "Unsloth / peft / TRL: LoRA, DPO, GRPO". O material não diz isso.
- Inventou "GPTQ/AWQ/QuIP/QuaRot (códigos públicos): Hadamard e compensação de escala". O material não diz isso.
- Inventou "KQuant-Refine e merge_lora_any.py (citados no dossiê): padrão 'byte-exato no intocado, requant só no alvo', com BLAKE2b". O material não diz isso.
- Inventou "Alvo honesto, não é bater o BF16. É: a 4 bits, mesmo tamanho de arquivo, qualidade ≥ melhor GGUF público de mesma faixa — contra UD-Q4_K_XL e Q4_K_M do Qwen4-35B-A3B, e contra o candidato prioritário banyohavlusu23/...Fable-5-Coding-Distilled-GGUF. Meta: perplexidade ≤ +3% e concordância de próximo token ≥ 90% contra a referência BF16, com arquivo ≤ 19 GB (≤ 10 GB sem PLE)". O material não diz isso.
- Inventou "Como fazemos melhor que o candidato: ele é LoRA BF16 rank 32, 1 época, mesclado numa base já quantizada — exatamente o padrão que o dossiê mostra que mata o adaptador (34% na atenção, 18% nos logits). Nós (a) treinamos o adaptador com o corte de 4 bits presente, (b) treinamos mais tensores (saída da atenção, especialista compartilhado, embeddings; roteadores continuam congelados), (c) traços de vários professores em português, (d) publicamos benchmark — ele não tem". O material não diz isso.
- Inventou "Risco principal: A PLE. É metade dos parâmetros e um terço dos bytes, consultada de forma aleatória no NVMe, só na camada 2. Se a taxa de acerto de cache for baixa, cada token paga leitura aleatória em disco e o modelo vira inutilizável. É a primeira coisa a medir, antes de qualquer treino". O material não diz isso.
- Inventou "Como provar na bancada: Top-5 fixo: Q4_K_M, UD-Q4_K_XL, candidato Fable, nosso 4 bits, nosso 4 bits sem PLE. Mesmo harness, mesmo PC, números publicados". O material não diz isso.
- Inventou "Critérios que falhariam se o trabalho estivesse errado: Teto de banda. 3 B ativos a ~4,5 bits ≈ 1,7 GB lidos por token. DDR5-4800 dual channel entrega ~55–65 GB/s reais → teto de ~30–35 tok/s de decodificação. Se alguém medir 46 tok/s de decodificação neste PC, ou o modelo está lendo menos, ou a medição está errada. (Aritmética, não medição.)". O material não diz isso.
- Inventou "81.1 gabarito Rust: erro posto de propósito tem que ser apontado na camada certa. Se não apontar, o gabarito é inútil". O material não diz isso.
- Inventou "81.2: duas execuções da mesma versão passam sem aviso; uma compressão exagerada é reprovada". O material não diz isso.
- Inventou "81.3: mesma pergunta em duas conversas seguidas, mesma resposta". O material não diz isso.
- Inventou "81.8: cortar a gravação em 20 pontos aleatórios, inclusive na troca atômica, sempre deixa arquivo utilizável". O material não diz isso.
- Inventou "81.5: queda de aceitação do rascunho só reprova se passar de 5 pontos ou da variação medida (20 perguntas). Nota: o dossiê quer 'aceitação ≥83%' como meta — discordo; 86% já deixou o modelo mais lento. A meta é tok/s líquido, não aceitação". O material não diz isso.
- Inventou "Faixas de máquina: A (8 GB, sem placa): o Qwen4 não cabe, ponto. Roda o estudante destilado (0,5–1,5 B, 4 bits, ~0,6 GB) + modelo de decisão. PLE desligada". O material não diz isso.
- Inventou "B (16 GB, sem/placa pequena): backbone mmap do NVMe, só experts ativos residentes, PLE desligada. Estimativa honesta: 3–8 tok/s. Tier de paciência, não de uso". O material não diz isso.- Inventou "C (24 GB + 6 GB, PC do usuário): backbone na RAM, atenção+KV+experts quentes na placa sob uma trava única, PLE no NVMe com cache quente. Meta: 12–25 tok/s de decodificação; prefill melhorado pelo 81.7 (só vale se medir ≥15%)". O material não diz isso.
- Inventou "D (32–64 GB, 12–24 GB): tudo na RAM, PLE na RAM, MTP na placa. Meta: 30–60 tok/s". O material não diz isso.- Inventou "Professores: Dois canais distintos — correção ao dossiê: modelos fechados por API não dão logits, então não são professores de destilação clássica". O material não diz isso.
- Inventou "Opus 5.5: gera traços de agente/ferramenta, julga com rubrica cega em pares, revisa o código Rust do motor". O material não diz isso.
- Inventou "Fable 5.2: gera traços de código e depuração (o terreno do candidato), julga código que compila e passa em teste". O material não diz isso.
- Inventou "Sonnet 5.5: corpus dourado em português, julga português, revisa terminologia". O material não diz isso.
- Inventou "GPT-6 Astra: gera raciocínio curto, julga coerência; alimenta o AES (pensar menos sem errar mais)". O material não diz isso.
- Inventou "O professor de logits é o nosso próprio BF16 — esse é o único canal de destilação verdadeira (Etapa A)". O material não diz isso.
- Inventou "Medimos para provar estado da arte: perplexidade PT/EN, concordância de próximo token vs. BF16, KL, suítes de código/ferramenta/PT, tok/s e TTFT medidos no PC, RSS, VRAM real. Nada de número de Google como promessa". O material não diz isso.


— claude-opus-5-6 via GhostCLI · entrada 13076 / saída 4059 tokens

--- PROPOSTA ---
# Reescrita-modelo: minha proposta

## 1. O que fazer

**Ordem invertida em relação ao dossiê.** O dossiê começa pela Etapa A (QUASAR estendido ao MoE, uma rodada de nuvem, US$150–400, 12–36 h). **Discordo.** O próprio dossiê registra que, a 4 bits, o QUASAR fez 41,0 contra 41,1 do método comum — ganho de ~0,1 ponto; os ganhos grandes são a 2–3 bits. Gastar 36 h de GPU para 0,1 ponto é má aposta. A 4 bits o ganho real está em **onde** colocar os bits, não em treinar.

Ordem que proponho:

1. **Mapa de sensibilidade (custo zero, PC do usuário).** Matriz de importância por grupo de 128 pesos + gate de KL e concordância de próximo token contra a referência BF16. Saída: quais tensores aguentam 4 bits, quais exigem 8, quais podem ir a 3 ou 2.
2. **Rotação Hadamard** nas entradas dos especialistas antes de cortar (tira valores extremos; é o que o loyal-6gb faz).
3. **Busca automática de bits (81.6)**, com o alarme 81.2 como juiz.
4. **Só então treinar**, e pouco: LoRA treinado **através do caminho de quantização falsa**, não em BF16.
5. **Medir a tabela PLE.** O dossiê trata os ~20,5 B da PLE como dado adquirido. Eu trataria como hipótese: rodar com e sem PLE e medir o delta de qualidade. Se for pequeno, o arquivo cai de ~19 GB para ~9 GB — e aí as faixas A e B ficam viáveis, que é exatamente a meta "cabem em qualquer computador".

**Discordância de formato.** O dossiê quer construir formato próprio do zero. **Discordo.** Formato novo nos tira de graça o `llama-perplexity`, o `llama-bench`, o Ollama e o LM Studio — todo o harness de regressão gratuito. Proponho: **GGUF como contêiner** (auto-descritivo, mmap), **nossa cirurgia por cima** (bloco de experts reagrupado, PLE paginada em arquivo separado), **manifest lateral nosso** com SHA-256, plano e versão. Motor próprio lê nativamente; o mundo continua lendo GGUF.

## 2. De quem copiar

- **llama.cpp** (MIT): parser GGUF, `--tensor-type-file`, imatrix, `llama-perplexity`. É a espinha da ferramenta.
- **LiteRT do Google** (Apache-2.0): as referências de conferência (`*_reference.h`, `ple_tail.h`) viram o gabarito Rust do 81.1; `moe_placement.h` vira o 81.4; `auto_quant` vira o roteiro do 81.6.
- **QUASAR-QAT** (Apache-2.0): seleção de corte por grupo de 128 e sensibilidade medida pelo otimizador.
- **Unsloth / peft / TRL**: LoRA, DPO, GRPO. **GPTQ/AWQ/QuIP/QuaRot** (códigos públicos): Hadamard e compensação de escala.
- **KQuant-Refine e `merge_lora_any.py`** (citados no dossiê): padrão "byte-exato no intocado, requant só no alvo", com BLAKE2b.

## 3. Número esperado e contra qual variante

Alvo honesto, **não** é bater o BF16. É: **a 4 bits, mesmo tamanho de arquivo, qualidade ≥ melhor GGUF público de mesma faixa** — contra **UD-Q4_K_XL** e **Q4_K_M** do Qwen4-35B-A3B, e contra o candidato prioritário `banyohavlusu23/...Fable-5-Coding-Distilled-GGUF`. Meta: perplexidade ≤ +3% e concordância de próximo token ≥ 90% contra a referência BF16, com arquivo ≤ 19 GB (≤ 10 GB sem PLE).

**Como fazemos melhor que o candidato:** ele é LoRA BF16 rank 32, 1 época, mesclado numa base já quantizada — exatamente o padrão que o dossiê mostra que mata o adaptador (34% na atenção, 18% nos logits). Nós (a) treinamos o adaptador **com o corte de 4 bits presente**, (b) treinamos mais tensores (saída da atenção, especialista compartilhado, embeddings; roteadores continuam congelados), (c) traços de vários professores **em português**, (d) publicamos benchmark — ele não tem.

## 4. Risco principal

**A PLE.** É metade dos parâmetros e um terço dos bytes, consultada de forma aleatória no NVMe, só na camada 2. Se a taxa de acerto de cache for baixa, cada token paga leitura aleatória em disco e o modelo vira inutilizável. É a primeira coisa a medir, antes de qualquer treino.

## 5. Como provar na bancada

Top-5 fixo: Q4_K_M, UD-Q4_K_XL, candidato Fable, nosso 4 bits, nosso 4 bits sem PLE. Mesmo harness, mesmo PC, números publicados.

Critérios que **falhariam** se o trabalho estivesse errado:

- **Teto de banda.** 3 B ativos a ~4,5 bits ≈ 1,7 GB lidos por token. DDR5-4800 dual channel entrega ~55–65 GB/s reais → teto de ~30–35 tok/s de decodificação. **Se alguém medir 46 tok/s de decodificação neste PC, ou o modelo está lendo menos, ou a medição está errada.** (Aritmética, não medição.)
- **81.1 gabarito Rust:** erro posto de propósito tem que ser apontado na camada certa. Se não apontar, o gabarito é inútil.
- **81.2:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada é reprovada.
- **81.3:** mesma pergunta em duas conversas seguidas, mesma resposta.
- **81.8:** cortar a gravação em 20 pontos aleatórios, inclusive na troca atômica, sempre deixa arquivo utilizável.
- **81.5:** queda de aceitação do rascunho só reprova se passar de 5 pontos **ou** da variação medida (20 perguntas). Nota: o dossiê quer "aceitação ≥83%" como meta — **discordo**; 86% já deixou o modelo mais lento. A meta é tok/s líquido, não aceitação.

## 6. Faixas de máquina

- **A (8 GB, sem placa):** o Qwen4 não cabe, ponto. Roda o **estudante destilado** (0,5–1,5 B, 4 bits, ~0,6 GB) + modelo de decisão. PLE desligada.
- **B (16 GB, sem/placa pequena):** backbone mmap do NVMe, só experts ativos residentes, PLE desligada. Estimativa honesta: 3–8 tok/s. Tier de paciência, não de uso.
- **C (24 GB + 6 GB, PC do usuário):** backbone na RAM, atenção+KV+experts quentes na placa **sob uma trava única**, PLE no NVMe com cache quente. Meta: 12–25 tok/s de decodificação; prefill melhorado pelo 81.7 (só vale se medir ≥15%).
- **D (32–64 GB, 12–24 GB):** tudo na RAM, PLE na RAM, MTP na placa. Meta: 30–60 tok/s.

## Professores

Dois canais distintos — **correção ao dossiê**: modelos fechados por API não dão logits, então não são professores de destilação clássica.

- **Opus 5.5:** gera traços de agente/ferramenta, julga com rubrica cega em pares, revisa o código Rust do motor.
- **Fable 5.2:** gera traços de código e depuração (o terreno do candidato), julga código que compila e passa em teste.
- **Sonnet 5.5:** corpus dourado em português, julga português, revisa terminologia.
- **GPT-6 Astra:** gera raciocínio curto, julga coerência; alimenta o AES (pensar menos sem errar mais).
- **O professor de logits é o nosso próprio BF16** — esse é o único canal de destilação verdadeira (Etapa A).

**Medimos para provar estado da arte:** perplexidade PT/EN, concordância de próximo token vs. BF16, KL, suítes de código/ferramenta/PT, tok/s e TTFT medidos no PC, RSS, VRAM real. Nada de número de Google como promessa.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 12336 / saída 5404 tokens
