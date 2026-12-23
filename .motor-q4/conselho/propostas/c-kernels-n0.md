<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- (3) "Terminal-Bench ≥ 77,1% com ≤ 52% dos tokens do baseline (AES)" — 77,1% é do Swift-Qwen4 (AES), não do QUASAR; e "48% menos tokens" significa 52% restantes, mas a resposta atribui o número ao AES sem distinguir que o material diz "com 48% menos tokens" no Swift, não uma meta de ≤52% do baseline genérico. Menor: ok, mas a formulação mistura fontes.
- (3) "GPQA-Diamond ≥ 81,8% (empate com o publicado)" — o material diz que o Q4_K_M do QUASAR empata com o original no GPQA (81,8%), mas não garante que nosso modelo alcance ≥81,8%; a resposta apresenta como meta esperada sem marcar como alvo, não erro fatal.
- (6)(A) "Rodar versão destilada/enxuta (4B–7B)" — inventado: o material não propõe modelo 4B–7B para faixa A; só diz que Qwen4-35B não cabe. Sugestão razoável, mas não está no material.
- (6)(B) "Decode lento (~10–20 tok/s)" — número inventado: nenhum tok/s de decode em 16 GB aparece no material; os únicos são 7,3–7,7 tok/s (dynamic-engram-engine) e 31–46 palavras/s de prefill.
- (6)(C) "Meta: medir, não prometer" — ok, mas a resposta não dá número esperado de tok/s para o PC-alvo, como pedido em (3); só repete a meta de 81.7 (15% mais rápido que 4,9 min).
- (1) "cabeça MTP como rascunhador" e "83% de aceitação" — ok, mas a resposta não menciona que o llama.cpp mede zero ganho com draft-mtp (arXiv 2612.17856) nem que a diferença é o treino da cabeça, como o r-kernels-0 faz; omissão, não erro.
- (2) "QUASAR-QAT (arXiv 2608.13966, Apache-2.0)" — ok; mas a resposta não cita o artigo 2608.13966 como fonte do QUASAR-QAT no material? Sim, está no qwen4-proprio. Ok.
- (5) "erro máximo pré-definido (ex. 0,001 em f64)" — o material diz 0,001 nas contas de precisão normal (não f64); a resposta mistura f64 com 0,001, que é do Google em precisão normal. Menor.
- (4) "35 B do MoE não cabem juntos na RAM de 23,7 GB + 6 GB" — o material não afirma isso; a tabela Engram é ~10 GB a 4 bits e o modelo total ~17,5 GB a 4 bits (35B/2), caberia em RAM. O risco real é VRAM 6 GB + folga 512 MB, não RAM total. Afirmação exagerada.
- (6)(D) "Pode rodar Q4_K_M mais próximo do original" — vago, não é erro, mas não especifica o que muda vs (C).
- Omissão importante: não menciona que o candidato prioritário tem LoRA rank 32, 1 época, roteadores congelados, KV q8_0 e GGUF sem Engram via --ple — só lista no (2) e na seção final, mas não usa esses detalhes para justificar "mais tensores treinados" além de roteador+Engram.

— claude-opus-5-6 via GhostCLI · entrada 15978 / saída 808 tokens

--- PROPOSTA ---
**Proposta: Kernels e o nosso Qwen4-35B-A3B em 4 bits**

Discordo do dossiê em um ponto central: não adianta começar por kernel AVX2 ou CUDA mais rápido. No PC do usuário (i5-13420H + RTX 3050 6 GB + 23,7 GB RAM), o gargalo é mover pesos do SSD/RAM para a placa, não calcular mais rápido. Kernel veloz sem scheduler de offload e sem trava de um processo por vez na 3050 é inútil. Também discordo da aposta em NVFP4: na 3050 (sm_86) não há tensor core para FP4; o ganho real é INT4/AVX2 com planejamento de memória.

**(1) O que fazer**

Transformar o nosso Qwen4-35B-A3B em 4 bits com motor próprio em Rust, não copiar um modelo pronto. Ordem: (a) gabarito lento em Rust (81.1) para conferir cada camada; (b) compressão 4 bits por grupo de 128 pesos com QUASAR, roteador/atenção/especialista compartilhado/embeddings em 8 bits e só os 256 especialistas em 4 bits (ou menos); (c) destilação SDS on-policy com “freio” e dados em português; (d) reforço AES para encurtar raciocínio sem perder qualidade; (e) laço SelfForge com portões (60 + 240 tarefas) para promoção de pesos. O motor deve carregar a tabela Engram do SSD sob demanda, usar atenção esparsa com indexador de 2.048 tokens, precisão mista por tensor, adaptadores LoRA ligáveis/desligáveis e cabeça MTP como rascunhador.

**(2) De quem copiar (repositório/artigo, licença)**

- llama.cpp (ggerganov/llama.cpp, MIT): gabarito de paridade de logits, GGUF, Q4_K_M, test-backend-ops.cpp.
- loopy (itsthecsguy/loopy, MIT/Apache): referência CPU do Qwen4, segunda referência de paridade ao lado do 81.1.
- qvac-grid (tetherto/qvac-grid, Apache-2.0): fonte independente para fórmulas PLE, QSA, Gated DeltaNet, MTP.
- QUASAR-QAT (arXiv 2608.13966, Apache-2.0): corte de 15 opções por grupo de 128 pesos.
- SDS (arXiv 2608.07935) e AES (arXiv 2611.11901): destilação e reforço por comprimento.
- SelfForge: laço com portões de regressão.
- LiteRT (google-ai-edge/litert, Apache 2.0, bb5f52c3): apenas referência de gabarito (ple_tail.h, qwen4_artifact.cc, moe_placement.h, persistent_weight_cache.cc, auto_quant), não usar direto (é C++ e não medido na 3050).
- MNN (alibaba/MNN, Apache-2.0): máscara de atenção/cache por shape e topKSubset em AVX2.
- Candidato a bater: banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0) com dados DSFFGFG456/fable-5-coding-and-debugging-traces (CC-BY-4.0).

**(3) Número esperado e contra qual variante publicada**

Contra o candidato prioritário (sem benchmarks publicados) e contra llama.cpp Q4_K_M: GPQA-Diamond ≥ 81,8% (empate com o publicado), Terminal-Bench ≥ 77,1% com ≤ 52% dos tokens do baseline (AES), corpus dourado em português sem regressão. Velocidade: no PC do usuário, leitura de 8 mil palavras ≥ 15% mais rápida que 4,9 minutos, com mesma resposta; sem regressão > 7% nem memória + 256 MB (81.2). Números do Google são ponto de partida; só conta o que medirmos no i5-13420H + 3050 6 GB.

**(4) Principal risco**

A tabela Engram (~20,5 B, ~10 GB a 4 bits) mais os 35 B do MoE não cabem juntos na RAM de 23,7 GB + 6 GB de VRAM com folga de 512 MB. Offload para SSD no Windows 11 (WDDM, pinagem) pode travar o PC. Além disso, 4 bits nos especialistas de um MoE de 35 B nunca foi provado com imatrix própria; pode degradar qualidade silenciosamente.

**(5) Como provar na bancada (critério que falharia se o trabalho estivesse errado)**

Paridade kernel-a-kernel com o gabarito 81.1 (Rust) e loopy/qvac-grid, erro máximo pré-definido (ex. 0,001 em f64), apontando a primeira camada que diverge. 81.2: lista das 32 próximas palavras antes/depois de cada mudança; reprova se mudar além do limite, repetição, texto se separar antes da oitava palavra, velocidade -7% ou memória +256 MB. 81.3: mesma pergunta em duas conversas seguidas, mesma resposta. 81.8: gravação provisória + troca atômica; interromper em vários pontos deixa arquivo utilizável. Se o modelo for rápido mas quebrar paridade de logits ou a lista das 32 palavras, o trabalho está errado.

**(6) O que roda em cada faixa de máquina**

(A) 8 GB RAM, sem placa: só CPU. Qwen4-35B não cabe. Rodar versão destilada/enxuta (4B–7B) ou offload agressivo SSD com swap; poucos tok/s, contexto curto. Não é o alvo.
(B) 16 GB, sem placa ou placa pequena: CPU AVX2, modelo 4 bits parcial. Especialistas na RAM, tabela Engram no SSD com cache. Decode lento (~10–20 tok/s). Placa pequena ajuda só em lotes de especialistas, não no decode serial.
(C) 24 GB + placa 6 GB (PC do usuário): alvo. Motor Rust próprio. Planejador 81.4 coloca roteador, atenção, compartilhado e embeddings (8 bits) e especialistas quentes na 3050; especialistas frios e tabela Engram no SSD/RAM. Trava de um processo por vez. KV q8_0. Decode híbrido CPU+GPU. Meta: medir, não prometer.
(D) 32–64 GB + placa 12–24 GB: mais especialistas e tabela Engram na placa, menos SSD. Pode rodar Q4_K_M mais próximo do original, MTP com cabeça treinada, maior contexto. Mais rápido, mas ainda limitado pelo decode serial do MoE.

**Professores GhostCLI e medição de estado da arte**

Opus e Fable geram traços próprios de código/debugging em português e inglês (dados nossos, não só Fable 5). Sonnet gera dados de português e ferramentas e revisa código/prompts. GPT-6 Astra atua como juiz/generador adicional. Julgamento: juiz cego com nota média, teste de contaminação de idioma e portões de regressão (60 + 240 tarefas, como SelfForge). Medimos: paridade de logits com llama.cpp/loopy; GPQA-Diamond; Terminal-Bench; corpus dourado português; velocidade real no PC; taxa de aceitação MTP (> 83% do QUASAR, mas a velocidade decide se liga ou desliga); zero regressões nas 240 tarefas.

**Como vencemos o candidato prioritário**

Nossos próprios traços via GhostCLI (vários professores, não um); português como portão (ele não tem benchmarks); mais tensores treinados (roteador descongelado + tabela Engram + atenção + GatedDeltaNet + especialista compartilhado); avaliação publicada (ele tem “SEM benchmarks no cartão”).

**Reflexões F81 (sempre no plano final)**

81.1: gabarito do Qwen4 em Rust, segunda referência de paridade ao lado do loopy. 81.4 (planejador da placa) reforça 68.5 e 68.10. 81.5 (regra justa do rascunho) reforça 68.8. 81.6 (busca automática de bits por parte) reforça 68.3. 81.8 (arquivo que não se estraga) reforça 68.4. 81.2, 81.3 e 81.7 também fazem parte. Ganho de velocidade só conta se a medição no PC confirmar.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 16003 / saída 7641 tokens
