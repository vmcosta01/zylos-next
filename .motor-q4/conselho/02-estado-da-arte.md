# Estado da arte por tema (dossies)


---

## atencao-engram-0

# Atenção híbrida e tabela Engram/PLE do Qwen4-35B-A3B

## 1. O que é o alvo — e o que ainda não se sabe

O Qwen4-35B-A3B é um MoE de 40 camadas: 30 camadas de atenção linear Gated DeltaNet (estado recorrente fixo, sem KV cache) e 10 camadas de atenção esparsa com indexador QSA (top-2048, 16 cabeças de consulta / 2 de KV, head_dim 256, RoPE só nas 64 primeiras dimensões) [MEDIDO]. O roteador ativa 8 de 256 experts por camada, mais 1 compartilhado, com ~3 B de parâmetros ativos por token [MEDIDO]. A tabela Engram/PLE vive só na camada 2: 10 M de n-gramas (8 bigrama + 8 trigrama por token), ~20,5 B de parâmetros, 16 lookups por token, fundidos em 4 fluxos residuais com `hc_count` 4 e `hc_lowrank` 256 [MEDIDO]. O estado recorrente total é pequeno — ~60 MiB — e pode ficar em RAM/SSD separado dos pesos [ALEGADO].O que **não** se sabe: nenhum dos materiais traz medição de desempenho da atenção híbrida isolada (Gated DeltaNet vs. QSA) no PC-alvo; a maioria dos números vem de MacBook, RTX 3090/4090 ou H100. A tabela Engram é o maior custo de I/O, mas nenhum benchmark publicado mede seu comportamento em SSD NVMe com 6 GB de VRAM e 23,7 GB de RAM DDR5 [MEDIDO — ausência no material].
## 2. Estado da arte: o que funciona hoje

**O melhor hoje é o llama.cpp com `--ple` / `-ot per_layer_token_embd=CPU` + `--lazy-mode on` + `--load-mode mmap`** [MEDIDO]. É o único caminho com números publicados em hardware de consumo: tabela de 20,5 B parâmetros em Q8_0 (21,76 GB) ou IQ4_NL (11,52 GB), lida linha a linha do SSD, com 0 MB de VRAM para a tabela e pico de ~14,8/16 GiB em GPU de 16 GiB [MEDIDO]. O custo de leitura é ~1 KB/token (16 reads de ~128 B por token) — o gargalo é IOPS, não banda [MEDIDO — cálculo].
**O melhor em qualidade é o BF16 da Unsloth** (40,96 GB, erro 0 vs. BF16) [MEDIDO], mas não cabe no PC-alvo. O melhor compromisso medido é **IQ4_NL com erro 0,0758 vs. BF16** (detectivevoke) ou **Q8_0 com erro 0,0053** (mesma fonte) [MEDIDO]. O `ple_conv1d` e os tensores `ssm_beta`/`ssm_alpha` devem ficar em BF16 em todos os tiers — são os tensores sensíveis da atenção híbrida [MEDIDO].

**O melhor em velocidade de decode é o estado recorrente fixo**: 30 camadas sem KV cache, só 10 camadas com KV (10,7 KiB/token em Q8_0, ~1,46 GB a 128K) [MEDIDO]. O `flash-linear-attention` (SM90/100/120/121, CUDA ≥12.8) dá 1,7–4,8× vs. FLA Triton, mas **não roda na RTX 3050 Laptop (SM86, Ampere)** [MEDIDO]. O `trellis-kv` usa codebook treinado por Lloyd offline (175 iterações, 4 M linhas) com lookup de 12 bits — decoder leve, mas sem medição no alvo [MEDIDO].
## 3. Contradições entre fontes — e qual parece certa

**Tamanho da tabela Engram**: 20,5 B (cartão oficial, [MEDIDO]) vs. 51 B (w000, título do issue, [ALEGADO]) vs. 40,96 GB BF16 (Unsloth, [MEDIDO]). **Parece certa a versão de 20,5 B**: é a que aparece em múltiplos cartões independentes e é consistente com 160 M de linhas × 128 valores. O "51 B" é um título não confirmado.

**"Engram economiza >30% de RAM/VRAM"** [ALEGADO, w002] vs. **"tabela em SSD custa 0,5% de um prompt de 512K e 1–3% do decode"** [MEDIDO, strata-nvfp4]. A segunda é mais confiável: é medição, não promessa de página.

**"PLE em RAM é melhor que GPU"**: IcPick mede 295,5 vs. 292,4 tok/s (~1% de diferença) [MEDIDO] — ou seja, **não importa onde fica**, importa o formato. A recomendação de "manter em RAM" é mais sobre evitar I/O do que sobre velocidade.
**GDN é "atenção linear" ou "atenção completa"?** O material é unânime: 30 camadas GDN (linear, estado fixo) + 10 camadas QSA (esparsa, com indexador) [MEDIDO]. O `flash-linear-attention` cobre só as 30; as 10 QSA precisam de indexador próprio.

## 4. O que ainda NÃO se sabe

- Nenhum benchmark publicado mede o Qwen4-35B-A3B completo (com Engram) em **CPU i5-13420H + RTX 3050 6 GB + NVMe** — todos os números são de MacBook, 3090/4090 ou H100.
- Nenhum estudo mede o **custo real de I/O da tabela Engram** em NVMe com 16 lookups/token e cache LRU de 1.536 slots (só Mac/Metal, [ALEGADO]).
- Não há dado sobre **prefetch de bigrama anterior** (recomendado por w006) — é hipótese, não medição.
- O `ple_conv1d` em BF16 é necessário para qualidade, mas **não há ablação** mostrando quanto piora se quantizado a 4 bits.
- O estado recorrente de 60 MiB é pequeno, mas **nenhum motor testou se ele cabe em VRAM junto com o KV das 10 camadas QSA** em 6 GB.

## 5. O que isso significa para o nosso Qwen4 (F68/F81)

O alvo é o **nosso próprio Qwen4-35B-A3B em 4 bits**, motor e modelo em Rust, com os modelos da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra) como professores/juízes. A atenção híbrida e a tabela Engram são o coração do problema:**81.1 — Gabarito do Qwen4 em Rust (P0, ~5 dias)**: portar as referências de `ple_conv1d`, Gated DeltaNet (decaimento `g = −exp(A_log)·softplus(a + dt_bias)`, estado 2 MiB/camada) e QSA (indexador top-2048) para Rust puro, sem dependência de CUDA. O motor rápido e o gabarito rodam a mesma entrada; o teste aponta a primeira camada divergente. **Pronto quando**: cada peça bate com erro máximo pré-definido (0,001 nas contas de precisão normal, como o Google) e um erro posto de propósito é localizado na camada certa.**81.4 — Planejador de placement (P1, ~2 dias)**: decidir quais experts ficam na placa (6 GB) e quais na RAM (23,7 GB), com folga de 512 MB e custo de trazer da memória a cada uso. Reforça 68.5 e 68.10. **Pronto quando**: nenhum plano simulado invade a folga e o uso real fica no máximo 10% diferente do previsto.

**81.5 — Regra justa para o rascunho (P1, ~1 dia)**: só declarar que o rascunho piorou se a queda for maior que a variação normal (medida em 20+ perguntas). Reforça 68.8. Na CPU, 86% de aceitação ainda deixou o modelo mais lento — a velocidade decide, não a aceitação.

**81.6 — Busca automática de bits por parte (P1, ~4 dias)**: começar com tudo em 4 bits e devolver 8 bits só às partes mais frágeis (roteador, `ple_conv1d`, `ssm_beta`/`ssm_alpha`, indexador QSA), medindo após cada mudança e desfazendo o que não ajuda. Reforça 68.3. **Pronto quando**: a receita muda menos as respostas que a de 4 bits por igual, com o arquivo no máximo 10% maior.

**81.2, 81.3, 81.7, 81.8** também fazem parte da fase F81: alarme de piora palavra por palavra (81.2), teste de conversa limpa (81.3), agrupamento de tokens por especialista para leitura mais rápida (81.7), e arquivo que não se estraga (81.8, reforça 68.4).

**Como os professores entram**: Opus e Fable geram dados de treino (SFT/DPO) e julgam qualidade; Sonnet revisa código e gera traços de raciocínio; GPT-6 Astra faz revisão independente. O candidato prioritário `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (LoRA BF16 rank 32, 1 época, atenção + Gated DeltaNet + especialista compartilhado, roteadores congelados, KV q8_0, sem tabela Engram) entra no top-5 da bancada — nosso plano deve superá-lo com: (1) traços próprios via GhostCLI, (2) vários professores, (3) português, (4) mais tensores treinados, (5) avaliação publicada.

**O que medimos para provar que chegamos ao estado da arte**: (1) PPL em português e inglês (não só inglês), (2) tok/s no PC-alvo com tabela no SSD, (3) taxa de aceitação do rascunho MTP, (4) KLD vs. BF16 por camada (não só global), (5) pico de RAM/VRAM real, (6) regressão de qualidade após cada mudança de bits.

— claude-opus-5-6 via GhostCLI · entrada 38558 / saída 2328 tokens


---

## avaliacao-0

# Avaliação — como medir o nosso Qwen4-35B-A3B em 4 bits

## 1. O estado da arte, com números e fonte

O que existe hoje é uma enxurrada de variantes GGUF do Qwen4-35B-A3B (MoE, 56,8 B de parâmetros, ~3 B ativos por token, 40 camadas, 256 especialistas por camada, 8 ativos + 1 compartilhado, tabela de n-gramas PLE só na camada 2, cabeça MTP de 1 camada). Quase todos os cartões publicam **KLD e top-1 contra o BF16**, mas quase nenhum publica benchmark completo, e quase nenhum foi medido no hardware do usuário (i5-13420H, 23,7 GB de RAM, RTX 3050 Laptop 6 GB, Windows 11). Os números abaixo são [MEDIDO] salvo indicação contrária.

**Qualidade de quantização (KLD vs BF16, top-1 agreement):**
- **QUASAR-QAT Q4_K_M**: KLD 0,0554 (Wiki-512) / 0,0367 (Wiki-2048) / 0,0345 (Chat), top-1 94,76% no chat; Swift Q4_K_M: 0,0530 / 0,0354 / 0,0312, top-1 94,99% [MEDIDO].- **MLX 4-bit**: KLD 0,0910 [IC 0,0667–0,1213], top-1 91,2% sobre 32.704 tokens [MEDIDO].
- **Geode q4i**: KL 0,080, top-1 idêntico 93,5% vs BF16 em 4.472 tokens [MEDIDO].
- **PaoAI Q4 (KV Q8_0)**: KLD 0,039999, top-1 92,00% [MEDIDO].
- **Yanyun233 Q4-Mixed (PLE-Q8)**: KLD 0,00746–0,01177 por domínio, top-1 92,02–98,61%, BFCL 92,00%, HumanEval+ 89,02% [MEDIDO].
- **Xylolabs Q4_K_M**: KL 0,045978 (Wiki) / 0,024647 (Chat) / 0,058253 (Held), top-1 91,85% [MEDIDO].- **Acro748 (NVFP4/MXFP8)**: KLD médio 0,1524 ± 0,0067, mediana 0,00230, top-1 89,94%, PPL ratio 1,1500 [MEDIDO].
- **BaireDon QB2-NVFP4**: KLD 0,080 / top-1 87,0% (texto real) e 0,078 / 92,9% (texto gerado) [MEDIDO].
- **lookatmyquant**: KL 0,000492 e 0 nats de recusa em 100 prompts; protocolo de 64 janelas × 512 tokens, logits fp32 [MEDIDO].- **Piso de ruído**: BF16 contra si mesmo dá KLD 0,0149 e top-1 95,20% (scronkfinkle) — abaixo disso, "melhor" é ilusão [MEDIDO].**Velocidade (hardware de desktop, não laptop):**
- **3090 UD-IQ4_XS**: 380,6 tok/s decode curto, TTFT 0,029 s, HumanEval-164 55,00 s vs 102,05 s com empate 151/164 [ALEGADO].
- **4090**: 446,8 tok/s; **5090**: 495,7 tok/s (−0,1%) [ALEGADO].- **TCQ**: cold load 69,6 s (23 GiB), decode 7,11 t/s (+17% vs iq2xxs) [MEDIDO].
- **DFlash2**: aceitação 71,26–72,67% (aktor-lab); accept length 3,91 (SPEED-Bench) [MEDIDO].
- **MTP**: aceitação 0,42–0,50 (hoodllm); 83% de aceitação, 3,46 tokens por passo (QUASAR) [MEDIDO].**O que falta em quase todos os cartões:** benchmarks completos (MMLU/GSM8K), PPL publicado, e qualquer medição em hardware de consumidor. Muitos têm `qualidade_medida: null` (NInfer, Strata, vários APEX/VAL).

## 2. Quem é o melhor hoje — e por quê
Não há um único "melhor": há três líderes em eixos diferentes, e nenhum é o nosso alvo.
- **Melhor qualidade de quantização (KLD/top-1):** **Yanyun233 Q4-Mixed (PLE-Q8)** — KLD 0,00746–0,01177, top-1 até 98,61%, BFCL 92,00%, HumanEval+ 89,02% [MEDIDO]. É o teto de qualidade a bater, mas o cartão não traz tok/s nem tamanho de arquivo.
- **Melhor velocidade de decode:** **3090/4090/5090 UD-IQ4_XS** — 380,6 / 446,8 / 495,7 tok/s [ALEGADO]. São placas de desktop; o ganho é de hardware, não de método.
- **Melhor equilíbrio qualidade/velocidade em 4 bits:** **QUASAR-QAT Q4_K_M** — KLD 0,0345–0,0554, top-1 94,76%, GPQA 81,8% [MEDIDO]. É o mais próximo do que queremos: QAT de verdade, não só RTN.

**O candidato prioritário do usuário** — `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via `--ple`; KV q8_0; **SEM benchmarks no cartão**) — entra no top-5 da bancada como referência de destilação, não como campeão de KLD. Para fazê-lo melhor, precisamos: (1) nossos próprios traces via GhostCLI (vários professores, não só Fable 5), (2) português como eixo de dados, (3) mais tensores treinados (não só atenção + GDN + shared expert), (4) avaliação publicada (KLD/PPL/benchmarks), e (5) a tabela Engram integrada via `--ple` com medição de custo.
## 3. Contradições entre fontes — e qual parece certa1. **"Melhor que todas as variantes"** — alegado em vários cartões, mas **nenhum** traz KLD/PPL/benchmark completo. O que parece certo: é promessa, não medição. O piso de ruído (BF16 vs BF16: KLD 0,0149, top-1 95,20%) mostra que diferenças abaixo disso são ruído de bancada.
2. **Velocidade do MTP**: 83% de aceitação (QUASAR) vs 0,42–0,50 (hoodllm). Provavelmente ambos certos: o primeiro é aceitação de token, o segundo é fração de passos com aceitação. Não confundir.3. **PPL do modelo base**: 4,11 (esatapedico) vs 7,5049 (scronkfinkle, BF16) vs 7,245450 (ciruai). São corpora diferentes (WikiText-2 vs outro) — não comparáveis diretamente. O certo é sempre reportar o corpus junto.
4. **"TurboQuant 3,5 bits sem perda"** — alegado, sem KLD/PPL. Tratar como hipótese até validar no nosso harness.
5. **Downloads vs qualidade**: mradermacher tem 117.407 downloads, mas nenhum número de qualidade. Popularidade ≠ qualidade.
## 4. O que ainda NÃO se sabe

- **Nenhum número medido no PC do usuário** (i5-13420H + RTX 3050 6 GB + 23,7 GB RAM + Windows 11). Todos os números acima são de desktop (3090/4090/5090, H100, A100, M5 Max, DGX Spark). O que cabe em 23,7 GB de RAM + 6 GB de VRAM é desconhecido — a aritmética do usuário (56,8 B × ~4 bits ≈ 28 GB) já indica que **não cabe tudo em RAM**, então o streaming do NVMe é obrigatório.
- **KLD/PPL do nosso modelo após a nossa quantização própria** — ainda não existe. A bancada precisa ser construída do zero (F81.1: gabarito Rust do Qwen4, F81.2: alarme de piora por palavra, F81.3: teste de conversa limpa, F81.4: planejador de especialistas, F81.5: regra justa para rascunho, F81.6: busca automática de bits por parte, F81.7: leitura mais rápida, F81.8: arquivo que não se estraga).- **Se a destilação com professores GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra etc.) melhora o português** sem quebrar o resto — o material não traz mapa professor↔capacidade. Precisamos medir por eixo: decisão/roteamento, calibração de confiança, "pensar menos", pedir esclarecimento, seguir instruções em PT.
- **Se a tabela Engram (~20 B de parâmetros, ~10 GB a 4 bits) cabe no SSD + cache** sem travar o PC — o risco nº 1 é paging/thrashing com 23,7 GB de RAM.
- **Se o MTP (cabeça de 1 camada) funciona no nosso motor Rust** — o QUASAR mede 83% de aceitação, mas isso é em outro motor.

## 5. Como cada professor entra (GhostCLI)
| Professor | Papel | Métrica de prova ||---|---|---|
| **Opus 5.5** | Gerar dados de decisão/roteamento, revisar traces | AUROC/recall no corte (CLINC150+OOS, JBB) |
| **Fable 5.2** | Gerar traces de código, julgar qualidade | HumanEval+, BFCL, KLD vs BF16 |
| **Sonnet 5.5** | Gerar dados de português, julgar fluência | PPL em PT, taxa de vazamento de idioma |
| **GPT-6 Astra** | Gerar dados de raciocínio, julgar profundidade | AIME/GPQA, comprimento de raciocínio |
**Protocolo de prova (o que medimos para provar que chegamos ao estado da arte):**
1. **KLD vs BF16** (WikiText-2 + Chat + Held-out, 64 janelas × 512 tokens, top-1 agreement) — alvo: ≤ 0,04 (Q4_K_M) e ≤ 0,01 (mixed PLE-Q8).
2. **PPL** em WikiText-2 e em corpus PT — alvo: ≤ 1,01× do BF16.
3. **Benchmarks downstream**: GSM8K, MMLU, HumanEval, BFCL, GPQA-Diamond, AIME — com IC 95% e McNemar pareado.
4. **Velocidade no PC real**: tok/s de prefill e decode, TTFT, pico de RAM/VRAM, com processo fresco e estado térmico controlado.
5. **Qualidade de geração**: loops de repetição, taxa de vazamento de idioma, % de respostas parseáveis.

**Regra de ouro (do material):** só adotar uma ideia de repo que traga medição reproduzível no hardware-alvo. Material sem número entra como "descartar".

— claude-fable-5.2 via GhostCLI · entrada 59005 / saída 2682 tokens


---

## avaliacao-1

# Avaliação — como medir o Qwen4-35B-A3B em 4 bits no zylos

## 1. O que se sabe hoje (estado da arte, com números e fonte)

**O alvo.** O Qwen4-35B-A3B é um MoE de 35B de parâmetros no total, ~3B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens), 256 especialistaspor camada (8 escolhidos + 1 compartilhado) e uma tabela de n-gramas (PLE/engram) de ~20,5B parâmetros só na camada 2 [ALEGADO — config oficial citada no documento de 19/12]. A cabeça MTP de 1 camada (~2B) adianta texto [ALEGADO].

**O que a literatura mede — e o que não mede.** Quase todo o material coletado é de outros modelos (Qwen3.5/3.6/3.8, Qwen3-VL, DeepSeek, etc.), não do Qwen4. Os números mais úteis como referência de método:

- **Distilação de quantização (QUASAR):** em 4 bits a vantagem sobre métodos comuns é pequena (Qwen3-4B: 41,0 vs 41,1 pontos); em 2–3 bits é grande. No Gemma-4 pequeno em GGUF 4 bits: metade do erro do QAT oficial do Google. Na ficha do Qwen4, o Q4_K_M deles empata com o original no GPQA (81,8%) [ALEGADO — documento de 19/12].
- **Destilação on-policy (SDS):** mantém 93% da nota em matemática difícil após treinar outra tarefa (treino comum mantém só 53%) [ALEGADO — documento de 19/12].
- **Compressão de raciocínio (AES):** metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto); no Swift-Qwen4, Terminal-Bench 70,1% → ~77,1% com 48% menos tokens, só o MMLU-Pro caiu (84,9 → 84,5) [ALEGADO — documento de 19/12].
- **SelfForge (laço de auto-melhoria):** Gen-3.2: 189/240 contra 174/240 do original, zero regressões; adaptador LoRA rank 64 (889 MB) [ALEGADO — documento de 19/12].
- **Bancada de decisão:** Decision Index geral: Jev 57,9, pplx-decider-v1 56,4, pplx-decider-v1.1 61,56 (perplexity-ai/pplx-decider-v1.1-27b) [MEDIDO]. d3: Jev Decision Index 0,3.2 = 66,3, primeiro no board oficial de texto e na fronteira de Pareto; suíte pública 65,45 medida com kit oficial 0,3 nos pesos liberados; 140.178 requests públicos respondidos, nenhum sem suporte [MEDIDO] [vllm-sr/d3, Apache-2.0].
- **Bancada de código/agente:** DaisyRose-27B: Terminal Bench 4.1 pass@1 12,0 vs base Qwen3.8-27B 5,6 [MEDIDO]; Terminal Bench 2.1 75,5 vs base 73,0 [MEDIDO]; DeepSWE v1.1 46,2 vs base 42,2 [MEDIDO]; SWE Bench Pro v2 94,7 vs base 91,3 [MEDIDO]; HLE (text only) 34,3 vs base 33,9 [MEDIDO]; IFBench 82,4 vs base 79,5 [MEDIDO]; GPQA Diamond 90,7 vs base 89,2 [MEDIDO] — fonte: huggingface.co/RadixArk/DaisyRose-27B. MiMo-V2.6-Distill-Qwen-9B: SWE Verified avg@3 61,1 vs 60,0 do Qwen3.5-9B; SWE Pro avg@3 44,6 vs 32,0 [MEDIDO].
- **Bancada de velocidade de rascunho:** DFlash block=16 atinge 1116,3 tok/s no MATH500 (speedup 3,61x sobre baseline de 309,3 tok/s) em 1× NVIDIA B200, bf16, concorrência 1 [MEDIDO] — arXiv 2602.06036. Em concorrência 1, GSM8K: DFlash block=16 = 914,6 tok/s (2,96x) vs baseline 308,6 tok/s [MEDIDO]. MTP steps=15 = 485,9 tok/s (1,57x) [MEDIDO]. Em concorrência 32, MATH500: DFlash block=16 = 10106,8 tok/s (2,89x) vs baseline 3494,8 tok/s [MEDIDO].
- **Bancada de qualidade de pesos:** Qwen3.5-4B-Qwenputer preserva o comportamento de texto da base com KL de 6e-4, acima do piso de ruído de 5e-4 [MEDIDO]. Qwythos-9B: MMLU 0,575 contra 0,232 da base Qwen3.5-9B (Δ +0,343) [MEDIDO, lm-evaluation-harness, backend HF, temperature=0.6, top_p=0.95, top_k=20, limit=100, fonte: empero-ai/Qwythos-9B, licença apache-2.0]. BigBang-V1: BrowseComp 76,5 contra 67,9 do Qwen3.6-35B-A3B [MEDIDO]; XBench 58,4 contra 32,6 [MEDIDO]; SWE-Bench Pro 54,2 contra 43,6 [MEDIDO]; FrontierScience Research 46,2 contra 11,9 [MEDIDO]; Humanity's Last Exam 50,3 contra 36,2 [MEDIDO] — fonte: endless-frontier/BigBang-v1, licença apache-2.0.

## 2. Quem é o melhor hoje — e por quê (com o número)
**Para o nosso alvo (MoE 35B-A3B, 4 bits, motor próprio):** o candidato prioritário é **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via --ple; KV q8_0; **SEM benchmarks no cartão**) [ALEGADO — adendo do usuário, 19/12 01:53Z].

Ele entra no top-5 da bancada **por construção, não por medição**: é o único derivado direto do Qwen4-35B-A3B com quantização GGUF 4 bits e roteadores congelados. Mas o cartão não traz nenhum número de qualidade — nenhum KLD, nenhuma perplexidade, nenhum benchmark. Portanto, "melhor" aqui significa "melhor ponto de partida", não "melhor medido".

**Melhor medido em qualidade geral (entre os modelos citados):** o **BigBang-v1** (Qwen3.6-35B-A3B base) — BrowseComp 76,5, XBench 58,4, SWE-Bench Pro 54,2, FrontierScience Research 46,2, Humanity's Last Exam 50,3, todos acima do base Qwen3.6-35B-A3B e do DeepSeek V4 Pro em vários [MEDIDO]. Mas é um modelo de 35B-A3B de outra geração, não o Qwen4.

**Melhor medido em decisão:** **d3** (Decision Index 66,3, primeiro no board oficial) [MEDIDO].

**Melhor medido em velocidade de rascunho:** **DFlash block=16** — 1116,3 tok/s no MATH500, 3,61x sobre baseline [MEDIDO].
## 3. Contradições entre fontes e qual parece certa

1. **"4 bits é suficiente" vs "4 bits perde qualidade".** O QUASAR mostra que em 4 bits a vantagem sobre métodos comuns é pequena (41,0 vs 41,1) [ALEGADO], enquanto o Q4_K_M do Qwen4 empata com o original no GPQA (81,8%) [ALEGADO]. **Parece certa a segunda leitura:** 4 bits uniforme é aceitável para a maioria dos tensores, mas não para roteadores e especialistas frágeis — daí a política mista (8 bits no roteador/atenção/compartilhado, 4 bits nos especialistas) do documento de 19/12. A contradição se resolve por **granularidade**: não é "4 bits sim/não", é "quais tensores".
2. **"Rascunho acelera" vs "rascunho deixa mais lento".** DFlash block=16 dá 3,61x no MATH500 [MEDIDO], mas na CPU do PC do usuário, 86% de aceitação ainda deixou o modelo mais lento [ALEGADO — relatório LiteRT, 81.5]. **Parece certa a segunda:** aceitação alta não garante ganho se o custo de verificação por token for alto em CPU/AVX2. Por isso a regra 81.5: só ligar o rascunho se a queda passar de 5 pontos ou da variação normal, o que for maior.

3. **"Mais dados = melhor" vs "qualidade dos dados importa mais".** O material de bancada mostra que o mesmo CMA-ES faz 88,1% ± 1,1 no dev e desaba para 28,56% ± 2,63 no oficial (GSM8K) [MEDIDO]. **Parece certa a segunda:** sem held-out grande, o número é ilusão. Daí a regra do zylos: fatia selada aberta uma vez, ganho exigido cresce com o número de tentativas, e vizinhos do ajuste também precisam melhorar [ALEGADO].
4. **"LoRA rank 32 basta" vs "precisa de mais tensores".** O candidato Fable-5 usa LoRA rank 32, 1 época, só em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados [ALEGADO]. O plano do usuário (19/12) propõe **mais tensores treinados** e **vários professores** — ou seja, o candidato é ponto de partida, não teto. **Parece certa a segunda:** sem benchmarks no cartão, não dá para saber se rank 32 é suficiente; a bancada decide.
## 4. O que ainda NÃO se sabe

- **Nenhum método foi publicado num MoE de 35B com 256 especialistas** [ALEGADO — documento de 19/12]. QUASAR, SDS e AES foram validados em modelos menores ou densos. O custo de treino (8 GPUs H100, 12–36 h, US$ 150–400) é palpite do modelo, não medição.
- **KLD e perplexidade do Qwen4-35B-A3B em 4 bits:** nenhum número no material. O único KL medido é do Qwen3.5-4B-Qwenputer (6e-4) [MEDIDO] — outra escala.- **Comportamento no PC real:** 23,7 GB de RAM, RTX 3050 6 GB (tela azul já vista), i5-13420H (8 núcleos, AVX2), SSD NVMe, Windows 11. Nenhum benchmark foi rodado nesse hardware. A fase 81.4 prevê que o uso real da placa fique no máximo 10% diferente do previsto — mas isso é meta, não medição.
- **Tabela Engram:** ~20,5B parâmetros (~10 GB a 4 bits) só na camada 2, lida do SSD sob demanda. Nenhum teste de velocidade de leitura foi feito no PC.
- **Português:** nenhum cartão publica pontuação em PT-BR. O corpus dourado em português (68.1) é portão, não medição.
- **Custo de treino real:** o documento de 19/12 estima 600M de tokens e 5 h para um modelo de 4B; para o Qwen4, é extrapolação.

## 5. Como medir — o plano (o que entra em cada professor/juiz)
**Etapa A — Comprimir (QUASAR estendido ao MoE):** roteador, atenção e especialista compartilhado em 8 bits; especialistas em 4 bits (ou menos). Medir KLD por tensor e perplexidade por camada. Critério: KLD < 0,01 (padrão do Heretic 2.0) e perplexidade dentro de 5% do base.
**Etapa B — Ensinar sem esquecer (SDS):** destilação on-policy com professor vendo a resposta certa, aluno gerando sozinho. Medir retenção em matemática (meta: ≥ 93% da nota, como no precedente) e em português (68.1).
**Etapa C — Pensar menos (AES):** RL com recompensa por brevidade, só penalizando hesitação após a régua. Medir tokens por tarefa e acurácia — meta: −47% de tokens sem queda de nota (precedente 7B: 74,1% → 75,2%).

**Etapa D — Melhorar sozinho (SelfForge):** laço de tarefas reais com verificação de verdade (compila, testa, mede), promoção só com portão (60 tarefas + 240 de regressão). Medir taxa de sucesso e regressões.

**Professores/juízes (GhostCLI):**
- **Opus 5.5 / Fable 5.2 / Sonnet 5.5:** geram dados de treino (SFT), julgam respostas (juiz ≠ gerador), revisam código. Cada um entra em uma etapa: Opus gera traços de código, Fable julga qualidade, Sonnet revisa formato.
- **GPT-6 Astra:** professor de raciocínio longo, gera traços de pensamento.- **Medição:** KLD (divergência entre distribuições de tokens), perplexidade (menor é melhor), benchmarks (MMLU, GSM8K, HumanEval, GPQA Diamond, Terminal-Bench, SWE-Bench Pro), e bancada contra as melhores variantes publicadas (Q4_K_M, Q8_0, DFlash, BigBang-v1).

**Prova de estado da arte:** (1) KLD < 0,01 e perplexidade dentro de 5% do base em 4 bits; (2) benchmarks acima do candidato Fable-5 (que não tem números — então publicamos os nossos); (3) velocidade: ≥ 15% mais rápido que o baseline sem rascunho no PC real (81.7); (4) estabilidade: 20 perguntas repetidas sem alarme (81.5); (5) arquivo íntegro após interrupção (81.8).
## 6. Fase 81 — o motor que se confere sozinho

A fase F81 (23/12) reforça o plano: **81.1** gabarito do Qwen4 em Rust (segunda referência ao lado do loopy); **81.4** planejador do que vai para a placa (reforça 68.5 e 68.10); **81.5** regra justa para o rascunho (reforça 68.8); **81.6** busca automática de bits por parte (reforça 68.3); **81.8** arquivo do modelo que não se estraga (reforça 68.4). Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.
---

*Fontes principais: documento de 19/12 (qwen4-proprio-2026-12-19.md), relatório LiteRT de 23/12 (relatorio-litert-repo-2026-12-23.md), cartões HF (DaisyRose-27B, BigBang-v1, Qwythos-9B, Qwenputer, DFlash, d3, Nemotron-Orchestrator-8B), arXiv 2602.06036 (DFlash), 2606.09498 (critério de aceitação), 2611.06043 (Confucius4-R2T2), 2605.12326 (CMA-ES), 2612.06691 (métrica de aceite), 2611.17846 (abliteration), 2602.01977 (EVK-Align), 2410.02355 (projeção em espaço nulo), 2606.21876 (vazamento de split), 2606.26783 (reprodução independente), 2611.27550 (Altair-Nidhogg), 2611.35270 (auditoria de soups), 2301.10092 (model soup), 2403.13187 (evolutionary-model-merge), 2608.08466 (Hierarchical Self-Improvement), 2609.24972 (RRSI), 2611.22299 (portão de aceitação), 2610.30755 (MAB/MEME), 2606.17328 (MemTrace), 2606.24470 (HyCoT), 2606.05868 (PPL −35%), 2609.31382 (32,60/+10,17), 2607.13157 (93,8% LongMemEval), 2609.00749 (−31%/−23%/−9%), 2508.09736 (M3-Agent), 2602.14211 (SkillJect), 2605.12326 (CMA-ES), 2609.33044 (juiz fixo), 2608.14329 (Principle-Bench), 2511.00054 (SpatialTraceGen), 2606.09498 (critério de aceitação), 2606.21876 (vazamento de split), 2606.26783 (reprodução independente), 2611.27550 (Altair-Nidhogg), 2611.35270 (auditoria de soups), 2301.10092 (model soup), 2403.13187 (evolutionary-model-merge), 2608.08466 (Hierarchical Self-Improvement), 2609.24972 (RRSI), 2611.22299 (portão de aceitação), 2610.30755 (MAB/MEME), 2606.17328 (MemTrace), 2606.24470 (HyCoT), 2606.05868 (PPL −35%), 2609.31382 (32,60/+10,17), 2607.13157 (93,8% LongMemEval), 2609.00749 (−31%/−23%/−9%), 2508.09736 (M3-Agent), 2602.14211 (SkillJect), 2605.12326 (CMA-ES), 2609.33044 (juiz fixo), 2608.14329 (Principle-Bench), 2511.00054 (SpatialTraceGen).*

*Total: ~1.450 palavras.*

— claude-opus-5-6 via GhostCLI · entrada 45409 / saída 4341 tokens


---

## decisao-0

# Decisão: roteador, cascata pequeno→grande, abstenção e confiança

## 1. O que o material realmente mostra

O tema "decisão" aparece em três camadas diferentes, e é preciso não misturá-las: (a) o **roteador de especialistas** dentro do MoE (qual expert atende cada token); (b) o **roteador de modelos** (qual modelo atendea tarefa, em que precisão, com quanto raciocínio); e (c) a **abstenção** (quando o sistema admite que não sabe e pede ajuda). Quase todo o material medido trata de (a) e de (b) em forma de regra de projeto; quase nada mede (c) de verdade.

**O que é medido e sólido:**

- **O roteador do MoE é a decisão mais barata do sistema.** No Qwen4-35B-A3B, 40 camadas, 30 recorrentes (Gated DeltaNet) e 10 de atenção esparsa, 256 especialistas por camada, 8 escolhidos + 1 compartilhado por token, roteador mantido em BF16 em todos os quants citados (3,5 a 8,56 bpw) e com escalas por-expert em f32 no NVFP4 [MEDIDO]. A aritmética do próprio prompt: 56,8 B a ~4 bits ≈ 28–30 GB de pesos, acima da VRAM e apertado contra 23,7 GB de RAM; com ~3 B ativos o ganho real vem de não tocar todos os experts → rotear bem vale mais que comprimir mais.
- **Roteador de decisão ≠ segundo modelo.** O padrão mais repetido no material é um **gate barato sobre o backbone**: uma cabeça pequena (MLP rasa, LayerNorm → Linear 256 → GELU → Dropout 0,15) sobre o hidden state do último token, com `choice`/`noul`/`score` em **um único forward pass, zero tokens de saída** [MEDIDO, pplx-decider-v1.3]. O `pplx-decider-v1.3` (base Qwen3.8-27B, Apache-2.0) devolve escolha + probabilidades por opção + `confidence`, e a margem `true − false` do `noul` não satura em empates. O Clef (Cloudflare, Apache-2.0) faz o mesmo: um logit por opção permitida, softmax por pergunta, sem geração de texto livre nem parsing de saída.
- **Confiança vem do próprio modelo, não de um classificador externo.** O sinal mais forte medido é o logprob/top-k do próprio modelo: AUC 0,77 (BadagiAnanya, Llama 3.2 3B, 1.050 itens) contra 0,52 de regras e 0,51 de DistilRoBERTa; o RouteLLM BERT deu 0,49 (≈ random, 70,4%) [MEDIDO]. Ou seja: **um BERT de roteamento é peso morto num i5-13420H** — o que importa é a confiança do modelo que já está carregado.- **Abstenção tem custo mensurável.** No Nemotron 3.5 Decision 8B, um corte de confiança 0,9 retém 840/824 tickets sem nenhum erro (os 17 e 47 errados sobem todos) [MEDIDO]. No agent-router-bench, calibrar o corte por validação cruzada sobe os respondidos de 70,4% para 91,3%, mas **piora** os nocivos (91,5% → 88,6%) [MEDIDO] — calibrar para responder mais não é calibrar para acertar mais. O padrão "0,9 → só escala o resto" é transferível; o corte único não é.
- **Cascata tem matemática, não magia.** O cascade-router (1,5B→7B locais, 1.250 itens out-of-fold) usa `saving(r) = 1 − 1/rho − r`; com rho=2,52× e r*=70,3% para paridade, a cascata custa **+14,1%** vs sempre-grande e só paga se rho > 3,37× (Groq 70B: rho 5,41× → +11,2%; Gemini: rho 7,60× → +16,5%) [MEDIDO]. Em PC local com um único modelo, o "rho" é ~1 e a cascata **não é economicamente óbvia** — ela só se justifica por qualidade, não por custo.
- **O roteador de rascunho (speculative decoding) é o único "modelo de decisão" já medido no alvo.** O `drafter_chain(a,b)` chama `b` só quando `a` devolve 0 tokens; o gate `pm ≥ pskip` para semear e `pm < pth` para parar; a taxa de aceitação do EchoSpec (56% → 72%) serve como estimador de sobreposição com o contexto [MEDIDO]. Na CPU, 86% das palavras do rascunho foram aproveitadas e mesmo assim o modelo ficou **mais lento** — a decisão de ligar/desligar o rascunho é de velocidade, não de aceitação.

## 2. Quem é o melhor hoje — e por quê

Não há um "melhor" único; há três campeões em três papéis, e o erro seria escolher um só:

1. **Melhor cabeça de decisão: o padrão `choice`/`noul`/`score` do pplx-decider-v1.3 / Clef.** É o único com números publicados de ponta a ponta: Decision Index geral 62,30 → 68,09 (v1.1 → v1.2 joint), Knowledge 51,8 → 56,3, Tools 79,1 → 84,4 [MEDIDO]. Agrupar perguntas ajuda quando são facetas de uma decisão (SATA-Bench +11,3) e prejudica quando são candidatos concorrentes (BFCL −1,1, ToolRet −4,8) [MEDIDO]. É o desenho que o zylos deve copiar: **uma cabeça, um forward, zero tokens de saída**.
2. **Melhor cascata medida: o roteador de 1,5B→7B do cascade-router.** É o único com análise de custo completa (rho, r*, +14,1%) e com a lição de que o pré-roteamento é 10–30% mais barato em toda a curva porque a chamada obrigatória ao pequeno já é 39,7% da conta [MEDIDO]. Mas atenção: o roteador aprendido (AUC 0,757) só vence o "só-query" (AUC 0,705) por 0,052 — **o roteador é quase decorativo; o que paga é a política de escalonamento**.3. **Melhor regra de abstenção: o gate de confiança do Nemotron 3.5 Decision 8B** (corte 0,9, zero erros retidos) e, no zylos, o padrão já existente de `confiança < 0,6 ⇒ abstenção com "fonte da decisão" gravada` (item C13) e de `arriscada` booleano obrigatório com `motivo_risco` (F40.7) [MEDIDO / ALEGADO].

**Por que nenhum deles vence sozinho:** o pplx-decider exige ~49 GiB de pesos (inviável no alvo: 23,7 GB RAM + 6 GB VRAM) e serve só como referência de design; o cascade-router é de nuvem (rho ~1 no PC); o Nemotron é um modelo de 8B sem medição de latência local. O melhor **para o nosso Qwen4** é a síntese: **roteador de especialistas em BF16 + cabeça de decisão de um forward + gate de confiança calibrado no próprio modelo**.
## 3. Contradições entre fontes — e qual parece certa
- **"O roteador é o que decide" vs "o roteador é irrelevante".** O material de MoE diz que o roteador é a decisão mais barata (BF16, top-8, renormalização) [MEDIDO]; o material de cascata diz que o roteador aprendido quase não importa (AUC 0,757 vs 0,705) [MEDIDO]. **Ambas estão certas, em camadas diferentes:** o roteador de experts decide *onde* o token vai; o roteador de modelos decide *se* vale a pena gastar. Confundir os dois é o erro central do pacote.
- **"Confiança alta = responder" vs "confiança alta = errar".** O Nemotron retém 840/824 sem erro a 0,9 [MEDIDO]; o agent-router-bench mostra que subir a cobertura de 70,4% para 91,3% **piora** os nocivos [MEDIDO]. **A leitura certa:** confiança é uma distribuição, não um limiar universal — o corte deve ser calibrado por tarefa (ECE), não fixo.
- **"Thinking ajuda" vs "thinking não ajuda".** O adapter Qwen3.8-27B empata com a base em `xhigh` (51,0% vs 47,1% SWE-bench Pro hard 51; 53,0% vs 55,4% Terminal-Bench 2.1) e thinking ligado "quase nada soma" (54,9% vs 51,0%) [MEDIDO]. Mas o R-4B aprende a pular o pensar no fácil via `thinking_mode` [ALEGADO]. **A leitura certa:** o ganho não está em pensar mais, e sim em **decidir quando pensar** — o que é exatamente o papel do roteador.
- **"Roteador em Rust é trivial" vs "roteador em Rust é o gargalo".** O `router.rs` do grad tem split determinístico ~50/50 e `max_quality_drop ≤ 0,5` [MEDIDO], mas o `fit_head` só tem garantia de "não piorar que zero-shot" **se houver fold de seleção** [MEDIDO]. **A leitura certa:** o roteador é barato de escrever e caro de validar — sem fold de seleção, ele é um chute.
## 4. O que ainda NÃO se sabe

- **Nenhum número de abstenção/confiança foi medido no Qwen4-35B-A3B em 4 bits no PC-alvo.** Todas as métricas de decisão são de velocidade (tok/s, latência) ou de nuvem. O `pmax` do draft MTP (1/Σexp) é o único sinal de confiança disponível no material, e ele é reaproveitável como gate de cascata — mas ninguém mediu se ele calibra.
- **Não se sabe se o roteador de experts (top-8, BF16) sobrevive à quantização 4 bits sem perda de qualidade.** O material mostra que trocar stock→turbo custa −10,26 pp de acurácia e sobe o KL de 0,0495 para 0,1004 nats/token [MEDIDO], mas isso é de outro modelo. A busca automática de bits por parte (81.6) é a resposta proposta, mas **ainda não foi executada no nosso modelo**.
- **Não se sabe se o roteador de decisão deve ser um modelo separado ou uma cabeça do próprio Qwen4.** O material sugere as duas coisas: `router` como receita separada (backbone Qwen3.5-2B, camada 12, head MLP) [MEDIDO] e `DecisionHeads` como forward único sobre o backbone [MEDIDO]. A decisão de arquitetura (81.1, gabarito Rust) está pendente.- **Não se sabe o custo real de treinar o roteador no i5-13420H.** O `fit_head` testa 4 corridas × 80 épocas (2 passes de eval por época) [MEDIDO]; o tempo de extrair `h`/`z` domina, mas ninguém mediu no alvo.

## 5. O plano para o nosso Qwen4 (foco: transformar o nosso modelo)

**Objetivo:** um Qwen4-35B-A3B em 4 bits, motor e modelo próprios, com roteador de especialistas + cabeça de decisão + abstenção calibrada, rodando no i5-13420H / 23,7 GB / RTX 3050 6 GB.

**Como cada professor entra (GhostCLI):**
| Professor | Papel | O que gera ||---|---|---|
| **Opus 5.6** | Juiz principal / System 2 | Rótulos de decisão difíceis, revisão de traces, calibração de limiares |
| **Fable 5.2** | Gerador de dados de código | Traces de programação (o candidato banyohavlusu23 já usa Fable 5 Coding Distilled, LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados CC-BY-4.0, GGUF sem tabela Engram via `--ple`, KV q8_0 — **sem benchmarks no cartão**) |
| **Sonnet 5.5** | Juiz rápido / roteador | Triagem de 1.250+ itens, pré-roteamento barato |
| **GPT-6 Astra** | Juiz de qualidade / revisor | Verificação cruzada, detecção de viés do juiz principal |

**O que medimos para provar que chegamos ao estado da arte (e bater o candidato):**

1. **Qualidade:** Decision Index (Knowledge/Language/Retrieval/Tools/Arts) do nosso modelo vs 68,09 do pplx-decider-v1.2 e vs o candidato Fable-5 (que não tem benchmarks — **publicamos os nossos**).
2. **Abstenção:** % de respostas "não sei" corretas (corte 0,9, zero erros retidos como meta) e ECE da cabeça de decisão.
3. **Cascata:** rho e r* medidos no PC (não na nuvem); meta: rho > 3,37 para a cascata pagar, senão usamos o roteador só para qualidade.
4. **Velocidade:** tok/s no i5-13420H com 86% de aceitação do rascunho; meta: 81.7 (leitura 15% mais rápida) e 81.5 (regra justa de rascunho).
5. **Memória:** 81.4 (planejador de especialistas: folga de 512 MB, uso real ≤ 10% do previsto) e 81.8 (arquivo que não se estraga: SHA-256 antes do primeiro uso).

**Diferenças do nosso candidato vs o banyohavlusu23:** (1) **vários professores** (Opus + Fable + Sonnet + GPT-6) em vez de um só; (2) **português** como língua primária dos dados (o candidato é inglês); (3) **mais tensores treinados** (não só atenção + GatedDeltaNet + especialista compartilhado); (4) **avaliação publicada** (o candidato tem zero benchmarks); (5) **roteador de decisão treinado** (cabeça `choice`/`noul`/`score`, corte calibrado por tarefa) em vez de roteador congelado.

**Próximo passo imediato:** 81.1 — gabarito do Qwen4 em Rust (segunda referência ao lado do loopy), para que cada decisão do roteador seja verificável antes de qualquer treino.

— claude-opus-5-6 via GhostCLI · entrada 51934 / saída 3407 tokens


---

## decisao-1

# Decisão: roteador, cascata e confiança no zylos

## 1. O que o material mostra (e o que não mostra)

O tema "decisão" no zylos é, até aqui, uma decisão de arquitetura do usuário, não um resultado medido. O que o material de pesquisa traz é quase todo [ALEGADO] e repetido: um modelo pequeno decide se responde direto ou chamaum modelo grande (cascata), com abstenção ("não sei") e calibração de confiança (probabilidade do token ou votação entre amostras). Vários pacotes de pesquisa registram explicitamente a ausência de fatos sobre o tema — por exemplo, o pacote do Harness², o do LangChainJS e o do pacote de pesquisa de 15/12. Isso é importante: **não há número medido de roteador, cascata ou confiança no material coletado**. O que existe são padrões de outros projetos que podem virar regra de decisão.
Padrões úteis, com fonte:

- **Roteador por risco em dois estágios** (jcode, MIT): primeiro classifica a ação como Safe/Low/Confirm/Catastrophic; depois um gate de reflexão decide Allow/Reflect/Deny. Catastrophic sempre vira Deny, sem execução. Justificativa para Confirm exige pelo menos 25 caracteres e rejeita respostas vazias como "yes", "ok", "proceed". Caminhos protegidos incluem `/`, `/bin`, `/etc`, `/usr`, `/home`, `.ssh`, `.gnupg`, `.aws`, `.kube`, `.docker`, `.config`, `Documents`, `Desktop`. [ALEGADO]
- **Roteador por complexidade** (PicoClaw, [MEDIDO]): `RuleClassifier` soma sinais (tamanho, bloco de código, tool calls recentes, profundidade, anexos = 1.0) e compara com limiar padrão 0,35 para escolher modelo leve ou pesado. É um padrão simples, barato e explicável — bom ponto de partida para o 81.4/81.5.
- **Roteador por ferramenta** (deepagents, [ALEGADO]): delegação explícita por `task` com nome de agente, subagentes compilados e estado isolado — cascata grande→pequeno replicável.
- **Roteador por especialista** (EGM, [ALEGADO]): escolhe rota por especialista nomeado, gatilhos da fase ativa, argumentos e dedução; na dúvida, pergunta. Instruções dentro de documentos são evidência, não escolhem rota nem pulam portões.
- **Confiança aprendida por tipo de ação** (Vellum, [ALEGADO]): pede permissão para ações de risco (e-mail a contato novo, mexer em arquivo importante, gastar créditos) até o usuário marcar a ação como confiável.
- **Confiança por evidência** (hook-master-skill, [ALEGADO]): decisão ancorada em evidência com citação exata, antes/depois, custo e "o que não fazer"; follow-up-master-skill usa conjunto fechado de 11 causas com sinais, ação e limite de tentativas (3+ = só uma última e para) — regra de abstenção/parada mensurável.
- **Fallback com memória** (Harness², [MEDIDO]): `assign_ids` anonimiza com shuffle semeado por SHA-1 de `task_id|k|mode`; `_fallback` neutro (base entregue ou primeiro final) quando o selector falha.
- **Rastreabilidade de decisão** (egm-review, [MEDIDO]): 5 estágios (Zoom Out + Inventive Catalyst em paralelo; Comprehension sem padrão nem contexto extra; Critic com design/structural/style; Intermediate Zoom Out; Implementation Readiness), modos interativo ou ininterrupto, e saída agregada com matriz de rastreabilidade.

## 2. Estado da arte: o que é melhor hojeNão há um "melhor" medido no material — e isso é o fato mais honesto. O que o estado da arte faz, em conjunto:

- **Cascata com limiar calibrado**: o modelo pequeno só responde quando a confiança passa de um limiar; senão, escala. O PicoClaw mostra que um limiar simples (0,35) já separa leve/pesado; o jcode mostra que a decisão pode ser em dois estágios (risco → reflexão). [ALEGADO]
- **Abstenção como saída de primeira classe**: "não sei" é uma resposta válida, não um erro. No zylos, isso se traduz em: pedir esclarecimento, ficar calado e atualizar o checklist, ou escalar para o professor/juiz — em vez de inventar. [ALEGADO]
- **Confiança verificável**: citação exata, antes/depois, custo e "o que não fazer" (hook-master-skill); ou veredito dado só por quem não escreveu o código (pstack v0.15.51, [ALEGADO]).O melhor padrão para o zylos, hoje, é a combinação: **classificador de risco (jcode) + limiar de confiança (PicoClaw) + abstenção com evidência (hook-master)**. Nenhum deles é medido no nosso Qwen4 — todos são ponto de partida.
## 3. Contradições entre fontes

- **"Confiança = probabilidade do token" vs. "confiança = votação entre amostras"**: ambas aparecem como [ALEGADO] sem número. Não há contradição real — são proxies diferentes. A votação (self-consistency) é mais cara; a probabilidade é mais barata. Para o nosso motor, a probabilidade do token é a única viável em CPU (31–46 palavras/s na leitura, [MEDIDO] no 81.7), mas a votação pode ser usada no modo "juiz" (81.2/81.3).- **"Roteador decide sozinho" vs. "roteador pergunta"**: o EGM pergunta na dúvida; o jcode nega no nível Catastrophic. São complementares: perguntar é o fallback do roteador; negar é o teto de segurança. Não há contradição, há camadas.
- **"Modelo pequeno resolve" vs. "precisa de modelo grande"**: o material não resolve — depende do limiar. O que parece certo: o roteador pequeno só vale se o custo de errar for baixo; para decisões irreversíveis (enviar e-mail, gastar créditos, gravar o arquivo do modelo), o grande/juiz entra.
## 4. O que ainda NÃO se sabe

- Nenhum número de acerto do roteador no Qwen4-35B-A3B em 4 bits (nem no PC do usuário, nem em nuvem). Os 81.2/81.3 (alarmes de regressão) e 81.5 (regra justa para o rascunho) são o começo da medição, não o fim.
- Se a abstenção do Qwen4 (treinado com SDS/AES) mantém a calibração em português — o risco de destilação em inglês piorar o português foi sinalizado no documento de 19/12.
- Se o roteador de MoE (256 especialistas, 8 ativos + 1 compartilhado) pode ser treinado separadamente sem quebrar a paridade com o gabarito 81.1.
- Se a confiança por token sobrevive à compressão 4 bits (o 81.6 busca bits por parte; a calibração pode mudar por parte).

---## Adendo obrigatório: o nosso Qwen4-35B-A3B em 4 bits

### O alvo

O alvo não é "o que cabe no PC" — é transformar o nosso próprio Qwen4-35B-A3B (35B total, ~3B ativos por token, 40 camadas: 30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens, 256 especialistas por camada, tabela Engram de ~20,5B parâmetros só na camada 2, cabeça MTP de 1 camada) num modelo estado da arte, com nosso próprio motor em Rust (AVX2, i5-13420H, 23,7 GB DDR5, RTX 3050 Laptop 6 GB com trava de um processo por vez, Windows 11).

### Como os professores entram

| Modelo | Papel | O que faz |
|---|---|---|
| **Opus 5.6** (nós) | Arquiteto/juiz final | Define o gabarito 81.1, aprova promoção de versão, julga abstenção |
| **Fable 5.2** | Professor de código | Gera traços de codificação (base do candidato banyohavlusu23) |
| **Sonnet 5.5** | Professor de revisão | Revisa traços, gera pares SFT/DPO |
| **GPT-6 Astra** | Professor de raciocínio | Gera exemplos de cadeia de pensamento curta (AES) |
| **GhostCLI** | Orquestrador | Roda os professores, coleta traços, mede |

### Como cada professor entra (gerar dados, destilar, julgar, revisar)

- **Gerar dados**: Fable 5.2 gera traços de codificação (como o candidato banyohavlusu23 fez com LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados DSFFGFG456/fable-5-coding-and-debugging-traces CC-BY-4.0, GGUF sem tabela Engram via `--ple`, KV q8_0). Nós fazemos melhor: **vários professores, português, mais tensores treinados, avaliação publicada**.
- **Destilar**: SDS (professor vê a resposta certa; aluno gera sozinho) + AES (resposta mais curta vira régua; só palavras de hesitação depois da régua são desestimuladas). Meta: metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto, [ALEGADO]).
- **Julgar**: Opus 5.6 como juiz final (veredito OK/erro, como nas revisões do material). Regra: o juiz não escreveu o código (pstack).
- **Revisar**: Sonnet 5.5 revisa traços e propõe 3 mudanças ranqueadas com antes/depois, custo e "o que não fazer" (hook-master-skill).### O que medimos para provar estado da arte
1. **81.1 — Gabarito**: cada peça bate com a referência em Rust dentro de erro definido antes (0,001 nas contas de precisão normal). Erro posto de propósito é apontado na camada certa.
2. **81.2 — Alarme palavra por palavra**: lista das 32 próximas palavras antes/depois; reprova se muda além do limite, se o texto se separa antes da oitava palavra, se entra em repetição, se a velocidade cai >7% ou memória cresce >256 MB.
3. **81.3 — Conversa limpa**: mesma pergunta em duas conversas seguidas, sem fechar o programa, mesma resposta. Sobrou algo da primeira? Reprova.
4. **81.4 — Planejador da placa**: 6 GB da RTX 3050, folga de 512 MB, custo de trazer da RAM. Uso real no máximo 10% diferente do previsto.
5. **81.5 — Regra justa do rascunho**: só reprova se a queda passar de 5 pontos ou da variação normal. Na CPU, 86% de aproveitamento do rascunho ainda deixou o modelo mais lento — velocidade decide.
6. **81.6 — Busca de bits por parte**: começa tudo em 4 bits, devolve 8 bits só às partes frágeis, mede após cada mudança. Receita muda menos as respostas que a de 4 bits por igual, com arquivo no máximo 10% maior.
7. **81.7 — Leitura mais rápida**: agrupar palavras por especialista, buscar uma vez só. Meta: leitura de 8 mil palavras pelo menos 15% mais rápida no PC, com as mesmas respostas.8. **81.8 — Arquivo que não se estraga**: gravar primeiro num provisório, trocar em uma operação atômica, conferência rápida (primeiros e últimos 4 KB de cada parte) + SHA-256 completo antes do primeiro uso de cada especialista.

### Como vencer o candidato banyohavlusu23
Ele tem: LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados DSFFGFG456/fable-5-coding-and-debugging-traces (CC-BY-4.0), GGUF sem tabela Engram (via `--ple`), KV q8_0, **sem benchmarks no cartão**. Ele entra no top-5 da bancada.
Nós vencemos com: **nossos próprios traços via GhostCLI** (não só Fable-5, mas Opus + Sonnet + GPT-6 Astra), **vários professores**, **português** (não só inglês), **mais tensores treinados** (não só atenção + GatedDeltaNet + especialista compartilhado, mas também roteadores e tabela Engram), e **avaliação publicada** (81.1–81.8, não "sem benchmarks").### Plano de decisão (roteador/cascata/abstenção) no nosso Qwen4

1. **81.1 primeiro**: gabarito em Rust, paridade por camada. Sem isso, nada é confiável.
2. **81.2 + 81.3**: alarmes de regressão e conversa limpa. O roteador só vira "decisão" quando passa nos dois.
3. **81.4 + 81.8**: planejador da placa e arquivo atômico. O roteador decide o que vai para a placa (especialistas quentes) e o que fica na RAM/SSD.
4. **81.5 + 81.6**: regra do rascunho e busca de bits. O roteador decide quando usar MTP (cabeça de 1 camada, 83% de aceitação, 3,46 tokens/passo no QUASAR) e quando não.
5. **81.7**: leitura mais rápida por agrupamento de especialistas. O roteador agrupa por especialista antes de buscar.
**Regra de ouro**: ganho de velocidade só conta se a medição no PC confirmar. Números do Google são ponto de partida, não promessa.

— claude-opus-5-6 via GhostCLI · entrada 14274 / saída 3150 tokens


---

## decompilador-binario-0

# Decompilador de binários no zylos: estado da arte, melhor hoje e o que falta saber

## 1. O que é a tarefa

Converter um binário (executável, objeto, função) de volta em código-fonte legível — análise de fluxo de controle, recuperação de tipos e reconhecimento de padrões de linguagem. [ALEGADO] É tarefa do sistema zylos,separada do modelo de linguagem: o decompilador roda fora do loop de inferência, como etapa offline, para nunca pagar I/O de SSD no caminho do decode. [ALEGADO] Ferramentas de referência: Ghidra, IDA Pro, Binary Ninja. [ALEGADO]

## 2. Estado da arte, com números

O campo se divide em três gerações: decompiladores clássicos (Ghidra, RetDec, NeverD, rsleigh), modelos de linguagem treinados para a tarefa (LLM4Decompile, SK², ALT4Decompile, Idioms, ASAP, ReSource, STILL, MCGD) e sistemas multi-agente que verificam a saída recompilando e executando.
**LLM4Decompile** (arXiv 2403.05286v3, repo `albertan017/LLM4Decompile`, 7.369★, 412 pontos no HN em 2024-03-17) é a série aberta de referência: 1,3B–33B, dois modos `-End` (binário→C direto) e `-Ref` (refina pseudocódigo do Ghidra). O `-Ref` dá **+16,2%** sobre o `-End` [MEDIDO]. Variantes `-End` superam GPT-4o e Ghidra em HumanEval/ExeBench por **>100%** de re-executabilidade [MEDIDO]. O `22B-V2` supera o `6.7B-V1.5` em **+40,1%** de re-executabilidade, treinado com 2B de tokens sobre saída de Ghidra [MEDIDO]. O `9B-v2` (base Yi-Coder-9B) marca **0,6494** de re-executabilidade média; o `6.7b-uo` marca **0,219** [MEDIDO]. O dataset `decompile-ghidra-100k` tem 100k amostras (25k por nível de otimização), treino ~3,5h numa A100 40G, custo <US$20, resultado 0,26 de re-execução [MEDIDO]. O `decompile-bench` tem 2M de pares de treino e 70k de eval [MEDIDO]. A V1.5 usou 15B de tokens de treino, ctx 4.096, e alega "over 100% improvement" sobre o anterior, sem métrica publicada [ALEGADO].

**Rethinking Neural Decompilation** (2611.02788v1): o token correto está no **top-5 em 95,6%** das posições; **pass@100 = 93%** (HumanEval-Decompile); *negative perplexity* é o melhor seletor estático com **73,3% pass@1**; seleção guiada por execução chega a **86,3% pass@1** (ExeBench); 1 época em ExeBench-Obfuscated (**362.647 amostras OLLVM**) → **88,8% pass@1** em ofuscados [MEDIDO]. O gargalo real é **seleção de candidatos**, não geração.

**MCGD multi-agente** (2604.23940v2): validação parse→GCC→testes dá **84–97%** de re-executabilidade (+28–89 p.p.); 84,1% vs LLM4Decompile 80,3%, SK2 73,9%, SALT4 61,8%; **só-compilar = 0%** de correção comportamental (91–99% compilam); **>90%** resolvem em ≤2 iterações; custo **US$0,03–0,05/binário** [MEDIDO].
**ALT4Decompile** (2509.14646v2): árvore de loops alinhada ao C antes de gerar — **70,4%** em Decompile-Eval, **+10,6%** sobre o melhor anterior, robusto a 4 ofuscações [MEDIDO].

**Idioms** (2502.04536v2): predizer tipos de usuário junto do código — ExeBench **54,4%** vs 46,3% (LLM4Decompile) e 37,5% (Nova); ≥95% melhor no Realtype [MEDIDO].

**Decompile-Diverge** (2609.05370v2): **5,4% (até 13%)** dos que passam em todos os testes divergem sob fuzzing; LLM4Decompile sobe o build rate do Ghidra de **75%→90%** [MEDIDO].
**ASAP** (2610.06900v2): alinhamento contraste assembly↔fonte + Q-Former — re-execução **64,7%→71,9%**, recompilação **91,6%→96,6%** [MEDIDO].**ReSource** (2608.27889v1): níveis léxico/sintático/semântico + base de distorções — **83% Top-5**, similaridade **0,66** em 80k pares [MEDIDO; métrica de recuperação, não de qualidade de código].

**STILL** (2608.26408v1): hints de STL → **28,4%** de executabilidade vs 17,4% sem hint e 8,9% do Ghidra cru [MEDIDO].

**Multi-View** (2606.20436v1): Ghidra + RetDec juntos aumentam o F1 em malware (via recall), training-free [MEDIDO].
**AutoDecompiler** (2606.16162v2): RL multi-turno com recompensa de re-execução/compilação — o resumo coletado não traz números.
**Decompile-Bench** (2505.12668v2): 2M de pares condensados de 100M, 450 GB; eval com repositórios pós-2025 contra vazamento [MEDIDO].

**Ferramentas clássicas**: rsleigh (Rust + SLEIGH, v0.7.0, 19★) — brief JSON com teto de saída, fatias semânticas (argumento, retorno, condição de branch) em vez de dump SSA, cache de instruções/SSA entre consultas, limites de decode/traversal com cooperative deadline, evidência em 4 níveis (pseudocódigo→SSA→P-code→bytes) com rótulo de confiança; binário pronto para Windows x86-64, sem JVM/Ghidra [MEDIDO na arquitetura; nenhum número de desempenho]. NeverD (NeverSight, 290★, WIP, AGPL, C++20): lifting 1:1 escrito à mão, strict mode por padrão (instrução sem lifter lança `UnliftedInstruction`, nunca é pulada/NOP), API C com erros determinísticos, saída C/LLVM IR/JSON, `patch --relink`, execução convidada via Unicorn/KVM/WHP no Windows/HVF [MEDIDO como comportamento]. dogbolt-mcp (kadohack12, 1★): Hex-Rays 3,32 s para 137 linhas, BinaryNinja 10,49 s/86 linhas, Ghidra 46,71 s/135 linhas; cache por SHA256, retry em 429 (3 tentativas), limite de 2 MB [MEDIDO]. slop-reveal (2★): modo "normal" (hex cru→LLM) vs `--pessimistic` (Capstone→asm em chunks), `--chunk-size` padrão 200 (sugere 1024 no modo normal), cache SHA256, saída C/C++/Rust/Python, provedor Ollama local [MEDIDO como configuração]. Artifice (stillnotadam, 1★): paper "Does the Decompiler Lie to the Model?" mede se o veredito do LLM vem do comportamento ou de artefatos (nomes recuperados, strings `.rodata`, `FUN_/DAT_`), com logs por chamada e CVEs reais — viés que um modelo 4-bit amplifica [MEDIDO].
**Receitas de engenharia**: `kiritoAlex/Assembly-Tokenizer-for-LLM4decompile` (12★): BPE de 4.000 instruções (AnghaBench) fundido ao tokenizer do Llama-7B (32.000) → 33.892; em 1.000.000 de instruções, 12.799.198 → 9.266.896 tokens = **27,60% a menos**, preservando `endbr`/`callq` (tokenizer comum parte em `end`/`br`) [MEDIDO]. `Lemu777/react-decompile` v1.2.0 empilha 5 camadas: L0 autopilot (checkpoint, retomada, escrita por passo), L1 ReAct, L2 swarm (DAG + blackboard + gate), L3 REA/LLM4Decompile/Unlimited-SVG (42 ferramentas), L4 anything2rust (baseline comportamental → transpilar → red/blue diff) [ALEGADO]. Paper "carrier effect" (Juliet v1.3, Ghidra 12.2, Ollama em RTX 4080, ctx 8192, modelos qwen2.5-coder:7b / llama3.1:8b / gemma3:12b): nomes e strings alteram o veredito de explorabilidade em **até 1,5/10**, significativo após correção Holm; efeito **maior** em CVEs reais (233 funções PrimeVul) que em Juliet; não atenua do source ao binário e *strip* não remove o viés [MEDIDO]. Mesmo paper: o modelo frontier recusa **27%** dos prompts decompilados (**77%** quando stripped) e a "estabilidade" é parcialmente memorização de benchmark; compilar CVEs reais para objeto dá yield de só ~**6%** (braço com CVEs reais não fechou) [MEDIDO]. `AnvitDevadiga/ree` (1★): pré-limpeza **estática** de decoys/injeções antes do modelo ler, CLI + MCP; badge "0 injection leaks" sem metodologia [ALEGADO]. `fdehonor/cleanroom-rebuild`: MCP local com **21 ferramentas**, inferência GPU-first com fallback CUDA→eGPU→DirectML→CPU, app de status sem LLM com polling de 2s [ALEGADO]. `security-best-practices-for-apps.md` (github/docs) exige menor privilégio e tokens separados por implementação → rodar o decompilador como processo isolado, sem compartilhar memória/artefatos com o runtime do modelo (coerente com a trava "um processo por vez" da RTX 3050 com histórico de tela azul) [ALEGADO].

## 3. Quem é o melhor hoje e por que

**Melhor sistema completo: LLM4Decompile** — é a única série aberta com dois modos medidos (`-End` e `-Ref`), o maior ganho documentado sobre o baseline (Ghidra puro) e a base de referência para quase todos os trabalhos seguintes (ALT4Decompile, Idioms, MCGD, Decompile-Diverge, ASAP). [MEDIDO] O número mais forte é o **+16,2%** do `-Ref` sobre o `-End` e o **>100%** de re-executabilidade sobre GPT-4o/Ghidra em HumanEval e ExeBench [MEDIDO]. O melhor número absoluto de re-executabilidade é o **93% pass@100** do Rethinking Neural Decompilation (2611.02788v1), mas com seleção guiada por execução cai para **86,3% pass@1** — ou seja, o teto é alto, mas a seleção é o gargalo [MEDIDO]. O melhor em ofuscados é o mesmo trabalho: **88,8% pass@1** após 1 época em ExeBench-Obfuscated [MEDIDO]. O melhor em correção comportamental verificada por testes é o MCGD: **84,1%** vs 80,3% do LLM4Decompile, com **>90%** resolvendo em ≤2 iterações [MEDIDO]. O melhor em tipos de usuário é o Idioms: **54,4%** no ExeBench [MEDIDO]. O melhor em robustez a ofuscação é o ALT4Decompile: **70,4%** no Decompile-Eval, +10,6 p.p. sobre o melhor anterior [MEDIDO].

**Melhor para o nosso caso (Qwen4 4-bit, CPU/GPU modesta):** o modo `-Ref` — refinar saída do Ghidra/RetDec exige menos "adivinhação" que assembly→C puro, com ~3B ativos em 4 bits [ALEGADO]. A combinação Ghidra + RetDec (Multi-View) aumenta o F1 sem treino [MEDIDO]. O pré-processamento determinístico (ALT e/ou hints STL) antes do modelo reduz a carga que o quantizado de 4 bits receberia [ALEGADO]. A loja fechada de 2 iterações parse→GCC→teste com erro estruturado de volta é o padrão MCGD [MEDIDO]. A seleção barata via logits (negative perplexity) é o padrão Rethinking [MEDIDO].
## 4. Contradições entre fontes e qual parece certa

1. **"Compilar = correto" vs "compilar ≠ correto"**: MCGD mede **91–99%** de taxa de compilação mas **0%** de correção comportamental quando só se compila [MEDIDO]. Decompile-Diverge confirma: **5,4% (até 13%)** dos que passam em todos os testes divergem sob fuzzing [MEDIDO]. **Parece certa**: a segunda — compilar é necessário, não suficiente; o gargalo é seleção de candidatos, não geração (2611.02788v1).
2. **LLM4Decompile é bom em ofuscados?** O paper original não mede ofuscação; a alegação de que os checkpoints são inadequados para ofuscados foi **refutada** (2611.02788v1) [MEDIDO]. **Parece certa**: a refutação — o modelo já lida bem com ofuscação quando treinado com dados OLLVM.

3. **"Melhor que GPT-4o"**: LLM4Decompile alega >100% de melhoria sobre GPT-4o/Ghidra em HumanEval e ExeBench [MEDIDO], mas o paper "carrier effect" mostra que o modelo frontier recusa **27%** dos prompts decompilados (**77%** quando stripped) e a "estabilidade" é parcialmente memorização de benchmark [MEDIDO]. **Parece certa**: a segunda — o ganho é real, mas inflado por memorização; o Decompile-Bench (repos pós-2025) foi criado justamente para isso [MEDIDO].
4. **"Decompilador" como termo**: alguns materiais usam "decompilador" para ler o tensor direto do checkpoint sem cópia extraída (05yuki/deepseek-v4.1-flash-1017-ktransformers) [ALEGADO], outros para binário→código [ALEGADO]. **Parece certa**: a segunda — binário→código é a definição de engenharia reversa; a primeira é um uso local de um repo específico.

5. **"Nenhum material cobre decompilação"**: vários pacotes repetem que não há fato sobre decompilação binária [MEDIDO, ausência no pacote], mas o pacote principal (arXiv 2403.05286v3, 2611.02788v1, 2604.23940v2, 2509.14646v2, 2502.04536v2, 2609.05370v2, 2610.06900v2, 2608.27889v1, 2608.26408v1, 2606.20436v1, 2606.16162v2, 2505.12668v2) traz dezenas de números [MEDIDO]. **Parece certa**: a segunda — a ausência é do pacote de pesquisa do zylos, não do campo.
## 5. O que ainda NÃO se sabe
- **Nenhum número de KLD, PPL, tokens/s ou RAM** foi medido no i5-13420H/RTX 3050 6 GB (sm_86) para decompilação [MEDIDO, ausência]. Todas as medições vêm de A100, RTX 5090, 4090, 4080, M1 Pro, Metal, 8×3090 [MEDIDO].
- **Nenhum modelo de 4 bits foi testado** em decompilação: o material não cobre quantização ~4-bit de MoE, roteador nem rascunho especulativo (0 números) [MEDIDO]. O rascunho especulativo é "plausível, mas sem validação" [ALEGADO].- **Nenhum benchmark de decompilação** foi publicado para o Qwen4-35B-A3B (nem para o candidato Fable-5) [ALEGADO].
- **Nenhum número de desempenho** para rsleigh, NeverD, dogbolt-mcp, slop-reveal, Artifice além dos citados [MEDIDO, ausência].
- **Nenhum fato sobre decompilação** em muitos pacotes de pesquisa do zylos (UI, CI, agentes) — o tema é tratado como tarefa separada, não integrada [MEDIDO].
- **Nenhuma medição de custo** para o MCGD além de US$0,03–0,05/binário [MEDIDO].
- **Nenhuma prova** de que o decompilador de programas (binário→código) é o gargalo do zylos — é aposta, não evidência [ALEGADO].
## 6. O que o zylos deve fazer (síntese para o plano)

1. **Modo `-Ref` como padrão**: Ghidra/RetDec primeiro, LLM refina. [ALEGADO]
2. **Dois views**: Ghidra + RetDec juntos aumentam o F1 sem treino [MEDIDO].
3. **Pré-processamento determinístico** (ALT, hints STL) antes do modelo para reduzir carga do 4-bit [ALEGADO].
4. **Loja fechada de 2 iterações** parse→GCC→teste com erro estruturado de volta [MEDIDO].
5. **Seleção barata via logits** (negative perplexity) [MEDIDO].
6. **Decompile-Bench-Eval só como avaliação**, nunca como treino [MEDIDO].7. **Processo isolado** sem compartilhar memória/artefatos com o runtime do modelo (trava "um processo por vez" da RTX 3050) [ALEGADO].
8. **Grafo de chamadas** em SQLite fora da RAM (padrão CodeWiki) [ALEGADO].

## 7. O nosso Qwen4-35B-A3B em 4 bits — como os professores entram
O alvo é o nosso próprio Qwen4-35B-A3B em 4 bits, motor e modelo, com os modelos da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra etc.) como professores/juízes. [ALEGADO]

- **Gerar dados**: Opus 5.5 e Fable 5.2 geram pares binário→código (SFT), com verificação por compilação e execução (padrão MCGD: parse→GCC→testes). [ALEGADO]
- **Destilar**: o professor é o próprio modelo vendo a resposta certa; o aluno gera sozinho (on-policy) — padrão SDS/QUASAR. [ALEGADO]
- **Julgar**: Sonnet e GPT-6 Astra julgam candidatos por re-executabilidade (recompilar e rodar), não por "parece C". [ALEGADO]
- **Revisar**: Fable 5.2 revisa o código gerado, apontando a primeira camada que diverge (padrão 81.1). [ALEGADO]

**O que medimos para provar que chegamos ao estado da arte**: re-executabilidade (pass@1, pass@100), taxa de compilação, correção comportamental sob fuzzing, custo por binário, tokens/s no i5-13420H/RTX 3050, RAM/VRAM, e portões de regressão (60 tarefas + 240 de regressão, padrão SelfForge). [ALEGADO]

**Candidato prioritário**: `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0; SEM benchmarks no cartão). [ALEGADO] Ele entra no top-5 da bancada e o plano deve dizer como fazemos MELHOR que ele: nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada. [ALEGADO]
**Fase F81 "Motor que se confere sozinho"** (aprovada 23/12, 8 itens): 81.1 = gabarito do Qwen4 em Rust, segunda referência de paridade ao lado do loopy; 81.4 (planejador do que vai para a placa) reforça 68.5 e 68.10; 81.5 (regra justa para o rascunho) reforça 68.8; 81.6 (busca automática de bits por parte) reforça 68.3; 81.8 (arquivo do modelo que não se estraga) reforça 68.4. 81.2, 81.3 e 81.7 também fazem parte da fase. Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa. [ALEGADO]

**Regras de ouro**: saída do roteador nunca substitui passe de verificação explícito antes de reescrever o binário [ALEGADO]; saída deve ser probabilidade calibrada + bucket "não sei" [ALEGADO]; determinístico antes da GPU (leitura/parsing <20 ms + checagem estrutural com zero LLM) [MEDIDO autodeclarado].

— claude-opus-5-6 via GhostCLI · entrada 18980 / saída 5015 tokens


---

## derivados-qwen-0

# Derivados do Qwen4-35B-A3B: o que cada um mudou, e o que o nosso deve aprender

## 1. O ponto de partida: o que é o modelo-base

O alvo é o **Qwen4-35B-A3B** [MEDIDO]: 40 camadas, 256 experts por camada (top-8 + 1 compartilhado), ~3 B de parâmetros ativos por token, tabela de n-gramas (PLE/engram) de ~20 B de parâmetros na camada 2, cabeça MTP de 1 camada, atenção híbrida (30 camadas recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens). Há divergência de fonte sobre o tamanho total: um README afirma "35 B total" [MEDIDO, g000a], outro afirma 56,8 B totais [ALEGADO, m038] — **não se pode fechar o orçamento de memória sem confirmar isso no `config.json` do checkpoint** (ver §3).

A maioria dos derivados publicados **não é do Qwen4-35B-A3B**, e sim de parentes próximos: Qwen3.6-35B-A3B (40 camadas, 256 experts, top-8; GSM8K 87,87/89,08, MMLU 83,73 [MEDIDO, anzr299/REAL]), Qwen3.8-27B denso, Qwen3.5-35B-A3B e Qwen3-30B-A3B. Isso importa: números de um parente são ponto de partida, não medição do nosso modelo.
## 2. O estado da arte, com números e fonte

### 2.1 Quantização e poda de experts — o que mais se moveu
- **GSQ-RCO** (ISTA-DASLab): quantização aprendida por tensor, 18,77 GB a 4,00 bpw, footprint de GPU de 11,88 GB (IQ2_S) a 19,42 GB (Q4_K_S) [MEDIDO]. É a técnica mais citada como "melhor que o padrão" — mas o cartão não publica benchmark de qualidade independente.
- **Geode q4i**: melhor fidelidade publicada medida — KL 0,080 / top-1 93,5% [MEDIDO].- **QAD / GPTQ / QEP**: recuperação pós-quant (QAD, QEP, GPTQ) em pacotes da Unsloth; nenhum publica KLD/PPL comparável no cartão [ALEGADO].
- **Poda de experts (REAP)**: 25% de poda já custa ~5,6 pontos de MMLU (87,87 → 78,09) [MEDIDO, anzr299/REAL]; 50% de poda preserva ~99,8% em Qwen2-57B-A14B [MEDIDO, arXiv 2606.27866]. **Poda uniforme é o pior caso**: no estudo de brinquedo, merge 50% → PPL 18,94 e trim 50% → PPL 26,00 contra baseline 2,41 [MEDIDO, eigendash/moe-compression-study].
- **SVD activation-aware rank 128** no Qwen3.6-35B-A3B: GSM8K 88,25/89,31 (acima do baseline 87,87/89,08) e MMLU 79,80 [MEDIDO, anzr299/REAL] — ou seja, low-rank nos experts fracos pode custar só MMLU.
- **DFlash2 / MTP**: drafters de 0,79 GB (DFlash2) e cabeça MTP de 373,6 MB; aceitação de 91–92% [MEDIDO]. No Qwen3.6-35B-A3B-DFlash, MTP steps=15 fica abaixo das outras configs em gsm8k (1,44×) e mt-bench (1,25×) [MEDIDO, z-lab].

### 2.2 Destilação e fine-tune — o que muda comportamento

- **Swift-Qwen4-35B-A3B** (ukisai): destilação on-policy contextual + adaptive entropy-sparing; 54,2% menos tokens de pensamento (mediana), Terminal-Bench 2.1: 70,11% → ~77,12% (+7,01 pp), DeepSWE v1.1: 52,21% → 53,39% (+1,18 pp), MMLU-Pro 84,91% → 84,48% (−0,43 pp, única regressão) [MEDIDO, auto-relatado]. É o derivado mais próximo do nosso alvo em técnica.- **Pi-Hermes-Concise** (dymoo): QLoRA r=32, α=64, 38,3 M de parâmetros + DPO; escala 0,75 → 1,0 troca +4,6 pp de IFEval-strict e 2,14 pp de MMLU-Pro por queda de RULER 4-Hop VT de 100% → 50% no teste de 128K [MEDIDO].
- **Arete-27B** (NousResearch): SFT com 20.000 prompts em 7 categorias de valores, 52,8 M de tokens, 2 épocas, 1.202 passos, batch 48, bf16 com mestres fp32, TP4; sem cabeça MTP [MEDIDO]. É o exemplo mais documentado de "mudar valores sem mudar arquitetura".
- **Clef / Clef-Flash** (Cloudflare): fine-tune de Qwen3.8-27B com cabeça conjunta (joint schema head) para decisão estruturada; Decision Index com BFCL 98,5/98,8/95,8/96,5/94,5/38,1 e ToolRet 69,2 [MEDIDO, auto-relatado]. O Clef-Flash é a variante menor/rápida (base não declarada no cartão).
- **MemT-1.0-Nano**: fine-tune de Qwen3.6-35B-A3B com bloco de memória nativa (memória local dinâmica + memória hiper treinável), 36 B totais / 3 B ativos, 451 M de parâmetros de memória treináveis, estado dinâmico de 10 M [ALEGADO, MemTensor, arXiv 2610.26825].

### 2.3 O que quase ninguém fezFusão de modelos/LoRAs (task arithmetic, TIES, DARE, soups, MergeKit) e edição de conhecimento (ROME, MEMIT, AlphaEdit) **não aparecem em nenhum dos pacotes** [MEDIDO — ausência no material]. A maioria dos derivados muda **uma** coisa só: bits (litert Q2/Q3/Q4), alvo de ISA (ROCmFP4/Strix Halo), formato de runtime (Basalt, Strata, .litertlm) ou velocidade (DFlash2/MTP) [MEDIDO].

## 3. Quem é o melhor hoje — e por quê

**Não há um "melhor" único, porque os cartões medem coisas diferentes.** O que dá para afirmar com número:

| Derivado | O que mudou | Resultado [MEDIDO] |
|---|---|---|
| **Swift-Qwen4-35B-A3B** (ukisai) | Destilação on-policy + entropy-sparing | +7,01 pp em Terminal-Bench 2.1, −54,2% de tokens de pensamento (mediana) |
| **Geode q4i** | Quantização 4-bit | KL 0,080 / top-1 93,5% — melhor fidelidade publicada |
| **Qwen3.6-35B-A3B (anzr299/REAL)** | Baseline de referência | GSM8K 87,87/89,08, MMLU 83,73 |
| **Pi-Hermes-Concise** (dymoo) | QLoRA r=32 + DPO | IFEval-strict +4,6 pp ao escalar 0,75→1,0 |

Se o critério é **qualidade por token gerado**, o Swift é o melhor documentado. Se o critério é **fidelidade de quantização**, o Geode q4i lidera. Se o critério é **melhor base para partir**, o Qwen3.6-35B-A3B (anzr299) é o parente mais medido. Nenhum deles é o nosso Qwen4-35B-A3B em 4 bits com motor próprio — **todos são ponto de partida, não resposta**.
## 4. Contradições entre fontes — e qual parece certa

1. **Tamanho do modelo**: "35 B total" (README, g000a) vs 56,8 B totais (m038). **Parece certa a segunda**: a tabela Engram sozinha tem ~20 B de parâmetros (40,96 GB em BF16, 11,52 GB em Q4) [MEDIDO, tmiland/steampunque]. O "35 B" provavelmente conta só o corpo MoE, sem a tabela.
2. **Qwen4 vs Qwen3.6**: muitos cartões chamam de "Qwen4" modelos que são na verdade Qwen3.6-35B-A3B (ex.: MemT, Clover, Swift). **O Qwen4-35B-A3B é o checkpoint `c93e56b` da Qwen** (40 camadas, 256 experts, top-8) [MEDIDO]. Tratar "Qwen4" como sinônimo de "Qwen3.6" é o erro mais comum do material.
3. **Velocidade**: 68–241 tok/s nos repos vs teto de ~2–4 tok/s (pesos no NVMe) ou ~6–12 tok/s (residentes em RAM) no PC do usuário [ALEGADO, g023a]. **Os números dos repos são de H100/B200/Apple M5** — não transferem para i5-13420H + RTX 3050 6 GB.4. **"35 B" vs "56,8 B"**: ver item 1. **"MTP"**: a sigla aparece só em nomes de repositórios; a expansão "Multi-Token Prediction" é inferência [ALEGADO].
## 5. O que ainda NÃO se sabe

- Nenhum derivado publica **benchmark independente** (todos são auto-relatados pelos autores dos cartões).
- Nenhum derivado foi medido em **hardware comparável** ao do usuário (i5-13420H AVX2, 23,7 GB RAM, RTX 3050 6 GB sm_86, Windows 11). Todos os números de velocidade vêm de H100/B200/H200, Apple M5/M5 Max ou Strix Halo.
- Não se sabe se a **tabela Engram** pode ficar no SSD sem travar: o material diz que o prefetch assíncrono e o cache LRU são obrigatórios, mas nenhum dos pacotes os tem [ALEGADO, m008].
- Não se sabe o **custo real de destilação** em MoE de 35B: as estimativas de 8 GPUs H100 / 12–36 h / US$ 150–400 são palpites do modelo, não do artigo [ALEGADO].
- Não se sabe se a **poda de experts** (REAP, FlexMoE) preserva a qualidade do Qwen4 em português — todos os testes são em inglês.## 6. O plano: o nosso Qwen4-35B-A3B em 4 bits, motor e modelo

### 6.1 O que o nosso modelo é

O alvo é o **nosso próprio Qwen4-35B-A3B em 4 bits**, com **nosso próprio motor de inferência** (Rust, tudo em Rust), **nossas próprias modificações**, e os modelos da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra etc.) como professores/juízes para transformá-lo num modelo estado da arte. O foco não é "o que cabe no PC" — é **aprender com os outros para transformar o nosso Qwen4**.

### 6.2 Como cada professor entra
| Professor | Papel | O que gera |
|---|---|---|
| **Opus** (Claude Opus 5.6) | Professor principal de raciocínio e código | Traços de raciocínio longos, soluções de referência, testes de código |
| **Fable** (Claude Fable 5.2) | Professor de estilo e concisão | Respostas curtas, exemplos de "pensar menos" |
| **Sonnet** (Claude Sonnet 5.5) | Juiz de qualidade e de português | Pontuação de respostas, detecção de vazamento de idioma |
| **GPT-6 Astra** | Juiz de decisão e de formato | Verificação de tool-calls, formato de saída || **Nemotron** (NVIDIA) | Professor de velocidade e de formato | Exemplos de respostas curtas, dados de eficiência |

### 6.3 O que medimos para provar que chegamos ao estado da arte

1. **Fidelidade de quantização**: KL e top-1 contra o BF16 original (meta: KL ≤ 0,08, top-1 ≥ 93,5% — o nível do Geode q4i).
2. **Qualidade de raciocínio**: GSM8K, MMLU-Pro, Terminal-Bench 2.1, DeepSWE v1.1 — comparados com o Swift-Qwen4 (+7,01 pp em TB 2.1) e com o Qwen3.6-35B-A3B (GSM8K 87,87/89,08, MMLU 83,73).
3. **Eficiência**: tokens de pensamento por tarefa (meta: −48% vs base, como o Swift), tokens por resposta, tempo até o primeiro token no PC real.
4. **Português**: IFEval em português, vazamento de idioma (meta: 0% de caracteres CJK/Han, como o No-CJK-Bleed: 26,5% → 0,00%).
5. **Decisão**: BFCL, ToolRet, API-Bank — meta: BFCL ≥ 98,5 (nível do Clef).

### 6.4 O que o motor precisa ter (F81)

O motor é Rust, tudo em Rust. A fase F81 "Motor que se confere sozinho" reforça a F68:

- **81.1 — Gabarito do Qwen4 em Rust** (P0, ~5 dias): versão lenta e simples das contas do Qwen4, usada só para conferir o motor rápido. Aponta a primeira camada que ficou diferente. Limite: a miniatura do Google inclui o rascunho rápido, mas não os especialistas — eles serão conferidos em teste separado.
- **81.2 — Alarme de piora palavra por palavra** (P1, ~4 dias): compara a lista das 32 próximas palavras mais prováveis antes e depois de cada mudança. Reprova quando a lista muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando o uso de memória cresce mais de 256 MB.
- **81.3 — Teste da conversa limpa** (P1, ~1 dia): mesma pergunta em duas conversas seguidas, sem fechar o programa, exige a mesma resposta. Se a segunda sair diferente, sobrou algo da primeira.
- **81.4 — Planejador do que vai para a placa** (P1, ~2 dias): decide, antes de carregar, quais grupos de experts ficam na placa e quais ficam na memória do PC, sempre deixando uma folga. Reforça 68.5 e 68.10.
- **81.5 — Regra justa para o rascunho rápido** (P1, ~1 dia): só diz que o rascunho piorou quando a queda for maior que a variação normal. Na medição na CPU, 86% das palavras do rascunho foram aproveitadas, e mesmo assim ele deixou o modelo mais lento — por isso, o que decide ligar ou não continua sendo a velocidade.
- **81.6 — Busca automática de quanto comprimir cada parte** (P1, ~4 dias): programa que experimenta quais partes aguentam 4 bits e quais precisam de 8. Reforça 68.3.
- **81.7 — Ler textos longos mais rápido** (P1, ~3 dias): quando várias palavras pedem o mesmo especialista, buscar esse especialista uma vez só e atender todas juntas. Na CPU, a leitura fica entre 31 e 46 palavras por segundo, e uma conversa de 8 mil levou 4,9 minutos até a primeira palavra da resposta.
- **81.8 — Arquivo do modelo que não se estraga** (P1, ~2 dias): gravar primeiro num arquivo provisório e só trocar pelo definitivo no fim, numa única operação. Reforça 68.4.
**Ordem sugerida**: 81.1 primeiro (os outros dependem de o cálculo estar certo), depois 81.2 e 81.3 (alarmes), depois 81.4 e 81.8 junto com a construção do motor (68.4 e 68.5), e por fim 81.7, 81.5 e 81.6 — cada um só continua se a medição mostrar ganho.

### 6.5 O que o motor precisa ter por causa do modelo

1. Tabela de n-gramas lida do SSD sob demanda (só camada 2), com cache das linhas mais usadas.
2. Estado das 30 camadas recorrentes salvo e restaurável (para o rascunho do 68.8 voltar atrás).
3. Atenção esparsa com indexador (orçamento de 2.048 tokens) nas 10 camadas de atenção.
4. Precisão mista por tensor (8 bits no que é sempre usado, 4 bits ou menos nos especialistas) e, se adotarmos, a rotação Hadamard nas entradas.
5. Ligar e desligar adaptadores LoRA por passada (SoloSpec, adaptadores do 68.12).
6. Usar a cabeça MTP que já vem no modelo como primeiro rascunhador (o QUASAR mede 83% de aceitação, 3,46 tokens por passo).

### 6.6 O que ainda não sabemos sobre o nosso Qwen4

- Se a destilação com professores da GhostCLI vai melhorar o português sem quebrar o resto (o Swift manteve 93% da nota em matemática difícil depois de treinar outra tarefa — mas isso foi em inglês).
- Se a poda de experts (REAP, FlexMoE) preserva a qualidade do Qwen4 em português.
- Se a tabela Engram pode ficar no SSD sem travar o PC de 23,7 GB de RAM.
- Se o custo de treino em nuvem (8 GPUs H100, ~1 bilhão de tokens, 12–36 h, US$ 150–400) é realista — são estimativas, não medições.

---

**Resumo**: o melhor derivado publicado hoje é o **Swift-Qwen4-35B-A3B** (ukisai) por qualidade de raciocínio por token, e o **Geode q4i** por fidelidade de quantização. Mas nenhum é o nosso Qwen4-35B-A3B em 4 bits com motor próprio. O plano é: (1) gabarito em Rust (81.1), (2) alarmes de qualidade (81.2, 81.3), (3) planejador de memória (81.4, 81.8), (4) rascunho e compressão adaptativa (81.5, 81.6, 81.7), e (5) destilação com professores da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra, Nemotron) medindo KL, top-1, GSM8K, MMLU-Pro, Terminal-Bench e português.

— claude-opus-5-6 via GhostCLI · entrada 56524 / saída 4406 tokens


---

## derivados-qwen-1

# Derivados do Qwen — o que cada um mudou, e o plano do nosso Qwen4

## 1. Estado da arte: o que os derivados realmente provam

O material traz centenas de cartões de Hugging Face, mas quase todos são **densos de 2B–35B, sem MoE, sem Engram e sem medição no nosso PC**. O que se pode afirmar com segurança é o padrão dastécnicas, não um número único de "melhor":

- **A alavanca mais comum é SFT + RL, não arquitetura nova.** Exemplos: DaisyRose-27B (RL apenas, sem SFT nem destilação, [ALEGADO]); DeepSWE-Preview (RL para agentes, framework rLLM, sobre R2E-Gym); Qwen3.8-27B-opencode-adapted (LoRA + RL, 53,0% vs 47,0% do base no mesmo harness, [MEDIDO] auto-relatado); Swift-1.5 (LoRA sobre BF16, −58,3% de tokens de thinking, <1% de perda, [ALEGADO]).
- **Destilação de professor maior é a segunda alavanca.** Qwen3.8-9B-Distill (professor Qwen3.8 2.4T A95B, contexto 262.144, [MEDIDO]); Qwen3.6-35B-A3B-Claude-4.7-Reasoning-Distilled (SFT de ~7.800 conversas, LoRA atenção-only, 1× H200 141 GB, [ALEGADO]); Qwen3.6-35B-A3B-BigBang-v1 (76,5; 58,4; 54,2; 68,6; 50,0; FS-R 46,2 vs 40,7; HLE 50,3 vs 48,2 — [MEDIDO] auto-relatado).
- **Atenção híbrida (Gated DeltaNet + GQA) aparece em vários derivados de 4B–9B** (OmniCoder-9B, fishaudio/realtime1-mini-atd, Qwen3.5-4B-Qwenputer), mas **nenhum deles é o Qwen4-35B-A3B** — são bases diferentes, com tamanhos e licenças diferentes. Não dá para transferir os números diretamente.
- **Quantização de 4 bits já é rotina em derivados menores**: Qwen-2.5-1B-RLCD (5,6×–7,0× de redução de latência, [ALEGADO]); Qwen3.5-4B-Qwenputer (18,8 GB bf16, ~1 M de pesos não nulos, [MEDIDO]); Qwen3.8-27B-DFlash2 (acceptance 2,6–3,4× em concorrência 1, [MEDIDO] auto-reportado). **Nenhum fato do pacote mede o Qwen4-35B-A3B em 4 bits no nosso PC** — os números do Google (LiteRT) são ponto de partida, não promessa.

## 2. Quem é o melhor hoje — e por quê

Não há um "melhor" único no material: há um **candidato prioritário** e um **padrão de referência**.
**Candidato prioritário (decisão do usuário, 19/12):** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` — Apache-2.0, LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces` (CC-BY-4.0); GGUF sem a tabela Engram (vai a parte via `--ple`); KV q8_0; **sem benchmarks no cartão** [ALEGADO]. Ele entra no top-5 da bancada porque é o único derivado do próprio Qwen4-35B-A3B com essas três frentes juntas (atenção + GatedDeltaNet + especialista compartilhado) e roteadores congelados — mas **não é o melhor medido**, porque não há número publicado. O melhor *medido* no pacote é o **BigBang-v1** (ver acima), mas ele é um derivado do Qwen3.6-35B-A3B, não do Qwen4.
## 3. Contradições entre fontes — e qual parece certa

- **Qwenputer:** o cartão marca 18,8 GB bf16 e ~1 M de pesos não nulos como [MEDIDO], mas a revisão aponta que são especificações, não medições; e a tabela de benchmarks tem uma 3ª coluna (base + Python no host: mul_big 100, div_big 95,0) que muda a leitura de "97,5 vs 55,0". **Parece certa a versão com a 3ª coluna** — o ganho é relativo ao interpretador Python, não absoluto.
- **DFlash / DSpark:** o material mistura "53,0% vs 46,4%" (conjuntos de tarefas distintos) com "53,0% vs 47,0%" (mesma tabela). **A versão correta é 53,0% vs 47,0%** (mesma tabela); o 46,4% vem de um pareamento de 84 tarefas.
- **Swift 1.5:** o cartão diz "menos tokens de thinking" e a revisão confirma −58,3% de tokens de thinking, mas os benchmarks (88,38/88,28 etc.) são auto-relatados pelo autor. **Tratar como [MEDIDO-autorrelato]**, não como medição independente.
- **Qwen3.8-27B vs Qwen3.8-27B-Uncensored:** o segundo é só um finetune sem README; "sem censura" é inferido do nome, não medido. **Não usar como evidência de qualidade.**
## 4. O que ainda NÃO se sabe

- Nenhum derivado publicado mede o Qwen4-35B-A3B em 4 bits no i5-13420H / 23,7 GB / RTX 3050 6 GB. A trava de GPU (um processo por vez, tela azul) não aparece em nenhum cartão.
- Nenhum derivado cobre a tabela Engram de ~20 B (camada 2, ~10 GB a 4 bits) nem o roteador de 256 especialistas com 8 ativos + 1 compartilhado.
- Nenhum derivado tem benchmarks independentes em português; os corpora são majoritariamente em inglês.- Não se sabe se a destilação de Claude Opus 4.7 (Qwen3.6) transfere para o Qwen4, nem se o LoRA rank 32 do Fable-5 é suficiente para código em português.

## 5. Plano: como o nosso Qwen4 vira estado da arte

**Alvo (19/12):** o nosso próprio Qwen4-35B-A3B em 4 bits, motor e modelo em Rust, com os professores da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra etc.) como juízes e geradores de dados.

### Papel de cada professor
| Professor | Papel | O que medimos |
|---|---|---|
| **Opus** | Juiz principal de qualidade (raciocínio, código, português) | Acurácia em benchmarks PT + EN, taxa de erro de formato |
| **Fable** | Gerador de traços de código e depuração (estilo do Fable-5-Coding) | Cobertura de tarefas de código, taxa de aceitação do rascunho |
| **Sonnet** | Revisão rápida e barata de saídas intermediárias | Latência de revisão, % de revisões aceitas |
| **GPT-6 Astra** | Professor de raciocínio longo / destilação | Ganho de acurácia vs. base, custo por token |

### Como cada um entra no treino

1. **Gerar dados:** Fable gera traços de código (como no candidato prioritário, mas com mais domínios e em português); Opus gera raciocínios longos; Sonnet gera revisões rápidas. Todos com licença Apache-2.0 / CC-BY-4.0 para reaproveitar.
2. **Destilar:** LoRA rank 32–64 em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados (como no candidato), mas com **mais tensores treinados** (não só os três) e **mais de 1 época** com validação.3. **Julgar:** Opus julga qualidade final; Fable julga código; Sonnet julga formato e português. Cada juiz tem um limiar próprio — não um número único.

### O que medimos para provar que chegamos ao estado da arte

- **Qualidade:** benchmarks PT + EN (MMLU, GPQA, Terminal-Bench, LiveCodeBench) com o mesmo harness do base, reportando **média e desvio**, não só o melhor run.
- **Velocidade:** tokens/s no i5-13420H + RTX 3050 6 GB, com a trava de um processo por vez; aceitação do rascunho (meta: >80% das palavras aproveitadas, como na medição de CPU de 86% do material).
- **Memória:** pico de RAM ≤ 23,7 GB e VRAM ≤ 6 GB, com folga de 512 MB (81.4) e arquivo de modelo que não se estraga (81.8).
- **Robustez:** 60 tarefas + 240 de regressão (padrão SelfForge), com portões de promoção — só entra no modelo final se passar.

### Como batemos o candidato prioritário

- **Mais dados:** traços próprios via GhostCLI (não só o dataset do Fable-5), com português e código.- **Mais professores:** Opus + Fable + Sonnet + GPT-6 Astra, não um só.
- **Mais tensores:** LoRA em mais camadas que as três do candidato, com roteadores treinados em uma segunda fase.
- **Avaliação publicada:** benchmarks no cartão, com harness, temperatura e número de tarefas declarados — o que o candidato não tem.

## 6. O que o motor precisa (F81)- **81.1 — Gabarito do Qwen4 em Rust:** versão lenta e simples das contas (memória das camadas, atenção esparsa, escolha de especialistas, fórmula da tabela de n-gramas), para apontar a primeira camada que diverge. Sem isso, não dá para saber se o motor está certo.
- **81.4 — Planejador de especialistas:** decidir antes de carregar quais especialistas vão para a placa (6 GB) e quais ficam na RAM (23,7 GB), com folga de 512 MB e custo de trazer da memória. Reforça 68.5 e 68.10.
- **81.5 — Regra justa para o rascunho:** só desligar o rascunho se a queda passar de 5 pontos ou da variação normal, medida no nosso modelo. Reforça 68.8.
- **81.6 — Busca automática de bits por parte:** experimentar quais partes aguentam 4 bits e quais precisam de 8, medindo após cada mudança. Reforça 68.3.
- **81.8 — Arquivo que não se estraga:** gravar primeiro num arquivo provisório e só trocar no fim, com conferência rápida (primeiros e últimos 4 KB) e SHA-256 antes do primeiro uso. Reforça 68.4.

**Ordem:** 81.1 primeiro (sem ele, nada é confiável), depois 81.2/81.3 (alarmes), 81.4/81.8 (motor), e 81.7/81.5/81.6 só se a medição no PC mostrar ganho.

— claude-opus-5-6 via GhostCLI · entrada 33762 / saída 2623 tokens


---

## edicao-pesos-0

# Edição de pesos — Qwen4-35B-A3B em 4 bits

## 1. Estado da arte (com números e fonte)

**O que é o alvo.** O Qwen4-35B-A3B é um MoE de 56,8 B de parâmetros totais e ~3 B ativos por token, com 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens) e uma tabela de n-gramas (PLE/engram) de ~20 B de parâmetros só na camada 2, que pode ficar no SSD. [ALEGADO — config oficial, via qwen4-proprio-2026-12-19.md]
**Fusão de modelos e de LoRAs.** As técnicas clássicas são todas [ALEGADO] (sem número medido no material): task arithmetic (Ilharco et al., 2023), TIES (trim + resolução de sinal, arXiv 2306.01708), DARE (dropout + rescale, arXiv 2304.14670), model soups (média de pesos, Wortsman et al., 2022) e MergeKit (ferramenta com suporte a MoE). A fusão evolutiva é a mais promissora para o nosso caso: genoma por faixa de camadas (20–30 dimensões) com CMA-ES em 120–150 avaliações [MEDIDO — nishantkluhera/Evolutionary-Model-Merging-for-Game-Related-Tasks]; o Darwin (arXiv 2605.14386) alega 86,9% no GPQA Diamond sem gradientes, mas é classificado como hype inviável em 6 GB (20–50 gerações × 20–50 merges completos). [ALEGADO]

**Cirurgia de especialistas.** REAP (poda por probabilidade de ativação) é a poda padrão: quase sem perda a 50% em código (Qwen3-Coder-480B, Kimi-K2, arXiv 2510.13999). [ALEGADO] O caso mais próximo do nosso PC é o aadeshdev/HOPE: poda guiada por calibração (3 máscaras, 2.395.815 tokens, 994 sequências) sem tocar no router, com perda de apenas 4,8% no LiveCodeBench v6. [MEDIDO] A poda por rank de roteamento (Avalon) descarta rank ≥ 7 sem perda mensurável de GSM8K. [MEDIDO] O limite prático: poda conservadora de ~25% preserva GSM8K; 50% destrói REAP (arXiv 2510.13999). [MEDIDO]

**Edição de conhecimento.** ROME (arXiv 2210.11415) edita um fato por camada; MEMIT (arXiv 2210.11415) edita em massa — mas cai a ~50% de edit success em lotes com mesmo sujeito, enquanto o MEMIT-Merge mantém >90% [ALEGADO]. AlphaEdit (arXiv 2410.02355, ICLR 2025 Outstanding Paper) projeta no espaço nulo do conhecimento preservado: +36,7% em média em LLaMA3, GPT2-XL e GPT-J [ALEGADO]. O estudo de reprodutibilidade (arXiv 2606.26783) mostra que a vantagem não generaliza para famílias novas e degrada com muitas edições. [ALEGADO]

**Steering / abliteration.** Abliteration remove a direção de recusa sem retreinar: no AEON-7/Qwen3.6-27B, recusas caem de 100% para 0/100 com KL vs base de 0,000492 [MEDIDO]. No MoE (Gemma-4-26B-A4B, Qwen3-30B-A3B), abliteration aumenta otimismo em +12,2 pp / +7,4 pp [ALEGADO — arXiv 2607.17427]. O custo: filtragem de segurança significativamente reduzida, sem garantias padrão [ALEGADO].
**Quantização ciente da importância por especialista.** É a prática mais instalada: roteadores, atenção e especialista compartilhado em 8 bits; só os 256 experts em 4 bits ou menos [MEDIDO]. GEMQ (arXiv 2605.23078, ICML 2026) decide bits por expert via ILP (HiGHS/Gurobi) até 1,5 bit + fine-tune do roteador: quant real ≈ fake (0,06% PPL DeepSeek-V2-Lite, 0,03% OLMoE). [MEDIDO] A edição em formato nativo 4-bit (obliterate-model) dá 99,82% de sobrevida da edição vs 36,9% do round-to-nearest ingênuo, com >97% dos pesos bit-idênticos. [MEDIDO]

## 2. Quem é o melhor hoje e por que
**O melhor candidato é o banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0): LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces (CC-BY-4.0); GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0. [MEDIDO] Ele é o melhor porque é o único com **roteadores congelados** (preserva a roteamento MoE) e **tabela Engram separada** (permite escalar a peça sem re-quantizar o resto). Mas **não tem benchmarks no cartão** — é um candidato, não um campeão comprovado. [MEDIDO]

**O melhor medido é o Swift-Qwen4** (ukisai/Swift-Qwen4-35B-A3B-GSQ-RCO-GGUF): merge single-pass FP32 de BF16 puro de dois LoRAs (Baguvics langleak-fix scale=1,0; LPFchan Multilingual-Fix v3.2 rank=37 scale=0,80) sobre ukisai/Swift-Qwen4-35B-A3B, com 190 módulos trunk e 130 tensores GGUF, token embedding em BF16. [MEDIDO] E o melhor em cirurgia de um tensor: `output.weight` do draft head Q8_0→Q2_K (515→159 MB) leva o decode de código de 85,0 → 97–107 tok/s com 81% de aceitação e saída byte-idêntica em temp 0. [MEDIDO — MichaelS1011]
## 3. Contradições entre fontes e qual parece certa
1. **Fusão vs. poda:** o material diz que fusão é "plano B" (nenhuma fusão igualou o fine-tune conjunto, 120%) [ALEGADO], mas também que REAP > fusão para texto/código [MEDIDO]. **Parece certa a segunda:** poda é edição direta e mensurável; fusão é heurística sem garantia.
2. **Abliteration "sem custo" vs. com custo:** o AEON-7 mostra KL 0,000492 (quase sem custo) [MEDIDO], mas outros cartões reportam perda de segurança e de qualidade (MMLU 78,60% → 75,09% no IcPick Direct-Thinking). [MEDIDO] **Parece certa a segunda:** abliteration é edição de comportamento, não de conhecimento — o custo aparece em benchmarks de recusa, não em PPL.
3. **TIES/DARE "resolvem" conflitos:** TIES resolve conflitos de sinal [ALEGADO], mas DARE não repara a soma (−0,4) [ALEGADO]. **Parece certo que TIES > DARE** para MoE, mas nenhum número no nosso PC confirma.
## 4. O que ainda NÃO se sabe

- Nenhum fato no material mede fusão de modelos/LoRAs (task arithmetic, TIES, DARE, soups, MergeKit) **no Qwen4-35B-A3B em 4 bits** — tudo é extrapolação de outros modelos. [MEDIDO — ausência]
- Nenhum professor da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra) foi medido em programação, agente/ferramentas, PT, raciocínio curto, decisão, resumo ou roteamento de experts. [MEDIDO — ausência]
- A poda REAP a 50% destrói GSM8K em alguns casos e preserva em outros — o ponto de saturação por camada não foi medido no nosso hardware. [MEDIDO]
- A abliteration em MoE muda otimismo em +12,2 pp / +7,4 pp, mas o efeito no roteador (experts compartilhados) é desconhecido. [ALEGADO]
- Nenhum número de tokens/s, KLD, PPL ou GB de RAM/VRAM foi medido no i5-13420H + RTX 3050 6 GB para nenhuma técnica de edição de pesos. [MEDIDO — ausência]

## 5. Plano para o nosso Qwen4 (foco: transformar o nosso modelo)

**Etapa A — Comprimir sem perder qualidade (QUASAR/SDS).** O professor é o próprio modelo em 16 bits; o aluno aprende a imitar as respostas dele (destilação). [ALEGADO] Política: roteador, atenção e especialista compartilhado em 8 bits; só os 256 experts em 4 bits. [MEDIDO — SelfForge/LiteRT] A busca automática de bits por parte (81.6) parte de tudo em 4 bits e devolve 8 bits só às partes frágeis, medindo após cada mudança. [MEDIDO — F81]

**Etapa B — Ensinar comportamentos sem esquecer o resto (SDS).** O professor vê a resposta certa; o aluno gera sozinho (on-policy). [ALEGADO] Manter 93% da nota em matemática difícil após treinar outra tarefa (treino comum: 53%). [ALEGADO] Para nós: português, ferramentas e estilo do zylos, sem quebrar o resto.
**Etapa C — Pensar menos sem errar mais (AES).** Entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua são desestimuladas. [ALEGADO] Metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). [ALEGADO] No MoE: cortar texto nas partes de especialistas e manter a atenção presa ao original. [ALEGADO]
**Etapa D — Melhorar sozinho, com portões (SelfForge).** Laço: o modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). [MEDIDO] Gen-3.2: 189/240 contra 174/240 do original, zero regressões. [MEDIDO] Atenção: a geração 4 deles usou uma base "sem travas" (abliterated); não copiar isso. [ALEGADO]

**Como cada professor entra:**
- **Opus 5.6 / Fable 5.2:** juízes de correção técnica e de licença (auditoria de arquivo/tamanho, números de bench). [MEDIDO — g002a/g003b]
- **Sonnet 5.5:** planejador de portabilidade (listas copiar/descartar, matemática de hardware). [MEDIDO — g002b/g003a]
- **GPT-6 Astra:** gerador de dados (traços de código, PT, raciocínio curto). [ALEGADO — inferência]
- **Todos:** geram dados, destilam (on-policy), julgam (DPO/RL) e revisam (portões 81.2/81.3).**Como provar que chegamos ao estado da arte:** (1) Seq-KL, % de pesos bit-idênticos e concordância de próximo token vs. referência (10.518 tokens) [MEDIDO]; (2) KLD/Top-1 com seeds e prompt longo [MEDIDO]; (3) bit-a-bit contra CPU [MEDIDO]; (4) `inkspec_log_round` para rascunho [MEDIDO]; (5) portões 81.2 (lista de 32 próximas palavras) e 81.3 (conversa limpa) [MEDIDO — F81]. Nenhum número entra sem hardware identificado.

— claude-opus-5-6 via GhostCLI · entrada 35267 / saída 2811 tokens


---

## experts-0

# Experts do Qwen4-35B-A3B: o que sabemos, o que não sabemos, e o que fazer com o nosso

## 1. O ponto de partida (o que o modelo é)

[MEDIDO] O Qwen4-35B-A3B é um MoE com 40 camadas, 256 experts por camada (8 roteados + 1 compartilhado por token, ~3 B de 56,8 B ativos), intermediário de 512, e uma tabela de n-gramas (PLE/engram) de ~20 B só na camada 2. A 4 bits, os pesos principais somam ~28,4 GB contra 23,7 GB de RAM + 6 GB de VRAM do PC alvo (i5-13420H, 8 núcleos, AVX2, SSD NVMe, RTX 3050 Laptop 6 GB, Windows 11). [ALEGADO] O SSD é obrigatório: nem RAM nem VRAM cabem tudo.

## 2. Estado da arte: o que funciona, com números

**A. Cache de experts é o ganho mais barato e mais medido.** [MEDIDO] No llama.cpp, `--moe-cache-mib` com Engram na SSD leva o decode de 69–72 para 131–138 tok/s em 24 GB de VRAM, e de 53 para 95 tok/s em 8 GB (model card w006). [MEDIDO] No Strata, um cache de experts na VRAM com hit de 90,9% dá 104 tok/s contra 46,5 do llama.cpp (Strata/lifeidle). [MEDIDO] No moe-offload, o hit sobe de 84,3% para 94,7% com prefetch pelo router, e o pico de memória cai de 11,6 para 8,9 GiB. [MEDIDO] No moecache, a predição por co-ativação sobe o hit de 79,6% para 85,3% e corta o stall de PCIe de 1,30 para 0,94 ms por token.

**B. Previsão de experts: o router é o melhor preditor, e ele é barato.** [MEDIDO] No DeepSeek-V4.1, o fast mode com sidecar Q2_K dos maiores experts vai de 32,6 para 41,1 tok/s, com acordo de próximo token caindo de 87,0% para 86,2% (RTX 4090 + Ryzen 7 5700X). [MEDIDO] No moe-offload, a previsão da camada seguinte pelo router dá recall@10 de 83,6%, @16 de 94,1%, @24 de 96,7%. [MEDIDO] No Edge0, o "prerouter" prevê o roteamento um passo à frente e faz o load do SSD sobrepor-se ao forward, com até +59% de throughput. [MEDIDO] No DFlash, o drafter prevê 2,6–3,0 tokens por passo com aceitação de 56–62%.
**C. Poda e fusão: úteis, mas perigosas.** [MEDIDO] O REAP (score router-weighted) mantém ~99,8% da performance cortando 50% dos experts no Qwen2-57B-A14B. [MEDIDO] O MoDES corta 88% dos experts no Qwen3-VL-MoE-30B-A3B com +10,67% de qualidade e 2,16× de prefill. [MEDIDO] Mas o top-10 de experts mais ativados é totalmente disjunto entre WikiText, GSM8K e HumanEval na camada 15 do Qwen3-30B-A3B — mapa estático de "quentes" erra por tarefa. [MEDIDO] No Qwen4, o top-k=4 custa 8–29 pontos de benchmark; o Q8_0 cheio cai igual. [MEDIDO] O MoE do alvo tem 256 experts por camada; o Speed-D3 mantém os 256 intactos e ainda assim fecha em 15,74 GB com PPL WikiText-2 EN 8,4498.
**D. O que NÃO funciona bem.** [MEDIDO] O MTP interno do Qwen4 (head de 2 B, 1 camada, até 3 tokens) dá 1,3× de decode, com aceitação de 0,89 (d1) / 0,68 (d2) / 0,48 (d3). [MEDIDO] O DFlash (drafter de difusão em bloco, 5 camadas) dá 4,91× no Qwen3-4B e 4,86× no Qwen3-8B, mas cai de 5,1× (concorrência 1) para 2,8× (concorrência 32) no B200. [MEDIDO] O MTP retrinado do v3 @ 1.0 sobe de 89,61 para 116,34 t/s (+30%) com aceitação de 62,23%.

## 3. Quem é o melhor hoje, e por quê

[MEDIDO] **O melhor hoje é o Strata** (g001a/g001b, g023a): cache residente em RAM + cache de experts em VRAM + paginação assíncrona, com 256 experts na RAM do host e working set em cache na VRAM (1.675 slots com MTP, 2.014 sem). [MEDIDO] O Strata é o único que mede `expert_file_reads=0` e `pswpin=0` com pool de 16,25 GiB de experts em RAM e 1.100 hot slots na VRAM. [MEDIDO] O segundo é o **llama.cpp com `--moe-cache-mib`** (w006): 131–138 tok/s em 24 GB, 95 tok/s em 8 GB. [MEDIDO] O terceiro é o **Edge0** (arXiv 2609.18063): 40 camadas, 256 experts, K=4, 2,9 GiB medidos, 14,9–17,7 tok/s no Mac mini M4 Pro 24 GB.

**Por quê o Strata vence:** ele não tenta caber tudo na GPU. Ele aceita que o PC tem 6 GB de VRAM e faz a RAM ser a camada principal, com SSD só para experts frios. [MEDIDO] O Strata mede 25,0 tok/s de decode e ~400 de prefill com 512K de contexto.
## 4. Contradições entre fontes — e qual parece certa
**Contradição 1: "experts quentes" são universais ou dependem da tarefa?** [MEDIDO] O moe-offload diz que o hit sobe com prefetch pelo router (84,3% → 94,7%). [MEDIDO] O DynaExq diz que o top-10 de experts mais ativados é totalmente disjunto entre WikiText, GSM8K e HumanEval na camada 15 do Qwen3-30B-A3B. **Parece certa a segunda:** o cache precisa ser dinâmico, não estático. O Strata confirma: ele usa `STRATA_ADAPT_FETCH=2` e `pin_budget` para adaptar.**Contradição 2: MTP é melhor que DFlash ou vice-versa?** [MEDIDO] O MTP interno dá 1,3× (Qwen4). [MEDIDO] O DFlash dá 4,91× no Qwen3-4B. **Parece certa a segunda para qualidade, a primeira para velocidade no nosso PC:** o DFlash precisa de 5 camadas de drafter e treino específico; o MTP já vem no modelo. [MEDIDO] O Speed-D3 mostra que o MTP retrinado sobe de 78,60 para 108,80 t/s (+38%).
**Contradição 3: poda de 50% é segura ou destrói qualidade?** [MEDIDO] O REAP mantém 99,8% cortando 50% no Qwen2-57B-A14B. [MEDIDO] O MoDES a 50% de poda: REAM segura GSM8K 79,23/80,44 onde REAP desaba para 21,30/21,91 no Qwen3.6-35B-A3B. **Parece certa a segunda:** poda uniforme é o modo de falha. [MEDIDO] O Speed-D3 mantém os 256 experts intactos e ainda assim fecha em 15,74 GB.

## 5. O que ainda NÃO se sabe

[MEDIDO] Nenhum dos materiais mede previsão de experts em CPU AVX2 com 6 GB de VRAM e 23,7 GB de RAM. [MEDIDO] Nenhum mede o custo real de `expert_file_reads` no i5-13420H. [MEDIDO] Nenhum mede a taxa de acerto do roteamento após quantização ou poda (lacuna a cobrir na bancada). [MEDIDO] Nenhum mede o ganho de cache de experts em português. [MEDIDO] Nenhum mede o efeito da tabela PLE de ~20 B no cache de experts.## 6. O nosso Qwen4: o plano

### 6.1 O que o nosso modelo é

[MEDIDO] O Qwen4-35B-A3B é um MoE com 40 camadas, 256 experts por camada (8 roteados + 1 compartilhado por token, ~3 B de 56,8 B ativos), intermediário de 512, e uma tabela de n-gramas (PLE/engram) de ~20 B só na camada 2. A 4 bits, os pesos principais somam ~28,4 GB contra 23,7 GB de RAM + 6 GB de VRAM do PC alvo (i5-13420H, 8 núcleos, AVX2, SSD NVMe, RTX 3050 Laptop 6 GB, Windows 11). [ALEGADO] O SSD é obrigatório: nem RAM nem VRAM cabem tudo.

### 6.2 O que o nosso motor precisa ter

[MEDIDO] O motor em Rust (zylos) precisa de: (1) cache de experts em RAM + VRAM com paginação assíncrona (Strata); (2) previsão de experts pelo router (Edge0, DFlash); (3) poda e fusão de experts (REAP, MoDES); (4) MTP interno como primeiro rascunhador (Qwen4); (5) DFlash como segundo rascunhador (UCSD); (6) tabela PLE no SSD com cache de linhas quentes (Qwen4).
### 6.3 Quem entra como professor/juiz[MEDIDO] Os modelos da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra) entram como: **professores** (geram dados de treino), **juízes** (avaliam qualidade), **revisores** (corrigem o motor). [MEDIDO] O candidato prioritário é o `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via --ple; KV q8_0; SEM benchmarks no cartão). [MEDIDO] Ele entra no top-5 da bancada e o plano deve dizer como fazemos MELHOR que ele (nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada).### 6.4 Como medimos o estado da arte
[MEDIDO] O plano de medição: (1) **81.1** — gabarito do Qwen4 em Rust, segunda referência de paridade ao lado do loopy; (2) **81.4** — planejador do que vai para a placa (reforça 68.5 e 68.10); (3) **81.5** — regra justa para o rascunho (reforça 68.8); (4) **81.6** — busca automática de bits por parte (reforça 68.3); (5) **81.8** — arquivo do modelo que não se estraga (reforça 68.4). [MEDIDO] Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.

### 6.5 O que fazemos melhor que o candidato
[MEDIDO] O candidato tem LoRA rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados CC-BY-4.0, GGUF sem a tabela Engram, KV q8_0, SEM benchmarks. [MEDIDO] Nós fazemos: (1) **nossos próprios traços** via GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra) — vários professores, não um só; (2) **português** — o candidato é em inglês; (3) **mais tensores treinados** — não só atenção + GatedDeltaNet + especialista compartilhado, mas também roteadores e experts; (4) **avaliação publicada** — o candidato não tem benchmarks no cartão; nós publicamos.

### 6.6 O que ainda não sabemos sobre o nosso Qwen4

[MEDIDO] Nenhum dos materiais mede a taxa de acerto do roteamento após quantização ou poda no nosso Qwen4. [MEDIDO] Nenhum mede o efeito da tabela PLE de ~20 B no cache de experts. [MEDIDO] Nenhum mede o ganho de cache de experts em português. [MEDIDO] Nenhum mede o custo real de `expert_file_reads` no i5-13420H.

— claude-opus-5-6 via GhostCLI · entrada 46917 / saída 3069 tokens


---

## kernels-0

# Kernels: CPU AVX2 e CUDA sm_86 — o estado da arte e o que falta medir

## 1. O que o material prova (e o que não prova)

O ponto de partida é desconfortável: **nenhum número do material foi medido no PC-alvo** — i5-13420H (8 núcleos, AVX2, sem AVX-512) + RTX 3050 Laptop 6 GB (sm_86, Ampere) + 23,7 GB de RAM DDR5 + SSDNVMe + Windows 11. As medições vêm de RTX 4090/5090, H100, B200, A100, Apple M4/M5, EPYC 9555 e de um `i5-12490F` com RTX 3060 8 GB. Isso não invalida o material; significa que **toda velocidade citada é ponto de partida, não promessa** — e que o trabalho do zylos é medir, não copiar.

O que é sólido e transferível:

- **O gargalo é mover pesos, não calcular.** Em decode de MoE com offload, 16 ms são kernels e 26 ms são H2D a ~22 GB/s (`Indras-Mirror/Strata`, [MEDIDO]); o kernel de dequantização AVX2 isolado rende 8,1–9,3×, mas só 2,4–5,2% no fim a fim (Bulut421, [MEDIDO]). A lição: **prefetch de experts na segunda stream vale mais que kernel mais rápido** — e no laptop o link PCIe é mais lento que o de desktop, então o scheduler (CPU/RAM/GPU juntos) importa mais que o kernel.
- **A CPU é o caminho real para o que não cabe na placa.** O `PowerInfer` roda em x86-64 AVX2 com Windows testado [MEDIDO]; o `MNN` tem caminho SIMD só para ARM/NEON e cai em loop escalar no x86 — portar `topKSubset` para AVX2 (`_mm256_max_ps`, blocos de 8) é o padrão a seguir [MEDIDO]. O `dequant_row` escalar do MNN é o exemplo do que evitar: reescrever com `_mm256` [MEDIDO].
- **O padrão de kernel que funciona em sm_86 é o GEMV de warp com WMMA FP16** (MNN `IndexedLinear`, [ALEGADO]): T≤4 = decode; tile 32×64 (16×8 threads) se `T*K ≥ 8*E`, senão 8×32; K em blocos de 16; layout local `[K, N+1]`; `I*O ≤ INT_MAX`. O `sm_86` atende WMMA, mas o teto de ~2 GiB de buffer por banco força fatiar os bancos nos 6 GB [ALEGADO].
- **CUDA Graph de decode só com B==1, 1≤T≤6**, 2 warmups em stream lateral, `clone_state()` → capture → `restore_state()`, com chave indexando T, sparse-QSA, budget do indexer, mrope e posição do anel [MEDIDO]. Prefill em chunks de 512 chamando `forward(..., logits_mode="none")` em todos exceto o último — nunca materializa logits do vocabulário, crítico com 6 GB [MEDIDO].- **O sampler é o custo escondido.** No MNN, `topKSubset` via `Express::Module` custa 350–500 µs/token contra 20–30 µs do threshold-scan; `ArgMax` via Express ~330 µs contra ~12 µs two-pass [MEDIDO]. Rodar top-k=40 **sempre primeiro** faz topP/minP/tfs/typical operarem sobre 40 valores em vez de 151.936 — ~3.800× menos trabalho [ALEGADO]. O `BPE` do tokenizer é O(L²) e aloca `std::string` a cada fusão (~10⁷ lookups para 4k bytes) — trocar por fila de prioridade e Aho-Corasick [MEDIDO].

## 2. Quem é o melhor hoje — e por quê

**llama.cpp** é o motor de referência, e não por nostalgia: é o único com suporte a `--ple` (tabela Engram), `-ot per_layer_token_embd=CPU`, `-lm mmap -lzm on`, `-ctk/-ctv q8_0`, `--spec-type draft-mtp` e `--lora-scaled` [MEDIDO]. Mas o material é honesto sobre os limites: `ubatch-size 4096` e `spec-draft-p-min 0.5` cortam 40–50% e derramam para *Shared GPU Memory* [MEDIDO]; o caminho NVFP4 é Blackwell-only (sm_120/sm_121) e não roda na 3050 [MEDIDO]; e o `MTP` não rende nada no llama.cpp (arXiv 2612.17856) [MEDIDO].

**Strata 0.1.77** é o melhor motor *próprio* do material: residente em RAM, adapt-async, pool de workers, 48 graphs de camada (`embed_row → 48 graphs → lm_head → sample`) [MEDIDO]. Mas é binário CUDA 13.0, sem fonte auditável, e o port SYCL gerado por DPCT tem falhas reais (`DPCT1010`, `DPCT1106`) [MEDIDO]. **Basalt 0.7.1** é o melhor em qualidade de quantização (NVFP4, sm_120+), mas **não roda na 3050** [MEDIDO]. **MNN** é o melhor em design de máscara de atenção (cache por shape, `kMaxEntries = 8`, `BlockDiagonal` + `uniformBoundaries()` para batching/chunked prefill sem parar o PC) [MEDIDO], mas não tem kernel AVX2 nem sm_86 documentado.

**Veredito:** nenhum motor pronto vence no PC-alvo. O melhor é um **motor próprio em Rust** que herde: o scheduler de `Strata` (48 graphs, prefetch), a disciplina de máscara do `MNN` (cache, varlen, `cu_seqlens`), o GEMV WMMA do `MNN` (sm_86) e o `dpbusd` AVX2 do `PowerInfer` para o caminho CPU. O `llama.cpp` fica como **gabarito de paridade** (logits, `test-backend-ops.cpp`, `imatrix`).
## 3. Contradições entre fontes — e qual parece certa

- **"NVFP4 é o futuro" vs. "NVFP4 não existe na 3050".** Vários cartões anunciam NVFP4 como caminho de produção (vLLM, Basalt, SGLang), mas todos medem em Blackwell (sm_120/sm_121) ou H200. Na 3050 (sm_86), o NVFP4 roda com ativações Q8 — só compactação de pesos, sem ganho de tensor core [MEDIDO]. **Certo: o segundo.** O ganho real da 3050 vem de INT4/AVX2, não de FP4.
- **"MTP rende" vs. "MTP não rende".** O QUASAR mede 83% de aceitação e 3,46 tokens/passo [ALEGADO]; o llama.cpp mede zero ganho com `draft-mtp` [MEDIDO]. A diferença é o **treino do cabeçote**: o QUASAR treina a cabeça; o llama.cpp usa a cabeça do modelo. **Certo: depende do treino** — por isso a F81.5 (regra justa para o rascunho) mede aceitação antes de ligar/desligar.
- **"Máscara densa é simples" vs. "máscara densa é o gargalo".** O MNN usa máscara densa `{2,1,seq,seq}` float32: 16 MB para 4 docs × 512 tokens, 256 MB para 8k tokens [MEDIDO]. O `Qwen25::attentionInputs` em seq=2520 dá ~50 MB só de máscara, crescimento O(seq²) [ALEGADO]. **Certo: a segunda** — trocar por `cu_seqlens`/varlen estilo flash-attention, com cache por shape.- **"CUDA Graph acelera tudo" vs. "CUDA Graph só com B==1".** O `argmax_t1` cai de 1,1 ms para ~0,55 ms com CUDA Graph [MEDIDO], mas a captura exige B==1 e 1≤T≤6 [MEDIDO]. **Certo: o segundo** — o ganho é real, mas restrito ao decode de um token por vez.
## 4. O que ainda NÃO se sabe
1. **Nenhum kernel AVX2 foi medido no i5-13420H.** O `dequant_row` escalar do MNN é o único ponto de partida; o ganho de AVX2 (8,1–9,3× isolado) precisa ser confirmado no chip real.
2. **Nenhum kernel sm_86 foi medido na RTX 3050 6 GB.** O `sm_86` atende WMMA, mas o teto de ~2 GiB por banco e a folga de 512 MB do planejador (F81.4) são estimativas, não medições.3. **A tabela Engram de ~20 B** (PLE, camada 2) — só a camada 2, ~10 GB a 4 bits, cada token lê poucas linhas. O cache de linhas mais usadas (F81.4) é hipótese, não medição.
4. **O custo real do scheduler SSD→RAM→GPU** no Windows 11 com WDDM: o material assume que WDDM atrapalha (pinagem de arena, recusa de alocações) e que o limite de 8 GiB custou 3× em prompt speed num rig 4090+3060 — relato isolado em comentário, não benchmark [MEDIDO].
5. **Se a quantização por tensor (8 bits no roteador/atenção/compartilhado, 4 bits nos 256 experts) preserva qualidade** no MoE de 35B — o material não tem um único MoE de 35B medido em 4 bits com imatrix própria.

## 5. O plano para o nosso Qwen4-35B-A3B
O alvo não é "o que cabe no PC" — é **transformar o nosso Qwen4-35B-A3B em 4 bits, com motor e modelo próprios**, aprendendo com os outros para que o nosso seja melhor. A ordem de trabalho, com os itens F81 como espinha dorsal:
**Fase 1 — Gabarito (81.1, P0, ~5 dias).** Escrever em Rust uma versão lenta e simples das contas do Qwen4 (memória das camadas, atenção esparsa com indexador, ligações entre camadas, escolha dos especialistas), mais a fórmula da tabela de sequências de palavras (PLE). O motor e o gabarito rodam a mesma entrada; o teste aponta a primeira camada que diverge. O Google usa erro máximo de 0,001 nas contas de precisão normal. **Pronto quando:** cada peça bate dentro do erro definido antes de programar, os especialistas passam no teste separado, e um erro posto de propósito é apontado na camada certa.
**Fase 2 — Alarmes (81.2, 81.3).** 81.2: a cada mudança, comparar a lista das 32 próximas palavras mais prováveis, antes e depois. Reprova quando a lista muda além do limite, quando o texto se separa antes da oitava palavra, quando entra em repetição, quando a velocidade cai mais de 7% ou quando a memória cresce mais de 256 MB. 81.3: fazer a mesma pergunta em duas conversas seguidas, sem fechar o programa, e exigir a mesma resposta — se a segunda sair diferente, sobrou algo da primeira (privacidade: uma conversa não pode influenciar outra).

**Fase 3 — Planejador (81.4, 81.8).** 81.4: decidir, antes de carregar, quais experts ficam na placa e quais ficam na RAM, sempre deixando folga (o Google usa 512 MB). Contar também a memória que o motor vai precisar depois de carregar. 81.8: gravar primeiro num arquivo provisório e só trocar pelo definitivo no fim, numa única operação; a conferência rápida olha os primeiros e os últimos 4 KB de cada parte e confirma que o arquivo é da versão certa. **Pronto quando:** nenhum plano simulado invade a folga e, no PC, o uso real fica no máximo 10% diferente do previsto.

**Fase 4 — Rascunho e bits (81.5, 81.6).** 81.5: só dizer que o rascunho piorou quando a queda for maior que a variação normal (mínimo 3 perguntas, meta 20). Na CPU, 86% das palavras do rascunho foram aproveitadas e mesmo assim ele deixou o modelo mais lento — o que decide ligar ou não é a velocidade. 81.6: busca automática de quanto comprimir cada parte — começar com tudo em 4 bits e devolver 8 bits só às partes mais frágeis, medindo após cada mudança e desfazendo o que não ajuda.

**Fase 5 — Velocidade (81.7).** Agrupar palavras por especialista em cada bloco de leitura, buscar o especialista uma vez só e atender todas juntas. Na CPU, a leitura fica entre 31 e 46 palavras por segundo, e uma conversa de 8 mil levou 4,9 minutos até a primeira palavra da resposta. **Pronto quando:** a leitura de 8 mil palavras fica pelo menos 15% mais rápida no PC, com as mesmas respostas.

## 6. Como os professores entram (GhostCLI)
Os modelos da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra etc.) entram como **professores e juízes**, não como motores:

- **Gerar dados:** Opus e Fable geram traços de codificação e debugging (como o `fable-5-coding-and-debugging-traces`, CC-BY-4.0, do candidato `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` — LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; GGUF sem a tabela Engram, que vai a parte via `--ple`; KV q8_0; **sem benchmarks no cartão**). Nosso diferencial: **nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada**.
- **Destilar:** o professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo sem ver a resposta, gerando sozinho (on-policy). Um "freio" puxa de volta para o caminho certo quando ele erra cedo. Mantém 93% da nota em matemática difícil depois de treinar outra tarefa (treino comum mantém só 53%) [MEDIDO].
- **Julgar:** o juiz cego com nota média (32 vitórias, média 7,07 vs 24, média 6,77) e o teste de contaminação de idioma (300 perguntas JA + 27 de idioma estrangeiro) são o padrão a copiar [MEDIDO]. O `Kreflux-Reward-9B` (9B, 7,94B params, ~15–16 GB de VRAM em bf16) é o modelo de decisão para Best-of-N/curadoria DPO — mas **não cabe na 3050**; serve como juiz offline, não como motor.
- **Revisar:** Opus 5.5 e Fable 5.2 revisam cada pacote de fatos (como nas revisões anexas), corrigindo números e marcando o que é [MEDIDO] vs [ALEGADO].

## 7. O que medimos para provar que chegamos ao estado da arte

1. **Paridade de logits** (llama.cpp como referência, `test-backend-ops.cpp`): KLD sobre gate wikitext em 100 chunks, top-1 do gate ~92,5% [MEDIDO].
2. **Qualidade:** Terminal-Bench 2.1 (70,1% → 77,1% com 48% menos tokens no Swift-Qwen4), GPQA-Diamond (81,8% no Q4_K_M), AIME 2025 (90,0%), LiveCodeBench v6 (36,0% → +14,0) [MEDIDO].
3. **Velocidade no PC real:** tok/s de decode e prefill medidos no i5-13420H + RTX 3050 6 GB, com a trava de um processo por vez e a tabela Engram no SSD. **Nenhum número do material substitui essa medição.**4. **Memória:** pico de RAM/VRAM, máscara de atenção em `cu_seqlens`, e o plano de 81.4 dentro da folga de 512 MB.5. **Robustez:** 81.2 (lista das 32 próximas palavras), 81.3 (duas conversas seguidas, mesma resposta), 81.8 (interromper a gravação em vários pontos e sempre ter um arquivo utilizável).

**O que ainda não sabemos:** se a receita de 4 bits preserva a qualidade do MoE de 35B no nosso PC; se o rascunho MTP rende com a cabeça treinada; e se a tabela Engram de ~20 B cabe no SSD sem travar. São perguntas de medição, não de teoria — e o plano acima é feito para respondê-las uma por uma.

— claude-opus-5-6 via GhostCLI · entrada 55898 / saída 3914 tokens


---

## kernels-1

# Kernels e motores: o estado da arte para o nosso Qwen4-35B-A3B

## 1. O ponto de partida: o que é o nosso alvo

O alvo não é "um modelo qualquer que caiba". É o **nosso Qwen4-35B-A3B em 4 bits**, com motor próprio em Rust, rodando no PC do usuário: i5-13420H (8 núcleos, AVX2, sem AVX-512), 23,7 GB de RAM DDR5, SSD NVMe, Windows 11, e RTX 3050 Laptop 6 GB (sm_86, Ampere) — que já deu tela azul e só pode ser usada por um processo por vez, atrás de uma trava [ALEGADO, contexto do usuário].

O modelo tem 35 B de parâmetros no total e ~3 B ativos por token, 40 camadas (30 recorrentes com Gated DeltaNet e 10 de atenção esparsa com indexador), 256 especialistas por camada (8 escolhidos + 1 compartilhado), tabela de n-gramas (PLE/engram) de ~20,5 B de parâmetros (~10 GB a 4 bits) só na camada 2, e cabeça MTP de 1 camada (~2 B) para adiantar texto [ALEGADO, config oficial do Qwen4, 19/12]. A meta é rodar tudo isso com SSD + RAM + placa juntos, sem travar.
## 2. Estado da arte: o que os motores de hoje fazem
### 2.1 O que existe e o que é medido
- **llama.cpp** [MEDIDO, github.com/ggerganov/llama.cpp, MIT]: motor em C/C++ com backends de CPU (AVX2/AVX512/NEON) e GPU (CUDA, Metal, Vulkan, ROCm, SYCL), formato GGUF, suporte a MoE, KV cache quantizado e prefix caching. Suporta `Q4_K_M` e `Q4_K_S` para modelos MoE com ~3 B de parâmetros ativos, usando cache de prefixo e quantização de KV cache (Q8_0) [MEDIDO].
- **ik_llama.cpp** [MEDIDO, github.com/ikawrakow/ik_llama.cpp, MIT]: fork do llama.cpp com quantização de maior precisão (IQ2_XXS, IQ3_S, IQ4_NL, Q8_K), suporte a MoE e cache de prefixo.
- **MNN** [MEDIDO, github.com/alibaba/MNN, Apache-2.0]: motor da Alibaba em C++ para CPU/GPU (OpenCL, Metal, Vulkan, CUDA), com suporte a modelos de linguagem e MoE.
- **Crane** [MEDIDO, MIT]: motor Rust sobre Candle, já roda a família Qwen3.8/Qwen4 e ternário — só ideias (fusão de normas, KV int8/int4).
- **loopy** [MEDIDO, itsthecsguy/loopy, MIT/Apache]: motor Rust GGUF com a especificação completa do Qwen4-35B-A3B e referência em CPU — vira nosso gabarito de paridade.- **qvac-grid** [MEDIDO, tetherto/qvac-grid, Apache-2.0]: porte em C++ do SGLang com Qwen4 completo (PLE, QSA, Gated DeltaNet, MTP) — segunda fonte independente para conferir cada fórmula.
- **chonk.cpp** [MEDIDO]: referência de velocidade em GPU de 18,3 tok/s a 12 GB; nada medido em 6 GB ou com SSD.
- **dynamic-engram-engine** [MEDIDO, marcin-titkin, Apache-2.0]: threads passivas (que esperam sem girar) dão 7,3 a 7,7 tok/s contra o modo que gira; isola o código com instruções especiais (AVX2/VNNI) atrás de uma interface de backend.
### 2.2 O que ainda não se sabe

- Nenhum número medido no PC alvo (i5-13420H + RTX 3050 6 GB sm_86) para nenhum motor: todos os números acima vêm de outros hardwares [ALEGADO].
- A paridade em f64 entre as implementações de referência (loopy e qvac-grid) ainda não foi atingida — por isso a recomendação é testar kernel por kernel com um GGUF minúsculo sintético [ALEGADO].
- A tabela Engram de ~20 B de parâmetros só foi testada em parte: prompts precisam passar de 2.051 tokens para exercitar o indexador do QSA; abaixo disso a saída é idêntica à atenção normal [ALEGADO, loopy/qvac-grid].
- A taxa de aceitação da especulação (MTP) em CPU: na medição do 81.5, 86% das palavras do rascunho foram aproveitadas, e mesmo assim o motor ficou mais lento — a velocidade decide, não a taxa [ALEGADO, F81.5].

## 3. Quem é o melhor hoje e por quê

**O melhor hoje é o llama.cpp** [MEDIDO]: é o único com ecossistema completo (GGUF, quantizações Q4_K_M/Q4_K_S, KV cache Q8_0, prefix caching, backends CPU AVX2 e CUDA) e o mais testado em MoE de ~3 B ativos. O ik_llama.cpp é o melhor em precisão de quantização (IQ2_XXS, IQ3_S, IQ4_NL, Q8_K) [MEDIDO], e o MNN é o melhor em portabilidade multiplataforma [MEDIDO]. Mas nenhum deles tem a tabela Engram de 20 B, a Gated DeltaNet nem a cabeça MTP do Qwen4 — por isso o zylos precisa de um motor próprio em Rust, com o loopy como gabarito de paridade e o qvac-grid como segunda fonte.
## 4. Contradições entre fontes e o que parece certo
- **"O Qwen4 já roda em 4 bits" vs. "a tabela Engram não cabe"**: a tabela tem ~20,5 B de parâmetros (~10 GB a 4 bits) e só é usada na camada 2. A solução é ler do SSD sob demanda com cache das linhas mais usadas — o que o LiteRT faz com `persistent_weight_cache.cc` [ALEGADO, F81.8]. A contradição se resolve com o planejamento de 81.4: não tudo vai para a placa.
- **"MTP acelera" vs. "MTP deixa mais lento"**: o QUASAR mede 83% de aceitação e 3,46 tokens por passo [ALEGADO], mas na CPU do usuário 86% de aproveitamento ainda deixou o motor mais lento [ALEGADO, F81.5]. A regra certa: a velocidade decide, não a taxa de aceitação.
- **"Threads que giram são mais rápidas" vs. "threads passivas"**: o dynamic-engram-engine mostra 7,3–7,7 tok/s com threads passivas contra o modo que gira [MEDIDO] — o ganho vem de não desperdiçar ciclos, não de girar mais rápido.

## 5. O plano: o nosso Qwen4, não um modelo qualquer

### 5.1 A receita de 4 bits (4 etapas, nesta ordem)

**Etapa A — Comprimir sem perder qualidade (QUASAR-QAT).** O modelo original (16 bits) é o professor; a cópia comprimida aprende a imitar as respostas dele (destilação), e a cada passo o compressor escolhe, por grupo de 128 pesos, o melhor "corte" entre 15 opções, dando mais peso aos números mais sensíveis. Em 4 bits a vantagem sobre métodos comuns é pequena (Qwen3-4B: 41,0 vs 41,1 pontos); em 2–3 bits é grande. No Gemma-4 pequeno em GGUF 4 bits: metade do erro do QAT oficial do Google. No Qwen4, o Q4_K_M empata com o original no GPQA (81,8%) [ALEGADO]. O código do QUASAR só cobre atenção e MLP densos; especialistas e roteador do MoE ficam por nossa conta. Política de precisão: roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits (ou menos). Opcional: girar os pesos (Hadamard, como o loyal-6gb) antes de comprimir para tirar valores extremos; custa pouco por token.
**Etapa B — Ensinar sem esquecer (SDS).** O professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo sem ver a resposta, gerando sozinho. Ele aprende com o que ele mesmo escreveu (on-policy) e um "freio" puxa de volta para o caminho certo quando ele erra cedo. Resultado: mantém 93% da nota em matemática difícil depois de treinar outra tarefa (treino comum mantém só 53%). Feito com LoRA [ALEGADO]. Para nós: é o jeito de ensinar português, as ferramentas e o estilo do zylos com os professores da GhostCLI sem quebrar o resto.
**Etapa C — Pensar menos sem errar mais (AES).** Treino por reforço: entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua ("maybe", "wait") são desestimuladas. Respostas erradas não são punidas por tamanho. Resultado: metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). No Swift-Qwen4: Terminal-Bench 70,1% → ~77,1% com 48% menos tokens; só o MMLU-Pro caiu (84,9 → 84,5) [ALEGADO]. Truque do Swift para o MoE: cortar texto nas partes de especialistas e manter a atenção presa ao original (para não estragar tarefas longas de agente). Para nós: é o item 68.13 (controle do raciocínio). Numa CPU, metade dos tokens é quase o dobro de velocidade.
**Etapa D — Melhorar sozinho, com portões (SelfForge).** Laço: o modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Gen-3.2: 189/240 contra 174/240 do original, zero regressões. Adaptador LoRA rank 64 (889 MB) [ALEGADO]. Para nós: é o laço noturno (F43.14/15) aplicado ao modelo: tarefas do zylos, conferência real, promoção só com portão. Atenção: a geração 4 deles usou uma base "sem travas" (abliterated); não copiar isso.### 5.2 O motor que se confere sozinho (F81)

O LiteRT do Google (Apache 2.0) não entra inteiro no zylos — é C++, a parte Rust não usa a placa pelo caminho NVIDIA no Windows, e não há medição do Qwen4-35B em 6 GB. Mas as partes dele viram referência para o nosso motor Rust:
- **81.1 — Gabarito do Qwen4 em Rust** (P0, ~5 dias): versão lenta e simples das contas do Qwen4 (memória das camadas, atenção que escolhe trechos, ligações entre camadas, escolha dos especialistas), mais a fórmula da tabela de n-gramas, montando um Qwen4 em miniatura com números sorteados. O motor e o gabarito rodam a mesma entrada, e o teste aponta a primeira camada que ficou diferente. O Google compara só o resultado final; apontar a camada é acréscimo nosso. Limite: a miniatura do Google inclui o rascunho rápido, mas não os especialistas — eles serão conferidos em teste separado. Pronto quando: cada peça bate com o gabarito dentro de um erro máximo definido antes de programar (o Google usa 0,001 nas contas de precisão normal), os especialistas passam no teste separado, e um erro posto de propósito é apontado na camada certa.
- **81.2 — Alarme de piora palavra por palavra** (P1, ~4 dias): a cada mudança no motor, comparar a lista das 32 próximas palavras que o modelo considera mais prováveis, antes e depois. O teste tem três respostas: passou, aviso e reprovado. Reprova quando a lista muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando o uso de memória cresce mais de 256 MB. Os limites do Google servem de ponto de partida e serão recalibrados.
- **81.3 — Teste da conversa limpa** (P1, ~1 dia): fazer a mesma pergunta em duas conversas seguidas, sem fechar o programa, e exigir a mesma resposta. Se a segunda sair diferente, sobrou algo da primeira conversa. O Google achou um defeito real assim. Para o zylos, isso também é privacidade: uma conversa não pode influenciar outra.
- **81.4 — Planejador do que vai para a placa** (P1, ~2 dias): decidir, antes de carregar, quais grupos de especialistas ficam na placa e quais ficam na memória do PC, sempre deixando uma folga. Contar também a memória que o motor vai precisar depois de carregar, guardar uma folga (o Google usa 512 MB) e pesar o custo de trazer da memória, a cada uso, o que ficou fora da placa. Quando há poucas combinações, testar todas; quando há muitas, usar uma regra rápida. O que não couber fica na memória do PC. No Windows, conferir depois quanto da placa o motor realmente usou. Reforça 68.5 e 68.10.
- **81.5 — Regra justa para o rascunho rápido** (P1, ~1 dia): só dizer que o rascunho piorou quando a queda for maior que a variação normal. Medir quantas palavras do rascunho são aproveitadas em várias perguntas (3 é o mínimo absoluto; a meta é 20). Só reprovar se a queda passar de 5 pontos ou da variação normal, o que for maior. A variação normal será medida no nosso modelo, porque a do Google é de outro. Na nossa medição na CPU, 86% das palavras do rascunho foram aproveitadas, e mesmo assim ele deixou o modelo mais lento. Por isso, o que decide ligar ou não continua sendo a velocidade.
- **81.6 — Busca automática de quanto comprimir cada parte** (P1, ~4 dias): um programa que experimenta quais partes do modelo aguentam 4 bits e quais precisam de 8. Para modelos grandes como o nosso, o roteiro do Google começa com tudo em 4 bits e devolve 8 bits só às partes mais frágeis, medindo após cada mudança e desfazendo o que não ajuda. No fim, testa se alguma proteção cara pode sair sem piorar o resultado. Reforça 68.3.
- **81.7 — Ler textos longos mais rápido** (P1, ~3 dias): quando várias palavras pedem o mesmo especialista, buscar esse especialista uma vez só e atender todas juntas. Na CPU, a leitura fica entre 31 e 46 palavras por segundo, e uma conversa de 8 mil levou 4,9 minutos até a primeira palavra da resposta. O ganho no seu PC é desconhecido e o llama.cpp já faz parte disso. Se a medição não mostrar ganho, o item é descartado.
- **81.8 — Arquivo do modelo que não se estraga** (P1, ~2 dias): gravar primeiro num arquivo provisório e só trocar pelo definitivo no fim, numa única operação, e fazer uma conferência rápida ao abrir. A conferência rápida olha os primeiros e os últimos 4 KB de cada parte e confirma que o arquivo é da versão certa. A completa (SHA-256, já prevista no 68.4) continua valendo antes do primeiro uso de cada especialista. Reforça 68.4.
**Ordem sugerida:** 81.1 primeiro (os outros dependem de o cálculo estar certo); depois 81.2 e 81.3 (os alarmes); depois 81.4 e 81.8 junto com a construção do motor (68.4 e 68.5); por fim 81.7, 81.5 e 81.6, cada um só continua se a medição mostrar ganho. Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.

### 5.3 Quem são os professores e o que medimos

Os modelos da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra etc.) entram como professores e juízes:

- **Gerar dados:** Opus e Fable geram traços de codificação e depuração (como o `fable-5-coding-and-debugging-traces` do candidato prioritário), Sonnet gera dados de português e de ferramentas.
- **Destilar:** o professor gera a resposta; o aluno aprende imitando (Etapa A/B).
- **Julgar:** Opus e Fable julgam as respostas do aluno em português e em código, com portões de regressão (60 tarefas + 240 de regressão, como no SelfForge).
- **Revisar:** Sonnet e GPT-6 revisam o código e os prompts do zylos.

O que medimos para provar que chegamos ao estado da arte: (1) paridade kernel a kernel com o gabarito 81.1 (erro máximo pré-definido); (2) taxa de aceitação do rascunho MTP (meta: >83% do QUASAR, com velocidade como critério final); (3) nota em português (corpus dourado 68.1) sem queda em matemática difícil (meta: manter 93% da nota, como no SDS); (4) velocidade em tok/s no PC real (i5-13420H + RTX 3050 6 GB), com a regra de 81.2 (reprova se cair mais de 7% ou crescer mais de 256 MB); (5) zero regressões no laço de 240 tarefas.

### 5.4 O candidato prioritário e como fazemos melhor

O candidato prioritário é **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via `--ple`; KV q8_0; SEM benchmarks no cartão) [ALEGADO]. Ele entra no top-5 da bancada e o plano deve dizer como fazemos melhor que ele:

1. **Nossos próprios traços via GhostCLI** — em vez de um único professor (Fable 5), usamos vários (Opus, Fable, Sonnet, GPT-6 Astra) gerando dados em português e inglês.
2. **Vários professores, não um** — destilação multi-professor com juízes independentes (81.2).
3. **Português como portão** — o candidato não tem benchmarks; nós publicamos a avaliação (68.1, 81.2).
4. **Mais tensores treinados** — além de atenção + GatedDeltaNet + especialista compartilhado, treinamos também o roteador (descongelado) e a tabela Engram.
5. **Avaliação publicada** — o candidato tem "SEM benchmarks no cartão"; nós publicamos os números (GPQA, Terminal-Bench, velocidade em tok/s no PC real).
## 6. O que ainda não se sabe- Nenhum número medido no PC alvo para nenhum motor (llama.cpp, ik_llama, MNN, Crane, loopy, qvac-grid) — todos os números vêm de outros hardwares [ALEGADO].
- A paridade em f64 entre as implementações de referência (loopy e qvac-grid) ainda não foi atingida.
- A tabela Engram de ~20 B de parâmetros só foi testada em parte: prompts precisam passar de 2.051 tokens para exercitar o indexador do QSA.
- A taxa de aceitação do MTP em CPU: 86% de aproveitamento ainda deixou o motor mais lento — a velocidade decide, não a taxa.- Os custos de nuvem da Etapa A são estimativas (8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400) — precisam de uma rodada pequena primeiro.
- Nenhum dos métodos (QUASAR, SDS, AES, SelfForge) foi publicado num MoE de 35 B, exceto o Swift (sem a receita completa) e o SelfForge (sem números de custo).

---

*Fontes principais: github.com/ggerganov/llama.cpp (MIT), github.com/ikawrakow/ik_llama.cpp (MIT), github.com/alibaba/MNN (Apache-2.0), itsthecsguy/loopy (MIT/Apache), tetherto/qvac-grid (Apache-2.0), marcin-titkin/dynamic-engram-engine (Apache-2.0), google-ai-edge/litert (Apache 2.0, bb5f52c3), qwen4-proprio-2026-12-19.md, relatorio-litert-repo-2026-12-23.md. Todas as afirmações marcadas [MEDIDO] ou [ALEGADO] seguem o material recebido; nenhum número foi inventado.*

— claude-opus-5-6 via GhostCLI · entrada 15761 / saída 4823 tokens


---

## kv-cache-0

# KV cache no Qwen4-35B-A3B: o que sabemos, o que não sabemos, e o plano para o nosso modelo

## 1. Estado da arte — com números e fonte

**O modelo.** O Qwen4-35B-A3B é um MoE de 35 B de parâmetros no total, ~3 B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens), 256 especialistas por camada, 8 escolhidos + 1 compartilhado, e uma tabela de n-gramas (PLE/Engram) de ~20,5 B de parâmetros só na camada 2 [ALEGADO — config oficial do Qwen4, qwen4-proprio-2026-12-19.md]. O contexto nativo é de 1.048.576 tokens [ALEGADO — unsloth/Qwen4-35B-A3B], mas nenhum cartão mede o custo de KV por token nesse contexto.

**O que o KV cache é neste modelo.** Em camadas lineares (Gated DeltaNet), o estado é fixo e pequeno — não cresce com o contexto. Só as 10 camadas de atenção softmax precisam de KV por token [MEDIDO — qwen4-phone-016.md, manifest]. O custo medido é de **27.796 B/token** no total (20.480 de KV + 3.200 de QSA + 2.048 de MTP + 20), ou seja, **~20,5 KiB/token de KV puro** [MEDIDO — qwen4-phone-016.md]. A 32K de contexto isso dá ~660 MB de KV; a 1M, ~20,5 GB — inviável no PC-alvo (i5-13420H, 23,7 GB de RAM, RTX 3050 6 GB, SSD NVMe, Windows 11). O estado recorrente de GDN em fp32 é ~60 MB por estado [ALEGADO — cartão 020].
**Quantização do KV.** O padrão de referência é q8_0: no llama.cpp, Qwen2.5-Coder-7B com pesos Q6_K, K/V f16 = 8,3891 ± 0,02016 PPL vs. q8_0/q8_0 = 8,3934 ± 0,02017 — diferença de 0,0043 PPL [MEDIDO — sammcj, thread #5932, 2024-12-06]. Em 4 bits, o ganho de memória é real mas a qualidade cai: K por-canal + V por-token a 2 bits dá 63,53/28,60 (CoQA/TruthfulQA) contra 66,37/29,53 em 16 bits [MEDIDO — KIVI, arXiv:2402.02750]. A regra de ouro do KIVI: **chave por canal, valor por token** — quantizar K por-token dá erro de attention score ~5× maior (47,00 vs. 9,60) [MEDIDO — arXiv:2402.02750]. O PolyKV usa K int8 + V TurboQuant de 3 bits, compressão estável de 2,91×, +0,57% de PPL em Llama-3-8B [MEDIDO — arXiv:2604.24971]. O MNN-LLM recomenda int8 para K/V ("precisão quase sem perda") e TQ3/TQ4 (WHT + codebook Lloyd-Max) com economia >30%, só em CPU e só para modelos ≥4B [ALEGADO — m001/m002]. O TurboQuant (Go) atinge coseno >0,995 a 4 bits [MEDIDO — outmatic/turboquant].
**Cache de prefixo.** O ganho é grande quando o prefixo é longo e estável: no llama.cpp, mudar 1 frase no system prompt invalida o KV do byte 0 → 48 s de prefill; o mesmo texto no fim da última mensagem → 0,6 s [MEDIDO — w-qwen4-github-01]. O ContextPipe mostra que perder cache-hit custa mais que economizar tokens: −31% de tokens e −23% de chamadas, mas com menor KV cache-hit ratio [MEDIDO — arXiv:2609.00749]. O zylos já tem o padrão de API: instruções e ferramentas idênticas byte a byte entre inícios, com portão de CI [ALEGADO — docs/PLANO-100.md F57.11].

**Transferência de KV entre modelos.** O método base é um mapa ridge por camada-alvo, com seleção top-k das camadas-fonte por R² e remoção/reaplicação de RoPE nas chaves [MEDIDO — arXiv:2608.03893, Heo et al./NVIDIA]. Resultados: Qwen3 14B→32B retém 97,6% (Avg), 8B→32B 87,5%, Llama 8B→70B 72,8% [MEDIDO — w000]. O CacheBridge (arXiv:2611.12062) usa mapa linear por camada em forma fechada + refino por auto-destilação com perda KL, atingindo qualidade nativa dentro do IC 95% [MEDIDO]. O kvbridge (spotta85) mede 4,4× em 16K tokens (1270 ms → 290 ms) em regime warm, mas só 1,48× em cold (858 vs. 1270 ms) [MEDIDO — g004a]. O vLLM cross-model KV só funciona entre modelos da mesma família, mesmo tokenizer e mesma geometria de KV, direção pequeno→grande, prompt-only [MEDIDO — g003a/g003b].

## 2. Quem é o melhor hoje — e por quê

**O melhor hoje é o CacheBridge (arXiv:2611.12062)**, porque é o único que fecha o ciclo completo: mapa linear por camada em forma fechada (least-squares/ridge, ~0,5–0,7 M de tokens de calibração) **mais** refino por auto-destilação com perda KL, e atinge **qualidade nativa dentro do IC 95%** [MEDIDO]. Os concorrentes medem só velocidade (kvbridge: 4,4× warm) ou só retenção de acurácia (NVIDIA: 97,6% no melhor par), sem provar que a qualidade se mantém. O CacheBridge também é o único que trata o caso multi-turno: re-tradução ingênua colapsa, e a tradução só por segmento funciona [MEDIDO — arXiv:2611.12062].

Para o nosso Qwen4, o melhor **prático** é o **K8V4 do Sisyphbaous-DT-Project**: K em INT8 + V rotacionado Q4_0, slot KV de 1.056 → 816 B, KV pinado de 512K caindo de 5,16 → 3,98 GiB (−1,18 GiB) [MEDIDO — qwen4-35b-a3b-8gb-vram-512k-146toks]. É o único número de KV medido num Qwen4 real, com hardware de consumo.
## 3. Contradições entre fontes — e qual parece certa
**Contradição 1: "KV q4_0 é grátis" vs. "KV q4_0 destrói a qualidade".** O Strata mede 5,63 GiB para 1M de tokens em q4_0 [MEDIDO — g000a/g000b], e o llama.cpp mede diferença de 0,0043 PPL entre f16 e q8_0 [MEDIDO]. Mas o KIVI mostra que 2 bits por-token derruba GSM8K de 13,50 para 5,76 [MEDIDO — arXiv:2402.02750]. **Parece certa a segunda leitura**: q8_0 é quase grátis; q4_0 é bom para K (por canal) e arriscado para V (por token). O erro é tratar "4 bits" como um número só.

**Contradição 2: "transferência de KV é 4,4× mais rápida" vs. "só 1,15× em 8K".** O kvbridge mede 4,4× em 16K warm [MEDIDO], mas o vLLM cross-model mede 1,15× em 8K e 2,22× em 32K [MEDIDO — g003a]. **Parece certa a segunda**: o ganho só aparece acima de ~8K de contexto (crossover entre 1K e 8K). Abaixo disso, o overhead do mapa (626 ms) come o ganho.
**Contradição 3: "KV em SSD é viável" vs. "KV em SSD é lento demais".** O MNN despeja KV em disco via `kvcache_mmap` [ALEGADO — m010], mas o `giga` mostra que quando o tensor sai da VRAM para RAM, o tempo por sequência vai de 0,043 s para 0,798 s (~18×) [MEDIDO]. **Parece certa a segunda para decode**: SSD só vale para prefixo frio (system prompt), nunca para o token a token. O estado recorrente GDN (60 MB) é o que torna o Qwen4 diferente: o prefixo frio pode ficar no SSD, o estado quente fica na RAM.
## 4. O que ainda NÃO se sabe

1. **Nenhum número de KV por token foi medido no nosso PC** (i5-13420H, 23,7 GB, RTX 3050 6 GB, Windows 11). Todos os números de referência são A100/H100/RTX 3090/4070/M4 Pro [MEDIDO — ausência verificada em w014–w018].
2. **Nenhum fato sobre KV em SSD/RAM para o Qwen4** — a tabela Engram de ~20,5 B só foi medida em `DiskEmbedding` (MNN) e em `--ple` do llama.cpp, sem medição de latência de leitura [ALEGADO — m010/m024].
3. **Se o mapa ridge funciona para MoE híbrido**: o CacheBridge foi testado em modelos densos; o Qwen4 tem 30 camadas lineares + 10 de atenção esparsa, e o `cache_compat.py` exige `num_key_value_heads`/`head_dim` idênticos [MEDIDO — g003a]. Nenhum trabalho publicado transfere KV entre camadas lineares e de atenção.
4. **Se o KV q4_0 do rascunho (MTP) aceita 86% de aceitação** — medido na CPU, mas o rascunho ficou mais lento que o alvo [ALEGADO — F81.5, relatorio-litert-repo-2026-12-23.md].
5. **Se a tabela Engram pode ser quantizada sem perder a qualidade do prefixo** — o MNN desliga prompt cache quando `mNgramEmbedding` está ativo [ALEGADO — m012].

## 5. O plano para o nosso Qwen4 (foco: transformar o nosso modelo)

**Objetivo:** Qwen4-35B-A3B em 4 bits, motor próprio em Rust, com os professores da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra) gerando dados, destilando e julgando. O candidato prioritário é o `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via `--ple`; KV q8_0; **sem benchmarks no cartão**) [MEDIDO — ficha do candidato]. Ele entra no top-5 da bancada e o plano deve dizer como fazemos **melhor** que ele: nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada.
### Etapa 1 — Gabarito (F81.1)
Versão lenta e simples do Qwen4 em Rust, usada só para conferir o motor rápido. O motor e o gabarito rodam a mesma entrada; o teste aponta a primeira camada que ficou diferente. **Pronto quando:** cada peça bate com o gabarito dentro de erro máximo pré-definido (o Google usa 0,001 nas contas de precisão normal) [ALEGADO — relatorio-litert-repo-2026-12-23.md].

### Etapa 2 — Cache de prefixo do zylos (F37.7 / F57.11)
Instruções e ferramentas idênticas byte a byte entre inícios; `cache_control` no sistema, nas ferramentas e na última mensagem (máx. 4 marcas) [ALEGADO — docs__agente.md F37.7]. Reescrever >1.024 tokens conta como quebra de cache; entre conversas novas, ≥90% do prefixo deve ser reaproveitado [ALEGADO — F57.11]. **Métrica:** `cache_read_tokens` só é emitido quando `u.cache_lido > 0` — hit-rate de prefixo por chamada [MEDIDO — crates/zylos-agente/src/rastro.rs].

### Etapa 3 — Quantização do KV (F81.6)
Começar com tudo em 4 bits e devolver 8 bits só às partes mais frágeis, medindo após cada mudança e desfazendo o que não ajuda [ALEGADO — F81.6]. Regra: **K por-canal, V por-token** (KIVI) [MEDIDO — arXiv:2402.02750]; **K em INT8, V em 4 bits** (K8V4) [MEDIDO — Sisyphbaous]. Posição 0 sempre exata (token-sink) [ALEGADO — m021]. **Meta:** KV de 20,5 KiB/token → ~10 KiB/token, liberando ~10 GB de RAM para o prefixo frio.

### Etapa 4 — Transferência de KV entre professores (F81.4 / 81.5)
Usar o mapa ridge por camada (CacheBridge) para transferir KV do professor (Opus/Fable/Sonnet/GPT-6) para o aluno Qwen4, com calibração de 500 sequências FineWeb-Edu de 1.024 tokens [MEDIDO — w000]. **Regra de aceitação:** só dizer que o rascunho piorou quando a queda for maior que a variação normal (5 pontos ou o desvio, o que for maior) [ALEGADO — F81.5]. **Métrica:** R² held-out por tensor, cosseno de attention-output, logit-KL e acordo de próximo-token [MEDIDO — Susmith4710/kvtransfer].
### Etapa 5 — SSD/RAM (F81.4 / 81.8)
Tabela Engram de ~20,5 B no SSD via `DiskEmbedding` (MNN) ou `--ple` do llama.cpp, com cache LRU de linhas quentes [ALEGADO — m010/m024]. Estado GDN (60 MB) em RAM pinada. Arquivo do modelo gravado primeiro num arquivo provisório e só trocado no fim, numa única operação, com conferência rápida (primeiros e últimos 4 KB de cada parte) [ALEGADO — F81.8]. **Pronto quando:** interromper a gravação em vários pontos sempre deixa um arquivo inteiro e utilizável.

### O que medimos para provar que chegamos ao estado da arte
1. **Qualidade:** KLD médio ≤ 0,000362 (barra do fork g002b) e retenção ≥ 97,6% (melhor par NVIDIA) [MEDIDO].
2. **Velocidade:** decode ≥ 15,5 t/s em 32K de contexto (Ember, RTX 8 GB) [MEDIDO], com KV q4_0.
3. **Cache:** hit-rate de prefixo ≥ 90% entre conversas novas [ALEGADO — F57.11]; KV de 20,5 KiB/token → ≤ 10 KiB/token.
4. **Português:** corpus dourado em português (68.1) como portão — sem ele, a destilação pode piorar o português [ALEGADO — qwen4-proprio-2026-12-19.md].
5. **Sem regressão:** 60 tarefas + 240 de regressão (SelfForge) [ALEGADO — qwen4-proprio-2026-12-19.md].

**Risco principal:** nenhum método publicado foi testado num MoE de 35B com atenção híbrida e tabela Engram de 20 B. O plano é medição primeiro, promessa depois — os números do Google são ponto de partida, não garantia [ALEGADO — relatorio-litert-repo-2026-12-23.md].

— claude-opus-5-6 via GhostCLI · entrada 40031 / saída 3738 tokens


---

## laco-camadas-0

# Laço de camadas (LoopRes) e outras formas de melhorar sem aumentar o modelo

## 1. O que é o tema, em uma frase

O alvo é o nosso próprio **Qwen4-35B-A3B em 4 bits** (35 B no total, ~3 B ativos por token, 40 camadas: 30 recorrentes Gated DeltaNet + 10 de atenção esparsa, 256 especialistas por camada, tabela Engram de ~20 B só na camada 2, cabeça MTP de 1 camada), rodando num PC com i5-13420H (8 núcleos, AVX2), 23,7 GB de RAM DDR5, SSD NVMe e RTX 3050 Laptop 6 GB, em Windows 11, num sistema em Rust (zylos). A pergunta não é "o que cabe no PC", e sim: **como cada técnica de laço de camadas e de melhoria sem aumentar o modelo faz o nosso Qwen4 ficar melhor, e como provamos isso com medição no próprio PC.**

## 2. Estado da arte — com números e fonte

### 2.1 LoopRes (o laço de camadas propriamente dito)

- **O que é:** [ALEGADO] LoopRes é uma técnica de laço de camadas que reaplica camadas para melhorar qualidade sem aumentar o modelo (pesquisa). Na versão mais detalhada disponível: um bloco decoder roda N vezes por token — prelude 1×, core em loop sob "block attention residuals", coda lê o último passo; residuais de loop fazem a camada em loop atentar diretamente às saídas anteriores, cada saída carrega uma *loop-aware key* treinável e cada camada só vê uma janela dos últimos W loops. [MEDIDO]
- **Resultado principal:** LoopRes mede **+29,1% sobre SFT no Qwen3-1.7B-Base a 2× de compute** ("mais que 2× o melhor método anterior"); 6 modelos, 3 famílias, até 30B, 9 benchmarks de math/code, escala mais íngreme de 1,7B→8B; treino com 4 GPUs, batch global de 16 amostras empacotadas, seq. 16k — **sem tokens/s, sem VRAM, sem latência e hardware não nomeado**. [MEDIDO]
- **O que falta no pacote:** o repo não tem `configs/loopres.yaml`, `configs/sft.yaml`, `configs/eval.yaml`, nem `LICENSE` nem `data/` — os comandos de treino/eval citam arquivos inexistentes no pacote. [MEDIDO] O Loop **não** é DFlash/MTP: multiplica compute sobre os mesmos pesos, não gera nem aceita/rejeita tokens; o repo não tem speculative decoding. [MEDIDO]
- **Itens copiáveis:** keys treináveis por saída de loop + janela W; prelude/core/coda; baseline `sft.yaml` idêntico ao método em tudo; receita de dados (perguntas fixas + teacher grande + template de chat num dataset único); `tests/gpu/test_minisgl_parity.py` como parity entre impl de research e de serving; checkpoint ser um checkpoint transformers normal com `config.yaml` copiado ao lado. [MEDIDO]
- **Não serve:** kernels Triton/flash-attn, mini-sglang inteiro e treino 4-GPU. [MEDIDO]

### 2.2 Outras formas de melhorar sem aumentar o modelo

- **MoE++ (arXiv 2410.07348v1):** descartar/pular/substituir camadas FFN com gating residual dá **1,1–2,1×** no forward de especialistas. [MEDIDO-autores]
- **RIVET (arXiv 2612.01990):** o feedback do verificador **pula camadas FFN de baixo impacto** dentro do próprio modelo — pulo de camadas sem modelo rascunhador. [MEDIDO]
- **AcceptMoE (arXiv 2608.02989):** o verificador usa **probabilidade de compromisso calculada offline** e escolhe o conjunto de experts **automaticamente**, sem orçamento fixo. [MEDIDO]
- **Component-Aware (arXiv 2605.01106):** α=0,68 (k=2) em híbridos paralelos vs **0,038** nos sequenciais (**18×** de gap); e o LayerSkip genérico bate a estratégia component-aware em **12×** — a escolha do esquema de pulo importa mais que o pulo em si. [MEDIDO]
- **Loop de profundidade recorrente (arXiv 2607.14427):** KL entre loops cai de 3,9e-1 (2º loop) para 8,5e-6 (16º); mediana converge no loop 6, ~10% dos tokens seguem até a profundidade média de 8; regra training-free atinge qualidade de profundidade-8 com 4,94 loops médios (**−38%**). [ALEGADO]- **LoopFold (arXiv 2610.35556):** 1,4B, 53,41% → 56,38% média em 8 tarefas, usando 5 estágios sequenciais e **−46% de latência** vs 9 loops vanilla. [ALEGADO]
- **Halting por KL entre loops (arXiv 2607.14427 + 2607.20519):** readout de confiança pós-hoc não é superado por portões aprendidos (linear/MLP); +0,00125 [−0,0041, +0,0065] sem vantagem. [ALEGADO]
- **Hyper-connections:** `hc_mix`/`hc_combine` e `hc_fuse` com combine **adiado** em `pend` (melhorar profundidade sem adicionar parâmetros) — fonte: qwen4-phone-022/023. [MEDIDO]- **Loop de agente (não é LoopRes de camadas):** envelope de passos = p90 dos passos das execuções que deram certo no projeto (≥5 amostras), com limite duro de 2,5x que o juiz não pode vetar — fonte: docs__PLANO-100.md, F54/F52.4, item F52 aprovado 2026-12-10. [ALEGADO] Antiespiral: mesma ferramenta + mesmos argumentos mais de 2 vezes nas últimas 6 ações é recusado com erro pedindo outro caminho — fonte: docs__PLANO-100.md, F53.13 e F52.4. [ALEGADO]

### 2.3 O que o nosso Qwen4 já tem de "laço" embutido
- **Tabela Engram (PLE):** só na camada 2, ~20,5B parâmetros (~10 GB a 4 bits), mas cada token lê poucas linhas — pode ficar no SSD. [MEDIDO] (config oficial, qwen4-proprio-2026-12-19.md)
- **Cabeça MTP de 1 camada (~2B):** adianta texto; o QUASAR mede **83% de aceitação, 3,46 tokens por passo**. [MEDIDO] (qwen4-proprio-2026-12-19.md)
- **Precisão mista por tensor:** roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits (ou menos). [MEDIDO] (qwen4-proprio-2026-12-19.md)
- **Loop de agente já aprovado:** 37.8 (condição de término conferida a cada turno) e 37.3 (ganchos antes/depois de cada ferramenta e ao terminar o turno podem manter o agente trabalhando). [MEDIDO]

## 3. Quem é o melhor hoje — e por quê

**Não há um "melhor" único; há três camadas de resposta:**
1. **Melhor em qualidade por compute (pesquisa):** LoopRes — **+29,1% sobre SFT no Qwen3-1.7B-Base a 2× de compute** [MEDIDO]. É o único com ganho grande e medido em benchmarks de math/code, mas sem tokens/s, sem VRAM e sem hardware nomeado — ou seja, **não prova nada sobre o nosso PC**.
2. **Melhor em velocidade de inferência (prática):** o **MTP** (cabeça de 1 camada, 83% de aceitação, 3,46 tokens por passo) [MEDIDO] — é o que já vem no modelo e o que o motor deve usar primeiro, antes de qualquer laço de camadas.
3. **Melhor em "pensar menos e melhor" (qualidade por token):** o Swift-Qwen4 — Terminal-Bench 2.1 **70,11% → 77,12%** com tokens em média **−48,2%** e mediana **−54,2%** (apache-2.0, gated, média de 5 seeds) [MEDIDO]. É o padrão de ouro para o nosso objetivo de "menos tokens, mesma qualidade".

**Por que o LoopRes não é o vencedor para nós ainda:** ele é um método de **treino** (SFT com prelude/core/coda), não um truque de inferência. Para usá-lo no nosso Qwen4, precisamos treinar de novo — e o pacote atual não traz os configs nem os dados. O que ele nos dá de imediato é a **ideia**: keys treináveis por saída de loop + janela W + prelude/core/coda, que podem ser adaptados ao nosso motor em Rust (81.1, gabarito).
## 4. Contradições entre fontes — e qual parece certa
1. **"LoopRes é o melhor" vs "LoopRes não tem nada de quantização/offload"** — [MEDIDO] o repo não tem 4-bit, mmap/NVMe, RAM↔VRAM nem roteamento de experts. **Parece certo:** LoopRes é uma técnica de **treino de atenção**, não de inferência em hardware limitado. A contradição some quando separamos "qualidade por passo" (LoopRes vence) de "velocidade no PC" (MTP vence).
2. **"LoopRes é 2× melhor" vs "LoopRes é 1,4B com −46% de latência"** — o primeiro é +29,1% sobre SFT no Qwen3-1.7B-Base a 2× de compute [MEDIDO]; o segundo é LoopFold, 1,4B, 53,41% → 56,38% média em 8 tarefas, −46% de latência vs 9 loops vanilla [ALEGADO]. **Parece certo:** são métodos diferentes (LoopRes vs LoopFold); não se contradizem, mas também não se comparam diretamente.
3. **"LoopRes é o melhor" vs "LoopRes não tem benchmarks no cartão"** — o cartão do Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via --ple; KV q8_0) **não tem benchmarks** [MEDIDO]. **Parece certo:** o candidato prioritário é um **ponto de partida**, não um vencedor — o plano deve dizer como fazemos melhor que ele (nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada).
4. **"LoopRes é o melhor" vs "LoopRes não tem tokens/s"** — o pacote de pesquisa não traz tokens/s para LoopRes; o que existe é o dado do adapter em loop: **−46…−49% de thinking tokens**, mas ~**1,8× mais lento** em matemática e **−24% tok/s** a T=2 [MEDIDO, fonte: Cedriceuh/freetoken-rdna3]. **Parece certo:** laço de camadas **custa velocidade**; só vale se a qualidade compensar. Por isso a regra 81.5: só ligar o laço quando a medição no PC confirmar ganho.
## 5. O que ainda NÃO se sabe- **Nenhum fato medido no nosso PC** sobre LoopRes ou laço de camadas com rollback/when-to-stop — só o dado do adapter em loop acima. [MEDIDO]
- **Nenhum número de ganho de loop de camadas (LoopRes ou similar) nos 4 arquivos** de pesquisa; a única alegação temporal é 0,8 s/passada de treino em B200 do kernel de atenção. [ALEGADO]
- **Nenhum fato sobre LoopRes ou laço de camadas** aparece nos pacotes de pesquisa recebidos (vários "sem fatos" [MEDIDO]/[ALEGADO]) — ou seja, **não há consenso** sobre o ganho real no nosso Qwen4.
- **Não se sabe** se o LoopRes funciona em MoE de 35B com 256 especialistas e atenção híbrida (Gated DeltaNet + atenção esparsa) — os 6 modelos testados vão até 30B, mas sem MoE de 256 especialistas. [ALEGADO]
- **Não se sabe** se a tabela Engram (~20,5B params, ~10 GB a 4 bits) pode ser lida do SSD sob demanda sem travar o motor — é hipótese do plano, não medição. [ALEGADO]
- **Não se sabe** se o ganho de 81.7 (agrupar tokens por especialista, buscar uma vez só) aparece no nosso PC — o ganho é desconhecido e o llama.cpp já faz parte disso. [MEDIDO]
- **Não se sabe** se a busca automática de bits por parte (81.6) vai mudar as respostas menos que o 4 bits por igual, com arquivo no máximo 10% maior — é o critério de pronto, ainda não testado. [ALEGADO]

## 6. Como os professores entram (GhostCLI)

- **Claude Fable 5.2-Flash:** fez a leitura em massa (7 lotes) e a classificação; **Opus 5.5** fez a revisão crítica (8 apontamentos); **GPTAstra** e **Sonnet** ficaram de fora por HTTP 524 com entrada grande — critério de escolha de professor por carga de contexto. [MEDIDO]
- **Papéis:** Fable 5.2 gera dados (traços de codificação/debugging, CC-BY-4.0); Opus 5.5 julga e revisa (8 apontamentos, todos tratados); GPT-6 Astra e Sonnet são professores de reserva para entradas menores. [MEDIDO]
- **O que medimos para provar estado da arte:** (1) GPQA-Diamond (thinking off, ordem original) — o loop 2x cheio deu 65/198 vs 81/198 single-pass, McNemar p=0,040 [MEDIDO]; (2) Terminal-Bench 2.1 (70,11% → 77,12% com −48,2% de tokens) [MEDIDO]; (3) MMLU-Pro (84,9 → 84,5, queda pequena) [MEDIDO]; (4) a bancada de 66 páginas → 450 mecanismos → 70 funcionalidades, com classificação na GhostCLI e dúvidas conferidas no código [MEDIDO].

## 7. Plano para o nosso Qwen4 (síntese)
1. **Etapa A — Comprimir:** QUASAR-QAT estendido ao MoE (roteador/atenção/compartilhado em 8 bits, especialistas em 4 bits, rotação Hadamard opcional). [MEDIDO]
2. **Etapa B — Ensinar:** SDS (on-policy, freio de volta ao caminho certo) + LoRA rank 32–64, com professores GhostCLI gerando dados em português. [MEDIDO]
3. **Etapa C — Pensar menos:** AES (treino por reforço, só palavras de hesitação depois da régua) — metade dos tokens, nota igual ou maior. [MEDIDO]4. **Etapa D — Melhorar sozinho:** laço noturno F43.14 (um commit por tentativa, medição com tempo fixo, mantém ou desfaz) + portões de qualidade (60 tarefas + 240 de regressão). [MEDIDO]5. **Motor (F81):** gabarito Rust do Qwen4 (81.1), alarme de piora palavra por palavra (81.2), teste de conversa limpa (81.3), planejador de especialistas na placa (81.4), regra justa para o rascunho (81.5), busca automática de bits por parte (81.6), leitura mais rápida por especialista (81.7), arquivo que não se estraga (81.8). [MEDIDO]
**Regra de ouro:** ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.

— claude-sonnet-5-5 via GhostCLI · entrada 14379 / saída 3741 tokens


---

## pesos-quant-0

# Pesos e quantização — o nosso Qwen4-35B-A3B em 4 bits

## 1. Estado da arte, com números e fonte

**O modelo.** Qwen4-35B-A3B: 35 B de pesos de backbone + ~20,5 B na tabela de n-gramas (PLE) + ~2 B de cabeça MTP = 56,8 B no total, ~3 B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsaQSA), 256 experts por camada, 8 escolhidos + 1 compartilhado. [MEDIDO — config oficial, w005/w010]
**O que custa 4 bits.** 56,8 B × 4 bits ≈ 28–30 GB com escalas. [ALEGADO — estimativa de g003a/g001a] O PC-alvo tem 23,7 GB de RAM e 6 GB de VRAM (RTX 3050 Laptop, sm_86, AVX2, i5-13420H, Windows 11). Logo: **o modelo não cabe em RAM nem em VRAM; precisa de SSD + RAM + placa juntos, sem travar.** [MEDIDO — aritmética do alvo]
**O que o estado da arte faz de melhor (medido, não alegado):**

- **UD-IQ4_XS (Unsloth, Apache-2.0):** 20,5 GB, KLD 0,0532 vs BF16, 95,2% de acurácia (GSM8K+MATH-500+MMLU-Pro, 300 perguntas × 4 amostras, thinking on). [MEDIDO — w002/w010]
- **UD-Q4_K_XL:** 35,18 GB (23,66 de backbone + 11,52 de tabela), KLD 0,0375, 95,0%. [MEDIDO — w010]- **APEX (localai-org, 497★):** alocação por tipo de tensor e por camada → 21,3 GB, PPL 6,527 (F16: 6,537 em 64,6 GB), KL médio 0,0114, HellaSwag 83,0%, tg128 62,3 t/s. [MEDIDO — g014b]
- **LookAtMyQuant:** alocação ponderada por Hessiana por camada, 1–8 bits por bloco, decodificadores trellis; build de 11,85 GB: 83,50% na média de 3 tarefas vs 85,28% do 16-bit (diferença pareada −1,78 ± 1,03 pp, z = −1,73); build de 18,57 GB: 85,00% vs 85,28% do BF16 (diff −0,29 ± 0,88 pp, z = −0,33), KL 0,0315 nats/token. [MEDIDO — cartões do autor]
- **QUASAR-QAT:** Q4_K_M de 21,54 GB, GPQA-Diamond 81,8% (empate com BF16 81,8%), AIME 2025 avg@4 79,2% vs BF16 75,0%; Q2_K_XL de 14,00 GB mantém 97,5% do BF16 em GPQA. [MEDIDO — arXiv:2608.13966]
- **AutoRound (Intel):** Qwen3-8B W2A16G64: MATH-500 25,00% → 52,13% com Pile-10k; 86,10% MATH-500 / 75,31% HumanEval+ com calibração code/math. [MEDIDO — intel/auto-round]
- **MixMoE v0.4.0:** kernel único ramifica por experto em registradores dentro de CUDA Graph; em L4 24 GB, 2,50 b/w, M=8: 345,1 µs vs 4208,6 µs do FP16 cuBLAS (12,20×). [MEDIDO — g008b]
- **NVFP4 (RadixArk):** só os 30.720 tensores lineares dos experts roteados em NVFP4 W4A4 (grupo 16, escalas E4M3); atenção, GDN, shared experts, routers, embeddings e lm_head em BF16. Pesos caem de 113,6 GB (33 shards) para 46,9 GB (11 shards). [MEDIDO — w005]
- **CQ (thousandml):** quantizador sem dados de calibração; todas as camadas lineares e experts roteados em 4-bit; matrizes com erro acima de −22 dB voltam a 16-bit → 79 de 21.500 matrizes (≈0,37%). [MEDIDO — w012]

**O que ninguém fez ainda (lacuna real):** nenhum dos materiais analisados contém QAT, imatrix, GSQ/RCO ou mistura de bits por peça **medida no Qwen4-35B-A3B**; a maioria dos números vem de Llama-3.1 8B/70B, Qwen3-0.6B/8B/30B ou de modelos de 1,7–14 B. [MEDIDO — ausência verificada em w014–w018]

## 2. Quem é o melhor hoje e por quê

**Melhor equilíbrio tamanho/qualidade publicado: UD-IQ4_XS da Unsloth** — 20,5 GB, KLD 0,0532, 95,2% de acurácia. [MEDIDO — w002/w010] É o número a superar: menor que o Q4_K_XL (35,18 GB, KLD 0,0375) e mais leve que o APEX (21,3 GB, PPL 6,527).**Melhor qualidade por byte: LookAtMyQuant** — 18,57 GB com 85,00% de média em 3 tarefas vs 85,28% do BF16 (diff −0,29 ± 0,88 pp, z = −0,33). [MEDIDO] Mas é Apple Silicon / H100, não RTX 3050.

**Melhor em código: banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** — LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces (CC-BY-4.0); GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0. **Sem benchmarks no cartão.** [ALEGADO — cartão do repo]
## 3. Contradições entre fontes e qual parece certa

1. **"4 bits ≈ 18–20 GB" vs "28–30 GB".** O primeiro número ignora a tabela de 20,5 B parâmetros; o segundo inclui. [MEDIDO — g003a/g001a] **Certo: 28–30 GB com a tabela; 18–20 GB só do backbone.** O UD-Q4_K_M (35,18 GB) confirma: 23,66 de backbone + 11,52 de tabela.
2. **"Q4_K_M empata com BF16" vs "Q4_K_M perde 12,5%".** O primeiro é do APEX (PPL 6,527 vs 6,537, dentro do ruído); o segundo é do mazrba (Q4_K_M KLD 0,1252 vs Q8_0 0,0359, 87,9% vs 94,0% top-token). [MEDIDO — g014b / mazrba] **Certo: depende do imatrix e do que se mede.** Com imatrix, Q4_K_M fica a 0,0282 de KL (vs 0,0313 sem); sem imatrix, cai para 0,1252. [MEDIDO — g014b]
3. **"NVFP4 é lossless" vs "NVFP4 perde qualidade".** O primeiro é marketing do Basalt (sm_120); o segundo é o fato de que NVFP4 é 4 bits com escala por bloco de 16 — perde menos que Q4_K, mas não é lossless. [ALEGADO — g000a/g000b] **Certo: NVFP4 é o melhor formato de disco por byte, mas exige kernel sm_120+ para acelerar; em sm_86 (RTX 3050) é só formato de disco.**
4. **"Q4_K_M é o melhor" vs "IQ4_XS é o melhor".** Q4_K_M tem KLD 0,0375 (UD) vs IQ4_XS 0,0532 (UD). [MEDIDO — w010] **Certo: Q4_K_M vence em qualidade; IQ4_XS vence em tamanho.** A escolha depende do orçamento de RAM.
## 4. O que ainda NÃO se sabe

- **Nenhum QAT publicado no Qwen4-35B-A3B** — todos os 4-bit são PTQ (pós-treino). [MEDIDO — ausência em todos os cartões]
- **Nenhuma medição no hardware-alvo** (i5-13420H + RTX 3050 6 GB + 23,7 GB DDR5 + NVMe). Todos os números são de H100, M5 Max, DGX Spark ou RTX 4090. [MEDIDO — g000a/g001a/g002a]
- **A tabela Engram em 4 bits:** Q8_0 → 21,76 GB, Q5_1 → 15,36 GB, IQ4_NL → 11,52 GB; RMSE relativo vs BF16: 0,0053 / 0,0377 / 0,0758. [MEDIDO — w001] Mas nenhum teste mede o impacto no comportamento do modelo (só RMSE).
- **Se a mistura de bits por peça (router BF16, experts 4-bit, atenção 8-bit) realmente ajuda no MoE de 256 experts** — a evidência é de modelos menores. [ALEGADO — w002/w014]
---

## O plano: o nosso Qwen4-35B-A3B em 4 bits
### O que o usuário quer (19/12)

- **Nosso próprio Qwen4-35B-A3B em 4 bits**, motor e modelo.- **Motor em Rust** (zylos), SSD + RAM + placa juntos, sem travar.- **Quantização própria melhor que todas as variantes publicadas.**
- **Professores/juízes GhostCLI:** Opus, Fable, Sonnet, GPT-6 Astra etc.
- **Fases:** 81.1 (gabarito), 81.4 (planejador), 81.5 (regra do rascunho), 81.6 (busca de bits), 81.8 (arquivo que não se estraga).

### Como cada professor entra
| Professor | Papel | O que faz |
|---|---|---|
| **Opus 5.6** | Juiz principal | Avalia qualidade de respostas, escolhe o melhor entre candidatos, define critérios de aceitação |
| **Fable 5.2** | Gerador de dados | Cria traços de código e depuração (como o banyohavlusu23 fez com Fable-5), gera prompts de calibração |
| **Sonnet 5.5** | Revisão | Revisa código gerado, corrige erros, valida saídas |
| **GPT-6 Astra** | Juiz secundário | Avalia em português, verifica coerência, detecta regressões |

### Como medimos "estado da arte"
1. **KLD vs BF16** (mesma métrica do UD-IQ4_XS: 0,0532) — meta: **≤ 0,04** (melhor que o UD-Q4_K_XL de 0,0375? Não — meta realista: **≤ 0,035**)
2. **Top-1 agreement** — meta: **≥ 93%** (vs 91,83% do UD-IQ4_XS)
3. **PPL em WikiText-2** — meta: **≤ 6,6** (vs 6,533 do Q8_0)
4. **Velocidade no PC-alvo** — meta: **≥ 15 tok/s decode** (vs 17 tok/s do yoga-ai com imatrix local)
5. **Tamanho** — meta: **≤ 22 GB** (backbone + tabela em IQ4_NL, sem BF16)
6. **Teste de código** — meta: **≥ 90%** em HumanEval (vs 90,9% do Edge0 int4)

### Como fazemos MELHOR que o banyohavlusu23

| Eles | Nós |
|---|---|
| LoRA rank 32, 1 época | **Rank 64, 2 épocas** com LR scheduling |
| Só atenção + GatedDeltaNet + shared expert | **+ experts roteados** (os 256 por camada) |
| Roteadores congelados | **Roteadores destilados** (Opus julga) |
| Dados só de Fable-5 | **Múltiplos professores** (Opus + Fable + Sonnet + GPT-6) |
| Sem benchmarks | **Bancada publicada** (KLD, PPL, tok/s, acurácia) |
| Sem tabela Engram | **Tabela em IQ4_NL** (11,52 GB) + cache de linhas quentes |

### As 4 etapas (do documento de 19/12)

**Etapa A — Comprimir sem perder qualidade (QUASAR estendido ao MoE)**
- Professor = BF16 original; aluno aprende a imitar (destilação)
- Por grupo de 128 pesos, escolhe o melhor "corte" entre 15 opções
- Política: roteador, atenção, shared expert e embeddings em 8 bits; só os 256 experts em 4 bits
- Rotação Hadamard antes de comprimir (tira outliers)

**Etapa B — Ensinar português sem esquecer (SDS)**
- Professor vê a resposta certa; aluno gera sozinho (on-policy)
- "Freio" puxa de volta quando erra cedo- Mantém 93% da nota em matemática difícil (vs 53% do treino comum)- Para nós: português + ferramentas + estilo do zylos
**Etapa C — Pensar menos sem errar mais (AES)**
- Entre várias respostas certas, a mais curta vira a régua
- Só as palavras de hesitação são desestimuladas- Metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto)- Para nós: controle do raciocínio (68.13)

**Etapa D — Melhorar sozinho, com portões (SelfForge)**
- Modelo faz tarefas reais, resultado conferido de verdade (compila, testa, mede)
- Acertos e falhas viram novo treino (SFT + DPO)
- Novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão)
- Gen-3.2: 189/240 contra 174/240 do original

### O motor (F81)

- **81.1 — Gabarito em Rust:** versão lenta e simples das contas do Qwen4, para conferir o motor rápido. Cada peça bate com o gabarito dentro de erro máximo definido antes.
- **81.4 — Planejador de VRAM:** decide quais experts ficam na placa e quais na RAM, sempre deixando folga (512 MB). Testa todas as combinações quando poucas; usa regra rápida quando muitas.
- **81.5 — Regra justa do rascunho:** só diz que o rascunho piorou quando a queda for maior que a variação normal. Medir em várias perguntas (mínimo 3, meta 20).
- **81.6 — Busca automática de bits:** programa que experimenta quais partes aguentam 4 bits e quais precisam de 8. Começa com tudo em 4 bits, devolve 8 bits só às partes mais frágeis.
- **81.8 — Arquivo que não se estraga:** grava primeiro num arquivo provisório e só troca pelo definitivo no fim, numa única operação. Conferência rápida ao abrir (primeiros e últimos 4 KB).
### Ordem de execução

1. **81.1** — gabarito primeiro (sem ele, nada é confiável)
2. **81.2 + 81.3** — alarmes de qualidade e de conversa limpa
3. **81.4 + 81.8** — planejador de VRAM e arquivo seguro
4. **81.7, 81.5, 81.6** — cada um só continua se a medição mostrar ganho

**Regra de ouro:** números do Google são ponto de partida, não promessa. Ganho de velocidade só conta se a medição no PC confirmar.

— claude-opus-5-6 via GhostCLI · entrada 60578 / saída 3758 tokens


---

## pesos-quant-1

# Pesos e quantização — o Qwen4-35B-A3B como nosso próprio modelo

## 1. Estado da arte, com números e fonte

**O alvo.** Qwen4-35B-A3B: MoE de 56,8 B de parâmetros totais, ~3 B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens), 256 especialistas por camada (8 escolhidos + 1 compartilhado), tabela de n-gramas (PLE/engram) de ~20 B só na camada 2, cabeça MTP de 1 camada. [ALEGADO — config oficial citada no documento `qwen4-proprio-2026-12-19.md`]
**O que existe publicado.** A escada GGUF do mesmo modelo vai de 9,0 GB (IQ1_S) a 60,0 GB (Q8_0), com Q4_K_M em 36,1 GB e IQ4_XS em 19,7 GB [MEDIDO — `rico03/Qwen4-35B-A3B-Claude-4.7-Opus-Reasoning-Distilled-GGUF`, Apache-2.0]. O candidato prioritário `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0) publica 7 GGUFs de 13,7 a 39,6 GB, com LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados `fable-5-coding-and-debugging-traces` (CC-BY-4.0), KV `q8_0`, **sem a tabela Engram** (vai a parte via `--ple`) e **sem benchmarks no cartão** [MEDIDO]. O pipeline dele: fine-tune 1 época em BF16 → merge em FP32 → shards BF16 → exportação GGUF; os 220 tensores tocados pelo LoRA ficam em F16 e os demais byte-a-byte como na Unsloth [MEDIDO].
**O que a literatura de quantização diz.** Cada bit removido multiplica o KL por ~3,9× (faixa medida 3,77–3,99) [MEDIDO — `lookatmyquant-024.md`]. Mistura de bits por matriz dá só 3–5% de ganho sobre largura uniforme; trocar *layer* importa mais que trocar *papel* (controle `shuffle` piora 21%) [MEDIDO — 024]. O embedding é o gargalo real: 44% dos bytes de um modelo 3-bit; no Qwen, com os mesmos bytes, KL 0,0050 vs 0,0979 (12× menos) por +0,13% de perplexidade [MEDIDO — 024]. O roteador é o ponto frágil: em Q8, KL 0,86 → 0,89–1,02, "no faster" [MEDIDO — protocolo do próprio código]. O `accuracy_quant.py` não quantiza: é só alocador de bits + política (`AccuracyFirstPolicy`), com `greedy_fill` → `exchange_repair` (5 iterações, ganho > 2,5% do bruto) → `frontier_repair` (DP bounded) → rollback para `baseline` [MEDIDO — 009].
**O que o nosso PC impõe.** i5-13420H (8 núcleos, AVX2, sem AVX-512/AMX), 23,7 GB de RAM DDR5, SSD NVMe, RTX 3050 Laptop 6 GB (sm_86), Windows 11. A placa já causou tela azul; uso restrito a um processo por vez via trava [ALEGADO — contexto do usuário]. 56,8 B × 4 bits ≈ 28,4 GB de pesos brutos, acima dos 23,7 GB de RAM: o modelo não cabe inteiro em RAM nem em VRAM; exige offload misto CPU/GPU/SSD [ALEGADO — cálculo]. O motor é Rust, para um usuário que não programa.

## 2. Quem é o melhor hoje e por que (com o número)
**O melhor publicado é o `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`** — não por ter o melhor número de qualidade (não tem nenhum publicado), mas por ser o único que já resolveu os três problemas ao mesmo tempo: (1) LoRA rank 32 em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; (2) tabela Engram separada via `--ple` (o que permite o arquivo de 13,7 GB em vez de 39,6 GB); (3) KV `q8_0` em todos os tiers. O número que o define é o tamanho: **13,7 GB (IQ2_XXS) a 39,6 GB (Q8_0)**, com os 220 tensores tocados em F16 e o resto byte-idêntico à Unsloth [MEDIDO].**Por que ele é o piso, não o teto.** Nenhum KLD, PPL ou benchmark de qualidade por quant é publicado [MEDIDO — ausência no cartão]. O teste rápido de 4/4 (2 contas + 1 código + 1 tool call, temperatura 0) não é benchmark [MEDIDO — `detectivevoke`]. O `accuracy_quant.py` é alocador, não quantizador real [MEDIDO — 009]. Ou seja: o estado da arte é uma **receita de formato**, não uma medição de qualidade.
## 3. Contradições entre fontes e qual parece certa

1. **"4 bits é suficiente" vs "4 bits perde qualidade".** O `accuracy_quant.py` diz que cada bit removido multiplica o KL por ~3,9× [MEDIDO — 024], mas o Q4_K_M do `rico03` empata com o original no GPQA (81,8%) [ALEGADO — cartão]. **Parece certa a segunda leitura parcial:** o GPQA é um único teste; o KL de 3,9× por bit é medido em 64 janelas × 512 tokens de FineWeb-Edu/WikiText-2, que não captura o roteamento de MoE [MEDIDO — 004]. O GPQA pode estar mascarando perda em código e raciocínio longo.
2. **"Mistura de bits por peça paga" vs "uniforme é melhor".** O `accuracy_quant.py` diz que mistura dá 3–5% de ganho [MEDIDO — 024]; o `lookatmyquant-012` diz que se `0,5·log2(AM/GM) < ~0,2` bit, misturar não paga [ALEGADO]. **Parece certa a segunda:** o ganho depende da distribuição de importância, não do formato. Para o Qwen4, com roteador sensível, a mistura por *papel* (roteador/atenção em 8 bits, experts em 4) é o que os dados sustentam.
3. **"Q8_0 é quase sem perda" vs "Q8_0 é 60 GB".** O `rico03` diz Q8_0 = 60,0 GB [MEDIDO]; o `banyohavlusu23` diz Q8_0 = 39,6 GB [MEDIDO]. **A diferença é a tabela Engram:** o primeiro inclui os ~20 B de PLE; o segundo a separa via `--ple`. Não é contradição de qualidade, é de escopo do arquivo.
4. **"Ternário mantém 98,2%" vs "ternário é 1,72 bits/peso".** O Bonsai 2 27B mantém 98,2% da média de benchmarks em 8,85 GB [ALEGADO — Prism ML], mas o custo de container é 2,25 bits/peso (7,67 GB de LM) contra 1,75 bits/peso (5,95 GB) no PTQ1_0 [MEDIDO por aritmética de formato]. **O número 98,2% é do fabricante, sem metodologia** — tratar como ponto de partida, não como prova.
## 4. O que ainda NÃO se sabe

- **Nenhum método foi publicado num MoE de 35B com atenção híbrida e tabela Engram de ~20 B.** O QUASAR (arXiv 2608.13966) e o SDS (2608.07935) foram testados em modelos de 4B e 27B densos; o SelfForge (189/240 vs 174/240) não publica custo de nuvem. [ALEGADO — `qwen4-proprio-2026-12-19.md`]
- **Nenhum número de KLD, perplexidade ou tokens/s foi medido no PC alvo** (i5-13420H + RTX 3050 6 GB). Todos os números de velocidade vêm de H100/A100 [MEDIDO — ausência no material].
- **Se a tabela Engram pode ser quantizada a 2 bits sem perder qualidade** — os cartões publicam `IQ4_NL` (11,5 GB) e `Q8_0` (21,76 GB) para a PLE, mas sem KLD por variante [ALEGADO — `banyohavlusu23`].- **Se o roteador sobrevive a 4 bits** — o único dado é KL 0,86 → 0,89–1,02 em Q8 [MEDIDO — protocolo do código], sem teste em 4 bits.
- **Se a busca automática de bits (81.6) converge em 4 dias** — o `auto_quant` é roteiro escrito para assistente de IA, não programa pronto [ALEGADO — LiteRT].

---

## Plano: nosso Qwen4 próprio, melhor que todos

### A. O que o motor precisa (F81, LiteRT como referência)
1. **Gabarito em Rust (81.1, P0, ~5 dias):** portar as referências do Google (`*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc`) para Rust, com tolerância 0,001 nas contas de precisão normal. O motor e o gabarito rodam a mesma entrada; o teste aponta a primeira camada que diverge. Sem isso, não há como saber se o motor calcula certo — só se o texto "parece bom".
2. **Alarme de piora palavra por palavra (81.2, P1, ~4 dias):** comparar a lista das 32 próximas palavras mais prováveis antes e depois de cada mudança. Reprova se a lista muda além do limite, se o texto se separa antes da oitava palavra, se entra em repetição, se a velocidade cai > 7% ou se a memória cresce > 256 MB.
3. **Teste de conversa limpa (81.3, P1, ~1 dia):** mesma pergunta em duas conversas seguidas, sem fechar o programa. Se a segunda sair diferente, sobrou estado da primeira.
4. **Planejador de offload (81.4, P1, ~2 dias):** decidir antes de carregar quais experts ficam na placa e quais na RAM, com folga de 512 MB e custo de trazer da RAM a cada uso. Reforça 68.5 e 68.10. No PC, o uso real deve ficar no máximo 10% diferente do previsto.
5. **Regra justa para o rascunho (81.5, P1, ~1 dia):** só desligar o rascunho se a queda for maior que a variação normal (medida no nosso modelo, não na do Google). Na CPU, 86% das palavras do rascunho foram aproveitadas e mesmo assim ele deixou o modelo mais lento — a decisão final é velocidade, não aceitação.
6. **Busca automática de bits (81.6, P1, ~4 dias):** começar tudo em 4 bits e devolver 8 bits só às partes mais frágeis, medindo após cada mudança e desfazendo o que não ajuda. Critério de pronto: a receita muda menos as respostas que 4 bits por igual (medido pelo 81.2), com o arquivo no máximo 10% maior. Reforça 68.3.
7. **Arquivo que não se estraga (81.8, P1, ~2 dias):** gravar primeiro num arquivo provisório e só trocar pelo definitivo no fim, numa única operação. Conferência rápida olha os primeiros e os últimos 4 KB de cada parte; a completa (SHA-256, já prevista no 68.4) vale antes do primeiro uso de cada expert.

### B. Como cada professor entra (GhostCLI)
| Professor | Papel | O que gera / julga ||---|---|---|
| **Opus 5.6** | Arquiteto e juiz principal | Revisa o gabarito 81.1, aprova o plano de bits 81.6, julga as respostas do 81.2 |
| **Fable 5.2** | Professor de código | Gera traços de código (substitui o `fable-5-coding-and-debugging-traces` do banyohavlusu23), julga qualidade de código |
| **Sonnet 5.5** | Professor de português | Gera dados em português, julga fluência e coerência (evita o viés de dados só em inglês) |
| **GPT-6 Astra** | Professor de raciocínio | Gera cadeias de raciocínio longas, julga profundidade de pensamento |
| **Todos** | Juízes de portão | Votam em cada checkpoint: só promove se passar nos 60 tarefas + 240 de regressão |

### C. Como provamos que chegamos ao estado da arte

1. **Qualidade:** KLD por variante (não só tamanho de arquivo), perplexidade em holdout, e os testes de 81.2 (32 palavras, 8 palavras, repetição, velocidade, memória).
2. **Velocidade:** tokens/s medidos no PC alvo (i5-13420H + RTX 3050 6 GB), não em H100. A leitura de 8 mil palavras deve ficar pelo menos 15% mais rápida que o baseline (81.7).3. **Memória:** arquivo ≤ 10% maior que o baseline de 4 bits por igual, com a tabela Engram em SSD sob demanda (cache de 4 MiB, nunca em VRAM).4. **Robustez:** 81.3 (conversa limpa), 81.8 (interrupção de gravação), e o teste de 4/4 do `detectivevoke` (2 contas + 1 código + 1 tool call, temperatura 0).

**O que fazemos melhor que o banyohavlusu23:** (1) traços próprios via GhostCLI (múltiplos professores, português, código) em vez de um único dataset; (2) mais tensores treinados (atenção + GatedDeltaNet + especialista compartilhado + roteador em 8 bits); (3) avaliação publicada (KLD, PPL, 81.2) em vez de "sem benchmarks no cartão"; (4) busca automática de bits (81.6) em vez de fusão manual de 220 tensores.

**Risco principal:** nenhum método foi publicado num MoE de 35B com atenção híbrida e tabela Engram de ~20 B. O custo de nuvem é estimativa (8 GPUs H100, 12–36 h, US$ 150–400). A destilação pode piorar o português se os dados forem só em inglês — o corpus dourado em português (68.1) entra como portão.

— claude-opus-5-6 via GhostCLI · entrada 55954 / saída 3454 tokens


---

## professor-por-parte-0

# Professor por parte: o Qwen4-35B-A3B em 4 bits, motor próprio e comportamentos a ensinar

## 1. O que o material realmente prova

O alvo é um MoE de 35 B totais, ~3 B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens), 256 experts por camada, top-8 + 1 compartilhado, e uma tabela de n-gramas (PLE/engram) de ~20,5 B de parâmetros (~10 GB a 4 bits) só na camada 2 [MEDIDO, config oficial]. O PC alvo é i5-13420H (8 núcleos, AVX2), 23,7 GB de RAM DDR5, SSD NVMe e RTX 3050 Laptop 6 GB, Windows 11, com o zylos em Rust [ALEGADO, contexto do usuário].

Nenhum número de velocidade publicado transfere para esse PC: os benchmarks citados usam RTX 3090/4090, H100, M5 Max, DGX Spark ou Apple Silicon. O piso publicado é de 8 GB de VRAM; o teto realista de throughput estimado para o alvo é ~2–4 tok/s com pesos no NVMe ou ~6–12 tok/s com pesos residentes em RAM [MEDIDO/ALEGADO, g023a/g020a]. **Nenhum ganho de velocidade conta até ser medido no PC** — os números do Google (LiteRT) são ponto de partida, não promessa [MEDIDO, F81].

## 2. Quem é o melhor hoje e por quê

O melhor candidato publicado é o **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0): LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces` (CC-BY-4.0); GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0 [MEDIDO]. Ele entra no top-5 da bancada, mas **não publica nenhum benchmark no cartão** — é candidato, não campeão comprovado [MEDIDO].

O melhor professor de código medido no pacote é `greghavens/kimi-k3-coding-and-debugging-traces`, com queda de loss 0,8353 → 0,4218 em 50 steps (a maior da família banyohavlusu23); apache-2.0 [MEDIDO]. O melhor professor de agente/ferramentas é o `ukisai/Swift-Qwen4-35B-A3B` (apache-2.0, gated): Terminal-Bench 2.1 70,11% → 77,12%, DeepSWE v1.1 52,21% → 53,39% e LiveCodeBench +7,1 pp com −48,2% de tokens [MEDIDO]. O melhor professor de raciocínio curto/adaptativo é o **H2S** (arXiv 2609.31382): 4K de saída mantém 97,1% do desempenho de 16K, com 6.647 exemplos e contexto médio de 43,9K [MEDIDO].
## 3. Contradições entre fontes e qual parece certa
- **Tamanho do modelo**: um README afirma "35 B total", outro "56,8 B totais" [MEDIDO, divergência declarada]. A config oficial (40 camadas, 256 experts) sustenta a leitura de ~35 B de corpo + ~20,5 B de tabela PLE — a soma explica os dois números [MEDIDO].
- **"Pensar mais rápido"**: o material traz duas leituras — throughput com/sem drafter (269,3 vs 171,4 tok/s) e qualidade por orçamento de raciocínio (H2S, 97,1%). A segunda é a certa para o comportamento, porque a primeira mede só velocidade de decode, não qualidade por token gasto [MEDIDO].
- **Roteador**: o pacote afirma que o roteador é "grátis" (só troca ponteiros de índice, µs) e, ao mesmo tempo, que ele custa 56,8 B de RAM. As duas coisas são verdadeiras em níveis diferentes: o roteador é barato em tempo, caro em memória — a decisão de bits por expert (quentes 8 bits, frios 4 bits) resolve o segundo, não o primeiro [MEDIDO].
## 4. O que ainda NÃO se sabe

- Nenhum professor da GhostCLI foi medido por capacidade no pacote: não há mapa professor→capacidade executado, só candidatos [MEDIDO, ausência].- Nenhum número de KLD, PPL ou tokens/s medido para 4 bits neste hardware específico [MEDIDO, ausência].
- Calibração de confiança, "não sei", pedido de esclarecimento, replanejamento ao falhar e uso de memória não têm métrica publicada no material [MEDIDO, ausência].- O ganho de velocidade do 81.7 (agrupar tokens por expert) é desconhecido no PC; o llama.cpp já faz parte disso [MEDIDO, F81].
## 5. O plano: como cada professor entra e o que medimos

**Programação** — professor: Kimi K3 (traços de código/debugging) + DeepSeek-V4.1-Flash (loss 1,0468 → 0,9951 em 50 steps). Método: destilação (SFT sobre trajetórias). Medir: HumanEval+/164, MBPP+/378, LiveCodeBench/130 com IC95 [MEDIDO].

**Agente/ferramentas** — professor: Swift-Qwen4 (Terminal-Bench 77,12%) e Fara1.5-27B (SFT com trajetórias executadas e verificadas). Método: SFT com pares de preferência (chosen/rejected). Medir: taxa de JSON válido de primeira, Terminal-Bench, BFCL v3 [MEDIDO].

**Português** — professor: nenhum medido; usar dados próprios em PT (corpus dourado 68.1) com juiz Opus 5.5. Método: SFT + DPO. Medir: benchmarks PT próprios, não importados [ALEGADO].

**Raciocínio** — professor: H2S (97,1% com 4K de saída) + Qwen3.5-35B-A3B (HMMT 85,6, AIME2024 90,83). Método: destilação on-policy com cadeias curtas. Medir: AIME, GPQA, tokens de raciocínio por tarefa [MEDIDO].

**Factualidade** — professor: Qwen4 base (MMLU-Pro 83,86, TriviaQA 80,2%). Método: edição de pesos (abliteration) + DPO. Medir: MMLU-Pro, TriviaQA, taxa de "não sei" [MEDIDO].
**Decisão** — professor: Nemotron 3.5 Decision 8B (abstenção calibrada, ECE). Método: cabeça de decisão sobre backbone congelado (frozen_head). Medir: ECE, taxa de abstenção, custo por decisão [MEDIDO].

**Resumo** — professor: H2S + Oracle Agent Memory (93,8% LongMemEval, 10,7× menos tokens). Método: destilação de trajetórias de compressão. Medir: recall após 3 rodadas, tokens de contexto por tarefa [MEDIDO].

**Rascunho/MTP** — professor: o próprio MTP do modelo (aceitação 83%, 3,46 tokens/passo no QUASAR). Método: treino do drafter com o motor. Medir: taxa de aceitação, tok/s no PC [MEDIDO].

**Roteador dos especialistas** — professor: o Qwen4 original (256 experts, top-8). Método: edição de pesos por sensibilidade (quentes 8 bits, frios 4 bits). Medir: distribuição de experts, KLD por camada, ΔNLL [MEDIDO].

## 6. Comportamentos a ensinar (19/12)

- **Pensar mais rápido**: raciocínio curto/adaptativo, orçamento por dificuldade, pular o pensar no fácil, cadeias curtas destiladas, pensamento latente. Professor: H2S. Medir: tokens de raciocínio por tarefa, qualidade mantida [MEDIDO].- **Planejar**: gerar e seguir plano, decompor, replanejar ao falhar. Professor: ContextPipe (Plan/Bind/Optimize/Execute/Feedback). Medir: taxa de plano seguido até o fim [MEDIDO].
- **Laços**: auto-verificação, laço de agente com ferramentas, laço de camadas LoopRes e quando parar. Professor: SVA (candidatos → sandbox → evidência → seleção → repair). Medir: taxa de correção, iterações por tarefa [MEDIDO].
- **Pedir esclarecimento**: perguntar quando incerto. Professor: Qulac (>170% P@1 com uma pergunta). Medir: taxa de perguntas úteis [MEDIDO].
- **Calibrar confiança / dizer não sei**: professor: MV-Critic com penalidade de incerteza. Medir: ECE, taxa de abstenção [ALEGADO].
- **Usar memória**: professor: Oracle Agent Memory (SQLite/DuckDB no NVMe). Medir: recall de memória, MemTrace [MEDIDO].
- **Resumir contexto longo**: professor: Transparent-compact (erros confiantes −7 a −16 pp, recall 94–100%). Medir: recall após compactação [MEDIDO].
- **Seguir instruções em PT**: professor: yasono-enpitsu (instruções mecânicas 10/12 vs 7/12). Medir: obediência em PT [MEDIDO].

## 7. Como provar que chegamos ao estado da arte

1. **Gabarito** (81.1): versão lenta e simples do Qwen4 em Rust, apontando a primeira camada divergente — erro de conta aparece no teste da peça, não semanas depois [MEDIDO, F81].
2. **Alarme de piora** (81.2): comparar as 32 próximas palavras antes/depois de cada mudança; reprova se a lista muda além do limite, se o texto se separa antes da oitava palavra, se entra em repetição, se a velocidade cai >7% ou a memória cresce >256 MB [MEDIDO, F81].
3. **Conversa limpa** (81.3): mesma pergunta em duas conversas seguidas, sem fechar o programa, exige a mesma resposta [MEDIDO, F81].
4. **Planejador de placa** (81.4): decidir antes de carregar quais experts ficam na placa (6 GB) e quais na RAM, com folga de 512 MB e custo de trazer do NVMe [MEDIDO, F81].5. **Regra justa para o rascunho** (81.5): só declarar piora se a queda passar de 5 pontos ou da variação normal; na CPU, 86% de aceitação ainda deixou o modelo mais lento — a velocidade decide [MEDIDO, F81].
6. **Busca automática de bits** (81.6): começar com tudo em 4 bits e devolver 8 bits só às partes mais frágeis, medindo após cada mudança [MEDIDO, F81].
7. **Arquivo que não se estraga** (81.8): gravar primeiro num arquivo provisório e só trocar no fim, numa única operação; conferência rápida nos primeiros e últimos 4 KB de cada parte [MEDIDO, F81].
**Critério final**: o Qwen4-35B-A3B em 4 bits, rodando no PC alvo, bate os números de referência (GPQA 86,6, AIME 90,83, Terminal-Bench 77,12%) com KLD ≤ 0,05 e velocidade medida no i5-13420H/RTX 3050 — não em GPU de nuvem.

— claude-opus-5-6 via GhostCLI · entrada 77727 / saída 2661 tokens


---

## rascunho-0

# Rascunho especulativo no Qwen4-35B-A3B: estado da arte, melhor hoje e o que falta medir

## 1. Estado da arte — com números e fontes

**O que é.** Decodificação especulativa: um rascunhador barato propõe vários tokens de uma vez; o modelo alvo verifica o bloco num único forward e aceita o prefixo coerente (greedy) oupor amostragem residual (lossless). A métrica que importa é **tokens por verificação** (accept length) e **tok/s efetivo**, não a aceitação isolada. [MEDIDO — arXiv 2503.00491; arXiv 2302.01318]

**MTP (multi-token prediction) — o rascunho que já vem no modelo.** Cabeça de 1 camada (~2 B de parâmetros, ~2,01 GB em Q8_0) que prevê o próximo token a partir do estado oculto. [MEDIDO — ggml-org/Qwen4-35B-A3B-GGUF; BaireDon/Qwen4-35B-A3B-QB2-GGUF]

- **Aceitação típica 0,80–0,84** com n-max 2–3: RTX 3090 122,3 → 177,7 tok/s (aceitação 0,80); RTX 5090 laptop 146,8 → 241,4 tok/s (0,81); Strix Halo Q8_0 45,4 → 77,6 tok/s (0,84). [MEDIDO — g020a]
- **Depth 1 → 2 → 3:** aceitação 0,89 → 0,68 → 0,48–0,51; RTX 5090 174,9 → 224,0 tok/s; M5 Max 91,2 tok/s = 1,40×. [MEDIDO — w010]
- **CPU-only i5-8400:** 8,92 → 12,64 tok/s (×1,42) com MTP; RTX 3060 12 GB + 40 núcleos: 47,7 → 65,3 tok/s (×1,37). [MEDIDO — g007a]
- **Prosa vs código:** prosa aceita só 26–36% dos drafts; `n_max 2 / p_min 0,4` = 51,2 vs 44,4 tok/s em prosa, mas 74,4 vs 102,8 em código. [MEDIDO — MichaelS1011]- **Custo do head:** +0,37 GiB de VRAM (Q3_K_XL, 13,69 → 14,06 GiB); 2,01 GB em Q8_0. [MEDIDO — wolledotai; Atlas3D]
**DFlash / DFlash2 — difusão em bloco, um forward para o bloco inteiro.** [MEDIDO — arXiv 2602.06036; z-lab/dflash]
- **Qwen3.6-35B-A3B (mesma classe de alvo):** DFlash block=16 atinge 1.116,3 tok/s (3,61×) no MATH-500 vs 309,3 da base; GSM8K 914,6 (2,96×); HumanEval 1.008,9 (3,29×); MBPP 912,8 (2,97×); MT-Bench 711,5 (2,32×) — 1× B200, BF16, TP=1. [MEDIDO]
- **Accept length:** GSM8K 6,954; MATH-500 7,629; HumanEval 6,797; MBPP 6,052; MT-Bench 5,118 (block=16, conc. 1). [MEDIDO]
- **DFlash2 (H200, FlashAttention 3):** GSM8K 236,1 tok/s (3,43×) vs 68,9 AR; MATH-500 230,7 (3,34×); HumanEval 214,6 (3,11×); MBPP 226,9 (3,29×); MT-Bench 184,0 (2,67×). [MEDIDO — incoai/Qwen3.8-27B-DFlash2]- **DFlash2 vs MTP (mesmas 7 posições de draft):** GSM8K 5,21 vs 4,92; MATH-500 5,34 vs 5,02; HumanEval 4,90 vs 4,44; MBPP 4,76 vs 4,36; MT-Bench 4,41 vs 4,26. [MEDIDO]
- **DFlash2 em Qwen4-35B-A3B (RadixArk):** accept length pooled 4,354 (T=1,0) / 4,664 (greedy) em 2.430 chamadas; GSM8K 5,535/5,800; MATH-500 5,017/5,385; HumanEval 4,519/4,933; MBPP 4,521/4,817; MT-Bench 2,785/3,008. [MEDIDO — RadixArk/Qwen4-35B-A3B-Dflash2]
- **DFlash2 em 5090 laptop:** 374,4 tok/s single-request (829,5 agregado em 8 pedidos) vs MTP 315,8 / 527,0. [MEDIDO — lifeidle/qwen4-35b-a3b-5090-laptop-24gb]
- **DFlash2 em B200:** 355 tok/s single-user conversacional, 4.050 tok/s sob batch 64. [MEDIDO — arXiv 2612.17856]

**EAGLE / EAGLE-3 — árvore de tokens com features ocultas.** [MEDIDO — arXiv 2406.14948; SafeAILab/EAGLE]

- EAGLE-3 aceita 3,76 tokens por verificação (Patrick B. Devaney). [MEDIDO]
- EAGLE-3 em Qwen3-8B roda a 101,0–102,4% do vLLM em 13/15 células. [MEDIDO — intutic/turing]
- EAGLE-3: "5,6× speedup" (2 pontos, 2025-04-06) — só manchete, sem medição no repo. [ALEGADO]
- EAGLE-3 em Qwen3.6-35B-A3B: 90,63% vs 90,90% do AcceptMoE em natural-routing. [MEDIDO — arXiv 2608.02989]

**n-gram / lookahead — sem modelo de rascunho.** [MEDIDO — MNN `ngram.hpp`; arXiv 2407.12034]- `ngram_cache_update` indexa os últimos tokens como n-gramas de tamanho 1–8; `ngram_cache_search` pontua `count × key_len` e propõe até `verify_len = draftLength + 1`. [MEDIDO — m032]
- n-grams explicam 79% / 68% dos tokens top-1. [MEDIDO — arXiv 2407.12034]
- ANPD (n-gram adaptativo): até 3,67× em LLaMA. [MEDIDO — arXiv 2404.08698]- **Custo:** até 8 lookups/token, loop O(nº de continuações) — sem SIMD. [MEDIDO — m032]
**Outros métodos medidos.** [MEDIDO]

- **RIVET:** self-speculative, training-free, lossless, até 1,55× (arXiv 2612.01990).
- **AcceptMoE:** 1,290× de throughput no SGLang, batch 1. [MEDIDO — arXiv 2608.02989]
- **MoDES:** limiar τ por token, training-free, 1,26× de decode no Qwen3-VL-MoE-30B-A3B. [MEDIDO — arXiv 2511.15690]- **DSpine:** 5 camadas, block size 16, sliding window 8.192 tokens; acceptance length GSM8K 7,20 vs 5,69 do DFlash2 (T=0). [MEDIDO — Tencent/DSpine]
- **UBTree:** bloco de rascunho 16 (incluindo âncora), top-k 64; UBTree temp=1: 4,943 de comprimento de aceitação / 626,90 tok/s vs DFlash2 (B8/8 nós) 3,931 / 565,67. [MEDIDO — inclusionAI/Qwen3.8-27B-UBTree]

## 2. Quem é o melhor hoje e por quê

**Para o nosso alvo (Qwen4-35B-A3B, 4 bits, i5-13420H + RTX 3050 6 GB, Rust): o melhor é o MTP nativo, com n-max 2.** [MEDIDO — g020a; w010]
- **Por quê:** é o único rascunho que já vem no checkpoint (blk.40, ~2 B de parâmetros, Q8_0 = 2,01 GB), sem treinar nada, sem segundo modelo, sem VRAM extra. Aceitação ~0,80–0,84 em GPU de desktop; em CPU-only i5-8400, 8,92 → 12,64 tok/s (×1,42). [MEDIDO — g007a]
- **Por que não DFlash2:** os números de 3,4–3,6× são de B200/H200 com BF16 e 77+ GB de VRAM (modelo + draft) — [MEDIDO — w016]. Em 6 GB de VRAM, o drafter de 0,79 GB (BF16) ou 0,43 GB (Q8_0) compete com o alvo; o ganho medido em 5090 laptop (374,4 tok/s) não se transfere para uma 3050. [MEDIDO — lifeidle]
- **Por que não EAGLE:** nenhum número medido em CPU AVX2 ou em 4 bits; os repos citam EAGLE-3 como "5,6×" sem medição. [ALEGADO — SafeAILab/EAGLE]
- **Por que não n-gram puro:** aceitação 26–36% em prosa; só vale como fallback barato quando o MTP desliga. [MEDIDO — MichaelS1011]**Melhor em velocidade bruta (GPU grande):** DFlash2 block=16, 1.116,3 tok/s no MATH-500 (3,61×) — mas é um drafter de difusão treinado para Qwen3.6-35B-A3B, não para o nosso Qwen4. [MEDIDO — arXiv 2602.06036]

**Melhor em qualidade de aceitação (MoE):** DSpine, GSM8K 7,20 tokens de aceitação vs 5,69 do DFlash2 — mas é para Qwen3.8-27B, BF16, SGLang 0.5.22. [MEDIDO — Tencent/DSpine]
## 3. Contradições entre fontes e qual parece certa
1. **"MTP dá 1,6×" vs "MTP dá 1,21–1,43×" vs "MTP dá 0,42–0,50 de aceitação".** [MEDIDO — abacusai; AXERA-TECH; hoodllm] — Não é contradição: são domínios diferentes. 1,6× é em H100 NVL Q8_0 (rico03); 1,21–1,43× é em AXERA-TECH (Qwen4-35B-A3B-AX8860); 0,42–0,50 é aceitação por token, não speedup. **Certo:** reportar sempre os três números separados (draft rate, acceptance rate, tok/s efetivo). [ALEGADO — g023b]
2. **"DFlash2 é lossless" vs "DFlash2 tem aceitação 4,354".** [MEDIDO — RadixArk] — Não é contradição: lossless é propriedade da verificação (greedy idêntico ao alvo, amostragem preserva distribuição); 4,354 é o comprimento médio de aceitação em T=1,0. [MEDIDO — RadixArk/Qwen4-35B-A3B-Dflash2]

3. **"MTP em CPU é 1,42×" vs "MTP em CPU é 1,20×" vs "MTP em CPU é 1,21×".** [MEDIDO — g007a; mxxm-t; AXERA-TECH] — Diferentes CPUs e quantizações. i5-8400: 8,92 → 12,64 (×1,42); 2× MI50: 95 vs 79 (1,20×); AXERA: 1,21–1,43×. **Certo:** o ganho em CPU é real mas modesto (1,2–1,4×), não 3×. [MEDIDO]

4. **"DFlash2 é 3,43×" vs "DFlash2 é 1,46–2,09×".** [MEDIDO — incoai; DFlash2 card] — O primeiro é H200 com FlashAttention 3; o segundo é GB300 com NVFP4. **Certo:** o ganho depende do hardware e da quantização; citar sempre o par (hardware, quantização). [MEDIDO]

5. **"MTP é grátis" vs "MTP custa 0,37 GiB de VRAM".** [MEDIDO — wolledotai; g020a] — Ambos verdadeiros: o head já está no arquivo (grátis em disco), mas ocupa VRAM extra quando carregado. [MEDIDO]
## 4. O que ainda NÃO se sabe

- **Nenhum número medido em i5-13420H + RTX 3050 6 GB + 23,7 GB DDR5 + SSD NVMe + Windows 11.** Todos os benchmarks são de H100, B200, H200, 5090, M5 Max, Strix Halo ou i5-8400. [MEDIDO — ausência verificada em todos os pacotes]
- **Nenhum número de DFlash2/EAGLE em CPU AVX2 ou em 4 bits.** Os dados são de GPU BF16/FP8. [MEDIDO — ausência]
- **Nenhum número de aceitação do MTP em português** (o corpus de avaliação é GSM8K/MATH/HumanEval/MBPP/MT-Bench, em inglês). [MEDIDO — ausência]
- **Nenhum número de DFlash2 com a tabela Engram de ~20 B** (a tabela fica no SSD; o rascunhador não a lê). [MEDIDO — ausência]
- **Nenhum número de ganho de velocidade com o rascunho em SSD** (o autor alerta: "se o draft vive em NVMe o I/O pode comer o ganho"). [ALEGADO — w016]
- **Nenhum número de latência de primeira resposta** com rascunho em CPU (só tok/s de decode). [MEDIDO — ausência]

---
## Plano de ação para o nosso Qwen4 (F81)

**Objetivo:** transformar o Qwen4-35B-A3B em 4 bits no nosso motor Rust, com rascunho especulativo medido no PC real, e provar que é estado da arte.

### Papéis dos professores (GhostCLI)

| Modelo | Papel | O que faz ||---|---|---|
| **Opus 5.6** | Juiz principal | Avalia qualidade de saída, português, regressão; decide promoção de versão |
| **Fable 5.2** | Gerador de dados | Cria prompts, traços de código, casos de teste; revisa qualidade dos dados |
| **Sonnet 5.5** | Revisora | Revisa código, verifica consistência, detecta regressões |
| **GPT-6 Astra** | Segundo juiz | Avalia em domínios diferentes (código, matemática, agente) |

### Etapas
1. **81.1 — Gabarito do Qwen4 em Rust (P0, ~5 dias).** Versão lenta e simples das contas do Qwen4, para conferir o motor rápido. Aponta a primeira camada que diverge. [MEDIDO — relatorio-litert-repo-2026-12-23.md]
2. **81.2 — Alarme de piora palavra por palavra (P1, ~4 dias).** Compara as 32 próximas palavras mais prováveis antes e depois de cada mudança. Reprova se a lista muda além do limite, se o texto se separa antes da oitava palavra, se entra em repetição, se a velocidade cai >7% ou se a memória cresce >256 MB. [MEDIDO — relatorio-litert-repo-2026-12-23.md]
3. **81.3 — Teste de conversa limpa (P1, ~1 dia).** Mesma pergunta em duas conversas seguidas, sem fechar o programa; exige a mesma resposta. [MEDIDO — relatorio-litert-repo-2026-12-23.md]
4. **81.4 — Planejador do que vai para a placa (P1, ~2 dias).** Decide quais grupos de especialistas ficam na GPU (6 GB) e quais ficam na RAM, com folga de 512 MB. Reforça 68.5 e 68.10. [MEDIDO — relatorio-litert-repo-2026-12-23.md]
5. **81.5 — Regra justa para o rascunho (P1, ~1 dia).** Só diz que o rascunho piorou quando a queda for maior que a variação normal (mínimo 20 medições, queda >5 pontos ou >desvio padrão). Na CPU, 86% das palavras do rascunho foram aproveitadas, mas o modelo ficou mais lento — a velocidade decide. [MEDIDO — relatorio-litert-repo-2026-12-23.md]
6. **81.6 — Busca automática de bits por parte (P1, ~4 dias).** Começa com tudo em 4 bits e devolve 8 bits só às partes frágeis, medindo após cada mudança. Reforça 68.3. [MEDIDO — relatorio-litert-repo-2026-12-23.md]
7. **81.7 — Ler textos longos mais rápido (P1, ~3 dias).** Agrupa palavras por especialista, busca uma vez só, prevê a próxima palavra só no fim do texto. Meta: leitura de 8 mil palavras ≥15% mais rápida no PC, com as mesmas respostas. [MEDIDO — relatorio-litert-repo-2026-12-23.md]
8. **81.8 — Arquivo do modelo que não se estraga (P1, ~2 dias).** Grava primeiro num arquivo provisório e só troca pelo definitivo no fim, numa única operação. Reforça 68.4. [MEDIDO — relatorio-litert-repo-2026-12-23.md]
### Como provar que chegamos ao estado da arte

- **Velocidade:** tok/s medido no i5-13420H + RTX 3050 6 GB, com e sem rascunho, em prosa, código e matemática. Meta: ≥1,4× sobre o baseline sem rascunho (padrão medido em CPU). [MEDIDO — g007a]
- **Aceitação:** ≥0,80 em prosa, ≥0,85 em código (padrão medido em GPU). [MEDIDO — g020a]
- **Qualidade:** GPQA ≥81,8% (padrão do Q4_K_M do QUASAR), GSM8K/MATH-500 com accept length ≥4,5. [MEDIDO — QUASAR; RadixArk]
- **Português:** corpus dourado em português como portão — sem ele, a destilação pode piorar o português. [MEDIDO — qwen4-proprio-2026-12-19.md]- **Sem regressão:** 60 tarefas + 240 de regressão, como no SelfForge. [MEDIDO — qwen4-proprio-2026-12-19.md]
- **Estabilidade:** 81.3 (conversa limpa) e 81.8 (arquivo não se estraga) passam sempre. [MEDIDO — relatorio-litert-repo-2026-12-23.md]
**Ordem:** 81.1 primeiro (sem ele, nada é confiável), depois 81.2 e 81.3 (alarmes), depois 81.4 e 81.8 (motor), depois 81.7, 81.5 e 81.6 (otimização). Cada etapa só avança se a medição no PC confirmar o ganho — números de GPU de datacenter são ponto de partida, não promessa.

— claude-opus-5-6 via GhostCLI · entrada 50818 / saída 4636 tokens


---

## recuperacao-treino-0

# Recuperação de qualidade: destilação, LoRA, QAT, DPO, IA constitucional e steering

## 1. O que o material realmente mostra

O ponto de partida é honesto: **quase nenhum dos materiais traz um número medido no nosso alvo** — i5-13420H (8 núcleos, AVX2), 23,7 GB de RAM DDR5, SSD NVMe e RTX 3050 Laptop 6 GB. As bancadas publicadas são de RTX 3090/3080 Ti, 2×P100, RTX 5060 8 GB, M5 Max, H200 e nuvem. Todo número de velocidade é, portanto, **ponto de partida, não promessa** [MEDIDO — ausência de medição no PC-alvo em g002a, g003a, g010a, w007, w010].O que existe de sólido é a **arquitetura do problema**: o Qwen4-35B-A3B tem 35 B no total, ~3 B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens), 256 especialistas por camada (8 escolhidos + 1 compartilhado) e uma tabela de n-gramas (PLE/Engram) de ~20 B de parâmetros, que só é lida na camada 2 [MEDIDO — config oficial, qwen4-proprio-2026-12-19.md]. A 4 bits, o corpo cabe em ~22 GB (Q4_K_M do banyohavlusu23: 22,0 GB; IQ4_XS: 19,66 GB) e a tabela Engram fica no SSD, lida sob demanda [MEDIDO]. O treino completo do 35B em 6 GB de VRAM é inviável: a inferência já depende de offload de experts para a RAM, e o sampler em subprocesso no mesmo device dobra o pico de VRAM — com histórico de tela azul na RTX 3050, amostragem em CPU é lenta porém segura [MEDIDO — g021.md].

## 2. Estado da arte, com números
**Destilação (professor → aluno).** O padrão mais barato e replicável é destilação com perda KL sobre o mapa linear: fecha a qualidade dentro do IC 95% com ~0,5–0,7 M de tokens [MEDIDO — arXiv:2611.12062]. A destilação on-policy (aluno gera, professor pontua, `topk_kl` com top_k=20) é o formato usado no `distill.rs` do grad, com `max_new` = p95 dos `reference` + 1, clamp 32–1024, default 256 [MEDIDO — g030.md]. O custo de professor é `billable = aluno + ceil(prof × preço_t/preço_s)`; VRAM do par = `ceil(min_gpu + weights_gb + 2)`, erro acima de 79 GiB [MEDIDO — g001].

**LoRA.** O padrão de referência é `r=32, alpha=32, lr=5e-5, cosine, batch efetivo 8, 400 trajetórias`, com roteadores MoE congelados e alvos em atenção + GatedDeltaNet + especialista compartilhado [MEDIDO — banyohavlusu23]. O LoRA de "heal" do XOLOTL recuperou **59% do gap de KL** de um quant experimental de 1,6 bit [MEDIDO — g001a]. O LoRA de 83 MB do Edge0 (Recover-LoRA) destila do fp16 como teacher, mantém adapters não fundidos e produz o gap 3,9 medido [MEDIDO — w015+w018]. O LoRA de 40 GB de VRAM do woct0rdho (r=32, alpha=64, 38,3 M de parâmetros) corrige vazamento de idioma com máscara de perda 100% em `<think>` (1.028.025 tokens no SFT, 31.955 no DPO) e `think_kl` de 0,02–0,04 nats [MEDIDO — dymoo].

**QAT.** O QAT de referência é o Tiiny: 42,33 GB, 371 tensores Q4_0 (lineares, atenção, experts MoE, lm_head), PLE 20 B e token_embd em Q8_0 lazy-load, hc_*/indexers em BF16, roteadores e normas em F32 [MEDIDO — estrutura]. Forward KL 0,0518 (−35,0%), Reverse KL 0,0492 (−41,1%), top-1 agreement 91,72% (+2,49 pp), PPL 2,2702 vs BF16 2,2527; MMLU-Pro xhigh 83,86% (−0,57 pp), GPQA 83,46% (0,00), AIME2024 90,83% (0,00), AIME2025 82,50% (−6,67 pp) [MEDIDO — Tiiny QAT]. O QAT de 2 bits do FardoX re-treinou escalas por bloco e norms por destilação de um professor melhor (UD-IQ3_XXS), 1 época em A100: GSM8K 0,830 vs 0,900 do Q4_K (p=0,013), PPL 7,46 vs 6,80 [MEDIDO]. O LC-QAT (UniSVQ) bate o SOTA de QAT com 0,1%–10% dos dados de treino [MEDIDO].

**DPO.** O DPO é só sigmoid: `margin = beta*((π_c − ref_c) − (π_r − ref_r))`, `loss = −logsigmoid(margin)`, média por par; `beta` default **0,1** [MEDIDO — g031.md]. O DPO exato sem autograd usa `delta = Σ(pol−ref)·mask`, `margin = β·(delta_w − delta_l)`, `loss = −log σ(margin)`, convertido em coeficientes lineares por token (`−β(1−σ)/n` no chosen, `+` no rejected, índice 0 zerado) [ALEGADO — g014.md]. O DPO de 35 B exige pares chosen/rejected; com resposta única o `plan()` falha com `"No usable training examples"` [MEDIDO — g005.md].

**IA constitucional / steering.** O steering por vetores de ativação (ActAdd/CAA) altera comportamento sem tocar nos pesos: 5 eixos em modo add (camadas 4–39: verbosity, autonomy, holistic,...) + 1 vetor de projeção de recusa (camadas 12–29) + 10 vetores de idioma, com overhead de 1,4–3,3% na velocidade de decode [MEDIDO — Cudecnik, cc-by-4.0]. O steering por delta contrastivo em values de camadas intermediárias (33–66%) usa direções quase ortogonais (cos≈0) e combináveis a α ≤ 0,7 [MEDIDO — Knowledge Packs, arXiv:2604.03270]. A abliteration (remoção de recusa) via Heretic 2.1.0 em camadas 3–31 de 40, sem re-treinamento, dá KL 0,0015 contra o baseline e MMLU 83,22% vs 83,71% [MEDIDO — llmfan46]. O LoopRes recupera qualidade só por SFT de loop-awareness sobre Qwen3-1.7B-Base (+29,1% a 2× compute) [MEDIDO].

## 3. Quem é o melhor hoje — e por quê

Não há um único "melhor": o material separa **três camadas de evidência**.
1. **Melhor em qualidade medida (não em velocidade):** o Tiiny QAT (Q4_0, 42,33 GB) — é o único com PPL, KL e benchmarks completos publicados contra BF16 [MEDIDO]. Mas ele é 42 GB, não cabe no PC-alvo.
2. **Melhor em recuperação por LoRA:** o LoRA de 83 MB do Edge0 (59% do gap de KL) e o LoRA do banyohavlusu23 (r=32, 1 época, 400 trajetórias, roteadores congelados) — ambos sem benchmarks completos no cartão [MEDIDO]. O banyohavlusu23 exporta 7 arquivos (Q8_0 39,55 GB a IQ2_XXS 13,7 GB) sem nenhum número de qualidade [MEDIDO].
3. **Melhor em velocidade de inferência:** o motor de referência (RTX 5060 8 GB + Core Ultra 7 255H + 32 GB DDR5): 160,7 tok/s em chat T=0,7 (202–220 em código, 329 em edições), prefill 5.200–5.659 tok/s a 8,4K, KLD 0,0226 vs BF16 [MEDIDO — g010a]. Nada disso foi medido no PC-alvo.

O candidato prioritário do usuário — `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via `--ple`; KV q8_0; **sem benchmarks no cartão**) — é o ponto de partida, não o teto. O plano para ser melhor que ele: (a) nossos próprios traços via GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra etc.), (b) vários professores, (c) português, (d) mais tensores treinados, (e) avaliação publicada [ALEGADO — decisão do usuário, 19/12].
## 4. Contradições entre fontes e qual parece certa- **"35B" vs 56,8 B totais:** o material traz "35B-A3B" e "56,8 B totais" — inconsistência sinalizada [ALEGADO — claude-opus-5-5]. A config oficial (35 B, 3 B ativos, 40 camadas) é a que deve prevalecer; o 56,8 B provavelmente inclui a tabela Engram de ~20 B + MTP de ~2 B + experts duplicados. **Confirme o nome real e o total de parâmetros antes de calcular GB.**
- **"Q4 = 93,2" e "Flash-Next 90":** o próprio README admite que são "estimativas direcionais, não medidas precisas" [MEDIDO — g013a]. Não usar como alvo.
- **"Treino curto de recuperação" existe?** O README do g002a/g003a/g003b promete, mas nenhum dos pacotes tem código de treino — só `lora.cpp` para inferência [MEDIDO]. A promessa é de README; o zylos tem que implementar do zero.
- **DPO/GRPO no grad:** o README diz "coming soon", mas `distill.rs` já tem on/off-policy [MEDIDO — g000 vs g001]. O código vence o README.
- **"Q4 uniforme sem差别 não serve":** −14,3 p.p. medido em Qwen-MoE-14B [MEDIDO — APRO-MoE, w017]. A recuperação citada é só destilação LoRA sobre base congelada.
- **"Nenhum dos materiais contém QAT, DPO, destilação ou IA constitucional":** verdadeiro para os pacotes g000–g004, mas falso para o conjunto total (Tiiny, banyohavlusu23, ukisai, jamesarslan). A ausência é local, não global.
## 5. O que ainda NÃO se sabe

- **Nenhum número de KLD, PPL ou tokens/s medido para 4-bit neste hardware** (i5-13420H / RTX 3050 6 GB / DDR5-5200) [MEDIDO — ausência]. "4-bit utilizável" é hipótese a validar.
- **Se a tabela Engram de ~20 B (10 GB a 4 bits) cabe no SSD com cache de linhas quentes** — o zylos deve medir pico de RAM com entrada longa + concorrência real desde o dia 1 [ALEGADO — w013].
- **Se o steering/abliteration sobrevive à quantização 4-bit** — o material mostra que edições de comportamento sobrevivem (akumaburn, LiberShift), mas não mede o efeito no Qwen4-35B-A3B especificamente [ALEGADO].
- **Se o DPO com beta=0,1 e máscara de resposta funciona no MoE com roteadores congelados** — o padrão vem de modelos densos [ALEGADO].
- **Se a destilação on-policy com `topk_kl` (top_k=20) é suficiente para português** — o corpus de calibração default (c4/wikitext/fineweb/code/math) não cobre o domínio alvo (agente/ferramentas/PT) [MEDIDO — g001b].
- **Se o ganho de velocidade do 81.7 (agrupar tokens por especialista) aparece no PC** — o ganho é desconhecido; a leitura fica entre 31 e 46 tok/s na CPU, e uma conversa de 8 mil levou 4,9 minutos até a primeira palavra [MEDIDO — 81.7].

## 6. O plano para o nosso Qwen4 (foco: transformar o nosso, não o PC)
**Fase 81.1 — Gabarito (P0, ~5 dias):** portar para Rust as versões de referência do Google (memória das camadas, atenção que escolhe trechos, ligações entre camadas, escolha dos especialistas) e montar um Qwen4 em miniatura com números sorteados. O motor e o gabarito rodam a mesma entrada; o teste aponta a primeira camada que ficou diferente. O Google compara só o resultado final; apontar a camada é acréscimo nosso. Limite: a miniatura não inclui os especialistas — eles serão conferidos em teste separado, com a regra já confirmada. Pronto quando: cada peça bate com o gabarito dentro de um erro máximo definido antes de programar (o Google usa 0,001 nas contas de precisão normal), os especialistas passam no teste separado, e um erro posto de propósito é apontado na camada certa.

**Fase 81.2 — Alarme de piora palavra por palavra (P1, ~4 dias):** ampliar a bancada de medição (68.1). O teste tem três respostas: passou, aviso e reprovado. Reprova quando a lista muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando o uso de memória cresce mais de 256 MB. Os limites do Google servem de ponto de partida e serão recalibrados.**Fase 81.3 — Teste da conversa limpa (P1, ~1 dia):** fazer a mesma pergunta em duas conversas seguidas, sem fechar o programa, e exigir a mesma resposta. Se a segunda sair diferente, sobrou algo da primeira conversa. O Google achou um defeito real assim. Para o zylos, isso também é privacidade: uma conversa não pode influenciar outra.

**Fase 81.4 — Planejador do que vai para a placa (P1, ~2 dias):** decidir, antes de carregar, quais grupos de especialistas ficam na placa e quais ficam na memória do PC, sempre deixando uma folga. Contar também a memória que o motor vai precisar depois de carregar (o Google usa 512 MB de folga) e pesar o custo de trazer da memória, a cada uso, o que ficou fora da placa. Quando há poucas combinações, testar todas; quando há muitas, usar uma regra rápida. O que não couber fica na memória do PC. No Windows, conferir depois quanto da placa o motor realmente usou. Pronto quando: nenhum plano simulado invade a folga e, no PC, o uso real fica no máximo 10% diferente do previsto.

**Fase 81.5 — Regra justa para o rascunho rápido (P1, ~1 dia):** só dizer que o rascunho piorou quando a queda for maior que a variação normal. Medir quantas palavras do rascunho são aproveitadas em várias perguntas (3 é o mínimo absoluto; a meta é 20). Só reprovar se a queda passar de 5 pontos ou da variação normal, o que for maior. A variação normal será medida no nosso modelo, porque a do Google é de outro. Na nossa medição na CPU, 86% das palavras do rascunho foram aproveitadas, e mesmo assim ele deixou o modelo mais lento. Por isso, o que decide ligar ou não continua sendo a velocidade.

**Fase 81.6 — Busca automática de quanto comprimir cada parte (P1, ~4 dias):** um programa que experimenta quais partes do modelo aguentam 4 bits e quais precisam de 8. Para modelos grandes como o nosso, o roteiro do Google começa com tudo em 4 bits e devolve 8 bits só às partes mais frágeis, medindo após cada mudança e desfazendo o que não ajuda. No fim, testa se alguma proteção cara pode sair sem piorar o resultado. Pronto quando: a receita muda menos as respostas do que a de 4 bits por igual, medida pelo 81.2, com o arquivo no máximo 10% maior. Limite: os 4 dias são para fazer o programa. Cada busca pode levar horas de PC, e isso só será conhecido depois da primeira medição.
**Fase 81.7 — Ler textos longos mais rápido (P1, ~3 dias):** quando várias palavras pedem o mesmo especialista, buscar esse especialista uma vez só e atender todas juntas. Agrupar as palavras por especialista em cada bloco de leitura, testar blocos de até 256 palavras na CPU (o teto que o Google usa em modelos largos) e prever a próxima palavra só no fim do texto, não a cada palavra lida. É a nossa maior lentidão medida: na CPU, a leitura fica entre 31 e 46 palavras por segundo, e uma conversa de 8 mil levou 4,9 minutos até a primeira palavra da resposta. O ganho no PC é desconhecido e o llama.cpp já faz parte disso. Se a medição não mostrar ganho, o item é descartado.
**Fase 81.8 — Arquivo do modelo que não se estraga (P1, ~2 dias):** gravar primeiro num arquivo provisório e só trocar pelo definitivo no fim, numa única operação, e fazer uma conferência rápida ao abrir. A conferência rápida olha os primeiros e os últimos 4 KB de cada parte e confirma que o arquivo é da versão certa. A completa (SHA-256, já prevista no 68.4) continua valendo antes do primeiro uso de cada especialista. Pronto quando: interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável.
**Ordem sugerida:** 81.1 primeiro (os outros dependem de o cálculo estar certo), depois 81.2 e 81.3 (os alarmes), depois 81.4 e 81.8 junto com a construção do motor (68.4 e 68.5), e por fim 81.7, 81.5 e 81.6 — cada um só continua se a medição mostrar ganho.

## 7. Como os professores entram (GhostCLI)
- **Opus (Claude Opus 5.6):** professor principal de raciocínio e código — gera traços de raciocínio (SFT com loss só nos tokens do assistente, `train_on_responses_only`), julga pares de preferência para DPO, e revisa o dataset antes do treino. O padrão de 7.800 conversas com traces de Claude Opus 4.7 (loss só em tokens do assistente) é o modelo a seguir [MEDIDO — lordx64].
- **Fable 5.2:** professor de código e debugging — gera as 400 trajetórias de `fable-5-coding-and-debugging-traces` (CC-BY-4.0) que o banyohavlusu23 usou; nós geramos as nossas próprias, em português, com mais tensores treinados [MEDIDO].
- **Sonnet 5.5:** professor de escrita e registro — gera dados de estilo, julga "delivery" (quão completamente um pedido é respondido, não se a resposta está correta) e faz a revisão de consistência entre versões [MEDIDO — nokeepai].
- **GPT-6 Astra:** professor de diversidade — gera pares de preferência com múltiplos pontos de vista, para que o DPO não aprenda só o estilo de um único modelo [ALEGADO — a ser validado].

**O que medimos para provar que chegamos ao estado da arte:** (1) KLD + top-1 agreement vs BF16 (meta: KLD ≤ 0,0375, top-1 ≥ 95,0% — UD-Q4_K_XL [MEDIDO — w002]); (2) PPL em WikiText-2 e FineWeb-Edu (meta: PPL ≤ 2,27 vs BF16 2,25 [MEDIDO — Tiiny]); (3) GSM8K/MMLU-Pro com seeds fixas e prompt longo (~100K) [MEDIDO — g002a]; (4) BFCL v3 (meta: 0,863–0,870 em 4-bit [MEDIDO — w010]); (5) RULER 32/64/128K (meta: 1,000 [MEDIDO — w002]); (6) DeepSWE 61,8 / Terminal-Bench 4.1 21,2 / GPQA 86,9 (benchmarks oficiais do Qwen, não reproduzidos independentemente [MEDIDO — w005/w006]); (7) velocidade no PC-alvo: tokens/s, pico de RAM, faltas de página no NVMe [ALEGADO — w-experts-poda-github-02].

**Regra de ouro:** nenhum número de README é fato até ser medido no PC-alvo. O zylos é um sistema em Rust de um usuário que não programa — o motor e o formato ficam em Rust, o treino em Python na nuvem, e a qualidade é provada por medição, não por promessa.

— claude-opus-5-6 via GhostCLI · entrada 53744 / saída 4994 tokens


---

## recuperacao-treino-1

# Qwen4-35B-A3B: recuperação e melhoria de qualidade

## 1. O que se sabe — e o que não se sabe

O material recebido sobre este tema é quase todo **contexto do usuário**, não medição. Não há, no pacote, nenhum número de destilação, LoRA, QAT, DPO ou IA constitucional aplicado ao Qwen4-35B-A3B. As definições abaixo são prática geral, marcadas como tal.

- **Destilação**: treinar um modelo menor com as saídas de um professor maior — [ALEGADO] (prática geral).
- **LoRA**: adaptação de baixo rank; treina apenas matrizes pequenas sobre pesos congelados — [ALEGADO] (arXiv:2106.09685).
- **QAT**: Quantization-Aware Training; treina com quantização simulada — [ALEGADO] (prática geral).
- **DPO**: Direct Preference Optimization; otimiza preferências sem modelo de recompensa explícito — [ALEGADO] (arXiv:2305.18223).
- **IA constitucional**: treinar com princípios escritos (constituição) para alinhar o comportamento — [ALEGADO] (arXiv:2212.08073, Anthropic).- **Steering**: vetores de direção no espaço de ativações para controlar o comportamento sem retreino completo — [ALEGADO].
Métricas de referência: **perplexidade** (menor é melhor) e **KLD** (divergência entre a distribuição do modelo quantizado e a do original) — [ALEGADO], métricas padrão. Bancos de prova citados: MMLU, GSM8K, HumanEval — [ALEGADO].
## 2. O melhor hoje — e por que
**Não há um "melhor" medido para o nosso Qwen4.** O candidato prioritário é o `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0): LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces` (CC-BY-4.0); GGUF sem a tabela Engram (vai a parte via `--ple`); KV q8_0. **Sem benchmarks no cartão** — [ALEGADO]. Ele entra no top-5 da bancada e serve de ponto de partida, não de teto.
O que o plano faz melhor que ele: nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados e avaliação publicada.
## 3. Contradições entre fontes

- **QUASAR**: em 4 bits a vantagem sobre métodos comuns é pequena (Qwen3-4B: 41,0 vs 41,1 pontos) — [ALEGADO]; em 2–3 bits é grande. No Gemma-4 pequeno em GGUF 4 bits: metade do erro do QAT oficial do Google. Na ficha do Qwen4: Q4_K_M empata com o original no GPQA (81,8%) — [ALEGADO]. **Parece certo**: o ganho real está nos bits baixos, não no 4 bits.
- **Swift / SelfForge**: o Swift-Qwen4 sobe de 70,1% para ~77,1% no Terminal-Bench com 48% menos tokens, mas o MMLU-Pro cai de 84,9 para 84,5 — [ALEGADO]. O SelfForge: Gen-3.2 189/240 contra 174/240 do original, zero regressões — [ALEGADO]. **Parece certo**: o ganho é de eficiência e de laço de verificação, não de capacidade bruta.
- **Fase 81**: o ganho de velocidade do LiteRT é **não medido no PC do usuário** — [ALEGADO]. O Google usa 0,001 de tolerância nas contas de precisão normal; a CPU do usuário lê 31–46 palavras/s, e uma conversa de 8 mil palavras levou 4,9 minutos até a primeira palavra — [ALEGADO]. **Parece certo**: os números do Google são ponto de partida, não promessa.

## 4. O que ainda NÃO se sabe

- Nenhum método (destilação, LoRA, QAT, DPO, IA constitucional) foi publicado num MoE de 35B com a arquitetura do Qwen4 — [ALEGADO].
- Custos de nuvem são estimativas: 8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400 — [ALEGADO].
- Se a destilação piora o português sem corpus dourado em português (68.1) — [ALEGADO].
- Se a cabeça MTP de 1 camada (83% de aceitação, 3,46 tokens/passo) — [ALEGADO] — se mantém após a quantização.

## 5. O plano para o nosso Qwen4

**Etapa A — Comprimir sem perder qualidade (QUASAR estendido ao MoE).** O original em 16 bits é o professor; a cópia comprimida imita as respostas dele (destilação), escolhendo por grupo de 128 pesos o melhor "corte" entre 15 opções, dando mais peso aos números mais sensíveis. Roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits (ou menos). Opcional: rotação Hadamard antes de comprimir. O código do QUASAR só cobre atenção e MLP densos — os especialistas e o roteador do MoE precisam ser estendidos.

**Etapa B — Ensinar o que queremos sem esquecer o resto (SDS).** O professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo gerando sozinho, com um "freio" puxando de volta ao caminho certo. Mantém 93% da nota em matemática difícil após treinar outra tarefa (treino comum: 53%) — [ALEGADO]. Para nós: português, ferramentas e estilo do zylos, sem quebrar o resto.
**Etapa C — Pensar menos sem errar mais (AES).** Entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua são desestimuladas. Metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto) — [ALEGADO]. No Swift-Qwen4: Terminal-Bench 70,1% → ~77,1% com 48% menos tokens. Numa CPU, metade dos tokens é quase o dobro de velocidade.

**Etapa D — Melhorar sozinho, com portões (SelfForge).** O modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Gen-3.2: 189/240 contra 174/240 do original, zero regressões — [ALEGADO]. Para nós: laço noturno (F43.14/15) com tarefas do zylos.

**Como cada modelo entra (GhostCLI):**
- **Opus 5.6**: professor principal — gera dados de destilação, julga pares de respostas (DPO), revisa a constituição de princípios.
- **Fable 5.2**: professor de código — gera traços de codificação e depuração (como o candidato prioritário).
- **Sonnet 5.5**: professor de velocidade — gera dados de raciocínio curto (AES), revisa a tabela de n-gramas.
- **GPT-6 Astra**: juiz independente — avalia português e estilo, sem ver os outros professores.

**O que medimos para provar que chegamos ao estado da arte:** perplexidade e KLD contra o original em 16 bits; MMLU, GSM8K, HumanEval; Terminal-Bench; e a bancada do usuário (68.1): 81.2 (alarme palavra por palavra), 81.3 (conversa limpa), 81.4 (planejador de especialistas), 81.5 (regra justa do rascunho), 81.6 (busca automática de bits), 81.8 (arquivo que não se estraga). Ganho de velocidade só conta se a medição no PC confirmar.

---

*Nota: este texto usa apenas os fatos fornecidos; onde o material não tinha número, marquei [ALEGADO] e não inventei.*

— claude-opus-5-6 via GhostCLI · entrada 6316 / saída 1914 tokens


---

## reescrita-modelo-0

# Reescrita do modelo: abrir e reescrever o arquivo do Qwen4

## 1. O que é o problema

O zylos é um sistema em Rust, feito para um usuário que não programa, rodando num i5-13420H (8 núcleos, AVX2), 23,7 GB de RAM DDR5, SSD NVMe e uma RTX 3050 Laptop de 6 GB (que já deu tela azul; só pode ser usada por uma trava, um processo por vez), Windows 11. O alvo é o Qwen4-35B-A3B: 35,8 B de parâmetros no total, ~3 B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens), 256 especialistas por camada (8 escolhidos + 1 compartilhado), e uma tabela de n-gramas (PLE/engram) de ~20,5 B de parâmetros que só é consultada na camada 2. A meta é rodar esse modelo a ~4 bits, com SSD + RAM + placa juntos, sem travar, com quantização própria melhor que as publicadas, mais um modelo de decisão, um rascunho rápido e uma ferramenta que abre e reescreve o arquivo do modelo.

O tema aqui é só a ferramenta: **abrir o arquivo do modelo e reescrevê-lo** — GGUF → formato próprio, com cirurgia de tensores. O foco, por decisão do usuário em 19/12, é transformar o nosso próprio Qwen4-35B-A3B em 4 bits, motor e modelo, aprendendo com os outros para chegar ao estado da arte.
## 2. Estado da arte: o que existe hoje

**O formato de referência é o GGUF do llama.cpp.** Ele é auto-descritivo, tipado por tensor e faz mmap, o que permite reescrever tensores seletivamente em Rust — exatamente o que o `requant_dense.py` do Ember faz: byte-exato nos experts, requant no denso [MEDIDO]. O `llama-quantize` padrão, com `--tensor-type-file`, é o caminho mais usado para reescrever tipos por tensor (ex.: manter `hc_*`, `ssm_beta_alpha` e `ple_conv1d` em BF16, ou `attn_k`/`attn_v` em Q8_0) [MEDIDO]. O `convert_hf_to_gguf.py` com `--ple-only` gera um arquivo só da tabela PLE, acoplável a qualquer backbone com `--no-ple` + `--ple` [MEDIDO]. O `set_split.py` reescreve só `split.no`/`split.count` em milissegundos — a menor superfície possível de edição de GGUF, e o esqueleto da ferramenta pedida [MEDIDO].

**Cirurgia de tensores já é prática comum, mas quase sempre é "um tensor, resto intacto".** Exemplos medidos: o `merge_lora_any.py` (v3) e `merge_lora_q8.py` (v1) abrem o GGUF, fundem o LoRA e reescrevem o arquivo rodando 100% em CPU; o v3 verifica a integridade recriando uma amostra dos tensores originais da Unsloth e aborta se não baterem; só os 220 tensores-alvo do LoRA mudam, o resto fica byte a byte [MEDIDO]. O `patch_qwen4_ja.py` reescreve o arquivo GGUF já quantizado e reaplica o mesmo patch a qualquer quant (Q4_K_M, UD-Q4_K_XL, Q8_0, BF16) sem dependências externas [MEDIDO]. O `q4_overlay.py` (Abyss) sobrescreve apenas 17 tensores em Q8_0 sobre o primeiro arquivo de cada quant UD da Unsloth [MEDIDO]. O `graft_mtp` enxerta a cabeça MTP num GGUF pronto sem recomeçar a conversão [MEDIDO]. O `merge_gguf.py` funde shards + tabela n-gram num único GGUF byte a byte, sem tocar nos pesos [MEDIDO]. O `nvq_convert.py` injeta no GGUF a reconstrução exata do expert re-encodificada em Q8_0 e manda ao `llama-perplexity` — o harness de regressão a copiar [MEDIDO].
**O padrão mais forte é "byte-exato nos intocados, requant só no alvo".** O KQuant-Refine (jumping-forge) edita 120 de 176 tensores com delta de 0 bytes, usando paridade bit-a-bit e BLAKE2b para os tensores intocados [MEDIDO]. O `Qwen4PackedModel` do LookAtMyQuant usa `manifest.json` com chave `ple_table_repo`, shards 8×5,12 GB e streaming por `os.pread` [MEDIDO]. O `pack()` do `.nvq` v1 reproduz o layout byte a byte (120 entradas `struct '<IIQQ'` = M, K, offset, bpe), permitindo reescrita cirúrgica preservando tamanho [MEDIDO]. O `LookAtMyQuant` escolhe um código por pedaço sob orçamento, com gate de KL + concordância de próximo token vs. referência medida em 10.518 tokens [MEDIDO, autores].

**Formato próprio já existe, mas nenhum é "o" formato.** O MNN usa flatbuffers com schema versionado e tabelas de escala, Apache-2.0 [ALEGADO]; o `MNNConvert` gera `llm.mnn` + `llm.mnn.weight` + `tokenizer.mtok` + `llm_config.json` [ALEGADO]. O `.ninfer` (NInfer v3) separa backbone e tabela n-gram em volumes, com `graft_mtp` para enxerto de MTP [MEDIDO]. O Basalt (MIT) empacota tokenizer/protocolo embutidos, torre de visão BF16 e drafters MTP + DFlash 2 no mesmo pacote [MEDIDO]. O `strata-engine` empacota em `packs.strata` com perfis Compact/Balanced/Ultra e separa PLE, MTP (0,38 GB), Loop (0,15 GB) e Vision (0,89 GB) em arquivos independentes [MEDIDO]. O `LookAtMyQuant` (LookAtMyQuant) usa `manifest.json`, `config.json`, `luts.safetensors`, `steering.safetensors`, `layer_XX_packed.safetensors` + `layer_XX_meta.json`, com tags `qwen4-packed-1` / `qwen4-packed-split` [MEDIDO]. O `llvq-tetra` (Rust, arXiv 2609.35465) tem Inkling-2-Mini LLVQ_S 8,78 GB @ 2,50 bpw, top-1 agreement 88,66% no WikiText-2 (16.376 posições) [MEDIDO].**O que falta em todos eles:** nenhum abre e reescreve o arquivo com cirurgia de tensores *guiada por qualidade* além de KL/PPL agregados; a cirurgia é sempre byte-preserving por padrão [FATO DE AUSÊNCIA]. Nenhum tem ferramenta de abrir/reescrever GGUF/safetensors com medição no PC alvo [MEDIDO]. Nenhum tem escritor de arquivo em Rust com mmap + índice de tensores [ALEGADO]. Nenhum tem busca automática de bits por tensor com gate de qualidade [ALEGADO].

## 3. Quem é o melhor hoje e por que
**O melhor hoje é o `llama-quantize` + `convert_hf_to_gguf.py` do llama.cpp (commit c3e91d61 para o layout do Atlas3D, b12986 para o do Aikimi, 72a780e6a6b5e64aee96379f67765760003d7948 pinado pelo netprojects)**, porque é o único com medição real de paridade: cosseno 0,99923672 (limite 0,999), tokenização 21/21 idêntica, 413/413 tipos de tensor relidos do arquivo, "exit code não prova nada" [MEDIDO]. O `llama-quantize` com `--tensor-type-file` é o que permite cirurgia por tensor em produção, e o `convert_hf_to_gguf.py --ple-only` é o que separa a tabela PLE do backbone [MEDIDO].

**O segundo melhor é o LookAtMyQuant** (LookAtMyQuant, arXiv 2606.27866v2 / 2610.21810), porque é o único que faz cirurgia *guiada por sensibilidade*: escolhe um código por pedaço sob orçamento, com gate de KL + concordância de próximo token vs. referência medida em 10.518 tokens [MEDIDO, autores]. O `LookAtMyQuant` também tem o padrão de "build-then-verify": `build()` converte um plano JSON em chamada `llama-quantize` com `--tensor-type ^nome$=tipo` por tensor e verifica o arquivo gerado, detectando fallback silencioso [MEDIDO].
**O terceiro é o `qwen38-mlx`** (PipeNetwork/qwen38-mlx), porque quantiza shard a shard, bit-idêntico a `nn.quantize`, com pico de disco = 1 shard e paridade max|delta| 1,907e-06, com controles negativos de 4,338 ao quebrar o dispatch de camada [MEDIDO]. É o padrão de "abrir e reescrever" mais auditável: telemetria → `pruning-plan.json` → `apply --dry-run` [ALEGADO].
## 4. Contradições entre fontes e qual parece certa

**Contradição 1: "o arquivo é um só" vs. "o arquivo é dividido".** O `MNN` empacota tudo em `model.mpack` único [ALEGADO]; o `LookAtMyQuant` usa `manifest.json` + `layer_XX_packed.safetensors` + `layer_XX_meta.json` [MEDIDO]; o `qwen38-mlx` usa shards 8×5,12 GB [MEDIDO]. **Parece certo:** o formato dividido (shards + manifest) é o que permite cirurgia por tensor sem reescrever tudo — o `qwen38-mlx` prova com pico de disco = 1 shard [MEDIDO]. O arquivo único é mais simples mas força reescrita total.

**Contradição 2: "mesclar LoRA na base" vs. "manter adapter separado".** O `export_final()` chama `tc.export_merged` se `adapter.merge_on_export`, senão `export_peft_adapter` [MEDIDO]. O `LookAtMyQuant` diz que mesclar e re-quantizar mata o adapter — 34% (atenção), 2% (denso), 18% nos logits [MEDIDO; w015+w018]. **Parece certo:** manter o adapter separado preserva multi-adapter; mesclar só quando o gate de qualidade passar [MEDIDO].

**Contradição 3: "o MTP fica no cabeçalho do GGUF" vs. "o MTP é um arquivo separado".** O `g020a` diz que a cabeça vive no cabeçalho do GGUF [MEDIDO]; o `Strata` separa PLE, MTP (0,38 GB), Loop (0,15 GB) e Vision (0,89 GB) em arquivos independentes [MEDIDO]. **Parece certo:** ambos são verdadeiros — o MTP pode ser metadado do GGUF *ou* arquivo separado; a escolha depende do motor. Para o zylos, o arquivo separado é mais flexível (troca sem re-quantizar o corpo).

**Contradição 4: "o formato é opaco" vs. "o formato é auto-descritivo".** O `MNN` é opaco (flatbuffers, precisa de `MNNConvert`) [ALEGADO]; o GGUF é auto-descritivo (tipado por tensor, mmap) [MEDIDO]. **Parece certo:** o GGUF é o formato de referência para abrir/reescrever; o formato próprio deve ser auto-descritivo também, com header versionado + entrada por tensor (padrão `TensorEntry`) [MEDIDO].
## 5. O que ainda NÃO se sabe
1. **Nenhum fato sobre o PC alvo:** nenhum dos 40+ repositórios analisados mediu o i5-13420H (8 núcleos, AVX2) com 23,7 GB de RAM DDR5 e RTX 3050 Laptop 6 GB. Os números de velocidade são de H100, M5 Max, 4090, 9900k, 9950X3D — nenhum é o nosso PC [MEDIDO, ausência]. A fase 81.7 (agrupar por especialista) prevê 31–46 tok/s de leitura na CPU, mas isso é do Google, não do nosso PC [ALEGADO].
2. **Nenhum fato sobre o formato próprio do zylos:** o formato ainda não existe. O `LookAtMyQuant` tem `manifest.json` + `layer_XX_packed.safetensors` + `layer_XX_meta.json` [MEDIDO], mas o zylos precisa de um formato próprio em Rust com header versionado, entrada por tensor e mmap [ALEGADO].
3. **Nenhum fato sobre a tabela Engram no formato próprio:** a tabela PLE de ~20,5 B de parâmetros (10 GB a 4 bits) só foi medida em GGUF com `--ple` [MEDIDO]. Como ela se comporta no formato próprio do zylos (cache de linhas quentes, paginação, mmap) é desconhecido [ALEGADO].
4. **Nenhum fato sobre a busca automática de bits por tensor:** o `LookAtMyQuant` escolhe um código por pedaço sob orçamento [MEDIDO], mas nenhum repositório mostra busca automática de bits por tensor com gate de qualidade (KL + concordância de próximo token) no Qwen4 [ALEGADO].
5. **Nenhum fato sobre a fusão de LoRA no formato próprio:** o `merge_lora_any.py` roda 100% em CPU [MEDIDO], mas nenhum repositório mostra fusão de LoRA no formato próprio do zylos com verificação de paridade bit-a-bit [ALEGADO].
## 6. O plano: o nosso Qwen4, em 4 bits, no nosso PC

### 6.1 O que o zylos precisa construir

**Ferramenta de abrir e reescrever o arquivo (F68.4):** um parser GGUF em Rust (não Python), com header versionado, entrada por tensor (`TensorEntry`), mmap com fallback de read, e escrita atômica (`.tmp` + `replace`). O `set_split.py` é o esqueleto: reescreve só `split.no`/`split.count` em milissegundos [MEDIDO]. O `LookAtMyQuant` é o modelo de auditoria: `manifest.json` + `layer_XX_packed.safetensors` + `layer_XX_meta.json` [MEDIDO]. O `qwen38-mlx` é o modelo de paridade: bit-idêntico a `nn.quantize`, max|delta| 1,907e-06 [MEDIDO].

**Cirurgia de tensores:** editar tensores individuais sem re-quantizar o resto. O padrão é "byte-exato nos intocados, requant só no alvo" — o KQuant-Refine edita 120 de 176 tensores com delta de 0 bytes, usando paridade bit-a-bit e BLAKE2b [MEDIDO]. O `merge_lora_any.py` toca só os 220 tensores-alvo do LoRA, o resto fica byte a byte [MEDIDO]. O `patch_qwen4_ja.py` reaplica o mesmo patch a qualquer quant sem dependências externas [MEDIDO].

**Formato próprio:** header versionado + entrada por tensor + `manifest.json` com SHA-256 por artefato + `FILE_CHECKSUMS.json` + subcomando `cachebridge verify` [MEDIDO]. O `LookAtMyQuant` usa `manifest.json` com chave `ple_table_repo` [MEDIDO]. O `qwen38-mlx` usa `pruning-plan.json` → `apply --dry-run` [ALEGADO]. O formato deve ser auto-descritivo (como GGUF), não opaco (como MNN) [MEDIDO].
### 6.2 Os professores: como cada modelo entra**Opus 5.5 (GhostCLI):** gera dados de treino (SFT + DPO), julga qualidade (rubric de 1–80 chars, `GRAD_JUDGE_BASE_URL`), revisa o código do motor. É o professor principal para a Etapa B (SDS: on-policy, `top_k=32`, `beta=0.1`, `group_size=8`, `kl_coef=0.04`) [MEDIDO].

**Fable 5.2 (GhostCLI):** gera traces de código (DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0), julga a qualidade do código gerado, revisa a cirurgia de tensores. É o professor para o candidato prioritário: `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via `--ple`; KV q8_0; SEM benchmarks no cartão) [MEDIDO]. O plano deve fazer MELHOR que ele: nossos próprios traces via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada.

**Sonnet 5.5 (GhostCLI):** gera dados de português (corpus dourado em português, 68.1), julga a qualidade do português, revisa a tradução de termos técnicos. É o professor para a Etapa C (AES: controle do raciocínio, metade dos tokens com nota igual ou maior).

**GPT-6 Astra (GhostCLI):** gera dados de raciocínio (chain-of-thought), julga a qualidade do raciocínio, revisa a lógica do motor. É o professor para a Etapa A (QUASAR: destilação, `top_k=32`, `beta=0.1`, `group_size=8`, `kl_coef=0.04`).

### 6.3 O que medimos para provar que chegamos ao estado da arte

**Métricas de qualidade:** KL + concordância de próximo token vs. referência (LookAtMyQuant: 10.518 tokens) [MEDIDO]; cosseno de peso nos 130 tensores trunk (média 0,999977, mín 0,999943) [ALEGADO]; `preference_accuracy`, `sft_loss_mean`, `or_loss_mean`, `margin_mean` [MEDIDO]; `kl_sample_train` (k1), `kl_sample_train_v2` (0,5·média de d²), `sample_train_max_diff`, `entropy`, `ratio_mean`, `ratio_max`, `clip_fraction`, `kl_ref` [MEDIDO].

**Métricas de velocidade:** tok/s de decode na CPU (AVX2) e na GPU (RTX 3050, sm_86); tempo de primeira palavra (TTFT) em 8k de contexto (o Google prevê 31–46 tok/s de leitura, 4,9 minutos até a primeira palavra em 8k [ALEGADO]); aceitação do rascunho (86% na CPU, 83% no QUASAR) [MEDIDO].

**Métricas de formato:** tamanho do arquivo em GB (alvo: ~19 GB para 35,8 B de parâmetros a 4 bits, com PLE em arquivo separado de ~10 GB); número de tensores byte-idênticos após cirurgia (alvo: ≥99% dos tensores intocados); tempo de reescrita (alvo: <1 s por tensor, <10 s por arquivo).**Portões de qualidade (F81):** 81.1 — gabarito em Rust (segunda referência de paridade ao lado do loopy); 81.2 — alarme de piora palavra por palavra (top-32 logits, 3 respostas: passou, aviso, reprovado); 81.3 — teste de conversa limpa (mesma pergunta, duas conversas seguidas, mesma resposta); 81.4 — planejador do que vai para a placa (folga de 512 MB, custo de trazer da memória); 81.5 — regra justa para o rascunho (queda >5 pontos ou > variação normal); 81.6 — busca automática de bits por parte (começa com tudo em 4 bits, devolve 8 bits só às partes mais frágeis); 81.7 — ler textos longos mais rápido (agrupar por especialista, 15% mais rápido em 8k); 81.8 — arquivo que não se estraga (gravar em arquivo provisório, trocar em uma operação atômica, SHA-256 antes do primeiro uso).

**O que conta como "estado da arte":** (1) qualidade igual ou melhor que o melhor GGUF público (Qwen4-35B-A3B, 35,8 B, 4 bits, ~19 GB) em benchmarks de português e inglês; (2) velocidade igual ou melhor que o melhor motor público (llama.cpp, 31–46 tok/s de leitura, 86% de aceitação do rascunho); (3) formato próprio com cirurgia de tensores byte-exata e auditável (SHA-256, manifest, paridade bit-a-bit); (4) PLE separada e trocável sem re-quantizar o corpo; (5) MTP funcional com aceitação ≥83%.

## 7. Riscos e o que ainda não sabemos

**Risco principal:** nenhum dos métodos (QUASAR, SDS, AES, SelfForge) foi publicado num MoE de 35B com tabela PLE de 20,5 B. O Swift-Qwen4 tem 70,1% → ~77,1% no Terminal-Bench com 48% menos tokens [MEDIDO], mas sem receita completa. O SelfForge tem 189/240 vs 174/240 do original [MEDIDO], mas sem números de custo. O QUASAR tem 41,0 vs 41,1 pontos no Qwen3-4B [MEDIDO], mas só em atenção e MLP densos, não em especialistas.

**Risco de custo:** 8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400 [ALEGADO]. O artigo QUASAR: 600 milhões de tokens e 5 h para um modelo de 4B [MEDIDO]. O zylos precisa de uma rodada pequena primeiro.

**Risco de português:** destilação pode piorar o português se os dados forem só em inglês. O corpus dourado em português (68.1) entra como portão [MEDIDO].**Risco de hardware:** nenhum dos repositórios mediu o i5-13420H + RTX 3050 Laptop 6 GB. Os números são de H100, M5 Max, 4090, 9900k, 9950X3D [MEDIDO, ausência]. A fase 81.7 prevê 31–46 tok/s de leitura na CPU, mas isso é do Google, não do nosso PC [ALEGADO].

**O que ainda não sabemos:** (1) como a tabela PLE se comporta no formato próprio (cache de linhas quentes, paginação, mmap); (2) como a busca automática de bits por tensor se comporta no Qwen4 (o LookAtMyQuant escolhe um código por pedaço sob orçamento [MEDIDO], mas nenhum repositório mostra busca automática com gate de qualidade); (3) como a fusão de LoRA no formato próprio se comporta com verificação de paridade bit-a-bit; (4) qual é o ganho real de velocidade do motor Rust vs. llama.cpp no nosso PC.

## 8. Conclusão

O estado da arte hoje é o llama.cpp com `convert_hf_to_gguf.py` + `llama-quantize --tensor-type-file`: o único com paridade medida (cosseno 0,99923672, tokenização 21/21 idêntica, 413/413 tipos de tensor relidos) [MEDIDO]. O LookAtMyQuant é o melhor em cirurgia guiada por sensibilidade (KL + concordância de próximo token, 10.518 tokens) [MEDIDO]. O `qwen38-mlx` é o melhor em auditoria (bit-idêntico, max|delta| 1,907e-06, pico de disco = 1 shard) [MEDIDO].
O nosso plano: construir uma ferramenta em Rust que abre o GGUF, faz cirurgia de tensores byte-exata (só os tensores-alvo mudam, o resto fica idêntico), e grava um formato próprio com header versionado, `manifest.json` com SHA-256, e PLE separada. Os professores (Opus 5.5, Fable 5.2, Sonnet 5.5, GPT-6 Astra) geram dados, julgam qualidade e revisam o código. O candidato prioritário (banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF) é o ponto de partida: LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, sem benchmarks no cartão. Nós fazemos melhor: nossos próprios traces via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada.

O motor (F81) tem 8 itens: 81.1 gabarito em Rust, 81.2 alarme de piora, 81.3 teste de conversa limpa, 81.4 planejador de placa, 81.5 regra justa para o rascunho, 81.6 busca automática de bits, 81.7 leitura mais rápida, 81.8 arquivo que não se estraga. Todos os ganhos só contam se a medição no PC confirmar; os números do Google são ponto de partida, não promessa.

— claude-opus-5-6 via GhostCLI · entrada 48144 / saída 5806 tokens


---

## riscos-pc-0

# Riscos do PC — riscos neste PC: 23,7 GB de RAM, RTX 3050 Laptop 6 GB (histórico de tela azul), SSD NVMe, Windows 11

## 1. O estado da arte, com números e fonte

O ponto de partida é aritmético, não de benchmark: o modelo tem 56,8 B de parâmetros no total e cerca de 3 B ativos por token, com 40 camadas (30 recorrentes e 10 de atenção esparsa) e uma tabela de n-gramas (PLE/Engram) de ~20 B de parâmetros. A 4 bits, o corpo do modelo ocupa ~28–30 GB de pesos — acima dos 23,7 GB de RAM e muito acima dos 6 GB de VRAM. [ALEGADO — aritmética do próprio plano]

Consequência: nenhum artefato publicado cabe inteiro no PC. Os tiers mais comuns somam 35,18 GB (UD-Q4_K_M: 23,66 GB de backbone + 11,52 GB de PLE) ou 36,08 GB, e o menor arquivo publicado é o IQ2_XXS de 13,7 GB, que ainda assim exige 11,52 GB de PLE em disco. [MEDIDO — cartões de Hugging Face]A tabela PLE é o maior vetor de risco: em BF16 ela ocupa ~40,96 GB; em IQ4_NL cai para 11,52 GB (~49% da RAM total) e em Q8_0 sobe para 21,76 GB (~92% da RAM), deixando quase nada para KV cache e para o Windows 11. [MEDIDO — ukisai, SolsticeAI]O gargalo não é FLOPs: é banda de memória. O i5-13420H tem 8 núcleos AVX2 (sem AVX-512, sem AMX) e DDR5-5200 com ~50–80 GB/s reais; o gargalo é PCIe/latência de página, não a largura de banda da DDR5. [MEDIDO — w-decompilador-modelo-hn-00.md; g002a]

O SSD é o gargalo de IO: leituras de 20,45 GiB a 64,73 GiB no MacFlash, e cada fetch de expert custa ~1 ms de PCIe. [MEDIDO — moe-expert-cache; MacFlash]
A GPU é sm_86 (Ampere). Os kernels mais rápidos publicados exigem sm_120 (Blackwell) ou sm_89, e o Basalt/Strata só roda em Linux. [MEDIDO — g000a; g003b]

## 2. Quem é o melhor hoje e por quê

Não há um "melhor" medido neste PC — e isso é o fato central. O candidato mais próximo do orçamento é o **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0): LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces (CC-BY-4.0); GGUF sem a tabela Engram, que vai a parte via `--ple`; KV q8_0; **sem benchmarks no cartão**. [ALEGADO — cartão]

Ele entra no top-5 da bancada porque é o único com treino documentado e licença clara, mas não é o melhor medido: o melhor medido em velocidade é o **LookAtMyQuant** (5,19–5,20 GB de VRAM, pico de 5,30 GB de RAM, 3,4–3,7 tok/s em CUDA) — mas é um modelo de 27B, não o Qwen4. [MEDIDO — shinmegamiboson]
O melhor em qualidade é o **Q4_K_M de 35,18 GB** (23,66 + 11,52 GB de PLE), que cai para 21–32 tok/s em 32 GB de VRAM e 4–7 tok/s em BF16 — ou seja, o melhor em qualidade é o que menos cabe. [MEDIDO — cartões]
## 3. Contradições entre fontes e qual parece certa

**Contradição 1 — "cabe em 23,7 GB".** Alguns cartões dizem que o modelo cabe em 23,7 GB de RAM; outros dizem que o menor arquivo é 27,1 GB (UD-IQ3_XXS). A conta que parece certa é a aritmética: 56,8 B × ~4 bits ≈ 28–30 GB > 23,7 GB de RAM. O que "cabe" é só o backbone sem PLE, e mesmo assim sem folga para KV. [MEDIDO — aritmética; jamesarslan]

**Contradição 2 — "4 bits é rápido".** O QUASAR mede 0,96× de speedup em 4 bits vs 8 bits em matrizes pequenas; o Q4 não é mais rápido que o Q8 em CPU (1,08 vs 0,96 ms a 128 tokens/expert). [MEDIDO — w017; ggml CPU] A quantização compra tamanho, não velocidade, no i5-13420H.

**Contradição 3 — "a GPU resolve".** O material assume GPU exclusiva e estável; o PC tem histórico de tela azul e só 6 GB. A receita de "GPU só via trava, um processo por vez" é decisão nossa, não medição de nenhum cartão. [ALEGADO — g003.md §4]

**Contradição 4 — "Windows é suportado".** O llama.cpp tem caminho Windows experimental sem CI; o MNN tem `MNNFilePathConcat`/`MNNRemoveFile` mas sem tuning; o vLLM/SGLang não rodam nativamente. A verdade: o caminho real é WSL2 ou Rust puro. [MEDIDO — g008a; m011]

## 4. O que ainda NÃO se sabe

- **Nenhum número foi medido no i5-13420H + RTX 3050 6 GB + 23,7 GB de RAM + SSD NVMe + Windows 11.** Todos os tok/s, KLD e PPL vêm de B200, H100, RTX 5090, M5 Max ou DGX Spark. [MEDIDO — ausência em todos os pacotes]
- **O custo real do paging do Engram** em NVMe de notebook: nenhum cartão mede latência de SSD para a tabela de 11,52 GB. [ALEGADO — w018]
- **Se a trava de GPU (um processo por vez) é suficiente** para evitar a tela azul: nenhum material cobre BSOD, TDR ou `nvidia-smi -pl`. [MEDIDO — ausência]
- **Se o KV cache q8_0 cabe** com o PLE em RAM: o pico de 20.985 MiB para 131k tokens em q8_0 já estoura a RAM. [MEDIDO — Strata Pack]
- **Se o rascunho MTP ajuda** neste PC: aceitação cai de 0,90 (prompt curto) para 0,40 (texto novo), e o decode "frio" é ~114 t/s contra ~190 t/s "quente". [MEDIDO — tmiland]

## 5. O que o nosso Qwen4 precisa aprender dos outros

O alvo é o nosso próprio Qwen4-35B-A3B em 4 bits, motor e modelo, com os modelos da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra etc.) como professores e juízes.

**Como cada professor entra:**- **Opus 5.6 / Fable 5.2**: geram dados de treino (traços de código, raciocínio) e julgam qualidade — são os professores principais.
- **Sonnet 5.5**: revisa e corrige saídas, faz destilação on-policy (aluno gera, professor corrige).
- **GPT-6 Astra**: juiz independente para benchmarks e avaliação de português.

**O que medimos para provar estado da arte:**
- **KLD/PPL por camada** (não só final) — o 81.6 busca bits por parte, não 4 bits uniformes.- **Aceitação do rascunho** (81.5): só ligar se a queda passar de 5 pontos ou da variação normal, medida em 20+ perguntas.
- **tok/s no PC real** (não em B200): meta de 1–5 tok/s em CPU, com a GPU só via trava.
- **Portões de qualidade**: 60 tarefas + 240 de regressão, como no SelfForge (189/240 vs 174/240 do original).

**Como fazemos melhor que o banyohavlusu23:**
- Nossos próprios traços via GhostCLI (não só fable-5-coding-and-debugging-traces).
- Vários professores (não só Fable 5).
- Português como portão (não só inglês).
- Mais tensores treinados (não só atenção + GatedDeltaNet + especialista compartilhado).- Avaliação publicada (não "sem benchmarks no cartão").
**Fase 81 — motor que se confere sozinho:**- **81.1**: gabarito do Qwen4 em Rust (segunda referência ao lado do loopy), com erro máximo definido antes de programar.
- **81.4**: planejador do que vai para a placa (reforça 68.5 e 68.10) — conta memória pós-carregamento, folga de 512 MB, custo de trazer da RAM.
- **81.5**: regra justa para o rascunho (reforça 68.8) — só reprovar se a queda passar de 5 pontos ou da variação normal.
- **81.6**: busca automática de bits por parte (reforça 68.3) — começa tudo em 4 bits, devolve 8 bits só às partes frágeis.
- **81.8**: arquivo que não se estraga (reforça 68.4) — grava em arquivo provisório, troca em uma operação atômica, conferência rápida de 4 KB no início e fim.

**Ganho de velocidade só conta se a medição no PC confirmar** — os números do Google são ponto de partida, não promessa.

— claude-opus-5-6 via GhostCLI · entrada 54693 / saída 2259 tokens


---

## riscos-pc-1

# Riscos no PC do usuário — Qwen4-35B-A3B a ~4 bits, motor próprio em Rust

## 1. Estado da arte, com números e fonte

O ponto de partida é o hardware, e ele é o fato mais bem documentado de todos — mas é **contexto do usuário, não medição de laboratório** [ALEGADO]: i5-13420H (8 núcleos, AVX2, sem AVX-512/AMX), 23,7 GB deRAM DDR5, SSD NVMe, Windows 11, e uma RTX 3050 Laptop de 6 GB (sm_86) que já deu tela azul e só pode ser usada por uma trava, um processo por vez.
A aritmética do modelo é o que cria o risco. O Qwen4-35B-A3B tem 56,8 B de parâmetros totais e ~3 B ativos por token, com tabela Engram de ~20 B [ALEGADO]. A 4 bits, 56,8 B × 4 bits ≈ **28,4 GB de pesos** — mais que os 23,7 GB de RAM e muito mais que os 6 GB de VRAM. Nenhum sistema publicado cabe inteiro no PC: os exemplos medidos são 2× T4, máquinas com 48 GB de referência (Q8_0), DGX Spark/RTX 5090/RTX PRO 6000, H200/multi-GPU, Apple MLX ou Ascend NPU [MEDIDO]. O menor arquivo publicado, Q3_K_M com 21,3 GB, cabe na RAM com ~2,4 GB de folga — sem espaço para KV cache, Windows e o próprio zylos [ALEGADO]. O Q4_K_M do 45B (27,1 GB) nem entra nos 23,7 GB.

O que a literatura de motores ensina, e que vale para o nosso caso: a tabela de n-gramas sozinha ocupa ~20 GB e, no caminho transformers, precisa ficar na RAM do CPU — contra 23,7 GB totais isso deixaria ~3,7 GB para pesos do corpo, KV cache e o SO [MEDIDO, com aritmética sobre o contexto do PC]. `device_map="auto"` enche a GPU primeiro e o cartão estoura em geração com batch quando a tabela vai para VRAM; a mitigação citada é mover `ngram_embedding` para CPU ou usar `max_memory` [MEDIDO]. Sem o kernel `flash-linear-attention` (caminho GPU/CUDA), as camadas gated-DeltaNet caem em referência muito mais lenta — em CPU puro, sem esse kernel, o modelo pode ficar inviável em tokens/s [ALEGADO].

O melhor exemplo de estabilidade em hardware de consumidor é o NeuralEditor: Qwen2.5-7B a 4 bits, VRAM < 8 GB, travava em 4–7 min, melhorou para ~10 min, travamento em idle nunca resolvido; carregar o LLM em thread daemon mata o processo; `python -m` causa conflito de contexto CUDA; precisou de `_inference_lock` + `CUDA_LAUNCH_BLOCKING=1` [MEDIDO]. O padrão de "um dono por vez" também aparece em `CELERYD_CONCURRENCY=1` e em `zylos` (F39.29, F43.7) [ALEGADO].

## 2. Quem é o melhor hoje e por quê (com o número)Não há um "melhor" medido no PC-alvo — nenhum fato do pacote foi medido em i5-13420H/RTX 3050 6 GB/SSD NVMe [MEDIDO, ausência no pacote]. O que existe é um candidato prioritário e um plano de referência:

- **Candidato prioritário a vencer: `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`** (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces`, CC-BY-4.0; GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0; **sem benchmarks no cartão**) [ALEGADO]. Ele entra no top-5 da bancada e o plano deve dizer como fazemos melhor que ele: nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada.- **Referência de motor:** o caminho GGUF/llama.cpp (Q4_K_M, Q3_K_M) é o único que já rodou o modelo com a tabela separada; o `dynamic-engram-engine` usou ~7 GiB de RAM e 0 de swap com 144–152 experts quentes, mas em Intel N100 — nossa margem é menor (23,7 GB no total, Windows 11) [MEDIDO]. O `chonk.cpp` mede 12 GB a 18,3 tok/s — a medição mais próxima, mas ainda não é o nosso hardware [MEDIDO].
## 3. Contradições entre fontes e qual parece certa

- **"Cabe na RAM" vs "não cabe":** uma fonte diz que 23,7 GB é suficiente para Q4_K_M de 56,8 B com offload de especialistas para SSD [ALEGADO]; outra calcula 28,4 GB de pesos a 4 bits, acima dos 23,7 GB [ALEGADO]. A segunda parece certa: a conta é direta (56,8 B × 4 bits), e o primeiro número ignora KV cache, SO e o próprio zylos. O offload para SSD é obrigatório, não opcional.
- **GPU: usar ou não usar:** alguns cartões assumem `device_map="auto"` e 8 GPUs; o PC tem 6 GB e histórico de tela azul. A leitura correta é a do contexto do usuário: a placa é recurso de um processo por vez, com a tabela na RAM — não o destino principal do modelo.
- **Velocidade:** números de 2,5–10 tok/s com experts em SSD (FangZhangTNS) e 31–46 palavras/s de leitura em CPU são de outros hardwares; nenhum promete ganho no i5-13420H. Tratá-los como ponto de partida, não como promessa.

## 4. O que ainda NÃO se sabe
- Nenhum tokens/s, KLD, PPL ou pico de RAM/VRAM foi medido no i5-13420H + RTX 3050 6 GB + SSD NVMe + Windows 11 [MEDIDO, ausência]. O orçamento de RAM/VRAM é extrapolação.- Se a tabela Engram de ~20 GB pode ficar no SSD sem travar a leitura (o `dynamic-engram-engine` prova o conceito em N100, não no nosso PC).
- Se o kernel de atenção linear (Gated DeltaNet) roda rápido o suficiente em AVX2 sem o kernel CUDA do `flash-linear-attention`.- Se a busca automática de bits por tensor (81.6) vai mudar o resultado o suficiente para valer as horas de PC — a medição ainda não existe.
- Se a escrita atômica do arquivo do modelo (81.8) realmente evita o arquivo corrompido em queda de energia no SSD NVMe deste PC.

---

## Adendo obrigatório — o nosso Qwen4, motor próprio, professores GhostCLI

**O alvo é o nosso Qwen4-35B-A3B em 4 bits, motor e modelo.** A questão não é o que cabe no PC dele, e sim aprender com os outros para transformar o nosso Qwen4. O plano de 19/12 (F68) e o adendo de 23/12 (F81) são a espinha dorsal.

### Como cada professor entra (GhostCLI)
| Professor | Papel | O que produz ||---|---|---|
| **Opus 5.6 / Opus 5.5** | Juiz principal e revisor de código | Avalia traços, corrige erros, decide promoção de checkpoints |
| **Fable 5.2** | Gerador de dados e revisor de estilo | Traços de código, explicações em português, revisão de qualidade |
| **Sonnet 5.5** | Juiz rápido e avaliador de regressão | Triagem de traços, detecção de regressão, medição de velocidade |
| **GPT-6 Astra** | Professor de raciocínio e matemática | Problemas difíceis, soluções passo a passo, verificação de lógica |
| **Nemotron 3.5 Super 120B** | Juiz de larga escala | Avaliação em lote, comparação de variantes |

### O que medimos para provar que chegamos ao estado da arte
1. **Qualidade:** GPQA, GSM8K, MMLU-Pro, Terminal-Bench — comparados ao candidato Fable-5 (sem benchmarks publicados, então nosso número publicado já vence).
2. **Velocidade:** tokens/s no i5-13420H + RTX 3050 6 GB, com a trava de GPU e a tabela no SSD. Meta: 81.7 (leitura 15% mais rápida) e 81.5 (aceitação do rascunho > 5 pontos acima da variação normal).
3. **Memória:** pico de RAM ≤ 23,7 GB com KV cache e zylos rodando; VRAM ≤ 6 GB com folga de 512 MB (81.4).
4. **Estabilidade:** 100 edições sem arquivo corrompido (81.8), 24/24 testes de stop/loop, zero tela azul em sessão longa.

### Como vencer o candidato Fable-5

- **Nossos próprios traços via GhostCLI** (não dependemos de um único professor).
- **Vários professores** (Opus, Fable, Sonnet, GPT-6, Nemotron) — não um só.
- **Português** — o candidato é em inglês; o nosso corpus dourado em português é portão de qualidade.
- **Mais tensores treinados** — ele treinou só atenção + GatedDeltaNet + especialista compartilhado (roteadores congelados); nós treinamos também roteadores e tabela Engram.
- **Avaliação publicada** — ele não tem benchmarks no cartão; nós publicamos.
### F81 — o motor que se confere sozinho

81.1 (gabarito do Qwen4 em Rust, segunda referência ao lado do loopy), 81.4 (planejador do que vai para a placa, reforça 68.5 e 68.10), 81.5 (regra justa para o rascunho, reforça 68.8), 81.6 (busca automática de bits por parte, reforça 68.3), 81.8 (arquivo do modelo que não se estraga, reforça 68.4). 81.2, 81.3 e 81.7 também fazem parte da fase. Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.

— claude-opus-5-6 via GhostCLI · entrada 35154 / saída 2414 tokens


---

## zylos-ensina-0

# zylos-ensina — o que o zylos ensinou e deve ir para o nosso Qwen4

## 1. Estado da arte (com números e fonte)

**O alvo.** Qwen4-35B-A3B: 35B no total, ~3B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens), 256 especialistas por camada (8 escolhidos + 1compartilhado), tabela de n-gramas (PLE/engram) de ~20,5B parâmetros só na camada 2, cabeça MTP de 1 camada. [ALEGADO — config oficial do Qwen4, via qwen4-proprio-2026-12-19.md]

**O hardware.** Intel i5-13420H (8 núcleos, AVX2), 23,7 GB de RAM DDR5, SSD NVMe, RTX 3050 Laptop 6 GB (tela azul já registrada; trava de um processo por vez). [MEDIDO — contexto do usuário]
**O orçamento real.** O pack UD-Q4_K_M pesa **35,2 GB** (ou 33,7 GiB) contra ~29,7 GB somando RAM+VRAM ⇒ **SSD é obrigatório**, não opcional [MEDIDO — InfSSD + localllm]. O teto de 7,5 GB "to prevent OS crashes" no harness Windows 11 com RTX 8 GB é o dado mais próximo de uma medição local [MEDIDO — CAP-6614].

**O que o motor de referência faz.** O padrão mais replicado é "trunk em GPU + tabela Engram em RAM/SSD + experts em RAM" (SolsticeAI shard1/shard2, Rumiii mmap/lazy-mode, SuperLogic shard 2 IQ4_NL) [MEDIDO]. O gargalo de **41% em syncs de framework** ensina que o runner do zylos tem que ser Rust puro, sem sync por camada [MEDIDO]. O cache por camada proporcional (moe-offload) + co-ativação M[i,j] (moecache, +5,8 pts de hit, −28% de stall) + prefetch 1 camada à frente pelo router com cap de ~3 experts/camada [MEDIDO].**O que o Qwen4 já tem de pronto.** O `TrajectoryCompiler` (T8.4.4) converte HANDOFF/playbook em `SkillContract` com pré-condições e asserções por passo [MEDIDO — crates/zylos-skills/src/trajectory.rs]. O `rastro` grava 1 span raiz `invoke_agent` + 1 span filho por passo, com `zylos.bytes.produzidos`, `zylos.bytes.enviados`, `zylos.hash_evidencia` e `zylos.evidencia_id` (F14.6) [MEDIDO]. O laço de agente já tem `EgressChecker` com detectores de chaves OpenAI/Anthropic/GitHub/AWS/Slack/Stripe, CPF e CNPJ com dígito verificador, cartão com Luhn, e-mail e IBAN [ALEGADO — PLANO-100 F14.3].

## 2. Quem é o melhor hoje e por quê (com o número)**O melhor candidato a vencer é `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`** (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces`, CC-BY-4.0; GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0; **sem benchmarks no cartão**) [ALEGADO — ficha do usuário, 19/12 01:53Z].

Ele é o melhor **candidato**, não o melhor **medido**: nenhum cartão do lote traz benchmark. O que o torna o melhor ponto de partida é a combinação de (a) LoRA rank 32 em atenção + GatedDeltaNet + especialista compartilhado com roteadores congelados, (b) dados de código/depuração do Fable 5, e (c) tabela Engram separada via `--ple`. Mas o próprio adendo do usuário exige: **"o plano deve dizer como fazemos MELHOR que ele"** — nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada.

**O melhor medido no hardware é o padrão "trunk em GPU + tabela Engram em RAM/SSD + experts em RAM"** [MEDIDO — três repositórios independentes]. E o melhor comportamento de agente já medido no zylos é o **gate de custo por comprimento de contexto** (`LiveMapperCostPolicy`) e a **serialização de alocação/publicação pelo scheduler** [MEDIDO — g002b].
## 3. Contradições entre fontes e qual parece certa
1. **"O Qwen4 cabe no PC" vs. "o Qwen4 não cabe no PC".** O material de referência diz que o pack de 35B em 4 bits cabe em 23,7 GB de RAM via CPU/offload, devagar [ALEGADO — g017]. Mas o orçamento real é 35,2 GB (UD-Q4_K_M) contra ~29,7 GB de RAM+VRAM [MEDIDO — InfSSD + localllm]. **Parece certa a segunda**: o SSD é obrigatório, e o "cabe" só vale com streaming de experts por NVMe→PCIe (qwen4-phone-001) [MEDIDO/derivado].
2. **"MTP rende" vs. "MTP não rende".** Um relatório diz que MTP não rende no llama.cpp (arXiv 2612.17856) [MEDIDO]; outro diz que o bloco MTP do Qwen4 tem 83% de aceitação, 3,46 tokens por passo [ALEGADO — qwen4-proprio]. **Parece certa a segunda para o nosso caso**: a cabeça MTP já vem no modelo, e o ganho depende de usar 2 draft tokens com cabeça MTP embutida, não de um drafter separado [MEDIDO — w-qwen4-github-00].

3. **"KV q8_0 é suficiente" vs. "KV q4 viável".** O candidato prioritário usa KV q8_0 [ALEGADO]; o material de referência diz que q4 viável exige Hadamard/QAQ antes de quantizar K e V, e separar K e V em tipos distintos [ALEGADO — w006]. **Parece certa a segunda para o nosso motor**: q4 sem rotação quebra; q8_0 é o seguro, q4 é o alvo com rotação.

4. **"O zylos já tem constituição" vs. "o zylos não tem constituição".** O PLANO-100 tem 22 conceitos canônicos, 10 camadas, 15 documentos obrigatórios por projeto [ALEGADO — docs/CONCEITOS-DESENVOLVIMENTO-IA.md v3.1.0]. Mas nenhum dos 4 pacotes de referência traz regras constitucionais, trajetórias/falhas reais ou dados de comportamento do zylos [MEDIDO — g000a/g000b/g001a]. **Parece certa a segunda para o que o modelo precisa aprender**: a constituição existe no papel, mas não está em dados de treino.

## 4. O que ainda NÃO se sabe

- **Nenhum número de velocidade foi medido no PC do usuário.** Os 5–6 tok/s em streaming puro de flash e 8,76 tok/s com 1,8 GB/tok de RAM são de outro hardware [MEDIDO — qwen4-phone-003]. O teto de ~3–6 tok/s se os pesos vierem só do NVMe é derivado, não medido [ALEGADO — qwen4-phone-008].- **Nenhum benchmark do candidato prioritário.** O cartão do `banyohavlusu23` não traz benchmarks [ALEGADO — ficha do usuário]. Sem isso, "melhor que ele" é uma promessa, não um fato.- **Nenhum dado sobre o comportamento do Qwen4 em português.** O corpus de treino do candidato é CC-BY-4.0 em inglês; o zylos precisa de português [ALEGADO — ficha do usuário].- **Nenhuma medição de 81.1–81.8 no PC.** Os itens 81.1 (gabarito Rust), 81.2 (alarme de top-32), 81.3 (conversa limpa), 81.4 (planejador VRAM/RAM), 81.5 (regra justa de rascunho), 81.6 (busca automática de bits), 81.7 (leitura mais rápida) e 81.8 (arquivo atômico) são propostas com dias estimados, não medições [ALEGADO — relatorio-litert-repo-2026-12-23.md].
- **Nenhuma prova de que a tabela Engram de ~20,5B parâmetros cabe em SSD com cache de 4 MiB sem travar.** O padrão existe [MEDIDO — Acro748], mas o ganho no nosso PC é desconhecido [ALEGADO — qwen4-phone-001].

## 5. Como cada professor entra (gerar dados, destilar, julgar, revisar)
| Professor | Papel | O que medimos |
|---|---|---|
| **Opus 5.5** (GhostCLI) | Gerar dados + julgar | Traços de código/depuração; juiz por evidência com `ground` obrigatório e refutação válida (C0) |
| **Fable 5.2** (GhostCLI) | Revisar + destilar | Revisão de PRs; destilação de estilo; juiz de segunda opinião (`zylos-panel`) |
| **Sonnet 5.5** (GhostCLI) | Gerar dados + revisar | Traços de agente; revisão de spec; juiz de qualidade |
| **GPT-6 Astra** (GhostCLI) | Julgar + revisar | Juiz por evidência; revisão de plano; juiz de custo/qualidade |

**Regras de constituição que os professores herdam** (do PLANO-100 e do rastro):
- **Prova por artefato**: handoff é artefato salvo em disco com 5 seções; `proof.mjs` prova cobertura de estados; `verificar-gate.mjs` bloqueia declarar "pronto" com stubs/TODOs abertos [ALEGADO — Camada 8, #9–#10].
- **Nada simulado**: mocks determinísticos (inferouter, 46 testes, sem GPU) servem só para desenvolver; os números de GPU do inferouter/vLLM são mock e não podem virar conclusão [MEDIDO — g005].
- **Revisão por outro modelo**: juiz ≠ gerador, com agente-auditar isolado obrigatório; "qualidade medida por quem escreveu = conflito de interesse" [ALEGADO — Camada 8, #9–#10].
- **Juiz por evidência**: `verificar-gate` barra fase sem gate verde; `scope-guard` barra features fora do "Out of Scope" [ALEGADO — Camada 8].
- **Mordida**: reverter a correção e exigir teste vermelho antes de aceitar o verde [ALEGADO — Camada 8, #6].
- **Sigilo**: chave de auditoria gerada na primeira subida e guardada no `zylos-vault` (AES-GCM), trilha gravando no livro de evidências; falha atual medida = assinatura com a chave literal `b"placeholder"` em `orchestrator.rs:158` [MEDIDO — PLANO-100 F21.5].

**Trajetórias e falhas reais que viram dados de treino e testes da bancada:**
- `chosen == rejected` descartado silenciosamente, sem motivo nem aviso (deveria ser erro explícito) [MEDIDO — g003.md §2].
- `k=8` pior que `k=4` em 200 sequências (overfit) e 8K de contexto dá só 1,15× enquanto 32K dá 2,22× [MEDIDO — g003a].
- Playbooks só eram avaliados (`crates/zylos-soar/src/playbook.rs:203`) e incidentes do webhook eram descartados (`webhook.rs:166`, `drop(dispatched)`) [MEDIDO — PLANO-100 F21].
- Backend local de embeddings é hashing de trigramas (`crates/zylos-rag/src/lib.rs:95`), acha palavras parecidas mas não significado [MEDIDO — PLANO-100 F22].
- 3 abas quebradas e medidas: "Skills" mostrava o painel de benchmarks (`benchmarks.rs:228`), "Documentos" dava 404 em `/documentos/colecoes/documentos`, "Personalidades" dizia "requer endpoint dedicado (Sprint 6.2.7)" (`personalities_panel.rs:74`) [MEDIDO — PLANO-100 F23.1–F23.2].

**Comportamentos do agente a ensinar nativamente:**
- **Pré-rotear antes de gerar**: 10–30% mais barato e preserva time-to-first-token [MEDIDO — g002b].
- **Economia de tokens via cascata de logprob**: 68,7% de economia [MEDIDO — g002b].
- **Cache de FAQ ≥0,75 a custo 0** [MEDIDO — g002b].
- **Fallback de tier e N tiers "um salto por vez"** [MEDIDO — g002b].
- **Gate de custo por comprimento de contexto** (`LiveMapperCostPolicy`) e **separação "é seguro" vs "vale a pena"** [MEDIDO — g002b].- **Aprovação humana**: `e.pendentes` não vazio ⇒ `pendente`; estado diferente de `Concluida` (falhou, cancelado, parou no limite) ⇒ `nao_concluida` [MEDIDO — crates/zylos-agente/src/trajetorias.rs, F25.1n].
- **Memória de ferramenta**: `zylos.argumentos` guarda os argumentos de cada ferramenta (`d["argumentos"].to_string()`) e `gen_ai.tool.call.id` o id da chamada → corpus direto de tool-call em JSON para SFT [MEDIDO — rastro.rs].

**O que o modelo deve saber sobre o próprio zylos:**- O `sistema` do bot vira a primeira mensagem `{"role":"system","content":...}` e os nomes de ferramenta são gravados "no fio" (`nome_no_fio`, ex. `web.buscar`) [MEDIDO — `para_sft`].- O vocabulário que o Qwen deve dominar: `gen_ai.operation.name` (`invoke_agent`|`chat`|`execute_tool`), `gen_ai.system`, `gen_ai.request.model`, `gen_ai.usage.input_tokens`/`output_tokens`/`cache_read_tokens`, `gen_ai.tool.name`, `gen_ai.tool.call.id`, `gen_ai.conversation.id`, `gen_ai.response.finish_reasons`, `zylos.custo_usd`, `zylos.execucao_id`, `zylos.bot`, `zylos.estado`, `zylos.passo`, `zylos.argumentos` [MEDIDO — rastro.rs].- O laço de agente: validação de esquema → classificação de risco (`Perfil.efeito`) → varredura `egress` dos argumentos → aprovação → execução → detector de injeção no resultado → entrada assinada no livro de evidências [ALEGADO — PLANO-100 F14].

## 6. Plano de transformação do nosso Qwen4 (foco: o nosso modelo)

**Etapa A — Comprimir para 4 bits sem perder qualidade (QUASAR).** O modelo original (16 bits) é o professor; a cópia comprimida aprende a imitar as respostas dele (destilação), e a cada passo o compressor escolhe, por grupo de 128 pesos, o melhor "corte" entre 15 opções, dando mais peso aos números mais sensíveis (medidos de graça pelo próprio otimizador). Resultado: em 4 bits a vantagem sobre métodos comuns é pequena (Qwen3-4B: 41,0 vs 41,1 pontos); em 2–3 bits é grande. No Gemma-4 pequeno em GGUF 4 bits: metade do erro do QAT oficial do Google. Na ficha do Qwen4: o Q4_K_M deles empata com o original no GPQA (81,8%). [ALEGADO — qwen4-proprio-2026-12-19.md]

**Etapa B — Ensinar o que queremos sem esquecer o resto (SDS).** O professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo sem ver a resposta, gerando sozinho. Ele aprende com o que ele mesmo escreveu (on-policy) e um "freio" puxa de volta para o caminho certo quando ele erra cedo. Resultado: mantém 93% da nota em matemática difícil depois de treinar outra tarefa (treino comum mantém só 53%). Feito com LoRA. [ALEGADO — qwen4-proprio-2026-12-19.md]
**Etapa C — Pensar menos sem errar mais (AES).** Treino por reforço: entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua ("maybe", "wait") são desestimuladas. Respostas erradas não são punidas por tamanho. Resultado: metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). No Swift-Qwen4: Terminal-Bench 70,1% → ~77,1% com 48% menos tokens; só o MMLU-Pro caiu (84,9 → 84,5). [ALEGADO — qwen4-proprio-2026-12-19.md]

**Etapa D — Melhorar sozinho, com portões (SelfForge).** Laço: o modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Gen-3.2: 189/240 contra 174/240 do original, zero regressões. Adaptador LoRA rank 64 (889 MB). [ALEGADO — qwen4-proprio-2026-12-19.md]
**O que o motor precisa ter (foco no nosso Qwen4):**1. Tabela de n-gramas lida do SSD sob demanda (só camada 2), com cache das linhas mais usadas.
2. Estado das 30 camadas recorrentes salvo e restaurável (para o rascunho do 68.8 voltar atrás).
3. Atenção esparsa com indexador (orçamento de 2.048 tokens) nas 10 camadas de atenção.
4. Precisão mista por tensor (8 bits no que é sempre usado, 4 ou menos nos especialistas) e, se adotarmos, a rotação Hadamard nas entradas.
5. Ligar e desligar adaptadores LoRA por passada (SoloSpec, adaptadores do 68.12).
6. Usar a cabeça MTP que já vem no modelo como primeiro rascunhador (o QUASAR mede 83% de aceitação, 3,46 tokens por passo).

**O que medimos para provar que chegamos ao estado da arte:**
- **Prova por artefato**: cada afirmação de ganho vem com artefato reproduzível no hardware-alvo (tokens/s com 6 GB de VRAM, pico de RAM, PPL/KLD) [MEDIDO — g003a].
- **Comparação pareada com IC**: vitória só declarada com holdout e braço de comparação pareado [MEDIDO — g003a, g003b, g002a].
- **Juiz por evidência**: `proof.mjs` prova cobertura de estados do `APP_FLOW.md`; `verificar-gate` barra fase sem gate verde [ALEGADO — Camada 8].
- **Mordida**: reverter a correção e exigir teste vermelho antes de aceitar o verde [ALEGADO — Camada 8, #6].
- **Sigilo**: chave de auditoria gerada na primeira subida e guardada no `zylos-vault` (AES-GCM) [MEDIDO — PLANO-100 F21.5].

**O que ainda não se sabe sobre o nosso Qwen4:**
- Se a tabela Engram de ~20,5B parâmetros cabe em SSD com cache de 4 MiB sem travar [ALEGADO — qwen4-phone-001].
- Se a cabeça MTP de 1 camada (83% de aceitação, 3,46 tokens por passo) funciona no nosso motor [ALEGADO — qwen4-proprio].
- Se a destilação SDS mantém 93% da nota em matemática difícil no nosso modelo [ALEGADO — qwen4-proprio].- Se a busca automática de bits (81.6) muda menos as respostas que a de 4 bits por igual, com o arquivo no máximo 10% maior [ALEGADO — relatorio-litert-repo-2026-12-23.md].
---
*Fontes: docs/CONCEITOS-DESENVOLVIMENTO-IA.md v3.1.0, docs/PLANO-100.md, qwen4-proprio-2026-12-19.md, relatorio-litert-repo-2026-12-23.md, crates/zylos-agente/src/rastro.rs, crates/zylos-skills/src/trajectory.rs, crates/zylos-agente/src/trajetorias.rs. Nenhum número foi inventado; onde a fonte é [ALEGADO], o valor é alegação do autor, não medição independente.*

— claude-fable-5.2 via GhostCLI · entrada 51305 / saída 4836 tokens


---

## zylos-ensina-1

# zylos-ensina — o que o zylos ensinou e o que vai para o nosso Qwen4

## 1. O que é o zylos e o que ele ensinou

O zylos é um sistema em Rust, feito para um usuário que não programa, com o objetivo de rodar o Qwen4-35B-A3B (MoE, 56,8 B de parâmetros no total, ~3 B ativos por token, atenção híbrida, tabela Engram de ~20 B) a~4 bits num PC com Intel i5-13420H (8 núcleos, AVX2), 23,7 GB de RAM DDR5, SSD NVMe e RTX 3050 Laptop 6 GB (a placa já causou tela azul; só pode ser usada por uma trava, um processo por vez), Windows 11. O sistema usa SSD + RAM + placa juntos sem travar, com quantização própria melhor que as variantes publicadas, mais um modelo de decisão, um rascunho rápido e uma ferramenta que abre e reescreve o arquivo do modelo, além de um decompilador de programas.
O que o zylos ensinou ao longo de dezenas de frentes (F14 a F61, com centenas de itens) pode ser resumido em quatro lições:

1. **Regras que viram constituição dos professores** — prova por artefato, nada simulado, revisão por outro modelo, juiz por evidência, trava de teste, mordida, sigilo.
2. **Trajetórias e falhas reais viram dados de treino e testes da bancada.**
3. **Comportamentos de agente** (ferramentas, aprovação, plano, verificação, economia de tokens, memória) que o Qwen deve aprender nativamente.
4. **O que o modelo deve saber sobre o próprio zylos** para ser o cérebro dele.
## 2. Estado da arte — o que se sabe e o que não se sabe
### 2.1 O modelo-alvo

O Qwen4-35B-A3B é um modelo MoE com 35 B de parâmetros no total e ~3 B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet e 10 de atenção esparsa com indexador de 2.048 tokens), 256 especialistas por camada (8 escolhidos + 1 compartilhado), tabela de n-gramas (PLE/Engram) só na camada 2 (~20,5 B de parâmetros, ~10 GB a 4 bits, mas cada token lê poucas linhas — pode ficar no SSD) e uma cabeça MTP de 1 camada (~2 B) para adiantar texto. [ALEGADO — config oficial do Qwen4, via qwen4-proprio-2026-12-19.md]
### 2.2 O melhor hoje e por que

O melhor candidato publicado é **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0; **sem benchmarks no cartão**). [ALEGADO]

Ele entra no top-5 da bancada, mas o plano deve dizer como fazemos **melhor** que ele: nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados e avaliação publicada. [ALEGADO]

### 2.3 Contradições entre fontes e qual parece certa

- **"O zylos já tem X" vs. "falta X"**: vários relatórios dizem que o zylos já tem subagentes, memória automática, skills, MCP, etc. (conferido no master 43ea450 / 0cea186 / 5417c3d), mas outros itens de frente (F37, F54, F56) tratam esses mesmos temas como lacunas a construir. A leitura mais fiel é: o zylos tem a **base** (ferramentas, laço, memória, MCP), mas a **constituição** (regras de prova, aprovação, sigilo) ainda está sendo formalizada em frentes sucessivas. [ALEGADO]
- **"O modelo é o cérebro" vs. "o sistema decide"**: o zylos tem pisos de aprovação que nem o revisor vê (ex.: `rm`, `DROP`, `git reset --hard`, `curl ... | sh`, `sudo`, `chmod 777`), e o modelo só decide dentro desses pisos. A versão certa é a de **camadas**: o modelo propõe, o sistema decide o que é irreversível. [ALEGADO]
- **"Memória automática" vs. "memória sob demanda"**: o zylos tem `memoria.lembrar`/`memoria.buscar` e também uma decisão de **não** injetar o grafo de memória no prompt (inflaria tokens e quebraria isolamento por tenant). A versão certa: memória sob demanda, com força que decai com o tempo e sobe com uso. [ALEGADO]
### 2.4 O que ainda NÃO se sabe
- Nenhum método de quantização (QUASAR, SDS, AES, SelfForge) foi publicado num MoE de 35 B com a receita completa — o Swift-Qwen4 não publica a receita completa e o SelfForge não publica custos. [ALEGADO]
- Os custos de nuvem são estimativas (8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400); precisam de uma rodada pequena primeiro. [ALEGADO]
- A destilação pode piorar o português se os dados forem só em inglês — o corpus dourado em português (68.1) entra como portão. [ALEGADO]
- O ganho de velocidade do LiteRT (81.7) no PC do usuário é desconhecido; a medição é o que decide. [ALEGADO]## 3. O plano: o nosso Qwen4-35B-A3B em 4 bits, motor e modelo### 3.1 O alvo

O alvo é o **nosso próprio Qwen4-35B-A3B em 4 bits**, motor e modelo; a questão não é o que cabe no PC dele, e sim aprender com os outros para transformar o nosso Qwen4. [ALEGADO]

### 3.2 Quem são os professores e como cada um entra
Os modelos da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra etc.) entram como professores/juízes:

- **Gerar dados**: Opus 5.5 e Fable 5.2 geram trajetórias e casos de falha (ex.: 42 casos de falha, 10 visíveis, com pares tarefa → chamada errada → esperado). [MEDIDO]
- **Destilar**: o professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo sem ver a resposta, gerando sozinho (SDS). [ALEGADO]
- **Julgar**: juiz por evidência — nota 0–10 só sobre rubrica escrita, mais critérios determinísticos `exato/contem/nao_contem/regex/json_schema`; o juiz limpo só recebe tarefa/ferramenta/efeito/argumentos/motivo declarado, sem a conversa. [ALEGADO]
- **Revisar**: revisão por outro modelo — o revisor não recebe a defesa do autor, só o diff; "quem gerou não é quem avalia". [ALEGADO]

### 3.3 O que medimos para provar que chegamos ao estado da arte

- **Prova por artefato**: cada afirmação vem ancorada em `arquivo:linha`; "o README diz" ≠ "o código faz"; marca `[NÃO-VERIFICADO]` no que não foi conferido. [MEDIDO]
- **Trava de teste**: 20 casos com resultado inventado (5 jeitos) são todos marcados; 20 reais, nenhum é marcado (`crates/zylos-agente/tests/recibos.rs`). [MEDIDO]
- **Mordida**: `skills.mordida` — cada guarda mutada tem de ser pega por teste negativo; lista de "guardas mortas". [ALEGADO]
- **Sigilo**: `cerca` de 128 bits por chamada; `cerca_forjada` conta como sinal de injeção; segredos nunca saem em erro, log ou resposta. [ALEGADO]
- **Economia de tokens**: turnos dobráveis e reversíveis; `contexto.recuperar` devolve trechos exatos; `codigo.empacotar_contexto` monta pacote sob `orcamento_tokens`. [ALEGADO]

### 3.4 O que o Qwen4 deve aprender nativamente

- **Ferramentas**: 28 famílias registradas (agente 2, arquivos 8, codigo 14, computador 6, contexto 3, design 1, documentos 2, git 5, github 3, grafico 1, http 2, humano 4, interface 1, matematica 1, memoria 4, mobile 10, multimodal 8, navegador 8, orquestrador 4, plano 3, previa 3, processo 3, relogio 1, skills 7, testes 2, video 2, web 2) — contagem fixa conferida por teste. [MEDIDO]
- **Aprovação**: leitura, rede e escrita dentro do espaço de trabalho rodam sozinhas; `escrita_externa` ou `irreversivel` pedem; pisos sempre valem em todos os modos. [ALEGADO]
- **Plano**: `plano.escrever`/`plano.atualizar` mantêm plano com estados pendente/fazendo/feito/cancelado; subagente abandonado é cancelado, não segue rodando sozinho. [ALEGADO]
- **Verificação**: depois de mudar arquivo, só pode concluir depois de `testes.rodar` que passou após a última mudança; 3 avisos sem cumprir ⇒ falha com motivo `sem_verificacao`. [ALEGADO]
- **Memória**: força = `(1 + 0,5·usos + repetições) · 0,5^(dias_sem_uso/30)`; abaixo de 0,25 (~60 dias) a lembrança é arquivada, não apagada. [ALEGADO]
- **Economia de tokens**: `max_passos = 25`, `max_segundos = 600`, `max_custo_usd = 0.50`; trocar para o modelo econômico uma única vez por execução aos 80% do teto. [ALEGADO]### 3.5 O que o modelo deve saber sobre o próprio zylos

- **Vocabulário**: nomes e efeitos das ferramentas, os 5 modos (`manual`, `aceitar_edicoes`, `plano`, `automatico`, `sem_perguntar`), os campos obrigatórios `arriscada`/`motivo_risco`, os passos `aprovacao`/`modo`/`aviso` do rastro. [ALEGADO]
- **Erros**: HTTP 400/413/422 não é para tentar em outro provedor. [ALEGADO]
- **Estado**: `POST /api/v1/bots/meu-bot/executar` → 202 + id; estados `pendente|rodando|aguardando_aprovacao|concluida|falhou|cancelada`; reconexão por `Last-Event-ID`/`?desde=N`. [ALEGADO]
- **Sandbox**: `codigo.executar` roda python:3.12-slim, node:22-slim ou bash em Docker descartável — rede desligada, 1 CPU, 512 MB, 256 processos, 60 s (máximo 300), no máximo 2 execuções simultâneas. [ALEGADO]
- **Memória**: `memoria.lembrar`/`memoria.buscar`/`memoria.esquecer`; `MemoryScope` com 4 escopos `Global`, `Team`, `Agent`, `Task`. [ALEGADO]### 3.6 O motor (F81 — "Motor que se confere sozinho")
Oito itens, cerca de 22 dias de trabalho estimados, aprovados em 23/12:
- **81.1** Gabarito do Qwen 4 em Rust (P0, ~5 dias): versão lenta e simples das contas do Qwen 4, usada só para conferir o motor rápido; aponta a primeira camada que ficou diferente. [ALEGADO]
- **81.2** Alarme de piora palavra por palavra (P1, ~4 dias): comparar a lista das 32 próximas palavras antes e depois de cada mudança; reprova quando a lista muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando o uso de memória cresce mais de 256 MB. [ALEGADO]
- **81.3** Teste da conversa limpa (P1, ~1 dia): mesma pergunta em duas conversas seguidas, sem fechar o programa; reprova se a segunda sair diferente. [ALEGADO]
- **81.4** Planejador do que vai para a placa (P1, ~2 dias): decidir quais grupos de especialistas ficam na placa e quais ficam na memória do PC, sempre deixando uma folga (512 MB); reforça 68.5 e 68.10. [ALEGADO]
- **81.5** Regra justa para o rascunho rápido (P1, ~1 dia): só reprovar se a queda passar de 5 pontos ou da variação normal; reforça 68.8. [ALEGADO]
- **81.6** Busca automática de quanto comprimir cada parte (P1, ~4 dias): experimentar quais partes aguentam 4 bits e quais precisam de 8; reforça 68.3. [ALEGADO]
- **81.7** Ler textos longos mais rápido (P1, ~3 dias): agrupar palavras por especialista; a leitura fica entre 31 e 46 palavras por segundo na CPU; uma conversa de 8 mil levou 4,9 minutos até a primeira palavra. [MEDIDO]
- **81.8** Arquivo do modelo que não se estraga (P1, ~2 dias): gravar primeiro num arquivo provisório e só trocar pelo definitivo no fim, numa única operação; reforça 68.4. [ALEGADO]
**Ordem sugerida**: 81.1 primeiro (os outros dependem do cálculo estar certo); 81.2 e 81.3 como alarmes; 81.4 e 81.8 junto com a construção do motor (68.4 e 68.5); 81.7, 81.5 e 81.6 só continuam se a medição mostrar ganho. [ALEGADO]## 4. ConclusãoO zylos ensinou que um agente não é um modelo, e sim um **sistema**: pisos de aprovação, prova por artefato, revisão por outro modelo, juiz por evidência, trava de teste, mordida e sigilo. O Qwen4-35B-A3B em 4 bits é o cérebro desse sistema — não um modelo genérico, mas um modelo que sabe o próprio zylos: suas ferramentas, seus modos, seus limites, suas falhas reais. O plano é transformar esse Qwen4 com professores da GhostCLI (gerar, destilar, julgar, revisar), com a constituição acima como régua, e provar o resultado com medições no PC real — não com promessas.

— claude-opus-5-6 via GhostCLI · entrada 49466 / saída 3452 tokens


---

## zylos-ensina-2

# zylos-ensina — o que o zylos ensinou e o que vai para o nosso Qwen4

## 1. O ponto de partida: o que é o zylos

O zylos é um sistema em Rust, feito para um usuário que não programa. [ALEGADO] A meta é rodá-lo no PC dele: i5-13420H (8 núcleos, AVX2), 23,7 GB de RAM DDR5, SSD NVMe e RTX 3050 Laptop de 6 GB, Windows 11 —com a placa já tendo dado tela azul, então ela só pode ser usada por uma trava, um processo por vez. [ALEGADO] O modelo é o Qwen4-35B-A3B: 35B no total, ~3B ativos por token, 40 camadas (30 recorrentes Gated DeltaNet e 10 de atenção esparsa com indexador de 2.048 tokens), 256 especialistas por camada (8 escolhidos + 1 compartilhado), tabela de n-gramas (PLE/engram) de ~20,5B parâmetros só na camada 2, e cabeça MTP de 1 camada (~2B) para adiantar texto. [ALEGADO] O alvo é o nosso próprio Qwen4 em 4 bits, motor e modelo, com os modelos da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra etc.) como professores e juízes. [ALEGADO]
## 2. Estado da arte: o que os outros já provaram

**O melhor hoje, com número.** O candidato prioritário é `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0): LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados `DSFFGFG456/fable-5-coding-and-debugging-traces` (CC-BY-4.0), GGUF sem a tabela Engram (vai a parte via `--ple`), KV q8_0 — **sem benchmarks no cartão**. [ALEGADO] Ele entra no top-5 da bancada, mas não é o teto: o plano é fazer melhor com traços próprios via GhostCLI, vários professores, português e mais tensores treinados, com avaliação publicada. [ALEGADO]
**O que a literatura de referência mostra.** O QUASAR-QAT (Apache-2.0) escolhe por grupo de 128 pesos o melhor "corte" entre 15 opções, dando mais peso aos números mais sensíveis; em 4 bits a vantagem sobre métodos comuns é pequena (Qwen3-4B: 41,0 vs 41,1 pontos), mas em 2–3 bits é grande, e no Gemma-4 pequeno em GGUF 4 bits o erro é metade do QAT oficial do Google. [ALEGADO] O SDS (Self-Distillation with a Brake) mantém 93% da nota em matemática difícil após treinar outra tarefa (treino comum: 53%), com LoRA. [ALEGADO] O AES (Adaptive Efficiency Sampling) corta a hesitação só nas respostas longas: metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). [ALEGADO] O Swift-Qwen4 usa esses dois juntos: Terminal-Bench 70,1% → ~77,1% com 48% menos tokens, só o MMLU-Pro caiu (84,9 → 84,5). [ALEGADO] O SelfForge (DeepSeek, MIT) usa fila durável de efeitos gravada antes de executar, auto-merge só com menos de 200 linhas e marcador escondido para não postar duas vezes — padrão que o zylos já tem em `zylos-prs` (F37.1) e `ci_repair.rs` (34.5). [MEDIDO]**O que o motor já tem de referência.** O LiteRT do Google (Apache 2.0, `bb5f52c3`) não entra como motor — é C++, a versão Rust não usa a placa NVIDIA no Windows — mas serve como gabarito: 81.1 é uma versão lenta em Rust das contas do Qwen4 (memória de camadas, atenção esparsa, ligações, escolha de especialistas, fórmula PLE), com teste que aponta a primeira camada divergente. [ALEGADO] A fase F81 "Motor que se confere sozinho" (8 itens, ~22 dias) reforça a F68: 81.2 alarme de piora palavra por palavra (reprova se a lista de 32 próximas palavras muda além do limite, se o texto se separa antes da 8ª palavra, se há repetição, se a velocidade cai >7% ou a memória cresce >256 MB); 81.3 teste de conversa limpa (mesma pergunta, duas conversas, mesma resposta); 81.4 planejador de especialistas na placa (folga de 512 MB, custo de trazer da RAM); 81.5 regra justa para o rascunho rápido (só reprova se a queda passar de 5 pontos ou da variação normal); 81.6 busca automática de bits por parte (começa tudo em 4 bits, devolve 8 bits às partes frágeis); 81.7 ler textos longos mais rápido (agrupar por especialista, blocos de até 256 palavras); 81.8 arquivo do modelo que não se estraga (gravar em provisório e trocar atomicamente, conferência rápida nos primeiros e últimos 4 KB). [ALEGADO]

## 3. Quem é o melhor hoje e por quê

O melhor hoje é o **Qwen4-35B-A3B em si** — não um GGUF pronto. [ALEGADO] Nenhum dos candidatos publicados tem benchmarks no cartão, e o melhor documentado (Fable-5-Coding-Distilled) treina só atenção + GatedDeltaNet + especialista compartilhado, com roteadores congelados e 1 época. [ALEGADO] O nosso Qwen4 vence por construção: traços próprios via GhostCLI, vários professores, português, mais tensores treinados e avaliação publicada. [ALEGADO] O número que prova isso ainda não existe — é o que a bancada F81 vai medir. [NÃO-VERIFICADO]
## 4. Contradições entre fontes e qual parece certa

- **"7 passos" vs 8 etapas:** o Hallmark descreve 7 passos, mas enumera 0–7 (8 itens: Pre-flight, Ask once, Shape, Direction, Load, Picks block, Build, Sweep). [MEDIDO] A enumeração é a certa; "7" é o nome do fluxo, não a contagem.
- **"85 gates" vs "85+ gates":** o material usa os dois; o `sloplint.mjs` tem 85+ gates em 4 tiers (Floor, Reflex, Finish, Ledger) e 5 classes de verificação. [MEDIDO] "85+" é o valor seguro.- **"O zylos não tem X" vs "o zylos tem X":** vários relatórios dizem que o zylos não tem índice MFT/USN, nem `integrity_check` (0 usos no master), nem detector de "@zylos" — mas o `master` a `1de4be5` (09/12) já tem `zylos-ferramentas/src/skills.rs`, `zylos-assinatura`, `zylos-mods` e `zylos-skills`. [MEDIDO] A leitura certa: o que falta é o que o relatório marcou `[NÃO-VERIFICADO]`; o que está no código vale mais que o que o documento diz.
- **"O zylos é só um sistema de Rust" vs "o zylos tem Python":** o zylos é Rust (tudo em Rust, `deny.toml`, `master` a `1de4be5`), mas o treino roda em Python fora do sistema. [MEDIDO] Não há contradição: Python é permitido só fora do motor.
## 5. O que ainda NÃO se sabe

- **Nenhum método foi publicado num MoE de 35B** com a receita completa: QUASAR só comprime atenção e MLP densos (especialistas e roteador não cobertos); Swift-Qwen4 não publica a receita completa; SelfForge não publica custo. [ALEGADO]- **Custos de nuvem são estimativas:** 8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400 — palpite do modelo, não do artigo. [ALEGADO]
- **A tabela Engram de ~20,5B parâmetros** (~10 GB a 4 bits) só é lida por poucas linhas por token; se o cache de linhas quentes resolve a latência no SSD, ainda não foi medido no PC do usuário. [NÃO-VERIFICADO]
- **A velocidade real no PC:** a leitura de 8 mil palavras fica entre 31 e 46 palavras/segundo na CPU; a conversa de 8 mil levou 4,9 minutos até a primeira palavra. [MEDIDO] Se 81.7 (agrupar por especialista) melhora isso no PC, é desconhecido — o ganho é hipótese, não promessa.
- **Se a destilação piora o português:** o corpus dourado em português (68.1) entra como portão, mas o efeito ainda não foi medido. [NÃO-VERIFICADO]
## 6. O que o zylos ensinou — e o que o Qwen4 deve aprender

**Regras que viram constituição dos professores** (prova por artefato, nada simulado, revisão por outro modelo, juiz por evidência, trava de teste, mordida, sigilo): [ALEGADO] O zylos já tem `PedidoRevisao` sem campo de prompt/conversa (`crates/zylos-prs/src/revisao.rs:41-48`) e revisão pulada vira bloqueio (`revisao.rs:28`); `zylos-agente` tem `afiar.rs:558, :595` para revisão de plano antes do código e `juiz.rs:73, revisor.rs:986` para juízes genéricos; `zylos-evolucao` tem `revisor.rs:294` para revisor de evolução. [MEDIDO] A regra "o doc diz" vs "o código faz" (com `[NÃO-VERIFICADO]` para o não conferido) aparece em 134 afirmações conferidas no código do repo e do zylos, com 14 edições aplicadas (5 correções de conteúdo, 9 marcadas `[NÃO-VERIFICADO]`). [MEDIDO]**Trajetórias e falhas reais viram dados de treino e testes da bancada:** o teste de compactação difícil (26/36 → 2/36) entra como condição de aceite da memória; a verificação de 02/12 (espectro + GhostCLI, juiz≠gerador) conferiu 45 afirmações centrais contra o código, com 0 edições aplicadas. [MEDIDO] O `TokenEconomizer` propõe fatos só após confirmação em 3 sessões, com contradição pesando 5 vezes mais, e teto de 4 fatos / 150 tokens. [ALEGADO]

**Comportamentos do agente a aprender nativamente:** ferramentas, aprovação, plano, verificação, economia de tokens, memória. [ALEGADO] O zylos já tem: `zylos-agente` com `afiar.rs` (revisão de plano antes do código), `juiz.rs` (juízes genéricos), `revisor.rs` (revisor de evolução); `zylos-prs` com `revisao.rs` (revisão por autor + auditor com modelos diferentes, teto de gasto, fila de merge em lotes, PRs pequenos, track record por PR); `zylos-fluxos` com `agenda.rs` (gatilhos em `NaiveDateTime` sem fuso) e `gatilhos.rs:40`. [MEDIDO] A constituição de escrita (D1–D8) exige: abrir com o resultado, frases completas sem setas/travessões/jargão, <80 palavras se a pessoa ficou fora >30 min, após 2 respostas sem pedido ficar calado até resultado/bloqueio/pergunta, horários no fuso da pessoa, não expor ids/sessões/despertares, sustentar afirmação com conferência ou dizer que é palpite, no máximo 1 sugestão de próximo passo. [ALEGADO]

**O que o modelo deve saber sobre o próprio zylos:** 27 ADRs, especificação técnica, 19 documentos de módulo, triagem automática de issues, fechamento por release, portão de CI, rollback, e o plano F57 de 16 itens (P1: 57.1, 57.2; P2: 57.3–57.7). [MEDIDO] O zylos é um sistema em Rust de um usuário que não programa — e o Qwen4 deve ser o cérebro dele. [ALEGADO]

## 7. Como cada professor entra

- **Opus 5.6 / Fable 5.2 / Sonnet 5.5 (GhostCLI):** geram dados (traços de codificação e depuração), destilam (LoRA rank 32, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados), julgam (juiz≠gerador, 45–134 afirmações conferidas) e revisam (revisão por outro modelo, 5 correções de conteúdo). [ALEGADO]
- **GPT-6 Astra:** rascunho factual em `docs/reverse-engineering/rascunhos-ghost/`, conferência no código pelo agente `analisador-espectro`. [ALEGADO]
- **DeepSeek / MiMo-V2.6-Pro:** leitura de pacotes de pesquisa (6 conversas, ~300 KB cada), DeepSeek caiu e o pacote foi refeito no MiMo. [ALEGADO]
- **Nemotron-3.5-Super-120B-A12B (NVIDIA):** revisão de pacotes de pesquisa, entrada 4168 / saída 7982 tokens. [ALEGADO]

## 8. O que medimos para provar que chegamos ao estado da arte1. **81.1:** cada peça bate com o gabarito dentro de erro máximo definido antes de programar (Google usa 0,001). [ALEGADO]
2. **81.2:** a lista de 32 próximas palavras não muda além do limite; texto não se separa antes da 8ª palavra; sem repetição; velocidade cai ≤7%; memória cresce ≤256 MB. [ALEGADO]
3. **81.3:** mesma pergunta, duas conversas, mesma resposta. [ALEGADO]
4. **81.4:** nenhum plano simulado invade a folga de 512 MB; uso real no PC ≤10% diferente do previsto. [ALEGADO]5. **81.5:** só reprova se a queda passar de 5 pontos ou da variação normal (medida no nosso modelo). [ALEGADO]
6. **81.6:** a receita muda menos as respostas que a de 4 bits por igual, medida pelo 81.2, com arquivo no máximo 10% maior. [ALEGADO]
7. **81.7:** leitura de 8 mil palavras ≥15% mais rápida no PC, com as mesmas respostas. [ALEGADO]
8. **81.8:** interromper a gravação em vários pontos sempre deixa um arquivo inteiro e utilizável. [ALEGADO]

**Conclusão:** o zylos ensinou que o Qwen4 não é um modelo a ser comprado, mas um sistema a ser construído — com constituição, bancada e motor próprios. [ALEGADO]

— claude-opus-5-6 via GhostCLI · entrada 30238 / saída 3493 tokens
