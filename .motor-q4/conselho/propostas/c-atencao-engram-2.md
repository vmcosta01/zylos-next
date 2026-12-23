<!-- modelo: claude-sonnet-5-5 -->
# Atenção híbrida e tabela Engram — proposta do nosso Qwen4

## 1. O que fazer

**Não tratar a atenção híbrida como um detalhe de kernel. Tratar como três problemas separados, cada um com seu próprio gabarito e seu próprio orçamento de bits.**

1. **Gated DeltaNet (30 camadas, estado fixo, sem KV cache).** O ganho estáem fazer o estado caber em RAM/SSD e em provar que o decaimento `g = −exp(A_log)·softplus(a + dt_bias)` bate com a referência. O `flash-linear-attention` (SM90/100/120/121, CUDA ≥12.8) **não roda na RTX 3050 Laptop (SM86, Ampere)** — então o ganho vem de Rust puro + estado persistente, não de kernel novo. O `ple_conv1d` e os tensores `ssm_beta`/`ssm_alpha` ficam em BF16 em todos os tiers: são os tensores sensíveis da atenção híbrida.

2. **QSA (10 camadas, indexador top-2048, 16 cabeças de consulta / 2 de KV, head_dim 256, RoPE só nas 64 primeiras dimensões).** O gargalo é o indexador, não o softmax. O `trellis-kv` (codebook treinado por Lloyd offline, 175 iterações, 4 M de linhas, lookup de 12 bits) é o ponto de partida para o KV, mas sem medição no alvo — por isso entra como hipótese, não como promessa.

3. **Tabela Engram/PLE (só camada 2, 10 M de n-gramas, 8 bigrama + 8 trigrama por token, ~20,5 B de parâmetros).** O custo é IOPS, não banda: ~1 KB/token (16 reads de ~128 B por token). O melhor caminho publicado é `llama.cpp` com `--ple` / `-ot per_layer_token_embd=CPU` + `--lazy-mode on` + `--load-mode mmap` — tabela de 20,5 B em Q8_0 (21,76 GB) ou IQ4_NL (11,52 GB), 0 MB de VRAM para a tabela, pico de ~14,8/16 GiB em GPU de 16 GiB. O `ple_conv1d` em BF16 é necessário para qualidade, mas **não há ablação** mostrando quanto piora se quantizado a 4 bits — esse é o primeiro experimento a rodar.
**O que o motor faz:** 81.1 (gabarito Rust puro, sem CUDA, apontando a primeira camada divergente), 81.4 (planejador de placement: quais experts ficam na placa de 6 GB e quais na RAM de 23,7 GB, com folga de 512 MB e custo de trazer da memória a cada uso), 81.5 (regra justa para o rascunho: só declarar piora se a queda for maior que a variação normal medida em 20+ perguntas), 81.6 (busca automática de bits por parte: começar tudo em 4 bits e devolver 8 bits só às partes mais frágeis — roteador, `ple_conv1d`, `ssm_beta`/`ssm_alpha`, indexador QSA — medindo após cada mudança e desfazendo o que não ajuda), 81.2/81.3/81.7/81.8 (alarmes de piora palavra por palavra, teste de conversa limpa, agrupamento de tokens por especialista, arquivo que não se estraga).
## 2. De quem copiar

| Fonte | O que pegar | Licença |
|---|---|---|| **llama.cpp** (`--ple`, `-ot per_layer_token_embd=CPU`, `--lazy-mode on`, `--load-mode mmap`) | Layout da tabela Engram, estratégia de leitura linha a linha do SSD, 0 MB de VRAM para a tabela | MIT |
| **LiteRT** (`litert/vendors/nvidia/trtllm/*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc`) | Referências de conferência do Qwen4 em código aberto (Apache 2.0, permite reaproveitar citando a origem) — base do 81.1 | Apache 2.0 |
| **QUASAR-QAT** (artigo 2608.13966) | Destilação por grupo de 128 pesos, 15 opções de "corte", peso aos números mais sensíveis | — |
| **SDS** (artigo 2608.07935) | Freio on-policy para não esquecer o resto ao ensinar português | — || **AES** (artigo 2611.11901) | Treino por reforço: metade dos tokens, nota igual ou maior | — |
| **SelfForge** | Laço de auto-melhoria com portões (60 tarefas + 240 de regressão) | — |
| **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** | Candidato prioritário: LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, KV q8_0, sem tabela Engram | Apache-2.0 (modelo) / CC-BY-4.0 (dados) |

## 3. Números esperados e contra quem
- **Qualidade:** IQ4_NL com erro 0,0758 vs. BF16 (detectivevoke) ou Q8_0 com erro 0,0053 (mesma fonte). O BF16 da Unsloth (40,96 GB, erro 0 vs. BF16) não cabe no PC-alvo. Nosso alvo: **IQ4_NL com erro ≤ 0,0758 e pico de RAM ≤ 23,7 GB** — ou seja, igualar o melhor publicado sem precisar de 40 GB.- **Velocidade:** 295,5 vs. 292,4 tok/s (IcPick) — diferença de ~1% entre RAM e GPU para a tabela. Ou seja, **não importa onde fica, importa o formato**. O `trellis-kv` promete 1,7–4,8× vs. FLA Triton, mas não roda em SM86.
- **Rascunho MTP:** 83% de aceitação, 3,46 tokens por passo (QUASAR). Na CPU, 86% de aceitação ainda deixou o modelo mais lento — a velocidade decide, não a aceitação (81.5).
- **Contra o candidato prioritário:** ele tem LoRA rank 32, 1 época, sem tabela Engram, sem benchmarks no cartão. Nosso plano: traços próprios via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada.

## 4. Principal risco

**A tabela Engram é o maior custo de I/O e nenhum benchmark publicado mede seu comportamento em SSD NVMe com 6 GB de VRAM e 23,7 GB de RAM DDR5.** O "51 B" do título de um issue é não confirmado; o valor consistente é 20,5 B (160 M de linhas × 128 valores). Se o `ple_conv1d` em 4 bits degradar a qualidade sem ablação, o 81.6 devolve 8 bits só para ele — mas isso só aparece quando rodarmos no PC-alvo. O segundo risco: o estado recorrente de ~60 MiB cabe em RAM/SSD separado dos pesos, mas **nenhum motor testou se ele cabe em VRAM junto com o KV das 10 camadas QSA** em 6 GB.

## 5. Como provar na bancada (critério que falha se o trabalho estiver errado)

- **81.1:** cada peça bate com o gabarito dentro de erro máximo pré-definido (0,001 nas contas de precisão normal); um erro posto de propósito é localizado na camada certa.
- **81.2:** reprova quando a lista das 32 próximas palavras muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando o uso de memória cresce mais de 256 MB.
- **81.3:** a mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta.
- **81.5:** 20 perguntas repetidas na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara.
- **81.6:** a receita muda menos as respostas que a de 4 bits por igual, com o arquivo no máximo 10% maior.
- **81.4:** nenhum plano simulado invade a folga de 512 MB; o uso real fica no máximo 10% diferente do previsto.
- **81.7:** a leitura de 8 mil palavras fica pelo menos 15% mais rápida no PC-alvo, com as mesmas respostas.- **81.8:** interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável.

## 6. O que roda em cada faixa de máquina

| Faixa | Configuração | O que roda |
|---|---|---|
| **A — 8 GB de RAM, sem placa** | CPU apenas | Modelo quantizado em 4 bits com tabela Engram em SSD (mmap, `--lazy-mode on`), estado recorrente em RAM. Sem GPU, sem MTP. Qualidade: IQ4_NL, erro ~0,0758 vs. BF16. |
| **B — 16 GB sem placa ou placa pequena** | CPU + GPU pequena | Tabela em SSD com cache LRU de 1.536 slots; `ple_conv1d` e `ssm_beta`/`ssm_alpha` em BF16; experts em 4 bits. Sem MTP ou MTP só em CPU. |
| **C — 24 GB + placa de 6 GB (PC do usuário)** | i5-13420H, 23,7 GB DDR5, RTX 3050 Laptop 6 GB, NVMe | Planejador 81.4: experts quentes na placa, frios na RAM; KV das 10 camadas QSA em 8 bits; tabela Engram em SSD com prefetch de bigrama anterior. Alvo: ~3 B de parâmetros ativos por token, ~60 MiB de estado recorrente. |
| **D — 32–64 GB, placa de 12–24 GB** | Maior | Tabela Engram em RAM ou VRAM (Q8_0, erro 0,0053); `flash-linear-attention` em SM90/100/120/121 com CUDA ≥12.8; MTP completo com 83% de aceitação. |

## Como os professores entram (GhostCLI)
- **Opus e Fable:** geram dados de treino (SFT/DPO) e julgam qualidade.
- **Sonnet:** revisa código e gera traços de raciocínio.
- **GPT-6 Astra:** revisão independente.

**O que medimos para provar estado da arte:** (1) PPL em português e inglês (não só inglês), (2) tok/s no PC-alvo com tabela no SSD, (3) taxa de aceitação do rascunho MTP, (4) KLD vs. BF16 por camada (não só global), (5) pico de RAM/VRAM real, (6) regressão de qualidade após cada mudança de bits.

---

*Nota: os números de velocidade do Google (1,7–4,8×, 295,5 vs. 292,4 tok/s) são ponto de partida, não promessa — o ganho só conta se a medição no PC confirmar.*

— claude-sonnet-5-5 via GhostCLI · entrada 8442 / saída 2538 tokens
