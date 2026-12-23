<!-- modelo: gpt-6-astra -->
# Kernels: o que fazer, de quem copiar, e como provar no PC do usuário

## 1. O que fazer

O tema é kernels, mas a decisão real é outra: **o kernel certo é o que o planejador (81.4) manda para o lugar certo**. No PC do usuário — i5-13420H (8 núcleos, AVX2, sem AVX-512), 23,7 GB de RAM, RTX 3050 Laptop 6 GB (sm_86), Windows11, placa atrás de uma trava de um processo por vez — o gargalo não é a conta, é mover os pesos. O motor em Rust deve ter três caminhos, e nenhum deles é "o melhor kernel do mundo":
1. **CPU AVX2 para o que não cabe na placa.** Experts em 4 bits, dequantização com `_mm256` (o padrão do `PowerInfer`/`dpbusd`), e o `topKSubset` do MNN portado para AVX2 em blocos de 8. O `dequant_row` escalar do MNN é o exemplo do que evitar.
2. **GPU sm_86 para o que cabe.** GEMV de warp com WMMA FP16 (padrão do `IndexedLinear` do MNN), tile 32×64, K em blocos de 16, layout local `[K, N+1]`. Prefill em chunks de 512 sem materializar logits do vocabulário (crítico com 6 GB). CUDA Graph só com B==1 e 1≤T≤6, com `clone_state()` → capture → `restore_state()`.
3. **SSD sob demanda para a tabela Engram (~20 B, ~10 GB a 4 bits, só camada 2).** Cache das linhas mais usadas, lidas do SSD quando pedidas — não tudo na placa, não tudo na RAM.

O sampler é parte do kernel: top-k=40 **sempre primeiro**, depois topP/minP sobre 40 valores, não sobre 151.936. E o tokenizer BPE deixa de ser O(L²) com `std::string` por fusão: fila de prioridade + Aho-Corasick.
## 2. De quem copiar (e o que discordar do dossiê)

- **llama.cpp (MIT)** — gabarito de paridade: `--ple`, `-ot per_layer_token_embd=CPU`, `-lm mmap -lzm on`, `-ctk/-ctv q8_0`, `--spec-type draft-mtp`, `test-backend-ops.cpp`. Discordância: o dossiê diz que o MTP "não rende" no llama.cpp — certo, mas a causa é a cabeça não treinada, não o motor. O QUASAR mede 83% de aceitação e 3,46 tokens/passo com cabeça treinada. **O motor não decide; a cabeça decide.**
- **MNN (Apache-2.0)** — máscara de atenção com cache por shape, `BlockDiagonal` + `uniformBoundaries()` para batching/chunked prefill, e o GEMV WMMA. Discordância: o dossiê trata o MNN como "sem kernel AVX2" — verdade, mas o padrão a copiar é o `topKSubset` em blocos de 8, não o motor inteiro.
- **PowerInfer (AVX2, Windows testado)** — `dpbusd` para o caminho CPU. Discordância: o dossiê cita 8,1–9,3× isolado, mas só 2,4–5,2% no fim a fim (Bulut421). **Kernel rápido não é motor rápido.** O prefetch de experts na segunda stream vale mais que o kernel.
- **loopy (MIT/Apache)** — gabarito de paridade em Rust, especificação completa do Qwen4-35B-A3B. **qvac-grid (Apache-2.0)** — segunda fonte independente (PLE, QSA, Gated DeltaNet, MTP).
- **LiteRT do Google (Apache 2.0, bb5f52c3)** — não entra inteiro (é C++, a parte Rust não usa a placa pelo caminho NVIDIA no Windows). Entra como origem da F81: 81.1 (gabarito), 81.4 (planejador), 81.5 (regra do rascunho), 81.6 (busca de bits), 81.8 (arquivo que não se estraga).

## 3. Número esperado e contra qual variante publicada

**Contra o candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces`, CC-BY-4.0; GGUF sem a tabela Engram, via `--ple`; KV q8_0; **sem benchmarks no cartão**):

- **Velocidade:** o candidato não publica tok/s. Nosso alvo: **≥ 15% mais rápido no prefill de 8k** (critério do 81.7) e decode medido no PC real, com a trava de um processo por vez. Se o 81.7 não mostrar ganho, ele é descartado — o llama.cpp já faz parte disso.
- **Qualidade:** o candidato não publica nota. Nosso alvo: **GPQA-Diamond ≥ 81,8%** (o Q4_K_M do Qwen4 empata com o original) e **Terminal-Bench ≥ 77,1%** (Swift-Qwen4, com 48% menos tokens). Se não bater, não é estado da arte — é só mais um GGUF.
- **Bits:** o candidato usa LoRA rank 32 em 3 tipos de tensor. Nós treinamos **mais tensores** (roteador descongelado + tabela Engram), com **vários professores** (Opus, Fable, Sonnet, GPT-6 Astra) e **português** como portão — o candidato não tem benchmarks nem português.

## 4. Principal risco

**Nenhum número foi medido no PC do usuário.** Todos os números do dossiê vêm de RTX 4090/5090, H100, B200, A100, Apple M4/M5, EPYC 9555 ou um `i5-12490F` + RTX 3060 8 GB. O `sm_86` atende WMMA, mas o teto de ~2 GiB por banco e a folga de 512 MB do planejador (81.4) são estimativas. E a placa já deu tela azul: se o planejador errar a folga, o motor trava. **O risco não é o kernel — é o plano de memória.**

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)
1. **81.1 — Paridade por camada:** motor e gabarito rodam a mesma entrada; erro máximo pré-definido (0,001 nas contas de precisão normal). Um erro posto de propósito deve ser apontado na camada certa. Se o gabarito e o motor divergirem sem apontar a camada, o trabalho está errado.
2. **81.2 — Alarme palavra por palavra:** comparar a lista das 32 próximas palavras antes e depois de cada mudança. Reprova se a lista muda além do limite, se o texto se separa antes da oitava palavra, se entra em repetição, se a velocidade cai mais de 7% ou se a memória cresce mais de 256 MB. Uma compressão exagerada de propósito deve reprovar.
3. **81.3 — Conversa limpa:** mesma pergunta, duas conversas seguidas, sem fechar o programa. Se a segunda sair diferente, sobrou algo da primeira.
4. **81.4 — Planejador:** nenhum plano simulado invade a folga de 512 MB; no PC, o uso real fica no máximo 10% diferente do previsto.
5. **81.5 — Rascunho justo:** 20 perguntas repetidas na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara. Na CPU, 86% de aproveitamento ainda deixou o motor mais lento — **a velocidade decide, não a taxa**.
6. **81.6 — Busca de bits:** a receita final muda menos as respostas que o 4 bits por igual (medido pelo 81.2), com o arquivo no máximo 10% maior.
7. **81.7 — Leitura longa:** 8k palavras pelo menos 15% mais rápidas no PC, com as mesmas respostas. Se não, descartado.
8. **81.8 — Arquivo que não se estraga:** interromper a gravação em vários pontos, inclusive na troca, sempre deixa um arquivo inteiro e utilizável.
## 6. O que roda em cada faixa de máquina

- **(A) 8 GB de RAM, sem placa:** só CPU AVX2, experts em 4 bits, Engram no SSD. Decode lento, mas funcional. O `PowerInfer` é o modelo a seguir.
- **(B) 16 GB sem placa ou placa pequena:** CPU AVX2 + GPU pequena para os tensores densos (atenção, roteador, especialista compartilhado em 8 bits). Experts em 4 bits na RAM. O planejador (81.4) decide o que vai para a placa.
- **(C) 24 GB + placa de 6 GB (o PC do usuário):** o alvo. Placa para os tensores densos + experts quentes; RAM para experts frios; SSD para a Engram. Trava de um processo por vez. CUDA Graph só B==1. **É aqui que tudo é medido.**
- **(D) 32–64 GB, placa de 12–24 GB:** tudo na placa, Engram em RAM, prefill em chunks maiores. O NVFP4 só entra aqui (Blackwell, sm_120/sm_121) — na 3050 ele é só compactação de pesos, sem ganho de tensor core.

## Como os professores entram (GhostCLI)

- **Gerar dados:** Opus e Fable geram traços de codificação e depuração (como o `fable-5-coding-and-debugging-traces`, CC-BY-4.0); Sonnet gera português e ferramentas.
- **Destilar:** o professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo sem ver a resposta, gerando sozinho (on-policy). Um "freio" puxa de volta quando ele erra cedo. Mantém 93% da nota em matemática difícil (treino comum: 53%).
- **Julgar:** juiz cego com nota média (32 vitórias, média 7,07 vs 24, média 6,77); teste de contaminação de idioma (300 perguntas JA + 27 estrangeiras). O `Kreflux-Reward-9B` (9B, ~15–16 GB em bf16) é juiz offline — **não cabe na 3050**, serve como modelo de decisão para Best-of-N/curadoria DPO.
- **Revisar:** Opus 5.5 e Fable 5.2 revisam cada pacote de fatos, marcando [MEDIDO] vs [ALEGADO].

## O que medimos para provar que chegamos ao estado da arte

1. **Paridade de logits** (llama.cpp como referência, `test-backend-ops.cpp`): KLD sobre gate wikitext em 100 chunks, top-1 do gate ~92,5%.
2. **Qualidade:** Terminal-Bench 2.1 (70,1% → 77,1% com 48% menos tokens no Swift-Qwen4), GPQA-Diamond (81,8% no Q4_K_M), AIME 2025 (90,0%), LiveCodeBench v6 (36,0% → +14,0).
3. **Velocidade no PC real:** tok/s de decode e prefill medidos no i5-13420H + RTX 3050 6 GB, com a trava de um processo por vez e a tabela Engram no SSD. **Nenhum número do material substitui essa medição.**4. **Memória:** pico de RAM/VRAM, máscara de atenção em `cu_seqlens`, e o plano de 81.4 dentro da folga de 512 MB.
5. **Robustez:** 81.2 (lista das 32 próximas palavras), 81.3 (duas conversas seguidas, mesma resposta), 81.8 (interromper a gravação em vários pontos e sempre ter um arquivo utilizável).

**O que ainda não sabemos:** se a receita de 4 bits preserva a qualidade do MoE de 35B no nosso PC; se o rascunho MTP rende com a cabeça treinada; e se a tabela Engram de ~20 B cabe no SSD sem travar. São perguntas de medição, não de teoria — e o plano acima é feito para respondê-las uma por uma.

---
*Fontes: github.com/ggerganov/llama.cpp (MIT), github.com/ikawrakow/ik_llama.cpp (MIT), github.com/alibaba/MNN (Apache-2.0), itsthecsguy/loopy (MIT/Apache), tetherto/qvac-grid (Apache-2.0), marcin-titkin/dynamic-engram-engine (Apache-2.0), google-ai-edge/litert (Apache 2.0, bb5f52c3), qwen4-proprio-2026-12-19.md, relatorio-litert-repo-2026-12-23.md. Nenhum número foi inventado; todos os números do material são ponto de partida, não promessa.*

— gpt-6.3-astra via GhostCLI · entrada 14215 / saída 3001 tokens
