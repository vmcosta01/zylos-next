<!-- modelo: claude-sonnet-5-5 -->
# Rascunho — proposta para o nosso Qwen4-35B-A3B

## 1. O que fazer

**Não começar pelo DFlash2 nem pelo EAGLE.** Começar pelo que já está dentro do modelo: a cabeça MTP (1 camada, ~2 B de parâmetros, Q8_0 = 2,01 GB). Em CPU AVX2, o ganho medido é modesto mas real: 8,92 → 12,64 tok/s (×1,42, i5-8400, g007a). Em GPU de desktop, 122,3 → 177,7 tok/s (aceitação 0,80, g020a). A regra de decisão é a velocidade, não a aceitação: na CPU, 86% das palavras do rascunho foram aproveitadas e mesmo assim o motor ficou mais lento (81.5). Por isso, o rascunho é um **módulo com liga/desliga por faixa de máquina**, não uma promessa global.**Depois, um segundo rascunho de difusão (DFlash2) treinado para o nosso Qwen4**, não copiado de outro modelo. O DFlash2 em Qwen3.6-35B-A3B atinge accept length 6,954 (GSM8K) e 7,629 (MATH-500) com block=16 (arXiv 2602.06036); em Qwen4-35B-A3B, RadixArk mediu pooled 4,354 (T=1,0) / 4,664 (greedy). Em 5090 laptop, 374,4 tok/s single-request vs 315,8 do MTP (lifeidle). Em B200, 355 tok/s single-user, 4.050 tok/s em batch 64 (arXiv 2612.17856). Em 6 GB de VRAM, o drafter de 0,79 GB (BF16) ou 0,43 GB (Q8_0) compete com o alvo — por isso o DFlash2 só entra na faixa C/D, e só depois de medido no PC real.

**Terceiro nível: n-gramas como fallback.** O MNN (`ngram_cache_update`, `ngram_cache_search`) mostra que n-gramas de tamanho 1–8 explicam 79% / 68% dos tokens top-1 (arXiv 2407.12034). Na prosa, a aceitação do MTP cai para 26–36% (MichaelS1011) — aí o n-grama barato, sem modelo extra, pode vencer. ANPD (arXiv 2404.08698) chega a 3,67× em LLaMA. Custo: até 8 lookups/token, loop O(nº de continuações) sem SIMD (m032).

**O rascunho é o primeiro lugar onde o 81.1, 81.2, 81.5 e 81.7 se encontram:** o gabarito em Rust (81.1) prova que a verificação está certa; o alarme 81.2 (top-32, divergência antes da 8ª palavra, repetição, queda >7% ou +256 MB) prova que o rascunho não muda a qualidade; 81.5 decide ligar/desligar pela velocidade; 81.7 (agrupar por especialista, buscar uma vez) é o que faz o DFlash2 valer a pena em leitura longa.
## 2. De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|
| **ggml-org/Qwen4-35B-A3B-GGUF** | Cabeça MTP já no checkpoint (blk.40) | MIT |
| **z-lab/dflash** (arXiv 2602.06036) | DFlash2: difusão em bloco, 1 forward para o bloco inteiro | Apache-2.0 |
| **RadixArk/Qwen4-35B-A3B-Dflash2** | Accept length por tarefa (GSM8K 5,535 / MATH-500 5,017 / HumanEval 4,519) | Apache-2.0 |
| **SafeAILab/EAGLE** (arXiv 2406.14948) | Árvore de tokens com features ocultas — referência de aceitação 3,76 (Devaney) | MIT |
| **MNN `ngram.hpp`** (arXiv 2407.12034) | Cache de n-gramas 1–8, `count × key_len` | Apache-2.0 |
| **LiteRT / google-ai-edge** (bb5f52c3) | 81.1 (gabarito), 81.5 (regra de velocidade), 81.7 (agrupar por especialista) | Apache-2.0 |

## 3. Número esperado e contra qual variante publicada

**Meta no PC do usuário (i5-13420H + RTX 3050 6 GB, 23,7 GB DDR5, Windows 11):** ≥1,4× sobre o baseline sem rascunho (padrão medido em CPU, g007a), aceitação ≥0,80 em prosa e ≥0,85 em código (padrão g020a). **Contra o candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces`, CC-BY-4.0; GGUF sem tabela Engram, via `--ple`; KV q8_0; **sem benchmarks no cartão**): nosso rascunho deve bater o accept length dele em prosa (ele não publica nenhum) e manter GPQA ≥81,8% (padrão Q4_K_M do QUASAR) com a tabela Engram no SSD.

## 4. Principal risco

**O rascunho ser mais lento que o alvo.** Na CPU, 86% de aceitação ainda deixou o motor mais lento (81.5). Se o drafter de difusão (0,43–0,79 GB) disputar VRAM com o alvo em 6 GB, o ganho some. Por isso: 81.4 (planejador de colocação, folga de 512 MB) decide antes de carregar; 81.5 só liga o rascunho se a velocidade subir; 81.8 garante que o arquivo de 20+ GB não se estrague ao trocar de rascunho.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)

1. **81.1:** gabarito Rust vs motor rápido — cada peça dentro do erro pré-definido (0,001 nas contas de precisão normal); um erro posto de propósito é apontado na camada certa.2. **81.2:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada (lista top-32 muda além do limite, divergência antes da 8ª palavra, repetição, queda >7% ou +256 MB).
3. **81.3:** mesma pergunta, duas conversas seguidas, sem fechar o programa — resposta idêntica (sem sobra de estado).
4. **81.5:** 20 medições repetidas na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara. Na CPU, a velocidade decide — não a aceitação.5. **81.7:** leitura de 8 mil palavras ≥15% mais rápida no PC, com as mesmas respostas.
6. **Qualidade:** GPQA ≥81,8%, GSM8K/MATH-500 accept length ≥4,5, 60 tarefas + 240 de regressão (SelfForge).

## 6. O que roda em cada faixa de máquina
| Faixa | Rascunho | Por quê |
|---|---|---|
| **A — 8 GB RAM, sem placa** | MTP nativo (n_max 2) + n-gramas; sem DFlash2 | Sem VRAM para drafter extra; 81.1/81.5 decidem ligar ou não |
| **B — 16 GB, sem placa ou placa pequena** | MTP + n-gramas; DFlash2 só se 81.4 couber com folga de 512 MB | CPU AVX2 é o gargalo; ganho esperado 1,2–1,4× |
| **C — 24 GB + RTX 3050 6 GB (PC do usuário)** | MTP primeiro; DFlash2 treinado para o nosso Qwen4 depois de medido (81.4/81.5) | 6 GB é o aperto: drafter 0,43 GB (Q8_0) compete com o alvo |
| **D — 32–64 GB, placa 12–24 GB** | DFlash2 block=16 + EAGLE-3 como referência de aceitação | Aqui os números de B200/H200 (1.116,3 tok/s) começam a fazer sentido |

**Papéis dos professores (GhostCLI):** Opus 5.6 = juiz principal (qualidade, português, regressão, promoção de versão); Fable 5.2 = gerador de dados (prompts, traços de código, casos de teste); Sonnet 5.5 = revisora (código, consistência, regressões); GPT-6 Astra = segundo juiz (código, matemática, agente). **Medimos:** velocidade (tok/s com/sem rascunho, prosa/código/matemática), aceitação por tarefa, GPQA, e o portão de português (corpus dourado) — sem ele, a destilação pode piorar o português.
**Ordem:** 81.1 primeiro (sem ele, nada é confiável), depois 81.2 e 81.3 (alarmes), depois 81.4 e 81.8 (motor), depois 81.7, 81.5 e 81.6 (otimização). Cada etapa só avança se a medição no PC confirmar o ganho — números de GPU de datacenter são ponto de partida, não promessa.

— claude-sonnet-5-5 via GhostCLI · entrada 10166 / saída 2245 tokens
