<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas concretas e números medidos

**Rascunho n-gram via llama-server** (repo de benchmarks, seção "Results on an RTX 3090", `results/rtx3090/`, llama.cpp build 11753, flash attention, temp 0, 5 prompts ×2):
- Flag `--spec-type` com tipos `ngram-simple, ngram-map-k, ngram-map-k4v, ngram-mod, ngram-cache` e `--spec-draft-n-max` (tamanho do rascunho); `-np` para slots.
- **Qwen2.5-32B Q4_K_M**: baseline 37,0 tok/s (19,6 GiB). Draft 0.5B Q8_0 → **62,8 tok/s, 1,70x, 76% aceitos, 20,2 GiB**. 1.5B Q4_K_M → 62,4 / 1,69x / 85% / 20,7 GiB. 3B Q4_K_M → 54,6 / 1,48x / 84% / 21,6 GiB. **`ngram-mod` → 43,7 tok/s, 1,18x, 70% aceitos, 19,6 GiB (mesma VRAM do baseline)**.
- **Qwen2.5-7B**: baseline 140,8 tok/s; `ngram-mod` 156,2 (1,11x), **35% aceitos mas melhor tok/J (0,65 vs 0,51) e menos watts (239 vs 273)**, +0 GiB de VRAM.
- **Qwen3.8-27B**: baseline 42,1; drafts 0.8B/2B só 1,06x/1,05x; `ngram-mod` **49,6 tok/s (1,18x), 63% aceitos, 0 GiB extras**.
- **Gemma-4-26B-A4B (MoE 4B ativos)**: baseline 122,3 tok/s; draft E2B **92,2 tok/s = 0,75x (PIOR)**, 71% aceitos, +1,6 GiB; `ngram-mod` 122,9 (1,00x), 35% aceitos, +0 GiB.
- Conclusão literal da página: "A draft model gave a 50-80% speedup on this 3090 **only for the dense 32B**".
**EchoSpec** (`joelvarun/echospec`, 0 stars, push 2026-06-24): rascunho **sem modelo draft** — lookup de n-gram no próprio contexto (sufixo mais longo → tokens que vieram depois da ocorrência anterior) + **controlador adaptativo de comprimento de rascunho** que ajusta k pela taxa de aceitação local.
- Passes de forward: **756 → 283 (2,67x)**, saída idêntica.
- Por tarefa: extração com retrieval **7,31x**, edições de código/documento **4,53x**, reformatar JSON **1,27x**, escrita criativa **1,00x** (piso honesto: nunca piora em passes de forward).- Adaptativo vs k fixo=8: fixo 2,77x mas **870 tokens verificados a 56% de aceitação**; adaptativo 2,67x com **658 tokens a 72%** (−24% de tokens especulativos).
## 2) O que funciona de verdade; o que falhou

- Funciona: **`ngram-mod` nunca custou VRAM** (19,6→19,6 no 32B; 16,6→16,6 no MoE) e preservou saída melhor que os drafts pequenos.
- Falhou: drafts de modelo **mudaram o texto** — 5/10 "same output" nos 4 casos do 32B, 6/10 no 27B com 0.8B, **1/10 no MoE do Gemma**. Em temp 0 isso é grave para tarefa determinística.
- Falhou (eco): o benchmark do EchoSpec **roda em CPU "in well under a second" e só conta passes de forward**, reproduzindo pares (prompt, saída) já conhecidos — não é tok/s medido em GPU nem com modelo real.
## 3) O que o zylos deve copiar/combinar

1. **Nada de modelo draft.** O alvo do zylos é MoE ~4 bits 35B-A3B, o análogo do Gemma-A4B, onde o draft deu **0,75x** e 1/10 de saída igual. Copie `--spec-type` n-gram (`ngram-mod`) e mantenha `--spec-draft-n-max` pequeno.
2. **Adapte o controlador do EchoSpec**: é o único mecanismo do material que elimina o chute do k e sobe aceitação de 56%→72%. Reimplemente o laço de 5 passos (lookup → k → 1 forward → aceita prefixo + token bônus → commits de volta ao contexto → sinal de aceitação).
3. **Combinar o sinal do controlador com o roteador**: a taxa de aceitação *local* é um estimador de sobreposição com o contexto. Use-o como entrada do roteador do zylos: alta sobreposição = janela longa e decode na GPU; sobreposição baixa = desligar especulação e realocar especialistas via RAM/SSD. É o mesmo estado que já existe no loop, sem custo.
4. **Decompilador**: é o regime do EchoSpec que mais paga (edição de código 4,53x; escrita criativa 1,00x) porque saída decompilada é template e repetitiva. Mas acople o rascunho **só como sugestão verificada**, nunca como caminho que muda o resultado (lição do 5/10 e 1/10).
5. **Orçamento**: rascunho sem pesos deixa VRAM e banda livres para roteador + decompilador na 3050 de 6 GB.

## 4) Hype / não serve no nosso PC

- Todos os números são de **RTX 3090 de 24 GB a 267–282 W** com modelos de 15,6–21,6 GiB: 19,6 GiB não cabem em 6 GB. Só a *ordem* de grandeza é transferível.- Os 1,70x–1,69x vêm de drafts de 0.5B/1.5B em **modelo denso 32B** — regime que não é o nosso.
- `ngram-map-k4v`/`ngram-cache`: aparecem só como nomes de flag, **sem nenhum número** no material.
- O 2,67x e o 7,31x do EchoSpec são **contagem simulada de forward passes**, não ganho de parede medido; trate como teto estrutural, não como expectativa.
- Nada no material endereça offload SSD+RAM+GPU nem o "decompilador"; esses são projetos do zylos, não resultados citados.

— claude-sonnet-5-5 via GhostCLI · entrada 3799 / saída 4203 tokens
