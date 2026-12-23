<!-- modelo: gpt-6-astra -->
# Atenção híbrida e tabela Engram — proposta para o nosso Qwen4

## 1. O que fazer

**Não copiar um motor pronto. Construir o nosso em Rust, com gabarito próprio, e só depois destilar o modelo.**

O Qwen4-35B-A3B tem 40 camadas: 30 de atenção linear Gated DeltaNet (estado fixo, sem KV cache) e 10 de atenção esparsa com indexador QSA (top-2048, 16 cabeças de consulta / 2 de KV, head_dim 256, RoPE só nas 64 primeiras dimensões). A tabela Engram/PLE vive só na camada 2: ~20,5 B de parâmetros, 16 lookups por token, fundidos em 4 fluxos residuais com `hc_count` 4 e `hc_lowrank` 256. O estado recorrente total é pequeno — ~60 MiB — e pode ficar em RAM/SSD separado dos pesos.

**Ordem de trabalho (F81, ~22 dias):**
1. **81.1 — Gabarito em Rust (P0, ~5 dias):** portar as referências do LiteRT (`ple_conv1d`, Gated DeltaNet com decaimento `g = −exp(A_log)·softplus(a + dt_bias)`, QSA) para Rust puro, sem CUDA. O motor rápido e o gabarito rodam a mesma entrada; o teste aponta a primeira camada divergente. Pronto quando cada peça bate com erro máximo pré-definido (0,001 nas contas de precisão normal) e um erro posto de propósito é localizado na camada certa.
2. **81.2 — Alarme palavra por palavra (P1, ~4 dias):** comparar as 32 próximas palavras mais prováveis antes e depois de cada mudança. Reprova quando a lista muda além do limite, quando o texto se separa antes da oitava palavra, quando entra em repetição, quando a velocidade cai mais de 7% ou a memória cresce mais de 256 MB.
3. **81.3 — Teste de conversa limpa (P1, ~1 dia):** mesma pergunta em duas conversas seguidas, sem fechar o programa, exige a mesma resposta. Se a segunda sair diferente, sobrou estado da primeira.
4. **81.4 — Planejador de placement (P1, ~2 dias):** decidir quais experts ficam na placa (6 GB) e quais na RAM (23,7 GB), com folga de 512 MB e custo de trazer da memória a cada uso. Reforça 68.5 e 68.10. Pronto quando nenhum plano simulado invade a folga e o uso real fica no máximo 10% diferente do previsto.
5. **81.5 — Regra justa para o rascunho (P1, ~1 dia):** só declarar que o rascunho piorou se a queda for maior que a variação normal (medida em 20+ perguntas). Reforça 68.8. Na CPU, 86% de aceitação ainda deixou o modelo mais lento — a velocidade decide, não a aceitação.
6. **81.6 — Busca automática de bits por parte (P1, ~4 dias):** começar com tudo em 4 bits e devolver 8 bits só às partes mais frágeis (roteador, `ple_conv1d`, `ssm_beta`/`ssm_alpha`, indexador QSA), medindo após cada mudança e desfazendo o que não ajuda. Reforça 68.3. Pronto quando a receita muda menos as respostas que a de 4 bits por igual, com o arquivo no máximo 10% maior.
7. **81.7 — Ler textos longos mais rápido (P1, ~3 dias):** agrupar tokens por especialista em cada bloco de leitura, testar blocos de até 256 tokens na CPU. Reforça a maior lentidão medida: leitura de 8 mil tokens leva 4,9 minutos até a primeira palavra. Pronto quando a leitura de 8 mil tokens fica pelo menos 15% mais rápida no PC-alvo, com as mesmas respostas.8. **81.8 — Arquivo que não se estraga (P1, ~2 dias):** gravar primeiro num arquivo provisório e só trocar pelo definitivo no fim, numa única operação, com conferência rápida (primeiros e últimos 4 KB de cada parte) ao abrir. Reforça 68.4. Pronto quando interromper a gravação em vários pontos sempre deixa um arquivo inteiro e utilizável.

**Atenção à tabela Engram:** o custo é ~1 KB/token (16 reads de ~128 B por token) — o gargalo é IOPS, não banda. Manter a tabela em SSD com cache LRU de 1.536 slots e prefetch de bigrama anterior. O `ple_conv1d` e os tensores `ssm_beta`/`ssm_alpha` ficam em BF16 em todos os tiers — são os tensores sensíveis da atenção híbrida.
## 2. De quem copiar (repositório/artigo, licença)
- **llama.cpp** — `--ple` / `-ot per_layer_token_embd=CPU` + `--lazy-mode on` + `--load-mode mmap`: único caminho com números publicados em hardware de consumo (tabela de 20,5 B parâmetros em Q8_0, 21,76 GB, ou IQ4_NL, 11,52 GB, lida linha a linha do SSD, 0 MB de VRAM para a tabela). Licença MIT.
- **LiteRT (google-ai-edge/litert)** — Apache 2.0. Origem dos gabaritos de referência (`trtllm/*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc`), do alarme de qualidade (`benchmark/guard`), do planejador de placement (`moe_placement.h`) e da busca de bits (`litert_quantizer/.../auto_quant`). Usar como referência, não como dependência — o LiteRT é C++ e não usa a RTX 3050 pelo caminho NVIDIA no Windows.
- **QUASAR-QAT** (Apache-2.0) — destilação por grupo de 128 pesos, 15 opções de corte, vantagem grande em 2–3 bits; em 4 bits empata com métodos comuns (41,0 vs 41,1). Usar como base da Etapa A, estendendo para MoE (roteador + experts).
- **SelfForge** — laço de auto-melhoria com portões (60 tarefas + 240 de regressão), LoRA rank 64. Base da Etapa D.
- **SDS / AES** (artigos 2608.07935 e 2611.11901) — SDS: destilação on-policy com freio; AES: treino por reforço com régua de brevidade. Etapas B e C.

## 3. Número esperado e contra qual variante publicada

- **Qualidade:** IQ4_NL com erro 0,0758 vs. BF16 (detectivevoke) ou Q8_0 com erro 0,0053 — o nosso alvo é **erro ≤ 0,01 em Q4_K_M com roteador em 8 bits** (melhor que o IQ4_NL publicado, pior que o Q8_0, mas em arquivo ~40% menor).
- **Velocidade:** o melhor em decode é o estado recorrente fixo — 30 camadas sem KV cache, só 10 camadas com KV (10,7 KiB/token em Q8_0, ~1,46 GB a 128K). O `flash-linear-attention` (SM90/100/120/121, CUDA ≥12.8) dá 1,7–4,8× vs. FLA Triton, mas **não roda na RTX 3050 Laptop (SM86, Ampere)** — por isso o nosso ganho vem do 81.7 (agrupamento por especialista), não de kernel novo.
- **Candidato prioritário a superar:** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + Gated DeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, KV q8_0; **SEM benchmarks no cartão**). Nosso alvo: **PPL em português e inglês, tok/s no PC-alvo com tabela no SSD, taxa de aceitação do rascunho MTP, KLD vs. BF16 por camada, pico de RAM/VRAM real, regressão de qualidade após cada mudança de bits** — tudo publicado.

## 4. Principal risco
**O estado recorrente de ~60 MiB não foi testado junto com o KV das 10 camadas QSA em 6 GB de VRAM.** Se o planejador (81.4) errar a folga de 512 MB, a placa estoura e o sistema cai — o que já aconteceu com a RTX 3050 do usuário. Segundo risco: a tabela Engram em SSD com 16 lookups/token pode virar gargalo de IOPS em NVMe de entrada, e nenhum benchmark publicado mede isso no i5-13420H.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)

1. **81.1:** erro posto de propósito numa camada → o teste aponta exatamente essa camada. Se apontar outra, o gabarito está errado.2. **81.2:** compressão exagerada de propósito → reprova. Se passar, o alarme é cego.
3. **81.3:** segunda conversa sem fechar o programa → resposta idêntica à primeira. Se diferir, há vazamento de estado.
4. **81.5:** 20 perguntas repetidas na mesma versão não disparam alarme; queda de 10 pontos posta de propósito dispara.5. **81.6:** receita de bits por parte muda menos as respostas que 4 bits por igual, com arquivo ≤ 10% maior.
6. **81.7:** leitura de 8 mil tokens ≥ 15% mais rápida no PC-alvo, com respostas idênticas.
7. **81.8:** interromper a gravação em vários pontos → arquivo sempre inteiro e utilizável.

## 6. O que roda em cada faixa de máquina

| Faixa | Configuração | O que roda |
|---|---|---|
| **A** — 8 GB RAM, sem placa | CPU apenas | Q4_K_M sem tabela Engram (experimento de qualidade), KV q8_0, estado recorrente em RAM. Sem MTP. |
| **B** — 16 GB RAM, sem placa ou placa pequena | CPU + SSD NVMe | Q4_K_M com tabela Engram em SSD (cache LRU 1.536 slots), 81.7 ativo. Sem GPU ou GPU só para embedding. |
| **C** — 24 GB RAM + placa de 6 GB (PC do usuário) | i5-13420H + RTX 3050 Laptop | Q4_K_M com 81.4 (experts divididos RAM/VRAM, folga 512 MB), 81.6 (bits por parte), 81.7 (agrupamento), MTP com cabeça de 1 camada. |
| **D** — 32–64 GB RAM, placa de 12–24 GB | GPU dedicada | Q8_0 completo com tabela Engram em VRAM, 81.1 em modo de verificação, destilação completa (Etapas A–D). |

## 7. Como cada professor entra (GhostCLI)

- **Opus:** gera dados de treino (SFT/DPO) e julga qualidade final.
- **Fable:** gera traços de raciocínio e código; revisa a destilação.
- **Sonnet:** revisa código do motor Rust e gera traços de raciocínio intermediários.
- **GPT-6 Astra:** revisão independente das decisões de bits e do planejador 81.4.

**O que medimos para provar estado da arte:** (1) PPL em português e inglês (não só inglês); (2) tok/s no PC-alvo com tabela no SSD; (3) taxa de aceitação do rascunho MTP; (4) KLD vs. BF16 por camada (não só global); (5) pico de RAM/VRAM real; (6) regressão de qualidade após cada mudança de bits.

— gpt-6.3-astra via GhostCLI · entrada 8410 / saída 2724 tokens
