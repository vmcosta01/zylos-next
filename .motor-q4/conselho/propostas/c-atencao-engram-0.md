<!-- modelo: claude-opus-5-5 -->
# Atenção híbrida e tabela Engram — proposta para o nosso Qwen4

## 1. O que fazer

Não tratar a atenção híbrida como um detalhe do motor. Ela é o coração do nosso Qwen4: 30 camadas de Gated DeltaNet (estado fixo, sem KV cache) e 10 camadas de atenção esparsa com indexador QSA (top-2048, 16 cabeças de consulta / 2 de KV, head_dim 256, RoPE só nas 64 primeiras dimensões). A tabela Engram/PLE vive só na camada 2: 10 M de n-gramas (8 bigrama + 8 trigrama por token), ~20,5 B de parâmetros, 16 lookups por token, fundidos em 4 fluxos residuais com `hc_count` 4 e `hc_lowrank` 256.

**Proposta em três frentes, nesta ordem:**

**A. Gabarito em Rust primeiro (81.1).** Portar as referências do LiteRT (`ple_conv1d`, Gated DeltaNet com decaimento `g = −exp(A_log)·softplus(a + dt_bias)`, estado 2 MiB/camada, e QSA com indexador top-2048) para Rust puro, sem CUDA. O motor rápido e o gabarito rodam a mesma entrada; o teste aponta a primeira camada divergente. Critério: erro máximo pré-definido (0,001 nas contas de precisão normal, como o Google) e um erro posto de propósito localizado na camada certa.

**B. Busca automática de bits por parte (81.6, reforça 68.3).** Começar com tudo em 4 bits e devolver 8 bits só às partes mais frágeis — roteador, `ple_conv1d`, `ssm_beta`/`ssm_alpha`, indexador QSA — medindo após cada mudança e desfazendo o que não ajuda. O `ple_conv1d` e os tensores `ssm_beta`/`ssm_alpha` ficam em BF16 em todos os tiers. O custo de leitura da tabela é ~1 KB/token (16 reads de ~128 B por token) — o gargalo é IOPS, não banda.

**C. Planejador de placement (81.4, reforça 68.5 e 68.10).** Decidir quais experts ficam na placa (6 GB) e quais na RAM (23,7 GB), com folga de 512 MB e custo de trazer da memória a cada uso. O estado recorrente total é pequeno — ~60 MiB — e pode ficar em RAM/SSD separado dos pesos. O `flash-linear-attention` (SM90/100/120/121, CUDA ≥12.8) dá 1,7–4,8× vs. FLA Triton, mas **não roda na RTX 3050 Laptop (SM86, Ampere)** — por isso o foco é CPU + SSD NVMe.

## 2. De quem copiar

- **LiteRT (Google, Apache 2.0)** — `litert/vendors/nvidia/trtllm/*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc`, `compiler/moe_placement.h`, `litert_quantizer/experimental/skills/auto_quant`. É a fonte do gabarito e da busca de bits.
- **llama.cpp** — `--ple` / `-ot per_layer_token_embd=CPU` + `--lazy-mode on` + `--load-mode mmap`. Único caminho com números publicados em hardware de consumo: tabela de 20,5 B parâmetros em Q8_0 (21,76 GB) ou IQ4_NL (11,52 GB), lida linha a linha do SSD, com 0 MB de VRAM para a tabela e pico de ~14,8/16 GiB em GPU de 16 GiB.
- **QUASAR-QAT (Apache-2.0)** — destilação com o modelo original como professor, escolha por grupo de 128 pesos entre 15 cortes, dando mais peso aos números mais sensíveis. Em 4 bits a vantagem sobre métodos comuns é pequena (Qwen3-4B: 41,0 vs 41,1 pontos); em 2–3 bits é grande. No Gemma-4 pequeno em GGUF 4 bits: metade do erro do QAT oficial do Google. Na ficha do Qwen4: o Q4_K_M deles empata com o original no GPQA (81,8%).
- **SelfForge** — laço de treino com portões: 60 tarefas + 240 de regressão, LoRA rank 64 (889 MB). Gen-3.2: 189/240 contra 174/240 do original, zero regressões.- **Swift-Qwen4** — SDS (destilação on-policy com freio) e AES (treino por reforço, respostas mais curtas sem perder qualidade). SDS mantém 93% da nota em matemática difícil depois de treinar outra tarefa (treino comum mantém só 53%). AES: metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto).

## 3. Número esperado e contra qual variante publicada

**Alvo: IQ4_NL com erro 0,0758 vs. BF16 (detectivevoke) ou Q8_0 com erro 0,0053 (mesma fonte).** O BF16 da Unsloth (40,96 GB, erro 0 vs. BF16) não cabe no PC-alvo. Nosso alvo é **melhor que o candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + Gated DeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via `--ple`; KV q8_0; **SEM benchmarks no cartão**).

**Como superamos:** (1) traços próprios via GhostCLI, (2) vários professores, (3) português, (4) mais tensores treinados, (5) avaliação publicada. Medimos: PPL em português e inglês, tok/s no PC-alvo com tabela no SSD, taxa de aceitação do rascunho MTP, KLD vs. BF16 por camada (não só global), pico de RAM/VRAM real, regressão de qualidade após cada mudança de bits.

## 4. Principal risco

**A tabela Engram é o maior custo de I/O, mas nenhum benchmark publicado mede seu comportamento em SSD NVMe com 6 GB de VRAM e 23,7 GB de RAM DDR5.** O custo de leitura é ~1 KB/token (16 reads de ~128 B por token) — o gargalo é IOPS, não banda. O `ple_conv1d` em BF16 é necessário para qualidade, mas **não há ablação** mostrando quanto piora se quantizado a 4 bits. O estado recorrente de 60 MiB é pequeno, mas **nenhum motor testou se ele cabe em VRAM junto com o KV das 10 camadas QSA** em 6 GB.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)

**81.2 — Alarme palavra por palavra:** a cada mudança no motor, comparar a lista das 32 próximas palavras que o modelo considera mais prováveis, antes e depois. Reprova quando a lista muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando o uso de memória cresce mais de 256 MB. **81.3 — Teste da conversa limpa:** mesma pergunta em duas conversas seguidas, sem fechar o programa, exige a mesma resposta. **81.5 — Regra justa para o rascunho:** só declarar que o rascunho piorou se a queda for maior que a variação normal (medida em 20+ perguntas). Na CPU, 86% das palavras do rascunho foram aproveitadas, e mesmo assim ele deixou o modelo mais lento — a velocidade decide, não a aceitação. **81.8 — Arquivo que não se estraga:** gravar primeiro num arquivo provisório e só trocar pelo definitivo no fim, numa única operação, com conferência rápida (primeiros e últimos 4 KB de cada parte) e SHA-256 completa antes do primeiro uso de cada especialista.

## 6. O que roda em cada faixa de máquina

| Faixa | Configuração | O que roda |
|---|---|---|
| **A** | 8 GB de RAM, sem placa | Tabela Engram em SSD (IQ4_NL, 11,52 GB), estado recorrente em RAM, 30 camadas GDN sem KV cache. Velocidade limitada por IOPS do SSD. |
| **B** | 16 GB sem placa ou placa pequena | Tabela em RAM (Q8_0, 21,76 GB) ou SSD; experts em 4 bits; roteador e `ple_conv1d` em BF16. |
| **C** | 24 GB + placa de 6 GB (PC do usuário) | Planejador 81.4: experts quentes na placa (6 GB), resto na RAM (23,7 GB), tabela no SSD. Folga de 512 MB. Estado recorrente ~60 MiB em RAM/SSD separado. |
| **D** | 32–64 GB, placa de 12–24 GB | Tabela completa em VRAM (Q8_0, 21,76 GB) ou RAM; `flash-linear-attention` (SM90+) se disponível; busca de bits 81.6 com mais liberdade. |

**Discordância com o dossiê:** o dossiê trata o `flash-linear-attention` como ganho garantido, mas ele exige SM90+ e CUDA ≥12.8 — a RTX 3050 Laptop (SM86, Ampere) não o usa. O ganho real vem do 81.7 (agrupar tokens por especialista, leitura mais rápida) e do 81.6 (busca de bits), não do kernel do Google. Também discordo da ideia de que "PLE em RAM é melhor que GPU" — IcPick mede 295,5 vs. 292,4 tok/s (~1% de diferença); importa o formato, não a localização.

---

*Fontes: LiteRT (Apache 2.0), llama.cpp, QUASAR-QAT, SelfForge, Swift-Qwen4, banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0), DSFFGFG456/fable-5-coding-and-debugging-traces (CC-BY-4.0).*

— claude-opus-5-6 via GhostCLI · entrada 8445 / saída 2365 tokens
