<!-- modelo: gpt-6-astra -->
# Recuperação-treino do nosso Qwen4-35B-A3B

## 1. O que fazer

Não treinar do zero. Fazer **quatro etapas em ordem**, todas com o modelo original em 16 bits como professor:

**A — Comprimir sem perder qualidade (QUASAR estendido ao MoE).** O modelo em 16 bits é o professor; a cópia comprimida imita as respostas dele (destilação), e o compressor escolhe, por grupo de 128 pesos, o melhor "corte" entre 15 opções, dando mais peso aos números mais sensíveis. Roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits (ou menos). Opcional: rotação Hadamard antes de comprimir, para tirar valores extremos.

**B — Ensinar o que queremos sem esquecer o resto (SDS).** O professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo gerando sozinho, com um "freio" puxando de volta ao caminho certo. Mantém 93% da nota em matemática difícil após treinar outra tarefa (treino comum: 53%). Para nós: português, ferramentas e estilo do zylos, sem quebrar o resto.**C — Pensar menos sem errar mais (AES).** Entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua são desestimuladas. Metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). Numa CPU, metade dos tokens é quase o dobro de velocidade.
**D — Melhorar sozinho, com portões (SelfForge).** O modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Gen-3.2: 189/240 contra 174/240 do original, zero regressões.
**Motor primeiro (F81):** 81.1 gabarito em Rust (segunda referência ao lado do loopy), 81.2 alarme palavra por palavra, 81.3 conversa limpa, 81.4 planejador do que vai para a placa, 81.5 regra justa do rascunho, 81.6 busca automática de bits por parte, 81.7 agrupar por especialista, 81.8 arquivo que não se estraga. Ganho de velocidade só conta se a medição no PC confirmar.
## 2. De quem copiar
- **QUASAR-QAT** (Apache-2.0) — destilação + escolha de corte por grupo de 128. Cobre só atenção e MLP densos; especialistas e roteador do MoE são extensão nossa.
- **SDS** (arXiv:2608.07935) — freio on-policy, LoRA.
- **AES** (arXiv:2611.11901) — régua de comprimento, desestimular hesitação.
- **SelfForge** — laço com portões (60 + 240).
- **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; KV q8_0; sem benchmarks no cartão) — ponto de partida, não teto.
- **LiteRT do Google** (Apache 2.0, commit bb5f52c3) — gabarito de referência, planejador de especialistas, regra do rascunho, busca de bits, arquivo atômico.
- **DPO** (arXiv:2305.18223, beta 0,1), **LoRA** (arXiv:2106.09685), **IA constitucional** (arXiv:2212.08073).

## 3. Número esperado e contra qual variante

Contra o **banyohavlusu23** (sem benchmarks no cartão): nosso alvo é **KLD ≤ 0,0375 e top-1 ≥ 95,0%** vs BF16 (UD-Q4_K_XL), **PPL ≤ 2,27** vs BF16 2,25 (Tiiny QAT), **BFCL v3 0,863–0,870** em 4 bits, **RULER 32/64/128K 1,000**, e **Terminal-Bench 70,1% → ~77,1% com 48% menos tokens** (Swift-Qwen4). Em 4 bits, a vantagem do QUASAR sobre métodos comuns é pequena (Qwen3-4B: 41,0 vs 41,1); o ganho real está nos bits baixos. **Nenhum número é promessa até ser medido no PC-alvo.**

## 4. Principal risco

**Nenhum método foi publicado num MoE de 35B** exceto o Swift (sem receita completa) e o SelfForge (sem custo). O custo de nuvem é estimativa (8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400). E a destilação pode piorar o português se os dados forem só em inglês — o corpus dourado em português (68.1) entra como portão.

## 5. Como provar na bancada

Critério que falharia se o trabalho estivesse errado: **81.2 reprova** quando a lista das 32 próximas palavras muda além do limite, o texto se separa antes da oitava palavra, entra em repetição, a velocidade cai mais de 7% ou a memória cresce mais de 256 MB. **81.3** exige a mesma resposta em duas conversas seguidas sem fechar o programa. **81.4** exige uso real da placa no máximo 10% diferente do previsto. **81.6** exige receita que mude menos as respostas que o 4 bits por igual, com arquivo no máximo 10% maior. **81.8** exige arquivo inteiro após interrupção em vários pontos. **81.1** exige erro posto de propósito apontado na camada certa. Se qualquer um falhar, a etapa não avança.

## 6. O que roda em cada faixa

- **(A) 8 GB de RAM sem placa:** só o corpo em 4 bits com offload de experts para SSD; Engram no SSD; sem rascunho MTP. Velocidade de CPU (31–46 tok/s de leitura).
- **(B) 16 GB sem placa ou placa pequena:** corpo em 4 bits + Engram em cache de linhas quentes no SSD; especialistas quentes na RAM; rascunho MTP só se 81.5 aprovar.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** 81.4 decide quais especialistas vão para a placa (trava: um processo por vez, folga de 512 MB); Engram no SSD; KV q8_0; LoRA por passada (SoloSpec).
- **(D) 32–64 GB, placa de 12–24 GB:** especialistas quentes na placa, Engram em cache maior, busca 81.6 completa, laço noturno SelfForge com portões.

## Discordâncias com o dossie
1. **"35B" vs 56,8 B:** a config oficial (35 B, 3 B ativos, 40 camadas) prevalece; os 56,8 B provavelmente incluem a tabela Engram de ~20 B + MTP de ~2 B. Confirmar antes de calcular GB.
2. **"Q4 = 93,2" e "Flash-Next 90":** o próprio README admite que são estimativas direcionais, não medidas. Não usar como alvo.
3. **"Treino curto de recuperação" existe?** O README promete, mas nenhum pacote tem código de treino — só `lora.cpp` para inferência. O zylos implementa do zero.
4. **DPO/GRPO no grad:** o README diz "coming soon", mas `distill.rs` já tem on/off-policy. O código vence o README.
5. **"Nenhum material contém QAT, DPO, destilação ou IA constitucional":** verdadeiro só para os pacotes g000–g004; falso para o conjunto total (Tiiny, banyohavlusu23, ukisai, jamesarslan).

## Como cada professor entra (GhostCLI)

- **Opus 5.6:** professor principal — gera dados de destilação, julga pares de preferência para DPO, revisa a constituição de princípios.
- **Fable 5.2:** professor de código — gera traços de codificação e depuração (como o candidato prioritário).
- **Sonnet 5.5:** professor de velocidade — gera dados de raciocínio curto (AES), revisa a tabela de n-gramas.
- **GPT-6 Astra:** juiz independente — avalia português e estilo, sem ver os outros professores.

**O que medimos para provar que chegamos ao estado da arte:** KLD + top-1 agreement vs BF16; PPL em WikiText-2 e FineWeb-Edu; GSM8K/MMLU-Pro com seeds fixas; BFCL v3; RULER 32/64/128K; DeepSWE 61,8 / Terminal-Bench 4.1 21,2 / GPQA 86,9 (benchmarks oficiais do Qwen, não reproduzidos independentemente); e velocidade no PC-alvo (tokens/s, pico de RAM, faltas de página no NVMe).

— gpt-6.3-astra via GhostCLI · entrada 12396 / saída 2163 tokens
