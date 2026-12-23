# ATA — Decisão

## 1. Decisão e motivo

**Decisão:** não criar um "modelo de decisão" separado. A decisão é uma **cabeça de um único forward** (zero tokens de saída) sobre o hidden state do nosso Qwen4-35B-A3B em 4 bits, com três saídas: `choice` (responder direto, usar ferramenta, pensar mais ou escalar para o juiz), `noul` (margem true−false, sem saturar em empate) e `score` (confiança calibrada por tarefa). O roteador de especialistas (256 por camada, top-8 + 1 compartilhado, BF16) continua dentro do MoE e decide *onde* o token vai; a cabeça decide *se* vale gastar.

**Motivo:** é o desenho com número medido de ponta a ponta (pplx-decider-v1.3: Decision Index 62,30 → 68,09). Um modelo separado de decisão não cabe no PC do usuário e, no PC local, a cascata pequeno→grande não paga por custo (rho ≈ 1, um único modelo carregado) — só por qualidade. O que paga é a política de escalonamento, não o roteador aprendido (AUC 0,757 vs 0,705 do "só-query" — quase decorativo).
**Fato medido vs aposta:** o desenho da cabeça é fato medido no pplx-decider. Que ele funcione no nosso Qwen4 em 4 bits é aposta — nenhum número de decisão foi medido no nosso modelo ainda.## 2. De quem copiamos e licença
- **pplx-decider-v1.3** (base Qwen3.8-27B, Apache-2.0): o desenho da cabeça `choice`/`noul`/`score`, um forward, zero tokens. Copiamos o desenho, não o modelo (49 GiB, inviável).
- **Clef** (Cloudflare, Apache-2.0): um logit por opção permitida, softmax por pergunta.
- **cascade-router** (1,5B→7B, 1.250 itens): a matemática `saving(r) = 1 − 1/rho − r`; só paga se rho > 3,37×. Serve como régua, não como arquitetura.
- **Nemotron 3.5 Decision 8B**: a regra de abstenção (corte 0,9, 840/824 retidos sem erro) — ponto de partida, não regra final.
- **LiteRT** (Google, Apache-2.0): origem dos itens 81.1–81.8 (gabarito, planejador de placa, regra do rascunho, busca de bits, arquivo atômico). Não embarcamos o LiteRT: é C++, quebra a regra de tudo em Rust.
- **QUASAR-QAT** (Apache-2.0): compressão 4 bits com destilação, escolha de "corte" por grupo de 128 pesos. Estender ao MoE (especialistas e roteador, que o código deles não cobre).
- **Swift-Qwen4 / SDS / AES** (artigos 2608.07935 e 2611.11901): SDS para ensinar sem esquecer (93% vs 53% de retenção); AES para pensar menos sem errar mais (7B: 74,1% → 75,2% com 47% menos texto). Licença: conferir antes de copiar.
- **SelfForge**: laço com portões (60 tarefas + 240 de regressão). Não copiar a base "sem travas" da geração 4.
- **Candidato banyohavlusu23** (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados DSFFGFG456 CC-BY-4.0, GGUF sem Engram via `--ple`, KV q8_0, **sem benchmarks**): adversário, não modelo a copiar.

## 3. Número-alvo e contra qual variante

**Alvo:** Decision Index ≥ 68,09 (o pplx-decider-v1.2) **em português**, com abstenção correta ≥ 90% dos casos "não sei" e ECE ≤ 0,05 — contra o candidato banyohavlusu23, que tem zero benchmarks no cartão. Ele entra no top-5 da bancada; nós publicamos os números que ele não tem.
**Alvos de velocidade e memória (medidos no PC, não promessa):** leitura de 8 mil palavras ≥ 15% mais rápida (81.7); uso real da placa no máximo 10% diferente do previsto, folga de 512 MB (81.4); receita de bits por parte muda menos as respostas que a de 4 bits por igual, arquivo no máximo 10% maior (81.6).

**Expectativa honesta:** trocar só de quantizador não deve dar nada — o QUASAR mostra 41,0 vs 41,1 em 4 bits. "Melhor que todas as variantes publicadas" não é assinado. O que se assina: "melhor que o candidato e que o Q4_K_M, medido e publicado".

## 4. Divergências

**Quem discordou e por quê:**- **claude-opus-5-6 (r-decisao-0):** discordou que a decisão principal seja cascata pequeno→grande. No PC local, rho ≈ 1; a cascata só paga por qualidade. **Muda algo?** Sim — a cascata vira decisão de esforço (responder/pensar/escalar), não de custo.
- **qwen/qwen4-35b-a3b (c-decisao-n1):** discordou de "mais tensores treinados, incluindo roteadores". Congelar roteadores de propósito (como o candidato) e deixar o 81.6 decidir os bits. **Muda algo?** Sim — na primeira rodada, roteadores ficam congelados; destravar é decisão posterior, com medição.
- **qwen/qwen4-35b-a3b (c-decisao-n1):** discordou de "Engram no SSD como padrão". Rodar sem a tabela e medir o delta primeiro. **Muda algo?** Sim — vira teste de ablação antes de fixar o padrão.
- **claude-opus-5-6 (r-decisao-0):** discordou de tratar o Decision Index 68,09 como meta universal. É de outro modelo (27B, ~49 GiB). **Muda algo?** Sim — usamos como referência de desenho, não de número; a meta é bater o candidato em português.
- **claude-opus-5-6 (r-decisao-0):** discordou de "confiança alta = responder". Subir cobertura de 70,4% → 91,3% **piora** os nocivos (91,5% → 88,6%). **Muda algo?** Sim — corte calibrado por tarefa (ECE), não 0,9 fixo.
- **claude-opus-5-6 (r-decisao-0):** discordou de "thinking ajuda". O adapter empata com a base em SWE-bench Pro hard (51,0% vs 47,1%) e Terminal-Bench 2.1 (53,0% vs 55,4%). **Muda algo?** Sim — o ganho está em decidir *quando* pensar, não em pensar mais.
- **claude-opus-5-6 (r-decisao-0):** discordou de "roteador em Rust é trivial". O `fit_head` só tem garantia de "não piorar que zero-shot" com fold de seleção. **Muda algo?** Sim — sem fold de seleção, o roteador é um chute; o 81.1 e o 81.2 são o começo da medição.

**Divergência que não muda nada:** a ordem A→B→C do dossiê. qwen/qwen4-35b-a3b propôs B e C primeiro; a ordem final (81.1 → 81.2/81.3 → 81.4/81.8 → 81.5/81.6 → 81.7) resolve as duas.

## 5. O que fica para TESTE na bancada antes de decidir de vez
**Critério que falharia se o trabalho estivesse errado:**1. **81.1:** cada peça bate com o gabarito Rust dentro de 0,001; um erro posto de propósito é apontado na camada certa. Falha se a camada errada for apontada.2. **81.2:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada. Falha se a lista de 32 próximas palavras mudar além do limite, se o texto se separar antes da oitava palavra, se entrar em repetição, se a velocidade cair >7% ou a memória crescer >256 MB.
3. **81.3:** mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta. Falha se sobrar algo da primeira.
4. **81.4:** nenhum plano simulado invade a folga de 512 MB; no PC, uso real ≤ 10% diferente do previsto.
5. **81.5:** 20 perguntas repetidas não disparam alarme; uma piora de 10 pontos posta de propósito dispara. Na CPU, 86% de aproveitamento do rascunho ainda deixou o modelo mais lento — a velocidade decide ligar/desligar.
6. **81.6:** a receita de bits por parte muda menos as respostas que a de 4 bits por igual, com arquivo no máximo 10% maior.
7. **81.7:** leitura de 8 mil palavras pelo menos 15% mais rápida no PC, com as mesmas respostas. Se não mostrar ganho, o item é descartado.
8. **81.8:** interromper a gravação em vários pontos, inclusive na troca, sempre deixa um arquivo inteiro e utilizável.
9. **Decisão:** ECE < 0,05 por tarefa; Decision Index ≥ 68,09 publicado; abstenção com zero erros retidos na validação.**Três reprovações que matariam o trabalho (qwen/qwen4-35b-a3b):**
- **Troca de professor:** dois alunos, um só com traços do Fable, outro só com traços da Sonnet. Se empatam, "vários professores" é falso.
- **4 bits não pode bater o BF16:** se a versão de 4 bits superar a referência em qualquer eixo, há vazamento. Reprova na hora.
- **Português:** ganho em inglês com queda maior em português = contaminação. O corpus dourado PT é portão, não métrica secundária.
## 6. O que roda em cada faixa de máquina
- **(A) 8 GB de RAM sem placa:** o Qwen4 não cabe, ponto. Roda um irmão destilado (1,5–3 B) feito pelo mesmo SDS a partir do nosso 35B, com decisão por regra (limiar 0,35, padrão PicoClaw). Sem rascunho MTP.
- **(B) 16 GB sem placa ou placa pequena:** Qwen4 em 4 bits (~28–30 GB) ainda não cabe todo em RAM. Planejador 81.4 coloca especialistas quentes na placa, resto na RAM/SSD. Decisão: cascata de esforço, não de modelos. Sem 81.7 até medição confirmar.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** o alvo. Motor Rust AVX2 + RTX 3050 6 GB (um processo por vez, trava respeitada), folga de 512 MB, Engram no SSD com cache das linhas mais usadas, especialistas quentes na placa, MTP como primeiro rascunhador (83% de aceitação, 3,46 tokens/passo no QUASAR — a confirmar no PC), SDS + AES com os professores da GhostCLI.
- **(D) 32–64 GB, placa de 12–24 GB:** tudo do (C) + especialistas mais quentes na placa, busca de bits 81.6 completa, laço SelfForge noturno com portões, treino de LoRA com mais tensores (incluindo roteadores e Engram), referência BF16.

## 7. Riscos no PC do usuário

1. **Tela azul da RTX 3050:** a placa já causou tela azul; só pode ser usada por uma trava, um processo por vez. O 81.4 deixa folga de 512 MB e o uso real deve ficar no máximo 10% diferente do previsto.
2. **Memória apertada:** 23,7 GB de RAM contra ~28–30 GB de pesos a 4 bits e ~10 GB de tabela Engram. O padrão honesto é rodar sem a tabela e medir o delta antes de fixar o padrão.
3. **Roteador de experts em BF16 não sobrevive à quantização 4 bits sem perda** — o 81.6 (busca de bits por parte) é a resposta, mas ainda não foi executado no nosso modelo.
4. **Destilação em inglês piora o português:** o candidato é inglês; o corpus dourado em português (68.1) entra como portão.
5. **Nenhum método foi publicado num MoE de 35B**, exceto o Swift (sem a receita completa) e o SelfForge (sem números de custo). Custos de nuvem são estimativas; precisam de uma rodada pequena primeiro.
6. **Ganho de velocidade só conta se a medição no PC confirmar.** Números do Google são ponto de partida, não promessa.

---

**Nota sobre as propostas:** 6 de 12 convidados responderam; 4 não existem mais no catálogo. **3 propostas vieram com revisão independente ERRO_GRAVE** (nvidia/nemotron-3.5-super-vl-120b-a12b, qwen/qwen4-35b-a3b, poolside/laguna-xs-2.1) — nenhum fato ou número refutado pela revisão foi usado como base nesta ata; metas e opiniões dessas propostas valem como opinião, não como fato.

— claude-fable-5.2 via GhostCLI · entrada 30384 / saída 3120 tokens
