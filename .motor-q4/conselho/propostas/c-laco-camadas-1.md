<!-- modelo: gpt-6-astra -->
# Laço de camadas — proposta para o nosso Qwen4

## 1. O que fazer

**Não usar LoopRes como truque de inferência. Usá-lo como método de treino do nosso próprio Qwen4-35B-A3B, em duas camadas:**

1. **Camada de treino (Etapa D, F81.1):** prelude 1× + core em loop + coda, com keys treináveis por saída de loop e janela W sobreos últimos loops. O motor em Rust (81.1) é o gabarito que prova que cada loop calcula certo antes de qualquer medição de qualidade.
2. **Camada de inferência (81.5):** só ligar o laço quando a medição no PC confirmar ganho — regra justa: queda maior que a variação normal (5 pontos ou o desvio, o maior) reprova. O MTP (83% de aceitação, 3,46 tokens/passo) continua sendo o primeiro rascunhador; o laço de camadas é o segundo, não o substituto.

**Onde o laço entra no nosso Qwen4:** nas 30 camadas recorrentes Gated DeltaNet (o "core"), não nas 10 de atenção esparsa. A tabela Engram (só camada 2, ~20,5B params, ~10 GB a 4 bits) fica fora do loop — lê-se do SSD sob demanda, com cache das linhas mais usadas (81.4). O roteador MoE (256 especialistas, 8 ativos + 1 compartilhado) fica congelado no laço: o laço refina a representação, não re-rota.
**O que NÃO fazer:** não copiar o LoopFold (1,4B, −46% de latência) como promessa — é outro método, sem MoE de 256 especialistas. Não usar kernels Triton/flash-attn nem mini-sglang: o motor é Rust, AVX2, i5-13420H.
## 2. De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|
| **LoopRes** (repo de pesquisa) | prelude/core/coda, keys treináveis por saída de loop, janela W, baseline `sft.yaml` idêntico ao método | verificar no repo (não citado no dossiê) |
| **LiteRT** (google-ai-edge/litert) | gabarito de referência em Rust (81.1), `moe_placement.h` (81.4), `nvguard.toml` [acceptance] (81.5), `auto_quant` (81.6), `int4_block_gemv.h` (81.7), `persistent_weight_cache.cc` (81.8) | Apache-2.0 |
| **Qwen4 oficial** | config: 40 camadas (30 DeltaNet + 10 esparsas), 256 especialistas, PLE na camada 2, cabeça MTP de 1 camada | — |
| **Candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` | ponto de partida: LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, KV q8_0, sem tabela Engram (via `--ple`) | Apache-2.0; dados CC-BY-4.0 |

## 3. Número esperado e contra qual variante**Não há número prometido para o nosso PC — e isso é proposital.** O dossiê é honesto: LoopRes mede +29,1% sobre SFT no Qwen3-1.7B-Base a 2× de compute (6 modelos, 3 famílias, até 30B, 9 benchmarks de math/code), mas sem tokens/s, sem VRAM, sem hardware nomeado. O candidato prioritário tem **zero benchmarks no cartão** — é ponto de partida, não vencedor.
**Meta de prova (não de promessa):** o nosso Qwen4 com laço deve bater o candidato em **GPQA-Diamond** (thinking off, ordem original) e **Terminal-Bench 2.1** (padrão: 70,11% → 77,12% com −48,2% de tokens no Swift-Qwen4), com **MMLU-Pro** não caindo mais que 0,4 ponto (padrão Swift: 84,9 → 84,5). Velocidade: só conta se o 81.5 confirmar ganho no i5-13420H; senão, o laço fica desligado por padrão.
## 4. Principal risco

**O laço custa velocidade e pode não pagar no hardware real.** O adapter em loop medido (Cedriceuh/freetoken-rdna3) tem −46…−49% de thinking tokens, mas é ~1,8× mais lento em matemática e −24% tok/s a T=2. No nosso PC, a leitura de 8 mil tokens fica entre 31 e 46 tok/s (CPU) e uma conversa de 8 mil levou 4,9 minutos até a primeira palavra. **Se o laço não passar no 81.5 (queda > variação normal), ele não entra no padrão** — a qualidade tem que compensar o dobro de compute, e o 81.2 (alarme palavra por palavra) é o juiz.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)
1. **81.1 — Gabarito:** cada peça do laço bate com a referência Rust dentro de erro máximo pré-definido (0,001 nas contas de precisão normal); um erro posto de propósito é apontado na camada certa.
2. **81.2 — Alarme palavra por palavra:** duas execuções da mesma versão passam sem aviso; compressão exagerada de propósito é reprovada (lista de 32 próximas palavras muda além do limite, texto se separa antes da 8ª palavra, repetição, velocidade −7%, memória +256 MB).
3. **81.3 — Conversa limpa:** mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta.
4. **81.5 — Regra justa:** 20 perguntas repetidas não disparam alarme; piora de 10 pontos posta de propósito dispara.
5. **81.6 — Busca de bits:** a receita automática muda as respostas menos que o 4 bits por igual, com arquivo no máximo 10% maior.
6. **81.7 — Leitura longa:** leitura de 8 mil tokens fica ≥15% mais rápida no PC, com as mesmas respostas; senão, descarta-se.

## 6. O que roda em cada faixa de máquina
| Faixa | Configuração | O que roda |
|---|---|---|| **A** — 8 GB RAM, sem placa | Qwen4 em 4 bits, Engram no SSD, MTP desligado | Motor base Rust; laço desligado (sem compute para 2×) |
| **B** — 16 GB, sem placa ou placa pequena | Qwen4 em 4 bits, Engram no SSD, MTP ligado | Laço só nas camadas DeltaNet, 1 iteração extra, medido por 81.5 |
| **C** — 24 GB + RTX 3050 6 GB (PC do usuário) | Planejador 81.4: especialistas quentes na placa (folga 512 MB), resto na RAM; Engram no SSD | Laço completo com 81.1–81.8; MTP primeiro, laço segundo |
| **D** — 32–64 GB, placa 12–24 GB | Tudo em RAM/VRAM, Engram em cache | Laço com janela W completa, busca de bits 81.6, treino de novos LoRA |

## 7. Professores GhostCLI — papéis e o que medimos
| Modelo | Papel | O que faz |
|---|---|---|
| **Claude Fable 5.2-Flash** | Geração de dados | Traços de codificação/debugging (CC-BY-4.0), leitura em massa (7 lotes), classificação |
| **Opus 5.5** | Julgamento e revisão | Revisão crítica (8 apontamentos, todos tratados), juiz de qualidade |
| **GPT-6 Astra** | Professor de reserva | Entradas menores, onde Fable/Opus falham por HTTP 524 |
| **Sonnet** | Professor de reserva | Idem; usado na síntese do dossiê |

**Estado da arte — o que medimos:** GPQA-Diamond (thinking off), Terminal-Bench 2.1, MMLU-Pro, e a bancada de 66 páginas → 450 mecanismos → 70 funcionalidades com classificação na GhostCLI. O laço só é "estado da arte" se vencer o candidato prioritário nesses números **e** passar nos portões 81.1–81.8 no PC real.

---*Proposta em português simples, ~900 palavras. Fontes: dossiê r-laco-camadas-0.md, qwen4-proprio-2026-12-19.md, relatorio-litert-repo-2026-12-23.md. Nenhum número novo inventado — onde o PC não mediu, digo que não mediu.*

— gpt-6.3-astra via GhostCLI · entrada 9180 / saída 2014 tokens
