# ATA — Reescrita do modelo (nosso Qwen4-35B-A3B em 4 bits)

## (1) DECISÃO e motivo

**Decisão:** construir em Rust uma ferramenta que abre o GGUF, faz cirurgia de tensores (só os alvos mudam; o resto fica byte a byte) e grava um formato próprio com cabeçalho versionado, índice por tensor, `manifest.json` com SHA-256 ea tabela Engram/PLE em arquivo separado. O modelo é o nosso Qwen4-35B-A3B em 4 bits, com motor próprio, e os professores da GhostCLI transformam o modelo em estado da arte. A fase F81 (8 itens) entra como portão de qualidade do motor.

**Motivo:** nenhum formato publicado tem cirurgia guiada por qualidade com medição no PC alvo. O GGUF do llama.cpp é o único com paridade medida (cosseno 0,99923672, 413/413 tipos de tensor relidos). O LookAtMyQuant é o único com gate de KL + concordância de próximo token (10.518 tokens). O qwen38-mlx é o mais auditável (bit-idêntico, max|delta| 1,907e-06). Nenhum deles mede o i5-13420H + RTX 3050 de 6 GB. A decisão é copiar o melhor de cada um e medir tudo no PC do usuário.
**Propostas com revisão independente:** 3 de 6 vieram com revisão. Todas as 3 tiveram veredito **ERRO_GRAVE**. Por isso, nenhum fato ou número refutado pela revisão foi usado como base nesta ata — só como opinião do conselheiro. Os números que valem como fato vêm dos dois documentos anexos (qwen4-proprio e LiteRT) e do dossiê r-reescrita-modelo-0.
## (2) De quem copiamos e licença

- **llama.cpp** (MIT): `convert_hf_to_gguf.py` com `--ple-only`, `llama-quantize` com `--tensor-type-file`, `set_split.py` como esqueleto de edição mínima.
- **LookAtMyQuant** (arXiv 2606.27866v2 / 2610.21810): cirurgia por sensibilidade, gate KL + concordância de próximo token, `manifest.json` + shards.
- **qwen38-mlx** (PipeNetwork): conversão shard a shard, bit-idêntica, pico de disco = 1 shard.
- **QUASAR-QAT** (Apache-2.0, arXiv 2608.13966): destilação, seleção de corte por grupo de 128 pesos.
- **SDS** (arXiv 2608.07935) e **AES** (arXiv 2611.11901): base do Swift-Qwen4.
- **SelfForge**: laço com portões de promoção (189/240 vs 174/240).
- **Google LiteRT** (Apache 2.0): só como referência para o gabarito Rust e a F81 — não entra dentro do zylos (é C++; a parte Rust é só casca e não usa a placa pelo caminho NVIDIA no Windows).
- **Candidato prioritário:** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456, CC-BY-4.0; GGUF sem Engram, via `--ple`; KV q8_0; sem benchmarks no cartão).

## (3) Número-alvo e contra qual variante

**Alvo:** qualidade igual ou melhor que o melhor GGUF público de Qwen4-35B-A3B a 4 bits, em português e inglês, com arquivo de ~19 GB (35,8 B a 4 bits, PLE separada de ~10 GB) e MTP funcional. **Contra:** o candidato prioritário (top-5 da bancada) e o Q4_K_M do llama.cpp. O candidato não tem benchmarks publicados — nosso primeiro critério é publicar a medição que ele não tem.

**Como fazemos melhor que ele:** (a) nossos próprios traços via GhostCLI, (b) vários professores, (c) português, (d) mais tensores treinados, (e) avaliação publicada. O candidato treinou só atenção + GatedDeltaNet + especialista compartilhado, 1 época, sem benchmarks. Nós treinamos mais tensores (roteadores continuam congelados) e publicamos a avaliação.## (4) DIVERGÊNCIAS
- **claude-opus-5-5** (dossiê): formato dividido (shards + manifest) é o certo; mesclar LoRA só quando o gate passar; MTP pode ser metadado ou arquivo separado — para o zylos, arquivo separado. **Não muda a decisão** — é o que adotamos.
- **nvidia/nemotron-3.5-super-vl-120b-a12b**: não começar por GGUF como formato de trabalho; usar GGUF só como entrada e gravar direto em formato próprio. **Muda parcialmente:** adotamos GGUF como entrada e formato próprio como saída, mas mantemos o GGUF legível pelo mundo (harness gratuito: `llama-perplexity`, `llama-bench`).
- **qwen/qwen4-35b-a3b**: ordem invertida — primeiro mapa de sensibilidade e busca de bits (81.6), só depois treinar, e pouco. **Muda a ordem:** adotamos. A 4 bits o QUASAR fez 41,0 vs 41,1 do método comum — ganho pequeno; os grandes são a 2–3 bits. Treinar 36 h para 0,1 ponto é má aposta.
- **poolside/laguna-xs-2.1**: formato dividido essencial; LoRA separado (SoloSpec). **Não muda** — reforça a decisão.
- **gpt-6-astra**: busca de bits e planejador de placa precisam ser parte do formato, não passo posterior. **Muda parcialmente:** a decisão de quantizar depende da medição no PC, então a busca entra no formato.
- **claude-sonnet-5-5**: começar pelo `set_split.py` (mínimo), depois `merge_lora_any.py`, só então `--tensor-type-file`. **Não muda** — é a ordem de construção da ferramenta.## (5) O que fica para TESTE na bancada, com critério

Todos os ganhos só contam se a medição no PC confirmar. Números do Google são ponto de partida, não promessa.- **81.1 Gabarito Rust:** cada peça bate dentro do erro máximo definido antes (Google usa 0,001); erro posto de propósito é apontado na camada certa. Se não apontar, o gabarito é inútil.
- **81.2 Alarme palavra por palavra:** top-32 logits, 3 respostas (passou, aviso, reprovado). Reprova se a lista muda além do limite, se o texto se separa antes da 8ª palavra, se entra em repetição, se a velocidade cai >7% ou a memória cresce >256 MB. Duas execuções da mesma versão passam sem aviso; compressão exagerada de propósito é reprovada.
- **81.3 Conversa limpa:** mesma pergunta em duas conversas seguidas, sem fechar o programa, exige a mesma resposta.
- **81.4 Planejador de placa:** nenhum plano invade a folga de 512 MB; uso real no PC fica no máximo 10% diferente do previsto.- **81.5 Regra justa do rascunho:** só reprova se a queda passar de 5 pontos ou da variação normal (medida no nosso modelo, meta 20 perguntas). A meta é tok/s líquido, não aceitação — 86% na CPU já deixou o modelo mais lento.
- **81.6 Busca de bits:** começa com tudo em 4 bits, devolve 8 bits só às partes frágeis; arquivo no máximo 10% maior; muda menos as respostas que o 4 bits por igual, medido pelo 81.2.
- **81.7 Leitura longa:** 8k fica pelo menos 15% mais rápido no PC, com as mesmas respostas. Se não medir, o item é descartado.
- **81.8 Arquivo que não se estraga:** interromper a gravação em vários pontos, inclusive na troca atômica, sempre deixa arquivo utilizável. SHA-256 antes do primeiro uso de cada especialista.

## (6) O que roda em cada faixa de máquina

- **(A) 8 GB de RAM, sem placa:** o Qwen4 completo não cabe. Roda o estudante destilado (0,5–1,5 B, 4 bits) + modelo de decisão. PLE fora do caminho. *Aposta, não fato medido.*
- **(B) 16 GB, sem placa ou placa pequena:** backbone em 4 bits com PLE em arquivo separado no SSD, cache de linhas quentes, sem MTP pesado. Velocidade lenta, para paciência. *Aposta.*
- **(C) 24 GB + placa de 6 GB (PC do usuário):** o alvo completo. Planejador 81.4 coloca especialistas quentes na placa sob trava única; PLE no SSD com cache; rascunho MTP só se passar na regra 81.5. *A confirmar na bancada.*- **(D) 32–64 GB, placa de 12–24 GB:** tudo do (C) + PLE na RAM, MTP completo, busca de bits mais agressiva, múltiplos adaptadores LoRA. Treino na nuvem (Python só fora do sistema).

## (7) Riscos no PC do usuário

1. **Tela azul da RTX 3050:** trava de um processo por vez; planejador 81.4 nunca enche a placa (folga de 512 MB).
2. **Nenhum método publicado em MoE de 35B com PLE de 20,5 B:** QUASAR só cobre atenção e MLP densos, não especialistas nem roteador. Precisamos estender.3. **Custo de nuvem:** 8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400 — estimativa, não fato. Começar com rodada pequena.
4. **Português:** destilação só em inglês pode piorar o português. Corpus dourado em português (68.1) entra como portão.5. **PLE no SSD:** se o cache de linhas quentes falhar, cada token paga leitura aleatória em disco. Medir com e sem PLE antes de qualquer treino.
6. **Nenhum número de velocidade medido neste PC:** 31–46 tok/s de leitura e 4,9 minutos de TTFT em 8k são do Google, em outras placas. Só a bancada decide.

## Professores GhostCLI — como cada um entra

- **Opus 5.5:** gera dados de treino (SFT + DPO), julga qualidade, revisa o código do motor. Professor principal da Etapa B (SDS: on-policy, `top_k=32`, `beta=0.1`, `group_size=8`, `kl_coef=0.04`).
- **Fable 5.2:** gera traces de código e depuração, julga qualidade do código, revisa a cirurgia de tensores. Professor do candidato prioritário.
- **Sonnet 5.5:** gera dados de português (corpus dourado, 68.1), julga português, revisa termos técnicos. Professor da Etapa C (AES: metade dos tokens com nota igual ou maior).
- **GPT-6 Astra:** gera dados de raciocínio (chain-of-thought), julga raciocínio, revisa a lógica do motor. Professor da Etapa A (QUASAR: destilação).

**O professor de logits é o nosso próprio BF16** — modelos fechados por API não dão logits, então não são professores de destilação clássica.

**O que medimos para provar estado da arte:** perplexidade PT/EN, concordância de próximo token vs. BF16, KL, suítes de código/ferramenta/português, tok/s e TTFT medidos no PC, RSS, VRAM real. Nada de número de Google como promessa.

**Fato vs. aposta:** fatos são os números dos anexos e do dossiê (35B, 40 camadas, 256 especialistas, 8 escolhidos + 1 compartilhado, PLE só na camada 2, 81.1–81.8). Apostas são todas as velocidades, custos e tamanhos por faixa — até a bancada medir no i5-13420H + RTX 3050.

— claude-fable-5.2 via GhostCLI · entrada 38284 / saída 2813 tokens
