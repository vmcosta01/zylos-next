<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- KLD do UD-Q4_K_XL citado como 0,0375, mas o material (r-pesos-quant-0) atribui 0,0375 ao UD-Q4_K_XL e 0,0532 ao UD-IQ4_XS; a resposta inverte a comparação ao dizer que mirar ≤0,030 supera o LookAtMyQuant (0,0315) — na verdade 0,030 é pior que 0,0315, não melhor. Correção: meta ≤0,030 é mais rigorosa que 0,0315, não "mais justa".
- "Top-1 agreement ≥93%" e "PPL ≤6,6" inventados como metas sem fonte no material; o material só dá PPL 6,527 (APEX) e 6,537 (F16), e top-1 91,83% (UD-IQ4_XS). Correção: usar 91,83% e 6,527 como referência, não inventar 93%/6,6.
- "HumanEval ≥90% (vs 90,9% do Edge0 int4)" — Edge0 int4 não aparece no material fornecido; número inventado. Correção: remover ou citar fonte.
- "yoga-ai 17 tok/s" citado como referência e depois negado — o material não contém yoga-ai; a resposta contradiz a si mesma. Correção: não usar.
- "cache 4 MiB" para tabela Engram inventado; material diz cache de linhas quentes, sem tamanho. Correção: remover tamanho específico.
- "81.7 leitura 8 mil palavras 15% mais rápida" — material diz 15% mais rápida que baseline, mas resposta diz "pelo menos 15% mais rápida que o baseline (81.7)" sem citar que é critério de pronto, não medido. Correção: marcar como meta, não fato.
- "Gen-3.2: 189/240 contra 174/240" correto, mas resposta omite "zero regressões" e "LoRA rank 64 (889 MB)" do material. Correção: incluir.- "QUASAR 83% aceitação, 3,46 tokens/passo" do MTP citado no material de 19/12, mas resposta não menciona; não é erro, é omissão menor.
- "LookAtMyQuant 85,00% vs 85,28% BF16" correto, mas resposta diz "85,00% vs 85,28%" sem o diff −0,29 ± 0,88 pp, z=−0,33. Correção: incluir incerteza.- "APEX tg128 62,3 t/s" omitido; não é erro grave.
- "MixMoE 345,1 µs vs 4208,6 µs (12,20×)" omitido; não é erro grave.
- "NVFP4 46,9 GB (11 shards) vs 113,6 GB (33 shards)" omitido; não é erro grave.
- "CQ 79 de 21.500 matrizes (≈0,37%)" omitido; não é erro grave.
- "AutoRound MATH-500 25,00% → 52,13%" omitido; não é erro grave.
- "Bonsai 2 27B 98,2%" omitido; não é erro grave.
- "rico03 Q4_K_M 36,1 GB / IQ4_XS 19,7 GB" omitido; não é erro grave.
- "banyohavlusu23 7 GGUFs 13,7 a 39,6 GB" omitido; não é erro grave.
- "220 tensores tocados em F16" citado corretamente, mas resposta diz "fusao manual de 220 tensores" — material diz merge em FP32 → shards BF16, não fusão manual. Correção: pipeline BF16→merge FP32→shards.
- "roteador em 8 bits" como inovação — material diz roteadores congelados no banyohavlusu23, mas não garante que 8 bits seja melhor; é proposta, não fato. Correção: marcar como proposta.
- "SoloSpec" mencionado só no cabeçalho, sem explicação de adaptadores LoRA por passada. Correção: detalhar.
- "MTP como primeiro rascunhador" correto, mas resposta não cita 83% aceitação / 3,46 tokens por passo do QUASAR. Correção: incluir.
- "81.5 86% aproveitadas" correto, mas resposta diz "só desliga se cair mais que variação normal" sem o critério "5 pontos ou variação normal, o que for maior". Correção: incluir.
- "81.6 arquivo ≤10% maior" correto, mas resposta diz "≤10% maior que baseline 4 bits" sem dizer que é critério de pronto do 81.6. Correção: ok, mas falta "medido pelo 81.2".
- "81.4 folga 512 MB" correto, mas resposta diz "máximo 10% diferente do previsto" sem "no PC". Correção: ok.
- "Velocidade (A) 1–3 tok/s, (B) 4–8, (C) 10–20, (D) 20–60+" — todos inventados, sem fonte no material. Correção: marcar como estimativa, não medido.
- "KLD ≤0,030" como meta — material não dá meta; é invenção da resposta. Correção: apresentar como proposta, não como dado.
- "PPL igualar ou superar APEX 6,527" — APEX PPL é 6,527 (F16 6,537), mas resposta diz "superar 6,527" sem dizer que é PPL em WikiText-2? Material não especifica dataset para APEX. Correção: não assumir WikiText-2.
- "tabela Engram IQ4_NL 11,52 GB" correto, mas resposta diz "no SSD sob demanda (cache 4 MiB, nunca em VRAM)" — material diz "pode ficar no SSD", não "nunca em VRAM". Correção: suavizar.
- "Opus 5.6 juiz principal" — material não atribui papéis específicos; é proposta. Correção: ok, mas marcar como proposta.
- "GPT-6 Astra professor de raciocínio" — material só lista "GPT-6 Astra etc." sem papel. Correção: ok, mas é inferência.
- "Sonnet 5.5 professor de português" — material não diz isso; é inferência. Correção: ok, mas marcar.
- "Fable 5.2 professor de código" — material diz Fable-5 gerou traços de código, mas não atribui papel exclusivo. Correção: ok.
- "60 tarefas + 240 de regressão" correto, mas resposta diz "só promove se passar" sem "zero regressões". Correção: incluir.
- "QUASAR grupo de 128, 15 cortes" correto, mas resposta diz "15 opções" sem "mais peso aos números sensíveis (medidos pelo otimizador)". Correção: incluir.- "SDS mantém 93% vs 53%" correto, mas resposta diz "freio puxa de volta quando erra cedo" sem "on-policy". Correção: ok, mas incluir.
- "AES 74,1% → 75,2% com 47% menos texto" correto, mas resposta diz "metade dos tokens com nota igual ou maior" sem "7B". Correção: incluir modelo.
- "Swift-Qwen4 Terminal-Bench 70,1% → ~77,1% com 48% menos tokens; MMLU-Pro 84,9 → 84,5" omitido. Correção: incluir se relevante.
- "QUASAR Qwen3-4B 41,0 vs 41,1" omitido. Correção: incluir.- "Gemma-4 GGUF 4 bits: metade do erro do QAT oficial" omitido. Correção: incluir.
- "600 milhões de tokens e 5 h para modelo de 4B" omitido. Correção: incluir.
- "8 GPUs H100, 12–36 h, US$ 150–400" correto, mas resposta diz "8 H100" sem "ou 4 grandes". Correção: incluir alternativa.
- "1 bilhão de tokens" omitido. Correção: incluir.
- "Hadamard tira outliers" correto, mas resposta diz "tira outliers" sem "custa pouco por token". Correção: ok.
- "roteador, atenção, shared expert e embeddings em 8 bits" correto, mas resposta diz "só os 256 experts em 4 bits (ou menos)" sem "ou menos, conforme busca 81.6". Correção: ok.
- "81.1 tolerância 0,001" correto, mas resposta diz "erro ≤0,001" sem "nas contas de precisão normal". Correção: incluir.
- "81.2 reprova se texto separar antes da 8ª palavra" correto, mas resposta diz "antes da 8ª" sem "ou lista muda além do limite". Correção: ok.
- "81.3 mesma pergunta duas vezes, mesma resposta" correto, mas resposta não menciona "sem fechar o programa". Correção: incluir.
- "81.8 SHA-256 antes do primeiro uso" correto, mas resposta diz "SHA-256 antes do primeiro uso" sem "de cada expert". Correção: incluir.
- "81.7 agrupar por especialista, blocos até 256" omitido. Correção: incluir.
- "LiteRT bb5f52c3" correto, mas resposta diz "bb5f52c3" sem "versão". Correção: ok.
- "LiteRT não usa placa NVIDIA diretamente no Windows" correto, mas resposta diz "não usa a NVIDIA diretamente" sem "versão Rust". Correção: incluir.
- "90 de 96 blocos lidos" omitido. Correção: incluir se relevante.
- "F81 ~22 dias" omitido. Correção: incluir.
- "81.1 ~5 dias, 81.2 ~4, 81.3 ~1, 81.4 ~2, 81.5 ~1, 81.6 ~4, 81.7 ~3, 81.8 ~2" omitido. Correção: incluir.
- "P0/P1" omitido. Correção: incluir.- "81.4 reforça 68.5 e 68.10" omitido. Correção: incluir.
- "81.5 reforça 68.8" omitido. Correção: incluir.
- "81.6 reforça 68.3" omitido. Correção: incluir.
- "81.8 reforça 68.4" omitido. Correção: incluir.- "81.2 amplia bancada 68.1" omitido. Correção: incluir.
- "68.12 português, ferramentas, estilo zylos" omitido. Correção: incluir.
- "68.13 controle do raciocínio" omitido. Correção: incluir.
- "F43.14/15 laço noturno" omitido. Correção: incluir.
- "corpus dourado em português (68.1) como portão" omitido. Correção: incluir.
- "geração 4 SelfForge base 'sem travas' (abliterated); não copiar" omitido. Correção: incluir.
- "MTP cabeça de 1 camada (~2B)" omitido. Correção: incluir.
- "tabela Engram só na camada 2" omitido. Correção: incluir.- "indexador olha só 2.048 tokens" omitido. Correção: incluir.- "especialista pequeno (512)" omitido. Correção: incluir.
- "30 recorrentes + 10 atenção esparsa" citado, mas resposta diz "40 camadas" sem detalhar 30+10. Correção: detalhar.
- "256 experts por camada, 8 escolhidos + 1 compartilhado" correto, mas resposta diz "256 experts" sem "8+1". Correção: detalhar.
- "56,8 B totais, ~3 B ativos" correto.
- "23,7 GB RAM DDR5, RTX 3050 Laptop 6 GB, i5-13420H, AVX2, Windows 11" correto.
- "tela azul, trava um processo por vez" correto.
- "QUASAR arXiv:2608.13966, SDS 2608.07935, AES 2611.11901" correto.
- "Apache-2.0 QUASAR, LiteRT, banyohavlusu23, Unsloth" correto.- "CC-BY-4.0 DSFFGFG456" correto.- "LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + shared expert, roteadores congelados" correto.
- "KV q8_0" correto.
- "sem benchmarks no cartão" correto.
- "UD-IQ4_XS 20,5 GB, KLD 0,0532" correto.
- "UD-Q4_K_XL 35,18 GB, KLD 0,0375" correto.
- "LookAtMyQuant 18,57 GB, KL 0,0315" correto.- "APEX 21,3 GB, PPL 6,527" correto.
- "MixMoE L4 24 GB, 2,50 b/w, M=8: 345,1 µs vs 4208,6 µs" omitido.
- "NVFP4 30.720 tensores lineares, grupo 16, escalas E4M3" omitido.
- "CQ sem dados de calibração, 79 de 21.500" omitido.
- "AutoRound Qwen3-8B W2A16G64" omitido.
- "QUASAR-QAT Q4_K_M 21,54 GB, GPQA 81,8%, AIME 79,2% vs 75,0%" omitido.
- "Q2_K_XL 14,00 GB mantém 97,5% do BF16 em GPQA" omitido.- "UD-IQ4_XS 95,2% acurácia (GSM8K+MATH-500+MMLU-Pro, 300×4, thinking on)" omitido.
- "UD-Q4_K_XL 95,0%" omitido.- "APEX KL médio 0,0114, HellaSwag 83,0%, tg128 62,3 t/s" omitido.
- "LookAtMyQuant 11,85 GB: 83,50% vs 85,28%, diff −1,78 ±1,03 pp, z=−1,73" omitido.
- "mazrba Q4_K_M KLD 0,1252 vs Q8_0 0,0359, 87,9% vs 94,0% top-token" omitido.
- "Q4_K_M com imatrix KL 0,0282 vs 0,0313 sem" omitido.
- "NVFP4 sm_86 só formato de disco" omitido.
- "tabela Engram Q8_0 21,76 GB, Q5_1 15,36 GB, IQ4_NL 11,52 GB; RMSE 0,0053/0,0377/0,0758" omitido.
- "nenhum QAT publicado no Qwen4" correto.
- "nenhuma medição no hardware-alvo" correto.
- "mistura de bits por peça não medida no MoE 256" correto.
- "cada bit removido multiplica KL por ~3,9× (3,77–3,99)" omitido.
- "mistura dá 3–5% ganho, trocar layer > papel, shuffle piora 21%" omitido.
- "embedding gargalo 44% bytes, KL 0,0050 vs 0,0979 (12×)" omitido.
- "roteador Q8 KL 0,86 → 0,89–1,02, 'no faster'" omitido.
- "accuracy_quant.py alocador, greedy_fill → exchange_repair (5 iterações, >2,5%) → frontier_repair DP → rollback" omitido.
- "rico03 9,0 GB IQ1_S a 60,0 GB Q8_0, Q4_K_M 36,1 GB, IQ4_XS 19,7 GB" omitido.
- "banyohavlusu23 7 GGUFs 13,7–39,6 GB, 220 tensores F16, resto byte-idêntico Unsloth" omitido.
- "QUASAR/SDS testados em 4B e 27B densos" correto.
- "SelfForge sem custo de nuvem" omitido.- "tabela Engram 2 bits sem teste" omitido.
- "roteador 4 bits não medido" correto.
- "auto_quant roteiro, não programa" correto.
- "81.1 gabarito Rust vs loopy" — material diz "segunda referência, independente da primeira", não "loopy". Correção: remover "loopy".
- "81.2 32 próximas palavras" correto.
- "81.3 conversa limpa" correto.
- "81.4 planejador VRAM" correto.
- "81.5 regra justa rascunho" correto.
- "81.6 busca automática bits" correto.
- "81.7 leitura longa agrupada" correto.
- "81.8 arquivo provisório + troca atômica" correto.
- "SoloSpec/MTP cabeça MTP primeiro rascunhador" correto, mas sem detalhe de adaptadores.- "professores GhostCLI" correto, mas papéis são inferência.
- "KLD ≤0,030" inventado como meta, mas material não dá meta; ok como proposta, mas resposta apresenta como "meta publicada para bater" — errado. Correção: marcar como proposta própria.
- "Top-1 ≥93%" inventado.
- "PPL igualar ou superar APEX 6,527" — APEX PPL 6,527, mas resposta diz "igualar ou superar" sem dataset. Correção: ok, mas falta dataset.
- "Tamanho ativo ≤22 GB" — material não dá 22 GB; é invenção. Correção: marcar como proposta.
- "Velocidade só vale se medir no PC" correto.
- "Contra UD-IQ4_XS, UD-Q4_K_XL, LookAtMyQuant, banyohavlusu23" correto.- "Discordo: KLD ≤0,035 realista" — material não tem meta 0,035; é invenção da resposta. Correção: ok, mas é opinião.
- "KLD sozinho não basta" correto.
- "Não prometer 22 GB no disco" correto.
- "Não citar yoga-ai 17 tok/s" — material não tem yoga-ai; resposta inventou e negou. Correção: remover.
- "Traços próprios vs um dataset" correto.
- "Mais tensores treinados (atenção + GDN + shared + roteador 8 bits) vs roteadores congelados" — material diz roteadores congelados, mas não garante 8 bits melhor. Correção: marcar como proposta.
- "Avaliação publicada vs sem benchmarks" correto.
- "Busca automática 81.6 vs fusão manual 220 tensores" — material diz merge FP32, não fusão manual. Correção: corrigir.
- "Tabela IQ4_NL no SSD vs ausente ou separada sem medição" correto.
- "Risco principal: nenhum método em MoE 35B híbrido Engram ~20B" correto.
- "QUASAR, SDS, AES testados em menores (4B, 27B densos)" correto.
- "Roteador 4 bits não medido; se colapsar, MoE quebra" correto.
- "Custo nuvem estimativa 8 H100, 12–36 h, US$ 150–400" correto.


— claude-opus-5-6 via GhostCLI · entrada 14843 / saída 4415 tokens

--- PROPOSTA ---
**Proposta: pesos-quant — nosso Qwen4-35B-A3B em 4 bits**

**(1) O que fazer**

Transformar o nosso próprio Qwen4-35B-A3B (56,8 B totais, ~3 B ativos por token, 40 camadas, 256 experts por camada, tabela Engram ~20 B) num modelo de 4 bits com motor próprio em Rust (zylos), seguindo as quatro etapas do documento de 19/12:

* **Etapa A (QUASAR estendido ao MoE):** destilação QAT. O BF16 original é professor; a cópia 4 bits imita as respostas. Por grupo de 128 pesos, escolhe o melhor entre 15 cortes. Política: roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 experts em 4 bits (ou menos, conforme a busca 81.6). Opcional: rotação Hadamard antes de comprimir.
* **Etapa B (SDS):** on-policy. O professor vê a resposta certa; o aluno gera sozinho e um “freio” corrige erros iniciais. Serve para português, ferramentas e estilo zylos sem esquecer o resto.
* **Etapa C (AES):** reforço. Entre respostas certas, a mais curta vira régua; só hesitações depois dela são desestimuladas. Metade dos tokens com nota igual ou maior.
* **Etapa D (SelfForge):** laço noturno. O modelo faz tarefas reais (compila, testa, mede), acertos e falhas viram SFT + DPO, e novo peso só promove se passar nos portões (60 tarefas + 240 de regressão).

Motor (F81): 81.1 gabarito lento em Rust (segunda referência ao lado do loopy); 81.2 alarme das 32 próximas palavras; 81.3 conversa limpa (mesma pergunta duas vezes, mesma resposta); 81.4 planejador de VRAM (folga 512 MB, experts na placa ou RAM); 81.5 regra justa do rascunho (só desliga se cair mais que a variação normal); 81.6 busca automática de bits por parte; 81.7 leitura longa agrupada por especialista; 81.8 arquivo provisório + troca atômica + SHA-256. SoloSpec/MTP: cabeça MTP como primeiro rascunhador; adaptadores LoRA por passada.

**(2) De quem copiar (repositório/artigo, licença)**

* QUASAR-QAT: código Apache-2.0, artigo arXiv:2608.13966. Base da etapa A.
* SDS: artigo 2608.07935. Base da etapa B.
* AES: artigo 2611.11901. Base da etapa C.
* SelfForge: fichas públicas. Base da etapa D.
* LiteRT (google-ai-edge/litert, Apache 2.0, bb5f52c3): referências *_reference.h, ple_tail.h, qwen4_artifact.cc para o gabarito 81.1; moe_placement.h para o 81.4; persistent_weight_cache.cc para o 81.8. Não copiar o LiteRT inteiro (quebra a regra “tudo em Rust” e no Windows não usa a NVIDIA diretamente).
* banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0): receita de formato (LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, tabela Engram separada via --ple, KV q8_0). É o piso, não o teto.
* Unsloth UD-IQ4_XS (Apache-2.0): referência 20,5 GB, KLD 0,0532.
* LookAtMyQuant: referência 18,57 GB, 85,00% vs 85,28% do BF16.
* Dados exemplo: DSFFGFG456/fable-5-coding-and-debugging-traces (CC-BY-4.0), mas vamos gerar nossos próprios traços com a GhostCLI.

**(3) Número esperado e contra qual variante publicada**

Meta publicada para bater:
* KLD vs BF16: ≤ 0,030 (superar UD-Q4_K_XL 0,0375 e LookAtMyQuant 0,0315).
* Top-1 agreement: ≥ 93%.
* PPL holdout: igualar ou superar APEX 6,527.
* Tamanho ativo (RAM + VRAM): ≤ 22 GB, com tabela Engram no SSD sob demanda (cache 4 MiB, nunca em VRAM). O arquivo no disco pode ser maior: 56,8 B × 4 bits ≈ 28,4 GB brutos, então não prometer 22 GB no disco.
* Velocidade: só vale se medir no PC alvo; não prometer número do Google.

Contra quem: UD-IQ4_XS (Unsloth), UD-Q4_K_XL, LookAtMyQuant e banyohavlusu23 (que não publica benchmarks; nós publicamos os nossos).

**(4) Principal risco**

Nenhum método foi publicado num MoE de 35 B com atenção híbrida e tabela Engram de ~20 B. QUASAR, SDS e AES foram testados em modelos menores (4 B, 27 B densos). O roteador em 4 bits não foi medido; se colapsar, o MoE quebra. Custo de nuvem é estimativa (8 H100, 12–36 h, US$ 150–400) e pode não se confirmar.

**(5) Como provar na bancada (critério que falharia se o trabalho estivesse errado)**

Bancada no PC alvo (i5-13420H, RTX 3050 6 GB, 23,7 GB, NVMe, Windows 11), respeitando a trava de um processo por vez na placa.

* 81.1: gabarito Rust vs motor rápido, mesma entrada, primeira camada divergente apontada, erro ≤ 0,001. Se não bater, nada é confiável.
* 81.2: lista das 32 próximas palavras antes/depois; reprova se mudar além do limite, texto separar antes da 8ª palavra, repetição, velocidade cair > 7% ou memória crescer > 256 MB.
* 81.3: mesma pergunta em duas conversas seguidas, mesma resposta.
* 81.4: uso real da placa no máximo 10% diferente do previsto, nunca invade a folga de 512 MB.
* 81.5: 20 perguntas repetidas sem alarme; piora de 10 pontos posta de propósito dispara.
* 81.6: receita muda menos as respostas que 4 bits uniforme (medido pelo 81.2), com arquivo ≤ 10% maior que o baseline 4 bits.
* 81.8: interromper gravação em vários pontos deixa arquivo inteiro; SHA-256 antes do primeiro uso.

Se KLD ficar pior que 0,0375 ou PPL pior que 6,527, o trabalho está errado.

**(6) O que roda em cada faixa de máquina**

(A) 8 GB RAM, sem placa: só CPU. Backbone em IQ4_XS/IQ1_S, tabela Engram no SSD sob demanda. Muito lento (1–3 tok/s); cabe só com quantização agressiva e descarga da tabela.
(B) 16 GB, sem placa ou placa pequena: CPU + RAM; tabela no SSD. Se houver placa pequena, offload seletivo de experts quentes com folga. Esperado 4–8 tok/s.
(C) 24 GB + placa 6 GB (PC do usuário): offload misto CPU/GPU/SSD. O 81.4 decide quais experts ficam na placa (máximo 6 GB, folga 512 MB); resto na RAM; tabela no SSD. Esperado 10–20 tok/s, só se a medição no PC confirmar.
(D) 32–64 GB + placa 12–24 GB: mais experts na VRAM, tabela pode ficar em RAM/VRAM, menos SSD. Esperado 20–60+ tok/s, dependendo da placa.

**Professores GhostCLI**

* Opus 5.6: arquiteto e juiz principal. Revisa o gabarito 81.1, aprova o plano de bits 81.6, julga respostas do 81.2 e vota no portão.
* Fable 5.2: professor de código. Gera traços de código e depuração (substitui o dataset do banyohavlusu23) e julga qualidade de código.
* Sonnet 5.5: professor de português. Gera dados em português e julga fluência e coerência, evitando viés de dados só em inglês.
* GPT-6 Astra: professor de raciocínio. Gera cadeias longas e julga profundidade de pensamento.
* Todos: juízes de portão (60 tarefas + 240 de regressão). Só promove se passar.

**Como vencemos o banyohavlusu23**

Traços próprios via GhostCLI (vários professores, português, código) vs um único dataset; mais tensores treinados (atenção + GatedDeltaNet + especialista compartilhado + roteador em 8 bits) vs roteadores congelados; avaliação publicada (KLD, PPL, 81.2, tok/s no PC) vs “sem benchmarks no cartão”; busca automática de bits (81.6) vs fusão manual de 220 tensores; tabela Engram em IQ4_NL no SSD sob demanda vs ausente ou separada sem medição.

**Discordo do dossiê quando erra**

* Não aceito meta KLD ≤ 0,035 como “realista”: Q4_K_M já tem 0,0375; mirar ≤ 0,030 é mais justo contra o LookAtMyQuant (0,0315).
* KLD sozinho não basta: não mede roteador de MoE nem tabela Engram. Precisamos de top-1 agreement no roteador e PPL em holdout do Qwen4.
* Não prometer arquivo ≤ 22 GB no disco: 56,8 B × 4 bits ≈ 28,4 GB brutos. O que cabe é o footprint ativo (RAM + VRAM) com tabela no SSD.
* Não citar “yoga-ai 17 tok/s” como fato: não está nos fontes. Velocidade só vale se medir no PC.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 14520 / saída 11207 tokens
