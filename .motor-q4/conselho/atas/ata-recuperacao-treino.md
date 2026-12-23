# ATA — Recuperação-treino do nosso Qwen4-35B-A3B

**Presidente:** Claude Fable 5.2 (Anthropic). **Conselheiros:** 6 de 12 responderam; 4 não existem mais no catálogo. **Propostas com revisão independente:** 3, todas com veredito **ERRO_GRAVE** (Nemotron, Qwen4-35B-A3B e Laguna-XS). Nenhum fato ou número refutado por essasrevisões foi usado como base abaixo — só como opinião do conselheiro.## 1. DECISÃO e motivo
**Decisão:** não treinar do zero. Transformar o nosso Qwen4-35B-A3B em 4 bits em quatro etapas, nesta ordem, com portão de medição entre cada uma: **A** — comprimir com QUASAR estendido ao MoE (destilação contra o original em 16 bits); **B** — SDS (auto-professor on-policy); **C** — AES (raciocínio curto); **D** — SelfForge (laço noturno com portões). Antes de tudo, a fase **F81** ("Motor que se confere sozinho", 8 itens) garante que o motor calcula certo.

**Motivo:** nenhum método publicado foi testado num MoE de 35B com esta arquitetura, exceto o Swift (sem receita completa) e o SelfForge (sem custo). O ganho real em 4 bits não vem do método de corte — em Qwen3-4B, QUASAR deu 41,0 contra 41,1 de método comum — e sim da **alocação por parte**: roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits. Por isso o 81.6 (busca automática de bits) vem **antes** da nuvem, não depois — divergência do Qwen4-35B-A3B, aceita.## 2. De quem copiamos e licença

- **QUASAR-QAT** (arXiv:2608.13966, Apache-2.0) — compressão por grupo de 128 pesos. Cobre só atenção e MLP densos; especialistas e roteador são extensão nossa.
- **SDS** (arXiv:2608.07935) e **AES** (arXiv:2611.11901) — etapas B e C.
- **SelfForge** — laço com portões (60 tarefas + 240 de regressão). Licença não confirmada no material.
- **LiteRT do Google** (Apache 2.0, commit bb5f52c3) — só referência de código para o F81; **não** entra no zylos (é C++; a casca Rust não usa a placa NVIDIA no Windows).
- **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via `--ple`; KV q8_0; **sem benchmarks no cartão**) — ponto de partida, não teto.
- **LoRA** (arXiv:2106.09685), **DPO** (arXiv:2305.18223, beta 0,1), **IA constitucional** (arXiv:2212.08073).

## 3. Número-alvo e contra qual variante
**Contra o banyohavlusu23** (top-5 da bancada, sem benchmarks): nosso alvo é **KLD ≤ 0,0375 e top-1 ≥ 95,0% vs BF16** (UD-Q4_K_XL) e **PPL ≤ 2,27** (BF16: 2,25; Tiiny QAT: 2,2702), com arquivo no máximo 10% maior que o 4 bits por igual, mas com KLD menor medido pelo 81.2. Fazemos melhor que ele com: nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados e avaliação publicada. **Contra o Tiiny QAT** (42,33 GB, único com PPL/KL/benchmarks completos vs BF16): igualar esse padrão de evidência no Qwen4. **Contra o Q4_K_M publicado (22,0 GB):** KLD menor em tamanho igual ou menor. Nenhum número de README é fato até ser medido no PC-alvo.

## 4. DIVERGÊNCIAS

- **Qwen4-35B-A3B** discordou da ordem: 81.6 antes da nuvem (aceita, ver §1). Também discordou de Sonnet ser "professora de velocidade": AES só é justo com régua mecânica (compila, teste passa, mais curta entre as corretas); modelo de estilo julgando correção premia resposta fluida errada. **Muda:** Sonnet fica em estilo/"delivery", não em AES.
- **Nemotron** discordou do "35B prevalece sobre 56,8 B": usaria 56,8 B para calcular GB. **Não muda:** a revisão refutou o 56,8 B como fato (só aparece no pedido do usuário); prevalece a config oficial: 35 B totais, ~3 B ativos, 40 camadas, tabela Engram ~20 B só na camada 2. Confirmar o total antes de calcular GB.
- **Laguna-XS** discordou do dossiê sobre "35B vs 56,8 B" e subestimou o risco da RTX 3050. **Não muda:** a placa já causou tela azul; só por trava, um processo por vez.
- **Opus 5.5** (proposta r-recuperacao-treino-0) e **Opus 5.6** (r-recuperacao-treino-1) concordaram na receita A–D e na ordem; Opus 5.6 marcou quase tudo como [ALEGADO] por falta de número medido no alvo — **muda a postura:** toda meta é hipótese até a bancada confirmar.

## 5. O que fica para TESTE na bancada antes de decidir de vez
Critérios que falhariam se o trabalho estivesse errado:- **81.1:** erro posto de propósito é apontado na camada certa (tolerância 0,001 nas contas de precisão normal; especialistas em teste separado).
- **81.2:** duas execuções da mesma versão passam sem aviso; compressão exagerada de propósito é reprovada. Reprova se a lista das 32 próximas palavras muda além do limite, o texto se separa antes da 8ª palavra, entra em repetição, a velocidade cai mais de 7% ou a memória cresce mais de 256 MB.
- **81.3:** mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta; sobra plantada reprova.
- **81.4:** nenhum plano simulado invade a folga de 512 MB; uso real da placa no máximo 10% diferente do previsto.
- **81.5:** 20 perguntas repetidas não disparam alarme; piora de 10 pontos posta de propósito dispara. Critério: queda maior que 5 pontos **ou** maior que a variação normal, o que for maior.
- **81.6:** receita mista muda menos as respostas que o 4 bits por igual (pelo 81.2), arquivo ≤ 10% maior.
- **81.7:** leitura de 8 mil palavras ≥ 15% mais rápida que a base (31–46 tok/s na CPU; 4,9 min hoje) — se não der, o item cai.- **81.8:** interromper a gravação em vários pontos, inclusive na troca, sempre deixa um arquivo inteiro.- **Qualidade:** KLD ≤ 0,0375, top-1 ≥ 95,0%, PPL ≤ 2,27, BFCL v3 0,863–0,870, RULER 32/64/128K 1,000 — medidos no PC-alvo. **Canary:** um LoRA sabidamente pior em português deve ser reprovado pela bancada; se passar, a bancada não vale.

## 6. O que roda em cada faixa de máquina

- **(A) 8 GB sem placa:** o Qwen4 completo não roda. Roda o modelo de decisão pequeno e o rascunho rápido; o Qwen4 fica no SSD com cache de linhas quentes da Engram, leitura lenta.
- **(B) 16 GB sem placa ou placa pequena:** Qwen4 em 4 bits com experts na RAM, Engram no SSD, sampler na CPU; sem MTP na placa. Velocidade de leitura 31–46 tok/s é o ponto de partida.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** corpo em 4 bits na RAM (~22 GB), Engram no SSD via `--ple`, planejador 81.4 com folga de 512 MB, um processo por vez na placa (trava), KV q8_0, MTP como primeiro rascunhador (83% de aceitação, 3,46 tokens/passo — medido no QUASAR, a confirmar a 4 bits), SoloSpec (adaptadores LoRA ligados/desligados por passada). Treino na nuvem; inferência local.
- **(D) 32–64 GB, placa de 12–24 GB:** tudo na placa ou RAM+placa, Engram em RAM, busca 81.6 completa, laço noturno SelfForge com portões.

## 7. Riscos no PC do usuário

- **Tela azul da RTX 3050:** placa só por trava, um processo por vez; amostragem na CPU (lenta, segura).
- **Latência da Engram:** ~20 B de parâmetros só na camada 2, lidos do SSD sob demanda; se dominar o tempo, o ganho de nota fica invisível. Cache de linhas quentes obrigatório.
- **Nenhum método publicado para este MoE:** QUASAR só cobre atenção e MLP densos; especialistas e roteador são extensão nossa, sem garantia.- **Português:** destilação só em inglês piora o idioma; corpus dourado em português (68.1) entra como portão.
- **MTP após quantização:** 83% de aceitação e 3,46 tokens/passo são do QUASAR; a 4 bits pode cair — quem decide ligar/desligar é o 81.5, pela velocidade.
- **Custo de nuvem é estimativa:** 8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400. Fazer rodada pequena primeiro.

## Professores da GhostCLI — como cada um entra

- **Opus 5.6:** professor principal — gera traços de raciocínio e código (SFT, loss só nos tokens do assistente), julga pares de preferência para DPO, revisa a constituição de princípios.
- **Fable 5.2:** professor de código e debugging — gera traços de codificação/depuração (como o candidato prioritário), em português, com mais tensores treinados.
- **Sonnet 5.5:** professor de escrita e registro — gera dados de estilo, julga "delivery" (quão completamente um pedido é respondido) e faz revisão de consistência entre versões.
- **GPT-6 Astra:** juiz independente — avalia português e estilo sem ver os outros professores, para o DPO não aprender só um estilo.

**Prova de estado da arte:** KLD + top-1 vs BF16; PPL em WikiText-2 e FineWeb-Edu; GSM8K/MMLU-Pro com seeds fixas; BFCL v3; RULER 32/64/128K; DeepSWE 61,8 / Terminal-Bench 4.1 21,2 / GPQA 86,9 (benchmarks oficiais do Qwen, não reproduzidos independentemente); e velocidade no PC-alvo (tokens/s, pico de RAM, faltas de página no NVMe). Ganho de velocidade só conta se a medição no PC confirmar.

— claude-fable-5.2 via GhostCLI · entrada 27226 / saída 2700 tokens
