<!-- modelo: claude-opus-5-5 -->
# Reescrita do modelo: o nosso Qwen4-35B-A3B em 4 bits

## 1. O que fazer

O zylos é um sistema em Rust, feito para um usuário que não programa, rodando num i5-13420H (8 núcleos, AVX2), 23,7 GB de RAM DDR5, SSD NVMe e uma RTX 3050 Laptop de 6 GB (que já deu tela azul; só pode ser usada por uma trava, um processo por vez), Windows 11. O alvo é o Qwen4-35B-A3B: 35,8 B de parâmetros no total, ~3 B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens), 256 especialistas por camada (8 escolhidos + 1 compartilhado), e uma tabela de n-gramas (PLE/engram) de ~20,5 B de parâmetros que só é consultada na camada 2. A meta é rodar esse modelo a ~4 bits, com SSD + RAM + placa juntos, sem travar, com quantização própria melhor que as publicadas, mais um modelo de decisão, rascunho rápido e uma ferramenta que abre e reescreve o arquivo do modelo.

O tema aqui é só a ferramenta: **abrir o arquivo do modelo e reescrevê-lo** — GGUF → formato próprio, com cirurgia de tensores. O foco, por decisão do usuário em 19/12, é transformar o nosso próprio Qwen4-35B-A3B em 4 bits, motor e modelo, aprendendo com os outros para chegar ao estado da arte.## 2. De quem copiar (repositório/artigo, licença)

**O formato de referência é o GGUF do llama.cpp** (licença MIT). Ele é auto-descritivo, tipado por tensor e faz mmap, o que permite reescrever tensores seletivamente em Rust — exatamente o que o `requant_dense.py` do Ember faz: byte-exato nos experts, requant no denso. O `llama-quantize` padrão, com `--tensor-type-file`, é o caminho mais usado para reescrever tipos por tensor (ex.: manter `hc_*`, `ssm_beta_alpha` e `ple_conv1d` em BF16, ou `attn_k`/`attn_v` em Q8_0). O `convert_hf_to_gguf.py` com `--ple-only` gera um arquivo só da tabela PLE, acoplável a qualquer backbone com `--no-ple` + `--ple`. O `set_split.py` reescreve só `split.no`/`split.count` em milissegundos — a menor superfície possível de edição de GGUF.

**Cirurgia de tensores já é prática comum, mas quase sempre é "um tensor, resto intacto".** Exemplos medidos: o `merge_lora_any.py` (v3) e `merge_lora_q8.py` (v1) abrem o GGUF, fundem o LoRA e reescrevem o arquivo rodando 100% em CPU; o v3 verifica a integridade recriando uma amostra dos tensores originais da Unsloth e aborta se não baterem; só os 220 tensores-alvo do LoRA mudam, o resto fica byte a byte. O `patch_qwen4_ja.py` reescreve o arquivo GGUF já quantizado e reaplica o mesmo patch a qualquer quant (Q4_K_M, UD-Q4_K_XL, Q8_0, BF16) sem dependências externas. O `q4_overlay.py` (Abyss) sobrescreve apenas 17 tensores em Q8_0 sobre o primeiro arquivo de cada quant UD da Unsloth. O `graft_mtp` enxerta a cabeça MTP num GGUF pronto sem recomeçar a conversão. O `merge_gguf.py` funde shards + tabela n-gram num único GGUF byte a byte, sem tocar nos pesos. O `nvq_convert.py` injeta no GGUF a reconstrução exata do expert re-encodificada em Q8_0 e manda ao `llama-perplexity` — o harness de regressão a copiar.

**O padrão mais forte é "byte-exato nos intocados, requant só no alvo".** O KQuant-Refine (jumping-forge) edita 120 de 176 tensores com delta de 0 bytes, usando paridade bit-a-bit e BLAKE2b. O `Qwen4PackedModel` do LookAtMyQuant usa `manifest.json` com chave `ple_table_repo`, shards 8×5,12 GB e streaming por `os.pread`. O `pack()` do `.nvq` v1 reproduz o layout byte a byte (120 entradas `struct '<IIQQ'` = M, K, offset, bpe), permitindo reescrita cirúrgica preservando tamanho. O `LookAtMyQuant` escolhe um código por pedaço sob orçamento, com gate de KL + concordância de próximo token vs. referência medida em 10.518 tokens.

**Formato próprio já existe, mas nenhum é "o" formato.** O MNN usa flatbuffers com schema versionado e tabelas de escala, Apache-2.0. O `MNNConvert` gera `llm.mnn` + `llm.mnn.weight` + `tokenizer.mtok` + `llm_config.json`. O `.ninfer` (NInfer v3) separa backbone e tabela n-gram em volumes, com `graft_mtp` para enxerto de MTP. O Basalt (MIT) empacota tokenizer/protocolo embutidos, torre de visão BF16 e drafters MTP 2 no mesmo pacote. O `strata-engine` empacota em `packs.strata` com perfis Compact/Balanced/Ultra e separa PLE, MTP (0,38 GB), Loop (0,15 GB) e Vision (0,89 GB) em arquivos independentes. O `LookAtMyQuant` (LookAtMyQuant) usa `manifest.json`, `config.json`, `luts.safetensors`, `steering.safetensors`, `layer_XX_packed.safetensors` + `layer_XX_meta.json`, com tags `qwen4-packed-1` / `qwen4-packed-split`.**O que falta em todos eles:** nenhum abre e reescreve o arquivo com cirurgia de tensores *guiada por qualidade* além de KL/PPL agregados; a cirurgia é sempre byte-preserving por padrão. Nenhum tem ferramenta de abrir/reescrever GGUF/safetensors com medição no PC alvo. Nenhum tem escritor de arquivo em Rust com mmap + índice de tensores. Nenhum tem busca automática de bits por tensor com gate de qualidade.

## 3. Número esperado e contra qual variante publicada

**O melhor hoje é o `llama-quantize` + `convert_hf_to_gguf.py` do llama.cpp** (commit c3e91d61 para o layout do Atlas3D, b12986 para o do Aikimi, 72a780e6a6b5e64aee96379f67765760003d7948 pinado pelo netprojects), porque é o único com medição real de paridade: cosseno 0,99923672 (limite 0,999), tokenização 21/21 idêntica, 413/413 tipos de tensor relidos do arquivo, "exit code não prova nada". O `llama-quantize` com `--tensor-type-file` é o que permite cirurgia por tensor em produção, e o `convert_hf_to_gguf.py --ple-only` é o que separa a tabela PLE do backbone.**O segundo melhor é o LookAtMyQuant** (LookAtMyQuant, arXiv 2606.27866v2 / 2610.21810), porque é o único que faz cirurgia *guiada por sensibilidade*: escolhe um código por pedaço sob orçamento, com gate de KL + concordância de próximo token vs. referência medida em 10.518 tokens. O `LookAtMyQuant` também tem o padrão de "build-then-verify": `build()` converte um plano JSON em chamada `llama-quantize` com `--tensor-type ^nome$=tipo` por tensor e verifica o arquivo gerado, detectando fallback silencioso.
**O terceiro é o `qwen38-mlx`** (PipeNetwork/qwen38-mlx), porque quantiza shard a shard, bit-idêntico a `nn.quantize`, com pico de disco = 1 shard e paridade max|delta| 1,907e-06, com controles negativos de 4,338 ao quebrar o dispatch de camada. É o padrão de "abrir e reescrever" mais auditável: telemetria → `pruning-plan.json` → `apply --dry-run`.

**O candidato prioritário a vencer é `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`** (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via `--ple`; KV q8_0; SEM benchmarks no cartão). Ele entra no top-5 da bancada e o plano deve dizer como fazemos MELHOR que ele (nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada).

**O que medimos para provar que chegamos ao estado da arte:**

**Métricas de qualidade:** KL + concordância de próximo token vs. referência (LookAtMyQuant: 10.518 tokens); cosseno de peso nos 130 tensores trunk (média 0,999977, mín 0,999943); `preference_accuracy`, `sft_loss_mean`, `or_loss_mean`, `margin_mean`; `kl_sample_train` (k1), `kl_sample_train_v2` (0,5·média de d²), `sample_train_max_diff`, `entropy`, `ratio_mean`, `ratio_max`, `clip_fraction`, `kl_ref`.

**Métricas de velocidade:** tok/s de decode na CPU (AVX2) e na GPU (RTX 3050, sm_86); tempo de primeira palavra (TTFT) em 8k de contexto (o Google prevê 31–46 tok/s de leitura, 4,9 minutos até a primeira palavra em 8k); aceitação do rascunho (86% na CPU, 83% no QUASAR).

**Métricas de formato:** tamanho do arquivo em GB (alvo: ~19 GB para 35,8 B de parâmetros a 4 bits, com PLE em arquivo separado de ~10 GB); número de tensores byte-idênticos após cirurgia (alvo: ≥99% dos tensores intocados); tempo de reescrita (alvo: <1 s por tensor, <10 s por arquivo).

**Portões de qualidade (F81):** 81.1 — gabarito em Rust (segunda referência de paridade ao lado do loopy); 81.2 — alarme de piora palavra por palavra (top-32 logits, 3 respostas: passou, aviso, reprovado); 81.3 — teste de conversa limpa (mesma pergunta, duas conversas seguidas, mesma resposta); 81.4 — planejador do que vai para a placa (folga de 512 MB, custo de trazer da memória); 81.5 — regra justa para o rascunho (queda >5 pontos ou > variação normal); 81.6 — busca automática de bits por parte (começa com tudo em 4 bits, devolve 8 bits só às partes mais frágeis); 81.7 — ler textos longos mais rápido (agrupar por especialista, 15% mais rápido em 8k); 81.8 — arquivo que não se estraga (gravar em arquivo provisório, trocar em uma operação atômica, SHA-256 antes do primeiro uso).

**O que conta como "estado da arte":** (1) qualidade igual ou melhor que o melhor GGUF público (Qwen4-35B-A3B, 35,8 B, 4 bits, ~19 GB) em benchmarks de português e inglês; (2) velocidade igual ou melhor que o melhor motor público (llama.cpp, 31–46 tok/s de leitura, 86% de aceitação do rascunho); (3) formato próprio com cirurgia de tensores byte-exata e auditável (SHA-256, manifest, paridade bit-a-bit); (4) PLE separada e trocável sem re-quantizar o corpo; (5) MTP funcional com aceitação ≥83%.

## 4. Principal risco

**Nenhum dos métodos (QUASAR, SDS, AES, SelfForge) foi publicado num MoE de 35B com tabela PLE de 20,5 B.** O Swift-Qwen4 tem 70,1% → ~77,1% no Terminal-Bench com 48% menos tokens, mas sem receita completa. O SelfForge tem 189/240 vs 174/240 do original, mas sem números de custo. O QUASAR tem 41,0 vs 41,1 pontos no Qwen3-4B, mas só em atenção e MLP densos, não em especialistas.

**Risco de custo:** 8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400. O artigo QUASAR: 600 milhões de tokens e 5 h para um modelo de 4B. O zylos precisa de uma rodada pequena primeiro.

**Risco de português:** destilação pode piorar o português se os dados forem só em inglês. O corpus dourado em português (68.1) entra como portão.

**Risco de hardware:** nenhum dos repositórios mediu o i5-13420H + RTX 3050 Laptop 6 GB. Os números são de H100, M5 Max, 4090, 9900k, 9950X3D. A fase 81.7 prevê 31–46 tok/s de leitura na CPU, mas isso é do Google, não do nosso PC.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)

**81.1 — Gabarito em Rust:** cada peça bate com o gabarito dentro de um erro máximo definido antes de programar (o Google usa 0,001 nas contas de precisão normal), os especialistas passam no teste separado, e um erro posto de propósito é apontado na camada certa.

**81.2 — Alarme de piora palavra por palavra:** reprova quando a lista muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando o uso de memória cresce mais de 256 MB. Os limites do Google servem de ponto de partida e serão recalibrados.

**81.3 — Teste da conversa limpa:** fazer a mesma pergunta em duas conversas seguidas, sem fechar o programa, e exigir a mesma resposta. Se a segunda sair diferente, sobrou algo da primeira conversa. O Google achou um defeito real assim. Para o zylos, isso também é privacidade: uma conversa não pode influenciar outra.

**81.4 — Planejador do que vai para a placa:** nenhum plano simulado invade a folga de 512 MB e, no PC, o uso real fica no máximo 10% diferente do previsto.

**81.5 — Regra justa para o rascunho:** medir quantas palavras do rascunho são aproveitadas em várias perguntas (3 é o mínimo absoluto; a meta é 20). Só reprovar se a queda passar de 5 pontos ou da variação normal, o que for maior. A variação normal será medida no nosso modelo, porque a do Google é de outro.

**81.6 — Busca automática de bits por parte:** a receita muda menos as respostas do que a de 4 bits por igual, medida pelo 81.2, com o arquivo no máximo 10% maior.
**81.7 — Ler textos longos mais rápido:** a leitura de 8 mil palavras fica pelo menos 15% mais rápida no seu PC, com as mesmas respostas.

**81.8 — Arquivo que não se estraga:** interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável.

## 6. O que roda em cada faixa de máquina

**(A) 8 GB de RAM sem placa:** só o backbone em 4 bits, sem PLE, sem MTP, sem LoRA. O `qwen38-mlx` prova que shard a shard com pico de disco = 1 shard funciona. O `set_split.py` é o esqueleto de reescrita mínima.
**(B) 16 GB sem placa ou placa pequena:** backbone + PLE em arquivo separado (`--ple`), KV q8_0, LoRA rank 32 em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados. O candidato prioritário (banyohavlusu23) é o ponto de partida: LoRA BF16 rank 32, 1 época, sem benchmarks no cartão.

**(C) 24 GB + placa de 6 GB (o PC do usuário):** o alvo completo. Motor Rust com mmap, cirurgia byte-exata, planejador 81.4 com folga de 512 MB, rascunho 81.5 com aceitação ≥83%, busca automática de bits 81.6. A placa só é usada por uma trava, um processo por vez, por causa da tela azul.

**(D) Máquinas maiores (32–64 GB, placa de 12–24 GB):** tudo do (C) + MTP completo, LoRA rank maior, busca automática de bits por tensor com gate de qualidade, e a fase F81 completa (81.1–81.8) com medições reais.

## 7. Como cada professor entra (GhostCLI)
**Opus 5.5 (GhostCLI):** gera dados de treino (SFT + DPO), julga qualidade (rubric de 1–80 chars, `GRAD_JUDGE_BASE_URL`), revisa o código do motor. É o professor principal para a Etapa B (SDS: on-policy, `top_k=32`, `beta=0.1`, `group_size=8`, `kl_coef=0.04`).

**Fable 5.2 (GhostCLI):** gera traces de código (DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0), julga a qualidade do código gerado, revisa a cirurgia de tensores. É o professor para o candidato prioritário: `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela PLE, que vai a parte via `--ple`; KV q8_0; SEM benchmarks no cartão). O plano deve fazer MELHOR que ele: nossos próprios traces via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada.
**Sonnet 5.5 (GhostCLI):** gera dados de português (corpus dourado em português, 68.1), julga a qualidade do português, revisa a tradução de termos técnicos. É o professor para a Etapa C (AES: controle do raciocínio, metade dos tokens com nota igual ou maior).

**GPT-6 Astra (GhostCLI):** gera dados de raciocínio (chain-of-thought), julga a qualidade do raciocínio, revisa a lógica do motor. É o professor para a Etapa A (QUASAR: destilação, `top_k=32`, `beta=0.1`, `group_size=8`, `kl_coef=0.04`).

## 8. O que medimos para provar que chegamos ao estado da arte

**Métricas de qualidade:** KL + concordância de próximo token vs. referência (LookAtMyQuant: 10.518 tokens); cosseno de peso nos 130 tensores trunk (média 0,999977, mín 0,999943); `preference_accuracy`, `sft_loss_mean`, `or_loss_mean`, `margin_mean`; `kl_sample_train` (k1), `kl_sample_train_v2` (0,5·média de d²), `sample_train_max_diff`, `entropy`, `ratio_mean`, `ratio_max`, `clip_fraction`, `kl_ref`.

**Métricas de velocidade:** tok/s de decode na CPU (AVX2) e na GPU (RTX 3050, sm_86); tempo de primeira palavra (TTFT) em 8k de contexto (o Google prevê 31–46 tok/s de leitura, 4,9 minutos até a primeira palavra em 8k); aceitação do rascunho (86% na CPU, 83% no QUASAR).

**Métricas de formato:** tamanho do arquivo em GB (alvo: ~19 GB para 35,8 B de parâmetros a 4 bits, com PLE em arquivo separado de ~10 GB); número de tensores byte-idênticos após cirurgia (alvo: ≥99% dos tensores intocados); tempo de reescrita (alvo: <1 s por tensor, <10 s por arquivo).

**Portões de qualidade (F81):** 81.1 — gabarito em Rust (segunda referência de paridade ao lado do loopy); 81.2 — alarme de piora palavra por palavra (top-32 logits, 3 respostas: passou, aviso, reprovado); 81.3 — teste de conversa limpa (mesma pergunta, duas conversas seguidas, mesma resposta); 81.4 — planejador do que vai para a placa (folga de 512 MB, custo de trazer da memória); 81.5 — regra justa para o rascunho (queda >5 pontos ou > variação normal); 81.6 — busca automática de bits por parte (começa com tudo em 4 bits, devolve 8 bits só às partes mais frágeis); 81.7 — ler textos longos mais rápido (agrupar por especialista, 15% mais rápido em 8k); 81.8 — arquivo que não se estraga (gravar em arquivo provisório, trocar em uma operação atômica, SHA-256 antes do primeiro uso).

**O que conta como "estado da arte":** (1) qualidade igual ou melhor que o melhor GGUF público (Qwen4-35B-A3B, 35,8 B, 4 bits, ~19 GB) em benchmarks de português e inglês; (2) velocidade igual ou melhor que o melhor motor público (llama.cpp, 31–46 tok/s de leitura, 86% de aceitação do rascunho); (3) formato próprio com cirurgia de tensores byte-exata e auditável (SHA-256, manifest, paridade bit-a-bit); (4) PLE separada e trocável sem re-quantizar o corpo; (5) MTP funcional com aceitação ≥83%.## 9. Contradições e o que parece certo
**"O arquivo é um só" vs. "o arquivo é dividido".** O MNN empacota tudo em `model.mpack` único; o LookAtMyQuant usa `manifest.json` + `layer_XX_packed.safetensors` + `layer_XX_meta.json`; o `qwen38-mlx` usa shards 8×5,12 GB. **Parece certo:** o formato dividido (shards + manifest) é o que permite cirurgia por tensor sem reescrever tudo — o `qwen38-mlx` prova com pico de disco = 1 shard. O arquivo único é mais simples mas força reescrita total.

**"Mesclar LoRA na base" vs. "manter adapter separado".** O `export_final()` chama `tc.export_merged` se `adapter.merge_on_export`, senão `export_peft_adapter`. O LookAtMyQuant diz que mesclar e re-quantizar mata o adapter — 34% (atenção), 2% (denso), 18% nos logits. **Parece certo:** manter o adapter separado preserva multi-adapter; mesclar só quando o gate de qualidade passar.**"O MTP fica no cabeçalho do GGUF" vs. "o MTP é um arquivo separado".** O `g020a` diz que a cabeça vive no cabeçalho do GGUF; o Strata separa PLE, MTP (0,38 GB), Loop (0,15 GB) e Vision (0,89 GB) em arquivos independentes. **Parece certo:** ambos são verdadeiros — o MTP pode ser metadado do GGUF *ou* arquivo separado; a escolha depende do motor. Para o zylos, o arquivo separado é mais flexível (troca sem re-quantizar o corpo).

**"O formato é opaco" vs. "o formato é auto-descritivo".** O MNN é opaco (flatbuffers, precisa de `MNNConvert`); o GGUF é auto-descritivo (tipado por tensor, mmap). **Parece certo:** o GGUF é o formato de referência para abrir/reescrever; o formato próprio deve ser auto-descritivo também, com header versionado + entrada por tensor (padrão `TensorEntry`).## 10. O que ainda NÃO se sabe
1. **Nenhum fato sobre o PC alvo:** nenhum dos 40+ repositórios analisados mediu o i5-13420H (8 núcleos, AVX2) com 23,7 GB de RAM DDR5 e RTX 3050 Laptop 6 GB. Os números de velocidade são de H100, M5 Max, 4090, 9900k, 9950X3D — nenhum é o nosso PC. A fase 81.7 (agrupar por especialista) prevê 31–46 tok/s de leitura na CPU, mas isso é do Google, não do nosso PC.
2. **Nenhum fato sobre o formato próprio do zylos:** o formato ainda não existe. O LookAtMyQuant tem `manifest.json` + `layer_XX_packed.safetensors` + `layer_XX_meta.json`, mas o zylos precisa de um formato próprio em Rust com header versionado, entrada por tensor e mmap.
3. **Nenhum fato sobre a tabela Engram no formato próprio:** a tabela PLE de ~20,5 B de parâmetros (10 GB a 4 bits) só foi medida em GGUF com `--ple`. Como ela se comporta no formato próprio do zylos (cache de linhas quentes, paginação, mmap) é desconhecido.
4. **Nenhum fato sobre a busca automática de bits por tensor:** o LookAtMyQuant escolhe um código por pedaço sob orçamento, mas nenhum repositório mostra busca automática de bits por tensor com gate de qualidade (KL + concordância de próximo token) no Qwen4.
5. **Nenhum fato sobre a fusão de LoRA no formato próprio:** o `merge_lora_any.py` roda 100% em CPU, mas nenhum repositório mostra fusão de LoRA no formato próprio do zylos com verificação de paridade bit-a-bit.

## 11. Conclusão

O estado da arte hoje é o llama.cpp com `convert_hf_to_gguf.py` + `llama-quantize --tensor-type-file`: o único com paridade medida (cosseno 0,99923672, tokenização 21/21 idêntica, 413/413 tipos de tensor relidos). O LookAtMyQuant é o melhor em cirurgia guiada por sensibilidade (KL + concordância de próximo token, 10.518 tokens). O `qwen38-mlx` é o melhor em auditoria (bit-idêntico, max|delta| 1,907e-06, pico de disco = 1 shard).
O nosso plano: construir uma ferramenta em Rust que abre o GGUF, faz cirurgia de tensores byte-exata (só os tensores-alvo mudam, o resto fica idêntico), e grava um formato próprio com header versionado, `manifest.json` com SHA-256, e PLE separada. Os professores (Opus 5.5, Fable 5.2, Sonnet 5.5, GPT-6 Astra) geram dados, julgam qualidade e revisam o código. O candidato prioritário (banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF) é o ponto de partida: LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, sem benchmarks no cartão. Nós fazemos melhor: nossos próprios traces via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada.

O motor (F81) tem 8 itens: 81.1 gabarito em Rust, 81.2 alarme de piora, 81.3 teste de conversa limpa, 81.4 planejador de placa, 81.5 regra justa para o rascunho, 81.6 busca automática de bits, 81.7 leitura mais rápida, 81.8 arquivo que não se estraga. Todos os ganhos só contam se a medição no PC confirmar; os números do Google são ponto de partida, não promessa.

— claude-opus-5-6 via GhostCLI

— claude-opus-5-6 via GhostCLI · entrada 11348 / saída 6537 tokens
