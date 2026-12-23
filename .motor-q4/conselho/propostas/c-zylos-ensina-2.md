<!-- modelo: claude-sonnet-5-5 -->
# zylos-ensina — o nosso Qwen4 em 4 bits, motor e modelo

## 1. O que fazer

O alvo não é "um GGUF que cabe no PC". É o **nosso próprio Qwen4-35B-A3B em 4 bits**, motor e modelo, transformado com professores da GhostCLI. O PC do usuário (i5-13420H, 23,7 GB de RAM, RTX 3050 de 6 GB, SSD NVMe, Windows 11) é a bancada de prova, não o limite do projeto.
A transformação segue a ordem do documento de 19/12:

- **Etapa A — Comprimir (QUASAR).** O modelo em 16 bits é o professor; a cópia em 4 bits imita as respostas dele. Por grupo de 128 pesos, o compressor escolhe o melhor "corte" entre 15 opções, pesando mais os números sensíveis. O que falta no código deles e teremos que fazer: especialistas e roteador do MoE não estão cobertos. Política: roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits (ou menos). Opcional: rotação Hadamard antes de comprimir.
- **Etapa B — Ensinar sem esquecer (SDS).** O professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo sem ver a resposta, gerando sozinho. Aprende com o que ele mesmo escreveu (on-policy), com um "freio" que puxa de volta quando ele erra cedo. É o jeito de ensinar português, ferramentas e estilo do zylos sem quebrar o resto.
- **Etapa C — Pensar menos (AES).** Treino por reforço: entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua são desestimuladas. Respostas erradas não são punidas por tamanho. Numa CPU, metade dos tokens é quase o dobro de velocidade.
- **Etapa D — Melhorar sozinho, com portões (SelfForge).** O modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Atenção: a geração 4 deles usou uma base "sem travas" (abliterated); não copiar isso.

O motor precisa ter: tabela de n-gramas lida do SSD sob demanda (só camada 2), com cache das linhas mais usadas; estado das 30 camadas recorrentes salvo e restaurável (para o rascunho voltar atrás); atenção esparsa com indexador (orçamento de 2.048 tokens) nas 10 camadas de atenção; precisão mista por tensor (8 bits no que é sempre usado, 4 ou menos nos especialistas); ligar e desligar adaptadores LoRA por passada (SoloSpec, adaptadores do 68.12); e usar a cabeça MTP que já vem no modelo como primeiro rascunhador.
## 2. De quem copiar

- **QUASAR-QAT** (Apache-2.0) — Etapa A. Código e artigo 2608.13966.
- **SDS** (artigo 2608.07935) — Etapa B.
- **AES** (artigo 2611.11901) — Etapa C.
- **SelfForge** (DeepSeek, MIT) — Etapa D.
- **LiteRT do Google** (Apache 2.0, `bb5f52c3`) — não entra como motor (é C++; a versão Rust não usa a placa NVIDIA no Windows). Serve como gabarito: 81.1 é uma versão lenta em Rust das contas do Qwen4, com teste que aponta a primeira camada divergente. Origens: `litert/vendors/nvidia/trtllm/*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc`.
- **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0) — o candidato prioritário a vencer. LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces` (CC-BY-4.0); GGUF sem a tabela Engram (vai à parte via `--ple`); KV q8_0; **sem benchmarks no cartão**. Ele entra no top-5 da bancada. Fazemos melhor que ele com: nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados e avaliação publicada.

## 3. Número esperado e contra qual variante publicada

**Contra o candidato prioritário (banyohavlusu23):** ele não tem benchmark publicado, então o número esperado é o nosso, medido no PC: **≥ 15% mais rápido na leitura de 8 mil palavras** (81.7) e **≤ 10% de arquivo maior** que a receita de 4 bits por igual (81.6), com a lista de 32 próximas palavras dentro do limite do 81.2. Em qualidade: o nosso Qwen4 deve bater o dele em português e em tarefas de agente do zylos, porque ele treinou só em inglês e só em atenção + GatedDeltaNet + especialista compartilhado.

**Contra as variantes publicadas de referência:** QUASAR em 4 bits empata com métodos comuns (Qwen3-4B: 41,0 vs 41,1 pontos) e em 2–3 bits é grande; no Gemma-4 pequeno em GGUF 4 bits, metade do erro do QAT oficial do Google. SDS mantém 93% da nota em matemática difícil (treino comum: 53%). AES: metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). Swift-Qwen4: Terminal-Bench 70,1% → ~77,1% com 48% menos tokens, só o MMLU-Pro caiu (84,9 → 84,5). SelfForge gen-3.2: 189/240 contra 174/240 do original, zero regressões.

**O que medimos para provar que chegamos ao estado da arte:** prova por artefato (cada afirmação vem com artefato reproduzível no hardware-alvo: tokens/s com 6 GB de VRAM, pico de RAM, PPL/KLD); comparação pareada com IC (vitória só com holdout e braço de comparação pareado); juiz por evidência (`proof.mjs` prova cobertura de estados do `APP_FLOW.md`; `verificar-gate` barra fase sem gate verde); mordida (reverter a correção e exigir teste vermelho antes de aceitar o verde); sigilo (chave de auditoria gerada na primeira subida e guardada no `zylos-vault` AES-GCM).

## 4. Principal risco

**Nenhum método foi publicado num MoE de 35B com a receita completa.** O QUASAR só comprime atenção e MLP densos (especialistas e roteador não cobertos); o Swift-Qwen4 não publica a receita completa; o SelfForge não publica custos. Se a Etapa A falhar nos especialistas, o resto da receita fica sem base. Segundo risco: a destilação pode piorar o português se os dados forem só em inglês — o corpus dourado em português (68.1) entra como portão. Terceiro: a tabela Engram de ~20,5B parâmetros (~10 GB a 4 bits) só é lida por poucas linhas por token; se o cache de linhas quentes não resolver a latência no SSD, o PC trava. Os custos de nuvem são estimativas (8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400) — precisam de uma rodada pequena primeiro.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)
A fase F81 "Motor que se confere sozinho" (8 itens, ~22 dias) é a bancada. Cada item tem um critério que falha se o trabalho estiver errado:
- **81.1** — Gabarito do Qwen4 em Rust, segunda referência de paridade ao lado do loopy. Cada peça bate com o gabarito dentro de erro máximo definido antes de programar (o Google usa 0,001); um erro posto de propósito é apontado na camada certa.
- **81.2** — Alarme de piora palavra por palavra: reprova quando a lista de 32 próximas palavras muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando a memória cresce mais de 256 MB. Duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada.
- **81.3** — Conversa limpa: mesma pergunta em duas conversas seguidas, sem fechar o programa; reprova se a segunda sair diferente.
- **81.4** — Planejador do que vai para a placa (reforça 68.5 e 68.10): nenhum plano simulado invade a folga de 512 MB; uso real no PC ≤ 10% diferente do previsto.
- **81.5** — Regra justa para o rascunho (reforça 68.8): só reprova se a queda passar de 5 pontos ou da variação normal; 20 perguntas repetidas na mesma versão não disparam alarme, e uma piora de 10 pontos posta de propósito dispara.
- **81.6** — Busca automática de bits por parte (reforça 68.3): a receita muda menos as respostas que a de 4 bits por igual, medida pelo 81.2, com arquivo no máximo 10% maior.- **81.7** — Ler textos longos mais rápido: leitura de 8 mil palavras ≥ 15% mais rápida no PC, com as mesmas respostas.- **81.8** — Arquivo do modelo que não se estraga (reforça 68.4): interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável.
Ordem: 81.1 primeiro (os outros dependem do cálculo estar certo); 81.2 e 81.3 como alarmes; 81.4 e 81.8 junto com a construção do motor (68.4 e 68.5); 81.7, 81.5 e 81.6 só continuam se a medição mostrar ganho. Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.
## 6. O que roda em cada faixa de máquina
- **(A) 8 GB de RAM sem placa:** o Qwen4 não cabe inteiro. Roda o motor com a tabela Engram no SSD e os especialistas em streaming, com o rascunho MTP desligado ou com 1 token. O que roda de verdade é o modelo de decisão e o rascunho rápido, não o Qwen4 completo.
- **(B) 16 GB sem placa ou placa pequena:** Qwen4 em 4 bits com especialistas em RAM e tabela no SSD, sem a placa ou com ela só para o tronco. Velocidade baixa (a leitura de 8 mil palavras fica entre 31 e 46 palavras/segundo na CPU), mas funcional.
- **(C) 24 GB + placa de 6 GB (o PC do usuário):** o alvo. Trunk na placa (com trava, um processo por vez, por causa da tela azul), tabela Engram em RAM/SSD, especialistas em RAM. O planejador 81.4 decide o que vai para a placa com folga de 512 MB. É aqui que os critérios 81.1–81.8 são medidos.
- **(D) Máquinas maiores (32–64 GB, placa de 12–24 GB):** o Qwen4 inteiro em RAM + placa, com a tabela Engram em cache quente e os especialistas em 4 bits. É onde a Etapa D (SelfForge) roda o laço noturno completo e onde a busca automática de bits (81.6) pode testar todas as combinações.

## Como cada professor entra

- **Opus 5.5** (GhostCLI) — gerar dados + julgar. Traços de código/depuração; juiz por evidência com `ground` obrigatório e refutação válida (C0).
- **Fable 5.2** (GhostCLI) — revisar + destilar. Revisão de PRs; destilação de estilo; juiz de segunda opinião (`zylos-panel`).
- **Sonnet 5.5** (GhostCLI) — gerar dados + revisar. Traços de agente; revisão de spec; juiz de qualidade.
- **GPT-6 Astra** (GhostCLI) — julgar + revisar. Juiz por evidência; revisão de plano; juiz de custo/qualidade.

Regras que os professores herdam: prova por artefato; nada simulado (mocks determinísticos servem só para desenvolver; os números de GPU do inferouter/vLLM são mock e não podem virar conclusão); revisão por outro modelo (juiz ≠ gerador, com agente-auditar isolado obrigatório); juiz por evidência; mordida; sigilo.
## Discordo do dossiê em dois pontos

1. **"O Qwen4 cabe no PC" vs. "o Qwen4 não cabe no PC".** O material de referência diz que o pack de 35B em 4 bits cabe em 23,7 GB de RAM via CPU/offload, devagar. Mas o orçamento real é 35,2 GB (UD-Q4_K_M) contra ~29,7 GB somando RAM+VRAM. **Parece certa a segunda**: o SSD é obrigatório, e o "cabe" só vale com streaming de experts por NVMe→PCIe. O dossiê acerta ao marcar isso como contradição, mas eu iria além: o teto de 7,5 GB "to prevent OS crashes" no harness Windows 11 com RTX 8 GB é o dado mais próximo de uma medição local, e é ele que deve guiar o planejador 81.4, não o número de 35,2 GB.

2. **"MTP rende" vs. "MTP não rende".** Um relatório diz que o MTP não rende no llama.cpp; outro diz que o bloco MTP do Qwen4 tem 83% de aceitação, 3,46 tokens por passo. **Parece certa a segunda para o nosso caso**: a cabeça MTP já vem no modelo, e o ganho depende de usar 2 draft tokens com cabeça MTP embutida, não de um drafter separado. O dossiê acerta, mas eu acrescento: na CPU, 86% das palavras do rascunho foram aproveitadas e mesmo assim ele deixou o modelo mais lento — por isso o que decide ligar ou não é a velocidade (81.5), não a aceitação.
---
*Fontes: docs/CONCEITOS-DESENVOLVIMENTO-IA.md v3.1.0, docs/PLANO-100.md, qwen4-proprio-2026-12-19.md, relatorio-litert-repo-2026-12-23.md, crates/zylos-agente/src/rastro.rs, crates/zylos-skills/src/trajectory.rs, crates/zylos-agente/src/trajetorias.rs. Nenhum número foi inventado; onde a fonte é [ALEGADO], o valor é alegação do autor, não medição independente.*

— claude-sonnet-5-5 via GhostCLI · entrada 17347 / saída 3459 tokens
