<!-- modelo: claude-opus-5-5 -->
# Riscos do PC — o nosso Qwen4-35B-A3B em 4 bits, no PC do usuário

## 1. O que fazer

O risco maior não é a placa: é a conta. 56,8 bilhões de parâmetros a 4 bits dão ~28,4 GB de pesos — mais que os 23,7 GB de RAM. Então o plano é: **corpo do modelo em 4 bits, tabela Engram (~20 B) no SSD, especialistas quentes em RAM, ea RTX 3050 como recurso de um processo por vez, atrás de uma trava.** O motor é Rust puro (AVX2), com a tabela lida sob demanda e o estado das 30 camadas recorrentes salvo para o rascunho voltar atrás.

A ordem é a do documento de 19/12: primeiro o gabarito (81.1), depois a compressão QUASAR estendida ao MoE, depois SDS + AES com os professores da GhostCLI, e por fim o laço SelfForge. A fase F81 entra como conferência do motor: 81.1 gabarito em Rust ao lado do loopy; 81.2 alarme palavra por palavra; 81.3 conversa limpa; 81.4 planejador de placa com folga de 512 MB; 81.5 regra justa do rascunho (só reprova se a queda passar de 5 pontos ou da variação normal); 81.6 busca automática de bits por parte (começa tudo em 4 bits, devolve 8 bits só às partes frágeis); 81.7 leitura longa mais rápida; 81.8 arquivo que não se estraga (grava em provisório, troca atômica, confere 4 KB no início e fim).

## 2. De quem copiar

- **QUASAR-QAT** (Apache-2.0): destilação com escolha de corte por grupo de 128 pesos. Copiar a ideia, estender para os 256 especialistas e o roteador — o código deles só cobre atenção e MLP densos.
- **LiteRT do Google** (Apache 2.0, versão bb5f52c3): as contas de referência do Qwen4 viram o gabarito 81.1; `moe_placement.h` vira o 81.4; `nvguard.toml` vira o 81.5; `auto_quant` vira o 81.6; `persistent_weight_cache.cc` vira o 81.8.- **llama.cpp / GGUF**: formato e caminho de referência, com a tabela separada via `--ple`.
- **SelfForge**: laço de portões (60 tarefas + 240 de regressão) e LoRA rank 64.
- **Swift-Qwen4**: SDS + AES para ensinar português e encurtar o raciocínio sem perder nota.

## 3. Número esperado e contra qual variante publicada

Contra o candidato prioritário **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0, LoRA BF16 rank 32, 1 época, roteadores congelados, sem benchmarks no cartão). Ele entra no top-5 da bancada porque é o único com treino documentado e licença clara — mas não é o melhor medido: o melhor medido em velocidade é o LookAtMyQuant (5,19–5,20 GB de VRAM, 3,4–3,7 tok/s), que é um modelo de 27B, não o Qwen4.
Esperado no PC real: **1–5 tok/s em CPU** (meta de trabalho), pico de RAM ≤ 23,7 GB com KV e zylos rodando, VRAM ≤ 6 GB com folga de 512 MB. Em qualidade, o portão é o 81.2: a receita de 4 bits por parte (81.6) deve mudar menos as respostas que o 4 bits uniforme, com o arquivo no máximo 10% maior. Nenhum número do Google é promessa — só ponto de partida.
## 4. Principal risco
**A tabela Engram no SSD.** Ela é ~20 B de parâmetros (~10 GB a 4 bits, 11,52 GB em IQ4_NL) e só a camada 2 a lê, mas cada token pede poucas linhas. Se a latência de SSD for alta demais, a leitura fica lenta e o modelo trava. O `dynamic-engram-engine` prova o conceito em Intel N100 (~7 GiB de RAM, 144–152 experts quentes), mas não no nosso PC. Segundo risco: a tela azul da RTX 3050 — por isso a trava de um processo por vez e o planejador 81.4, que conta a memória pós-carregamento antes de colocar qualquer especialista na placa.

## 5. Como provar na bancada
Critério que falharia se o trabalho estivesse errado: **81.1** — cada peça do motor bate com o gabarito em Rust dentro do erro máximo definido antes de programar, e um erro posto de propósito é apontado na camada certa. **81.2** — duas execções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada. **81.3** — a mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta. **81.5** — 20 perguntas repetidas não disparam alarme; uma piora de 10 pontos posta de propósito dispara. **81.8** — interromper a gravação em vários pontos, inclusive na troca, sempre deixa um arquivo inteiro. E o portão final: 60 tarefas + 240 de regressão, com promoção só se passar — como o SelfForge (189/240 contra 174/240 do original).

## 6. O que roda em cada faixa de máquina

- **(A) 8 GB de RAM, sem placa:** só o corpo sem a tabela Engram, com especialistas em SSD e KV pequeno. O modelo completo não cabe — é a faixa de emergência, não a meta.
- **(B) 16 GB sem placa ou placa pequena:** Q3_K_M (21,3 GB) com a tabela no SSD e cache de experts quentes; a placa pequena só recebe os especialistas mais usados, via 81.4.
- **(C) 24 GB + placa de 6 GB (o PC do usuário):** o alvo. Corpo em 4 bits, Engram no SSD, especialistas quentes em RAM, placa atrás da trava com folga de 512 MB. Meta: 1–5 tok/s, zero tela azul em sessão longa.
- **(D) 32–64 GB, placa de 12–24 GB:** o mesmo motor, com mais especialistas na placa e KV maior. É onde o Q4_K_M de 35,18 GB (23,66 + 11,52 GB) roda inteiro e onde a busca 81.6 pode devolver mais partes a 8 bits.

## Professores GhostCLI e como vencer o Fable-5

- **Opus 5.6 / 5.5**: juiz principal e revisor de código; decide promoção de checkpoints.
- **Fable 5.2**: gera dados (traços de código, explicações em português) e revisa estilo.
- **Sonnet 5.5**: juiz rápido, triagem de traços e detecção de regressão.
- **GPT-6 Astra**: professor de raciocínio e matemática, com verificação passo a passo.- **Nemotron 3.5 Super 120B**: juiz de larga escala, avaliação em lote.

Vencemos o candidato Fable-5 com: nossos próprios traços via GhostCLI (não só o dataset deles), vários professores (não só Fable 5), português como portão, mais tensores treinados (roteadores e tabela Engram, não só atenção + GatedDeltaNet + especialista compartilhado) e avaliação publicada — ele não tem benchmarks no cartão.

## Discordâncias com o dossiê
1. **"4 bits é rápido"** — falso no i5-13420H: o QUASAR mede 0,96× de speedup em 4 bits vs 8 bits em matrizes pequenas, e o Q4 não é mais rápido que o Q8 em CPU. A quantização compra tamanho, não velocidade.
2. **"Cabe em 23,7 GB"** — a aritmética manda: 56,8 B × 4 bits ≈ 28,4 GB > 23,7 GB. O que cabe é o backbone sem PLE, e mesmo assim sem folga para KV.
3. **"A GPU resolve"** — a placa tem histórico de tela azul e 6 GB; ela é recurso de um processo por vez, não o destino principal do modelo.
4. **"Windows é suportado"** — o caminho real é Rust puro ou WSL2; o llama.cpp no Windows é experimental sem CI.

Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.

— claude-opus-5-6 via GhostCLI · entrada 10187 / saída 1960 tokens
