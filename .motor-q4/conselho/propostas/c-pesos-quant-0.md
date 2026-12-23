<!-- modelo: claude-opus-5-5 -->
# Pesos e quantização — o nosso Qwen4-35B-A3B em 4 bits

## 1. O que fazer

**Não comprar mais um GGUF pronto. Fazer o nosso, em 4 etapas, com o motor conferindo cada uma.**

O alvo é o Qwen4-35B-A3B: 56,8 B de parâmetros no total (35 B de backbone + ~20,5 B de tabela Engram/PLE + ~2 B de cabeça MTP), ~3 B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa), 256 experts por camada (8 escolhidos + 1 compartilhado). A 4 bits, são ~28–30 GB com escalas — **não cabe nem na RAM de 23,7 GB nem na VRAM de 6 GB**. Logo: SSD + RAM + placa juntos, sem travar, com trava de um processo por vez (a placa já causou tela azul).

**Etapa A — Comprimir sem perder qualidade (QUASAR estendido ao MoE).** O BF16 original é o professor; a cópia comprimida aprende a imitar (destilação). Por grupo de 128 pesos, escolhe o melhor "corte" entre 15 opções, dando mais peso aos números mais sensíveis. Política: roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 experts em 4 bits. Rotação Hadamard antes de comprimir, para tirar os valores extremos. O código do QUASAR só cobre atenção e MLP densos — **nós estendemos para experts e roteador, que é a parte que falta**.

**Etapa B — Ensinar português sem esquecer (SDS).** O professor vê a resposta certa; o aluno gera sozinho (on-policy). Um "freio" puxa de volta quando erra cedo. Mantém 93% da nota em matemática difícil (vs 53% do treino comum). Para nós: português + ferramentas + estilo do zylos, com os professores da GhostCLI.

**Etapa C — Pensar menos sem errar mais (AES).** Entre várias respostas certas, a mais curta vira a régua; só as palavras de hesitação depois dela são desestimuladas. Metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). Para nós: controle do raciocínio (68.13).
**Etapa D — Melhorar sozinho, com portões (SelfForge).** O modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Gen-3.2: 189/240 contra 174/240 do original.
**O motor (F81) é o que faz tudo isso ser confiável:**
- **81.1 — Gabarito em Rust:** versão lenta e simples das contas do Qwen4, para conferir o motor rápido. Cada peça bate com o gabarito dentro de erro máximo definido antes (0,001 nas contas de precisão normal). Sem ele, não sabemos se o motor calcula certo — só se o texto "parece bom".
- **81.2 — Alarme de piora:** compara a lista das 32 próximas palavras mais prováveis antes e depois de cada mudança. Reprova se a lista muda além do limite, se o texto se separa antes da oitava palavra, se entra em repetição, se a velocidade cai > 7% ou a memória cresce > 256 MB.
- **81.3 — Conversa limpa:** mesma pergunta em duas conversas seguidas, sem fechar o programa. Se a segunda sair diferente, sobrou estado da primeira.
- **81.4 — Planejador de VRAM:** decide quais experts ficam na placa e quais na RAM, sempre deixando folga de 512 MB. Reforça 68.5 e 68.10.
- **81.5 — Regra justa do rascunho:** só diz que o rascunho piorou quando a queda for maior que a variação normal. Medir em várias perguntas (mínimo 3, meta 20). Na CPU, 86% das palavras do rascunho foram aproveitadas e mesmo assim ele deixou o modelo mais lento — a decisão final é velocidade, não aceitação.
- **81.6 — Busca automática de bits:** começa com tudo em 4 bits e devolve 8 bits só às partes mais frágeis, medindo após cada mudança e desfazendo o que não ajuda. Reforça 68.3.
- **81.7 — Ler textos longos mais rápido:** agrupar palavras por especialista e buscar uma vez só. Na CPU, a leitura fica entre 31 e 46 palavras por segundo; uma conversa de 8 mil levou 4,9 minutos até a primeira palavra. Meta: 15% mais rápido no PC-alvo.
- **81.8 — Arquivo que não se estraga:** grava primeiro num arquivo provisório e só troca pelo definitivo no fim, numa única operação. Conferência rápida olha os primeiros e os últimos 4 KB de cada parte. Reforça 68.4.

**Ordem:** 81.1 primeiro (sem ele, nada é confiável) → 81.2 + 81.3 → 81.4 + 81.8 → 81.7, 81.5, 81.6 (cada um só continua se a medição mostrar ganho).
## 2. De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|
| **QUASAR-QAT** (arXiv:2608.13966) | Destilação + escolha de corte por grupo de 128, 15 opções | Apache-2.0 |
| **SDS** (arXiv:2608.07935) | On-policy + freio | — |
| **AES** (arXiv:2611.11901) | Régua da resposta mais curta | — |
| **LiteRT** (google-ai-edge/litert, commit bb5f52c3) | Gabarito de referência, planejador de VRAM, busca de bits, arquivo seguro | Apache-2.0 |
| **Unsloth** | UD-IQ4_XS (20,5 GB, KLD 0,0532) e UD-Q4_K_XL (35,18 GB, KLD 0,0375) como referência de formato | Apache-2.0 |
| **banyohavlusu23** | Receita de LoRA rank 32, 1 época, roteadores congelados, tabela separada via `--ple`, KV q8_0 | Apache-2.0 |
| **DSFFGFG456** | Traços de código e depuração (base do banyohavlusu23) | CC-BY-4.0 |
| **LookAtMyQuant** | Alocação ponderada por Hessiana por camada, 1–8 bits por bloco | — |
| **AutoRound (Intel)** | Calibração com Pile-10k, code/math | — |
| **MixMoE v0.4.0** | Kernel único ramifica por experto em registradores dentro de CUDA Graph | — |

## 3. Número esperado e contra qual variante publicada

**Candidato prioritário a vencer: `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`** (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0; **sem benchmarks no cartão**).
**Nossas metas (medidas no PC-alvo, não em H100):**
- **KLD vs BF16 ≤ 0,035** (melhor que o UD-Q4_K_XL de 0,0375 e o UD-IQ4_XS de 0,0532)
- **Top-1 agreement ≥ 93%** (vs 91,83% do UD-IQ4_XS)
- **PPL em WikiText-2 ≤ 6,6** (vs 6,533 do Q8_0)- **Velocidade ≥ 15 tok/s decode** no i5-13420H + RTX 3050 6 GB (vs 17 tok/s do yoga-ai com imatrix local)
- **Tamanho ≤ 22 GB** (backbone + tabela em IQ4_NL, sem BF16)- **HumanEval ≥ 90%** (vs 90,9% do Edge0 int4)

**Como fazemos MELHOR que o banyohavlusu23:**

| Eles | Nós |
|---|---|
| LoRA rank 32, 1 época | **Rank 64, 2 épocas** com LR scheduling |
| Só atenção + GatedDeltaNet + shared expert | **+ experts roteados** (os 256 por camada) |
| Roteadores congelados | **Roteadores destilados** (Opus julga) |
| Dados só de Fable-5 | **Múltiplos professores** (Opus + Fable + Sonnet + GPT-6), com português |
| Sem benchmarks | **Bancada publicada** (KLD, PPL, tok/s, acurácia) |
| Sem tabela Engram | **Tabela em IQ4_NL** (11,52 GB) + cache de linhas quentes |

**Como cada professor entra:**
- **Opus 5.6** — Juiz principal: avalia qualidade, escolhe o melhor entre candidatos, define critérios de aceitação, revisa o gabarito 81.1 e aprova o plano de bits 81.6.
- **Fable 5.2** — Gerador de dados: cria traços de código e depuração (como o banyohavlusu23 fez com Fable-5), julga qualidade de código.
- **Sonnet 5.5** — Revisão: revisa código gerado, corrige erros, valida saídas, gera dados em português.
- **GPT-6 Astra** — Juiz secundário: avalia em português, verifica coerência, detecta regressões, gera cadeias de raciocínio longas.
- **Todos** — Juízes de portão: votam em cada checkpoint; só promove se passar nos 60 tarefas + 240 de regressão.

**O que medimos para provar que chegamos ao estado da arte:** KLD por variante (não só tamanho de arquivo), perplexidade em holdout, testes de 81.2 (32 palavras, 8 palavras, repetição, velocidade, memória), velocidade no PC-alvo, memória (arquivo ≤ 10% maior que o baseline de 4 bits por igual), robustez (81.3 conversa limpa, 81.8 interrupção de gravação, teste de 4/4 do detectivevoke: 2 contas + 1 código + 1 tool call, temperatura 0).

## 4. Principal risco

**Nenhum método foi publicado num MoE de 35B com atenção híbrida e tabela Engram de ~20 B.** O QUASAR e o SDS foram testados em modelos de 4B e 27B densos; o SelfForge não publica custo de nuvem. O custo de nuvem é estimativa (8 GPUs H100, 12–36 h, US$ 150–400). A destilação pode piorar o português se os dados forem só em inglês — o corpus dourado em português (68.1) entra como portão. E a placa de 6 GB já causou tela azul: se o planejador 81.4 errar, o motor trava.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)1. **81.1:** cada peça bate com o gabarito dentro de erro máximo definido antes (0,001 nas contas de precisão normal); um erro posto de propósito é apontado na camada certa. Se o gabarito não apontar a camada errada, o gabarito está errado.2. **81.2:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada. Se a compressão exagerada passar, o alarme não serve.
3. **81.3:** a mesma pergunta em duas conversas seguidas dá a mesma resposta. Se a segunda sair diferente, sobrou estado.
4. **81.4:** nenhum plano simulado invade a folga de 512 MB; no PC, o uso real fica no máximo 10% diferente do previsto.
5. **81.5:** 20 perguntas repetidas na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara.
6. **81.6:** a receita muda menos as respostas que 4 bits por igual (medido pelo 81.2), com o arquivo no máximo 10% maior.
7. **81.7:** a leitura de 8 mil palavras fica pelo menos 15% mais rápida no PC-alvo, com as mesmas respostas.
8. **81.8:** interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável.

**Regra de ouro:** números do Google são ponto de partida, não promessa. Ganho de velocidade só conta se a medição no PC confirmar.
## 6. O que roda em cada faixa de máquina
| Faixa | Configuração | O que roda |
|---|---|---|
| **(A) 8 GB de RAM, sem placa** | CPU apenas | Backbone em IQ4_XS (~18–20 GB) **não cabe** — usar IQ2_XXS (~13,7 GB) com tabela Engram no SSD sob demanda. Decode lento (31–46 tok/s de leitura na CPU). Só para uso ocasional. |
| **(B) 16 GB sem placa ou placa pequena** | CPU + placa pequena | Backbone em IQ4_XS (~18–20 GB) + tabela em IQ4_NL (11,52 GB) no SSD. Placa pequena só para atenção e experts quentes. |
| **(C) 24 GB + placa de 6 GB (PC do usuário)** | i5-13420H + RTX 3050 6 GB | **Nosso alvo:** backbone em 4 bits (~18–20 GB) + tabela em IQ4_NL (11,52 GB) no SSD, com cache de linhas quentes. Planejador 81.4 decide quais experts ficam na placa (folga de 512 MB). Trava de um processo por vez. Meta: ≥ 15 tok/s decode. |
| **(D) Máquinas maiores (32–64 GB, placa de 12–24 GB)** | RAM + VRAM maiores | Backbone em Q4_K_XL (35,18 GB) ou Q8_0 (60 GB) com tabela em Q8_0 (21,76 GB). Placa maior segura mais experts residentes. Meta: ≥ 30 tok/s decode. |

**Discordo do dossiê em um ponto:** o dossiê diz que "4 bits ≈ 18–20 GB" e "28–30 GB" ao mesmo tempo. O certo é: **18–20 GB é só o backbone; 28–30 GB é com a tabela Engram**. O UD-Q4_K_M (35,18 GB) confirma: 23,66 de backbone + 11,52 de tabela. Quem planeja só com o número do backbone vai travar no PC do usuário.

— claude-opus-5-6 via GhostCLI

— claude-opus-5-6 via GhostCLI · entrada 12729 / saída 3445 tokens
