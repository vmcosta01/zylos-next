# ATA — Avaliação do nosso Qwen4-35B-A3B em 4 bits

## 1. DECISÃO e motivo

**Decisão:** o alvo é o **nosso próprio Qwen4-35B-A3B em 4 bits**, com motor próprio em Rust, e não "o que cabe no PC do usuário". O PC (i5-13420H, 23,7 GB de RAM, RTX 3050 6 GB) é a **bancada de prova**, não o destino único. A ordem é: primeiroo gabarito (81.1), depois os alarmes (81.2, 81.3), depois o motor com planejador (81.4) e arquivo que não se estraga (81.8), e só então a compressão e a destilação (QUASAR → SDS → AES → SelfForge), cada etapa com portão medido.

**Motivo:** nenhum número publicado foi medido no PC do usuário. Os números de 3090/4090/5090 (380,6 / 446,8 / 495,7 tok/s) são de desktop, não de laptop. E a aritmética já mostra que 56,8 B × ~4 bits ≈ 28 GB **não cabe** em 23,7 GB de RAM — o streaming do NVMe é obrigatório. Sem gabarito, todo KLD depois é opinião.## 2. De quem copiamos e licença
- **QUASAR-QAT** (arXiv 2608.13966, Apache-2.0): destilação de quantização, escolha de corte por grupo de 128 pesos. Falta lá especialista e roteador do MoE — é o que estendemos.
- **LiteRT do Google** (Apache 2.0, commit bb5f52c3): **não** entra dentro do zylos (é C++; a casca Rust não usa a RTX pelo caminho NVIDIA no Windows). Serve só como referência de código de conferência: `*_reference.h` e `ple_tail.h` viram o gabarito 81.1; `benchmark/guard` vira o alarme 81.2; `compiler/moe_placement.h` vira o planejador 81.4; `auto_quant` vira a busca de bits 81.6; `persistent_weight_cache.cc` vira o arquivo atômico 81.8.
- **SDS** (arXiv 2608.07935): destilação on-policy com freio — mantém 93% da nota em matemática difícil (treino comum: 53%).
- **AES** (arXiv 2611.11901): metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto).
- **SelfForge**: laço com portões (60 tarefas + 240 de regressão; Gen-3.2: 189/240 contra 174/240 do original, zero regressões).
- **DFlash** (arXiv 2602.06036): rascunho em bloco (block=16, 1116,3 tok/s no MATH500, 3,61× sobre 309,3, em 1× B200).
- **Candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; dados CC-BY-4.0): LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, KV q8_0, GGUF sem a tabela Engram (via `--ple`). Entra no top-5 da bancada como **referência de destilação, não de compressão** — e **sem nenhum benchmark no cartão**.
- **llama.cpp** (MIT) e **lm-evaluation-harness** (MIT): harness de KLD/PPL e benchmarks downstream.

## 3. Número-alvo e contra qual variante
**Alvo principal (fidelidade):** KLD ≤ 0,04 e top-1 ≥ 94,8% contra o BF16, no protocolo de 64 janelas × 512 tokens, logits fp32 — batendo o **QUASAR-QAT Q4_K_M** (KLD 0,0554 Wiki-512 / 0,0367 Wiki-2048 / 0,0345 Chat, top-1 94,76%) e o **Swift Q4_K_M** (0,0530 / 0,0354 / 0,0312, top-1 94,99%).

**Teto de qualidade:** **Yanyun233 Q4-Mixed (PLE-Q8)** — KLD 0,00746–0,01177 por domínio, top-1 até 98,61%, BFCL 92,00%, HumanEval+ 89,02%. É o que a busca 81.6 deve tentar igualar sem pagar 8 bits em tudo.

**Contra o candidato Fable-5:** ele não tem números. Nosso alvo é publicar KLD, PPL e benchmarks (GSM8K, MMLU, HumanEval, GPQA, BFCL) do nosso, com IC 95% e McNemar pareado, e mostrar ganho em português e em mais tensores treinados que os três dele.

**Regra de ouro:** o piso de ruído (BF16 contra si mesmo: KLD 0,0149, top-1 95,20%) é a régua. Diferença abaixo disso é ruído, não vitória. Por isso a meta é **relativa ao piso do nosso próprio harness**, não um número absoluto inventado.

## 4. DIVERGÊNCIAS

**Quem discordou e por quê:**- **claude-fable-5.2 (r-avaliacao-0)** e **claude-opus-5-5 (r-avaliacao-1)**: concordam que "melhor que todas as variantes" é promessa, não medição. **Muda algo?** Sim — o alvo vira bater Yanyun233 e QUASAR, não "todas".

- **qwen/qwen4-35b-a3b (c-avaliacao-n1)**: discordou das metas KLD ≤ 0,01 e < 0,01 de r-avaliacao-0 e r-avaliacao-1, porque o piso de ruído é 0,0149 — meta abaixo do ruído é impossível de provar. **Muda algo?** Sim — a meta vira relativa ao piso medido pelo nosso harness, com McNemar pareado.

- **qwen/qwen4-35b-a3b (c-avaliacao-n1)** e **claude-opus-5-5 (c-avaliacao-0)**: discordaram de misturar BigBang-v1, DaisyRose-27B, d3 e DFlash como "estado da arte". São outros modelos, outra arquitetura, outra placa. **Muda algo?** Sim — esses números viram referência de método, não de ranking. Nosso Qwen4 não "vence" o DaisyRose; só vale comparação na mesma base.

- **claude-opus-5-5 (c-avaliacao-0)** e **gpt-6-astra (c-avaliacao-1)**: discordaram da velocidade do MTP: 83% (QUASAR) vs 0,42–0,50 (hoodllm). Ambos certos: o primeiro é aceitação de token, o segundo é fração de passos. **Muda algo?** Sim — na CPU, com 86% de aceitação, o rascunho ainda deixou o modelo mais lento. Por isso a regra 81.5 decide ligar ou não, não a aceitação.

- **claude-opus-5-5 (c-avaliacao-0)** e **claude-sonnet-5-5 (c-avaliacao-2)**: discordaram do PPL do modelo base: 4,11 vs 7,5049 vs 7,245450. São corpora diferentes (WikiText-2 vs outro). **Muda algo?** Sim — sempre reportar o corpus junto do número.

- **claude-sonnet-5-5 (c-avaliacao-2)**: discordou de "TurboQuant 3,5 bits sem perda" — alegado, sem KLD/PPL. **Muda algo?** Sim — hipótese até validar no nosso harness.

- **claude-opus-5-5 (c-avaliacao-0)** e **claude-sonnet-5-5 (c-avaliacao-2)**: discordaram de "downloads = qualidade": mradermacher tem 117.407 downloads e nenhum número. **Muda algo?** Sim — popularidade não é medição.

- **nvidia/nemotron-3.5-super-120b-a12b (c-avaliacao-n0)** e **poolside/laguna-xs-2.1 (c-avaliacao-n2)**: propostas com **ERRO_GRAVE** na revisão independente. Nenhum fato ou número refutado pela revisão foi usado como base nesta ata. As metas e opiniões deles valem como opinião, não como fato.

**Total de propostas com ERRO_GRAVE: 2 de 6** (nemotron-3.5-super-120b-a12b e poolside/laguna-xs-2.1). As outras 4 (claude-fable-5.2, claude-opus-5-5, qwen/qwen4-35b-a3b, claude-opus-5-5, gpt-6-astra, claude-sonnet-5-5) vieram com veredito OK.

## 5. O que fica para TESTE na bancada antes de decidir de vez**Critérios que falham se o trabalho estiver errado:**

1. **81.1 — gabarito:** erro posto de propósito na camada N é apontado na camada N, com tolerância 1e-3 declarada antes de programar. Se apontar outra, o gabarito está errado.
2. **81.2 — alarme:** compressão exagerada de propósito é reprovada; duas execuções da mesma versão passam sem aviso. Limites: lista das 32 próximas palavras, separação antes da 8ª palavra, repetição, velocidade −7%, memória +256 MB.
3. **81.3 — conversa limpa:** a mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta. Se a segunda sair diferente, sobrou estado da primeira.
4. **81.5 — rascunho:** 20 perguntas repetidas na mesma versão não disparam alarme; piora de 10 pontos de propósito dispara. Só ligar se a queda passar de 5 pontos ou da variação normal, o que for maior.
5. **81.8 — arquivo:** interromper a gravação em vários pontos, inclusive na hora da troca atômica, sempre deixa um arquivo inteiro e utilizável. Conferência rápida nos primeiros e últimos 4 KB; SHA-256 completo antes do primeiro uso de cada especialista.
6. **81.4 — planejador:** nenhum plano simulado invade a folga de 512 MB; no PC, o uso real da placa fica no máximo 10% diferente do previsto.
7. **81.7 — leitura longa:** leitura de 8 mil palavras pelo menos 15% mais rápida no PC real, com as mesmas respostas. Se não ganhar, o item é descartado.
8. **Falsificador principal:** mesmo lote de 512 prompts, BF16 vs nosso 4-bit, McNemar pareado. Se vencermos em KLD e perdermos no corpus PT selado ou em código, **não é estado da arte — é só compressão melhor**. Publicamos isso mesmo se der ruim.

## 6. O que roda em cada faixa de máquina

- **(A) 8 GB de RAM, sem placa:** o Qwen4 completo não cabe. Roda o harness (81.1 em miniatura com pesos sorteados, 81.2, 81.3, 81.8) e um denso ≤4B em 4 bits para o modelo de decisão e o rascunho. Só CPU, sem rascunho.
- **(B) 16 GB, sem placa ou placa pequena:** denso 7–9B em 4 bits; Engram fora. Harness, ferramenta de arquivo e LoRA. Uso interativo limitado.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** o alvo. ~28 GB de pesos em 4 bits ⇒ streaming do NVMe obrigatório; Engram no SSD com cache de linhas mais usadas; especialistas em 4 bits, roteador/atenção/compartilhado/embeddings em 8 bits, KV q8_0; planejador 81.4 decide o que vai para a placa com folga de 512 MB; **um processo por vez** (trava, por causa da tela azul); MTP como primeiro rascunhador, sujeito ao 81.5.
- **(D) 32–64 GB, placa de 12–24 GB:** tudo em RAM/VRAM, sem streaming; Engram em parte na placa; rascunho em bloco (DFlash/MTP) e busca de bits 81.6 com mais liberdade; BF16 de referência local.

## 7. Riscos no PC do usuário
1. **Tabela Engram (~20,5 B, ~10 GB a 4 bits, só na camada 2)** lida do SSD sob demanda. Se o cache de linhas mais usadas crescer sem teto, o sistema pagina e trava por thrashing. Defesa: 81.4 com folga de 512 MB e cache com teto fixo.
2. **RTX 3050 já deu tela azul.** Só pode ser usada por uma trava, um processo por vez. Se o planejador errar, a placa estoura.
3. **Nenhum método foi publicado num MoE de 35 B com 256 especialistas.** QUASAR, SDS e AES vêm de modelos menores ou densos. O custo de treino (8 GPUs H100, 12–36 h, US$ 150–400) é palpite, não medição.
4. **Destilação pode piorar o português** se os dados forem só em inglês. O corpus dourado em português (68.1) entra como portão.
5. **Ganho de velocidade só conta se a medição no PC confirmar.** Números do Google são ponto de partida, não promessa.
## Professores GhostCLI — como cada um entra
| Professor | Papel | Métrica de prova ||---|---|---|
| **Opus 5.5** | Gerar dados de decisão/roteamento, revisar traces | AUROC/recall no corte (CLINC150+OOS, JBB) |
| **Fable 5.2** | Gerar traces de código, julgar qualidade | HumanEval+, BFCL, KLD vs BF16 |
| **Sonnet 5.5** | Gerar dados de português, julgar fluência | PPL em PT, taxa de vazamento de idioma |
| **GPT-6 Astra** | Gerar dados de raciocínio longo, julgar profundidade | AIME/GPQA, comprimento de raciocínio |

**Juiz sempre diferente do gerador.** Cada um entra numa etapa: QUASAR comprime, SDS ensina (Opus/Sonnet), AES encurta (Astra), SelfForge promove só com portão.

**Como fazemos MELHOR que o candidato Fable-5:** (1) nossos próprios traces via GhostCLI, vários professores (não só Fable 5); (2) português como eixo de dados; (3) mais tensores treinados (não só atenção + GatedDeltaNet + especialista compartilhado); (4) avaliação publicada (KLD/PPL/benchmarks) — ele não tem nenhum; (5) tabela Engram integrada via `--ple` com medição de custo.

**O que medimos para provar estado da arte:** KLD vs BF16 (≤ 0,04 e ≤ 0,01 no modo misto), PPL ≤ 1,01× do BF16 no mesmo corpus, benchmarks downstream com IC 95% e McNemar pareado, velocidade no PC real (prefill/decode, TTFT, pico de RAM/VRAM), qualidade de geração (loops de repetição, vazamento de idioma, % parseável), retenção SDS (≥ 93% da nota em matemática difícil), compressão AES (−47% de tokens sem queda de nota), e os alarmes 81.1–81.8.

— claude-fable-5.2 via GhostCLI · entrada 30930 / saída 3631 tokens
