<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- "top-1 ≥ 94,76% (nível QUASAR)" e "bater o teto medido do Yanyun233 (top-1 até 98,61%)": o material não traz esses números para o Qwen4/QUASAR nem para o Yanyun233 — foram copiados de r-avaliacao-0, que os atribui sem fonte no material; o material só dá GPQA 81,8% para o Q4_K_M do QUASAR e nenhumKLD/top-1 para o Yanyun233.
- "KLD ≤ 0,01 (misto PLE-Q8)": o material não define esse alvo nem o Yanyun233 como PLE-Q8 com esse KLD; é invenção a partir de r-avaliacao-0.
- "Engram ~20,5 B na camada 2" e "~10 GB a 4 bits": o material diz ~20,5B e ~10 GB a 4 bits, mas a resposta afirma "tabela Engram ~20,5 B" como fato do Qwen4 sem marcar que é do documento de 19/12 — correto, mas a afirmação "Engmar maior residente" em (D) é erro de digitação e invenção: o material não prevê Engram residente em máquinas maiores.
- "treino local de partes (QUASAR/SDS/AES) viável" em (D): o material diz que treino é na nuvem (8 GPUs H100, 12–36 h, US$ 150–400) e que o motor é Rust; nada sobre treino local em 32–64 GB.
- "MTP desligado" em (A) e "MTP opcional" em (B): o material não define MTP por faixa; é extrapolação apresentada como plano.
- "roteador 8 bits" em (A): o material propõe roteador/atenção/compartilhado/embeddings em 8 bits, mas a resposta reduz a "roteador 8 bits" sem atenção/compartilhado/embeddings — incompleto, não errado.
- "juiz fixo (2609.33044)": o material cita 2609.33044 como "juiz fixo" apenas na lista de fontes de r-avaliacao-1, sem definição; a resposta usa como se fosse regra do plano.
- "retenção SDS (≥ 93% da nota em matemática difícil)": correto no material, mas a resposta não distingue que é do precedente, não meta do Qwen4.
- "compressão AES (−47% tokens sem queda de nota)": correto como precedente 7B (74,1% → 75,2% com 47% menos), mas a resposta omite que no Swift-Qwen4 foi 48% menos tokens e MMLU-Pro caiu 84,9 → 84,5.
- "gabarito Rust 81.1 como segunda referência de paridade ao lado do loopy": o material diz "segunda referência, independente da primeira" e "o projeto que não chegou a bater os resultados do original" — não nomeia "loopy" como a primeira referência; invenção de nome.
- "KLD vs BF16 (WikiText-2 + chat + held-out, 64 janelas × 512 tokens, logits fp32)": o material não traz esse protocolo; vem de r-avaliacao-0 (lookatmyquant) e foi generalizado sem fonte.
- "perplexidade ≤ 1,01× do BF16": o material não traz esse alvo; vem de r-avaliacao-0, sem fonte no material.
- "velocidade ≥ 15% mais rápido que o baseline sem rascunho": o material (81.7) exige leitura de 8 mil palavras ≥ 15% mais rápida, não decode geral; a resposta generaliza.
- "um processo por vez por causa da trava da 3050": correto no pedido, mas a resposta não menciona que a trava é do usuário, não do material.
- "d3, DaisyRose-27B, BigBang-v1, Qwythos-9B: apenas números de bancada": correto, mas a resposta omite que BigBang-v1 e DaisyRose são de outras gerações (Qwen3.6-35B-A3B e Qwen3.8-27B), não do Qwen4 — risco de comparação inválida.
- "Opus 5.5: juiz de corte (CLINC150+OOS, JBB); métrica AUROC/recall": vem de r-avaliacao-0, sem fonte no material; o material não atribui CLINC150/JBB a nenhum professor.
- "Fable 5.2: HumanEval+, BFCL, KLD vs BF16": vem de r-avaliacao-0; o material não define métricas por professor.
- "Sonnet 5.5: PPL em PT, taxa de vazamento de idioma": vem de r-avaliacao-0; o material só diz que o corpus dourado em português (68.1) entra como portão.
- "GPT-6 Astra: AIME/GPQA, comprimento de raciocínio": vem de r-avaliacao-0; o material não menciona GPT-6 Astra.
- "KLD > 0,01 ou PPL > 1,01× base" como critério de falha: mistura alvos inventados; o material não define critério único de falha assim.
- "arquivo corrompido após interrupção (81.8)": correto, mas o material exige interrupção em vários pontos inclusive na troca, não só "corrompido".
- "rascunho ligado sem ganho de velocidade (81.5)": o material exige queda > 5 pontos ou variação normal, não só "sem ganho".
- "duas conversas seguidas darem respostas diferentes (81.3)": correto, mas o material exige mesma pergunta, sem fechar o programa.
- "alarme de piora palavra por palavra (81.2)": correto, mas a resposta não cita os limites (lista de 32, separação antes da 8ª palavra, repetição, velocidade −7%, memória +256 MB).
- "Engram ~20,5 B na camada 2" — o material diz "só na camada 2", correto; mas a resposta em (C) diz "tabela Engram no SSD com cache de linhas mais usadas" — correto, mas omite que é só camada 2.
- "especialistas em 4 bits, roteador/atenção/compartilhado em 8 bits, KV q8_0" em (C): correto, mas o material também inclui embeddings em 8 bits e Hadamard opcional.
- "SoloSpec/MTP" em (C): o material menciona SoloSpec apenas no pedido (adaptadores LoRA por passada), não como rascunho; a resposta funde SoloSpec com MTP sem fonte.
- "treino local de partes" em (D) e "paralelismo" em (D): invenções; o material não prevê paralelismo por faixa.
- "Adequado para testes curtos, não para o modelo completo" em (A): o material não define faixas A/B/D; a resposta inventa limites.
- "Tabela Engram parcial no SSD" em (B): o material não prevê parcial; prevê SSD sob demanda com cache.
- "MTP desligado" em (A): o material não prevê desligar MTP em 8 GB.
- "rascunho só se passar na regra 81.5" em (A): correto em espírito, mas 81.5 é sobre queda > 5 pontos/variação, não sobre ligar/desligar por faixa.
- "KLD ≤ 0,04 (Q4_K_M uniforme)": vem de r-avaliacao-0; o material não traz KLD para Q4_K_M do Qwen4, só GPQA 81,8%.- "top-1 ≥ 94,76%": vem de r-avaliacao-0 (QUASAR-QAT Q4_K_M chat); o material não traz top-1.
- "bater o teto medido do Yanyun233": o material não traz Yanyun233; é invenção a partir de r-avaliacao-0.
- "contra QUASAR-QAT Q4_K_M, Yanyun233 Q4-Mixed e Q4_K_M da Swift": o material não traz Yanyun233 nem Q4_K_M da Swift com números; Swift só tem Terminal-Bench e MMLU-Pro.
- "números do Google são ponto de partida, não promessa": correto (relatório LiteRT), mas a resposta aplica a "velocidade" sem citar que é do LiteRT.
- "Discordo: Ele chama o candidato banyohavlusu23 de 'top-5 da bancada'": o pedido diz "Ele entra no top-5 da bancada", não "chama de top-5"; a discordância é correta em espírito, mas a citação é imprecisa.
- "Discordo: Ele trata 'melhor que todas as variantes publicadas' como fato": o pedido diz "quantizacao PROPRIA melhor que todas as variantes publicadas" como meta, não fato; a resposta confunde meta com afirmação.
- "Discordo: Ele sugere que QUASAR em 4 bits tem vantagem pequena (41,0 vs 41,1)": o material diz isso para Qwen3-4B, não para Qwen4; a resposta acerta em discordar, mas não cita que é Qwen3-4B.
- "Ele foca em 'o que cabe no PC do usuário'": o pedido original foca nisso, mas o adendo inverte; a resposta acerta, mas não cita que o adendo é de 19/12.
- "KLD, PPL, benchmarks com IC 95%": o material não exige IC 95% para todos; vem de r-avaliacao-0.
- "estabilidade (20 perguntas repetidas sem alarme 81.2/81.3)": 81.5 exige 20 perguntas repetidas, não 81.2/81.3; a resposta mistura.
- "integridade de arquivo (81.8)": correto, mas o material exige conferência rápida (primeiros/últimos 4 KB) + SHA-256 antes do primeiro uso de cada especialista.
- "gabarito Rust 81.1 como segunda referência de paridade ao lado do loopy": o material diz "segunda referência, independente da primeira" e "o projeto que não chegou a bater os resultados do original" — não nomeia "loopy" como a primeira referência; invenção de nome.
- "KLD vs BF16 (WikiText-2 + chat + held-out, 64 janelas × 512 tokens, logits fp32)": o material não traz esse protocolo; vem de r-avaliacao-0 (lookatmyquant) e foi generalizado sem fonte.
- "perplexidade ≤ 1,01× do BF16": o material não traz esse alvo; vem de r-avaliacao-0, sem fonte no material.
- "velocidade ≥ 15% mais rápido que o baseline sem rascunho": o material (81.7) exige leitura de 8 mil palavras ≥ 15% mais rápida, não decode geral; a resposta generaliza.
- "um processo por vez por causa da trava da 3050": correto no pedido, mas a resposta não menciona que a trava é do usuário, não do material.
- "d3, DaisyRose-27B, BigBang-v1, Qwythos-9B: apenas números de bancada": correto, mas a resposta omite que BigBang-v1 e DaisyRose são de outras gerações (Qwen3.6-35B-A3B e Qwen3.8-27B), não do Qwen4 — risco de comparação inválida.
- "Opus 5.5: juiz de corte (CLINC150+OOS, JBB); métrica AUROC/recall": vem de r-avaliacao-0, sem fonte no material; o material não atribui CLINC150/JBB a nenhum professor.
- "Fable 5.2: HumanEval+, BFCL, KLD vs BF16": vem de r-avaliacao-0; o material não define métricas por professor.
- "Sonnet 5.5: PPL em PT, taxa de vazamento de idioma": vem de r-avaliacao-0; o material só diz que o corpus dourado em português (68.1) entra como portão.
- "GPT-6 Astra: AIME/GPQA, comprimento de raciocínio": vem de r-avaliacao-0; o material não menciona GPT-6 Astra.
- "KLD > 0,01 ou PPL > 1,01× base" como critério de falha: mistura alvos inventados; o material não define critério único de falha assim.
- "arquivo corrompido após interrupção (81.8)": correto, mas o material exige interrupção em vários pontos inclusive na troca, não só "corrompido".
- "rascunho ligado sem ganho de velocidade (81.5)": o material exige queda > 5 pontos ou variação normal, não só "sem ganho".
- "duas conversas seguidas darem respostas diferentes (81.3)": correto, mas o material exige mesma pergunta, sem fechar o programa.
- "alarme de piora palavra por palavra (81.2)": correto, mas a resposta não cita os limites (lista de 32, separação antes da 8ª palavra, repetição, velocidade −7%, memória +256 MB).
- "Engram ~20,5 B na camada 2" — o material diz "só na camada 2", correto; mas a resposta em (C) diz "tabela Engram no SSD com cache de linhas mais usadas" — correto, mas omite que é só camada 2.
- "especialistas em 4 bits, roteador/atenção/compartilhado em 8 bits, KV q8_0" em (C): correto, mas o material também inclui embeddings em 8 bits e Hadamard opcional.
- "SoloSpec/MTP" em (C): o material menciona SoloSpec apenas no pedido (adaptadores LoRA por passada), não como rascunho; a resposta funde SoloSpec com MTP sem fonte.
- "treino local de partes" em (D) e "paralelismo" em (D): invenções; o material não prevê paralelismo por faixa.
- "Adequado para testes curtos, não para o modelo completo" em (A): o material não define faixas A/B/D; a resposta inventa limites.
- "Tabela Engram parcial no SSD" em (B): o material não prevê parcial; prevê SSD sob demanda com cache.
- "MTP desligado" em (A): o material não prevê desligar MTP em 8 GB.
- "rascunho só se passar na regra 81.5" em (A): correto em espírito, mas 81.5 é sobre queda > 5 pontos/variação, não sobre ligar/desligar por faixa.
- "KLD ≤ 0,04 (Q4_K_M uniforme)": vem de r-avaliacao-0; o material não traz KLD para Q4_K_M do Qwen4, só GPQA 81,8%.
- "top-1 ≥ 94,76%": vem de r-avaliacao-0 (QUASAR-QAT Q4_K_M chat); o material não traz top-1.
- "bater o teto medido do Yanyun233": o material não traz Yanyun233; é invenção a partir de r-avaliacao-0.
- "contra QUASAR-QAT Q4_K_M, Yanyun233 Q4-Mixed e Q4_K_M da Swift": o material não traz Yanyun233 nem Q4_K_M da Swift com números; Swift só tem Terminal-Bench e MMLU-Pro.
- "números do Google são ponto de partida, não promessa": correto (relatório LiteRT), mas a resposta aplica a "velocidade" sem citar que é do LiteRT.
- "Discordo: Ele chama o candidato banyohavlusu23 de 'top-5 da bancada'": o pedido diz "Ele entra no top-5 da bancada", não "chama de top-5"; a discordância é correta em espírito, mas a citação é imprecisa.
- "Discordo: Ele trata 'melhor que todas as variantes publicadas' como fato": o pedido diz "quantizacao PROPRIA melhor que todas as variantes publicadas" como meta, não fato; a resposta confunde meta com afirmação.
- "Discordo: Ele sugere que QUASAR em 4 bits tem vantagem pequena (41,0 vs 41,1)": o material diz isso para Qwen3-4B, não para Qwen4; a resposta acerta em discordar, mas não cita que é Qwen3-4B.
- "Ele foca em 'o que cabe no PC do usuário'": o pedido original foca nisso, mas o adendo inverte; a resposta acerta, mas não cita que o adendo é de 19/12.
- "KLD, PPL, benchmarks com IC 95%": o material não exige IC 95% para todos; vem de r-avaliacao-0.
- "estabilidade (20 perguntas repetidas sem alarme 81.2/81.3)": 81.5 exige 20 perguntas repetidas, não 81.2/81.3; a resposta mistura.
- "integridade de arquivo (81.8)": correto, mas o material exige conferência rápida (primeiros/últimos 4 KB) + SHA-256 antes do primeiro uso de cada especialista.


— claude-opus-5-6 via GhostCLI · entrada 15165 / saída 3890 tokens

--- PROPOSTA ---
**Proposta de avaliação — transformar nosso Qwen4-35B-A3B em 4 bits**

**1. O que fazer**
Não se trata de apenas “rodar” no PC, mas de transformar nosso Qwen4-35B-A3B (35 B totais, ~3 B ativos, 40 camadas, 256 especialistas/camada, tabela Engram ~20,5 B na camada 2, cabeça MTP de 1 camada) em 4 bits com motor próprio em Rust, nossas próprias modificações e nossos próprios dados. Ordem: (A) QUASAR estendido ao MoE — comprimir roteador, atenção e especialista compartilhado em 8 bits e especialistas em 4 bits (ou menos), com rotação Hadamard opcional; (B) SDS — destilação on-policy com professores GhostCLI, com freio que puxa o aluno de volta quando erra cedo; (C) AES — reforço que premia respostas curtas corretas e desestimula apenas hesitação após a régua; (D) SelfForge — laço noturno com tarefas reais, verificação verdadeira (compila, testa, mede) e promoção só com portão (60 tarefas + 240 de regressão). Paralelo: construir F81 (gabarito Rust do Qwen4, alarmes, conversa limpa, planejador de placa, regra justa de rascunho, busca automática de bits, leitura rápida, arquivo que não se estraga).

**2. De quem copiar (repositório/artigo, licença)**
- QUASAR-QAT (2608.13966, Apache-2.0): quantização por destilação; estender para MoE.
- SDS (2608.07935) e AES (2611.11901): destilação on-policy e compressão de raciocínio.
- loyal-6gb (patch): rotação Hadamard antes de comprimir.
- google-ai-edge/litert (Apache 2.0): apenas referência de código de conferência (F81.1 gabarito Rust, 81.4 planejador de memória, 81.8 cache persistente). Não colocar LiteRT dentro do zylos (quebra a regra de tudo em Rust; no Windows não usa a placa pela NVIDIA).
- banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0) e dados DSFFGFG456/... (CC-BY-4.0): ponto de partida de destilação (LoRA rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, KV q8_0). Sem benchmarks no cartão, é referência, não campeão.
- d3 (vllm-sr/d3, Apache-2.0), DaisyRose-27B, BigBang-v1, Qwythos-9B: apenas números de bancada para comparar, não modelo a copiar.

**3. Número esperado e contra qual variante publicada**
Alvo: KLD ≤ 0,01 (misto PLE-Q8) ou ≤ 0,04 (Q4_K_M uniforme); perplexidade ≤ 1,01× do BF16; top-1 ≥ 94,76% (nível QUASAR) e, idealmente, bater o teto medido do Yanyun233 Q4-Mixed (KLD 0,00746–0,01177, top-1 até 98,61%). Contra quem publicar: contra o próprio banyohavlusu23 (que não tem números — publicaremos os nossos) e contra QUASAR-QAT Q4_K_M, Yanyun233 Q4-Mixed e Q4_K_M da Swift. Velocidade: ≥ 15% mais rápido que o baseline sem rascunho no PC do usuário, medido lá (81.7); números do Google são ponto de partida, não promessa.

**4. Principal risco**
Não é “o que cabe no PC” (23,7 GB RAM + 6 GB VRAM já indicam que não cabe tudo; streaming do NVMe é obrigatório). O risco nº 1 é a tabela Engram (~20,5 B, ~10 GB a 4 bits) lida do SSD sob demanda causar paging/thrashing e travar o Windows, agravado pela RTX 3050 que já deu tela azul e aceita apenas um processo por vez. Risco secundário: nenhum método foi publicado em MoE de 35 B com 256 especialistas; QUASAR/SDS/AES vêm de modelos menores ou densos.

**5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)**
Harness próprio com: KLD vs BF16 (WikiText-2 + chat + held-out, 64 janelas × 512 tokens, logits fp32); perplexidade em PT e EN; GSM8K, MMLU, HumanEval, BFCL, GPQA-Diamond, AIME com IC 95% e McNemar pareado; velocidade no PC real (prefill/decode tok/s, TTFT, pico RAM/VRAM, processo fresco, estado térmico controlado); qualidade (loops de repetição, vazamento de idioma, % parseável). Falha se: KLD > 0,01 ou PPL > 1,01× base; regressão no português (portão 68.1); arquivo corrompido após interrupção (81.8); rascunho ligado sem ganho de velocidade (81.5); duas conversas seguidas darem respostas diferentes (81.3); alarme de piora palavra por palavra (81.2).

**6. O que roda em cada faixa de máquina**
(A) 8 GB RAM, sem placa: só CPU. Quantização agressiva (especialistas 2–4 bits, roteador 8 bits), tabela Engram quase fora ou cache mínimo, MTP desligado, rascunho só se passar na regra 81.5. Adequado para testes curtos, não para o modelo completo.
(B) 16 GB, sem placa ou placa pequena: CPU (+ iGPU/placa pequena). Tabela Engram parcial no SSD, MTP opcional, rascunho condicional. Uso interativo limitado.
(C) 24 GB + placa 6 GB (PC do usuário): foco. Motor Rust, tabela Engram no SSD com cache de linhas mais usadas, planejador 81.4 decide o que vai para a placa com folga de 512 MB, especialistas em 4 bits, roteador/atenção/compartilhado em 8 bits, KV q8_0, cabeça MTP como primeiro rascunhador (SoloSpec/MTP), um processo por vez por causa da trava da 3050.
(D) 32–64 GB + placa 12–24 GB: mais na VRAM/RAM, tabela Engmar maior residente, treino local de partes (QUASAR/SDS/AES) viável, rascunho ligado por padrão, paralelismo.

**Discordo do dossie quando**
- Ele foca em “o que cabe no PC do usuário”. O adendo de 19/12 inverte isso: o alvo é transformar nosso Qwen4; o PC é bancada de prova, não destino único.
- Ele chama o candidato banyohavlusu23 de “top-5 da bancada”. Sem benchmarks no cartão, não é top-5 de nada; é apenas ponto de partida com licença aberta.
- Ele trata “melhor que todas as variantes publicadas” como fato. É hipótese não validada; só vale com KLD/PPL/benchmarks medidos no nosso hardware.
- Ele sugere que QUASAR em 4 bits tem vantagem pequena (41,0 vs 41,1) e que isso se aplica ao Qwen4. Não há publicado para MoE 35 B; não devemos assumir.

**Como cada professor GhostCLI entra**
- Opus 5.5: gerar dados de decisão/roteamento e revisar traces; juiz de corte (CLINC150+OOS, JBB); métrica AUROC/recall.
- Fable 5.2: gerar nossos próprios traces de código/debugging (além de DSFFGFG456) e julgar qualidade; HumanEval+, BFCL, KLD vs BF16.
- Sonnet 5.5: gerar dados de português e julgar fluência; PPL em PT, taxa de vazamento de idioma.
- GPT-6 Astra: gerar dados de raciocínio longo e julgar profundidade; AIME/GPQA, comprimento de raciocínio.
Usar juiz fixo (2609.33044) para evitar viés. O que medimos para provar estado da arte: KLD, PPL, benchmarks com IC 95%, velocidade no PC real, estabilidade (20 perguntas repetidas sem alarme 81.2/81.3), integridade de arquivo (81.8), retenção SDS (≥ 93% da nota em matemática difícil), compressão AES (−47% tokens sem queda de nota) e gabarito Rust 81.1 como segunda referência de paridade ao lado do loopy.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 14560 / saída 9826 tokens
