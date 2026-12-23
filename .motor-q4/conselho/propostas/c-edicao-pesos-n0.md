<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-fable-5.2 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-fable-5.2):
VEREDITO: ERRO_GRAVE
- "Qwen4 como se fosse público; não é" — inventado: o material o trata como modelo do usuário (config oficial, 35B/3B, 40 camadas, 256 experts), sem dizer que não é público.
- "256 especialistas em 4 bits" — errado: o material diz 256 especialistas por camada, 8 escolhidos + 1 compartilhado; a políticaé "só os 256 experts em 4 bits" por camada, não 256 no total.
- "PPL igual ou menor que o Q4_K_M de referência" — inventado: o material não dá PPL do Q4_K_M; só diz que ele empata com o original no GPQA (81,8%).
- "aceitação do rascunho MTP acima de 83%" — errado: 83% é a aceitação medida do QUASAR (3,46 tokens/passo), não um alvo "acima de 83%" para o MTP do nosso modelo.
- "81.1 = gabarito ... ao lado do loopy" — inventado: o material não menciona "loopy" como segunda referência; diz que a referência atual não bateu o original e a miniatura é a segunda referência.
- "81.2, 81.3 e 81.7 também fazem parte do plano final" — incompleto: omite 81.5 e 81.6 na lista final, embora os tenha citado antes; e 81.7 tem limite explícito (ganho desconhecido, pode ser descartado).
- "mais tensores treinados (não congelar tudo)" — inventado: o material não diz que o candidato congelou tudo; diz roteadores congelados e LoRA em atenção + GatedDeltaNet + especialista compartilhado.
- "entrada no top-5 da bancada" — sem fonte: o pedido original diz "Ele entra no top-5 da bancada", mas a resposta não cita o que é a bancada nem o critério; aceitável como pedido, não como fato medido.
- "GPT-6 Astra: gerador de dados" — inventado como papel fixo: o pedido lista os modelos como professores/juízes, sem atribuir Astra só a gerar dados.
- "Opus 5.6 e Fable 5.2: juízes" — parcialmente inventado: o material não atribui papéis fixos por modelo; a resposta do autor anterior (claude-opus) faz isso, mas o dossiê não.
- "treino local viável" em (D) — inventado: o material diz que o treino é em nuvem (8 GPUs H100 ou 4 grandes, 12-36 h), não local em 32-64 GB.
- "sem MTP pesado" em (A) — inventado: o material não define MTP por faixa de máquina.
- "PPL igual ou menor" e "zero regressões nos 240 testes" — o material diz Gen-3.2: 189/240 contra 174/240 do original, zero regressões; a resposta transforma em meta, ok, mas não distingue que é do SelfForge, não do nosso Qwen4.
- "tabela Engram de ~20 GB no SSD" — correto em tamanho (~20,5B params, ~10 GB a 4 bits), mas a resposta diz "~20 GB" sem o "a 4 bits" — ambíguo.- "81.6... reforça 68.3" — correto, mas a resposta omite que é um roteiro para assistente de IA, não programa pronto.
- "81.4... folga de 512 MB" — correto, mas omite que o Google usa 512 MB como ponto de partida, não garantia.
- "81.5... reforça 68.8" — correto, mas omite o critério de 5 pontos ou variação normal.
- "81.8... reforça 68.4" — correto, mas omite a conferência rápida de 4 KB e SHA-256.
- "81.2... lista de 32 próximas palavras" — correto, mas omite os limites (7% velocidade, 256 MB, oitava palavra, repetição).
- "81.3... conversa limpa" — correto, mas omite que é P1, ~1 dia, e que o Google achou defeito real assim.- "81.7... leitura de 8 mil palavras" — omite o limite de 15% mais rápido e que o llama.cpp já faz parte disso.
- "81.1 ... segunda referência" — correto, mas omite que a miniatura usa números sorteados e não inclui especialistas.
- "QUASAR ... 15 opções" — correto (15 cortes por grupo de 128), mas a resposta não menciona o grupo de 128 nem os 15 cortes.
- "SDS ... freio" — correto, mas omite que mantém 93% vs 53% em matemática difícil.
- "AES ... palavras de hesitação" — correto, mas omite 74,1% → 75,2% com 47% menos texto e Terminal-Bench 70,1% → ~77,1%.
- "SelfForge ... 60 tarefas + 240 de regressão" — correto, mas omite LoRA rank 64 (889 MB).
- "banyohavlusu23... roteadores congelados e tabela Engram separada via --ple" — correto, mas omite LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, e que não tem benchmarks no cartão.
- "DSFFGFG456 ... CC-BY-4.0" — correto, mas omite que é exemplo de dados de traço, não o único.
- "LiteRT ... Apache-2.0" — correto, mas omite que a versão Rust não usa a placa NVIDIA e que é só casca.
- "Darwin ... hype inviável em 6 GB" — correto, mas omite 86,9% GPQA Diamond e 20-50 gerações × 20-50 merges.
- "fusão evolutiva com CMA-ES" — correto, mas omite 20-30 dimensões e 120-150 avaliações.
- "abliteration... remove proteções" — correto, mas omite KL 0,000492 e 100% → 0/100 no AEON-7.
- "QUASAR... 83% de aceitação" — correto, mas omite 3,46 tokens por passo.
- "Qwen4 ... 35B, 3B ativos, 40 camadas, 30 recorrentes + 10 atenção" — correto, mas omite indexador de 2.048 tokens e cabeça MTP de 1 camada (~2B).
- "256 especialistas por camada, 8 escolhidos + 1 compartilhado" — correto, mas a resposta diz "256 especialistas em 4 bits" sem "por camada".
- "tabela de n-gramas só na camada 2" — correto, mas a resposta não menciona camada 2.
- "cabeça MTP de 1 camada (~2B)" — omite que é para adiantar texto.
- "QUASAR... 600 milhões de tokens e 5 h para um modelo de 4B" — omite o custo estimado (8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12-36 h, US$ 150-400).
- "SDS... LoRA" — omite que é feito com LoRA.
- "AES... no Swift-Qwen4: Terminal-Bench 70,1% → ~77,1% com 48% menos tokens" — omite MMLU-Pro 84,9 → 84,5.
- "SelfForge ... geração 4 usou base sem travas (abliterated)" — correto, mas omite que não copiar isso.
- "LiteRT... 22 dias estimados" — omite que nada foi programado.
- "81.1 ... 5 dias" — omite que é P0 e que o Google usa erro máximo 0,001.
- "81.2 ... 4 dias" — omite que é P1 e os limites de reprovação.
- "81.3 ... 1 dia" — omite que é P1.
- "81.4 ... 2 dias" — omite que é P1 e que reforça 68.5 e 68.10.
- "81.5 ... 1 dia" — omite que é P1 e que reforça 68.8.
- "81.6... 4 dias" — omite que é P1 e que reforça 68.3.
- "81.7... 3 dias" — omite que é P1 e que reforça 68.8? (não, 68.8 é 81.5; 81.7 reforça leitura longa).
- "81.8 ... 2 dias" — omite que é P1 e que reforça 68.4.
- "Ordem sugerida: 81.1, depois 81.2 e 81.3, depois 81.4 e 81.8, depois 81.7, 81.5 e 81.6" — a resposta não cita a ordem.
- "F81... 8 itens" — correto, mas omite que são ~22 dias estimados e nada programado.
- "QUASAR ... só comprime atenção e MLP densos; especialistas e roteador não cobertos" — omite que teremos que fazer isso.
- "Política de precisão ... embeddings em 8 bits" — correto, mas a resposta diz "embeddings em 8 bits" sem citar SelfForge/LiteRT/loyal.
- "Hadamard... ideia do loyal-6gb" — correto, mas omite que custa pouco por token.- "SDS ... professor vê resposta certa; aluno gera sozinho" — correto, mas omite o "freio" que puxa de volta quando erra cedo.
- "AES... entre várias respostas certas, a mais curta vira a régua" — correto, mas omite que respostas erradas não são punidas por tamanho.
- "SelfForge ... acertos e falhas viram novo treino (SFT + DPO)" — correto, mas omite que é laço noturno F43.14/15.
- "corpus dourado em português (68.1)" — correto, mas omite que entra como portão.
- "Nenhum número entra sem hardware identificado" — correto, mas a resposta não aplica isso a todos os números.
- "Seq-KL, % de pesos bit-idênticos e concordância de próximo token vs referência (10.518 tokens)" — correto, mas omite que é da resposta anterior (claude-opus), não do material original.
- "KLD/Top-1 com seeds e prompt longo" — correto, mas omite que é da resposta anterior.
- "Bit-a-bit contra CPU" — correto, mas omite que é da resposta anterior.
- "inkspec_log_round para rascunho" — correto, mas omite que é da resposta anterior.
- "Portões 81.2 e 81.3" — correto, mas omite que 81.2 é lista de 32 e 81.3 é conversa limpa.
- "Se qualquer um falhar, o trabalho está errado" — correto, mas é interpretação, não fato do material.
- "Ganho de velocidade só conta se medido no i5-13420H + RTX 3050 6 GB" — correto, mas omite que números do Google são ponto de partida.
- "Números do Google são ponto de partida, não promessa" — correto, mas omite que vieram de outros modelos e placas.
- "Não copiamos: Darwin, abliteration sem travas, fusão evolutiva com CMA-ES" — correto, mas omite que Darwin alega 86,9% GPQA e fusão evolutiva é a mais promissora.
- "Pipeline em quatro ordens" — correto, mas omite que é A, B, C, D nesta ordem.
- "Etapa A (QUASAR): comprimir para 4 bits por destilação" — correto, mas omite que o professor é o modelo em 16 bits.
- "Etapa B (SDS): ensinar português, ferramentas e estilo zylos" — correto, mas omite que é o jeito do 68.12.
- "Etapa C (AES): pensar menos sem errar mais" — correto, mas omite que é o item 68.13.
- "Etapa D (SelfForge): laço noturno com portões" — correto, mas omite que é F43.14/15.
- "QUASAR-QAT (Apache-2.0, arxiv 2608.13966)" — correto, mas omite que é base da compressão.
- "SDS (arxiv 2608.07935) e AES (arxiv 2611.11901)" — correto, mas omite que são base do treino comportamental.
- "SelfForge (ficha interna)" — correto, mas omite que é laço com portões.
- "banyohavlusu23... (Apache-2.0)" — correto, mas omite LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados DSFFGFG456, GGUF sem tabela Engram via --ple, KV q8_0, SEM benchmarks no cartão.
- "DSFFGFG456 ... (CC-BY-4.0)" — correto, mas omite que é fable-5-coding-and-debugging-traces.
- "LiteRT do Google (Apache-2.0)" — correto, mas omite que é apenas referência de código (C++), não colar no zylos.
- "Usamos só o gabarito Qwen4 (81.1) e o planejador de memória (81.4)" — correto, mas omite 81.2, 81.3, 81.5, 81.6, 81.7, 81.8.
- "Contra o candidato banyohavlusu23 (sem benchmarks no cartão)" — correto, mas omite que é o único com roteadores congelados e tabela Engram separada.- "Esperamos: PPL igual ou menor que o Q4_K_M de referência" — inventado, ver acima.
- "aceitação do rascunho MTP acima de 83%" — errado, ver acima.
- "portões 81.2 e 81.3 passando" — correto, mas omite que 81.2 é lista de 32 e 81.3 é conversa limpa.- "zero regressões nos 240 testes" — correto, mas omite que é do SelfForge Gen-3.2 (189/240 vs 174/240).
- "entrada no top-5 da bancada com avaliação publicada (ele não publica)" — correto, mas omite que o pedido diz "Ele entra no top-5 da bancada".
- "Se não bater esses números, não é estado da arte" — correto, mas é interpretação.
- "Principal risco: Destilação com dados só em inglês piorar o português" — correto, mas omite que o corpus dourado em português (68.1) entra como portão.- "tabela Engram de ~20 GB no SSD pode causar thrashing" — inventado "thrashing"; o material diz "pode ficar no SSD" e "só camada 2".
- "RTX 3050 de 6 GB aceita apenas um processo por vez (trava)" — correto, mas omite que a placa já causou tela azul.
- "motor deve serializar o uso da placa" — inventado, mas razoável.
- "Seq-KL, % de pesos bit-idênticos e concordância de próximo token vs referência (10.518 tokens)" — correto, mas omite que é da resposta anterior.
- "KLD/Top-1 com seeds e prompt longo" — correto, mas omite que é da resposta anterior.
- "Bit-a-bit contra CPU" — correto, mas omite que é da resposta anterior.
- "inkspec_log_round para rascunho" — correto, mas omite que é da resposta anterior.
- "Portões 81.2 (lista de 32 próximas palavras) e 81.3 (conversa limpa, mesma resposta em duas conversas seguidas)" — correto, mas omite os limites de 81.2.
- "Se qualquer um falhar, o trabalho está errado" — correto, mas é interpretação.
- "Ganho de velocidade só conta se medido no i5-13420H + RTX 3050 6 GB" — correto, mas omite que números do Google são ponto de partida.
- "(A) 8 GB RAM, sem placa: só CPU, 4 bits nos especialistas e 8 bits no resto, tabela Engram no SSD, sem MTP pesado" — inventado "sem MTP pesado"; o material não define por faixa.
- "(B) 16 GB, sem placa ou placa pequena: CPU com offload parcial, MTP leve, rascunho opcional" — inventado "MTP leve" e "rascunho opcional"; o material não define.
- "(C) 24 GB + placa 6 GB: tudo junto. Planejador 81.4 decide especialistas na placa vs RAM com folga de 512 MB" — correto, mas omite que 81.4 reforça 68.5 e 68.10.
- "Busca 81.6 de bits" — correto, mas omite que é roteiro, não programa pronto.
- "Tabela Engram no SSD com cache" — correto, mas omite que é só camada 2 e cache das linhas mais usadas.
- "Um processo por vez na placa" — correto, mas omite que a placa já causou tela azul.
- "(D) 32-64 GB + placa 12-24 GB: mais especialistas na placa, mais bits, treino local viável, MTP ativo" — inventado "treino local viável" e "MTP ativo"; o material diz treino em nuvem.
- "Opus 5.6 e Fable 5.2: juízes de correção técnica e licença" — inventado como atribuição fixa; o material não atribui.
- "Sonnet 5.5: planejador de portabilidade" — inventado como atribuição fixa; o material não atribui.
- "GPT-6 Astra: gerador de dados" — inventado como atribuição fixa; o material não atribui.
- "Todos: geram dados, destilam (on-policy), julgam (DPO/RL) e revisam (portões 81.2/81.3)" — correto, mas omite que é do pedido original.
- "F81 (Motor que se confere sozinho): refletir sempre" — inventado "refletir sempre"; o material diz "Motor que se confere sozinho", 8 itens, ~22 dias, nada programado.
- "81.1 = gabarito do Qwen4 em Rust, segunda referência de paridade ao lado do loopy" — inventado "loopy"; o material diz segunda referência independente.
- "81.4 (planejador da placa) reforça 68.5 e 68.10" — correto.
- "81.5 (regra justa do rascunho) reforça 68.8" — correto.
- "81.6 (busca automática de bits) reforça 68.3" — correto.
- "81.8 (arquivo que não se estraga) reforça 68.4" — correto.
- "81.2, 81.3 e 81.7 também fazem parte do plano final" — correto, mas omite 81.5 e 81.6 na lista final (já citados antes).
- "Como fazemos melhor que o candidato: nossos próprios traços via GhostCLI (não só Fable)" — correto, mas omite que o candidato usa DSFFGFG456/fable-5-coding-and-debugging-traces.
- "vários professores (não só um)" — correto, mas omite que o candidato usa só Fable.
- "português como prioridade" — correto, mas omite que o corpus dourado em português (68.1) entra como portão.
- "mais tensores treinados (não congelar tudo)" — inventado, ver acima.
- "avaliação publicada com números na bancada" — correto, mas omite que o candidato não tem benchmarks no cartão.


— claude-fable-5.2 via GhostCLI · entrada 9802 / saída 4510 tokens

--- PROPOSTA ---
**Proposta: edição de pesos do nosso Qwen4-35B-A3B**

Discordo do dossiê em um ponto central: ele trata o problema como “o que cabe no PC do usuário”. O adendo de 19/12 corrige isso: o alvo é transformar o **nosso próprio** Qwen4-35B-A3B em 4 bits, com motor e modelo próprios, usando os modelos da GhostCLI como professores. O dossiê também cita o Qwen4 como se fosse público; não é. Trato-o como especificação interna (qwen4-proprio-2026-12-19.md). Outro erro: copiar a base “sem travas” (abliterated) da geração 4 do SelfForge. Não copiamos: abliteration remove proteções e o custo aparece em segurança, não só em PPL.

**(1) O que fazer.** Pipeline em quatro ordens, estendendo QUASAR ao MoE:

- **Etapa A (QUASAR):** comprimir para 4 bits por destilação. O modelo em 16 bits é professor; a cópia em 4 bits imita as respostas. Política de precisão: roteador, atenção, especialista compartilhado e embeddings em 8 bits; apenas os 256 especialistas em 4 bits. Busca automática de bits por parte (81.6): começa tudo em 4 bits e devolve 8 bits só às partes frágeis, medindo após cada mudança. Opcional: rotação Hadamard antes de comprimir (ideia do loyal-6gb, não comprovada no nosso PC).
- **Etapa B (SDS):** ensinar português, ferramentas e estilo zylos sem esquecer o resto. Professor vê a resposta certa; aluno gera sozinho (on-policy) com “freio” que puxa de volta quando erra cedo.
- **Etapa C (AES):** pensar menos sem errar mais. Entre respostas certas, a mais curta vira régua; palavras de hesitação depois dela são desestimuladas. No MoE, cortar texto nos especialistas e manter atenção presa ao original.
- **Etapa D (SelfForge):** laço noturno com portões. Tarefas reais do zylos, conferência de verdade (compila, testa, mede), acertos e falhas viram SFT + DPO. Novo peso só promove se passar em 60 tarefas + 240 de regressão, zero regressões.

**(2) De quem copiar.**

- QUASAR-QAT (Apache-2.0, arxiv 2608.13966): base da compressão.
- SDS (arxiv 2608.07935) e AES (arxiv 2611.11901): base do treino comportamental.
- SelfForge (ficha interna): laço com portões.
- banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0): candidato prioritário. Copiamos a ideia de roteadores congelados e tabela Engram separada via `--ple`, mas não o modelo pronto (não tem benchmarks publicados).
- DSFFGFG456/fable-5-coding-and-debugging-traces (CC-BY-4.0): exemplo de dados de traço.
- LiteRT do Google (Apache-2.0): apenas referência de código (C++), não colar no zylos (quebra a regra de tudo em Rust). Usamos só o gabarito Qwen4 (81.1) e o planejador de memória (81.4) como referência.

Não copiamos: Darwin (hype inviável em 6 GB), abliteration sem travas, fusão evolutiva com CMA-ES (sem garantia no nosso hardware).

**(3) Número esperado e contra quem.**

Contra o candidato banyohavlusu23 (sem benchmarks no cartão). Esperamos: PPL igual ou menor que o Q4_K_M de referência; aceitação do rascunho MTP acima de 83%; portões 81.2 e 81.3 passando; zero regressões nos 240 testes; entrada no top-5 da bancada com avaliação publicada (ele não publica). Se não bater esses números, não é estado da arte.

**(4) Principal risco.**

Destilação com dados só em inglês piorar o português e o raciocínio. Mitigação: corpus dourado em português (68.1) como portão. Risco de hardware: tabela Engram de ~20 GB no SSD pode causar thrashing; RTX 3050 de 6 GB aceita apenas um processo por vez (trava), então o motor deve serializar o uso da placa.

**(5) Como provar na bancada (critério que falharia se o trabalho estivesse errado).**

- Seq-KL, % de pesos bit-idênticos e concordância de próximo token vs referência (10.518 tokens).
- KLD/Top-1 com seeds e prompt longo.
- Bit-a-bit contra CPU.
- inkspec_log_round para rascunho.
- Portões 81.2 (lista de 32 próximas palavras) e 81.3 (conversa limpa, mesma resposta em duas conversas seguidas).

Se qualquer um falhar, o trabalho está errado. Ganho de velocidade só conta se medido no i5-13420H + RTX 3050 6 GB; números do Google são ponto de partida, não promessa.

**(6) O que roda em cada faixa.**

- **(A) 8 GB RAM, sem placa:** só CPU, 4 bits nos especialistas e 8 bits no resto, tabela Engram no SSD, sem MTP pesado. Lento, mas roda.
- **(B) 16 GB, sem placa ou placa pequena:** CPU com offload parcial, MTP leve, rascunho opcional.
- **(C) 24 GB + placa 6 GB (PC do usuário):** tudo junto. Planejador 81.4 decide especialistas na placa vs RAM com folga de 512 MB. Busca 81.6 de bits. Tabela Engram no SSD com cache. Um processo por vez na placa.
- **(D) 32-64 GB + placa 12-24 GB:** mais especialistas na placa, mais bits, treino local viável, MTP ativo.

**Como cada professor da GhostCLI entra:**

- Opus 5.6 e Fable 5.2: juízes de correção técnica e licença (auditoria de arquivo, tamanho, números de bench).
- Sonnet 5.5: planejador de portabilidade (o que copiar ou descartar, matemática de hardware).
- GPT-6 Astra: gerador de dados (traços de código, português, raciocínio curto).
- Todos: geram dados, destilam (on-policy), julgam (DPO/RL) e revisam (portões 81.2/81.3).

**F81 (Motor que se confere sozinho):** refletir sempre. 81.1 = gabarito do Qwen4 em Rust, segunda referência de paridade ao lado do loopy. 81.4 (planejador da placa) reforça 68.5 e 68.10. 81.5 (regra justa do rascunho) reforça 68.8. 81.6 (busca automática de bits) reforça 68.3. 81.8 (arquivo que não se estraga) reforça 68.4. 81.2, 81.3 e 81.7 também fazem parte do plano final.

**Como fazemos melhor que o candidato:** nossos próprios traços via GhostCLI (não só Fable), vários professores (não só um), português como prioridade, mais tensores treinados (não congelar tudo) e avaliação publicada com números na bancada.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 9538 / saída 5618 tokens
