# ATA — pesos-quant

## (1) DECISÃO e motivo

**Decidimos: fazer o nosso próprio Qwen4-35B-A3B em 4 bits, em 4 etapas, com motor próprio em Rust (zylos), e provar com a bancada do PC do usuário — não com promessa de nuvem.**

O alvo é o modelo de 56,8 B de parâmetros no total (35 B de backbone + ~20,5 B de tabela Engram/PLE + ~2 B de cabeça MTP),~3 B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens), 256 experts por camada (8 escolhidos + 1 compartilhado). A 4 bits, são ~28–30 GB com escalas — mais que os 23,7 GB de RAM e muito mais que os 6 GB da RTX 3050. Logo: SSD + RAM + placa juntos, sem travar, com a tabela Engram no SSD sob demanda e os experts quentes na placa.

A receita, nesta ordem:

- **Etapa A — Comprimir sem perder qualidade (QUASAR estendido ao MoE).** O BF16 original é o professor; a cópia comprimida aprende a imitar (destilação). Por grupo de 128 pesos, escolhe-se o melhor "corte" entre 15 opções, ponderando pelos números mais sensíveis. Política: roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 experts roteados em 4 bits. Rotação Hadamard antes de comprimir, para tirar outliers. O código do QUASAR só cobre atenção e MLP densos — nós estendemos para experts e roteador.
- **Etapa B — Ensinar português sem esquecer (SDS).** O professor vê a resposta certa; o aluno gera sozinho (on-policy) e um "freio" puxa de volta quando erra cedo. Mantém 93% da nota em matemática difícil (vs 53% do treino comum). Para nós: português, ferramentas e estilo do zylos.
- **Etapa C — Pensar menos sem errar mais (AES).** Entre várias respostas certas, a mais curta vira a régua; só as palavras de hesitação depois dela são desestimuladas. Metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto).
- **Etapa D — Melhorar sozinho, com portões (SelfForge).** O modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Gen-3.2: 189/240 contra 174/240 do original, zero regressões.

**Motivo:** nenhum método publicado foi testado num MoE de 35 B com atenção híbrida e tabela Engram de ~20 B. QUASAR e SDS foram testados em modelos densos de 4 B e 27 B. O candidato prioritário (banyohavlusu23) não publica nenhum benchmark — é piso de receita, não teto de qualidade. O nosso vence publicando a medição que ele não publicou.

## (2) De quem copiamos e licença
| Fonte | O que copiamos | Licença |
|---|---|---|
| **QUASAR-QAT** (arXiv:2608.13966) | Destilação + escolha de corte por grupo de 128, 15 opções | Apache-2.0 |
| **SDS** (arXiv:2608.07935) | On-policy + freio | — |
| **AES** (arXiv:2611.11901) | Régua da resposta mais curta | — |
| **SelfForge** | Laço de tarefas reais + portões 60/240 | — |
| **LiteRT** (google-ai-edge/litert, commit bb5f52c3) | Gabarito de referência (`*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc`), planejador de VRAM (`moe_placement.h`), guard de benchmark, `auto_quant`, arquivo seguro (`persistent_weight_cache.cc`) | Apache-2.0 |
| **Unsloth** | UD-IQ4_XS (20,5 GB, KLD 0,0532) e UD-Q4_K_XL (35,18 GB, KLD 0,0375) como referência de formato | Apache-2.0 |
| **banyohavlusu23** | Receita de LoRA rank 32, 1 época, atenção + GatedDeltaNet + shared expert, roteadores congelados, `--ple` separado, KV q8_0 | Apache-2.0; dados CC-BY-4.0 |
| **llama.cpp** | Formato GGUF, kernels de MoE | MIT |
| **LookAtMyQuant** | Alocação ponderada por Hessiana por camada, 1–8 bits por bloco | — |
| **AutoRound (Intel)** | Calibração com Pile-10k, code/math | — |

Não copiamos o LiteRT inteiro: ele é C++, quebra a regra "tudo em Rust" e no Windows não usa a NVIDIA diretamente. Usamos as partes como referência para o nosso motor próprio.

## (3) Número-alvo e contra qual variante

**Meta primária: vencer o UD-IQ4_XS da Unsloth** — 20,5 GB, KLD 0,0532, 95,2% de acurácia (GSM8K + MATH-500 + MMLU-Pro, 300 perguntas × 4 amostras, thinking on). Meta: **KLD ≤ 0,035** (melhor que o UD-Q4_K_XL, 0,0375) e **≤ 22 GB** com a tabela Engram em IQ4_NL (11,52 GB) + backbone em 4 bits.

**Meta secundária: vencer o banyohavlusu23** — que não publica nenhum benchmark. O nosso vence se publicar KLD, PPL e acurácia por variante, com traços de vários professores (não só Fable-5), mais tensores treinados (atenção + GatedDeltaNet + shared expert + roteador em 8 bits) e rank 64, 2 épocas.

**Meta de velocidade: ≥ 15 tok/s de decode no PC-alvo** (i5-13420H + RTX 3050 6 GB), contra 17 tok/s do yoga-ai com imatrix local. Ganho de velocidade só conta se a medição no PC confirmar — números do Google são ponto de partida, não promessa.

**Contra quem:** UD-IQ4_XS (Unsloth), UD-Q4_K_XL, LookAtMyQuant e banyohavlusu23.

## (4) DIVERGÊNCIAS: quem discordou e por que, e se a divergência muda algo

**1. KLD ≤ 0,035 vs ≤ 0,030 vs ≤ 0,045.** O claude-opus-5-5 (r-0) propôs ≤ 0,035; o claude-opus-5-5 (c-pesos-quant-0) propôs ≤ 0,030; o qwen/qwen4-35b-a3b propôs ≤ 0,045. **Muda algo?** Sim: ≤ 0,030 é mais rigorosa que o LookAtMyQuant (0,0315), mas ≤ 0,035 é mais fraca que o UD-Q4_K_XL (0,0375) — não supera. Adotamos **≤ 0,035 como meta inicial** (mais fraca que o Q4_K_XL, mas mais forte que o IQ4_XS), com a busca 81.6 tentando chegar a ≤ 0,030 depois.

**2. Tamanho ≤ 22 GB.** O claude-opus-5-5 (r-0) e o gpt-6-astra propuseram ≤ 22 GB com a tabela em IQ4_NL. O qwen/qwen4-35b-a3b discordou: 23,66 + 11,52 ≈ 35 GB, não 22 GB. **Muda algo?** Sim: os 22 GB só fecham se a PLE sair do arquivo. Adotamos: **backbone ≤ 22 GB, PLE separada no SSD** (11,52 GB em IQ4_NL). O arquivo no disco pode ser maior: 56,8 B × 4 bits ≈ 28,4 GB brutos.**3. Roteador: treinar ou congelar?** O claude-opus-5-5 (r-0) propôs roteadores destilados em 8 bits; o qwen/qwen4-35b-a3b discordou: roteador é barato em bytes e frágil em KL (0,86 → 0,89–1,02 já em Q8). **Muda algo?** Sim: congelar e pôr em 8 bits custa quase nada e remove o risco. Adotamos **roteador congelado em 8 bits** na primeira rodada; destilar só se a 81.6 mostrar que ajuda.

**4. Faixa A (8 GB).** O poolside/laguna-xs-2.1 propôs IQ4_NL de 22 GB na faixa A — impossível: 22 GB > 8 GB de RAM. **Muda algo?** Sim: na faixa A o modelo não roda como descrito. Adotamos IQ2_XXS (13,7 GB) ou IQ1_S (9,0 GB) com tabela no SSD.

**5. Velocidade por faixa.** O poolside/laguna-xs-2.1 propôs ~5-8 / 10-15 / 15-25 / 30-50 tok/s. **Muda algo?** Não: todos inventados, sem fonte. Marcamos como **estimativa, não medido**.

**6. "4 bits ≈ 18–20 GB" vs "28–30 GB".** O claude-opus-5-5 (r-0) e o claude-sonnet-5-5 discordaram do dossiê: o primeiro ignora a tabela de 20,5 B; o segundo inclui. **Muda algo?** Sim: 18–20 GB é só o backbone; 28–30 GB é com a tabela. Quem planeja só com o número do backbone vai travar no PC do usuário.
**7. "Q4_K_M empata com BF16" vs "Q4_K_M perde 12,5%".** O claude-sonnet-5-5 e o claude-opus-5-5 (r-0) discordaram: depende do imatrix e do que se mede. Com imatrix, KL 0,0282; sem, 0,1252. **Muda algo?** Sim: o imatrix é obrigatório, não opcional.

**8. "NVFP4 é lossless" vs "NVFP4 perde qualidade".** O claude-sonnet-5-5 discordou: é 4 bits com escala por bloco de 16 — perde menos que Q4_K, mas não é lossless; em sm_86 é só formato de disco. **Muda algo?** Não: NVFP4 fica como opção de disco para máquinas maiores.
**9. banyohavlusu23 é "melhor publicado"?** O claude-opus-5-5 (r-1) chamou de melhor; o qwen/qwen4-35b-a3b discordou: sem benchmark não há estado da arte, há formato. **Muda algo?** Sim: ele é o piso de distribuição; o teto a bater é o UD-IQ4_XS medido.

**10. "15 tok/s no PC-alvo é otimismo".** O qwen/qwen4-35b-a3b discordou: o ganho real vem do AES (metade dos tokens) e do MTP (3,46 tokens/passo), não de tok/s bruto. **Muda algo?** Sim: não prometemos tok/s; medimos.## (5) O que fica para TESTE na bancada antes de decidir de vez, com o critério**Bancada no PC alvo** (i5-13420H, RTX 3050 6 GB, 23,7 GB, NVMe, Windows 11), respeitando a trava de um processo por vez na placa.
1. **81.1 — Gabarito em Rust:** cada peça bate com o gabarito dentro de erro máximo definido antes (0,001 nas contas de precisão normal); um erro posto de propósito é apontado na camada certa. Se o gabarito não apontar a camada errada, o gabarito está errado.
2. **81.2 — Alarme palavra por palavra:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada. Reprova se a lista das 32 próximas palavras mudar além do limite, se o texto se separar antes da oitava palavra, se entrar em repetição, se a velocidade cair > 7% ou a memória crescer > 256 MB.
3. **81.3 — Conversa limpa:** a mesma pergunta em duas conversas seguidas dá a mesma resposta. Se a segunda sair diferente, sobrou estado.
4. **81.4 — Planejador de VRAM:** nenhum plano simulado invade a folga de 512 MB; no PC, o uso real fica no máximo 10% diferente do previsto.
5. **81.5 — Regra justa do rascunho:** 20 perguntas repetidas na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara. Só reprova se a queda passar de 5 pontos ou da variação normal, o que for maior.
6. **81.6 — Busca automática de bits:** a receita muda menos as respostas que 4 bits por igual (medido pelo 81.2), com o arquivo no máximo 10% maior.
7. **81.7 — Leitura longa mais rápida:** a leitura de 8 mil palavras fica pelo menos 15% mais rápida no PC, com as mesmas respostas.
8. **81.8 — Arquivo que não se estraga:** interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável. Conferência rápida olha os primeiros e os últimos 4 KB de cada parte; a completa (SHA-256) vale antes do primeiro uso de cada expert.
**Critério que falharia se o trabalho estivesse errado:** se KLD ficar pior que 0,0375 ou PPL pior que 6,527, o trabalho está errado. Se a concordância de roteamento (top-8) cair abaixo de 95%, a quantização está errada — o PPL quase não se move, mas o uso muda.

## (6) O que roda em cada faixa de máquina| Faixa | O que roda | Como |
|---|---|---|
| **(A) 8 GB de RAM, sem placa** | Qwen4-35B-A3B em IQ2_XXS (13,7 GB) ou IQ1_S (9,0 GB), com a tabela Engram no SSD | Experts sob demanda do SSD; só CPU AVX2; velocidade baixa, mas funciona |
| **(B) 16 GB sem placa ou placa pequena** | IQ4_XS (19,7 GB) ou Q4_K_M (36,1 GB com tabela) | Backbone em RAM, tabela no SSD; placa pequena só para atenção |
| **(C) 24 GB + placa de 6 GB (PC do usuário)** | Nosso Qwen4 em 4 bits (≤ 22 GB de backbone), com 81.4 decidindo o que vai para a placa | Experts quentes na VRAM (folga 512 MB), resto em RAM, tabela no SSD; trava de um processo por vez |
| **(D) 32–64 GB, placa de 12–24 GB** | Q4_K_M (36,1 GB) ou Q8_0 (60,0 GB) | Tudo em RAM + VRAM, sem SSD sob demanda; destilação e treino local possíveis |

**Velocidades por faixa:** estimativas, não medidas. (A) 1–3 tok/s, (B) 4–8, (C) 10–20, (D) 20–60+. Só contam se a medição no PC confirmar.## (7) Riscos no PC do usuário1. **Tela azul da RTX 3050:** a placa já causou tela azul. Uso restrito a um processo por vez via trava; desligamento automático da placa se ela falhar.
2. **Planejador 81.4 errar:** se o motor encher a VRAM de 6 GB, trava. Folga de 512 MB obrigatória; uso real no máximo 10% diferente do previsto.
3. **Roteador em 4 bits:** não medido. Se colapsar, o MoE quebra. Por isso: roteador congelado em 8 bits na primeira rodada.
4. **Tabela Engram em 4 bits:** só RMSE medido (0,0053 / 0,0377 / 0,0758), nunca impacto de comportamento. Se a quantização da tabela degradar, o modelo perde qualidade sem aviso.
5. **Nenhum método publicado num MoE de 35 B:** QUASAR e SDS foram testados em modelos densos de 4 B e 27 B. O custo de nuvem (8 GPUs H100, 12–36 h, US$ 150–400) é estimativa — precisa de uma rodada pequena primeiro.
6. **Português:** destilação pode piorar o português se os dados forem só em inglês. O corpus dourado em português (68.1) entra como portão.
7. **F81 ~22 dias de trabalho estimado:** 81.1 ~5 dias, 81.2 ~4, 81.3 ~1, 81.4 ~2, 81.5 ~1, 81.6 ~4, 81.7 ~3, 81.8 ~2. Nada foi programado ainda.

## Como cada professor GhostCLI entra

| Professor | Papel | O que faz ||---|---|---|
| **Opus 5.6** | Juiz principal e arquiteto | Revisa o gabarito 81.1, aprova o plano de bits 81.6, julga as respostas do 81.2, vota no portão |
| **Fable 5.2** | Professor de código | Gera traços de código e depuração (substitui o dataset do banyohavlusu23), julga qualidade de código |
| **Sonnet 5.5** | Professor de português | Gera dados em português, julga fluência e coerência, evita viés de dados só em inglês |
| **GPT-6 Astra** | Professor de raciocínio | Gera cadeias de raciocínio longas, julga profundidade de pensamento |
| **Todos** | Juízes de portão | Votam em cada checkpoint: só promove se passar nos 60 tarefas + 240 de regressão |

**O que medimos para provar que chegamos ao estado da arte:** KLD por variante (não só tamanho de arquivo), perplexidade em holdout, testes de 81.2 (32 palavras, 8 palavras, repetição, velocidade, memória), velocidade no PC-alvo, arquivo ≤ 10% maior que o baseline de 4 bits por igual, e o teste de 4/4 do `detectivevoke` (2 contas + 1 código + 1 tool call, temperatura 0).

## Como fazemos MELHOR que o banyohavlusu23

| Eles | Nós |
|---|---|
| LoRA rank 32, 1 época | **Rank 64, 2 épocas** com LR scheduling |
| Só atenção + GatedDeltaNet + shared expert | **+ experts roteados** (os 256 por camada) |
| Roteadores congelados | **Roteadores congelados em 8 bits** (proposta, não fato) |
| Dados só de Fable-5 | **Múltiplos professores** (Opus + Fable + Sonnet + GPT-6), com português |
| Sem benchmarks | **Bancada publicada** (KLD, PPL, tok/s, acurácia) |
| Sem tabela Engram | **Tabela em IQ4_NL** (11,52 GB) + cache de linhas quentes no SSD |
## Propostas com ERRO_GRAVE
**2 propostas vieram com veredito ERRO_GRAVE** (de 6 que responderam): o poolside/laguna-xs-2.1 (c-pesos-quant-n2) e o nvidia/nemotron-3.5-super-vl-120b-a12b (c-pesos-quant-n0). Os fatos e números refutados pela revisão não foram usados como base nesta ata — apenas como opinião do conselheiro. As outras 4 propostas (claude-opus-5-5, claude-opus-5-5, claude-sonnet-5-5, gpt-6-astra) vieram com veredito OK.

**Fatos medidos vs apostas:** medidos são os números com fonte (56,8 B, 3 B ativos, 40 camadas, 256 experts, 8+1, PLE ~20,5 B, 23,7 GB RAM, RTX 3050 6 GB, sm_86, AVX2, UD-IQ4_XS 20,5 GB KLD 0,0532, UD-Q4_K_XL 35,18 GB KLD 0,0375, APEX 21,3 GB PPL 6,527, LookAtMyQuant 18,57 GB 85,00% vs 85,28% BF16). Apostas são as metas (KLD ≤ 0,035, top-1 ≥ 93%, PPL ≤ 6,6, ≥ 15 tok/s, ≤ 22 GB) e os papéis dos professores — todos marcados como proposta, não como fato.
---

*Presidente do conselho — ata em português simples, até 1500 palavras.*

— claude-fable-5.2 via GhostCLI · entrada 33462 / saída 4897 tokens
