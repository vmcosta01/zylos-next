<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- "decode ≥ 25 tok/s" como esperado: o dossiê mede 25,0 tok/s para o Strata, mas não diz em que máquina/placa; o material não sustenta esse número para o i5-13420H + RTX 3050 6 GB. Inventado como alvo do PC alvo.
- "hit de experts > 90%": nenhum número do material é para o Qwen4 no PC alvo; 90,9% édo Strata (lifeidle) e 94,7% é do moe-offload. Mistura fontes e apresenta como meta do nosso modelo sem dizer que é empréstimo.
- "aceitação do MTP ≥ 80% no primeiro token": o dossiê dá 0,89 (d1) para o MTP interno do Qwen4 e 83% de aceitação no QUASAR; a resposta usa 80% sem citar a fonte e sem distinguir d1 de aceitação geral.
- "arquivo do modelo ≤ ~30 GB": o material dá ~28,4 GB de pesos a 4 bits + ~10 GB da tabela Engram a 4 bits (qwen4-proprio) — total ~38 GB, não ≤ 30 GB. Número errado.
- "regressão zero em português e código": o material não mede isso; o SelfForge mede 189/240 contra 174/240 com zero regressões, mas em tarefas próprias, não em português/código. Extrapolação apresentada como fato.
- "MTP desligado se deixar lento" / "MTP opcional" nas faixas A/B: o material não dá critério de velocidade por faixa; inventado.
- "DFlash como segundo rascunhador" e "MTP e segundo rascunhador juntos" na faixa D: o dossiê lista DFlash como segundo rascunhador, mas a resposta não diz que ele precisa de 5 camadas de drafter e treino específico — omite o custo principal.
- "GPQA, MMLU-Pro, GSM8K, HumanEval em português e inglês": o material só cita GPQA (81,8% do Q4_K_M do QUASAR), MMLU-Pro (84,9→84,5 no Swift) e GSM8K/HumanEval como tarefas de teste de experts; não há benchmark em português medido. Lista como se fosse medido.
- "Opus gera traços dourados... Fable gera traços de escrita criativa... Sonnet juiz secundário... GPT-6 Astra juiz de portões": o material só diz que os modelos da GhostCLI entram como professores/juízes/revisores; a divisão por papel é inventada, sem fonte.
- "top-5 alegado" do candidato: o pedido diz "top-5 da bancada", mas a resposta não deixa claro que é alegação do usuário, não medição.
- Faltou: o custo estimado do QUASAR (8 GPUs H100, ~1 bi de tokens, 12-36 h, US$ 150-400) e o fato de que o código do QUASAR não cobre especialistas nem roteador — a resposta menciona a extensão, mas não o custo nem o risco de MoE não validado.
- Faltou: o SDS mantém 93% da nota em matemática difícil (vs 53% do treino comum) e o AES corta 47-48% dos tokens — números centrais do plano que a resposta não cita.
- Faltou: o risco de que a quantização degrade o roteamento (lacuna a cobrir na bancada) e o fato de que o Strata mede `expert_file_reads=0` e `pswpin=0` — evidência de que o cache funciona.
- Faltou: o MTP retrinado do v3 @ 1.0 sobe de 89,61 para 116,34 t/s (+30%) — evidência de que o MTP pode ser melhorado, não só usado.


— claude-opus-5-6 via GhostCLI · entrada 10147 / saída 860 tokens

--- PROPOSTA ---
**Proposta: especialistas (experts) para o Qwen4-35B-A3B próprio**

**(1) O que fazer**

Transformar o nosso Qwen4-35B-A3B em um modelo de 4 bits com motor próprio em Rust (zylos), não apenas rodar um modelo pronto. O modelo tem 40 camadas, 256 experts por camada (8 roteados + 1 compartilhado, ~3 B ativos de 56,8 B totais) e tabela Engram/PLE de ~20 B só na camada 2. Como os pesos a 4 bits somam ~28,4 GB e o PC alvo tem 23,7 GB de RAM + 6 GB de VRAM, o SSD é obrigatório: a RAM é a camada principal, a VRAM guarda experts quentes, o SSD guarda a tabela Engram e experts frios.

O motor precisa de: cache de experts em RAM + VRAM com paginação assíncrona (ideia do Strata); previsão de experts pelo router (Edge0); planejador do que vai para a placa com folga de 512 MB (81.4); arquivo do modelo que não se estraga, gravando em provisório e trocando ao final (81.8); gabarito do Qwen4 em Rust como segunda referência de paridade ao lado do loopy (81.1); alarme palavra por palavra (81.2); teste de conversa limpa (81.3); regra justa para rascunho (81.5); busca automática de bits por parte (81.6); leitura longa agrupada por expert (81.7). A cabeça MTP de 1 camada já no modelo vira o primeiro rascunhador (SoloSpec/MTP). Adaptadores LoRA ligam e desligam por passada (SoloSpec).

**(2) De quem copiar**

- QUASAR-QAT (Apache-2.0; artigo 2608.13966): compressão 4 bits por grupo de 128 pesos. Estender a especialistas e roteador do MoE, que o código original não cobre.
- SDS (artigo 2608.07935) e Swift-Qwen4: destilação on-policy com “freio” e controle de comprimento de raciocínio (AES, artigo 2611.11901).
- SelfForge: laço noturno com portões (60 tarefas + 240 de regressão), adaptador LoRA rank 64. Não copiar a base “sem travas” da geração 4.
- Strata (g001a/g001b, g023a), llama.cpp w006 e Edge0 (arXiv 2609.18063): referência de cache de experts e pré-roteamento.
- google-ai-edge/litert (Apache-2.0): apenas como referência para gabarito, planejador de memória, auto-quant e arquivo seguro. Não colocar LiteRT dentro do zylos (quebra a regra de tudo em Rust; no Windows não usa a NVIDIA diretamente).
- Candidato a bater: banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0; dados CC-BY-4.0; LoRA rank 32, 1 época; sem benchmarks publicados).

**(3) Número esperado e contra qual variante**

Esperado no PC alvo: decode ≥ 25 tok/s com Qwen4-35B-A3B a 4 bits, hit de experts > 90%, aceitação do MTP ≥ 80% no primeiro token, arquivo do modelo ≤ ~30 GB (pesos + Engram parte no SSD), regressão zero em português e código. Contra o candidato Fable-5 (top-5 alegado, sem cartão de benchmarks) e contra llama.cpp w006 (131–138 tok/s em 24 GB de VRAM, mas não neste PC). Números do Google são ponto de partida, não promessa: só conta o que medirmos no i5-13420H + RTX 3050 6 GB.

**(4) Principal risco**

Nenhum método publicado foi validado em MoE de 35 B com tabela Engram de ~20 B em PC de 6 GB de VRAM. A quantização própria pode degradar o roteamento e o português. O SSD como camada principal pode travar se a paginação assíncrona falhar. A RTX 3050 já causou tela azul e aceita apenas um processo por vez.

**(5) Como provar na bancada (critério que falharia se o trabalho estivesse errado)**

O trabalho está errado se qualquer um destes falhar: (a) gabarito Rust e loopy batem dentro do erro pré-definido (ex: 0,001) camada por camada (81.1); (b) 20 perguntas repetidas não disparam alarme falso e uma compressão exagerada de propósito é reprovada (81.2); (c) mesma pergunta em duas conversas seguidas, sem fechar, dá a mesma resposta (81.3); (d) uso real da placa fica no máximo 10% diferente do previsto e nunca invade a folga de 512 MB (81.4); (e) rascunho: aceitação mínima absoluta de 3, meta de 20, reprova queda maior que 5 pontos ou que a variação normal (81.5); (f) receita de bits por parte muda menos as respostas que 4 bits uniforme, com arquivo no máximo 10% maior (81.6); (g) interrupção de gravação em vários pontos deixa arquivo utilizável (81.8); (h) leitura de 8 mil palavras fica ≥ 15% mais rápida no PC com as mesmas respostas (81.7).

**(6) O que roda em cada faixa de máquina**

(A) 8 GB de RAM sem placa: apenas CPU, experts frios no SSD/RAM, cache pequeno, MTP desligado se deixar lento. Só inferência, decode baixo.  
(B) 16 GB sem placa ou placa pequena: CPU mais VRAM pequena, mais experts quentes na RAM, MTP opcional. Decode médio.  
(C) 24 GB + placa de 6 GB (PC do usuário): foco. RAM como camada principal, VRAM para experts quentes via planejador 81.4, SSD para Engram e experts frios, MTP como primeiro rascunhador. Decode alvo ≥ 25 tok/s.  
(D) 32–64 GB + placa de 12–24 GB: mais experts residentes na VRAM, cache maior, MTP e segundo rascunhador juntos, treino leve/destilação local possível.

**Discordo do dossiê em três pontos.** Primeiro, não recomendo podar experts (REAP/MoDES): Speed-D3 mostra que manter os 256 experts intactos fecha em 15,74 GB, e poda uniforme é modo de falha. Melhor escolher bits por parte (81.6). Segundo, DFlash como segundo rascunhador é arriscado neste PC: precisa de 5 camadas de drafter e treino específico; só entra após medição na bancada. O MTP interno já vem no modelo e é mais seguro. Terceiro, “melhor hoje é Strata” serve como referência de arquitetura, mas nosso alvo é superar o candidato Fable-5 com nosso próprio modelo e motor, não copiar o Strata.

**Como cada modelo da GhostCLI entra:** Opus gera traços dourados de raciocínio, código e depuração em português (professor principal). Fable gera traços de escrita criativa e raciocínio longo (juiz de estilo e coerência). Sonnet gera traços de tarefas gerais e revisa saídas do nosso modelo (juiz secundário). GPT-6 Astra revisa código do motor e é juiz de portões de promoção (compila, testa, mede).

**O que medimos para provar estado da arte:** tok/s medido no PC alvo, hit de experts, aceitação do MTP, PPL em português, benchmarks publicados (GPQA, MMLU-Pro, GSM8K, HumanEval em português e inglês), regressão zero no laço noturno (60 + 240 tarefas) e comparação direta contra o cartão do candidato Fable-5, que hoje não publica benchmarks.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 9795 / saída 7490 tokens
