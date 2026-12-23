<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- "corpo (~10 GB)" em (C) e "corpo em 4 bits sem tabela" em (B): o material diz corpo ~35 B + tabela ~20,5 B; a 4 bits o corpo seria ~17,5 GB, não ~10 GB. O "~10 GB" é só a tabela. Erro muda a conta de RAM das faixas B e C.
- "ΔNLL ≤ 0,03" e "KLD ≤ 0,05" como alvos: nenhum dos dois aparece no material; odossiê usa KLD ≤ 0,05 como critério final e o QUASAR não dá esse número. Alvo inventado, e a crítica ao KLD do dossiê fica sem base numérica própria.
- "AES: ≥ 30% menos tokens com nota igual ou maior": o material dá 47% menos texto (7B) e 48% menos tokens (Swift), não 30%. Número trocado.
- "Q4_K_M do próprio Qwen4 (GPQA 81,8)": o material diz "o Q4_K_M deles empata com o original no GPQA (81,8%)" — é o QAT do QUASAR, não um Q4_K_M do Qwen4. Fonte trocada.
- "Falta verificar a licença dos pesos base": o material não traz a licença dos pesos base em nenhum lugar; a afirmação é razoável, mas apresentada como pendência do dossiê sem fonte — e o dossiê de fato não a menciona, então ok como observação, não como fato medido.
- "Opus 5.5/5.6, Fable 5/5.2, GPT-6 Astra": o pedido lista "Opus, Fable, Sonnet, GPT-6 Astra etc." sem números; os números 5.5/5.6 e 5/5.2 vêm do cabeçalho do dossiê, não do pedido. Não é erro, mas a atribuição de papéis específicos (juiz-chefe, volume barato etc.) é inventada — o pedido não define quem faz o quê.
- "81.7 se der ≥15%": correto (15% mais rápido), mas a resposta diz "só 81.7 se der ≥15% no PC" sem citar que o limite é 8 mil palavras — detalhe menor.- "destilado 1,5–3 B em 2–3 bits" na faixa A: inventado; o material não propõe destilado nessa faixa, só diz que 8 GB não roda o Qwen4.

— claude-opus-5-6 via GhostCLI · entrada 10663 / saída 565 tokens

--- PROPOSTA ---
# Professor‑por‑parte — minha proposta independente

## 1. O que fazer

Ordem: **primeiro o motor que se confere, depois o modelo.**

- **Passo 1:** 81.1 (gabarito do Qwen4 em Rust, segunda referência de paridade ao lado do loopy) + 81.2/81.3. Sem gabarito e alarme, nenhum número de treino é interpretável — e todo gasto em nuvem vira aposta.
- **Passo 2:** Etapa A (QUASAR estendido a MoE: especialistas e roteador, que o código deles **não** cobre) + rotação Hadamard + busca automática de bits (81.6).
- **Passo 3:** Etapas B+C (SDS + AES) com professores por parte, portão em português (68.1). LoopRes entra aqui como laço de camadas treinável.
- **Passo 4:** Etapa D (laço noturno com portões). 81.8 (arquivo que não se estraga) desde o **início**, porque cada rodada reescreve 20 GB.
- **SoloSpec:** LoRA por passada, roteador congelado, cabeça de decisão separada do backbone. **MTP:** a cabeça que já vem no modelo é o primeiro rascunhador, mas só fica ligada se a medição no PC mandar (81.5).

## 2. De quem copiar

- `google-ai-edge/litert` (**Apache‑2.0**): referências de paridade, `guard`, `moe_placement`, `auto_quant`, `persistent_weight_cache`. Copiar como **referência**, não como código (é C++).
- **QUASAR‑QAT** (Apache‑2.0; arXiv 2608.13966): corte por grupo de 128 pesos entre 15 opções.
- **SDS** (2608.07935) e **AES** (2611.11901): on‑policy com freio, e poda de raciocínio.
- `ukisai/Swift-Qwen4-35B-A3B` (apache‑2.0, gated): podar texto nos especialistas e segurar a atenção no original.
- **SelfForge**: laço com portões — **não** copiar a base "sem travas".
- **loyal‑6gb**: Hadamard e divisão placa/RAM.
- **llama.cpp/ggml** (MIT): só para comparar.
- **Falta verificar:** a licença dos **pesos base** do Qwen4. Sem isso, "Apache‑2.0 no nosso GGUF" é promessa vazia.

## 3. Número esperado e contra qual variante

Contra duas publicadas: o **Q4_K_M do próprio Qwen4** (GPQA 81,8) e o **banyohavlusu23/…‑Fable‑5‑Coding‑Distilled‑GGUF** (sem benchmark no cartão).

Alvo honesto, não "melhor que tudo":
- 4 bits com busca de bits: **ΔNLL ≤ 0,03** vs original, em PT e EN.
- **AES: ≥ 30% menos tokens de raciocínio com nota igual ou maior.**
- Coding: bater o GGUF do banyohavlusu23 em LiveCodeBench/130 e MBPP+/378, **com IC95 medido por nós**.
- Velocidade: **não prometo.** Só 81.7 se der ≥15% no PC.

Onde dá para ser genuinamente melhor que o publicado: **2–3 bits** (o próprio QUASAR mostra que em 4 bits a vantagem é pequena: 41,0 vs 41,1) e na **cobertura de MoE**, que ninguém publicou.

## 4. Principal risco

Não é técnico, é de **atribuição**: sem gabarito e corpus dourado em PT fechado, a gente vai concluir que melhorou porque o modelo aprendeu a agradar o juiz. Segundo risco: tabela Engram (~10 GB) + corpo (~10 GB) + KV em 23,7 GB de RAM com Windows 11 em cima — a faixa C pode não fechar, e aí `--ple` fora vira **obrigatório**, não opcional.

## 5. Como provar na bancada (critério que falha se estiver errado)

1. **Erro posto de propósito** no gabarito tem que ser apontado na **camada certa** (81.1). Se não for, todo número depois é lixo.
2. **Ablação por professor:** tirar os traços do professor X tem que derrubar a métrica da parte que X ensina, mais que a variação normal. Se não cair, não houve destilação — houve SFT genérico.
3. **Alarme cego:** uma compressão exagerada de propósito tem que ser reprovada pelo 81.2 **e** pelo juiz. Se o juiz aprova o estrago, o juiz sai do laço.
4. Tarefas **privadas e frescas**, que nenhum professor viu, para não medir contaminação.

## 6. Faixas de máquina

- **(A) 8 GB sem placa:** não roda o Qwen4. Roda gabarito 81.1, reescritor 81.8, decompilador, e um destilado 1,5–3 B em 2–3 bits (onde QUASAR brilha) + cabeça de decisão.
- **(B) 16 GB:** corpo em 4 bits **sem** tabela Engram, KV q8_0, contexto curto. Serve para rodar avaliação e o laço.
- **(C) 24 GB + 6 GB (PC do usuário):** corpo residente em RAM, Engram em mmap do NVMe com cache LRU, 8 bits em roteador/atenção/compartilhado/embeddings, 4 bits nos 256 experts, planejador 81.4 com folga de 512 MB e trava de processo único.
- **(D) 32–64 GB + 12–24 GB:** QAT local, tabela inteira em RAM, batch para gerar dados e rodar 81.6 de verdade.

## Onde discordo do dossiê

1. **O "critério final" é incoerente.** Exigir KLD ≤ 0,05 contra o original contradiz SDS e AES, que mudam o modelo de propósito. KLD é **alarme de regressão**, não meta. E AIME 90,83 / Terminal‑Bench 77,12 vêm de outras configurações e placas — não são régua para 3 B ativos em 4 bits num laptop.
2. **Abliteration na factualidade** contradiz o próprio documento ("não copiar base sem travas") e destrói calibração e "não sei", que são metas. Trocar por DPO com recusa calibrada.
3. **MTP como ganho de velocidade:** no PC o decode é limitado por banda, e o 81.5 já registrou 86% de aceitação deixando o modelo **mais lento**. MTP é opcional medido, não ganho.
4. **"Uma rodada de nuvem, 1B tokens, US$150–400"** é palpite do modelo, não medida. Piloto de 50–100 M tokens primeiro.
5. O dossiê **não trata a licença dos pesos base** — é o risco que mata o projeto antes dos outros.

## Papéis dos professores

- **Opus 5.5/5.6:** juiz‑chefe, redige o corpus dourado em PT, assina a promoção nos portões.
- **Fable 5/5.2:** gera traços de código e debugging — a mesma matéria‑prima do candidato, em versão nossa e maior.
- **Sonnet:** volume barato — reescritas, pares chosen/rejected, rótulos de "não sei", normalização do PT.
- **GPT‑6 Astra:** juiz adversarial de segunda opinião, pareamento cego, caça regressão.
- **Kimi K3** (traços), **Swift‑Qwen4** (agente), **H2S** (raciocínio curto), **Nemotron Decision 8B** (abstenção/ECE): fonte de dado e método, cada um com sua métrica.

**Como fazemos melhor que o banyohavlusu23:** traços nossos de vários professores, português de verdade, mais tensores treinados (não só atenção + GatedDeltaNet + compartilhado), tabela Engram tratada em vez de descartada, e **cartão de avaliação publicado com IC95** — ele não publicou nenhum.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 8978 / saída 6896 tokens
