<!-- modelo: claude-sonnet-5-5 -->
# Riscos do PC — o nosso Qwen4-35B-A3B em 4 bits, motor próprio em Rust

## 1. O que fazer

O risco maior não é velocidade: é **não caber**. 56,8 B de parâmetros a 4 bits ≈ 28,4 GB de pesos, contra 23,7 GB de RAM e 6 GB de VRAM. Nenhum arquivo publicado cabe inteiro. A solução é tratar o modelo como três camadas, não como um bloco:

1. **Corpo denso + especialistas quentes** na RAM (e, via trava, um processo por vez, na RTX 3050).
2. **Tabela Engram/PLE (~20 B, ~10 GB a 4 bits)** no SSD NVMe, lida sob demanda só na camada 2, com cache das linhas mais usadas.
3. **Especialistas frios** no SSD, trazidos por fetch (~1 ms de PCIe cada).
O motor é Rust puro (sem AVX-512/AMX, só AVX2), com precisão mista por tensor: roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits. A busca automática de bits por parte (81.6) parte de tudo em 4 bits e devolve 8 bits só às partes frágeis, medindo após cada mudança. O planejador (81.4) decide o que vai para a placa antes de carregar, com folga de 512 MB e custo de trazer da RAM. O rascunho usa a cabeça MTP do próprio modelo (81.5: só reprovar se a queda passar de 5 pontos ou da variação normal, em 20+ perguntas). O arquivo grava em provisório e troca em uma operação atômica (81.8). O gabarito em Rust (81.1) é a segunda referência ao lado do loopy, apontando a primeira camada que diverge.
## 2. De quem copiar

- **QUASAR-QAT** (Apache-2.0): destilação com o modelo original como professor, escolha do melhor "corte" por grupo de 128 pesos. Falta estender aos especialistas e roteador do MoE — é o nosso trabalho.
- **LiteRT do Google** (Apache 2.0, versão bb5f52c3): as contas de conferência do Qwen4 em `litert/vendors/nvidia/trtllm/*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc` (origem do 81.1); `compiler/moe_placement.h` (81.4); `litert_quantizer/.../auto_quant` (81.6); `benchmark/guard` (81.2); `nvguard.toml` (81.5); `persistent_weight_cache.cc` (81.8). Não usar o LiteRT direto: é C++, a casca Rust exige ferramentas C++ e não usa a placa NVIDIA no Windows.
- **SelfForge**: laço de treino com portões (60 tarefas + 240 de regressão, 189/240 vs 174/240). **SDS** e **AES** (artigos 2608.07935 e 2611.11901): treino on-policy com freio e corte de tokens de hesitação.
- **Candidato a vencer**: `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces`, CC-BY-4.0; GGUF sem Engram, via `--ple`; KV q8_0; **sem benchmarks no cartão**).

## 3. Número esperado e contra qual variante

Contra o candidato Fable-5: **nosso Qwen4 em 4 bits com avaliação publicada** — ele não tem nenhum benchmark no cartão, então qualquer número medido no PC real já o vence. Meta de qualidade: manter ≥93% da nota em matemática difícil após treino (SDS), metade dos tokens com nota igual ou maior (AES), e tok/s medido no i5-13420H + RTX 3050 6 GB (não em B200/H100). O QUASAR em 4 bits empata com o original no GPQA (81,8%) e em Qwen3-4B dá 41,0 vs 41,1 pontos — ou seja, em 4 bits a vantagem é pequena; o ganho real vem de 2–3 bits e da precisão mista. **Não prometo tok/s: ganho de velocidade só conta se a medição no PC confirmar.**
## 4. Principal risco

A tabela Engram no SSD: se a leitura de linhas sob demanda ficar lenta demais, o modelo trava mesmo cabendo. Segundo risco: a placa de 6 GB com histórico de tela azul — por isso a trava de um processo por vez e a folga de 512 MB são obrigatórias, não opcionais.

## 5. Como provar na bancada

Critério que falharia se o trabalho estivesse errado: (a) 81.1 — cada peça bate com o gabarito dentro do erro máximo definido antes de programar, e um erro posto de propósito é apontado na camada certa; (b) 81.2 — uma compressão exagerada de propósito é reprovada pelo alarme palavra por palavra; (c) 81.3 — a mesma pergunta em duas conversas seguidas dá a mesma resposta; (d) 81.4 — nenhum plano simulado invade a folga e o uso real fica no máximo 10% diferente do previsto; (e) 81.8 — interromper a gravação em vários pontos sempre deixa um arquivo inteiro. Se qualquer um falhar, o motor está errado, não o teste.

## 6. O que roda em cada faixa

- **(A) 8 GB de RAM, sem placa:** só o backbone sem PLE, com especialistas em SSD e KV curto. Sem tabela Engram carregada; qualidade menor, mas roda.
- **(B) 16 GB sem placa ou placa pequena:** backbone + PLE no SSD, especialistas quentes em RAM. É o limite do Q3_K_M (21,3 GB) — ainda apertado; usar 81.6 para caber.
- **(C) 24 GB + placa de 6 GB (o PC do usuário):** o alvo. Corpo + especialistas quentes em RAM, PLE no SSD, placa só via trava, um processo por vez, folga de 512 MB.
- **(D) 32–64 GB, placa de 12–24 GB:** tudo em RAM/VRAM, sem SSD no caminho crítico; é onde os números publicados (21–32 tok/s) fazem sentido.
## Professores GhostCLI e estado da arte

- **Opus 5.6 / 5.5**: juiz principal e revisor de código — avalia traços, corrige erros, decide promoção de checkpoints.
- **Fable 5.2**: gerador de dados e revisor de estilo — traços de código, explicações em português.
- **Sonnet 5.5**: juiz rápido e avaliador de regressão — triagem de traços, detecção de regressão, medição de velocidade.
- **GPT-6 Astra**: professor de raciocínio e matemática — problemas difíceis, soluções passo a passo, verificação de lógica.- **Nemotron 3.5 Super 120B**: juiz de larga escala — avaliação em lote, comparação de variantes.

Medimos para provar estado da arte: KLD/PPL por camada (não só final), aceitação do rascunho (81.5), tok/s no PC real, pico de RAM ≤ 23,7 GB e VRAM ≤ 6 GB com folga, estabilidade (100 edições sem arquivo corrompido, 24/24 testes de stop/loop, zero tela azul em sessão longa), e portões de qualidade (60 tarefas + 240 de regressão).## Como fazemos melhor que o banyohavlusu23

Nossos próprios traços via GhostCLI (não só `fable-5-coding-and-debugging-traces`); vários professores (não só Fable 5); português como portão (não só inglês); mais tensores treinados (ele treinou só atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados — nós treinamos também roteadores e tabela Engram); avaliação publicada (ele não tem benchmarks no cartão).

## Discordâncias com o dossiê

1. **"4 bits é rápido"**: o dossiê tem razão — QUASAR mede 0,96× de speedup em 4 bits vs 8 bits em matrizes pequenas; o Q4 não é mais rápido que o Q8 em CPU. Concordo: quantização compra tamanho, não velocidade.
2. **"Cabe em 23,7 GB"**: a aritmética (28,4 GB > 23,7 GB) vence os cartões que dizem que cabe. O que cabe é só o backbone sem PLE.
3. **"A GPU resolve"**: não. A placa é recurso de um processo por vez, com histórico de tela azul. O caminho real é WSL2 ou Rust puro, não vLLM/SGLang.4. **"O melhor medido é o LookAtMyQuant"**: ele é um modelo de 27B, não o Qwen4. Não é comparação válida para o nosso alvo.
— claude-sonnet-5-5 via GhostCLI

— claude-sonnet-5-5 via GhostCLI · entrada 10184 / saída 2080 tokens
