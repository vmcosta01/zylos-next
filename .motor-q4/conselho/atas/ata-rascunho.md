# ATA — Tema: rascunho (decodificação especulativa)

## 1. DECISÃO e motivo

**Decisão: começar pelo MTP que já vem dentro do Qwen4-35B-A3B, medir no PC real, e só depois tentar melhorar.** O MTP é uma cabeça de 1 camada (~2 B de parâmetros, ~2,01 GB em Q8_0) que prevê o próximo token. Ela já está no arquivo do modelo:não precisa treinar nada, não precisa de segundo modelo.
**Motivo:** é o único rascunho com número medido em CPU parecida com a do usuário (i5-8400: 8,92 → 12,64 tok/s, ×1,42). Os números bonitos de DFlash2 (3,4–3,6×) são de B200/H200 em BF16 com 77+ GB de VRAM — não se transferem para uma RTX 3050 de 6 GB. E a regra de decisão é a velocidade, não a aceitação: na CPU, 86% das palavras do rascunho foram aproveitadas e mesmo assim o modelo ficou mais lento. O rascunho só fica ligado se o tok/s medido subir.

**Ordem:** 81.1 (gabarito) → 81.2 e 81.3 (alarmes) → 81.4 e 81.8 (motor) → 81.7, 81.5 e 81.6 (otimização). Cada etapa só avança se a medição no PC confirmar o ganho.## 2. De quem copiamos e licença

- **MTP nativo** — `ggml-org/Qwen4-35B-A3B-GGUF` (Apache-2.0): cabeça já no checkpoint.
- **QUASAR-QAT** (Apache-2.0): compressão em 4 bits com destilação.
- **LiteRT** — `google-ai-edge/litert` (Apache 2.0): referência de cálculo (81.1), planejador de colocação (81.4), regra de aceitação (81.5), busca de bits (81.6), agrupamento por especialista (81.7), escrita atômica (81.8). Não usamos o LiteRT direto: é C++, e a parte Rust não usa a placa NVIDIA no Windows.
- **DFlash2** — `z-lab/dflash` (Apache-2.0): difusão em bloco, referência de comparação.
- **EAGLE-3** — `SafeAILab/EAGLE` (MIT): árvore de tokens, referência de comparação.
- **n-gram** — MNN `ngram.hpp` (Apache-2.0): fallback sem modelo.
- **Candidato prioritário** — `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; dados CC-BY-4.0): LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, GGUF sem a tabela Engram (vai a parte via `--ple`), KV q8_0, sem benchmarks no cartão.

## 3. Número-alvo e contra qual variante

**Alvo no PC do usuário (faixa C):** ≥1,4× sobre o baseline sem rascunho, em prosa, código e matemática. Aceitação ≥0,80 em prosa e ≥0,85 em código (padrão medido em GPU). GPQA ≥81,8% (padrão do Q4_K_M do QUASAR). Accept length ≥4,5 em GSM8K/MATH-500.**Contra o candidato Fable-5-Coding-Distilled:** ele tem LoRA só em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, 1 época e nenhum benchmark. Nós fazemos melhor em cinco pontos: (a) publicamos a avaliação; (b) corpus dourado em português; (c) vários professores, não só Fable; (d) treinamos mais tensores, incluindo a cabeça MTP; (e) destilação com aceitação como alvo, não só qualidade.

## 4. DIVERGÊNCIAS**Quem discordou e por quê:**

- **qwen/qwen4-35b-a3b** discordou em 6 pontos: (1) MTP não é "grátis" — ocupa +0,37 GiB de VRAM, então entra no planejador 81.4; (2) metas de aceitação de GPU não valem para o PC — o portão tem que ser tok/s (81.5); (3) ordem errada: AES corta metade dos tokens, então o rascunho se mede **depois** da AES; (4) o problema difícil é o rollback do estado recorrente das 30 camadas GatedDeltaNet, não a escolha do rascunhador; (5) a tabela Engram já é um rascunhador de n-gramas de graça; (6) o movimento estado da arte é treinar a cabeça MTP junto com o alvo já em 4 bits.
- **claude-opus-5-6** discordou do dossiê em 3 pontos: MTP é primeiro rascunho, não o fim; DFlash2/EAGLE podem inspirar um rascunho leve; e o português precisa de corpus dourado como portão.

**Se a divergência muda algo:** sim, em dois pontos. Primeiro, a ordem: rascunho se mede depois da AES (Etapa C). Segundo, o rollback do estado recorrente vira item obrigatório de teste — se o snapshot das 30 camadas GatedDeltaNet estiver errado, o sistema fica rápido e escreve texto errado. O resto (MTP no planejador, Engram como rascunho) é reforço, não mudança de plano.

## 5. O que fica para TESTE na bancada antes de decidir de vez
| Teste | Critério (falha se...) |
|---|---|| **81.1** | Erro posto de propósito não for apontado na camada certa || **81.2** | Lista top-32 mudar além do limite, texto se separar antes da 8ª palavra, repetição, velocidade cair >7% ou memória crescer >256 MB |
| **81.3** | Mesma pergunta em duas conversas seguidas der respostas diferentes |
| **81.5** | 20 medições não disparam alarme; piora de 10 pontos posta de propósito não dispara |
| **81.7** | Leitura de 8 mil palavras não ficar ≥15% mais rápida, ou respostas mudarem |
| **81.8** | Interrupção de gravação em qualquer ponto deixar arquivo inutilizável |
| **Rascunho** | Speedup <1,4× ou aceitação cair >5 pontos (ou 1 desvio padrão) nas 20 medições |

## 6. O que roda em cada faixa de máquina

- **(A) 8 GB de RAM, sem placa:** o Qwen4 completo não cabe (35 B em 4 bits + Engram ~10 GB). Roda um irmão destilado menor, treinado pelo nosso Qwen4. Rascunho: só n-gramas/Engram. Sem promessa de velocidade.
- **(B) 16 GB, sem placa ou placa pequena:** Qwen4 em 4 bits com Engram no SSD, MTP em Q4 na RAM, profundidade 1. Ganho esperado 1,1–1,3×, só se a medição confirmar.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** alvo principal. Especialistas divididos pela regra 81.4 com folga de 512 MB, Engram no SSD com cache, MTP como rascunho. Um processo por vez na placa.
- **(D) 32–64 GB, placa de 12–24 GB:** MTP em Q8, profundidade até 3, DFlash2/EAGLE viáveis, batch maior. É aqui que publicamos os números de estado da arte comparáveis com B200/H200.

## 7. Riscos no PC do usuário

1. **Tela azul da RTX 3050** (já vista): trava de um processo por vez, folga de 512 MB no planejador 81.4, e 81.8 para o arquivo não se estragar numa queda de energia.
2. **Rascunho mais lento que o alvo:** 86% de aceitação não garantiu ganho na CPU. A 81.5 decide pela velocidade.
3. **Rollback do estado recorrente:** snapshot errado das 30 camadas GatedDeltaNet = texto errado com velocidade boa.
4. **Português:** nenhum número publicado mede aceitação em português. Destilação só em inglês pode piorar o português — corpus dourado é portão.
5. **I/O da tabela Engram no SSD:** pode comer o ganho do rascunho. Medir separado.---

## ADENDO — Nosso próprio Qwen4, professores e F81

**Alvo:** o nosso próprio Qwen4-35B-A3B em 4 bits, motor e modelo. Aprendemos com QUASAR-QAT, SDS, AES e SelfForge para transformar o nosso.

**Como cada professor entra (GhostCLI):**
| Modelo | Papel | O que faz ||---|---|---|
| **Opus 5.6** | Juiz principal | Avalia qualidade, português, regressão; decide promoção de versão |
| **Fable 5.2** | Gerador de dados | Cria prompts, traços de código, casos de teste; revisa qualidade dos dados |
| **Sonnet 5.5** | Revisora | Revisa código, verifica consistência, detecta regressões |
| **GPT-6 Astra** | Segundo juiz | Avalia código, matemática, agente; gera prompts onde o rascunho falha |

Nenhum professor escreve a resposta final: eles julgam a resposta do nosso modelo (SDS on-policy). **Prova de estado da arte:** tabela pública na faixa C e na D com tok/s, aceitação por posição, corpus PT, GPQA/MATH/GSM8K, tokens por tarefa (AES), MB por ponto, regressões (60+240) e teste byte-a-byte. Sem essa tabela, "estado da arte" é só manchete.

**F81 (8 itens, ~22 dias):** 81.1 gabarito Rust (segunda referência ao lado do loopy) → 81.2 alarme top-32 → 81.3 conversa limpa → 81.4 planejador (reforça 68.5 e 68.10) → 81.5 regra justa do rascunho (reforça 68.8) → 81.6 busca de bits (reforça 68.3) → 81.7 leitura longa ≥15% → 81.8 arquivo que não se estraga (reforça 68.4). Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.

**Contagem de propostas com ERRO_GRAVE:** 3 de 6 propostas vieram com revisão independente ERRO_GRAVE (nemotron-3.5-super, qwen4-35b-a3b, laguna-xs-2.1). Nesses casos, usei só as metas e opiniões como opinião, não como fato — os números base vieram das propostas sem revisão (claude-opus-5-6, gpt-6-astra, claude-sonnet-5-5) e dos documentos anexos.

— claude-fable-5.2 via GhostCLI · entrada 24242 / saída 2550 tokens
