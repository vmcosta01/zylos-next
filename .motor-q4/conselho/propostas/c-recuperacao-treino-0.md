<!-- modelo: claude-opus-5-5 -->
# Recuperação de treino — proposta para o nosso Qwen4-35B-A3B

## 1. O que fazer

**Não treinar do zero. Recuperar em camadas, com portão de medição entre cada uma.** O alvo é o nosso Qwen4-35B-A3B em 4 bits, motor e modelo. A ordem é: primeiro provar que o motor calcula certo (81.1), depois comprimir com busca por parte(81.6), depois destilar com vários professores, depois alinhar com DPO, depois enxugar o raciocínio (AES), e só no fim o laço de auto-melhoria (SelfForge). Cada etapa só avança se o alarme 81.2 não reprovar.

**Etapa A — Comprimir (QUASAR estendido ao MoE).** O original em 16 bits é o professor; a cópia comprimida imita as respostas dele (destilação), escolhendo por grupo de 128 pesos o melhor "corte" entre 15 opções, com peso maior nos números mais sensíveis. Roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits (ou menos). Opcional: rotação Hadamard antes de comprimir. O código do QUASAR só cobre atenção e MLP densos — especialistas e roteador do MoE precisam ser estendidos por nós.
**Etapa B — Ensinar sem esquecer (SDS).** O professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo gerando sozinho, com um "freio" puxando de volta ao caminho certo. Mantém 93% da nota em matemática difícil após treinar outra tarefa (treino comum: 53%). Para nós: português, ferramentas e estilo do zylos, sem quebrar o resto.
**Etapa C — Pensar menos sem errar mais (AES).** Entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua são desestimuladas. Metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). Numa CPU, metade dos tokens é quase o dobro de velocidade.

**Etapa D — Melhorar sozinho, com portões (SelfForge).** O modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Gen-3.2: 189/240 contra 174/240 do original, zero regressões.
**Fase 81 (motor que se confere sozinho).** 81.1 gabarito do Qwen4 em Rust, segunda referência de paridade ao lado do loopy; 81.2 alarme palavra por palavra; 81.3 teste da conversa limpa; 81.4 planejador do que vai para a placa (reforça 68.5 e 68.10); 81.5 regra justa para o rascunho (reforça 68.8); 81.6 busca automática de bits por parte (reforça 68.3); 81.7 ler textos longos mais rápido; 81.8 arquivo do modelo que não se estraga (reforça 68.4). Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.
## 2. De quem copiar

- **QUASAR-QAT** — arXiv:2608.13966, Apache-2.0. Destilação + escolha de corte por grupo de 128 pesos.
- **SDS** — arXiv:2608.07935. On-policy com freio ao caminho certo.
- **AES** — arXiv:2611.11901. Régua da resposta mais curta.
- **LiteRT do Google** — repositório `google-ai-edge/litert`, Apache 2.0. Origem do gabarito 81.1, do alarme 81.2, do planejador 81.4, da regra do rascunho 81.5, da busca de bits 81.6, do agrupamento por especialista 81.7 e do arquivo atômico 81.8.
- **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** — Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces`, CC-BY-4.0; GGUF sem a tabela Engram (vai a parte via `--ple`); KV q8_0. **Sem benchmarks no cartão.**- **LoRA** — arXiv:2106.09685. **DPO** — arXiv:2305.18223. **IA constitucional** — arXiv:2212.08073, Anthropic.

## 3. Número esperado e contra qual variante publicada
**Contra o banyohavlusu23 (candidato prioritário):** ele é o ponto de partida, não o teto. Nosso alvo: **KLD ≤ 0,0375 e top-1 agreement ≥ 95,0% vs BF16** (UD-Q4_K_XL, w002), **PPL ≤ 2,27 vs BF16 2,25** (Tiiny QAT), **BFCL v3 0,863–0,870 em 4-bit** (w010), **RULER 32/64/128K 1,000** (w002), **DeepSWE 61,8 / Terminal-Bench 4.1 21,2 / GPQA 86,9** (benchmarks oficiais do Qwen, não reproduzidos independentemente). E, no que ele não tem: **benchmarks publicados** — o nosso sai com números medidos no PC-alvo.**Contra o Q4_K_M do banyohavlusu23 (22,0 GB):** nosso arquivo no máximo 10% maior que o 4 bits por igual, com KLD menor medido pelo 81.2 (81.6). **Contra o Tiiny QAT (42,33 GB):** metade do erro de quantização em 4 bits no Gemma-4 pequeno (QUASAR) — mas o Tiiny é o único com PPL/KL/benchmarks completos contra BF16; nosso alvo é igualar esse padrão de evidência no Qwen4.

**Como fazemos melhor que o banyohavlusu23:** (a) nossos próprios traços via GhostCLI, (b) vários professores, não um só, (c) português, (d) mais tensores treinados, (e) avaliação publicada.

## 4. Principal risco

**Nenhum método foi publicado num MoE de 35B com a arquitetura do Qwen4** — exceto o Swift (sem receita completa) e o SelfForge (sem números de custo). O QUASAR só cobre atenção e MLP densos; especialistas e roteador do MoE são extensão nossa, sem garantia. Se a destilação for só em inglês, o português piora sem corpus dourado em português (68.1) como portão. E a cabeça MTP de 1 camada (83% de aceitação, 3,46 tokens/passo) pode não se manter após a quantização.

## 5. Como provar na bancada
**Critério que falharia se o trabalho estivesse errado:** o 81.2 reprova quando a lista das 32 próximas palavras muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando a memória cresce mais de 256 MB. **Duas execuções da mesma versão passam sem aviso e uma compressão exagerada de propósito é reprovada** — se a segunda condição falhar, o alarme não serve. O 81.1 aponta a primeira camada que diverge do gabarito (tolerância 0,001 nas contas de precisão normal); um erro posto de propósito deve ser apontado na camada certa. O 81.3 exige a mesma resposta em duas conversas seguidas sem fechar o programa. O 81.4 exige uso real da placa no máximo 10% diferente do previsto. O 81.5 exige 20 perguntas repetidas sem alarme e uma piora de 10 pontos posta de propósito disparando. O 81.8 exige que interromper a gravação em vários pontos sempre deixe um arquivo inteiro e utilizável.

## 6. O que roda em cada faixa de máquina

**(A) 8 GB de RAM sem placa:** só o corpo em IQ2_XXS (13,7 GB) não cabe — então roda o modelo de decisão pequeno (GhostCLI/SoloSpec) e o rascunho rápido; o Qwen4 fica no SSD com cache de linhas quentes da Engram, leitura lenta mas funcional. **(B) 16 GB sem placa ou placa pequena:** IQ4_XS (19,66 GB) com offload de experts para a RAM; motor CPU AVX2, 31–46 tok/s de leitura. **(C) 24 GB + placa de 6 GB (PC do usuário):** Q4_K_M (22,0 GB) + Engram no SSD via `--ple`, planejador 81.4 com folga de 512 MB, um processo por vez (trava), KV q8_0, MTP como primeiro rascunhador. **(D) 32–64 GB, placa de 12–24 GB:** Q4_K_M completo + Engram em RAM, LoRA fundido, destilação on-policy com top_k=20, e o laço SelfForge noturno.

---## Como cada professor da GhostCLI entra

- **Opus 5.6:** professor principal — gera dados de destilação, julga pares de respostas (DPO), revisa a constituição de princípios.
- **Fable 5.2:** professor de código — gera traços de codificação e depuração (como o candidato prioritário).
- **Sonnet 5.5:** professor de velocidade — gera dados de raciocínio curto (AES), revisa a tabela de n-gramas.
- **GPT-6 Astra:** juiz independente — avalia português e estilo, sem ver os outros professores.

**O que medimos para provar que chegamos ao estado da arte:** perplexidade e KLD contra o original em 16 bits; MMLU, GSM8K, HumanEval; Terminal-Bench; e a bancada do usuário (68.1): 81.2 (alarme palavra por palavra), 81.3 (conversa limpa), 81.4 (planejador de especialistas), 81.5 (regra justa do rascunho), 81.6 (busca automática de bits), 81.8 (arquivo que não se estraga). Ganho de velocidade só conta se a medição no PC confirmar.

**Regra de ouro:** nenhum número de README é fato até ser medido no PC-alvo. O zylos é um sistema em Rust de um usuário que não programa — o motor e o formato ficam em Rust, o treino em Python na nuvem, e a qualidade é provada por medição, não por promessa.

— claude-opus-5-6 via GhostCLI

— claude-opus-5-6 via GhostCLI · entrada 12431 / saída 2524 tokens
