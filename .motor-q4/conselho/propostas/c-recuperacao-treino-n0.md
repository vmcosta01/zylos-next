<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- 56,8 B totais inventado como fato: o material diz 35 B no total (config oficial) e ~20,5 B da tabela Engram; 56,8 B aparece só no pedido do usuário, sem fonte. Usar 56,8 B para calcular GB contradiz o próprio dossie e infla o tamanho.
- "Tiiny QAT (Q4_0, 42,33 GB, PPL 2,2702, top-1 91,72%)" misturanúmeros de fontes diferentes: PPL 2,2702 e top-1 91,72% são do QAT do Tiiny, mas 42,33 GB é o tamanho do arquivo dele — ok; porém a meta "KLD ≤ 0,0375, top-1 ≥ 95,0%" vem do UD-Q4_K_XL (w002), não do Tiiny. Misturar metas de fontes distintas sem dizer isso.
- "Q4_K_M empata com o original no GPQA (81,8%)" tratado como fato: o dossie diz que é da ficha do Qwen4, não medido no PC-alvo nem independente. A resposta apresenta como fato, sem ressalva.- "MTP 83% de aceitação, 3,46 tokens/passo" atribuído ao QUASAR: o material diz que é medição do QUASAR, mas a resposta usa como se fosse do nosso modelo — ok, mas não distingue.- Faltou: o candidato banyohavlusu23 tem 7 arquivos (Q8_0 39,55 GB a IQ2_XXS 13,7 GB) e a resposta não menciona que o GGUF dele não tem a tabela Engram (só via --ple) — ela menciona, mas não usa isso para justificar por que o nosso precisa ser melhor.
- "81.7" omitido da lista de critérios de prova: a resposta lista 81.1–81.6 e 81.8, mas não 81.7 (leitura de textos longos, 31–46 tok/s, 4,9 min para 8 mil tokens) — item importante do F81.- "SoloSpec" citado sem explicar que é ligar/desligar adaptadores LoRA por passada (68.4) — o material define, a resposta só nomeia.
- "GPT-6 Astra" como juiz independente de português/estilo: o dossie não confirma esse papel; é atribuição inventada (o dossie só diz "vários professores").

— claude-opus-5-6 via GhostCLI · entrada 13911 / saída 552 tokens

--- PROPOSTA ---
**Proposta: recuperar e treinar o nosso Qwen4-35B-A3B em 4 bits**

**(1) O que fazer**

Não vamos apenas “encaixar” o modelo no PC. Vamos transformar o nosso Qwen4-35B-A3B (56,8 B totais, ~3 B ativos por token, tabela Engram ~20 B) num modelo de estado da arte em 4 bits, com motor próprio em Rust e quantização própria.

Etapas (do documento de 19/12):

* **A (QUASAR):** comprimir para 4 bits com destilação contra o original 16 bits. Roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits (ou menos). Busca automática de bits por parte (81.6): começa tudo em 4 bits e sobe para 8 só onde a qualidade cair, medindo sempre.
* **B (SDS):** auto-professor on-policy. O modelo gera, um “freio” puxa de volta quando erra cedo. Ensina português, ferramentas e estilo do zylos sem esquecer o resto.
* **C (AES):** reforço para raciocínio curto. A resposta mais curta vira régua; hesitações depois dela são desestimuladas. Metade dos tokens com mesma nota.
* **D (SelfForge):** laço noturno com portões. Tarefas reais do zylos, conferência de verdade (compila, testa), promoção só se passar em 60 tarefas + 240 de regressão.
* **F81:** motor que se confere sozinho. Gabarito em Rust (81.1), alarme palavra por palavra (81.2), conversa limpa (81.3), planejador de especialistas para a placa (81.4), regra justa do rascunho (81.5), busca de bits (81.6), arquivo que não se estraga (81.8). SoloSpec (adapters LoRA ligados/desligados por passada) e cabeça MTP como primeiro rascunhador.

**(2) De quem copiar**

* QUASAR-QAT (arXiv:2608.13966, Apache-2.0) — compressão por grupo de pesos.
* SDS (arXiv:2608.07935) e AES (arXiv:2611.11901) — auto-treino e raciocínio curto.
* SelfForge (ficha pública) — laço com portões.
* banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0) e dados DSFFGFG456 (CC-BY-4.0) — ponto de partida de LoRA, não teto (não tem benchmarks).
* google-ai-edge/litert (Apache 2.0) — só referência de código (não embarcar no zylos; é C++ e quebra a regra do Rust).
* GhostCLI: Opus 5.6 (raciocínio/código, traços SFT, julgamento DPO, revisão de dataset), Fable 5.2 (código/debug, traços em português), Sonnet 5.5 (estilo, “delivery”, consistência), GPT-6 Astra (diversidade de preferências e juiz independente de português/estilo).

**(3) Número esperado e contra quem**

Contra o candidato prioritário (sem benchmarks) e contra Tiiny QAT (Q4_0, 42,33 GB, PPL 2,2702, top-1 91,72%).

Meta publicada e mensurável: KLD ≤ 0,0375, top-1 ≥ 95,0% vs BF16, PPL ≤ 2,27 em WikiText-2/FineWeb-Edu, arquivo 4 bits no máximo 10% maior que o 4 bits uniforme, mas com qualidade superior. Vencer o banyohavlusu23 com traços próprios, vários professores, português, mais tensores treinados e avaliação aberta.

**(4) Principal risco**

Treinar 35 B na RTX 3050 de 6 GB é inviável e a placa já causou tela azul. O treino pesado fica na nuvem; só adapters e quantização voltam para o PC. Se a nuvem falhar ou a tabela Engram (~10 GB a 4 bits) travar o SSD/RAM, o projeto para. Nenhum método publicado para esse MoE específico: tudo é adaptação.

**(5) Como provar na bancada (critério que falha se estiver errado)**

* 81.1: gabarito Rust aponta a primeira camada divergente; erro plantado é detectado na camada certa.
* 81.2: duas execuções iguais passam sem aviso; compressão exagerada de propósito é reprovada.
* 81.3: mesma pergunta em duas conversas seguidas dá mesma resposta; sobra plantada reprova.
* 81.4: nenhum plano invade a folga de 512 MB; uso real difere no máximo 10% do previsto.
* 81.5: 20 perguntas repetidas não disparam alarme; piora de 10 pontos plantada dispara.
* 81.6: receita mista muda menos as respostas que 4 bits uniforme (pelo 81.2), arquivo ≤ 10% maior.
* 81.8: gravação interrompida em vários pontos deixa arquivo inteiro.
* Qualidade: se KLD > 0,0375 ou top-1 < 95% ou PPL > 2,27, o trabalho está errado. Velocidade só vale se medição no PC confirmar.

**(6) O que roda em cada faixa**

* **(A) 8 GB RAM, sem placa:** não roda o 35 B. Só o gabarito miniatura do 81.1 e modelos pequenos (7 B) para gerar dados e treino leve de LoRA.
* **(B) 16 GB, sem placa ou placa pequena:** 4 bits ou IQ2_XXS com offload pesado para SSD; lento (31–46 tok/s na CPU). Só inferência e LoRA leve.
* **(C) 24 GB + placa 6 GB (PC do usuário):** alvo. Modelo 4 bits (~22 GB) na RAM; especialistas via SSD/RAM; placa 6 GB usada por trava, um processo por vez, recebendo apenas os grupos escolhidos pelo planejador 81.4. Motor em Rust. Treino na nuvem; inferência local com MTP e SoloSpec.
* **(D) 32–64 GB + placa 12–24 GB:** carrega mais do modelo na placa, treina LoRA/QAT local, roda destilação com vários professores e avaliação completa publicada.

Discordo do dossie em três pontos. Primeiro: ele diz que “35 B” prevalece sobre 56,8 B. O usuário definiu 56,8 B totais (Engram ~20 B + MTP ~2 B + especialistas duplicados); uso 56,8 B para calcular GB e 3 B ativos para velocidade. Segundo: ele trata Q4_K_M que “empata com o original no GPQA” como fato. Sem medição no PC-alvo, não é fato; nossa meta é publicada e medida. Terceiro: ele coloca o banyohavlusu23 no top-5. Sem benchmarks no cartão, não se pode afirmar; é ponto de partida, não teto. Finalmente, o dossie foca em “o que cabe no PC”; o foco real é transformar o nosso Qwen4, não apenas encaixá-lo.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 14089 / saída 9381 tokens
