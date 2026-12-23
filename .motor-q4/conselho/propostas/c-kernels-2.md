<!-- modelo: claude-sonnet-5-5 -->
# Kernels: o que fazer, de quem copiar, e como provar

## 1. O que fazer

O gargalo não é a conta, é **mover os pesos**. Em decode de MoE com offload, o kernel de dequantização AVX2 isolado rende 8,1–9,3×, mas só 2,4–5,2% no fim a fim (Bulut421, [MEDIDO]). O que decide é o **scheduler**: prefetch de experts na segunda stream, máscara esparsa, e o planejador 81.4 que decide o que fica na placa, na RAM ou no SSD. O motor é Rust, o gabarito é Rust (81.1), e o kernel é a última coisa a otimizar — depois que o plano de memória estiver certo.

**O que eu faço diferente do dossiê:** não copiar o GEMV WMMA do MNN como padrão único. Em sm_86, WMMA FP16 ajuda, mas o teto de ~2 GiB por banco e os 6 GB da 3050 forçam fatiar. O padrão que eu proponho é: **GEMV de warp com WMMA FP16 para decode (T≤4), tile 32×64 se `T*K ≥ 8*E`, senão 8×32, K em blocos de 16** — e na CPU, `dequant_row` AVX2 com `_mm256` (não o escalar do MNN). Na CPU, o `dpbusd` do PowerInfer é o caminho real para o que não cabe na placa.
## 2. De quem copiar
| Peça | Fonte | Licença |
|---|---|---|
| Scheduler de 48 graphs, prefetch | `Indras-Mirror/Strata` 0.1.77 | binário, sem fonte auditável — copiar a ideia, não o código |
| Máscara esparsa, `cu_seqlens`, cache por shape | `alibaba/MNN` | Apache-2.0 |
| GEMV WMMA sm_86 | `alibaba/MNN` `IndexedLinear` | Apache-2.0 |
| `dpbusd` AVX2, caminho CPU | `PowerInfer` | — |
| Gabarito de paridade | `itsthecsguy/loopy` (MIT/Apache) + `tetherto/qvac-grid` (Apache-2.0) | — |
| Referência de quantização | `ggerganov/llama.cpp` (MIT), `ikawrakow/ik_llama.cpp` (MIT) | — |
| Planejador, arquivo atômico, alarmes | `google-ai-edge/litert` (Apache 2.0, bb5f52c3) | — |

**Discordo do dossiê:** o `llama.cpp` não é "o melhor hoje" por nostalgia — é o único com `--ple`, `-ot per_layer_token_embd=CPU`, `-lm mmap -lzm on`, `-ctk/-ctv q8_0`, `--spec-type draft-mtp` e `--lora-scaled` [MEDIDO]. Mas o NVFP4 dele é Blackwell-only (sm_120/sm_121) e **não roda na 3050**. O ganho real da 3050 vem de INT4/AVX2, não de FP4. E o MTP do llama.cpp não rende (arXiv 2612.17856) porque usa a cabeça do modelo; o QUASAR mede 83% de aceitação e 3,46 tokens/passo porque **treina a cabeça**. Depende do treino, não do motor.

## 3. Número esperado e contra qual variante

**Contra o candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces`, CC-BY-4.0; GGUF sem Engram, via `--ple`; KV q8_0; **sem benchmarks no cartão**):- **Velocidade:** meta de **15%+ de ganho de prefill** (81.7) sobre o llama.cpp no PC real, com as mesmas respostas. Na CPU, a leitura fica entre 31 e 46 tok/s e 8k leva 4,9 min até a primeira palavra — o agrupamento por especialista é o que ataca isso.
- **Qualidade:** o candidato não tem números. Nós publicamos: GPQA-Diamond, Terminal-Bench 2.1, LiveCodeBench v6, e nota em português (corpus dourado 68.1). Meta: manter 93% da nota em matemática difícil após treinar português (SDS), contra 53% do treino comum.
- **Bits:** 81.6 busca automática — tudo em 4 bits, devolve 8 bits só às partes frágeis (roteador, atenção, especialista compartilhado, embeddings). Meta: mudar menos as respostas que o 4 bits por igual, com arquivo no máximo 10% maior.

## 4. Principal risco
**Nenhum número foi medido no PC-alvo.** Todos vêm de RTX 4090/5090, H100, B200, A100, Apple M4/M5, EPYC 9555. O i5-13420H (AVX2, sem AVX-512) e a RTX 3050 6 GB (sm_86) podem inverter a ordem de importância: o link PCIe do laptop é mais lento, o WDDM atrapalha a pinagem de arena, e a tabela Engram de ~20,5 B (~10 GB a 4 bits, só camada 2) precisa de cache de linhas mais usadas — hipótese, não medição. Se o prefetch falhar, o kernel mais rápido não salva nada.

## 5. Como provar na bancada
**Critério que falharia se o trabalho estivesse errado:**
1. **81.1 — Paridade por camada:** gabarito Rust lento vs. motor rápido, mesma entrada. Erro máximo pré-definido (Google usa 0,001 nas contas de precisão normal). Um erro posto de propósito deve ser apontado na camada certa. Se o motor passar no texto final mas falhar numa camada, reprova.
2. **81.2 — Alarme de piora:** comparar a lista das 32 próximas palavras antes e depois de cada mudança. Reprova se: lista muda além do limite, texto se separa antes da oitava palavra, entra em repetição, velocidade cai >7%, ou memória cresce >256 MB. Uma compressão exagerada de propósito deve reprovar.
3. **81.3 — Conversa limpa:** mesma pergunta, duas conversas seguidas, sem fechar o programa. Se a segunda sair diferente, sobrou estado da primeira. Também é teste de privacidade.
4. **81.4 — Planejador:** nenhum plano simulado invade a folga de 512 MB; no PC, uso real no máximo 10% diferente do previsto.
5. **81.5 — Rascunho justo:** só reprova se a queda passar de 5 pontos ou da variação normal, o que for maior. Mínimo 3 perguntas, meta 20. Na CPU, 86% de aproveitamento ainda deixou o motor mais lento — **a velocidade decide, não a taxa**.6. **81.7 — Prefill:** 8k palavras pelo menos 15% mais rápido no PC, com as mesmas respostas. Se não mostrar ganho, o item é descartado.
## 6. O que roda em cada faixa

| Faixa | O que roda |
|---|---|
| **A) 8 GB sem placa** | Qwen4 em 4 bits só na CPU (AVX2, `dpbusd`), Engram no SSD sob demanda, KV q8_0. Sem MTP, sem especulação. Velocidade: prefill 31–46 tok/s (medido em CPU). |
| **B) 16 GB sem placa ou placa pequena** | CPU + SSD, com cache de linhas Engram mais usadas. Planejador 81.4 coloca só os experts quentes na placa. |
| **C) 24 GB + placa de 6 GB (PC do usuário)** | Placa: experts quentes + atenção + GatedDeltaNet. RAM: experts frios + KV. SSD: Engram (~10 GB a 4 bits) + resto. Trava de um processo por vez (a placa já deu tela azul). CUDA Graph só com B==1, 1≤T≤6. |
| **D) 32–64 GB, placa de 12–24 GB** | Tudo na placa ou RAM+placa, sem SSD no caminho crítico. NVFP4 só se sm_120+ (Blackwell); em sm_86, INT4/AVX2 continua sendo o caminho. |

## 7. Como os professores entram (GhostCLI)

- **Gerar dados:** Opus e Fable geram traços de codificação e debugging (como o `fable-5-coding-and-debugging-traces`, CC-BY-4.0). Sonnet gera dados de português e de ferramentas. GPT-6 Astra revisa.
- **Destilar:** professor é o próprio modelo vendo a resposta certa; aluno é o mesmo modelo sem ver a resposta, gerando sozinho (on-policy, SDS). Freio puxa de volta quando erra cedo. Meta: manter 93% da nota em matemática difícil.- **Julgar:** juiz cego com nota média (32 vitórias, média 7,07 vs 24, média 6,77). `Kreflux-Reward-9B` (9B, ~15–16 GB em bf16) é o modelo de decisão para Best-of-N/curadoria DPO — **não cabe na 3050**, serve como juiz offline.
- **Revisar:** Opus 5.5 e Fable 5.2 revisam cada pacote de fatos, marcando [MEDIDO] vs [ALEGADO].

**O que medimos para provar estado da arte:** paridade kernel a kernel (81.1), taxa de aceitação do MTP >83% com velocidade como critério final (81.5), nota em português sem queda em matemática difícil (SDS), tok/s no PC real com regra de 81.2, e zero regressões no laço de 240 tarefas (SelfForge: 189/240 contra 174/240 do original).

**O que ainda não sabemos:** se a receita de 4 bits preserva a qualidade do MoE de 35B no nosso PC; se o MTP rende com a cabeça treinada; e se a Engram de ~20 B cabe no SSD sem travar. São perguntas de medição, não de teoria.

— claude-sonnet-5-5 via GhostCLI · entrada 14247 / saída 2357 tokens
