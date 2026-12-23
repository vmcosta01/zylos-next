<!-- modelo: claude-sonnet-5-5 -->
# Avaliação — como medir o nosso Qwen4-35B-A3B em 4 bits

## 1. O que fazer

A avaliação não é um benchmark só. É uma **bancada com três camadas**, todas rodando no PC do usuário (i5-13420H, 23,7 GB de RAM, RTX 3050 6 GB, Windows 11), porque número de desktop não vale para ele:

1. **Camada de fidelidade (81.1 + 81.2):** gabarito lento em Rust (segunda referência ao lado do loopy) + alarme palavra por palavra. Mede KLD e top-1 agreement contra o BF16, com o piso de ruído como régua: BF16 contra si mesmo dá KLD 0,0149 e top-1 95,20% (scronkfinkle). Diferença abaixo disso é ruído, não vitória.
2. **Camada de qualidade (68.1 + 81.3):** benchmarks downstream com corpus PT-BR dourado, teste de conversa limpa (mesma pergunta, duas conversas, mesma resposta) e juiz ≠ gerador.
3. **Camada de velocidade (81.4, 81.5, 81.7):** tok/s de prefill e decode, TTFT, pico de RAM/VRAM, com processo fresco e estado térmico controlado. Ganho só conta se a medição no PC confirmar.
**O que fazer, em ordem:** primeiro o gabarito 81.1 (sem ele, nada é confiável); depois 81.2 e 81.3 (alarmes); depois 81.4 e 81.8 junto com o motor; por fim 81.7, 81.5 e 81.6, cada um só continua se a medição mostrar ganho. A quantização própria (81.6) começa de tudo em 4 bits e devolve 8 bits só às partes frágeis, medindo após cada mudança e desfazendo o que não ajuda.
## 2. De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|| **QUASAR-QAT** (arXiv 2608.13966) | Destilação de quantização: professor BF16, compressor por grupo de 128, 15 cortes | Apache-2.0 |
| **LiteRT** (google-ai-edge/litert) | Gabarito de referência, planejador de especialistas, regra de rascunho, busca de bits, arquivo atômico | Apache 2.0 |
| **SDS** (arXiv 2608.07935) | Destilação on-policy com freio | — |
| **AES** (arXiv 2611.11901) | Recompensa por brevidade, só penaliza hesitação | — |
| **SelfForge** | Laço com portões (60 tarefas + 240 de regressão) | — |
| **DFlash** (arXiv 2602.06036) | Rascunho em bloco (block=16) | — |
| **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** | Ponto de partida de destilação: LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, KV q8_0, Engram via `--ple` | Apache-2.0 (dados CC-BY-4.0) |

## 3. Número esperado e contra qual variante publicada

**Alvo principal:** KLD ≤ 0,04 e top-1 ≥ 94,8% contra o BF16, no protocolo de 64 janelas × 512 tokens, logits fp32 — batendo o **QUASAR-QAT Q4_K_M** (KLD 0,0554 Wiki-512 / 0,0367 Wiki-2048 / 0,0345 Chat, top-1 94,76%) e o **Swift Q4_K_M** (0,0530 / 0,0354 / 0,0312, top-1 94,99%). Teto de qualidade: **Yanyun233 Q4-Mixed (PLE-Q8)** — KLD 0,00746–0,01177, top-1 até 98,61%, BFCL 92,00%, HumanEval+ 89,02% — que é o que a busca 81.6 deve tentar igualar sem pagar 8 bits em tudo.

**Contra o candidato prioritário:** ele não tem nenhum benchmark no cartão. Nosso número de prova é publicar KLD, PPL e benchmarks (GSM8K, MMLU, HumanEval, GPQA, BFCL) do nosso, com IC 95% e McNemar pareado, e mostrar ganho em português (corpus dourado 68.1) e em mais tensores treinados que os três dele.

**Velocidade:** 81.7 — leitura de 8 mil tokens ≥ 15% mais rápida que o baseline no PC real, mesmas respostas. 81.5 — rascunho só liga se a queda de aceitação passar de 5 pontos ou da variação normal, o que for maior (na CPU, 86% de aceitação ainda deixou mais lento).

## 4. Principal risco
**A tabela Engram (~20,5 B de parâmetros, ~10 GB a 4 bits) só na camada 2, lida do SSD sob demanda.** A aritmética já mostra que 56,8 B × ~4 bits ≈ 28 GB não cabe em 23,7 GB de RAM. Se o cache de linhas mais usadas falhar, o PC entra em paging/thrashing e trava — e a RTX 3050 já causou tela azul. O 81.4 (planejador, folga de 512 MB, uso real ≤ 10% do previsto) é a defesa; sem ele, a placa vira enfeite.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)
1. **81.1:** erro posto de propósito na camada N é apontado na camada N — se apontar outra, o gabarito está errado.
2. **81.2:** compressão exagerada de propósito é reprovada; duas execuções da mesma versão passam sem aviso.
3. **81.3:** sobra de estado de propósito na conversa reprova o teste.
4. **81.5:** 20 perguntas repetidas não disparam alarme; piora de 10 pontos de propósito dispara.
5. **81.8:** interromper a gravação em vários pontos (inclusive na troca) sempre deixa arquivo inteiro.
6. **81.7:** se a leitura de 8 mil tokens não ganhar ≥ 15% no PC, o item é descartado — não "quase ganhou".

## 6. O que roda em cada faixa de máquina
| Faixa | O que roda |
|---|---|
| **(A) 8 GB de RAM, sem placa** | Qwen4 em 4 bits com Engram no SSD, cache pequeno; decode lento, mas funcional. Só o motor Rust, sem rascunho. |
| **(B) 16 GB, sem placa ou placa pequena** | Qwen4 em 4 bits, Engram no SSD + cache de RAM; MTP como rascunho se 81.5 aprovar. |
| **(C) 24 GB + placa de 6 GB (PC do usuário)** | Qwen4 em 4 bits, especialistas divididos placa/RAM pelo 81.4, Engram no SSD, KV q8_0, trava de um processo por vez. É aqui que tudo é medido. |
| **(D) 32–64 GB, placa de 12–24 GB** | Qwen4 em 4 bits com Engram em parte na placa, KV maior, rascunho DFlash/MTP, e treino fino (LoRA) local. |

## Como cada professor entra (GhostCLI)

- **Opus 5.5:** gera dados de decisão/roteamento e revisa traces. Prova: AUROC/recall no corte (CLINC150+OOS, JBB).
- **Fable 5.2:** gera traces de código e julga qualidade. Prova: HumanEval+, BFCL, KLD vs BF16.
- **Sonnet 5.5:** gera dados de português e julga fluência. Prova: PPL em PT, taxa de vazamento de idioma.
- **GPT-6 Astra:** professor de raciocínio longo. Prova: AIME/GPQA, comprimento de raciocínio.

**Estado da arte se prova assim:** KLD ≤ 0,04 e PPL ≤ 1,01× do BF16; benchmarks acima do candidato Fable-5 (que não tem números — então publicamos os nossos); velocidade ≥ 15% no PC real; 20 perguntas repetidas sem alarme; arquivo íntegro após interrupção. Juiz sempre diferente do gerador, e fatia selada aberta uma vez.

## Discordâncias com o dossiê1. **"Melhor que todas as variantes" é promessa, não medição.** Nenhum cartão traz KLD/PPL/benchmark completo medido no hardware do usuário. O piso de ruído (BF16 vs BF16: KLD 0,0149) mostra que diferenças abaixo disso são ilusão.
2. **Velocidade do MTP:** 83% de aceitação (QUASAR) e 0,42–0,50 (hoodllm) não se contradizem — um é aceitação de token, outro é fração de passos. Não confundir.
3. **PPL do modelo base:** 4,11 vs 7,5049 vs 7,245450 são corpora diferentes (WikiText-2 vs outro). Sempre reportar o corpus junto.
4. **"TurboQuant 3,5 bits sem perda"** é alegação sem KLD/PPL — hipótese até validar no nosso harness.
5. **Downloads ≠ qualidade:** mradermacher tem 117.407 downloads e nenhum número de qualidade.*Fontes: r-avaliacao-0.md (claude-fable-5.2), r-avaliacao-1.md (claude-opus-5-5), qwen4-proprio-2026-12-19.md, relatorio-litert-repo-2026-12-23.md.*

— claude-sonnet-5-5 via GhostCLI · entrada 13174 / saída 2264 tokens
