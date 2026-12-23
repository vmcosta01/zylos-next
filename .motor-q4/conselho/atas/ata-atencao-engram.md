# ATA — Atenção híbrida e tabela Engram do nosso Qwen4

## (1) DECISÃO e motivo

**Decisão: construir o motor em Rust puro, com gabarito próprio (81.1) antes de qualquer otimização, e transformar o nosso Qwen4-35B-A3B em 4 bits com precisão mista por parte — roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits; `ple_conv1d` e `ssm_beta`/`ssm_alpha` em BF16 — usando a tabela Engram no SSD, com planejador de placa (81.4) e busca automática de bits (81.6).**

Motivo: o modelo tem 40 camadas — 30 de Gated DeltaNet (estado fixo, sem KV cache) e 10 de atenção esparsa QSA com indexador top-2048 — e a tabela Engram vive só na camada 2, com ~20,5 B de parâmetros e 16 leituras por token. Nenhum benchmark publicado mede esse modelo no PC do usuário (i5-13420H, 23,7 GB, RTX 3050 6 GB, NVMe). Logo, não dá para copiar velocidade de outro hardware: primeiro provamos que a conta está certa (gabarito), depois decidimos onde cada parte fica e quantos bits ela aguenta. O alvo não é "caber no PC", é transformar o nosso Qwen4.
## (2) De quem copiamos e licença

- **LiteRT (Google, Apache 2.0)** — referências de conferência do Qwen4 (`ple_tail.h`, `*_reference.h`, `qwen4_artifact.cc`), `moe_placement.h` e `auto_quant`. Só referência: é C++, não entra no motor Rust.
- **llama.cpp (MIT)** — caminho `--ple` / `-ot per_layer_token_embd=CPU` + `--lazy-mode on` + `--load-mode mmap`: tabela lida linha a linha do SSD, 0 MB de VRAM para a tabela. Referência de medição, não motor de destino.
- **QUASAR-QAT (Apache-2.0)** — destilação com o modelo original como professor, corte por grupo de 128 pesos entre 15 opções. Base da Etapa A; estender ao MoE (especialistas e roteador, que o original não cobre).
- **SDS (2608.07935) e AES (2611.11901)** — Etapas B e C: destilação on-policy com freio (mantém 93% da nota em matemática difícil, contra 53% do treino comum) e encurtamento do raciocínio (47% menos tokens, nota igual ou maior).
- **SelfForge (Apache-2.0)** — laço com portões (60 tarefas + 240 de regressão), LoRA rank 64. Base da Etapa D.
- **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0; dados CC-BY-4.0)** — candidato prioritário, referência de arquitetura.
- **loyal-6gb (MIT)** — rotação Hadamard antes de comprimir, opcional.

## (3) Número-alvo e contra qual variante

**Alvo de qualidade: igualar ou superar o IQ4_NL publicado (erro 0,0758 vs. BF16) e o Q8_0 (erro 0,0053), com pico de RAM ≤ 23,7 GB.** O BF16 da Unsloth (40,96 GB, erro 0) é o teto, mas não cabe.

**Contra o candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`: LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados DSFFGFG456/fable-5-coding-and-debugging-traces, GGUF sem a tabela Engram (vai a parte via `--ple`), KV q8_0, **sem benchmarks no cartão**. Ele entra no top-5 da bancada. Fazemos melhor com: traços próprios via GhostCLI, vários professores, português, mais tensores treinados e avaliação publicada. O Q4_K_M do QUASAR (empata com o original no GPQA, 81,8%) é referência de qualidade, não adversário principal.

## (4) DIVERGÊNCIAS: quem discordou e por que, e se muda algo**claude-opus-5-5 (proposta 0):** discorda de tratar `flash-linear-attention` como ganho garantido — exige SM90+ e CUDA ≥12.8; a RTX 3050 é SM86 (Ampere), então não roda. **Muda:** o ganho vem do 81.7 (agrupamento por especialista), não de kernel novo.

**qwen/qwen4-35b-a3b (proposta 1):** discorda de "PLE em RAM é melhor que GPU" (IcPick: 295,5 vs. 292,4 tok/s, ~1%) — no PC do usuário, 21,76 GB em Q8_0 não cabem junto com os especialistas; lugar importa. Discorda de presumir `ple_conv1d`/`ssm_beta`/`ssm_alpha` em BF16 sem ablação. **Muda:** bits viram saída do 81.6, não decisão prévia; e a ablação da tabela (desligada vs. RAM vs. SSD) vira experimento primeiro.
**poolside/laguna-xs-2.1 (proposta 2):** discorda do dossiê sobre o LiteRT — concorda que não deve ser usado direto, mas defende copiar a lógica (`moe_placement.h`, `auto_quant`). **Não muda:** já estava decidido; reforça que é referência, não dependência.

**claude-sonnet-5-5 (proposta 3):** discorda de tratar a atenção híbrida como detalhe de kernel — são três problemas separados (Gated DeltaNet, QSA, Engram), cada um com gabarito e orçamento de bits próprios. **Muda:** estrutura do 81.1 e do 81.6.

**gpt-6-astra (proposta 4):** discorda de copiar um motor pronto — construir o nosso em Rust, com gabarito próprio, e só depois destilar. **Não muda:** já era a decisão; reforça a ordem.## (5) O que fica para TESTE na bancada antes de decidir de vez, com o critério

1. **81.1 Gabarito:** erro posto de propósito (ex.: top-2047 em vez de 2048) tem de ser apontado na camada certa; cada peça bate com erro ≤ 0,001. Especialistas conferidos em teste separado (o gabarito do Google não inclui especialistas).
2. **81.2 Alarme palavra por palavra:** reprova se a lista das 32 próximas palavras mudar além do limite, se o texto se separar antes da 8ª palavra, se entrar em repetição, se a velocidade cair > 7% ou a memória crescer > 256 MB.
3. **81.3 Conversa limpa:** mesma pergunta em duas conversas seguidas, sem fechar o programa, exige resposta idêntica.
4. **81.4 Planejador:** nenhum plano simulado invade a folga de 512 MB; uso real no máximo 10% diferente do previsto.
5. **81.5 Rascunho:** 20 perguntas repetidas não disparam alarme; queda de 10 pontos posta de propósito dispara. Na CPU, 86% de aceitação ainda deixou o modelo mais lento — a velocidade decide, não a aceitação.
6. **81.6 Busca de bits:** receita muda menos as respostas que 4 bits por igual, com arquivo no máximo 10% maior.
7. **81.7 Leitura agrupada:** leitura de 8 mil tokens ≥ 15% mais rápida no PC do usuário, com as mesmas respostas.
8. **81.8 Arquivo seguro:** interromper a gravação em vários pontos sempre deixa um arquivo inteiro e utilizável.
**Fato medido vs. aposta:** medido — 30 camadas GDN + 10 QSA, 256 especialistas (8 ativos + 1 compartilhado), ~3 B ativos por token, tabela ~20,5 B na camada 2, 16 lookups/token (~1 KB/token), estado recorrente ~60 MiB, KV QSA 10,7 KiB/token em Q8_0 (~1,46 GB a 128K), IQ4_NL erro 0,0758, Q8_0 erro 0,0053, MTP do QUASAR 83% de aceitação / 3,46 tokens por passo. Aposta — qualquer tok/s no PC do usuário, custo de IOPS da tabela em NVMe, e que o `flash-linear-attention` ajude (não roda em SM86).

## (6) O que roda em cada faixa de máquina

- **(A) 8 GB de RAM, sem placa:** o Qwen4 completo não roda de forma útil. Roda o gabarito miniatura (81.1) e, no máximo, uma versão com offload agressivo para SSD, muito lenta. Serve para conferir contas, não para conversar.
- **(B) 16 GB, sem placa ou placa pequena:** Qwen4 em 4 bits com tabela no SSD, especialistas em 4 bits (ou 2–3 bits, onde o QUASAR mostra grande vantagem), `ple_conv1d`/`ssm_beta`/`ssm_alpha` em BF16, roteador e especialista compartilhado em 8 bits. Sem placa, decode lento; placa pequena recebe só os especialistas mais quentes.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** o alvo. Tabela Engram no SSD com cache, estado recorrente em RAM, 30 camadas GDN em CPU AVX2, 10 camadas QSA com indexador, planejador 81.4 decide o que vai para os 6 GB (folga de 512 MB), busca de bits 81.6, MTP como primeiro rascunhador. Modo "placa desligada" obrigatório até a conferência de disco passar.
- **(D) 32–64 GB, placa de 12–24 GB:** tabela em RAM ou VRAM (Q8_0), mais especialistas na placa, mais tensores em 8 bits, MTP mais agressivo. É aqui que rodam os laços de treino e avaliação (Etapas A–D) e a bancada que valida o que entregamos na faixa C.

## (7) Riscos no PC do usuário

1. **Tela azul da RTX 3050:** a placa já causou tela azul; só pode ser usada por uma trava, um processo por vez. O planejador (81.4) não pode encher os 6 GB — folga de 512 MB é obrigatória.
2. **IOPS da tabela:** 16 leituras de ~128 B por token no NVMe; nenhum benchmark publicado mede isso no i5-13420H. Se o cache falhar, a tabela vira gargalo.
3. **Estado recorrente + KV em 6 GB:** ~60 MiB de estado GDN junto com o KV das 10 camadas QSA nunca foi testado junto em 6 GB.
4. **Sem aceleração de placa para GDN:** `flash-linear-attention` não roda em SM86; o ganho vem de Rust puro e do 81.7.
5. **Português:** destilação só em inglês pode piorar o português — o corpus dourado em português (68.1) entra como portão.
6. **Arquivo de 20 GB+:** queda de energia no meio da gravação inutiliza o modelo — 81.8 (arquivo provisório + troca atômica) é pré-requisito, não refinamento.
## Professores GhostCLI — como cada um entra- **Opus:** gera dados de treino (SFT/DPO) e julga qualidade final.
- **Fable:** gera traços próprios de código e depuração (não os do candidato) e julga raciocínio.
- **Sonnet:** revisa código Rust do motor e gera traços de raciocínio intermediários.
- **GPT-6 Astra:** revisão independente e juiz nos portões do SelfForge.

**Prova de estado da arte:** PPL em português e inglês, tok/s no PC-alvo com tabela no SSD, taxa de aceitação do rascunho MTP, KLD vs. BF16 por camada, pico real de RAM/VRAM e regressão de qualidade após cada mudança de bits — tudo publicado, com baseline nomeado e reprodutível.

**Nota sobre as propostas:** 4 das 6 propostas vieram com REVISÃO INDEPENDENTE de veredito ERRO_GRAVE (claude-opus-5-5, claude-sonnet-5-5, poolside/laguna-xs-2.1 e qwen/qwen4-35b-a3b). Nenhum fato ou número refutado por essas revisões foi usado como base desta ata — apenas metas e opiniões dos conselheiros.

— claude-fable-5.2 via GhostCLI · entrada 24097 / saída 2915 tokens
