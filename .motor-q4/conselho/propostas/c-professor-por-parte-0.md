<!-- modelo: claude-opus-5-5 -->
# Professor por parte: o Qwen4-35B-A3B em 4 bits, motor próprio e comportamentos a ensinar

## 1. O que o material realmente prova

O alvo é um MoE de 35 B totais, ~3 B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens), 256 experts por camada, top-8 + 1 compartilhado, e uma tabela de n-gramas (PLE/engram) de ~20,5 B de parâmetros (~10 GB a 4 bits) só na camada 2 [MEDIDO, config oficial]. O PC alvo é i5-13420H (8 núcleos, AVX2), 23,7 GB de RAM DDR5, SSD NVMe e RTX 3050 Laptop 6 GB, Windows 11, com o zylos em Rust [ALEGADO, contexto do usuário].

Nenhum número de velocidade publicado transfere para esse PC: os benchmarks citados usam RTX 3090/4090, H100, M5 Max, DGX Spark ou Apple Silicon. O piso publicado é de 8 GB de VRAM; o teto realista de throughput estimado para o alvo é ~2–4 tok/s com pesos no NVMe ou ~6–12 tok/s com pesos residentes em RAM [MEDIDO/ALEGADO, g023a/g020a]. **Nenhum ganho de velocidade conta até ser medido no PC** — os números do Google (LiteRT) são ponto de partida, não promessa [MEDIDO, F81].

## 2. Quem é o melhor hoje e por quê

O melhor candidato publicado é o **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0): LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces` (CC-BY-4.0); GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0 [MEDIDO]. Ele entra no top-5 da bancada, mas **não publica nenhum benchmark no cartão** — é candidato, não campeão comprovado [MEDIDO].

O melhor professor de código medido no pacote é `greghavens/kimi-k3-coding-and-debugging-traces`, com queda de loss 0,8353 → 0,4218 em 50 steps (a maior da família banyohavlusu23); apache-2.0 [MEDIDO]. O melhor professor de agente/ferramentas é o `ukisai/Swift-Qwen4-35B-A3B` (apache-2.0, gated): Terminal-Bench 2.1 70,11% → 77,12%, DeepSWE v1.1 52,21% → 53,39% e LiveCodeBench +7,1 pp com −48,2% de tokens [MEDIDO]. O melhor professor de raciocínio curto/adaptativo é o **H2S** (arXiv 2609.31382): 4K de saída mantém 97,1% do desempenho de 16K, com 6.647 exemplos e contexto médio de 43,9K [MEDIDO].
## 3. Contradições entre fontes e qual parece certa
- **Tamanho do modelo**: um README afirma "35 B total", outro "56,8 B totais" [MEDIDO, divergência declarada]. A config oficial (40 camadas, 256 experts) sustenta a leitura de ~35 B de corpo + ~20,5 B de tabela PLE — a soma explica os dois números [MEDIDO].
- **"Pensar mais rápido"**: o material traz duas leituras — throughput com/sem drafter (269,3 vs 171,4 tok/s) e qualidade por orçamento de raciocínio (H2S, 97,1%). A segunda é a certa para o comportamento, porque a primeira mede só velocidade de decode, não qualidade por token gasto [MEDIDO].
- **Roteador**: o pacote afirma que o roteador é "grátis" (só troca ponteiros de índice, µs) e, ao mesmo tempo, que ele custa 56,8 B de RAM. As duas coisas são verdadeiras em níveis diferentes: o roteador é barato em tempo, caro em memória — a decisão de bits por expert (quentes 8 bits, frios 4 bits) resolve o segundo, não o primeiro [MEDIDO].
## 4. O que ainda NÃO se sabe

- Nenhum professor da GhostCLI foi medido por capacidade no pacote: não há mapa professor→capacidade executado, só candidatos [MEDIDO, ausência].- Nenhum número de KLD, PPL ou tokens/s medido para 4 bits neste hardware específico [MEDIDO, ausência].
- Calibração de confiança, "não sei", pedido de esclarecimento, replanejamento ao falhar e uso de memória não têm métrica publicada no material [MEDIDO, ausência].- O ganho de velocidade do 81.7 (agrupar tokens por expert) é desconhecido no PC; o llama.cpp já faz parte disso [MEDIDO, F81].
## 5. O plano: como cada professor entra e o que medimos

**Programação** — professor: Kimi K3 (traços de código/debugging) + DeepSeek-V4.1-Flash (loss 1,0468 → 0,9951 em 50 steps). Método: destilação (SFT sobre trajetórias). Medir: HumanEval+/164, MBPP+/378, LiveCodeBench/130 com IC95 [MEDIDO].

**Agente/ferramentas** — professor: Swift-Qwen4 (Terminal-Bench 77,12%) e Fara1.5-27B (SFT com trajetórias executadas e verificadas). Método: SFT com pares de preferência (chosen/rejected). Medir: taxa de JSON válido de primeira, Terminal-Bench, BFCL v3 [MEDIDO].

**Português** — professor: nenhum medido; usar dados próprios em PT (corpus dourado 68.1) com juiz Opus 5.5. Método: SFT + DPO. Medir: benchmarks PT próprios, não importados [ALEGADO].

**Raciocínio** — professor: H2S (97,1% com 4K de saída) + Qwen3.5-35B-A3B (HMMT 85,6, AIME2024 90,83). Método: destilação on-policy com cadeias curtas. Medir: AIME, GPQA, tokens de raciocínio por tarefa [MEDIDO].

**Factualidade** — professor: Qwen4 base (MMLU-Pro 83,86, TriviaQA 80,2%). Método: edição de pesos (abliteration) + DPO. Medir: MMLU-Pro, TriviaQA, taxa de "não sei" [MEDIDO].
**Decisão** — professor: Nemotron 3.5 Decision 8B (abstenção calibrada, ECE). Método: cabeça de decisão sobre backbone congelado (frozen_head). Medir: ECE, taxa de abstenção, custo por decisão [MEDIDO].

**Resumo** — professor: H2S + Oracle Agent Memory (93,8% LongMemEval, 10,7× menos tokens). Método: destilação de trajetórias de compressão. Medir: recall após 3 rodadas, tokens de contexto por tarefa [MEDIDO].

**Rascunho/MTP** — professor: o próprio MTP do modelo (aceitação 83%, 3,46 tokens/passo no QUASAR). Método: treino do drafter com o motor. Medir: taxa de aceitação, tok/s no PC [MEDIDO].

**Roteador dos especialistas** — professor: o Qwen4 original (256 experts, top-8). Método: edição de pesos por sensibilidade (quentes 8 bits, frios 4 bits). Medir: distribuição de experts, KLD por camada, ΔNLL [MEDIDO].

## 6. Comportamentos a ensinar (19/12)

- **Pensar mais rápido**: raciocínio curto/adaptativo, orçamento por dificuldade, pular o pensar no fácil, cadeias curtas destiladas, pensamento latente. Professor: H2S. Medir: tokens de raciocínio por tarefa, qualidade mantida [MEDIDO].- **Planejar**: gerar e seguir plano, decompor, replanejar ao falhar. Professor: ContextPipe (Plan/Bind/Optimize/Execute/Feedback). Medir: taxa de plano seguido até o fim [MEDIDO].
- **Laços**: auto-verificação, laço de agente com ferramentas, laço de camadas LoopRes e quando parar. Professor: SVA (candidatos → sandbox → evidência → seleção → repair). Medir: taxa de correção, iterações por tarefa [MEDIDO].
- **Pedir esclarecimento**: perguntar quando incerto. Professor: Qulac (>170% P@1 com uma pergunta). Medir: taxa de perguntas úteis [MEDIDO].
- **Calibrar confiança / dizer não sei**: professor: MV-Critic com penalidade de incerteza. Medir: ECE, taxa de abstenção [ALEGADO].
- **Usar memória**: professor: Oracle Agent Memory (SQLite/DuckDB no NVMe). Medir: recall de memória, MemTrace [MEDIDO].
- **Resumir contexto longo**: professor: Transparent-compact (erros confiantes −7 a −16 pp, recall 94–100%). Medir: recall após compactação [MEDIDO].
- **Seguir instruções em PT**: professor: yasono-enpitsu (instruções mecânicas 10/12 vs 7/12). Medir: obediência em PT [MEDIDO].

## 7. Como provar que chegamos ao estado da arte

1. **Gabarito** (81.1): versão lenta e simples do Qwen4 em Rust, apontando a primeira camada divergente — erro de conta aparece no teste da peça, não semanas depois [MEDIDO, F81].
2. **Alarme de piora** (81.2): comparar as 32 próximas palavras antes/depois de cada mudança; reprova se a lista muda além do limite, se o texto se separa antes da oitava palavra, se entra em repetição, se a velocidade cai >7% ou a memória cresce >256 MB [MEDIDO, F81].
3. **Conversa limpa** (81.3): mesma pergunta em duas conversas seguidas, sem fechar o programa, exige a mesma resposta [MEDIDO, F81].
4. **Planejador de placa** (81.4): decidir antes de carregar quais experts ficam na placa (6 GB) e quais na RAM, com folga de 512 MB e custo de trazer do NVMe [MEDIDO, F81].5. **Regra justa para o rascunho** (81.5): só declarar piora se a queda passar de 5 pontos ou da variação normal; na CPU, 86% de aceitação ainda deixou o modelo mais lento — a velocidade decide [MEDIGO, F81].
6. **Busca automática de bits** (81.6): começar com tudo em 4 bits e devolver 8 bits só às partes mais frágeis, medindo após cada mudança [MEDIDO, F81].
7. **Arquivo que não se estraga** (81.8): gravar primeiro num arquivo provisório e só trocar no fim, numa única operação; conferência rápida nos primeiros e últimos 4 KB de cada parte [MEDIDO, F81].
**Critério final**: o Qwen4-35B-A3B em 4 bits, rodando no PC alvo, bate os números de referência (GPQA 86,6, AIME 90,83, Terminal-Bench 77,12%) com KLD ≤ 0,05 e velocidade medida no i5-13420H/RTX 3050 — não em GPU de nuvem.

---
## 8. Proposta do conselheiro (até 900 palavras)

### O que fazer
**Não treinar um modelo novo. Transformar o Qwen4-35B-A3B em quatro camadas, nesta ordem, e só promover uma camada quando o alarme da anterior passar.**
1. **Gabarito primeiro (81.1).** Portar para Rust a referência simples do LiteRT (Apache-2.0, `litert/vendors/nvidia/trtllm/*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc`) e montar um Qwen4 em miniatura com números sorteados. O motor rápido e o gabarito rodam a mesma entrada; o teste aponta a primeira camada divergente. Sem isso, qualquer ganho de velocidade é chute.
2. **Comprimir por sensibilidade (81.6 + QUASAR).** Começar com tudo em 4 bits, medir KLD por camada contra o gabarito, e devolver 8 bits só às partes frágeis (roteador, atenção, especialista compartilhado, tabela PLE). O QUASAR (arXiv 2608.13966) mostra que a vantagem real está em 2–3 bits; em 4 bits o ganho é pequeno — então o valor está em *onde* gastar os 8 bits, não em um algoritmo mágico. Usar Hadamard antes de quantizar (loyal-6gb) para tirar valores extremos.

3. **Destilar por capacidade, não por modelo (SDS + AES).** Cada professor ensina uma coisa só, com dados gerados por ele e julgados por outro. SDS (arXiv 2608.07935) para manter qualidade com menos tokens; AES (arXiv 2611.11901) para cadeias curtas sem perder acerto. O aluno aprende on-policy: gera, é corrigido, aprende com o próprio erro.4. **Motor que se confere sozinho (81.2–81.8).** Alarme de piora por top-32 logits, teste de conversa limpa, planejador de placa (81.4), regra justa para o rascunho (81.5), arquivo atômico (81.8). Nenhum número de nuvem vira promessa: tudo medido no i5-13420H / RTX 3050.

### De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|| **QUASAR** (arXiv 2608.13966) | Busca de bits por grupo de 128 pesos, destilação por KLD | Apache-2.0 |
| **SDS** (arXiv 2608.07935) | Destilação on-policy com freio de retorno | Apache-2.0 |
| **AES** (arXiv 2611.11901) | Cadeias curtas, penalidade só em hesitação | Apache-2.0 || **Swift-Qwen4** (ukisai) | Terminal-Bench 77,12%, −48,2% tokens | Apache-2.0 |
| **LiteRT** (google-ai-edge) | Referência de cálculo, guard de 81.2, planejador 81.4 | Apache-2.0 |
| **banyohavlusu23** | LoRA rank 32, roteadores congelados, `--ple` | Apache-2.0 / CC-BY-4.0 |

### Número esperado e contra quem

**Alvo: bater o banyohavlusu23 em 4 bits, com benchmarks publicados.** Ele tem LoRA rank 32, 1 época, sem benchmarks no cartão. Nosso alvo: **KLD ≤ 0,05** contra o base, **GPQA ≥ 86,6** e **AIME ≥ 90,83** mantidos, **Terminal-Bench ≥ 77,12%** (nível Swift), e **−48% de tokens de raciocínio** vs. base (AES). Se o 81.2 reprovar, não é estado da arte — é só um arquivo menor.

### Principal risco

**O roteador.** Se a quantização errar a escolha dos 8 experts, o erro se propaga por 40 camadas e nenhum LoRA de rank 32 conserta. Por isso o roteador fica em 8 bits e o 81.6 mede KLD por camada antes de qualquer destilação. Segundo risco: a tabela PLE de ~20,5 B (~10 GB a 4 bits) não cabe no PC sem o planejador 81.4 — sem ele, o modelo é bonito no papel e trava na prática.
### Como provar na bancada
Critério que falha se o trabalho estiver errado: **81.2** — comparar as 32 próximas palavras antes/depois de cada mudança. Reprova se a lista muda além do limite, se o texto se separa antes da oitava palavra, se entra em repetição, se a velocidade cai >7% ou a memória cresce >256 MB. **81.3**: mesma pergunta, duas conversas seguidas, sem fechar o programa — a resposta tem que ser idêntica. **81.5**: só declarar piora se a queda passar de 5 pontos ou da variação normal. Nenhum número de nuvem vira promessa.
### Faixas de máquina
| Faixa | O que roda | O que não roda |
|---|---|---|
| **A — 8 GB RAM, sem placa** | Qwen4 em 4 bits, PLE no SSD, ~2–4 tok/s | Nenhum professor grande; só gabarito + destilação leve |
| **B — 16 GB, placa pequena** | Qwen4 4 bits + LoRA rank 32, 81.4 ativo | Destilação completa (precisa de nuvem) |
| **C — 24 GB + RTX 3050 6 GB** | **O alvo**: Qwen4 4 bits, 81.1–81.8 completos, ~6–12 tok/s | — |
| **D — 32–64 GB, placa 12–24 GB** | Qwen4 4 bits + busca 81.6 completa + treino LoRA local | — |

**Discordância com o dossiê:** o dossiê trata o banyohavlusu23 como "melhor candidato" — eu o trato como **ponto de partida, não como teto**. Ele não tem benchmarks; sem medição, não há o que vencer. O plano acima o usa como base de LoRA e o supera com dados próprios em PT, múltiplos professores e avaliação publicada.

— claude-opus-5-6 via GhostCLI · entrada 8204 / saída 4082 tokens
