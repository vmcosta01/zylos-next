# ATA — zylos-ensina

## 1. DECISÃO e motivo

**Decisão:** transformar o nosso próprio Qwen4-35B-A3B em 4 bits, com motor próprio em Rust, seguindo a ordem do documento de 19/12: primeiro o motor se confere sozinho (F81), depois o modelo em quatro etapas — A) comprimir (QUASAR estendido ao MoE), B) ensinar sem esquecer (SDS), C) pensar menos (AES), D) melhorar sozinho com portões (SelfForge). O candidato `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` entra no top-5 da bancada como referência a bater, não como teto.

**Motivo:** nenhum método publicado foi testado num MoE de 35 B com a receita completa. O QUASAR só cobre atenção e MLP densos; o Swift-Qwen4 não publica a receita; o SelfForge não publica custos. O nosso Qwen4 vence por construção: traços próprios via GhostCLI, vários professores, português, mais tensores treinados e avaliação publicada. O alvo não é "um GGUF que cabe no PC", e sim o nosso modelo, com o PC do usuário como bancada de prova.## 2. De quem copiamos e licença

- **QUASAR-QAT** (Apache-2.0) — compressão por grupo de 128 pesos, melhor "corte" entre 15 opções, peso extra aos números sensíveis. Estendemos aos especialistas e ao roteador, que o código deles não cobre.
- **SDS** (artigo 2608.07935) e **AES** (artigo 2611.11901) — destilação com freio e economia de tokens por reforço.
- **SelfForge** (DeepSeek, MIT) — laço de auto-melhoria com portões (60 tarefas + 240 de regressão).
- **LiteRT do Google** (Apache 2.0, versão `bb5f52c3`) — só como gabarito de contas para o 81.1 e origem dos itens 81.2–81.8. Não entra como motor: é C++, a versão Rust não usa a placa NVIDIA no Windows, e não há prova de ganho no PC do usuário.
- **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; dados `DSFFGFG456/fable-5-coding-and-debugging-traces`, CC-BY-4.0) — ponto de partida de LoRA rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, KV q8_0, sem a tabela Engram (vai à parte via `--ple`).
- **loyal-6gb** — rotação Hadamard opcional antes de comprimir, para tirar valores extremos.

## 3. Número-alvo e contra qual variante

**Contra o candidato prioritário** (sem benchmarks no cartão): o número esperado é o nosso, medido no PC — leitura de 8 mil palavras ≥ 15% mais rápida (81.7), arquivo no máximo 10% maior que a receita de 4 bits por igual (81.6), lista de 32 próximas palavras dentro do limite do 81.2, e vitória só com holdout pareado e intervalo de confiança. Em qualidade: bater o dele em português e em tarefas de agente do zylos, porque ele treinou só em inglês e só em atenção + GatedDeltaNet + especialista compartilhado.

**Contra as variantes publicadas de referência:** QUASAR em 4 bits empata com métodos comuns (Qwen3-4B: 41,0 vs 41,1 pontos) e em 2–3 bits é grande; no Gemma-4 pequeno em GGUF 4 bits, metade do erro do QAT oficial do Google. SDS mantém 93% da nota em matemática difícil (treino comum: 53%). AES: metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). Swift-Qwen4: Terminal-Bench 70,1% → ~77,1% com 48% menos tokens, só o MMLU-Pro caiu (84,9 → 84,5). SelfForge gen-3.2: 189/240 contra 174/240 do original, zero regressões.
**Fato medido vs. aposta:** os números acima são alegações dos autores, não medições no PC do usuário. Nenhum número de velocidade foi medido no PC dele. Os números do Google são ponto de partida, não promessa.

## 4. DIVERGÊNCIAS**Quem discordou e por quê:**- **claude-fable-5.2** — discordou de "o Qwen4 cabe no PC" vs "não cabe": o pack UD-Q4_K_M pesa 35,2 GB contra ~29,7 GB de RAM+VRAM, então o SSD é obrigatório. Discordou de "MTP rende" vs "não rende": a cabeça MTP já vem no modelo, e o ganho depende de usar 2 draft tokens com cabeça embutida, não de um drafter separado. Discordou de "KV q8_0 é suficiente" vs "KV q4 viável": q8_0 é o seguro, q4 só com rotação Hadamard/QAQ. Discordou de "o zylos já tem constituição" vs "não tem": existe no papel (PLANO-100), mas não está em dados de treino.
- **claude-opus-5-5** — discordou de "o zylos já tem X" vs "falta X": o zylos tem a base (ferramentas, laço, memória, MCP), mas a constituição ainda está sendo formalizada. Discordou de "o modelo é o cérebro" vs "o sistema decide": o modelo propõe, o sistema decide o que é irreversível. Discordou de "memória automática" vs "memória sob demanda": memória sob demanda, com força que decai com o tempo.
- **claude-opus-5-6** — discordou de "7 passos" vs 8 etapas (a enumeração é a certa; "7" é o nome do fluxo) e de "85 gates" vs "85+ gates" (o `sloplint.mjs` tem 85+). Discordou de "o zylos não tem X" vs "tem X": o que está no código vale mais que o que o documento diz.
- **gpt-6-astra** — discordou dos mesmos quatro pontos do fable-5.2 (cabe no PC, MTP, KV, constituição), com a mesma conclusão: SSD obrigatório, cabeça MTP embutida, q8_0 seguro e q4 com rotação, constituição no papel mas não nos dados.
- **claude-sonnet-5-5** — discordou de "o Qwen4 cabe no PC" vs "não cabe" (SSD obrigatório; o teto de 7,5 GB "to prevent OS crashes" no harness Windows 11 com RTX 8 GB é o dado mais próximo de uma medição local e deve guiar o planejador 81.4). Discordou de "MTP rende" vs "não rende" (na CPU, 86% das palavras do rascunho foram aproveitadas e mesmo assim ele deixou o modelo mais lento — o que decide ligar ou não é a velocidade, 81.5, não a aceitação).
**Se a divergência muda algo:** sim, em três pontos. (1) O SSD é obrigatório, não opcional — muda o planejador 81.4 e a faixa C. (2) A cabeça MTP embutida é o primeiro rascunhador, não um drafter separado — muda o 68.8. (3) A constituição precisa entrar nos dados de treino, não só no papel — muda as etapas B e C.

## 5. O que fica para TESTE na bancada antes de decidir de vez, com o critério

Fase F81 "Motor que se confere sozinho" (8 itens, ~22 dias estimados). Ordem: 81.1 primeiro; 81.2 e 81.3 como alarmes; 81.4 e 81.8 junto com a construção do motor (68.4 e 68.5); 81.7, 81.5 e 81.6 só continuam se a medição mostrar ganho.
- **81.1** — Gabarito do Qwen4 em Rust, segunda referência de paridade ao lado do loopy. Cada peça bate com o gabarito dentro de erro máximo definido antes de programar (o Google usa 0,001); um erro posto de propósito é apontado na camada certa.
- **81.2** — Alarme de piora palavra por palavra: reprova quando a lista de 32 próximas palavras muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando a memória cresce mais de 256 MB. Duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada.
- **81.3** — Conversa limpa: mesma pergunta em duas conversas seguidas, sem fechar o programa; reprova se a segunda sair diferente.
- **81.4** — Planejador do que vai para a placa (reforça 68.5 e 68.10): nenhum plano simulado invade a folga de 512 MB; uso real no PC ≤ 10% diferente do previsto.
- **81.5** — Regra justa para o rascunho (reforça 68.8): só reprova se a queda passar de 5 pontos ou da variação normal (medida no nosso modelo); 20 perguntas repetidas na mesma versão não disparam alarme, e uma piora de 10 pontos posta de propósito dispara.
- **81.6** — Busca automática de bits por parte (reforça 68.3): a receita muda menos as respostas que a de 4 bits por igual, medida pelo 81.2, com o arquivo no máximo 10% maior.- **81.7** — Ler textos longos mais rápido: leitura de 8 mil palavras ≥ 15% mais rápida no PC, com as mesmas respostas. Se a medição não mostrar ganho, o item é descartado.
- **81.8** — Arquivo do modelo que não se estraga (reforça 68.4): interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável.

**Prova de estado da arte:** prova por artefato (cada afirmação com artefato reproduzível no hardware-alvo: tokens/s com 6 GB de VRAM, pico de RAM, PPL/KLD); comparação pareada com IC (vitória só com holdout e braço de comparação pareado); juiz por evidência; mordida (reverter a correção e exigir teste vermelho); sigilo (chave de auditoria gerada na primeira subida e guardada no `zylos-vault`, AES-GCM).

## 6. O que roda em cada faixa de máquina
- **(A) 8 GB de RAM sem placa:** o Qwen4 não cabe inteiro. Roda o motor com a tabela Engram no SSD e os especialistas em streaming, com o rascunho MTP desligado ou com 1 token. O que roda de verdade é o modelo de decisão e o rascunho rápido, não o Qwen4 completo.
- **(B) 16 GB sem placa ou placa pequena:** Qwen4 em 4 bits com especialistas em RAM e tabela no SSD, sem a placa ou com ela só para o tronco. Velocidade baixa (a leitura de 8 mil palavras fica entre 31 e 46 palavras/segundo na CPU), mas funcional.
- **(C) 24 GB + placa de 6 GB (o PC do usuário):** o alvo. Trunk na placa (com trava, um processo por vez, por causa da tela azul), tabela Engram em RAM/SSD, especialistas em RAM. O planejador 81.4 decide o que vai para a placa com folga de 512 MB. É aqui que os critérios 81.1–81.8 são medidos.
- **(D) Máquinas maiores (32–64 GB, placa de 12–24 GB):** o Qwen4 inteiro em RAM + placa, com a tabela Engram em cache quente e os especialistas em 4 bits. É onde a Etapa D (SelfForge) roda o laço noturno completo e onde a busca automática de bits (81.6) pode testar todas as combinações.

## 7. Riscos no PC do usuário

1. **Tela azul da RTX 3050:** a placa já causou tela azul. Mitigação: trava de um processo por vez, folga de 512 MB no planejador 81.4, e conferir depois quanto da placa o motor realmente usou.
2. **SSD obrigatório:** o pack de 35,2 GB não cabe nos ~29,7 GB de RAM+VRAM. Se a tabela Engram de ~20,5 B parâmetros não couber em SSD com cache de 4 MiB sem travar, o PC trava. Mitigação: leitura sob demanda, só camada 2, cache das linhas mais usadas.
3. **Nenhum método publicado num MoE de 35 B com a receita completa:** o QUASAR não cobre especialistas nem roteador; o Swift-Qwen4 não publica a receita; o SelfForge não publica custos. Se a extensão ao MoE falhar, o 4 bits perde qualidade sem aviso. Mitigação: 81.1 primeiro, 81.2 como alarme, 81.6 devolvendo 8 bits às partes frágeis.
4. **Português:** a destilação pode piorar o português se os dados forem só em inglês. Mitigação: corpus dourado em português (68.1) como portão.
5. **Custos de nuvem são estimativas:** 8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400 — palpite do modelo, não do artigo. Mitigação: uma rodada pequena primeiro.
6. **Velocidade não medida:** nenhum número de velocidade foi medido no PC do usuário. Os 5–6 tok/s em streaming puro de flash e 8,76 tok/s com 1,8 GB/tok de RAM são de outro hardware. O teto de ~3–6 tok/s se os pesos vierem só do NVMe é derivado, não medido.

## Adendo — professores GhostCLI e como cada um entra

- **Opus 5.5 / 5.6:** gerar dados (traços de código/depuração, casos de falha) e julgar por evidência (nota 0–10 só sobre rubrica escrita, com `ground` obrigatório e refutação válida).
- **Fable 5.2:** revisar (revisão de PRs, sem receber a defesa do autor) e destilar estilo; juiz de segunda opinião no `zylos-panel`.
- **Sonnet 5.5:** gerar dados (traços de agente) e revisar spec; juiz de qualidade.
- **GPT-6 Astra:** julgar por evidência e revisar planos; juiz de custo/qualidade.

Regra de ouro: **juiz ≠ gerador** — quem gerou não avalia. A constituição que os professores herdam: prova por artefato, nada simulado, revisão por outro modelo, juiz por evidência, trava de teste, mordida e sigilo.

**O que medimos para provar que chegamos ao estado da arte:** PPL/KLD contra o modelo original, holdout pareado com intervalo de confiança, 0 regressões nos 240 de regressão, português como portão de qualidade, tokens/s medido no PC, e os critérios 81.1–81.8 acima. Sem isso, "estado da arte" é promessa, não fato.

**Nota sobre as propostas:** 2 das 5 propostas vieram com revisão independente de veredito ERRO_GRAVE (a de `nvidia/nemotron-3.5-super-120b-a12b` e a de `poolside/laguna-xs-2.1`). Nenhum fato ou número refutado pela revisão foi usado como base nesta ata.

— claude-fable-5.2 via GhostCLI · entrada 36138 / saída 3609 tokens
