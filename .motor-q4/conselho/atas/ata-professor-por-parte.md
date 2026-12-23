# ATA — Professor por parte

## 1. Decisão e motivo

**Decisão:** transformar o nosso próprio Qwen4-35B-A3B em 4 bits, com motor próprio em Rust, usando os modelos da GhostCLI como professores, juízes e revisores. Não compramos um modelo pronto. O candidato banyohavlusu23 entra no top-5 da bancada, mas não é o teto: elenão publica nenhum benchmark no cartão.**Motivo:** o alvo é o nosso Qwen4, não o que cabe no PC. O PC do usuário (i5-13420H, 23,7 GB de RAM, RTX 3050 de 6 GB) é a bancada de prova, não o limite do modelo. A ordem é: primeiro o motor que se confere (F81), depois a compressão, depois o ensino por partes, depois o laço noturno.
**Fato medido:** o Qwen4 tem 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens), 256 especialistas por camada, 8 escolhidos + 1 compartilhado, e uma tabela de n-gramas (PLE/engram) de ~20,5 B de parâmetros, só na camada 2, cerca de 10 GB a 4 bits. **Aposta:** nenhum número de velocidade publicado transfere para esse PC — os benchmarks usam RTX 3090/4090, H100, M5 Max. Nenhum ganho de velocidade conta até ser medido no i5-13420H.## 2. De quem copiamos e licença
| Fonte | O que copiamos | Licença |
|---|---|---|
| QUASAR-QAT (arXiv 2608.13966) | Compressão por grupo de 128 pesos, 15 opções, destilação por KLD | Apache-2.0 || SDS (arXiv 2608.07935) | Destilação on-policy com freio de retorno | Apache-2.0 || AES (arXiv 2611.11901) | Cadeias curtas, penalidade só em hesitação | Apache-2.0 |
| google-ai-edge/litert (bb5f52c3) | Gabarito de referência, guard, planejador de experts, busca de bits | Apache-2.0 |
| ukisai/Swift-Qwen4-35B-A3B | Método de agente: Terminal-Bench 70,11% → 77,12%, −48,2% de tokens | Apache-2.0, gated |
| banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF | LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, KV q8_0, `--ple` | Apache-2.0; dados CC-BY-4.0 |
| loyal-6gb | Rotação Hadamard e política de precisão (quente 8 bits, frio 4 bits) | — |
| SelfForge | Laço noturno com portões (60 tarefas + 240 de regressão) | — |

**Fato medido:** o código do QUASAR só cobre atenção e MLP densos — especialistas e roteador do MoE não estão cobertos. Nós estendemos. **Aposta:** o custo de nuvem (8 GPUs H100, 12–36 h, US$ 150–400) é palpite do modelo, não do artigo. Piloto pequeno primeiro.

## 3. Número-alvo e contra qual variante

**Contra:** o banyohavlusu23 (sem benchmarks no cartão) e o Q4_K_M do QUASAR (GPQA 81,8% — empata com o original).

**Alvo:** bater o banyohavlusu23 em HumanEval+/MBPP+/LiveCodeBench com IC95 publicado, manter GPQA 86,6 e AIME 90,83 como referências (não como garantia), Terminal-Bench 77,12% como referência do Swift, KLD ≤ 0,05 contra o original 16 bits, e velocidade medida no PC. **Fato medido:** em 4 bits a vantagem do QUASAR sobre métodos comuns é pequena (41,0 vs 41,1); em 2–3 bits é grande. O valor está em onde gastar os 8 bits, não num algoritmo mágico.
## 4. Divergências
**claude-opus-5-5 (dossiê):** tratou o banyohavlusu23 como "melhor candidato" e o critério final como meta. **Muda?** Não — vira ponto de partida, não teto.
**claude-opus-5-6 (dossiê):** propôs abliteration para factualidade. **Muda?** Sim — abliteration destrói calibração e "não sei". Trocar por DPO com recusa calibrada.**gpt-6-astra:** colocou o roteador primeiro, não por último. **Muda?** Sim — a Etapa A começa pelo roteador, porque se ele errar, tudo treina sobre areia.**claude-opus-5-6 (proposta):** discordou do critério final — KLD ≤ 0,05 contradiz SDS e AES, que mudam o modelo de propósito. **Muda?** Sim — KLD vira alarme de regressão, não meta. E o MTP é opcional medido, não ganho: na CPU, 86% de aceitação deixou o modelo mais lento.

**claude-sonnet-5-5 (proposta):** concordou com o dossiê, sem divergência nova.

**nvidia/nemotron-3.5-super-vl-120b-a12b e poolside/laguna-xs-2.1:** propostas com revisão ERRO_GRAVE — ver seção 5.

## 5. O que fica para teste na bancada

**Quantas propostas vieram com ERRO_GRAVE: 2 de 6** (nvidia/nemotron-3.5-super-vl-120b-a12b e poolside/laguna-xs-2.1). Nenhum fato ou número refutado por essas revisões foi usado como base nesta ata — só metas e opiniões.
**Testes obrigatórios (F81):**- **81.1 — Gabarito do Qwen4 em Rust:** segunda referência de paridade ao lado do loopy. Critério: erro posto de propósito apontado na camada certa; erro máximo pré-definido (0,001 nas contas de precisão normal).
- **81.2 — Alarme de piora:** comparar as 32 próximas palavras antes/depois. Reprova se a lista mudar além do limite, se o texto se separar antes da oitava palavra, se entrar em repetição, se a velocidade cair >7% ou a memória crescer >256 MB.- **81.3 — Conversa limpa:** mesma pergunta duas vezes seguidas, sem fechar o programa, exige a mesma resposta.
- **81.4 — Planejador de placa:** nenhum plano simulado invade a folga de 512 MB; uso real na placa difere no máximo 10% do previsto.
- **81.5 — Regra justa do rascunho:** só declarar piora se a queda passar de 5 pontos ou da variação normal. Na CPU, 86% de aceitação ainda deixou o modelo mais lento — a velocidade decide.
- **81.6 — Busca automática de bits:** começa com tudo em 4 bits, devolve 8 bits só às partes frágeis. Critério: arquivo no máximo 10% maior, com ganho de qualidade medido pelo 81.2.- **81.7 — Leitura mais rápida:** agrupar tokens por especialista. Critério: leitura de 8 mil palavras pelo menos 15% mais rápida no PC, com as mesmas respostas. **Fato medido:** na CPU a leitura fica entre 31 e 46 palavras/s e uma conversa de 8 mil levou 4,9 minutos até a primeira palavra. O ganho no PC é desconhecido e o llama.cpp já faz parte disso — se não mostrar ganho, o item é descartado.
- **81.8 — Arquivo que não se estraga:** gravação provisória + troca atômica. Critério: interromper a gravação em vários pontos sempre deixa um arquivo inteiro e utilizável.
**Testes de ensino:** ablação por professor (tirar os traços do professor X tem que derrubar a métrica da parte que X ensina); tarefas privadas e frescas, que nenhum professor viu; corpus dourado em português como portão.

## 6. O que roda em cada faixa de máquina

**A — 8 GB de RAM, sem placa:** não roda o Qwen4 inteiro. Roda o gabarito 81.1, o reescritor 81.8, o decompilador e um destilado pequeno. **Aposta:** um destilado 1,5–3 B em 2–3 bits, onde o QUASAR brilha mais.

**B — 16 GB, sem placa ou placa pequena:** corpo em 4 bits sem a tabela Engram, KV q8_0, contexto curto. Serve para avaliação e laço de treino leve, não para uso fluente.**C — 24 GB + placa de 6 GB (PC do usuário):** corpo residente em RAM, especialistas quentes na RTX 3050 com folga de 512 MB, tabela Engram no SSD com cache de linhas quentes, precisão mista (8 bits em roteador, atenção, especialista compartilhado e embeddings; 4 bits nos 256 especialistas), MTP ativo só se a medição mandar. **Fato medido:** o teto realista estimado é ~2–4 tok/s com pesos no NVMe ou ~6–12 tok/s com pesos residentes em RAM — é estimativa, não promessa.

**D — 32–64 GB, placa de 12–24 GB:** tabela inteira em RAM, busca completa de bits (81.6), treino LoRA local, batch para gerar dados. Não cabe tudo na GPU — a tabela de ~10 GB a 4 bits continua no SSD ou na RAM.

## 7. Riscos no PC do usuário

1. **A placa já causou tela azul.** Trava de um processo por vez, planejador 81.4 com folga de 512 MB, e nunca encher os 6 GB por completo.2. **A tabela Engram de ~10 GB fica no SSD.** Se o cache de linhas quentes falhar, o PC trava. O `--ple` fora vira obrigatório, não opcional.
3. **O roteador é barato em tempo e caro em memória.** Se a quantização errar a escolha dos 8 experts, o erro se propaga por 40 camadas e nenhum LoRA de rank 32 conserta.
4. **Destilação pode piorar o português** se os dados forem só em inglês. O corpus dourado em português entra como portão.
5. **Nenhum professor da GhostCLI foi medido por capacidade.** Os papéis abaixo são hipóteses a validar, não fatos.

## Como cada professor GhostCLI entra

**Fato medido:** nenhum professor da GhostCLI foi medido por capacidade no pacote — não há mapa professor→capacidade executado, só candidatos. Os papéis abaixo são **apostas** a validar por ablação.

- **Opus 5.5/5.6:** juiz-chefe e revisor. Gera o corpus dourado em português, avalia saídas, assina a promoção nos portões. Medir: acordo do juiz com especialistas humanos, taxa de "não sei" calibrada.- **Fable 5/5.2:** gera traços de código e debugging — a mesma matéria-prima do candidato, em versão nossa e maior. Medir: HumanEval+/MBPP+/LiveCodeBench com IC95.
- **Sonnet 5.5:** volume barato — reescritas, pares chosen/rejected, rótulos de "não sei", normalização do português. Medir: obediência em PT, taxa de JSON válido de primeira.- **GPT-6 Astra:** juiz adversarial de segunda opinião, pareamento cego, caça a regressões. Medir: taxa de regressões pegas que o juiz-chefe perdeu.

**Professores de método (não GhostCLI):** Kimi K3 (traços de código, loss 0,8353 → 0,4218 em 50 steps), Swift-Qwen4 (agente, Terminal-Bench 77,12%), H2S (raciocínio curto, 97,1% com 4K de saída), Nemotron 3.5 Decision 8B (abstenção calibrada, ECE), Qwen4 base (factualidade, MMLU-Pro 83,86).

**Como fazemos melhor que o banyohavlusu23:** traços nossos de vários professores, português de verdade, mais tensores treinados (não só atenção + GatedDeltaNet + compartilhado), tabela Engram tratada em vez de descartada, e avaliação publicada com IC95 — ele não publicou nenhum benchmark.

**Prova de estado da arte:** bater o banyohavlusu23 nos benchmarks de código com IC95, manter GPQA 86,6 e AIME 90,83 como referências, Terminal-Bench 77,12% como referência do Swift, KLD ≤ 0,05 como alarme de regressão, e velocidade medida no i5-13420H/RTX 3050 — não em GPU de nuvem.

— claude-fable-5.2 via GhostCLI · entrada 25977 / saída 2965 tokens
