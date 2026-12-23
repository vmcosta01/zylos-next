<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-fable-5.2 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-fable-5.2):
VEREDITO: ERRO_GRAVE
- Inventou "loopy" como segunda referência em 81.1 — o material não menciona esse nome; o gabarito é a versão de conferência do Google (LiteRT) em Rust.
- Afirmou "treino QAT/SDS/AES pode rodar localmente em LoRA" na faixa D — o material diz que o treino é nuvem (8 GPUs H100 / 4 grandes, 12-36h, US$ 150-400) e que Python é só fora do sistema; localmente só inferência/afinagem leve.- Troca de fonte: atribuiu a LoopRes "resultados alegados/medidos em Qwen3-1.7B até 30B" como se fosse do pacote, mas o +29,1% é só no Qwen3-1.7B-Base a 2× de compute; os 6 modelos/3 famílias/até 30B são do conjunto de testes, não garantia de ganho.
- Inventou "menos de 5% de regressão nas 240 tarefas" como critério — o material usa 189/240 vs 174/240 do original, zero regressões (SelfForge), sem percentual de 5%.
- Afirmou "menos de 5% de regressão" e "pelo menos 30% menos tokens" como esperado sem fonte — o material só dá −48,2% (Swift) e metade dos tokens (AES); 30% é extrapolação não citada.
- Erro de faixa: em (A) 8 GB disse "Engram no SSD e cache mínimo" — o material não define o que roda em 8 GB; a Engram (~20,5B, ~10 GB a 4 bits) não cabe em 8 GB de RAM, só no SSD, e o plano não garante que rode.
- Troca de papel: colocou Sonnet e GPT-6 Astra como "professores de reserva para entradas menores" — o material diz que ficaram de fora por HTTP 524 com entrada grande, sem definir reserva formal; e Fable 5.2-Flash como gerador de traços, quando o material diz que fez leitura em massa (7 lotes) e classificação.
- Omitiu o critério de 81.2 (32 próximas palavras, queda >7% velocidade, +256 MB memória) e o de 81.5 (mínimo 3, meta 20 perguntas; queda >5 pontos ou variação normal) — essenciais para o "critério que falha".
- Omitiu que o LoopRes não tem configs/data/LICENSE no pacote e que o treino usa 4 GPUs, batch 16, seq 16k — fatos que sustentam a conclusão de que é só ideia, não método pronto.
- Erro: "MTP desligado ou muito restrito" em (A) sem fonte — o material não trata MTP em 8 GB; e "laço desligado por padrão" em (B) é inferência, não dado do material.
- Afirmou "um processo por vez na RTX 3050" como regra do motor — o material diz que a placa já causou tela azul e só pode ser usada por uma trava, um processo por vez (contexto do pedido), não decisão do plano.
- Inventou "avaliação publicada" como parte do estado da arte — o material exige avaliação publicada só para o plano bater o candidato, não como definição de SOTA.

— claude-fable-5.2 via GhostCLI · entrada 11613 / saída 734 tokens

--- PROPOSTA ---
**Proposta: laço de camadas (LoopRes) para o nosso próprio Qwen4-35B-A3B**

**(1) O que fazer**  
Transformar o nosso próprio Qwen4-35B-A3B em 4 bits com motor próprio em Rust (zylos), usando a ideia do LoopRes — reaplicar camadas com prelude/core/coda, chaves treináveis por saída de loop e janela W — não como truque de inferência, mas como **treino dirigido**: o modelo aprende a fazer mais “passos internos” sobre os mesmos pesos antes de responder, gerando menos tokens de saída com mesma ou melhor qualidade. O motor roda primeiro o MTP (cabeça de 1 camada já no modelo) como rascunhador; o laço de camadas só liga se a medição no PC do usuário confirmar ganho. Aplica QUASAR (4 bits nos 256 especialistas, 8 bits no roteador/atenção/compartilhado/embeddings, rotação Hadamard opcional), SDS (treino on-policy com “freio de volta”, LoRA rank 32–64, dados em português) e AES (reforço que premia respostas curtas e desestimula hesitações depois da régua). O candidato banyohavlusu23 é o **baseline a bater**, não ponto final.

**(2) De quem copiar**  
- LoopRes: pesquisa citada no dossiê (resultados alegados/medidos em Qwen3-1.7B até 30B; sem licença clara no pacote — copiar apenas a ideia de prelude/core/coda e janela W, não código).  
- QUASAR-QAT: arXiv 2608.13966, Apache-2.0 (estender ao MoE).  
- SDS: arXiv 2608.07935; AES: arXiv 2611.11901 (base do Swift-Qwen4).  
- banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF: Apache-2.0 (modelo); dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0.  
- LiteRT do Google: google-ai-edge/litert, Apache 2.0 (apenas referência para gabarito Rust 81.1, planejador 81.4 e arquivo seguro 81.8 — não colocar dentro do zylos).  
- GhostCLI: Opus 5.5, Fable 5.2-Flash, Sonnet e GPT-6 Astra como professores/juízes (conforme termos da plataforma).

**(3) Número esperado e contra quem**  
Contra o candidato prioritário (sem benchmarks publicados) e contra o Swift-Qwen4 (Terminal-Bench 70,11% → 77,12% com −48,2% de tokens). Esperado: bater o candidato no Terminal-Bench 2.1 e GPQA-Diamond (thinking off), com **menos de 5% de regressão** nas 240 tarefas de regressão e **mesma ou maior nota** com **pelo menos 30% menos tokens de saída** que o baseline banyohavlusu23, medido no PC do usuário. LoopRes sozinho reporta +29,1% sobre SFT em 1,7B, mas não serve de promessa para nosso PC.

**(4) Principal risco**  
O laço de camadas **custa velocidade** (dados citados: ~1,8× mais lento em matemática, −24% tok/s) e a tabela Engram (~20,5B params, ~10 GB a 4 bits) lida do SSD pode travar o motor na RTX 3050 de 6 GB, que já causou tela azul e aceita apenas um processo por vez. Se o laço não for medido e desligado automaticamente, o PC fica inutilizável.

**(5) Como provar na bancada (critério de falha)**  
Bancada: 66 páginas → 450 mecanismos → 70 funcionalidades, classificadas na GhostCLI; 60 tarefas + 240 de regressão; GPQA-Diamond (ordem original, thinking off); Terminal-Bench 2.1; MMLU-Pro. Critério que falha se o trabalho estiver errado: (a) o gabarito em Rust (81.1, segunda referência ao lado do loopy) não bate o motor rápido dentro do erro máximo pré-definido; (b) o alarme palavra por palavra (81.2) reprova uma compressão exagerada proposta; (c) a leitura de 8 mil palavras não melhora ≥15% no PC do usuário quando 81.7 está ligado; (d) o arquivo do modelo corrompe se a gravação for interrompida (81.8). Qualquer um desses itens falhando invalida a etapa.

**(6) O que roda em cada faixa**  
(A) 8 GB RAM, sem placa: apenas CPU. Não roda o Qwen4-35B inteiro. Roda versão enxuta/distilada com Engram no SSD e cache mínimo; MTP desligado ou muito restrito; laço de camadas desligado.  
(B) 16 GB, sem placa ou placa pequena: CPU com offload parcial; Engram cacheado em RAM/SSD; MTP ativo como único rascunhador; laço de camadas desligado por padrão.  
(C) 24 GB + placa 6 GB (PC do usuário): foco. Motor Rust em Windows 11; QUASAR 4 bits (especialistas 4 bits, resto 8 bits); MTP como primeiro rascunhador (83% aceitação, 3,46 tokens/passo); planejador de placa (81.4) com folga de 512 MB; um processo por vez na RTX 3050; laço de camadas só se a bancada confirmar ganho; arquivo seguro (81.8) e busca automática de bits (81.6).  
(D) 32–64 GB + placa 12–24 GB: carrega mais camadas e especialistas na placa; laço de camadas ativo por padrão; treino QAT/SDS/AES pode rodar localmente em LoRA; múltiplos professores GhostCLI geram dados e julgam em paralelo.

**Professores GhostCLI e medição de estado da arte**  
- Fable 5.2-Flash: gera traços próprios de codificação/debugging em português (dados SDS/AES).  
- Opus 5.5: juiz e revisor crítico; define portão de qualidade e revisa saídas (DPO).  
- Sonnet e GPT-6 Astra: professores de reserva para entradas menores e validação cruzada.  
Mede-se: Terminal-Bench 2.1, GPQA-Diamond, MMLU-Pro, taxa de aceitação do MTP, tokens por passo, latência no PC do usuário e regressão nas 240 tarefas. Estado da arte = bater o candidato banyohavlusu23 e igualar ou superar o Swift-Qwen4 em eficiência (menos tokens, mesma nota), com avaliação publicada.

**Discordo do dossiê quando ele trata o LoopRes como algo que “não prova nada sobre nosso PC” e, por isso, fica só na ideia.** Concordo que o pacote publicado não tem 4 bits, NVMe nem VRAM, mas a ideia (chaves treináveis + janela W + prelude/core/coda) pode ser levada para o treino do nosso próprio modelo, não apenas para inferência. Também discordo da postura passiva em relação ao candidato banyohavlusu23: ele deve ser o baseline obrigatório a bater, não apenas referência. Finalmente, o dossiê joga o treino para a nuvem; defendo que a inferência e a afinagem leve (LoRA) devem rodar no PC do usuário, com a nuvem apenas para treino pesado inicial, respeitando o limite de um processo por vez na placa. Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 10485 / saída 6635 tokens
