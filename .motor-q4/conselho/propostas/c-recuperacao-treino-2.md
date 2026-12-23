<!-- modelo: claude-sonnet-5-5 -->
# Recuperação de qualidade: o nosso Qwen4-35B-A3B em 4 bits

## 1. O que fazer

Não é "quantizar e torcer". É uma receita em quatro etapas, nesta ordem, sobre o **nosso** Qwen4-35B-A3B (35B totais, ~3B ativos, 40 camadas, 256 especialistas por camada, tabela Engram de ~20B só na camada 2, cabeça MTP de 1 camada):

**Etapa A — Comprimir sem perder qualidade (QUASAR estendido ao MoE).** O modelo em 16 bits é o professor; a cópia comprimida imita as saídas dele (destilação), escolhendo por grupo de 128 pesos o melhor "corte" entre 15 opções, com peso maior nos números mais sensíveis. Roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits (ou menos). Opcional: rotação Hadamard antes de comprimir. O código do QUASAR só cobre atenção e MLP densos — especialistas e roteador do MoE precisam ser estendidos por nós.
**Etapa B — Ensinar sem esquecer (SDS).** O professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo gerando sozinho, com um "freio" puxando de volta ao caminho certo. Mantém 93% da nota em matemática difícil após treinar outra tarefa (treino comum: 53%). Para nós: português, ferramentas e estilo do zylos, sem quebrar o resto.
**Etapa C — Pensar menos sem errar mais (AES).** Entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua são desestimuladas. Metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). Numa CPU, metade dos tokens é quase o dobro de velocidade.

**Etapa D — Melhorar sozinho, com portões (SelfForge).** O modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Gen-3.2: 189/240 contra 174/240 do original, zero regressões.

**Motor (F81, "Motor que se confere sozinho"):** 81.1 gabarito do Qwen4 em Rust (segunda referência de paridade ao lado do loopy, aponta a primeira camada errada); 81.2 alarme palavra por palavra (top-32, reprova se a lista muda além do limite, texto se separa antes da 8ª palavra, repetição, velocidade cai >7% ou memória cresce >256 MB); 81.3 conversa limpa (mesma pergunta duas vezes, mesma resposta); 81.4 planejador do que vai para a placa (folga de 512 MB, custo de trazer de volta, reforça 68.5 e 68.10); 81.5 regra justa para o rascunho (só reprova se a queda passar de 5 pontos ou da variação normal, o que for maior; meta 20 perguntas); 81.6 busca automática de bits por parte (começa tudo em 4 bits, devolve 8 bits só às partes frágeis, reforça 68.3); 81.7 ler textos longos mais rápido (agrupar por especialista, blocos até 256); 81.8 arquivo que não se estraga (grava em provisório, troca numa operação só, conferência rápida de 4 KB nas pontas, reforça 68.4).
## 2. De quem copiar

- **QUASAR-QAT** (arXiv:2608.13966, Apache-2.0) — Etapa A.
- **SDS** (arXiv:2608.07935) — Etapa B.
- **AES** (arXiv:2611.11901) — Etapa C.
- **SelfForge** — Etapa D (laço noturno F43.14/15).
- **LiteRT do Google** (Apache 2.0, `litert/vendors/nvidia/trtllm/*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc`, `compiler/moe_placement.h`, `litert_quantizer/.../auto_quant`) — gabarito e planejador da F81. Não usar o LiteRT direto: é C++, a casca Rust não usa a placa NVIDIA no Windows.
- **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem Engram, via `--ple`; KV q8_0) — ponto de partida, não teto.- **Tiiny QAT** (Q4_0, 42,33 GB) — referência de qualidade completa (PPL, KL, benchmarks vs BF16).
- **XOLOTL** — LoRA de "heal" recuperou 59% do gap de KL de um quant de 1,6 bit.
- **loopy** — primeira referência de paridade; o gabarito 81.1 é a segunda.

## 3. Número esperado e contra qual variante
**Contra o banyohavlusu23** (o candidato prioritário, sem benchmarks no cartão): nosso alvo é **KLD ≤ 0,0375 e top-1 agreement ≥ 95,0% vs BF16** (UD-Q4_K_XL), **PPL ≤ 2,27** (BF16: 2,25; Tiiny QAT: 2,2702), **BFCL v3 0,863–0,870** em 4 bits, **RULER 32/64/128K = 1,000**, e **MMLU-Pro/GPQA/AIME** dentro de 1 p.p. do BF16. Em velocidade no PC-alvo: leitura de 8 mil palavras **≥ 15% mais rápida** que a base (81.7) e rascunho MTP com **83% de aceitação, 3,46 tokens/passo** (QUASAR) — mas só conta se medido no i5-13420H / RTX 3050 6 GB. **Discordo do dossie onde ele trata "35B" e "56,8B" como equivalentes:** a config oficial é 35B (3B ativos); os 56,8B incluem a tabela Engram (~20B) + MTP (~2B) + experts duplicados. Confirmar o total antes de calcular GB. Também discordo de tratar o ganho do QUASAR em 4 bits como grande: Qwen3-4B deu 41,0 vs 41,1 — o ganho real está em 2–3 bits; em 4 bits, o que importa é a política mista 8/4 bits.

## 4. Principal risco

**Nenhum método foi publicado num MoE de 35B com esta arquitetura** (exceto Swift, sem receita completa, e SelfForge, sem custo). O maior risco é a **destilação piorar o português** se os dados forem só em inglês — o corpus dourado em português (68.1) entra como portão. Segundo risco: a **tela azul da RTX 3050** — por isso a placa só é usada por uma trava, um processo por vez, e o sampler fica na CPU.

## 5. Como provar na bancada

Critério que falharia se o trabalho estivesse errado: **81.2** — duas execuções da mesma versão passam sem aviso e uma compressão exagerada de propósito é reprovada; **81.3** — a segunda conversa dá a mesma resposta (se não, sobrou estado); **81.1** — um erro posto de propósito é apontado na camada certa; **81.4** — nenhum plano simulado invade a folga de 512 MB e o uso real fica no máximo 10% diferente do previsto; **81.5** — 20 perguntas repetidas não disparam alarme e uma piora de 10 pontos posta de propósito dispara; **81.6** — a receita muda menos as respostas que o 4 bits por igual, com o arquivo no máximo 10% maior; **81.8** — interromper a gravação em vários pontos sempre deixa um arquivo inteiro. E o portão final: KLD/PPL/BFCL/RULER medidos no PC-alvo, não copiados de README.

## 6. O que roda em cada faixa de máquina
- **(A) 8 GB de RAM sem placa:** só o corpo quantizado em 4 bits (~22 GB) **não cabe** — roda o modelo menor de decisão/rascunho (Qwen3-1.7B ou similar) e o motor em modo CPU com offload parcial; o Qwen4 completo fica no SSD, carregado sob demanda, sem Engram.
- **(B) 16 GB sem placa ou placa pequena:** Qwen4 em 4 bits com experts na RAM, Engram no SSD, sampler na CPU; sem MTP na placa. Velocidade de leitura 31–46 tok/s é o ponto de partida.
- **(C) 24 GB + placa de 6 GB (o PC do usuário):** corpo em RAM, experts quentes na placa via planejador 81.4 (folga 512 MB), Engram no SSD com cache de linhas quentes, MTP como rascunho, um processo por vez na placa (trava). É a faixa de referência de todas as medições.
- **(D) 32–64 GB, placa de 12–24 GB:** tudo na placa ou RAM+placa, Engram em RAM, MTP + SoloSpec com adaptadores LoRA por passada, busca 81.6 completa.

## Como cada modelo da GhostCLI entra

- **Opus 5.6:** professor principal — gera traços de raciocínio e código (SFT, loss só nos tokens do assistente), julga pares de preferência para DPO, revisa a constituição de princípios.
- **Fable 5.2:** professor de código e debugging — gera traços de codificação/depuração (como o banyohavlusu23), em português, com mais tensores treinados.
- **Sonnet 5.5:** professor de escrita e registro — gera dados de estilo, julga "delivery" (quão completamente um pedido é respondido) e faz revisão de consistência entre versões.
- **GPT-6 Astra:** juiz independente — avalia português e estilo sem ver os outros professores, para o DPO não aprender só o estilo de um.

**Prova de estado da arte:** KLD ≤ 0,0375, top-1 ≥ 95,0%, PPL ≤ 2,27, BFCL v3 0,863–0,870, RULER 1,000, DeepSWE 61,8 / Terminal-Bench 4.1 21,2 / GPQA 86,9 (benchmarks oficiais do Qwen), mais os portões 81.1–81.8 medidos no PC-alvo. Nenhum número de README é fato até ser medido no PC-alvo.

— claude-sonnet-5-5 via GhostCLI · entrada 12428 / saída 2548 tokens
