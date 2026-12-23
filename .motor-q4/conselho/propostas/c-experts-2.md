<!-- modelo: claude-sonnet-5-5 -->
# Experts do Qwen4-35B-A3B: proposta de motor e modelo próprios

## 1. O que fazer

**Não podar. Não congelar o roteador. Medir antes de decidir.**

O dossiê acerta no diagnóstico (cache dinâmico, MTP como primeiro rascunhador, PLE no SSD) mas erra no remédio: ele trata os experts como um problema de *quantização* quandoo problema real é de *localidade*. Com 256 experts por camada e só 8–9 ativos por token, o gargalo é **trazer o expert certo da RAM/SSD para a placa antes que o token precise dele** — não quantizar o expert errado.
**O que o motor faz (F81 como base):**
1. **81.1 — Gabarito em Rust primeiro.** Portar as referências de precisão do LiteRT (`*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc`, Apache-2.0) para um motor lento e simples. Cada camada de atenção, GatedDeltaNet e MoE é testada isoladamente contra o gabarito, apontando a primeira camada divergente. Sem isso, qualquer ganho de velocidade é chute.
2. **81.4 — Planejador de colocação.** Decidir, por camada, quais experts ficam na VRAM (6 GB, com folga de 512 MB), quais ficam em RAM e quais no SSD. Medir o custo real de trazer um expert do SSD para a RAM no i5-13420H antes de prometer qualquer número.
3. **81.5 — Regra justa para o rascunho.** O MTP interno (1 camada, ~2 B, aceitação 0,89/0,68/0,48 por profundidade) só liga se a velocidade medida no PC subir. O dossiê diz 1,3× — isso é *alegado*, não medido no nosso hardware.
4. **81.6 — Busca automática de bits por parte.** Começar tudo em 4 bits e devolver 8 bits só às partes frágeis (roteador, especialista compartilhado, embeddings, PLE). O dossiê propõe isso mas não diz como medir "frágil" — a resposta é o 81.2.
5. **81.2/81.3 — Alarmes de qualidade.** Top-32 logits antes/depois de cada mudança; teste de conversa limpa (mesma pergunta, duas conversas, resposta idêntica). Sem isso, a poda do candidato Fable-5 não pode ser avaliada.
**O que o modelo faz (Etapas A–D do anexo):**

- **Etapa A (QUASAR):** destilação do modelo 16 bits para 4 bits, com busca por grupo de 128 pesos. Estender aos experts e ao roteador, que o QUASAR original não cobre.
- **Etapa B (SDS):** treino on-policy com freio de âncora — o aluno gera sozinho, o professor corrige. Isso preserva português e código.
- **Etapa C (AES):** treino por reforço para respostas mais curtas sem perder qualidade. Na CPU, metade dos tokens é quase o dobro de velocidade.
- **Etapa D (SelfForge):** laço noturno — tarefas reais, verificação real (compila, testa, mede), promoção só com portão de 60 tarefas + 240 de regressão.
## 2. De quem copiar

| Fonte | O quê | Licença |
|---|---|---|
| **LiteRT** (`google-ai-edge/litert`, commit bb5f52c3) | Gabarito de referência, `moe_placement.h`, `nvguard.toml`, `auto_quant` | Apache-2.0 |
| **QUASAR** (arXiv 2608.13966) | Busca por grupo de 128 pesos, destilação | Apache-2.0 (código) |
| **SDS** (arXiv 2608.07935) | Freio de âncora, treino on-policy | — |
| **AES** (arXiv 2611.11901) | Régua de brevidade, penalidade só em hesitação | — |
| **SelfForge** | Laço de promoção com portões | — |
| **Strata** (g001a/g001b) | Cache de experts em RAM + VRAM, paginação assíncrona | — |
| **llama.cpp** (`--moe-cache-mib`) | Baseline de velocidade | MIT |
| **Edge0** (arXiv 2609.18063) | Prerouter, load sobreposto ao forward | — |
| **DFlash** | Drafter de difusão, 5 camadas | — |

## 3. Números esperados e contra quem

**Contra o candidato prioritário** (`banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`, Apache-2.0, LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados CC-BY-4.0, sem tabela Engram, KV q8_0, **sem benchmarks no cartão**):- **Nosso alvo:** 81.2 com top-32 logits — o candidato não tem esse teste. Se ele passar, ele é o melhor; se não, ele é só um LoRA bonito.
- **Velocidade:** 1,3× do MTP interno (alegado, a medir). Meta: 95 tok/s em 8 GB (llama.cpp w006) como piso, 131–138 tok/s em 24 GB como teto.
- **Qualidade:** GPQA 81,8% (QUASAR, Qwen3-4B) como referência; nosso alvo é manter ≥ 93% da nota em matemática difícil após SDS (referência do SDS).
**Contra o Strata:** 25,0 tok/s decode, ~400 prefill, 512K de contexto, 1.675 slots com MTP. Nosso alvo: bater 25 tok/s no i5-13420H com 23,7 GB de RAM e 6 GB de VRAM — o Strata não mediu esse hardware.

## 4. Principal risco
**O roteador é o gargalo, não os experts.** O dossiê diz que o top-10 de experts mais ativados é disjunto entre tarefas (WikiText vs GSM8K vs HumanEval, camada 15 do Qwen3-30B-A3B). Se isso vale para o Qwen4, **qualquer cache estático erra**. O 81.4 precisa ser dinâmico, e o 81.5 precisa medir aceitação por tarefa, não global. Se o MTP aceita 86% em geral mas 40% em código, ele atrapalha o código.

Segundo risco: **a tabela PLE de ~20 B só na camada 2**. Se o motor não cachear as linhas quentes, cada token paga o custo do SSD. O dossiê não mede isso no i5.

## 5. Como provar na bancada
**Critério que falharia se o trabalho estivesse errado:**
1. **81.1:** erro máximo por camada < 0,001 (tolerância do Google). Se uma camada diverge, o teste aponta qual — não "o modelo responde mal".
2. **81.2:** top-32 logits antes/depois de cada mudança. Se a lista muda além do limite, reprova. O candidato Fable-5 não tem esse teste — é nossa vantagem.
3. **81.3:** mesma pergunta, duas conversas, resposta idêntica. Se a segunda difere, há vazamento de estado.
4. **81.5:** aceitação do rascunho medida em 20 perguntas, não 3. Se a queda passar de 5 pontos ou da variação normal, reprova.
5. **81.8:** interromper a gravação em vários pontos, sempre deixando um arquivo inteiro. Se um corte no meio corrompe, reprova.
**Se o 81.1 falhar, nada mais importa.** Se o 81.2 reprovar o candidato, ele não é o melhor — é só o primeiro.

## 6. O que roda em cada faixa de máquina
| Faixa | Configuração | O que roda |
|---|---|---|
| **A — 8 GB RAM, sem placa** | CPU AVX2, SSD | Q4_K_M com PLE no SSD, cache de experts dinâmico (81.4), MTP desligado (81.5 decide). Alvo: 15–20 tok/s. |
| **B — 16 GB, placa pequena** | CPU + GPU 4–6 GB | PLE em RAM, experts quentes na VRAM, roteador em 8 bits. Alvo: 25–35 tok/s. |
| **C — 24 GB + 6 GB (PC do usuário)** | i5-13420H, RTX 3050 Laptop | Configuração completa F81: 81.1–81.8, MTP + DFlash, busca de bits por parte. Alvo: 95+ tok/s em 8 GB de VRAM, 131–138 em 24 GB. |
| **D — 32–64 GB, placa 12–24 GB** | GPU maior | Tudo em VRAM, sem SSD no caminho crítico. Alvo: 200+ tok/s, contexto 512K. |

**Discordância com o dossiê:** o dossiê diz que o Strata é o melhor hoje. Concordo com os números, mas discordo da conclusão: o Strata mede 25 tok/s em hardware que não é o nosso. O melhor *para nós* é o que passa no 81.1 no i5-13420H — e isso ainda não foi medido.

— claude-sonnet-5-5 via GhostCLI · entrada 8599 / saída 2130 tokens
