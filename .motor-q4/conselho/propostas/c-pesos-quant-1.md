<!-- modelo: gpt-6-astra -->
# Pesos e quantização — nosso Qwen4-35B-A3B em 4 bits

## 1. O que fazer

Não comprar mais um quant publicado. **Fazer o nosso, em 4 etapas, com o motor em Rust (zylos) e o modelo treinado na nuvem:**

- **Etapa A — Comprimir (QUASAR estendido ao MoE):** o BF16 original é o professor; o aluno imita as respostas dele (destilação). Por grupo de 128 pesos, escolhe o melhor "corte" entre 15 opções, pesando os números mais sensíveis. Política: roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 experts por camada em 4 bits. Rotação Hadamard antes, para tirar outliers.
- **Etapa B — Ensinar sem esquecer (SDS):** professor vê a resposta certa, aluno gera sozinho (on-policy), com "freio" que puxa de volta quando erra cedo. Serve para português, ferramentas e estilo do zylos.
- **Etapa C — Pensar menos sem errar mais (AES):** entre várias respostas certas, a mais curta vira a régua; só palavras de hesitação são desestimuladas. Metade dos tokens com nota igual ou maior.
- **Etapa D — Melhorar sozinho, com portões (SelfForge):** tarefas reais conferidas de verdade (compila, testa, mede); acertos e falhas viram novo treino (SFT + DPO); novo peso só é promovido se passar em 60 tarefas + 240 de regressão.

**Motor (F81):** 81.1 gabarito lento em Rust para conferir o motor rápido; 81.2 alarme palavra por palavra; 81.3 conversa limpa; 81.4 planejador de VRAM (folga de 512 MB); 81.5 regra justa do rascunho; 81.6 busca automática de bits por parte; 81.7 leitura longa mais rápida; 81.8 arquivo que não se estraga (grava provisório, troca numa operação só).
## 2. De quem copiar| Fonte | O que copiar | Licença |
|---|---|---|
| QUASAR-QAT (arXiv:2608.13966) | Destilação + busca de corte por grupo de 128 | Apache-2.0 |
| SDS (arXiv:2608.07935) | On-policy com freio | — |
| AES (arXiv:2611.11901) | Régua de brevidade | — |
| SelfForge | Laço com portões 60+240 | — |
| LiteRT (google-ai-edge/litert) | Gabarito de referência, `ple_tail.h`, `moe_placement.h`, `auto_quant` | Apache 2.0 |
| Unsloth UD-IQ4_XS | Formato de referência (20,5 GB, KLD 0,0532) | Apache-2.0 |
| banyohavlusu23 (candidato prioritário) | LoRA rank 32 em atenção + GatedDeltaNet + shared expert, roteadores congelados, Engram via `--ple`, KV q8_0 | Apache-2.0; dados CC-BY-4.0 |

## 3. Número esperado e contra qual variante

**Meta: KLD ≤ 0,035 vs BF16** (melhor que o UD-Q4_K_XL, 0,0375, e que o UD-IQ4_XS, 0,0532), **top-1 agreement ≥ 93%** (vs 91,83% do UD-IQ4_XS), **PPL ≤ 6,6** (vs 6,533 do Q8_0), **≤ 22 GB** (backbone + tabela Engram em IQ4_NL, 11,52 GB), **≥ 15 tok/s** no PC-alvo (vs 17 tok/s do yoga-ai com imatrix local — meta conservadora, a confirmar na bancada), **≥ 90% em HumanEval** (vs 90,9% do Edge0 int4).

**Contra o banyohavlusu23:** rank 64 e 2 épocas (vs rank 32, 1 época); treinamos também os experts roteados (eles só tocaram atenção + GDN + shared); roteadores destilados em 8 bits (eles congelados); dados de vários professores GhostCLI em português + código (eles só Fable-5); e **bancada publicada** (eles: sem benchmarks no cartão).

## 4. Principal risco

**Nenhum método foi publicado num MoE de 35B com atenção híbrida e tabela Engram de ~20 B.** QUASAR e SDS foram testados em modelos densos de 4B e 27B; o SelfForge não publica custo de nuvem. O custo de nuvem (8 GPUs H100, 12–36 h, US$ 150–400) é estimativa — precisa de uma rodada pequena primeiro. E a destilação pode piorar o português se os dados forem só em inglês: o corpus dourado em português (68.1) entra como portão.

## 5. Como provar na bancada
**Critério que falharia se o trabalho estivesse errado:** o 81.2 (alarme palavra por palavra) — duas execuções da mesma versão passam sem aviso, e uma compressão exagerada de propósito é reprovada. Se o KLD ficar ≤ 0,035 **e** o top-1 ≥ 93% **e** a velocidade no PC-alvo confirmar ≥ 15 tok/s **e** o 81.3 (conversa limpa) passar, o trabalho está certo. Se qualquer um falhar, a receita volta para a 81.6 (busca de bits) — não é promessa, é medição.

## 6. O que roda em cada faixa de máquina
| Faixa | O que roda |
|---|---|
| **(A) 8 GB RAM, sem placa** | Backbone em IQ4_XS (20,5 GB) não cabe — usa-se IQ2_XXS (13,7 GB) com tabela Engram no SSD sob demanda; velocidade baixa, mas funciona. |
| **(B) 16 GB, sem placa ou placa pequena** | IQ4_XS (20,5 GB) com offload para SSD; planejador 81.4 decide o que fica em RAM. |
| **(C) 24 GB + RTX 3050 6 GB (PC do usuário)** | Nosso 4 bits: backbone em 4 bits + Engram em IQ4_NL (11,52 GB) no SSD, experts quentes na placa (folga 512 MB, trava de um processo). Meta: ≥ 15 tok/s. |
| **(D) 32–64 GB, placa 12–24 GB** | Q4_K_XL (35,18 GB) ou Q8_0 (60 GB) com Engram em RAM; NVFP4 em sm_120+ para acelerar. |

## Como cada professor GhostCLI entra
| Professor | Papel | O que faz |
|---|---|---|
| **Opus 5.6** | Juiz principal | Avalia qualidade, escolhe o melhor entre candidatos, define critérios de aceitação, revisa o gabarito 81.1 |
| **Fable 5.2** | Gerador de dados | Cria traços de código e depuração (como o banyohavlusu23 fez), gera prompts de calibração |
| **Sonnet 5.5** | Revisão | Revisa código gerado, corrige erros, valida saídas; gera dados em português |
| **GPT-6 Astra** | Juiz secundário | Avalia em português, verifica coerência, detecta regressões |

**O que medimos para provar estado da arte:** KLD vs BF16, top-1 agreement, PPL em WikiText-2, tok/s no PC-alvo, tamanho do arquivo, HumanEval, e os portões 60+240 do SelfForge. Números do Google são ponto de partida, não promessa — ganho de velocidade só conta se a medição no PC confirmar.
**Discordo do dossiê em um ponto:** o dossiê trata o UD-IQ4_XS como "melhor equilíbrio" por ser o menor (20,5 GB). Mas ele ignora a tabela Engram — o número real com tabela é 35,18 GB (UD-Q4_K_XL). O nosso alvo de ≤ 22 GB só é possível porque a Engram vai em IQ4_NL (11,52 GB) e fica no SSD sob demanda, não em RAM. Sem essa separação, nenhum 4 bits cabe no PC do usuário.

— GPT 6.3 Astra

— gpt-6.3-astra via GhostCLI · entrada 12694 / saída 1909 tokens
