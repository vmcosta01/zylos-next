# PLANO FINAL — O nosso Qwen4-35B-A3B em 4 bits

## (1) Resumo em 10 linhas

1. O alvo não é "um modelo que cabe no PC": é o **nosso próprio Qwen4-35B-A3B em 4 bits**, com motor próprio em Rust.
2. Primeiro o motor se confere sozinho (fase F81, 8 itens): um gabarito lento em Rust prova que cada conta está certa antes de qualquer otimização.
3. Depois comprimimos o modelo em 4 bits na nuvem, aprendendo com o original em 16 bits (método QUASAR, estendido aos especialistas; o roteador fica congelado na primeira rodada).
4. Depois ensinamos português, ferramentas e o estilo do zylos sem esquecer o resto (método SDS), e depois fazemos o modelo pensar menos sem errar mais (método AES).
5. Por fim, o modelo melhora sozinho à noite, com portões: só vira a versão oficial se passar em 60 tarefas + 240 de regressão.
6. Os professores são os modelos da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra): geram dados, destilam e julgam — mas quem decide é a medição no PC do usuário.
7. O candidato prioritário (banyohavlusu23) entra na bancada como adversário: ele não publicou nenhum benchmark; nós publicamos tudo.
8. A placa de 6 GB só é usada por um processo por vez, com trava e folga de 512 MB — porque ela já causou tela azul.
9. A tabela Engram (~20,5 bilhões de parâmetros) começa no SSD, lida sob demanda; o lugar definitivo sai do teste da Fase 4.
10. Nenhum ganho de velocidade conta até ser medido no i5-13420H: números de outros computadores são ponto de partida, não promessa.

## (2) A ordem das fases

**Fase 0 — Fechar a conta (2 dias).** Abrir o `config.json` oficial do Qwen4 e confirmar: 40 camadas (30 recorrentes + 10 de atenção esparsa), 256 especialistas por camada, ~3 bilhões ativos por token, tabela Engram só na camada 2. Entrega: orçamento de memória fechado em papel, sem palpite — a tabela de bytes por parte (metas em disco: corpo ≤ 22 GB e tabela Engram separada de ~11,52 GB) e o que fica em RAM, SSD e placa.

**Fase 1 — F81.1, o gabarito (5 dias).** Versão lenta e simples das contas do Qwen4 em Rust, só para conferir. É a **segunda referência de paridade, ao lado do loopy**. Entrega: gabarito que aponta a primeira camada errada quando colocamos um erro de propósito.

**Fase 2 — Alarmes (5 dias).** F81.2 (alarme palavra por palavra: compara as 32 próximas palavras antes e depois de cada mudança) e F81.3 (conversa limpa: a mesma pergunta duas vezes seguidas dá a mesma resposta). Entrega: dois testes que reprovaram um erro plantado de propósito.

**Fase 3 — Motor (7 dias).** F81.4 (planejador do que vai para a placa, com folga de 512 MB) e F81.8 (arquivo que não se estraga: grava num provisório e troca de uma vez só). Entrega: motor Rust rodando o Qwen4 em 4 bits no PC do usuário, com trava de um processo por vez. **A placa começa desligada** e só é usada quando o usuário liberar; se ela falhar, o motor passa para a CPU e não tenta de novo até reiniciar. Os especialistas pouco usados vêm do SSD sob demanda: isso é o padrão, não a exceção. O caminho da CPU usa `maddubs` (AVX2), não `dpbusd` (AVX-512 VNNI, que o i5-13420H não tem).

**Fase 4 — Ablação da Engram (2 dias).** Portão antes da busca de bits: medir o modelo com a tabela ligada, desligada, em RAM e no SSD. Entrega: decisão de onde a tabela fica, com número medido no PC. Se desligada ela não piorar nem a qualidade nem a velocidade, as fases seguintes usam a versão sem ela. É acréscimo do conselho e não faz parte dos 22 dias da F81.

**Fase 5 — Busca de bits (4 dias).** F81.6: programa que testa quais partes aguentam 4 bits e quais precisam de 8. Base: um Q4_K_M feito por nós a partir do original em 16 bits, com imatrix própria (inglês e português). A busca inclui `ple_conv1d`, `ssm_beta` e `ssm_alpha`, que começam em 16 bits. Entrega: receita de bits por parte, com arquivo no máximo 10% maior que o 4 bits por igual. **Esta fase vem antes da nuvem**: é ela que alimenta a receita de compressão, não um passo posterior.

**Fase 6 — Compressão na nuvem (12–36 horas de GPU).** Etapa A (QUASAR estendido ao MoE), com o **roteador congelado em 8 bits** na primeira rodada; destravar depois, só se a 81.6 mostrar ganho. Começa com rodada pequena (~100 milhões de tokens) antes de gastar o orçamento cheio (8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, US$ 150–400 — estimativa, não fato). Entrega: Qwen4 em 4 bits com KLD ≤ 0,035 contra o original, medido no protocolo de 64 janelas × 512 tokens, logits fp32, e relativo ao piso de ruído do nosso próprio harness (nas atas, BF16 contra si mesmo: KLD 0,0149, top-1 95,20%; mediremos o nosso). Também reprova se menos de 95% dos tokens escolherem os mesmos especialistas que o original.

**Fase 7 — Ensinar (SDS + AES).** Professores da GhostCLI geram dados; o aluno gera sozinho e aprende com o que escreveu. Entrega: modelo em português, com ferramentas e raciocínio curto, sem perder a nota em matemática. Teste por professor: tirar os dados de um professor tem de piorar a parte que ele ensina; se não piorar, ele sai. O destilado pequeno da faixa (A) é treinado aqui, com a mesma receita, e é aposta. SDS e AES: reimplementar pela descrição dos artigos, sem copiar código, porque a licença não está confirmada. SoloSpec: ligar e desligar adaptadores a cada passada, sem recarregar o modelo; reprova se, com o adaptador desligado, a resposta mudar.

**Fase 8 — Rascunho e leitura longa (4 dias).** F81.5 (regra justa para ligar ou desligar o rascunho MTP, pela velocidade medida) e F81.7 (agrupar palavras por especialista para ler textos longos mais rápido). **O rascunho se mede depois da AES**, porque a AES corta metade dos tokens e muda o que o rascunho precisa prever. Entrega: leitura de 8 mil palavras pelo menos 15% mais rápida — ou o item é descartado. Teste extra: quando o rascunho é rejeitado, o estado das 30 camadas recorrentes volta ao ponto certo e a resposta sai igual à sem rascunho; se não sair, o rascunho fica desligado.

**Fase 9 — Laço noturno (SelfForge).** O modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), e só promove se passar nos portões. Entrega: versão final publicada, com cartão de avaliação completo. O LoopRes entra aqui como segunda rodada de treino da Etapa D, só nas 10 camadas de atenção (repetir as 30 recorrentes custa caro demais na CPU). Teste decisivo: mesmos pesos, dados e semente, laço ligado e desligado, 20 ou mais prompts por tarefa; sem ganho acima da variação normal, sai do plano.

### Como a F81 reforça a F68

| Item | O que é | Ligação com a F68 |
|---|---|---|
| 81.1 | Gabarito do Qwen4 em Rust | Segunda referência de paridade, ao lado do loopy |
| 81.2 | Alarme palavra por palavra | Item próprio da F81; amplia a bancada (68.1) |
| 81.3 | Conversa limpa | Item próprio da F81 |
| 81.4 | Planejador da placa | Reforça 68.5 e 68.10 |
| 81.5 | Regra justa do rascunho | Reforça 68.8 |
| 81.6 | Busca de bits por parte | Reforça 68.3 |
| 81.7 | Leitura longa | Item próprio da F81 |
| 81.8 | Arquivo que não se estraga | Reforça 68.4 |

**Total estimado:** ~22 dias da F81 + 2 da Fase 0 + 2 da Fase 4 + nuvem e treino. Os dias são estimativas; as buscas de bits podem levar horas de PC cada.

## (3) Tabela por faixas de máquina
| Faixa | O que roda | Tamanho | Velocidade esperada | Qualidade esperada |
|---|---|---|---|---|
| **(A) 8 GB de RAM, sem placa** | O Qwen4 completo **não cabe**. Roda um destilado nosso, pequeno (1,5–4 B), treinado na Fase 7. O gabarito em miniatura e a ferramenta de arquivo também rodam aqui. | 1–2,5 GB | Não medida | Aposta: decisão e tarefas curtas; não é o Qwen4 |
| **(B) 16 GB, sem placa ou placa pequena** | **Experimental.** Qwen4 em 4 bits com a tabela Engram e boa parte dos especialistas lidos do SSD a cada uso. | ≤ 22 GB do corpo + ~11,52 GB da tabela, em disco | Escrita: estimativa das atas de 1–2 tok/s, não medida | A mesma do modelo da (C), se rodar de forma aceitável |
| **(C) 24 GB + placa de 6 GB (PC do usuário)** | O alvo. Corpo parte em RAM e parte no SSD, Engram no SSD com cache, conversa em q8_0, um processo por vez, placa desligada até ser liberada. | ≤ 22 GB do corpo + ~11,52 GB da tabela, em disco | Escrita medida em 19/12 (só CPU, Q4_K_M do QUASAR): 10,8 / 10,0 / 7,0 / 6,0 tok/s com 0 / 2k / 8k / 16k de contexto; 15 e 25 tok/s nunca foram atingidos. O piso parte desses números | KLD ≤ 0,035; GPQA ≥ 81,8%; português como portão |
| **(D) 32–64 GB, placa de 12–24 GB** | Tudo da (C), com mais partes em RAM e na placa. Roda a bancada completa e ajustes leves; **o treino pesado continua na nuvem**. | Igual em disco; inteiro na memória a partir de ~40 GB somados | Maior que a (C), não medida | A mesma do modelo da (C) |

**Conta de memória da faixa (C) — hipótese a validar na Fase 0:**

- **Em disco:** 56,8 B de parâmetros, dos quais ~20,5 B na tabela Engram. O corpo tem ~36,3 B: ~18,2 GB se tudo fosse 4 bits, até 22 GB com as partes frágeis em 8 bits. Com a tabela (~11,52 GB), são até ~33,5 GB. Para comparar, o Q4_K_M publicado tem 23,66 GB sem a tabela.
- **Em RAM (23,7 GB):** o corpo de 22 GB **não cabe inteiro com folga**. Proposta: 5 GB livres para Windows e programas, 2 GB para a conversa, o estado e o cache da tabela, e no máximo ~16,7 GB do corpo. 5 + 2 + 16,7 = 23,7 GB.
- **No SSD:** a tabela e os especialistas pouco usados (~5,3 GB do corpo), trazidos quando pedidos. Com a placa liberada, até 5,5 GB dos mais usados podem ir para ela.
- Se a medição mostrar que isso fica lento demais, as saídas são menos bits nos especialistas ou poda, sempre com o alarme 81.2 como juiz.

**Fato vs. aposta:** medido — 40 camadas, 256 especialistas, ~3 B ativos, tabela ~20,5 B na camada 2, 16 leituras por token, estado recorrente ~60 MB, KV ~10,7 KiB/token em q8_0. Medido também — a escrita só na CPU do PC do usuário (10,8 tok/s sem contexto, 6,0 com 16k; ver `medicoes-68-2.md`). Aposta — o ganho com a placa de vídeo, o custo da tabela no NVMe, e se o rascunho MTP ajuda (na CPU, 86% de aproveitamento ainda deixou o modelo mais lento).

## (4) As 5 melhores variantes publicadas contra as quais mediremos
| Variante | Número dela | O que medimos contra ela |
|---|---|---|
| **Candidato prioritário** — banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados CC-BY-4.0; GGUF sem a tabela Engram, via `--ple`; KV q8_0) | **Sem nenhum benchmark no cartão** | **Destilação:** traços próprios via GhostCLI, vários professores, português, mais tensores treinados, avaliação publicada |
| **QUASAR-QAT Q4_K_M** | GPQA 81,8% (empata com o original); KLD 0,0554 (Wiki-512) / 0,0345 (Chat); top-1 94,76% | **Compressão:** KLD ≤ 0,035 e top-1 ≥ 95,0% vs. BF16, com os dois medidos no nosso protocolo |
| **Swift-Qwen4** | Terminal-Bench 70,1% → ~77,1% com 48% menos tokens; MMLU-Pro 84,9 → 84,5 | ≥30% menos tokens de raciocínio com nota igual ou maior |
| **Unsloth UD-IQ4_XS** | 20,5 GB; KLD 0,0532; 95,2% de acurácia (300 perguntas × 4 amostras) | KLD ≤ 0,035 e corpo ≤ 22 GB (tabela Engram separada) |
| **Yanyun233 Q4-Mixed (PLE-Q8)** | KLD 0,00746–0,01177 por domínio; top-1 até 98,61%; BFCL 92,00%; HumanEval+ 89,02% | Teto de qualidade: a busca de bits (81.6) tenta igualar sem pagar 8 bits em tudo |

**O que a meta de KLD vence (menor é melhor):** 0,035 fica abaixo do UD-Q4_K_XL (0,0375), do UD-IQ4_XS (0,0532) e do QUASAR em Wiki (0,0554). **Não** vence o QUASAR em conversa (0,0345), o LookAtMyQuant (0,0315) nem o Yanyun233 (0,00746–0,01177). Depois de atingi-la, a busca 81.6 tenta 0,030. São números de bancadas diferentes: só vale a comparação refeita na nossa.

**Regra de ouro:** o piso de ruído (BF16 contra si mesmo: KLD 0,0149, top-1 95,20%) é a régua. Diferença abaixo disso é ruído, não vitória. "Melhor que todas as variantes" não é assinado — o que se assina: "melhor que o candidato e que o Q4_K_M, medido e publicado".

## (5) O que fica para teste e o critério de cada teste

1. **81.1 Gabarito:** erro posto de propósito é apontado na camada certa; cada peça bate com erro ≤ 0,001. Falha se apontar a camada errada.
2. **81.2 Alarme:** reprova se a lista das 32 próximas palavras mudar além do limite, se o texto se separar antes da 8ª palavra, se entrar em repetição, se a velocidade cair > 7% ou a memória crescer > 256 MB. Duas execuções da mesma versão passam sem aviso; compressão exagerada de propósito é reprovada.
3. **81.3 Conversa limpa:** mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta. Falha se sobrar algo da primeira.
4. **81.4 Planejador:** nenhum plano simulado invade a folga de 512 MB; uso real da placa no máximo 10% diferente do previsto.
5. **81.5 Rascunho:** 20 perguntas repetidas não disparam alarme; piora de 10 pontos posta de propósito dispara. Só reprova se a queda passar de 5 pontos ou da variação normal, o que for maior.
6. **81.6 Busca de bits:** receita muda menos as respostas que o 4 bits por igual, com arquivo no máximo 10% maior.
7. **81.7 Leitura longa:** leitura de 8 mil palavras pelo menos 15% mais rápida no PC, com as mesmas respostas. Se não ganhar, o item é descartado.
8. **81.8 Arquivo seguro:** interromper a gravação em vários pontos, inclusive na troca, sempre deixa um arquivo inteiro e utilizável.
9. **Falsificador principal:** mesmo lote de 512 prompts, BF16 vs. nosso 4 bits, McNemar pareado. Se vencermos em KLD e perdermos no corpus de português selado ou em código, **não é estado da arte — é só compressão melhor**. Publicamos mesmo se der ruim.
10. **Portões SelfForge:** 60 tarefas + 240 de regressão; promoção só com zero regressões.
11. **Cabeça de decisão:** ECE < 0,05 por tarefa; bater o candidato prioritário em português; o Decision Index 68,09 é de outro modelo e serve só de referência; abstenção correta ≥ 90% dos casos "não sei".
12. **Decompilador:** em binários sem símbolos (stripped) e com um conjunto de teste novo, que o modelo não viu; re-executabilidade pass@1 ≥ 86,3% e pass@100 = 93% no HumanEval-Decompile; reprova se compilar sem corrigir (91–99% compilam, 0% corretos só compilando).
## (6) Maiores riscos

1. **Tela azul da RTX 3050:** a placa já causou tela azul. Trava de um processo por vez e folga de 512 MB são obrigatórias; se travar, priorizar CPU.
2. **Tabela Engram no SSD:** ~20,5 B de parâmetros (~10 GB a 4 bits) só na camada 2, 16 leituras por token. Se o cache de linhas quentes falhar, o modelo fica lento demais — e a compressão dos especialistas não resolve.
3. **Nenhum método publicado em MoE de 35 B:** o QUASAR só cobre atenção e MLP densos; especialistas e roteador são extensão nossa, sem garantia. Mitigação: rodada pequena de nuvem antes de gastar o orçamento.
4. **Português:** destilação só em inglês pode piorar o português sem quebrar o resto. O corpus dourado em português (68.1) entra como portão, não como bônus.
5. **Rascunho que atrasa:** na CPU, 86% de aceitação ainda deixou o modelo mais lento. A velocidade decide ligar ou não, não a aceitação.
6. **Números de outros computadores:** todos vêm de RTX 3090/4090/5090, H100, B200, A100. Nenhum desses números foi medido no i5-13420H + RTX 3050; deste PC só há a medição própria só na CPU (19/12), e a medição com a placa está sendo refeita. Ganho de velocidade só conta se a medição no PC confirmar.

## (7) Decisões que o usuário precisa tomar

1. Aprovar a ordem: conferência (F81) → tabela Engram → busca de bits → compressão → ensino → rascunho e leitura → laço noturno?
2. Autorizar uma rodada pequena de nuvem (~US$ 30–50, estimativa) antes do orçamento cheio (US$ 150–400, estimativa)?
3. Quando liberar a placa de vídeo, que hoje está proibida?
4. O português é portão obrigatório, mesmo que custe mais tempo?

Já decidido pelo conselho, salvo se o usuário discordar: um processo por vez na placa; roteador congelado em 8 bits na primeira rodada; LoopRes só no treino; candidato prioritário como adversário, não como base.

---

## Como cada professor da GhostCLI entra (e o que medimos)

Regra: **quem gera um dado nunca julga esse dado.**

- **Fable 5.2:** gera traços de código e depuração. Medimos com HumanEval+, MBPP+ e LiveCodeBench.
- **Sonnet 5.5:** gera dados de português e estilo. Medimos vazamento de idioma (meta: 0%) e o corpus de português.
- **GPT-6 Astra:** gera raciocínio e matemática, e julga o que Fable e Sonnet geraram.
- **Opus 5.6:** não gera dados de treino. É o juiz-chefe: julga os três e recomenda a promoção nos portões. Quem decide é a medição.

**Prova de estado da arte:** tabela pública com KLD/PPL vs. BF16, GPQA, GSM8K, HumanEval, BFCL, corpus de português selado, tokens por tarefa (AES), tok/s medido no PC real, pico de RAM/VRAM e portões 60 + 240 — tudo com intervalo de confiança e comparação pareada. Sem essa tabela, "estado da arte" é só manchete.

**Ferramentas do motor:** cabeça de decisão de um único forward (zero tokens de saída) sobre o hidden state, com `choice`/`noul`/`score` — não um modelo separado. Decompilador em três camadas: determinística (desmontar, SSA, grafo de chamadas) → refinamento pelo Qwen4 em modo `-Ref` → verificação por execução (recompilar e rodar contra o binário original). Formato próprio de arquivo: cabeçalho versionado, índice por tensor, `manifest.json` com SHA-256, PLE separada, cirurgia de tensores (só os alvos mudam, resto byte a byte).

## O que mudou após as conferências

1. A busca de bits (81.6) passou para antes da nuvem, com um Q4_K_M feito por nós como base.
2. O rascunho (81.5) passou para depois da AES.
3. O LoopRes entrou só no treino, com teste decisivo e motivo.
4. Entrou o teste da tabela Engram (Fase 4) antes da busca de bits.
5. A conta de memória foi refeita, separando disco de RAM e deixando folga para o Windows.
6. A meta de KLD agora diz quais variantes vence e quais não vence. Uma das conferências dizia que 0,035 perde para 0,0375; é o contrário, porque em KLD o menor é melhor.
7. As metas de 15 e 25 tok/s deixaram de ser piso: nenhuma foi medida.
8. As faixas de 8, 16 e 32–64 GB ficaram mais realistas.
9. O roteador ficou congelado na primeira rodada, e entrou a concordância de especialistas como critério.
10. Entraram a cabeça de decisão, o decompilador e o formato próprio de arquivo.
11. SDS e AES serão reimplementados, sem copiar código.
12. Os papéis dos professores foram separados: quem gera não julga.
13. A CPU usa `maddubs`, não `dpbusd`.
14. Entrou a tabela que liga a F81 à F68.

## Pendências que o conselho não fechou

A última conferência ainda deu **CORRIGIR**, por falta de detalhes, não por erro de direção. Depois dela entraram a base própria da busca de bits, os tensores em 16 bits, a imatrix, a volta do estado no rascunho e o SoloSpec; essas inclusões não passaram por nova conferência. Falta definir, antes de programar cada fase:

1. Fase 0: o que fazer se o corpo passar de 22 GB em disco.
2. Fase 3: quanto custa ler ~5,3 GB do corpo no SSD.
3. Fase 4: quanta piora conta como "piorou" ao desligar a tabela Engram.
4. Fase 7: quanta piora prova que um professor ajuda, e o limite de perda no português.
5. Fase 9: em que prova e com quantos pontos o LoopRes conta como ganho.

## Decisão do Victor (23/12/2026, 18:44Z)

Plano aprovado, com o **português obrigatório**: o modelo só é aprovado se passar no corpus dourado em português. Os números de aprovado/reprovado abaixo vêm da quinta conferência (`.motor-q4/conselho/01-conferencia.md` no ramo da pesquisa) e fecham as 5 pendências. O gasto na nuvem (Fase 6) volta ao Victor para um sim explícito ao fim da Fase 5.

## Critérios adotados (fecham as pendências)

1. **Fase 0, corpo:** a meta de 22 GB é **em disco**. No PC de 23,7 GB, ficam no máximo 16,7 GB do corpo na RAM e o resto vem do SSD. Se o corpo passar de 22 GB em disco, a Fase 5 reduz os bits dos especialistas até caber.
2. **Fase 3, custo do SSD:** medido no PC com a bancada. Se a geração cair mais de 30% em relação ao corpo inteiro na RAM, entram menos bits nos especialistas ou poda, sempre julgados pelo alarme 81.2.
3. **Fase 4, tabela Engram:** a versão sem a tabela é **reprovada** se o KLD subir mais de 0,005, se o corpus de português perder 1 ponto ou mais, ou se a velocidade cair mais de 10% em relação à versão com a tabela.
4. **Fase 7, professores e português:** um professor fica se, sem os dados dele, a métrica dele piorar 1 ponto ou mais, ou mais que a variação normal. O português reprova se a perplexidade no corpus dourado subir mais de 2% em relação à base ou se os acertos caírem.
5. **Fase 9, LoopRes e laço noturno:** conta como ganho subir 1 ponto ou mais no GPQA, ou 2 pontos ou mais no Terminal-Bench, com intervalo de 95% que não cruza zero. Sem ganho, o modelo final é o da Fase 7.
6. **Extras da conferência:**
   - a Fase 5 decide os bits de todos os tensores, inclusive do roteador;
   - a Fase 6 só congela o roteador se a 81.6 indicar 8 bits e baixa sensibilidade;
   - a Fase 8 testa que, depois de um rascunho rejeitado, o estado das 30 camadas recorrentes volta ao ponto certo;
   - antes da Fase 7, conferir a licença dos artigos SDS e AES.

## Revisão sem NVIDIA (23/12)

O Victor decidiu parar de usar os modelos vindos da API da NVIDIA, porque erravam muito. O Fable 5.2 releu as 17 atas e o plano final, procurando decisões apoiadas só num membro NVIDIA. O plano final não tinha nenhuma. Nas atas, 16 pontos dependiam só da opinião do Qwen4-35B-A3B servido pela NVIDIA. Eles foram votados de novo por Opus 5.5, GPTAstra e Sonnet 5.5, e o Fable decidiu cada um.

| # | Ponto | Decisão |
|---|---|---|
| 1 | Ablação da tabela Engram antes de fixar o padrão; bits da tabela saem da busca de bits | Mantido |
| 2 | Roteadores congelados na 1ª rodada | Mudado: congelar só na 1ª rodada e destravar depois, medindo deriva e especialistas mortos |
| 3 | Ordem: gabarito → alarmes → planejador → leitura longa e busca de bits → MTP | Mantido |
| 4 | Três reprovações que encerram uma linha (professor, 4 bits, português) | Mantido |
| 5 | Concordância de roteamento como métrica principal | Mudado: vira diagnóstico; manda a qualidade em português e a perplexidade |
| 6 | Engram opcional; tabela 4× menor só se passar no portão | Mantido |
| 7 | Poda medida no corpus em português | Mudado: poda por frequência e importância no corpus em português, com baixo posto nos fracos |
| 8 | SDS antes de AES, ordem fixa | Mudado: a ordem não é fixa; AES pode vir antes se o rascunho já estiver pronto |
| 9 | Sem a tabela são ~36 B parâmetros; sem poda pode não caber na menor faixa | Mantido |
| 10 | Poda só no fim e só se a memória exigir | Mantido |
| 11 | Cabeça MTP ocupa ~0,37 GiB de VRAM e entra no planejador | Mantido |
| 12 | Portão do MTP no PC é tokens/s medido | Mantido |
| 13 | MTP medido só depois do AES | Mudado: pode ser medido antes, com o rascunho treinado e o estado controlado |
| 14 | O difícil do MTP é desfazer o estado das 30 camadas GDN | Mantido |
| 15 | Tabela Engram como rascunhador grátis | Mudado: tem custo de acesso e integração; medir antes |
| 16 | Treinar a cabeça MTP já em 4 bits | Mudado: treinar em BF16 e quantizar depois |

Votos: Opus mudaria 1, 2, 5, 8, 13, 15 e 16; Sonnet mudaria 1, 2, 5, 7, 8, 13, 15 e 16; GPTAstra manteve todos. Nenhum desses pontos muda a ordem das fases já aprovada nem os critérios numéricos.
