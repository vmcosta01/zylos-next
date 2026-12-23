<!-- modelo: claude-opus-5-5 -->
# Laço de camadas — proposta para o nosso Qwen4-35B-A3B

## 1. O que fazer

**Não começar pelo laço de camadas.** Começar pelo que já está no modelo e que o laço não substitui: a cabeça MTP de 1 camada (83% de aceitação, 3,46 tokens por passo, medido). O laço de camadas (LoopRes) é uma técnica de **treino** — prelude 1×, core emloop com keys treináveis por saída de loop e janela W, coda lê o último passo — e só vale se o ganho medido no PC superar o custo. Por isso a regra de ouro do plano: **ganho de velocidade só conta se a medição no PC confirmar; números de outros modelos são ponto de partida, não promessa.**

A ordem é a das quatro etapas do plano, com o laço como Etapa D:

1. **Etapa A — Comprimir:** QUASAR-QAT estendido ao MoE (roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits, com rotação Hadamard opcional). O código do QUASAR só cobre atenção e MLP densos — os especialistas e o roteador precisam ser estendidos por nós.
2. **Etapa B — Ensinar:** SDS (on-policy, freio de volta ao caminho certo) + LoRA rank 32–64, com professores GhostCLI gerando dados em português.
3. **Etapa C — Pensar menos:** AES (treino por reforço, só palavras de hesitação depois da régua) — metade dos tokens, nota igual ou maior.
4. **Etapa D — Melhorar sozinho:** laço noturno F43.14 (um commit por tentativa, medição com tempo fixo, mantém ou desfaz) + portões de qualidade (60 tarefas + 240 de regressão). É aqui que o LoopRes entra: como **segunda rodada de treino** sobre o modelo já comprimido, não como truque de inferência.
**O que o motor precisa ter (F81, "Motor que se confere sozinho"):** gabarito Rust do Qwen4 (81.1, segunda referência de paridade ao lado do loopy), alarme de piora palavra por palavra (81.2), teste de conversa limpa (81.3), planejador do que vai para a placa (81.4), regra justa para o rascunho (81.5), busca automática de bits por parte (81.6), leitura mais rápida por especialista (81.7) e arquivo que não se estraga (81.8). O laço de camadas só entra depois que 81.1 e 81.2 existirem — sem gabarito, não dá para saber se o loop ajuda ou só repete.
## 2. De quem copiar
- **LoopRes** (pesquisa, arXiv 2607.14427 / 2607.20519): prelude/core/coda, keys treináveis por saída de loop, janela W. Sem licença declarada no pacote — citar como referência de método, não copiar código.
- **QUASAR-QAT** (Apache-2.0): destilação por grupo de 128 pesos, 15 opções de corte, peso aos números mais sensíveis. Estender para MoE.
- **SDS / Swift-Qwen4** (Apache-2.0, gated): on-policy com freio de volta; Terminal-Bench 70,11% → 77,12% com −48,2% de tokens.
- **AES** (arXiv 2611.11901): treino por reforço, só palavras de hesitação depois da régua.
- **LiteRT** (Google, Apache-2.0, commit bb5f52c3): gabarito de referência (81.1), guard de regressão (81.2), planejador de especialistas (81.4), regra de aceitação (81.5), busca de bits (81.6), agrupamento por especialista (81.7), arquivo atômico (81.8). Usar como referência, não como dependência — o zylos é Rust, o LiteRT é C++.

## 3. Números esperados e contra quem

- **LoopRes:** +29,1% sobre SFT no Qwen3-1.7B-Base a 2× de compute (medido pelos autores). Não é promessa para o nosso 35B MoE — é o teto de referência.
- **MTP (já no modelo):** 83% de aceitação, 3,46 tokens por passo. É o que o laço precisa bater.
- **Candidato prioritário:** banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via --ple; KV q8_0; **sem benchmarks no cartão**). Ele entra no top-5 da bancada e o plano deve dizer como fazemos **melhor** que ele: nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada.

## 4. Principal risco

**O laço de camadas custa velocidade e pode não compensar.** No adapter em loop medido, −46…−49% de thinking tokens, mas ~1,8× mais lento em matemática e −24% tok/s a T=2. Se o LoopRes for aplicado sem medição no PC, o modelo fica mais lento sem ganho real. Por isso a regra 81.5: só ligar o laço quando a medição no PC confirmar ganho — e o MTP continua sendo o padrão até lá.

## 5. Como provar na bancada

Critério que falharia se o trabalho estivesse errado:

- **81.1:** gabarito Rust bate com o motor em cada camada (erro ≤ 0,001 nas contas de precisão normal); um erro posto de propósito é apontado na camada certa.
- **81.2:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada (lista de 32 próximas palavras muda além do limite, texto se separa antes da oitava palavra, velocidade cai > 7% ou memória cresce > 256 MB).
- **81.5:** 20 perguntas repetidas na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara.
- **81.6:** a receita de bits por parte muda as respostas menos que o 4 bits por igual, com o arquivo no máximo 10% maior.- **Qualidade:** GPQA-Diamond (thinking off, ordem original) — o loop 2× cheio deu 65/198 vs 81/198 single-pass, McNemar p=0,040; Terminal-Bench 2.1 (70,11% → 77,12% com −48,2% de tokens); MMLU-Pro (84,9 → 84,5, queda pequena). Se o laço não melhorar esses números no nosso PC, ele não entra.

## 6. O que roda em cada faixa de máquina
- **(A) 8 GB de RAM sem placa:** só a Etapa A (QUASAR estendido) com a tabela Engram no SSD sob demanda; sem laço de camadas, sem MTP na GPU. O motor Rust lê as linhas da tabela do SSD quando pedidas.
- **(B) 16 GB sem placa ou placa pequena:** Etapas A + B (SDS, LoRA rank 32–64); MTP na CPU (86% de aceitação medido, mas mais lento — a velocidade decide).
- **(C) 24 GB + placa de 6 GB (o PC do usuário):** as quatro etapas completas, com 81.4 planejando quais especialistas vão para a placa (folga de 512 MB, custo de trazer da RAM a cada uso) e 81.7 agrupando tokens por especialista. O laço LoopRes entra só se 81.5 confirmar ganho.
- **(D) Máquinas maiores (32–64 GB, placa de 12–24 GB):** tudo do (C) mais a busca automática de bits por parte (81.6) com arquivo no máximo 10% maior, e o laço noturno F43.14 rodando com portões completos.

## Como os professores entram (GhostCLI)- **Fable 5.2-Flash:** leitura em massa (7 lotes) e classificação; gera dados (traços de codificação/debugging, CC-BY-4.0).
- **Opus 5.5:** revisão crítica (8 apontamentos, todos tratados); julga e revisa.
- **GPT-6 Astra e Sonnet:** professores de reserva para entradas menores (HTTP 524 com entrada grande — critério de escolha por carga de contexto).

**O que medimos para provar estado da arte:** GPQA-Diamond, Terminal-Bench 2.1, MMLU-Pro e a bancada de 66 páginas → 450 mecanismos → 70 funcionalidades, com classificação na GhostCLI e dúvidas conferidas no código. Se o nosso Qwen4 não passar nesses portões, não é estado da arte — é só um modelo novo.

---

*claude-sonnet-5-5 via GhostCLI · entrada 14379 / saída 3741 tokens*

— claude-opus-5-6 via GhostCLI · entrada 9279 / saída 2091 tokens
