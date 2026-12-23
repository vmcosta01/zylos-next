<!-- modelo: gpt-6-astra -->
# Reescrita do modelo — abrir e reescrever o Qwen4

## 1. O que fazer

Construir, em Rust, uma ferramenta que **abre o arquivo do Qwen4-35B-A3B, faz cirurgia de tensores e grava um formato próprio auditável** — sem re-quantizar o que não precisa mudar. É o coração da F68.4 e da F81: o motor só confia no arquivo se ele forbyte-exato nos tensores intocados, com SHA-256 por artefato e escrita atômica.

**O que a ferramenta faz:**
- **Parser GGUF em Rust** (não Python): header versionado, entrada por tensor, mmap com fallback de leitura, escrita atômica (`.tmp` + `replace`).
- **Cirurgia de tensores:** editar só os tensores-alvo (ex.: manter `hc_*`, `ssm_beta_alpha`, `ple_conv1d` em BF16; `attn_k`/`attn_v` em Q8_0) e deixar o resto byte a byte — padrão do `set_split.py` e do `KQuant-Refine` (120 de 176 tensores com delta de 0 bytes).
- **Formato próprio:** header versionado + entrada por tensor + `manifest.json` com SHA-256 por artefato + `FILE_CHECKSUMS.json` + subcomando `cachebridge verify`.
- **PLE separada:** tabela de n-gramas (~20,5 B de parâmetros, ~10 GB a 4 bits) em arquivo independente, acoplável via `--ple` sem re-quantizar o corpo.
- **Busca automática de bits (81.6):** começa com tudo em 4 bits, devolve 8 bits só às partes mais frágeis, medindo após cada mudança e desfazendo o que não ajuda. Usa o alarme do 81.2 como juiz.
## 2. De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|
| **llama.cpp** (`convert_hf_to_gguf.py`, `llama-quantize --tensor-type-file`) | Parser GGUF, cirurgia por tensor, `--ple-only` | MIT |
| **LookAtMyQuant** (arXiv 2606.27866v2) | Cirurgia guiada por sensibilidade: um código por pedaço sob orçamento, gate de KL + concordância de próximo token (10.518 tokens) | Apache-2.0 |
| **qwen38-mlx** (PipeNetwork) | Paridade bit-idêntica a `nn.quantize`, max\|delta\| 1,907e-06, pico de disco = 1 shard | MIT |
| **LiteRT / Google** (`moe_placement.h`, `auto_quant`, `nvguard.toml`) | Planejador de placement (81.4), busca automática de bits (81.6), regra de aceitação do rascunho (81.5) | Apache-2.0 |

## 3. Número esperado e contra qual variante
**Alvo:** arquivo de ~19 GB para 35,8 B de parâmetros a 4 bits (com PLE em arquivo separado de ~10 GB), ≥99% dos tensores intocados byte-idênticos após cirurgia, reescrita <1 s por tensor e <10 s por arquivo.

**Contra o candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces`, CC-BY-4.0; GGUF sem a tabela Engram, via `--ple`; KV q8_0; **sem benchmarks no cartão**): nosso plano vence porque usa **nossos próprios traces via GhostCLI, vários professores, português, mais tensores treinados e avaliação publicada** — o candidato não tem benchmarks, então o nosso primeiro critério é publicar a medição que ele não tem.

## 4. Principal risco

**Nenhum método foi publicado num MoE de 35B com tabela PLE de 20,5 B.** O QUASAR (41,0 vs 41,1 pontos no Qwen3-4B) só cobre atenção e MLP densos, não especialistas. O Swift-Qwen4 (70,1% → ~77,1% no Terminal-Bench) não tem receita completa. O SelfForge (189/240 vs 174/240) não tem números de custo. **Risco de hardware:** nenhum repositório mediu o i5-13420H + RTX 3050 Laptop 6 GB — os números são de H100, M5 Max, 4090, 9900k, 9950X3D. A fase 81.7 prevê 31–46 tok/s de leitura na CPU, mas isso é do Google, não do nosso PC.

## 5. Como provar na bancada
**Critério que falharia se o trabalho estivesse errado:**
- **81.1 — Gabarito em Rust:** versão lenta e simples das contas do Qwen4 (memória das camadas, atenção esparsa, escolha dos especialistas, fórmula da tabela de sequências), segunda referência de paridade ao lado do `loopy`. Cada peça bate com o gabarito dentro de erro máximo definido antes de programar (o Google usa 0,001 nas contas de precisão normal). Um erro posto de propósito é apontado na camada certa.
- **81.2 — Alarme palavra por palavra:** comparar a lista das 32 próximas palavras mais prováveis, antes e depois de cada mudança. Reprova quando a lista muda além do limite, quando o texto se separa antes da oitava palavra, quando entra em repetição, quando a velocidade cai mais de 7% ou a memória cresce mais de 256 MB.
- **81.3 — Teste de conversa limpa:** mesma pergunta em duas conversas seguidas, sem fechar o programa, exige a mesma resposta. Se a segunda sair diferente, sobrou algo da primeira.
- **81.4 — Planejador de placa:** nenhum plano simulado invade a folga de 512 MB; no PC, o uso real fica no máximo 10% diferente do previsto.
- **81.5 — Regra justa do rascunho:** só reprovar se a queda passar de 5 pontos ou da variação normal (medida no nosso modelo, não a do Google).
- **81.6 — Busca automática de bits:** a receita muda menos as respostas que a de 4 bits por igual, medida pelo 81.2, com o arquivo no máximo 10% maior.- **81.7 — Leitura mais rápida:** leitura de 8 mil palavras fica pelo menos 15% mais rápida no PC, com as mesmas respostas.
- **81.8 — Arquivo que não se estraga:** interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável (SHA-256 antes do primeiro uso).

## 6. O que roda em cada faixa de máquina

| Faixa | Configuração | O que roda |
|---|---|---|
| **(A) 8 GB de RAM, sem placa** | CPU apenas, AVX2 | Backbone em 4 bits com PLE no SSD, cache de linhas quentes; leitura 31–46 tok/s (Google, a confirmar no PC). Sem MTP ativo. |
| **(B) 16 GB sem placa ou placa pequena** | CPU + GPU pequena | Backbone + PLE em RAM, MTP com aceitação ≥83% (QUASAR). Planejador 81.4 decide o que vai para a placa. |
| **(C) 24 GB + placa de 6 GB (PC do usuário)** | i5-13420H, RTX 3050 Laptop | Motor completo: 81.1–81.8 ativos, PLE separada, LoRA por camada, busca automática de bits. Trava de um processo por vez na placa (tela azul já vista). |
| **(D) Máquinas maiores (32–64 GB, placa 12–24 GB)** | GPU grande | Tudo da faixa C + PLE completa em VRAM, múltiplos adaptadores LoRA simultâneos, busca de bits completa sem paginação. |

## Professores e o que medimos

- **Opus 5.5 (GhostCLI):** gera dados de treino (SFT + DPO), julga qualidade (rubric de 1–80 chars), revisa o código do motor. Professor principal da Etapa B (SDS: on-policy, `top_k=32`, `beta=0.1`, `group_size=8`, `kl_coef=0.04`).
- **Fable 5.2 (GhostCLI):** gera traces de código (DSFFGFG456, CC-BY-4.0), julga qualidade do código, revisa a cirurgia de tensores. Professor do candidato prioritário.
- **Sonnet 5.5 (GhostCLI):** gera dados de português (corpus dourado, 68.1), julga qualidade do português, revisa tradução de termos técnicos. Professor da Etapa C (AES: controle do raciocínio, metade dos tokens com nota igual ou maior).
- **GPT-6 Astra (GhostCLI):** gera dados de raciocínio (chain-of-thought), julga qualidade do raciocínio, revisa a lógica do motor. Professor da Etapa A (QUASAR: destilação, `top_k=32`, `beta=0.1`, `group_size=8`, `kl_coef=0.04`).
**Estado da arte =** (1) qualidade igual ou melhor que o melhor GGUF público (Qwen4-35B-A3B, 35,8 B, 4 bits, ~19 GB) em benchmarks de português e inglês; (2) velocidade igual ou melhor que o melhor motor público (llama.cpp, 31–46 tok/s de leitura, 86% de aceitação do rascunho); (3) formato próprio com cirurgia de tensores byte-exata e auditável (SHA-256, manifest, paridade bit-a-bit); (4) PLE separada e trocável sem re-quantizar o corpo; (5) MTP funcional com aceitação ≥83%.**Discordo do dossiê** em um ponto: ele trata o formato próprio como se fosse só um contêiner. Na verdade, a busca automática de bits (81.6) e o planejador de placa (81.4) precisam ser parte do formato — não um passo posterior — porque a decisão de quantizar um tensor depende da medição no PC alvo, não de um palpite.

— gpt-6.3-astra via GhostCLI · entrada 11249 / saída 2336 tokens
