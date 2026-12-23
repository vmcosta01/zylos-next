<!-- modelo: claude-sonnet-5-5 -->
# Pesos e quantização — o nosso Qwen4-35B-A3B em 4 bits

## 1. O que fazer

**Não comprar quantização pronta. Construir a nossa, em camadas, e provar no PC do usuário.**

O alvo é o Qwen4-35B-A3B: 56,8 B de parâmetros no total (35 B de backbone + ~20,5 B na tabela Engram/PLE + ~2 B de cabeça MTP), ~3 B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens), 256 experts por camada (8 escolhidos + 1 compartilhado). A 4 bits, são ~28–30 GB com escalas — mais que os 23,7 GB de RAM e muito mais que os 6 GB da RTX 3050. Logo: **SSD + RAM + placa juntos, sem travar, com a tabela Engram no SSD sob demanda e os experts quentes na placa.**

A receita tem quatro etapas, nesta ordem:

- **Etapa A — Comprimir sem perder qualidade (QUASAR estendido ao MoE).** O BF16 original é o professor; a cópia comprimida aprende a imitar (destilação). Por grupo de 128 pesos, escolhe-se o melhor "corte" entre 15 opções, ponderando pelos números mais sensíveis. Política: roteador, atenção, shared expert, embeddings e lm_head em 8 bits; só os 256 experts roteados em 4 bits. Rotação Hadamard antes de comprimir, para tirar outliers.
- **Etapa B — Ensinar português sem esquecer (SDS).** O professor vê a resposta certa; o aluno gera sozinho (on-policy) e um "freio" puxa de volta quando erra cedo. É o jeito de ensinar português, ferramentas e o estilo do zylos com os professores da GhostCLI sem quebrar o resto.
- **Etapa C — Pensar menos sem errar mais (AES).** Entre várias respostas certas, a mais curta vira a régua; só as palavras de hesitação depois da régua são desestimuladas. Metade dos tokens com nota igual ou maior.
- **Etapa D — Melhorar sozinho, com portões (SelfForge).** O modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão).

**O motor (F81) vem antes de tudo:** 81.1 gabarito em Rust (segunda referência de paridade ao lado do loopy, tolerância 0,001, apontando a primeira camada que diverge); 81.2 alarme palavra por palavra (lista das 32 próximas palavras, reprova se velocidade cai > 7% ou memória > 256 MB); 81.3 conversa limpa (mesma pergunta duas vezes, sem fechar o programa); 81.4 planejador de VRAM (folga de 512 MB, custo de trazer da RAM); 81.5 regra justa do rascunho (só reprova se a queda passar de 5 pontos ou da variação normal, medida em ≥ 20 perguntas); 81.6 busca automática de bits por parte (começa tudo em 4 bits, devolve 8 bits só às partes mais frágeis, desfazendo o que não ajuda); 81.7 leitura longa mais rápida (só continua se a leitura de 8 mil palavras ficar ≥ 15% mais rápida no PC); 81.8 arquivo que não se estraga (grava em provisório, troca numa única operação, conferência rápida dos primeiros e últimos 4 KB).
## 2. De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|
| **QUASAR-QAT** (arXiv:2608.13966) | Destilação por grupo de 128, 15 cortes, ponderação por sensibilidade | Apache-2.0 |
| **SDS** (arXiv:2608.07935) | On-policy + freio, LoRA | — |
| **AES** (arXiv:2611.11901) | Régua da resposta mais curta, só hesitação penalizada | — |
| **SelfForge** | Laço de tarefas reais + portões 60/240 | — |
| **LiteRT** (google-ai-edge/litert, commit bb5f52c3) | Referências de gabarito (`*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc`), guard de benchmark, `moe_placement.h`, `auto_quant` | Apache-2.0 |
| **Unsloth** | UD-IQ4_XS / UD-Q4_K_XL como linha de base | Apache-2.0 |
| **banyohavlusu23** | Receita de LoRA rank 32 em atenção + GatedDeltaNet + shared expert, roteadores congelados, `--ple` separado, KV q8_0 | Apache-2.0; dados CC-BY-4.0 |
| **llama.cpp** | Formato GGUF, kernels de MoE | MIT |

## 3. Número esperado e contra qual variante publicada
**Meta primária: vencer o UD-IQ4_XS da Unsloth** — 20,5 GB, KLD 0,0532, 95,2% de acurácia (GSM8K + MATH-500 + MMLU-Pro, 300 perguntas × 4 amostras, thinking on). Meta: **KLD ≤ 0,035** (melhor que o UD-Q4_K_XL, 0,0375) e **≤ 22 GB** com a tabela Engram em IQ4_NL (11,52 GB) + backbone em 4 bits.

**Meta secundária: vencer o banyohavlusu23** — que não publica nenhum benchmark. O nosso vence se publicar KLD, PPL e acurácia por variante, com traços de vários professores (não só Fable-5), mais tensores treinados (atenção + GatedDeltaNet + shared expert + roteador em 8 bits) e rank 64, 2 épocas.
**Meta de velocidade: ≥ 15 tok/s de decode no PC-alvo** (i5-13420H + RTX 3050 6 GB), contra 17 tok/s do yoga-ai com imatrix local. Ganho de velocidade só conta se a medição no PC confirmar — números do Google são ponto de partida, não promessa.

## 4. Principal risco

**Nenhum método foi publicado num MoE de 35 B com atenção híbrida e tabela Engram de ~20 B.** QUASAR e SDS foram testados em modelos de 4 B e 27 B densos; o SelfForge não publica custo de nuvem. O custo estimado (8 GPUs H100, 12–36 h, US$ 150–400) é palpite, não medição. E a destilação pode piorar o português se os dados forem só em inglês — o corpus dourado em português (68.1) entra como portão.

## 5. Como provar na bancada

Critério que falharia se o trabalho estivesse errado:1. **81.1:** cada peça bate com o gabarito dentro de 0,001; um erro posto de propósito é apontado na camada certa.2. **81.2:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada.
3. **81.3:** a segunda conversa sai idêntica à primeira; sobra de propósito reprova.
4. **81.4:** nenhum plano simulado invade a folga de 512 MB; no PC, o uso real fica no máximo 10% diferente do previsto.
5. **81.5:** 20 perguntas repetidas não disparam alarme; piora de 10 pontos posta de propósito dispara.
6. **81.6:** a receita muda menos as respostas que 4 bits por igual (medido pelo 81.2), com o arquivo no máximo 10% maior.
7. **81.7:** leitura de 8 mil palavras ≥ 15% mais rápida no PC, com as mesmas respostas.
8. **81.8:** interromper a gravação em vários pontos sempre deixa um arquivo inteiro e utilizável.
9. **Qualidade:** KLD ≤ 0,035 vs BF16; top-1 agreement ≥ 93%; PPL WikiText-2 ≤ 6,6; HumanEval ≥ 90%.

## 6. O que roda em cada faixa de máquina| Faixa | O que roda | Como |
|---|---|---|
| **(A) 8 GB de RAM, sem placa** | Qwen4-35B-A3B em IQ2_XXS (13,7 GB) ou IQ1_S (9,0 GB), com a tabela Engram no SSD | Experts sob demanda do SSD; sem GPU, só CPU AVX2; velocidade baixa, mas funciona |
| **(B) 16 GB sem placa ou placa pequena** | IQ4_XS (19,7 GB) ou Q4_K_M (36,1 GB com tabela) | Backbone em RAM, tabela no SSD; placa pequena só para atenção |
| **(C) 24 GB + placa de 6 GB (PC do usuário)** | Nosso Qwen4 em 4 bits (≤ 22 GB), com 81.4 decidindo o que vai para a placa | Experts quentes na VRAM (folga 512 MB), resto em RAM, tabela no SSD; trava de um processo por vez |
| **(D) 32–64 GB, placa de 12–24 GB** | Q4_K_M (36,1 GB) ou Q8_0 (60,0 GB) | Tudo em RAM + VRAM, sem SSD sob demanda; destilação e treino local possíveis |

## Como cada professor GhostCLI entra

| Professor | Papel | O que faz |
|---|---|---|
| **Opus 5.6** | Juiz principal e arquiteto | Revisa o gabarito 81.1, aprova o plano de bits 81.6, julga as respostas do 81.2 |
| **Fable 5.2** | Professor de código | Gera traços de código e depuração (substitui o dataset do banyohavlusu23), julga qualidade de código |
| **Sonnet 5.5** | Professor de português | Gera dados em português, julga fluência e coerência |
| **GPT-6 Astra** | Professor de raciocínio | Gera cadeias de raciocínio longas, julga profundidade de pensamento |
| **Todos** | Juízes de portão | Votam em cada checkpoint: só promove se passar nos 60 tarefas + 240 de regressão |

**O que medimos para provar que chegamos ao estado da arte:** KLD por variante (não só tamanho de arquivo), perplexidade em holdout, os testes de 81.2 (32 palavras, 8 palavras, repetição, velocidade, memória), velocidade no PC-alvo, arquivo ≤ 10% maior que o baseline de 4 bits por igual, e o teste de 4/4 do `detectivevoke` (2 contas + 1 código + 1 tool call, temperatura 0).

## Discordâncias com o dossiê

1. **"4 bits ≈ 18–20 GB" vs "28–30 GB".** O primeiro ignora a tabela de 20,5 B; o segundo inclui. Certo: 28–30 GB com a tabela; 18–20 GB só do backbone.2. **"Q4_K_M empata com BF16" vs "Q4_K_M perde 12,5%".** Depende do imatrix e do que se mede: com imatrix, KL 0,0282; sem, 0,1252.
3. **"NVFP4 é lossless" vs "NVFP4 perde qualidade".** É 4 bits com escala por bloco de 16 — perde menos que Q4_K, mas não é lossless; em sm_86 é só formato de disco.
4. **"Q4_K_M é o melhor" vs "IQ4_XS é o melhor".** Q4_K_M vence em qualidade (KLD 0,0375); IQ4_XS vence em tamanho (20,5 GB). A escolha depende do orçamento de RAM.5. **O dossiê trata o banyohavlusu23 como "melhor em código" sem número.** Sem benchmark no cartão, ele é piso de receita, não teto de qualidade. O nosso plano vence publicando a medição que ele não publicou.
— claude-sonnet-5-5 via GhostCLI

— claude-sonnet-5-5 via GhostCLI · entrada 12726 / saída 2800 tokens
