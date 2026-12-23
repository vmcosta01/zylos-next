# ATA — Tema: laço de camadas (LoopRes)

## 1. DECISÃO e motivo

**Decisão: o laço de camadas entra como treino, não como truque de inferência — e só liga na inferência se a medição no PC do usuário confirmar ganho.**

Motivo: o LoopRes é um método de treino (prelude 1×, core em loop, coda lê o último passo, chaves treináveis por saída de loop e janela W). O único ganho medido é **+29,1% sobre SFT no Qwen3-1.7B-Base a 2× de compute** — modelo pequeno, sem MoE de 256 especialistas, sem hardware nomeado. Não é promessa para o nosso Qwen4-35B-A3B. O que já existe no modelo e é medido é a cabeça MTP de 1 camada: **83% de aceitação, 3,46 tokens por passo** (dado do QUASAR). O laço só entra depois do MTP, e só nas camadas onde a medição provar que compensa. A regra de ouro vale para tudo: **ganho de velocidade só conta se a medição no PC confirmar; números de outros modelos são ponto de partida, não promessa.**

**O alvo é o nosso próprio Qwen4-35B-A3B em 4 bits, motor e modelo.** A ordem das quatro etapas do plano de 19/12 se mantém: **A** comprimir (QUASAR estendido ao MoE), **B** ensinar (SDS), **C** pensar menos (AES), **D** melhorar sozinho (SelfForge). O laço de camadas é a segunda rodada de treino da Etapa D, não um atalho.## 2. De quem copiamos e licença

- **LoopRes** — ideia apenas: prelude/core/coda, chaves treináveis, janela W. O pacote não traz licença declarada, nem `configs/`, `data/` nem `LICENSE`. **Não copiar código; reimplementar a partir da descrição.** Sem licença, não há "copiar" — há reimplementar.
- **QUASAR-QAT** — Apache-2.0. Compressor por grupo de 128 pesos, 15 opções de corte, peso aos números mais sensíveis. O código atual só cobre atenção e MLP densos; especialistas e roteador precisam ser estendidos por nós.
- **SDS** (arXiv 2608.07935) e **AES** (arXiv 2611.11901) — base do Swift-Qwen4. SDS: professor vê a resposta certa, aluno gera sozinho (on-policy) com freio de volta. AES: reforço que premia respostas curtas e desestimula só palavras de hesitação depois da régua.
- **Swift-Qwen4** — Apache-2.0, gated. Padrão de qualidade: Terminal-Bench 2.1 **70,1% → ~77,1%** com **~48% menos tokens**; MMLU-Pro 84,9 → 84,5.
- **SelfForge** — sem licença declarada no material. Laço noturno com portões: 60 tarefas + 240 de regressão. Gen-3.2: 189/240 contra 174/240 do original, zero regressões. Adaptador LoRA rank 64 (889 MB). **Não copiar a base "sem travas" da geração 4.**
- **LiteRT do Google** — Apache-2.0, commit bb5f52c3. **Não entra dentro do zylos** (é C++; a casca Rust baixa o programa pronto e não usa a RTX pelo caminho da NVIDIA no Windows). Serve como referência para a fase F81: gabarito de conferência, alarme, planejador, regra de aceitação, busca de bits, agrupamento por especialista e arquivo atômico.
- **Candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` — Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram (vai a parte via `--ple`); KV q8_0; **sem benchmarks no cartão**. Entra no top-5 da bancada como baseline a bater, não como vencedor.

## 3. Número-alvo e contra qual variante

**Alvo: bater o candidato prioritário com avaliação publicada** — GPQA-Diamond (thinking off, ordem original), Terminal-Bench 2.1 e MMLU-Pro, com corpus dourado em português e 240 tarefas de regressão. O candidato não publicou nenhum benchmark; a nossa diferença mais barata e mais forte é publicar o cartão.

**Contra o Q4_K_M publicado (GPQA 81,8%)** e contra o Swift-Qwen4 (Terminal-Bench 70,1% → ~77,1%, ~48% menos tokens). O +29,1% do LoopRes é teto de referência do Qwen3-1.7B, **não meta** para o nosso 35B. O ganho real do laço no nosso PC é **desconhecido** — é o que a bancada decide.

**Como fazemos melhor que o candidato:** nossos próprios traços via GhostCLI (vários professores, não um só); dados em português (o candidato usou dataset inglês de um professor); mais tensores treinados (ele treinou atenção + GatedDeltaNet + especialista compartilhado; nós treinamos também roteadores e especialistas, com roteadores destravados); avaliação publicada.
## 4. DIVERGÊNCIAS
**Três propostas vieram com revisão independente e veredito ERRO_GRAVE** (Nemotron 3.5 Super VL 120B, Qwen4-35B-A3B e Laguna XS 2.1). Nestas três, nenhum fato ou número refutado pela revisão foi usado como base — metas e opiniões delas valem como opinião. As outras três (Sonnet 5.5, Opus 5.6, GPT-6 Astra) não tinham revisão.
- **Onde o laço entra:** o Qwen4-35B-A3B (proposta revisada) propôs laço só nas 30 camadas recorrentes Gated DeltaNet, nunca nas 10 de atenção. O Sonnet 5.5 propôs o contrário: só nas 10 de atenção esparsa, porque reprocessar estado nas 30 recorrentes é caro demais para a CPU. **A divergência muda algo:** sim — é a primeira decisão de implementação. A ata adota a versão do Sonnet (laço só nas 10 de atenção, com portão de medição), porque o custo de estado nas recorrentes é o risco maior; se a medição mostrar que as recorrentes compensam, o laço se estende.- **Faixa A (8 GB):** o Nemotron disse que o Qwen4 inteiro roda com Engram no SSD; o Qwen4-35B-A3B disse que não cabe (~17,5 GB de pesos + ~10 GB de Engram) e roda um descendente destilado nosso. **A divergência muda algo:** sim. Adotamos a versão do Qwen4-35B-A3B: em 8 GB o Qwen4-35B não cabe; roda um descendente destilado nosso (1,7–4 B), laço desligado, MTP desligado.
- **Faixa D:** o Nemotron disse que treino QAT/SDS/AES pode rodar localmente em LoRA; a revisão refutou — o treino é nuvem (8 GPUs H100 ou 4 grandes, 12–36 h, US$ 150–400). **A divergência muda algo:** sim. Em D, treino pesado continua na nuvem; localmente só inferência e afinagem leve.
- **LoopRes como "professor":** o Laguna XS 2.1 chamou o LoopRes de professor. **Não muda nada:** é metáfora; o LoopRes é método de treino, não professor. A ata usa "professor" só para os modelos da GhostCLI.
- **Números inventados descartados:** o Laguna XS 2.1 atribuiu ao LoopRes o artigo 2607.14427 (que é de loop de profundidade recorrente), prometeu +15–20% no Qwen4 e ~2× na CPU, e ligou o laço em todas as faixas. **Não muda nada** — a ata não usa nenhum desses números; o ganho do laço é desconhecido até medir.

## 5. O que fica para TESTE na bancada antes de decidir de vez

A fase F81 "Motor que se confere sozinho" (8 itens, ~22 dias estimados, nada programado) é o portão. Critérios de falha, todos medidos no PC do usuário:- **81.1 — Gabarito do Qwen4 em Rust** (segunda referência de paridade ao lado do loopy): cada peça bate com o motor rápido dentro do erro máximo pré-definido (o Google usa 0,001 nas contas de precisão normal); um erro posto de propósito é apontado na camada certa. **Sem gabarito, o laço não entra.**
- **81.2 — Alarme palavra por palavra:** comparar a lista das 32 próximas palavras mais prováveis antes e depois de cada mudança. Reprova se a lista muda além do limite, se o texto se separa antes da 8ª palavra, se entra em repetição, se a velocidade cai mais de 7% ou se a memória cresce mais de 256 MB.
- **81.3 — Conversa limpa:** a mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta. Se diferir, sobrou estado da primeira.
- **81.4 — Planejador do que vai para a placa:** nenhum plano simulado invade a folga de 512 MB; no PC, o uso real fica no máximo 10% diferente do previsto. Reforça 68.5 e 68.10.
- **81.5 — Regra justa para o rascunho:** só reprova se a queda passar de 5 pontos ou da variação normal, o que for maior. Mínimo 3 perguntas, meta 20. Na CPU, o MTP já deu 86% de aceitação e mesmo assim deixou o modelo mais lento — o que decide ligar ou não é a velocidade.
- **81.6 — Busca automática de bits por parte:** começa tudo em 4 bits e devolve 8 bits só às partes mais frágeis, medindo após cada mudança. Critério: muda as respostas menos que o 4 bits por igual, com o arquivo no máximo 10% maior. Reforça 68.3.
- **81.7 — Leitura mais rápida:** leitura de 8 mil palavras fica pelo menos 15% mais rápida no PC, com as mesmas respostas; senão, o item é descartado. Hoje: 31–46 palavras/s na CPU e 4,9 minutos até a primeira palavra numa conversa de 8 mil.
- **81.8 — Arquivo que não se estraga:** grava num provisório e troca numa operação só; interromper a gravação em vários pontos sempre deixa um arquivo inteiro e utilizável. Reforça 68.4.**Teste decisivo do laço:** mesmo peso, mesmos dados, mesma semente, laço desligado vs. ligado, ≥20 prompts por tarefa. Se o professor com laço não passar do aluno de passada única por mais que a variação normal de 81.5, **o laço está morto e sai do plano**. Laço quebrado de propósito (janela W=0, chaves congeladas) tem que reproduzir exatamente a passada única.

## 6. O que roda em cada faixa de máquina

- **(A) 8 GB de RAM, sem placa:** Qwen4-35B **não cabe**. Roda um descendente destilado nosso (1,7–4 B), laço desligado, MTP desligado. A tabela Engram (~20,5 B, ~10 GB a 4 bits) fica no SSD, só na camada 2.
- **(B) 16 GB, sem placa ou placa pequena:** Qwen4 em 4 bits com Engram no SSD sob demanda (cache das linhas mais usadas), MTP ligado só se a medição confirmar ganho, laço desligado por padrão. Lento.
- **(C) 24 GB + placa de 6 GB (o PC do usuário):** o alvo. Motor Rust em Windows 11; QUASAR 4 bits (especialistas em 4 bits, roteador/atenção/compartilhado/embeddings em 8 bits, rotação Hadamard opcional); MTP como primeiro rascunhador; planejador 81.4 com folga de 512 MB; um processo por vez na RTX 3050; laço só se a bancada confirmar ganho; arquivo seguro 81.8 e busca de bits 81.6.
- **(D) 32–64 GB, placa de 12–24 GB:** modelo e Engram inteiros na RAM, laço ligado em tarefas difíceis, busca de bits 81.6 completa, treino de novos LoRA. Treino pesado continua na nuvem.

## 7. Riscos no PC do usuário

- **Tela azul da RTX 3050:** a placa já causou tela azul; só pode ser usada por uma trava, um processo por vez. O planejador 81.4 deixa folga de 512 MB e o motor confere o uso real depois de carregar.
- **Engram no SSD:** ~10 GB a 4 bits, lida sob demanda, só na camada 2. Se o cache falhar, o motor trava — é hipótese, não medição.
- **Laço custa velocidade:** no adapter em loop medido, −46…−49% de thinking tokens, mas ~1,8× mais lento em matemática e −24% tok/s a T=2. Sem medição, o laço piora o PC.
- **Português:** destilação só com dados em inglês pode piorar o português. O corpus dourado em português (68.1) entra como portão.
- **Nenhum método foi publicado num MoE de 35B** com 256 especialistas, exceto o Swift (sem receita completa) e o SelfForge (sem números de custo). Custos de nuvem são estimativas; uma rodada pequena vem primeiro.
- **Fato medido vs. aposta:** medido — 83% de aceitação do MTP, 3,46 tokens/passo, 70,1% → ~77,1% do Swift, 84,9 → 84,5 no MMLU-Pro, 189/240 vs 174/240 do SelfForge, 31–46 palavras/s na CPU, 4,9 min até a primeira palavra em 8 mil. Aposta — que o laço ajude no nosso MoE, que a Engram no SSD não trave, que a busca de bits 81.6 ganhe, que o treino caiba no orçamento. Tudo o que é aposta passa pela bancada antes de virar decisão.

## Professores GhostCLI e prova de estado da arte

- **Fable 5.2-Flash:** gera dados — traços de codificação/debugging em português, sobre o zylos (o candidato usou dataset inglês de um só professor). Fez a leitura em massa (7 lotes) e a classificação.- **Opus 5.5:** julga e revisa — revisão crítica (8 apontamentos, todos tratados), juiz de qualidade, define os portões.
- **Sonnet 5.5:** traços longos/agênticos em pedaços (deu HTTP 524 com entrada grande).
- **GPT-6 Astra:** segundo juiz, desempate, traços de matemática; entrada menor quando Fable/Opus falham por HTTP 524.

**Regra:** todo exemplo de treino precisa de dois professores concordando; divergência vai para log público.

**O que medimos para provar estado da arte:** GPQA-Diamond (thinking off, ordem original), Terminal-Bench 2.1, MMLU-Pro, corpus dourado em português (60 tarefas + 240 de regressão), taxa de aceitação do MTP, tokens por passo, latência no PC e estabilidade (sem tela azul). **Só chamamos de estado da arte se vencermos o candidato e o Q4_K_M em ≥3 dos 4, sem regressão no corpus dourado, e publicarmos o cartão com benchmarks** — o candidato não publicou nenhum.

— claude-fable-5.2 via GhostCLI · entrada 27091 / saída 3672 tokens
