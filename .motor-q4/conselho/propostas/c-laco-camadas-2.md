<!-- modelo: claude-sonnet-5-5 -->
# Laço de camadas (LoopRes) — proposta para o nosso Qwen4

## 1. O que fazer

**Não usar o LoopRes como está.** Ele é um método de *treino* (prelude/core/coda, keys treináveis por saída de loop, janela W), não um truque de inferência — e o pacote dele não traz `configs/`, `data/` nem licença. O que copiamos é a ideia, adaptada ao nosso Qwen4 (35B, 30 camadas recorrentes Gated DeltaNet + 10 de atenção esparsa, 256 especialistas, tabela Engram de ~20,5B só na camada 2, cabeça MTP de 1 camada):

1. **81.1 primeiro:** gabarito em Rust, lento e simples, que roda a mesma entrada que o motor rápido e aponta a primeira camada que diverge. Sem isso, qualquer "ganho de loop" é chute.
2. **MTP antes de loop:** a cabeça MTP já dá 83% de aceitação e 3,46 tokens/passo. O laço de camadas só entra depois, e só onde a medição no PC confirmar ganho (regra 81.5: queda maior que a variação normal, não alarme de 1 corrida).
3. **Loop como treino, não como inferência:** prelude 1×, core em loop com keys treináveis por saída e janela W, coda lê o último passo — aplicado só às camadas de atenção esparsa (as 10), não às 30 recorrentes, onde o custo de reprocessar estado é alto demais para a CPU.
4. **81.6 para os bits:** em vez de 4 bits iguais, busca automática por parte (começa tudo em 4, devolve 8 bits às partes frágeis, mede com o alarme 81.2, desfaz o que não ajuda). Critério de pronto: arquivo no máximo 10% maior que o 4 bits uniforme, com respostas mais estáveis.
5. **81.4/81.7/81.8:** planejador de especialistas na placa (folga de 512 MB, custo de trazer da RAM), agrupamento de tokens por especialista (buscar uma vez só, blocos de até 256), e arquivo atômico (grava num provisório, troca numa operação só, confere primeiros/últimos 4 KB).

## 2. De quem copiar
- **LoopRes** (pesquisa, sem licença declarada no pacote — citar como referência, não copiar código): prelude/core/coda, keys treináveis, janela W.
- **LiteRT do Google** (Apache-2.0, commit bb5f52c3): gabarito de referência (81.1), alarme de piora palavra por palavra (81.2), teste de conversa limpa (81.3), planejador de especialistas (81.4), regra de aceitação do rascunho (81.5), busca de bits (81.6), agrupamento por especialista (81.7), arquivo atômico (81.8).
- **Swift-Qwen4** (Apache-2.0, gated): padrão de qualidade — Terminal-Bench 70,11% → 77,12% com −48,2% de tokens.
- **SelfForge** (sem licença declarada): laço de melhoria com portões (60 tarefas + 240 de regressão).
- **MoE++** (arXiv 2410.07348), **RIVET** (arXiv 2612.01990), **AcceptMoE** (arXiv 2608.02989): pular camadas FFN de baixo impacto, feedback do verificador, escolha automática de experts.

## 3. Número esperado e contra quem

O candidato prioritário — **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, via `--ple`; KV q8_0) — **não tem benchmarks no cartão**. Nosso alvo: bater o que ele entrega em português e em tarefas de agente, com avaliação publicada (GPQA-Diamond, Terminal-Bench 2.1, MMLU-Pro), não só "parece bom".Esperado, com ressalva de que é hipótese até medir no PC: **+29,1% sobre SFT no Qwen3-1.7B-Base a 2× de compute** é o número do LoopRes original — não prometemos isso no Qwen4; prometemos provar ou refutar com o 81.1/81.2. O ganho real do laço no nosso PC é **desconhecido** (81.7: leitura de 8 mil palavras hoje fica entre 31 e 46 palavras/s na CPU; meta: −15% de tempo).

## 4. Principal risco

**O laço custa velocidade e pode não compensar.** Na CPU, o LoopRes original já mostrou −46…−49% de tokens de raciocínio, mas ~1,8× mais lento em matemática e −24% tok/s a T=2. Se o laço rodar nas 30 camadas recorrentes, o estado (KV + estado DeltaNet) explode e o ganho some. Por isso: laço só nas 10 camadas de atenção, com portão de medição — se não ganhar, desliga (81.5).

## 5. Como provar na bancada
Critério que falha se o trabalho estiver errado: **81.2** — comparar a lista das 32 próximas palavras mais prováveis antes e depois de cada mudança; reprova se a lista muda além do limite, se o texto se separa antes da 8ª palavra, se entra em repetição, se a velocidade cai mais de 7% ou se a memória cresce mais de 256 MB. **81.3:** mesma pergunta em duas conversas seguidas, sem fechar o programa — resposta idêntica, senão sobrou estado. **81.1:** erro posto de propósito é apontado na camada certa. **81.6:** a receita de bits muda menos as respostas que o 4 bits uniforme, com arquivo ≤10% maior.

## 6. O que roda em cada faixa de máquina

| Faixa | O que roda |
|---|---|
| **A — 8 GB RAM, sem placa** | Só o núcleo: Qwen3.6/1.7B em 4 bits, sem Engram, sem MTP. Sem laço de camadas. |
| **B — 16 GB, sem placa ou placa pequena** | Qwen4 em 4 bits com tabela Engram no SSD (só camada 2, lida sob demanda), MTP ligado, laço só nas 10 camadas de atenção, com 81.5 decidindo ligar/desligar. |
| **C — 24 GB + RTX 3050 6 GB (o PC do usuário)** | O alvo: 35B com Engram no SSD, planejador 81.4 com folga de 512 MB, 81.7 agrupando especialistas, 81.8 arquivo atômico. |
| **D — 32–64 GB, placa 12–24 GB** | Tudo do C + laço completo (prelude/core/coda) nas 10 camadas de atenção, busca de bits 81.6 completa, e treino LoopRes/SDS/AES na nuvem. |

## Como os professores entram (GhostCLI)- **Fable 5.2-Flash:** gera dados (traços de codificação/debugging, CC-BY-4.0) e faz a leitura em massa; **Opus 5.5:** julga e revisa (8 apontamentos, todos tratados); **GPT-6 Astra e Sonnet:** professores de reserva para entradas menores (HTTP 524 com entrada grande).
- **Medimos:** GPQA-Diamond (thinking off, ordem original — loop 2× cheio deu 65/198 vs 81/198 single-pass, McNemar p=0,040), Terminal-Bench 2.1 (70,11% → 77,12% com −48,2% de tokens), MMLU-Pro (84,9 → 84,5). Estado da arte = bater esses três com avaliação publicada, não só no cartão do candidato.
**Regra de ouro:** ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.

— claude-sonnet-5-5 via GhostCLI · entrada 9276 / saída 1881 tokens
