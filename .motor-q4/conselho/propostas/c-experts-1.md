<!-- modelo: gpt-6-astra -->
# Experts do Qwen4-35B-A3B — proposta de estado da arte

## 1. O que fazer

**Não podar. Não confiar no "quente".** O erro central do dossiê é tratar os 256 experts como um problema de cache estático. O dado que manda é o da camada 15 do Qwen3-30B-A3B: o top-10 de experts mais ativados é **totalmente disjunto** entre WikiText, GSM8K e HumanEval. Um cache fixo de "quentes" erra por tarefa. O que funciona é **previsão pelo router, um passo à frente, com paginação assíncrona** — e isso é exatamente o que a fase 81.4/81.5/81.6/81.8 já prevê. Minha proposta é fechar o ciclo: **router prevê → SSD carrega em segundo plano → VRAM só guarda o que o router disse que vai usar → MTP propõe, motor aceita/rejeita.**
Concretamente, em ordem:

1. **81.1 primeiro (gabarito Rust).** Sem ele, não dá para saber se a previsão do router está certa ou se o erro é de conta. O gabarito é a segunda referência ao lado do loopy; ele aponta a primeira camada divergente. Sem isso, qualquer número de "tok/s" é chute.
2. **81.4 — planejador de placement.** Contar a memória que o motor vai precisar *depois* de carregar, guardar folga (512 MB no modelo do Google), pesar o custo de trazer da RAM a cada uso. No PC do usuário: 23,7 GB de RAM + 6 GB de VRAM. O alvo é `expert_file_reads = 0` no decode (como o Strata mede) e uso real dentro de 10% do previsto.
3. **81.5 — regra justa para o rascunho.** Medir aceitação em 20+ perguntas, reprovar só se a queda passar de 5 pontos ou da variação normal. Na CPU do usuário, 86% de aceitação ainda deixou o modelo mais lento — então a decisão de ligar/desligar o MTP é por **velocidade medida**, não por aceitação.
4. **81.6 — busca automática de bits por parte.** Começar tudo em 4 bits, devolver 8 bits só às partes frágeis (roteadores, especialista compartilhado, embeddings), medir após cada mudança, desfazer o que não ajuda. O arquivo final fica no máximo 10% maior que o 4 bits puro. Isso substitui o palpite "4 bits em tudo".
5. **81.8 — arquivo que não se estraga.** Gravar em arquivo provisório, trocar de uma vez só, conferir os primeiros e últimos 4 KB de cada parte. O arquivo tem mais de 20 GB; uma queda de energia no meio da gravação não pode inutilizar o modelo.**O que eu discordo do dossiê:** a Contradição 3 diz que "poda de 50% é segura" (REAP, 99,8% no Qwen2-57B-A14B). Eu discordo para o nosso caso: no Qwen4, top-k=4 já custa 8–29 pontos de benchmark, e o MoDES a 50% desaba no GSM8K (21,30/21,91 contra 79,23/80,44 do REAM). **Poda uniforme é o modo de falha.** O Speed-D3 mantém os 256 experts intactos e fecha em 15,74 GB — é o caminho certo: **manter todos os experts, comprimir por parte (81.6), não podar.**## 2. De quem copiar (repositório/artigo, licença)

- **LiteRT** (Google, Apache 2.0) — origem dos 81.1–81.8. Não usar o LiteRT inteiro (é C++; a casca Rust não usa a RTX 3050 pelo caminho NVIDIA). Usar só as referências de cálculo e os limiares de medição.
- **Strata** (g001a/g001b, g023a) — cache residente em RAM + cache de experts em VRAM + paginação assíncrona; 256 experts na RAM do host, working set em cache na VRAM.- **llama.cpp** — `--moe-cache-mib` com Engram na SSD: 69–72 → 131–138 tok/s em 24 GB de VRAM; 53 → 95 tok/s em 8 GB.- **Edge0** (arXiv 2609.18063) — prerouter prevê o roteamento um passo à frente; load do SSD sobreposto ao forward; até +59% de throughput.
- **moe-offload** — hit 84,3% → 94,7% com prefetch pelo router; pico de memória 11,6 → 8,9 GiB.
- **moecache** — predição por co-ativação: hit 79,6% → 85,3%, stall de PCIe 1,30 → 0,94 ms/token.
- **DeepSeek-V4.1** — fast mode com sidecar Q2_K dos maiores experts: 32,6 → 41,1 tok/s; acordo de próximo token 87,0% → 86,2%.- **DFlash** (UCSD) — drafter de difusão em bloco, 5 camadas; 4,91× no Qwen3-4B, 4,86× no Qwen3-8B.
- **QUASAR** (arXiv 2608.13966) — quantização por grupo de 128 pesos, 15 opções de "corte"; Qwen3-4B: 41,0 vs 41,1 pontos em 4 bits.
- **SDS** (arXiv 2608.07935) — destilação on-policy com freio; mantém 93% da nota em matemática após treino em outra tarefa.
- **AES** (arXiv 2611.11901) — treino por reforço com régua da resposta mais curta; 7B: 74,1% → 75,2% com 47% menos tokens.
- **SelfForge** — laço de promoção com portões (60 tarefas + 240 de regressão); Gen-3.2: 189/240 contra 174/240 do original.
- **Candidato prioritário:** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, via `--ple`; KV q8_0; **sem benchmarks no cartão**).

## 3. Número esperado e contra qual variante publicada
**Meta de velocidade (a provar no PC, não promessa):** decode de 25 tok/s (Strata, medido) para **≥ 40 tok/s** no i5-13420H + RTX 3050 6 GB, com `expert_file_reads = 0` e uso de VRAM dentro de 10% do previsto (81.4). Prefill: de 31–46 palavras/s (CPU, medido) para **≥ 60 palavras/s** com 81.7 (agrupar por expert, buscar uma vez só).

**Meta de qualidade (a provar na bancada 81.2):** manter a aceitação do MTP ≥ 86% (medido na CPU) e a lista top-32 de próximos tokens dentro do limite do 81.2 (reprova se mudar além do limite, se o texto se separar antes da oitava palavra, ou se entrar em repetição). Em benchmarks: **não cair mais de 1 ponto** contra o original em GPQA (o Q4_K_M do QUASAR empata em 81,8%) e **não cair mais de 2 pontos** em GSM8K e HumanEval (os dois domínios onde o top-10 de experts é disjunto).**Contra qual variante:** contra o candidato prioritário (Fable-5 Coding Distilled, rank 32, 1 época, sem benchmarks) e contra o Q4_K_M do QUASAR. Se o nosso não bater os dois na bancada 81.2, não é estado da arte — é só mais um GGUF.

## 4. Principal risco
**O router prevê errado quando o contexto muda de tarefa.** O dado do DynaExq (top-10 disjunto entre WikiText/GSM8K/HumanEval) significa que um cache aquecido em código pode ser inútil em matemática. Se a previsão errar, o SSD vira gargalo e o ganho de 81.4 some. Mitigação: cache dinâmico (81.4, com folga de 512 MB e custo de trazer da RAM), não estático; e 81.5 decide ligar/desligar o rascunho por velocidade medida, não por aceitação.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)

1. **81.1:** cada peça bate com o gabarito Rust dentro do erro máximo definido antes de programar (o Google usa 0,001 nas contas de precisão normal); um erro posto de propósito é apontado na camada certa. Se o gabarito não aponta a camada, o teste está errado.2. **81.2:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada. Se a compressão exagerada passar, o alarme não serve.
3. **81.3:** a mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta. Se a segunda for diferente, sobrou estado da primeira.
4. **81.4:** nenhum plano simulado invade a folga; no PC, o uso real fica no máximo 10% diferente do previsto.
5. **81.5:** 20 perguntas repetidas na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara.
6. **81.6:** a receita muda menos as respostas do que a de 4 bits por igual, medida pelo 81.2, com o arquivo no máximo 10% maior.
7. **81.8:** interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável.

## 6. O que roda em cada faixa de máquina
| Faixa | O que roda | O que não roda |
|---|---|---|
| **A — 8 GB de RAM, sem placa** | Qwen4 em 4 bits com tabela PLE no SSD, cache dinâmico de experts; decode lento mas funcional (referência: 53 → 95 tok/s no llama.cpp com 8 GB de VRAM — na CPU, esperar bem menos) | MTP com aceitação alta; busca de bits completa (81.6) em tempo real |
| **B — 16 GB sem placa ou placa pequena** | Qwen4 em 4 bits, 81.4 com folga de 512 MB, 81.5 ativo; prefill com 81.7 | Cache de experts grande em VRAM |
| **C — 24 GB + placa de 6 GB (PC do usuário)** | O alvo: 81.1–81.8 completos, MTP + DFlash, busca de bits, arquivo 81.8 | Nada — é a faixa de referência |
| **D — 32–64 GB, placa de 12–24 GB** | Tudo da faixa C + cache de experts maior em VRAM, prefill mais rápido, treino de LoRA local (rank 32–64) | — |

**Foco do adendo 19/12:** o alvo é o **nosso próprio Qwen4-35B-A3B em 4 bits**, motor e modelo. Os professores da GhostCLI entram assim:

- **Opus (5.5/5.6):** professor principal — gera traços de código e raciocínio, julga qualidade, revisa o motor. É o que o candidato usou (Fable-5), mas nós usamos **vários professores** (Opus, Fable, Sonnet, GPT-6 Astra), não um só.
- **Fable:** professor de código e depuração (como no candidato, mas com mais dados e mais tensores treinados — não só atenção + GatedDeltaNet + especialista compartilhado, mas também roteadores e experts).
- **Sonnet:** professor de português e estilo do zylos (o candidato é em inglês; o nosso corpus dourado em português entra como portão).
- **GPT-6 Astra:** juiz de velocidade e de aceitação do MTP (81.5), revisor do motor em Rust.

**O que medimos para provar estado da arte:** (1) 81.2 — top-32 de próximos tokens dentro do limite, sem separação antes da oitava palavra, sem repetição; (2) 81.5 — aceitação ≥ 86% e velocidade medida no PC; (3) benchmarks publicados (GPQA, GSM8K, HumanEval) — o candidato não tem nenhum no cartão; nós publicamos. Se algum professor falhar no portão, o modelo não é promovido (regra do SelfForge: 60 tarefas + 240 de regressão).
**Palavras do usuário (19/12 01:49Z):** "o Qwen4-35B-A3B em 4 bits é o NOSSO PRÓPRIO modelo, com NOSSO PRÓPRIO motor de inferência, NOSSAS PRÓPRIAS modificações, e usando os modelos da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra etc.) como professores/juízes para transformá-lo num modelo ESTADO DA ARTE." — É isso que o plano acima faz: o motor é Rust (zylos), o modelo é o nosso Qwen4, os professores são os da GhostCLI, e a prova é a bancada 81.

— gpt-6.3-astra via GhostCLI · entrada 8503 / saída 3094 tokens
