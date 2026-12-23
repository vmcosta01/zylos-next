# ATA — Conselho de Kernels

**Presidente:** Claude Fable 5.2. **Tema:** kernels para o nosso Qwen4-35B-A3B em 4 bits. **Respostas:** 6 de 12 convidados; 4 não existem mais no catálogo. **Propostas com revisão ERRO_GRAVE: 3** (Nemotron 3.5 Super VL 120B, Qwen4-35B-A3B e Laguna XS 2.1) — os números delas só valem como opinião, não como fato. As outras 3 (Opus 5.5, GPT-6 Astra, Sonnet 5.5) não tiveram revisão grave.
## (1) DECISÃO e motivo

**Decisão:** motor próprio em Rust, com três caminhos — CPU AVX2 para o que não cabe na placa, GPU sm_86 para o que cabe, SSD sob demanda para a tabela Engram — e o planejador 81.4 decidindo, antes de carregar, o que vai para cada lugar. Começa pelo gabarito lento 81.1, depois os alarmes 81.2/81.3, depois 81.4/81.8, e só então 81.7, 81.5 e 81.6, cada um só continua se a medição no PC confirmar ganho.

**Motivo:** o gargalo não é a conta, é mover os pesos. O kernel de dequantização AVX2 isolado rende 8,1–9,3×, mas só 2,4–5,2% no fim a fim (Bulut421, medido). Nenhum número do material foi medido no PC do usuário (i5-13420H + RTX 3050 6 GB): todos vêm de RTX 4090/5090, H100, B200, A100, Apple M4/M5, EPYC 9555 ou de um i5-12490F com RTX 3060 8 GB. Logo, copiar kernel rápido sem scheduler de offload e sem trava de um processo por vez na placa é inútil. O LiteRT do Google não entra inteiro (é C++, a parte Rust não usa a placa pelo caminho NVIDIA no Windows, e não há medição do Qwen4-35B em 6 GB); entra como origem da fase F81.
## (2) De quem copiamos e licença- **llama.cpp** (MIT): gabarito de paridade de logits, GGUF, Q4_K_M, `--ple`, `-ot per_layer_token_embd=CPU`, `-lm mmap -lzm on`, `-ctk/-ctv q8_0`, `--spec-type draft-mtp`, `--lora-scaled`, `test-backend-ops.cpp`, `imatrix`.
- **loopy** (MIT/Apache): segunda referência de paridade em Rust, especificação completa do Qwen4-35B-A3B.- **qvac-grid** (Apache-2.0): segunda fonte independente das fórmulas (PLE, QSA, Gated DeltaNet, MTP).
- **LiteRT** (Apache 2.0, bb5f52c3): origem da F81 — `*_reference.h`, `ple_tail.h`, `moe_placement.h`, `persistent_weight_cache.cc`, `auto_quant`, `guard`.- **MNN** (Apache-2.0): máscara de atenção com cache por shape, `BlockDiagonal` + `uniformBoundaries()`, GEMV WMMA sm_86 (`IndexedLinear`), `topKSubset` em blocos de 8.
- **PowerInfer**: `dpbusd` AVX2 para o caminho CPU — **licença a confirmar no repositório antes de copiar**.
- **QUASAR-QAT** (Apache-2.0, arXiv 2608.13966): corte de 15 opções por grupo de 128 pesos, com peso aos números mais sensíveis.
- **SDS** (arXiv 2608.07935) e **AES** (arXiv 2611.11901): destilação on-policy e encurtamento de raciocínio.
- **SelfForge**: laço com portões (60 tarefas + 240 de regressão).
- **dynamic-engram-engine** (Apache-2.0): threads passivas (7,3–7,7 tok/s contra o modo que gira).
- **Strata 0.1.77**: ideia do scheduler (48 graphs, prefetch) — binário CUDA 13.0, sem fonte auditável; copiar a ideia, não o código.
- **Candidato a bater:** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces`, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via `--ple`; KV q8_0; **sem benchmarks no cartão**).

## (3) Número-alvo e contra qual variante

**Contra o candidato prioritário** (sem benchmarks publicados) e contra o **llama.cpp Q4_K_M** (baseline reproduzível):

- **Qualidade:** GPQA-Diamond ≥ 81,8% (o Q4_K_M do Qwen4 empata com o original) e Terminal-Bench 2.1 ≥ 77,1% (Swift-Qwen4, com 48% menos tokens). São metas, não promessas — o candidato não tem número para comparar.
- **Velocidade:** leitura de 8 mil palavras pelo menos 15% mais rápida que os 4,9 minutos medidos na CPU (81.7), com as mesmas respostas. Se não mostrar ganho, o item é descartado.
- **Memória:** plano 81.4 dentro da folga de 512 MB; uso real no PC no máximo 10% diferente do previsto.
**Fato medido vs. aposta:** os 81,8% e 77,1% são de outros modelos e outros hardwares; a meta é bater ou superar no nosso PC. Nenhum tok/s do PC-alvo existe ainda — a meta de velocidade é a do 81.7, não um número inventado.

## (4) DIVERGÊNCIAS

- **Nemotron 3.5 Super VL 120B** (revisão ERRO_GRAVE): afirmou que 35 B + Engram não cabem juntos na RAM de 23,7 GB + 6 GB. **Não muda a decisão:** a revisão mostrou que a tabela Engram é ~10 GB a 4 bits e o modelo total ~17,5 GB a 4 bits — cabe na RAM; o aperto real é a VRAM de 6 GB + folga de 512 MB. Também inventou 10–20 tok/s de decode e um modelo 4B–7B para a faixa A; descartados como fato.
- **Qwen4-35B-A3B** (revisão ERRO_GRAVE): propôs seis kernels com CPU primeiro e placa depois, e corrigiu um erro real do dossiê: `dpbusd` é AVX-512 VNNI, que o i5-13420H não tem — o primitivo AVX2 certo é `_mm256_maddubs_epi16`/`_mm256_madd_epi16`. **Muda o plano:** o caminho CPU usa `maddubs`, não `dpbusd`. Também inventou meta de 1,5× o decode do llama.cpp, modelo de decisão ≤3B e pinning em P-cores; descartados como fato, mas a ideia de CPU primeiro é adotada.
- **Laguna XS 2.1** (revisão ERRO_GRAVE): inventou decode ≥7 tok/s, prefill ≥150 tok/s, KLD < 0,001 e "toda a tabela Engram na placa" na faixa D. **Não muda a decisão:** a tabela é ~10 GB a 4 bits e não cabe numa placa de 12 GB junto com modelo + KV. Também confundiu 83% (QUASAR) com 86% (medido no PC do usuário, e mesmo assim mais lento).
- **Opus 5.5, GPT-6 Astra e Sonnet 5.5** concordam: NVFP4 na 3050 (sm_86) é só compactação de pesos, sem tensor core — o ganho real vem de INT4/AVX2; e o MTP só rende com cabeça treinada (QUASAR: 83% de aceitação, 3,46 tokens/passo; llama.cpp: zero ganho com a cabeça do modelo). **Muda o plano:** a 81.5 decide ligar/desligar o rascunho pela velocidade, não pela taxa de aceitação.## (5) O que fica para TESTE na bancada, com o critério

1. **81.1 — Gabarito em Rust:** motor e gabarito rodam a mesma entrada; erro máximo pré-definido (o Google usa 0,001 nas contas de precisão normal). Um erro posto de propósito deve ser apontado na camada certa. Se não apontar, reprova.
2. **81.2 — Alarme palavra por palavra:** comparar a lista das 32 próximas palavras antes e depois de cada mudança. Reprova se a lista mudar além do limite, se o texto se separar antes da oitava palavra, se entrar em repetição, se a velocidade cair mais de 7% ou se a memória crescer mais de 256 MB. Uma compressão exagerada de propósito deve reprovar.
3. **81.3 — Conversa limpa:** mesma pergunta em duas conversas seguidas, sem fechar o programa. A segunda resposta deve ser idêntica; se não for, sobrou algo da primeira.
4. **81.4 — Planejador:** nenhum plano simulado invade a folga de 512 MB; no PC, o uso real fica no máximo 10% diferente do previsto.
5. **81.5 — Rascunho justo:** 20 perguntas repetidas na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara. Só reprova se a queda passar de 5 pontos ou da variação normal, o que for maior.
6. **81.6 — Busca de bits:** começar com tudo em 4 bits e devolver 8 bits só às partes mais frágeis, medindo após cada mudança e desfazendo o que não ajuda. A receita final muda menos as respostas que o 4 bits por igual (medido pelo 81.2), com o arquivo no máximo 10% maior.
7. **81.7 — Leitura longa:** 8 mil palavras pelo menos 15% mais rápidas no PC, com as mesmas respostas. Se não, o item é descartado.
8. **81.8 — Arquivo que não se estraga:** interromper a gravação em vários pontos, inclusive na troca, sempre deixa um arquivo inteiro e utilizável. Conferência rápida olha os primeiros e os últimos 4 KB de cada parte; a completa (SHA-256) vale antes do primeiro uso de cada especialista.

## (6) O que roda em cada faixa de máquina

- **(A) 8 GB de RAM, sem placa:** só CPU AVX2, experts em 4 bits no SSD, Engram no SSD com cache pequeno. Decode lento, mas funcional. Sem MTP, sem especulação. O gabarito 81.1 e a ferramenta que reescreve o arquivo rodam aqui.
- **(B) 16 GB, sem placa ou placa pequena:** CPU AVX2 + experts quentes em RAM; placa pequena só para prefill de chunks. Engram no SSD com cache das linhas mais usadas. O planejador 81.4 decide o que vai para a placa.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** o alvo. Placa: tensores densos (atenção, roteador, especialista compartilhado em 8 bits) + experts quentes. RAM: experts frios + KV q8_0. SSD: tabela Engram (~10 GB a 4 bits). Trava de um processo por vez. CUDA Graph só com B==1 e 1≤T≤6. É aqui que tudo é medido.
- **(D) 32–64 GB, placa de 12–24 GB:** mais experts residentes na placa, Engram em RAM, prefill em chunks maiores. NVFP4 só entra aqui se a placa for Blackwell (sm_120/sm_121); em sm_86, INT4/AVX2 continua sendo o caminho.

## (7) Riscos no PC do usuário

1. **Nenhum número foi medido no PC-alvo.** Todos vêm de outras placas e CPUs. O kernel AVX2 isolado rende 8,1–9,3×, mas só 2,4–5,2% no fim a fim — se o scheduler SSD→RAM→GPU não for medido no i5-13420H + 3050, o motor pode ser rápido no papel e lento na prática.
2. **A placa já deu tela azul.** Se o planejador errar a folga de 512 MB, o motor trava. A trava de um processo por vez é obrigatória.
3. **A tabela Engram (~20,5 B, ~10 GB a 4 bits) só na camada 2.** O cache de linhas mais usadas é hipótese, não medição.
4. **4 bits nos 256 especialistas de um MoE de 35 B nunca foi provado com imatrix própria.** Pode degradar a qualidade silenciosamente — por isso o 81.2 e o corpus dourado em português (68.1) são portões.
5. **O MTP pode não render.** Na CPU, 86% de aproveitamento ainda deixou o motor mais lento. A 81.5 decide pela velocidade.
6. **Custos de nuvem são estimativas** (8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400) — precisam de uma rodada pequena primeiro.
## Professores GhostCLI e como fazemos melhor que o candidato

- **Gerar dados:** Opus e Fable geram traços de codificação e debugging; Sonnet gera dados de português e de ferramentas.
- **Destilar:** o professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo sem ver a resposta, gerando sozinho (on-policy, SDS). Um "freio" puxa de volta quando ele erra cedo. Mantém 93% da nota em matemática difícil (treino comum: 53%).
- **Julgar:** juiz cego com nota média (32 vitórias, média 7,07 vs 24, média 6,77) e teste de contaminação de idioma (300 perguntas JA + 27 estrangeiras). O `Kreflux-Reward-9B` (9B, ~15–16 GB em bf16) é juiz offline — não cabe na 3050; serve para Best-of-N e curadoria DPO.
- **Revisar:** Opus 5.5 e Fable 5.2 revisam cada pacote de fatos, marcando [MEDIDO] vs [ALEGADO].

**Como fazemos melhor que o candidato prioritário:** (1) nossos próprios traços via GhostCLI, com vários professores, não só Fable 5; (2) destilação multi-professor com juízes independentes; (3) português como portão (corpus dourado 68.1); (4) mais tensores treinados — além de atenção + GatedDeltaNet + especialista compartilhado, descongelamos o roteador e treinamos a tabela Engram; (5) avaliação publicada — ele tem "SEM benchmarks no cartão"; nós publicamos GPQA, Terminal-Bench e tok/s no PC real.

**O que medimos para provar estado da arte:** paridade kernel a kernel com o gabarito 81.1; GPQA-Diamond e Terminal-Bench; nota em português sem queda em matemática difícil; tok/s de decode e prefill no i5-13420H + RTX 3050 6 GB; zero regressões no laço de 240 tarefas (SelfForge: 189/240 contra 174/240 do original).

**Fatos medidos vs. apostas:** fatos medidos são os números com fonte (8,1–9,3× isolado, 2,4–5,2% fim a fim, 83% de aceitação do QUASAR, 86% no PC, 93% vs 53% do SDS, 70,1% → 77,1% do Swift-Qwen4, 189/240 do SelfForge). Apostas são: o cache de linhas da Engram, o ganho de 15% do 81.7, o custo de nuvem e se a receita de 4 bits preserva a qualidade do MoE de 35 B no nosso PC.

— claude-fable-5.2 via GhostCLI · entrada 29946 / saída 3708 tokens
