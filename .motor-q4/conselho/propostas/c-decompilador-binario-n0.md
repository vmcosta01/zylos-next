<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- "pass@1 ≥ 86% em decompilação/código" e "re-executabilidade ≥ 84% em ≤ 2 iterações" inventados como meta do nosso Qwen4: 86,3% é do Rethinking (2611.02788) e 84,1% é do MCGD, em modelos/benchmarks diferentes; o material não sustenta que o nosso 4-bit os alcance.
- "empate ou superação do Qwen4 original em português (GPQA-like 81,8%)" errado: 81,8% é o Q4_K_M do QUASAR empatando com o original no GPQA (inglês), não português nem GPQA-like.
- "seleção por logits não vencer o baseline em ≥ 73,3% (estático) ou 86,3% (execução)" confunde números: 73,3% é pass@1 do negative perplexity e 86,3% é da seleção guiada por execução, ambos do Rethinking, não limiares de vitória sobre baseline.
- "roteador em 8 bits" na faixa (A) e (B) apresentado como decisão, mas o material só diz roteador/atenção/compartilhado/embeddings em 8 bits como política geral; a faixa (A) com Engram no SSD e 8 GB não tem número de viabilidade no material.
- "MTP só se medir ganho" e "sem rascunho MTP pesado" na (A) contradizem o material: QUASAR mede 83% de aceitação e 3,46 tokens/passo para a MTP do Qwen4, sem dizer que é pesada ou que deve ser desligada em 8 GB.
- "Fable revisa e aponta a primeira camada que diverge (padrão 81.1)" mistura: 81.1 é gabarito Rust que aponta a primeira camada diferente; Fable como revisor é proposta do dossiê, não do 81.1.
- "pass@1 ≥ 86% ... zero regressões nos 60 + 240 portões" trata portões do SelfForge (189/240 vs 174/240, zero regressões) como se fossem critério de decompilação; o material não liga os 60+240 à taxa de decompilação.
- "primeiro número público do nosso Qwen4" é afirmação sem fonte no material; o material só diz que nenhum benchmark de decompilação foi publicado para o Qwen4 nem para o Fable-5.

— claude-opus-5-6 via GhostCLI · entrada 11742 / saída 561 tokens

--- PROPOSTA ---
**Proposta independente: decompilador-binário a serviço do nosso Qwen4-35B-A3B**

Discordo do dossiê em dois pontos. Primeiro, ele trata o decompilador como etapa offline separada do modelo. No zylos, o decompilador-binário deve ser parte do motor: ler o próprio arquivo do modelo (GGUF + tabela Engram) e gerar pares binário→código para treinar o Qwen4. Segundo, ele aponta o LLM4Decompile como referência máxima. Para nós, ele é ponto de partida, não destino: nosso alvo é um MoE de 35 B em 4 bits, não modelos densos de 7–33 B.

**(1) O que fazer**  
Transformar o nosso Qwen4-35B-A3B em 4 bits com motor próprio em Rust, usando a decompilação como método e fonte de dados. O motor lê o binário do modelo, verifica camada por camada (gabarito 81.1), gerencia o que vai para a RTX 3050 com folga de segurança (81.4), protege o arquivo contra corrupção (81.8), escolhe bits por parte do modelo (81.6), aceita ou rejeita o rascunho rápido por variação real (81.5), detecta regressões (81.2), garante conversa limpa (81.3) e acelera leitura longa (81.7). Usa SoloSpec para ligar/desligar adaptadores LoRA por passada e a cabeça MTP do próprio Qwen4 como primeiro rascunhador. Paralelamente, usamos Ghidra/RetDec mais LLM para criar pares binário→C que ensinam o Qwen4 a raciocinar sobre código.

**(2) De quem copiar**  
- LLM4Decompile (albertan017/LLM4Decompile): modo -Ref (Ghidra primeiro, LLM refina) e dados de treino. Código aberto; não copiar cegamente.  
- Rethinking Neural Decompilation (arXiv 2611.02788): seleção por negative perplexity e execução.  
- MCGD (arXiv 2604.23940): loop parse→GCC→testes, erro estruturado de volta.  
- QUASAR (arXiv 2608.13966, Apache-2.0): quantização 4 bits, estendida a MoE e roteador.  
- SDS (arXiv 2608.07935) e AES (arXiv 2611.11901): destilação on-policy e raciocínio curto.  
- SelfForge: portões de 60 + 240 tarefas para promover pesos.  
- Candidato a bater: banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0; dados CC-BY-4.0). Espelho, não fonte única.  
- LiteRT (google-ai-edge/litert, Apache-2.0): apenas referência para gabarito Rust e planejador de memória; não embarcar no zylos (quebra a regra do Rust e não tem prova no PC do usuário).

Professores GhostCLI: Opus e Fable geram os pares binário→código e traços em português; Sonnet e GPT-6 Astra julgam candidatos por re-executabilidade real (recompilar e rodar), não por aparência; Fable revisa e aponta a primeira camada que diverge (padrão 81.1).

**(3) Número esperado e contra quem**  
Contra o Fable-5 (top-5 da bancada, sem benchmarks publicados) e contra LLM4Decompile 22B-V2, Rethinking (86,3% pass@1) e MCGD (84,1%). Esperamos: pass@1 ≥ 86% em decompilação/código, re-executabilidade comportamental ≥ 84% em ≤ 2 iterações, zero regressões nos 60 + 240 portões, e empate ou superação do Qwen4 original em português (GPQA-like 81,8%). Será o primeiro número público do nosso Qwen4.

**(4) Principal risco**  
A quantização própria de 4 bits em MoE com tabela Engram de ~20 B no SSD pode perder precisão no roteador e nos especialistas, e sem medição no i5-13420H/RTX 3050 qualquer afirmação de estado da arte é palpite. Risco secundário: confiar em “compilou” sem testar comportamento (MCGD mostra 91–99% compilam, 0% de correção se parar por aí).

**(5) Como provar na bancada**  
Critério que falharia se o trabalho estivesse errado: o modelo de 4 bits não bater o gabarito Rust camada a camada (81.1); o arquivo corromper ao gravar ou ao abrir (81.8); a seleção por logits não vencer o baseline em ≥ 73,3% (estático) ou 86,3% (execução); o loop MCGD não atingir ≥ 84% de re-executabilidade; ganhos de velocidade não confirmados no PC do usuário (números do Google são ponto de partida, não promessa). Portões: 60 tarefas + 240 de regressão, promoção só se passar tudo.

**(6) O que roda em cada faixa**  
(A) 8 GB RAM, sem placa: CPU apenas, tabela Engram no SSD, especialistas em 4 bits e roteador em 8 bits, sem rascunho MTP pesado. Inferência leve, sem treino local.  
(B) 16 GB, sem placa ou placa pequena: CPU/iGPU, parte da Engram na RAM, KV q8_0, MTP só se medir ganho na bancada (81.5).  
(C) 24 GB + RTX 3050 6 GB (PC do usuário): foco. Motor Rust, Engram no SSD com cache, planejador de placa reserva 512 MB de folga, um processo por vez na GPU, decompilador isolado. Treino (LoRA/QAT) só na nuvem; inferência local.  
(D) 32–64 GB + placa 12–24 GB: treino local de LoRA/QAT, vários professores GhostCLI gerando dados, fuzzing completo e avaliação pública.

Ganho de velocidade só vale se a medição no PC confirmar. O objetivo não é caber no PC, mas aprender com os outros para transformar nosso Qwen4 em estado da arte.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 12011 / saída 8335 tokens
