<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- 28–30 GB de pesos a 4 bits: o material dá 56,8 B × 4 bits = 28,4 GB, mas a resposta soma a tabela Engram (~20 B) de novo como se fosse extra, quando ela já está dentro dos 56,8 B — o total correto é ~28,4 GB, não 28–30 GB + 20 GB.
- "tabela Engram ~20 GB" como peso extra: no material, a tabela é ~20,5 B de parâmetros (~10 GB a 4 bits, ~40,96 GB em BF16); a resposta confunde parâmetros com GB e infla o orçamento.
- "1–5 tok/s em CPU" e "5–20 tok/s" na faixa D: nenhum número de tok/s no i5-13420H/RTX 3050 foi medido no material; a resposta apresenta como meta/esperado sem marcar como extrapolação, e o 5–20 tok/s da faixa D não tem fonte nenhuma.
- "100 interrupções de gravação não podem corromper (81.8)": o material fala em interromper em vários pontos, não em 100 interrupções; o número 100 foi inventado.
- "zero tela azul em sessão longa": o material não define esse critério; a resposta o apresenta como medição esperada, sem fonte.
- "roteadores e tabela Engram treinados" como vantagem: o material não diz que a tabela Engram é treinável no plano (ela é lida do SSD sob demanda); a resposta afirma sem base.
- "GPT-6 Astra: juiz independente para benchmarks e avaliação de português" e "Nemotron 3.5 Super 120B: juiz de larga escala": o material não atribui esses papéis específicos; a resposta os inventa (o pedido só lista os modelos como professores/juízes em geral).
- "PPL/KLD por camada dentro do erro máximo definido antes de programar (ex. 0,001)": o 0,001 é erro de contas de precisão normal no gabarito (81.1), não um critério de PPL/KLD por camada; a resposta mistura os dois.
- "Q4_K_M publicado (35,18 GB, não cabe nos 23,7 GB)": o material dá 35,18 GB como soma de backbone + PLE, mas a resposta não distingue que o backbone sozinho é 23,66 GB — a comparação fica ambígua.
- Faltou: o material diz que o QUASAR em 4 bits empata com o original no GPQA (81,8%) e que em 2–3 bits a vantagem é grande; a resposta não usa esses números para justificar a escolha de 4 bits.

— claude-opus-5-6 via GhostCLI · entrada 11785 / saída 595 tokens

--- PROPOSTA ---
**Proposta — riscos no PC e transformação do nosso Qwen4-35B-A3B**

**(1) O que fazer**  
Não basta rodar um modelo pronto. O alvo é transformar o nosso próprio Qwen4-35B-A3B em 4 bits, com motor de inferência próprio em Rust (zylos), aprendendo com os outros. Ordem: (a) gabarito lento e simples do Qwen4 em Rust (81.1) para conferir o motor rápido camada por camada; (b) compressão tipo QUASAR estendida ao MoE, com busca automática de bits por parte (81.6): começa tudo em 4 bits e sobe para 8 só nas partes frágeis, incluindo roteadores e tabela Engram; (c) SDS (destilação on-policy) e AES (rascunho curto, menos tokens de hesitação) com dados dos professores GhostCLI; (d) laço SelfForge: tarefas reais, confirmação real (compila, testa, mede), promoção de peso só se passar nos portões (60 tarefas + 240 de regressão). Motor: tabela Engram lida do SSD sob demanda com cache de linhas quentes; estado das 30 camadas recorrentes salvável; atenção esparsa de 2.048 tokens; precisão mista por tensor; LoRA ligável/desligável; cabeça MTP como primeiro rascunho; planejador de placa com folga de 512 MB (81.4); gravação atômica do arquivo (81.8); alarme palavra por palavra (81.2); teste de conversa limpa (81.3); regra justa de rascunho (81.5); leitura agrupada por especialista (81.7) só se medir ganho no PC.

**(2) De quem copiar**  
QUASAR-QAT (código, Apache-2.0) e artigos 2608.13966 (QUASAR), 2608.07935 (SDS), 2611.11901 (AES). SelfForge (portões 60+240). banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0) e dados DSFFGFG456/... (CC-BY-4.0) como espelho a vencer, não como base obrigatória. google-ai-edge/litert (Apache-2.0) apenas como referência de gabarito e planejador de memória, nunca como dependência (quebra a regra do Rust puro e no Windows não usa bem a NVIDIA).

**(3) Número esperado e contra qual variante publicada**  
Contra o banyohavlusu23 (top-5 da bancada, sem benchmarks publicados) e contra o Q4_K_M publicado (35,18 GB, não cabe nos 23,7 GB). Esperamos: PPL/KLD por camada dentro do erro máximo definido antes de programar (ex. 0,001); aceitação de rascunho acima da variação normal, sem queda maior que 5 pontos em 20+ perguntas; tok/s medido no i5-13420H + RTX 3050 6 GB (meta realista 1–5 tok/s em CPU com GPU via trava; números de B200/5090 não valem); pico de RAM ≤ 23,7 GB com KV e zylos; VRAM ≤ 6 GB com folga 512 MB. Publicar esses números; como o Fable-5 não tem, publicar já vence.

**(4) Principal risco**  
O modelo não cabe na memória: 56,8 B × 4 bits ≈ 28–30 GB de pesos, mais tabela Engram ~20 GB, mais KV cache, mais Windows 11, tudo em 23,7 GB de RAM e 6 GB de VRAM instável (tela azul). Sem paging obrigatório para SSD e trava de GPU (um processo por vez), o PC trava ou dá BSOD. O dossiê acerta ao dizer que nada publicado cabe inteiro aqui.

**(5) Como provar na bancada (critério que falharia se errado)**  
Rodar o gabarito Rust lento e o motor rápido na mesma entrada; se alguma camada divergir além do erro definido antes de programar, o trabalho está errado (81.1). Gravar o modelo em arquivo provisório e trocar atomaticamente; 100 interrupções de gravação não podem corromper (81.8). Rascunho só desliga se cair mais de 5 pontos ou da variação normal em 20+ perguntas (81.5). Velocidade só conta se a medição no PC confirmar; se o PC não bater a meta, descarta-se o item, não se usa número do Google.

**(6) O que roda em cada faixa**  
(A) 8 GB RAM, sem placa: só backbone enxuto (4 bits, especialistas no SSD), sem tabela Engram completa; rascunho desligado; muito lento, apenas teste de qualidade.  
(B) 16 GB sem placa ou placa pequena: modelo 4 bits com tabela Engram parcialmente no SSD; CPU AVX2; sem GPU ou GPU só para trechos travados; 1–3 tok/s.  
(C) 24 GB + placa 6 GB (este PC): nosso alvo. Modelo 4 bits com busca de bits por parte; tabela Engram no SSD com cache de linhas quentes; RTX 3050 via trava, um processo por vez, folga 512 MB; esperado 1–5 tok/s real; risco de BSOD exige monitorar TDR e não encher VRAM.  
(D) 32–64 GB + placa 12–24 GB: modelo quase inteiro na RAM/VRAM, tabela Engram na RAM, GPU sem trava crítica; 5–20 tok/s; aqui dá para treinar/distilar localmente.

**Discordo do dossiê quando erra**  
1. Ele diz que “não há melhor medido neste PC” e para por aí. Concordo que não há medição, mas discordo que isso impeça o plano: o ponto é medir no PC, não copiar números de B200.  
2. Ele sugere que 4 bits não acelera no i5 (QUASAR mede 0,96×). Discordo como regra: com busca automática de bits (81.6) e leitura agrupada por especialista (81.7), se medirmos ganho no PC, usamos; se não, descartamos. Não se deve rejeitar 4 bits antecipadamente.  
3. Ele foca em “o que cabe no PC do usuário”. O usuário (19/12) deixou claro: o foco não é caber, é transformar o nosso Qwen4 aprendendo com os outros. O plano prioriza o modelo próprio e o motor próprio, não apenas encaixar um GGUF pronto.

**Como cada professor GhostCLI entra**  
Opus 5.6 / Fable 5.2: geram traços de código e raciocínio (dados de treino) e julgam qualidade; professores principais. Sonnet 5.5: revisa saídas do aluno, faz destilação on-policy (aluno gera, professor corrige) e triagem rápida. GPT-6 Astra: juiz independente para benchmarks e avaliação de português; portão de qualidade. Nemotron 3.5 Super 120B (se disponível): juiz de larga escala para comparar variantes.

**O que medimos para provar estado da arte**  
GPQA, GSM8K, MMLU-Pro, Terminal-Bench; 60 tarefas + 240 de regressão (SelfForge); português como portão (corpus dourado); KLD/PPL por camada; aceitação de rascunho; tok/s no PC real; memória e estabilidade (zero tela azul em sessão longa, 100 edições sem arquivo corrompido).

**Como vencer o banyohavlusu23**  
Nossos próprios traços via GhostCLI (não só um dataset público); vários professores (não só Fable); português como portão (ele é inglês); mais tensores treinados (ele treina só atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; nós treinamos também roteadores e tabela Engram); avaliação publicada (ele não tem benchmarks no cartão).

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 11578 / saída 5789 tokens
