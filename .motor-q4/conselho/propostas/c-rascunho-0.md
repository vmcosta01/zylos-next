<!-- modelo: claude-opus-5-5 -->
# Rascunho no Qwen4-35B-A3B: o que fazer, com quem copiar e como provar

## 1. O que fazer

**Não comprar um rascunhador novo. Começar pelo MTP que já vem no modelo, medir no PC real, e só depois tentar melhorar.**

O MTP (multi-token prediction) é uma cabeça de 1 camada que prevê o próximo token a partir do estado oculto. Ela já está no checkpoint do Qwen4-35B-A3B (blk.40, ~2 B de parâmetros, ~2,01 GB em Q8_0). Não precisa treinar nada, não precisa de segundo modelo, não precisa de VRAM extra. É o único rascunho que já existe no arquivo que vamos usar.A regra de decisão é a da 81.5: **a velocidade decide, não a aceitação.** Na CPU, 86% das palavras do rascunho foram aproveitadas e mesmo assim o modelo ficou mais lento. Então o rascunho só fica ligado se o tok/s medido no i5-13420H + RTX 3050 6 GB subir. Sem isso, ele é desligado — e o fallback é n-gram (ver 81.5).

**Ordem de trabalho (F81):**
1. **81.1 — Gabarito em Rust (P0, ~5 dias).** Versão lenta e simples das contas do Qwen4, para conferir o motor rápido. Aponta a primeira camada que diverge. Sem ele, nenhum número de aceitação é confiável.
2. **81.2 — Alarme palavra por palavra (P1, ~4 dias).** Compara as 32 próximas palavras mais prováveis antes e depois de cada mudança. Reprova se a lista muda além do limite, se o texto se separa antes da oitava palavra, se entra em repetição, se a velocidade cai >7% ou se a memória cresce >256 MB.
3. **81.3 — Teste de conversa limpa (P1, ~1 dia).** Mesma pergunta em duas conversas seguidas, sem fechar o programa; exige a mesma resposta. Garante que o estado do rascunho (Gated DeltaNet) não vaza entre conversas.
4. **81.4 — Planejador do que vai para a placa (P1, ~2 dias).** Decide quais grupos de especialistas ficam na GPU (6 GB) e quais ficam na RAM, com folga de 512 MB. Reforça 68.5 e 68.10.
5. **81.5 — Regra justa para o rascunho (P1, ~1 dia).** Só diz que o rascunho piorou quando a queda for maior que a variação normal (mínimo 20 medições, queda >5 pontos ou >desvio padrão). Reforça 68.8.
6. **81.6 — Busca automática de bits por parte (P1, ~4 dias).** Começa com tudo em 4 bits e devolve 8 bits só às partes frágeis, medindo após cada mudança. Reforça 68.3.
7. **81.7 — Ler textos longos mais rápido (P1, ~3 dias).** Agrupa palavras por especialista, busca uma vez só, prevê a próxima palavra só no fim do texto. Meta: leitura de 8 mil palavras ≥15% mais rápida no PC, com as mesmas respostas.
8. **81.8 — Arquivo do modelo que não se estraga (P1, ~2 dias).** Grava primeiro num arquivo provisório e só troca pelo definitivo no fim, numa única operação. Reforça 68.4.
## 2. De quem copiar (repositório/artigo, licença)

| Fonte | O que copiar | Licença |
|---|---|---|
| **ggml-org/Qwen4-35B-A3B-GGUF** | MTP nativo, Q8_0, estrutura do arquivo | Apache-2.0 |
| **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** | LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces | Apache-2.0 (modelo); CC-BY-4.0 (dados) |
| **QUASAR-QAT** | Destilação com QAT, escolha de "corte" por grupo de 128 pesos | Apache-2.0 |
| **SelfForge** | Portões de qualidade: 60 tarefas + 240 de regressão | — |
| **LiteRT (google-ai-edge/litert)** | Referência de cálculo (81.1), planejador de colocação (81.4), regra de aceitação (81.5), busca de bits (81.6), agrupamento por especialista (81.7), escrita atômica (81.8) | Apache 2.0 |
| **arXiv 2302.01318** | Decodificação especulativa clássica (greedy + amostragem residual) | — || **arXiv 2406.14948 (EAGLE-3)** | Árvore de tokens com features ocultas — referência de comparação, não de implementação | — |
| **arXiv 2602.06036 (DFlash)** | Difusão em bloco, um forward para o bloco inteiro — referência de comparação | — |

## 3. Números esperados e contra qual variante publicada
**Baseline (sem rascunho):** CPU i5-8400, 8,92 tok/s. Com MTP: 12,64 tok/s (×1,42). [MEDIDO — g007a]

**Meta do nosso motor (PC real):** ≥1,4× sobre o baseline sem rascunho, em prosa, código e matemática. Aceitação ≥0,80 em prosa, ≥0,85 em código (padrão medido em GPU). [MEDIDO — g020a]

**Contra o candidato prioritário (Fable-5-Coding-Distilled):** ele tem LoRA rank 32, 1 época, sem benchmarks no cartão. Nosso alvo: **mais tensores treinados, vários professores, português, e avaliação publicada.** Se o nosso modelo não bater o dele em pelo menos um domínio (código, português ou velocidade), a destilação falhou.
**Contra DFlash2 (RadixArk):** accept length pooled 4,354 (T=1,0) / 4,664 (greedy) em 2.430 chamadas. Nosso alvo: accept length ≥4,5 em GSM8K/MATH-500, com o mesmo protocolo de medição.
**Contra QUASAR:** GPQA ≥81,8% (padrão do Q4_K_M do QUASAR). [MEDIDO — QUASAR]

## 4. Principal risco

**O rascunho fica mais lento que o alvo.** Na CPU, 86% de aceitação não garantiu ganho — o custo de verificar o bloco comeu o ganho. Por isso a 81.5 existe: medir tok/s efetivo, não só aceitação. Se o MTP não passar no teste no i5-13420H, ele fica desligado e o n-gram (81.5, fallback) assume. O segundo risco é o português: nenhum número publicado mede aceitação em português. O corpus dourado em português (68.1) é o portão — sem ele, a destilação pode melhorar o inglês e piorar o português.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)
1. **81.1:** erro posto de propósito é apontado na camada certa. Se o gabarito não aponta a camada, ele não serve.2. **81.2:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada.
3. **81.3:** mesma pergunta, duas conversas seguidas, mesma resposta. Se divergir, há vazamento de estado.
4. **81.5:** 20 medições na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara.
5. **81.7:** leitura de 8 mil palavras ≥15% mais rápida no PC, com as mesmas respostas. Se as respostas mudarem, o agrupamento está errado.
6. **81.8:** interromper a gravação em vários pontos sempre deixa um arquivo inteiro e utilizável.

## 6. O que roda em cada faixa de máquina
| Faixa | Configuração | O que roda |
|---|---|---|
| **A** | 8 GB RAM, sem placa | Motor Rust puro, MTP desligado, n-gram fallback. Modelo em 4 bits, tabela Engram no SSD. Velocidade: ~9 tok/s (padrão i5-8400). |
| **B** | 16 GB, sem placa ou placa pequena | MTP ligado se passar no teste 81.5; planejador 81.4 com folga de 512 MB. |
| **C** | 24 GB + RTX 3050 6 GB (PC do usuário) | Alvo principal. 81.1–81.8 completos. Meta: ≥1,4× sobre baseline, aceitação ≥0,80 prosa / ≥0,85 código. |
| **D** | 32–64 GB, placa 12–24 GB | DFlash2 / EAGLE-3 como rascunhadores secundários, batch maior, busca de bits 81.6 com mais iterações. |

## Papéis dos professores (GhostCLI)

| Modelo | Papel | O que faz ||---|---|---|
| **Opus 5.6** | Juiz principal | Avalia qualidade de saída, português, regressão; decide promoção de versão |
| **Fable 5.2** | Gerador de dados | Cria prompts, traços de código, casos de teste; revisa qualidade dos dados |
| **Sonnet 5.5** | Revisora | Revisa código, verifica consistência, detecta regressões |
| **GPT-6 Astra** | Segundo juiz | Avalia em domínios diferentes (código, matemática, agente) |

**O que medimos para provar estado da arte:** velocidade (tok/s no PC real, com e sem rascunho), aceitação (≥0,80 prosa, ≥0,85 código), qualidade (GPQA ≥81,8%, GSM8K/MATH-500 accept length ≥4,5), português (corpus dourado 68.1), e estabilidade (81.3 e 81.8 sempre passando).

— claude-opus-5-6 via GhostCLI · entrada 10169 / saída 2330 tokens
