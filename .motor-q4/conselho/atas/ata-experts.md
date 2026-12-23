# ATA — Conselho de Experts do Qwen4-35B-A3B

**Presidente:** Claude Fable 5.2 (Anthropic). **Tema:** experts. **5 de 12 convidados responderam; 4 não existem mais no catálogo.** **2 propostas vieram com revisão independente ERRO_GRAVE** (Nemotron-3.5-Super-VL-120B-A12B e Laguna-XS-2.1): nelas, nenhum fato ou número refutado pela revisão foi usado como base — só metas e opiniões.## 1. DECISÃO e motivo

**Decisão:** não podar experts. Manter os 256 por camada, comprimir por parte (busca automática de bits, 81.6) e usar o roteador como planejador de cache dinâmico (81.4), com o MTP interno como primeiro rascunhador (81.5) e o DFlash só como segundo, após medição. O alvo é o nosso próprio Qwen4-35B-A3B em 4 bits, motor e modelo, treinado com professores da GhostCLI.
**Motivo:** o dado mais forte do dossiê é que o top-10 de experts mais ativados é totalmente disjunto entre WikiText, GSM8K e HumanEval na camada 15 do Qwen3-30B-A3B — um cache fixo de "quentes" erra por tarefa. E no Qwen4, top-k=4 já custa 8–29 pontos de benchmark. Poda uniforme é o modo de falha; o Speed-D3 mantém os 256 intactos e fecha em 15,74 GB.

## 2. De quem copiamos e licença
- **QUASAR-QAT** (arXiv 2608.13966, código Apache-2.0): compressão por grupo de 128 pesos, 15 opções de "corte", destilação. Estender a especialistas e roteador, que o código original não cobre.
- **SDS** (arXiv 2608.07935) e **AES** (arXiv 2611.11901): destilação on-policy com freio (mantém 93% da nota em matemática difícil, contra 53% do treino comum) e raciocínio mais curto sem perder qualidade (47–48% menos tokens).
- **SelfForge:** laço noturno com portões (60 tarefas + 240 de regressão; Gen-3.2: 189/240 contra 174/240 do original, zero regressões). Adaptador LoRA rank 64. Não copiar a base "sem travas" da geração 4.
- **LiteRT** (google-ai-edge/litert, Apache-2.0): só como referência — gabarito (81.1), planejador (81.4), regra do rascunhador (81.5), busca de bits (81.6), agrupamento (81.7), arquivo seguro (81.8). Não entra no zylos: é C++, a casca Rust não usa a RTX 3050 pelo caminho NVIDIA.
- **Strata** (g001a/g001b, g023a): cache residente em RAM + VRAM, paginação assíncrona, `expert_file_reads=0` e `pswpin=0` medidos.- **llama.cpp** (MIT, w006): `--moe-cache-mib`, 131–138 tok/s em 24 GB de VRAM, 95 tok/s em 8 GB.
- **Edge0** (arXiv 2609.18063): prerouter prevê o roteamento um passo à frente, até +59% de throughput.
- **moe-offload / moecache:** prefetch pelo roteador (hit 84,3% → 94,7%; recall@10 de 83,6%, @16 de 94,1%) e predição por co-ativação (hit 79,6% → 85,3%).
- **Candidato prioritário:** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via --ple; KV q8_0; **sem benchmarks no cartão**).

## 3. Número-alvo e contra qual variante
**Alvo (a provar no PC, não promessa):** decode ≥ 25 tok/s no i5-13420H + RTX 3050 6 GB, com `expert_file_reads = 0` e uso real da placa dentro de 10% do previsto (81.4). Qualidade: não cair mais de 1 ponto contra o original em GPQA (o Q4_K_M do QUASAR empata em 81,8%) e não mais de 2 pontos em GSM8K e HumanEval. **Contra:** o candidato Fable-5 (rank 32, 1 época, sem benchmarks) e o Q4_K_M do QUASAR. Se o nosso não bater os dois na bancada 81.2, não é estado da arte — é só mais um GGUF.

## 4. DIVERGÊNCIAS

- **Nemotron-3.5-Super-VL-120B-A12B** (revisão ERRO_GRAVE): discordou de podar experts e de confiar no DFlash como segundo rascunhador sem medição. **Muda algo:** sim — reforça a decisão de manter os 256 e de tratar o DFlash como opcional até a medição.
- **Laguna-XS-2.1** (revisão ERRO_GRAVE): discordou do dossiê sobre o LiteRT ("não há ganho no PC"). **Muda algo:** não — a revisão mostrou que a discordância só repete o que o material já dizia; o LiteRT continua referência, não motor.
- **GPT-6 Astra:** discordou da Contradição 3 ("poda de 50% é segura", REAP 99,8% no Qwen2-57B-A14B). **Muda algo:** sim — no Qwen4, top-k=4 custa 8–29 pontos; poda uniforme é o modo de falha.
- **Sonnet 5.5:** discordou de "Strata é o melhor hoje" como conclusão. **Muda algo:** sim — o Strata mede 25 tok/s em hardware que não é o nosso; o melhor para nós é o que passar no 81.1 no i5-13420H.- **Opus 5.6:** concordou com o diagnóstico, mas tratou o problema como localidade (trazer o expert certo antes do token), não quantização. **Muda algo:** sim — coloca o 81.4 (planejador) antes da busca de bits.

## 5. O que fica para TESTE na bancada, com critério

- **81.1 (gabarito Rust, segunda referência ao lado do loopy):** motor e gabarito rodam a mesma entrada; o teste aponta a primeira camada divergente. Erro posto de propósito deve ser apontado na camada certa.
- **81.2 (alarme palavra por palavra):** comparar a lista das 32 próximas palavras antes e depois. Reprova se a lista mudar além do limite, se o texto se separar antes da oitava palavra, se houver repetição, se a velocidade cair >7% ou a memória crescer >256 MB. Duas execuções da mesma versão passam sem aviso; compressão exagerada de propósito reprova.
- **81.3 (conversa limpa):** mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta.
- **81.4 (planejador):** nenhum plano invade a folga de 512 MB; uso real da placa no máximo 10% diferente do previsto.
- **81.5 (regra justa do rascunhador):** 20 perguntas repetidas não disparam alarme; piora de 10 pontos posta de propósito dispara. Só reprova queda >5 pontos ou > variação normal (medida no nosso modelo).
- **81.6 (busca de bits):** receita muda menos as respostas que o 4 bits uniforme, medida pelo 81.2, com arquivo no máximo 10% maior.
- **81.7 (leitura longa):** leitura de 8 mil palavras ≥15% mais rápida no PC, com as mesmas respostas.
- **81.8 (arquivo que não se estraga):** interromper a gravação em vários pontos, inclusive na troca, sempre deixa arquivo inteiro e utilizável.

## 6. O que roda em cada faixa de máquina

- **(A) 8 GB de RAM, sem placa:** Qwen4 em 4 bits, tabela PLE no SSD, cache dinâmico de experts em RAM. Só inferência, decode lento. MTP desligado se deixar lento (81.5 decide por velocidade medida).
- **(B) 16 GB sem placa ou placa pequena:** CPU + VRAM pequena, mais experts quentes na RAM, 81.4 com folga de 512 MB, 81.5 ativo, 81.7 na CPU. Decode médio.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** foco. RAM como camada principal, VRAM para experts quentes via 81.4, SSD para Engram e experts frios, MTP como primeiro rascunhador, todos os 8 itens da F81. Alvo: ≥25 tok/s de decode.
- **(D) 32–64 GB, placa de 12–24 GB:** tudo da faixa C + cache de experts maior em VRAM, prefill mais rápido, treino de LoRA local (rank 32–64), DFlash como segundo rascunhador.

## 7. Riscos no PC do usuário

- **RTX 3050 já causou tela azul** e só pode ser usada por uma trava, um processo por vez. O 81.4 precisa deixar folga de 512 MB e o uso real ficar dentro de 10% do previsto.
- **Nenhum método publicado foi validado em MoE de 35 B com tabela Engram de ~20 B em PC de 6 GB.** A quantização pode degradar o roteamento e o português.- **A tabela PLE de ~20 B só na camada 2** pode virar gargalo se as linhas quentes não forem cacheadas no SSD.
- **O SSD como camada principal** pode travar se a paginação assíncrona falhar.
- **Custo de nuvem é estimativa** (8 GPUs H100 ou 4 grandes, ~1 bi de tokens, 12–36 h, US$ 150–400) — precisa de uma rodada pequena primeiro.

## Como os professores da GhostCLI entram (e o que medimos)

- **Opus 5.6:** professor principal — gera traços de código e raciocínio, julga qualidade, revisa o motor.
- **Fable 5.2:** professor de código e depuração (como no candidato, mas com mais dados e mais tensores treinados — não só atenção + GatedDeltaNet + especialista compartilhado, mas também roteadores e experts).
- **Sonnet 5.5:** professor de português e estilo do zylos (o candidato é em inglês; o corpus dourado em português entra como portão).- **GPT-6 Astra:** juiz de velocidade e aceitação do MTP (81.5), revisor do motor em Rust.

**Prova de estado da arte:** 81.2 (top-32 dentro do limite, sem separação antes da oitava palavra, sem repetição), 81.5 (aceitação ≥86% e velocidade medida no PC), benchmarks publicados (GPQA, GSM8K, HumanEval) — o candidato não tem nenhum no cartão; nós publicamos. Se algum professor falhar no portão (60 tarefas + 240 de regressão), o modelo não é promovido.

**Fatos medidos vs. apostas:** medidos — 256 experts por camada, 8 roteados + 1 compartilhado, ~3 B ativos de 56,8 B, PLE ~20 B na camada 2, 40 camadas (30 recorrentes + 10 de atenção esparsa), hit de cache do Strata 90,9%, MTP interno 1,3× com aceitação 0,89/0,68/0,48, DFlash 4,91× no Qwen3-4B. Apostas — que o nosso Qwen4 bata 25 tok/s no PC alvo, que a busca de bits por parte supere o 4 bits uniforme, e que o DFlash ganhe no nosso hardware.

— claude-fable-5.2 via GhostCLI · entrada 22006 / saída 2815 tokens
