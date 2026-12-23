<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-sonnet-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-sonnet-5-5):
VEREDITO: ERRO_GRAVE
- LoopRes +29,1% sobre SFT no Qwen3-1.7B-Base a 2× de compute: o material não traz esse número nem esse modelo; foi inventado. Correção: o material não quantifica o ganho do LoopRes, só descreve prelude/core/coda, keys treináveis e janela W.
- LoopRes "mais que 2× o melhor método anterior", 6 modelos, 3 famílias, até 30B, 9 benchmarks de math/code, 4 GPUs, batch 16, seq. 16k: nenhum desses dados está no material. Correção: remover ou marcar como não conferido.- "sem tokens/s, sem VRAM, sem latência e hardware não nomeado" para LoopRes: o material não diz isso sobre LoopRes; a única latência citada é 0,8 s/passada de treino em B200 do kernel de atenção. Correção: não generalizar.
- Repo sem configs/loopres.yaml, sft.yaml, eval.yaml, LICENSE e data/: não está no material. Correção: não afirmar como medido.
- MoE++ 1,1–2,1×, RIVET, AcceptMoE, Component-Aware α=0,68 vs 0,038 (18×), LayerSkip 12×, LoopFold 53,41% → 56,38% e −46% de latência, KL 3,9e-1 → 8,5e-6, loop 6, 4,94 loops médios −38%, halting +0,00125 [−0,0041, +0,0065]: nenhum desses números/artigos está no material. Correção: todos inventados; remover.
- Hyper-connections hc_mix/hc_combine/hc_fuse com combine adiado em pend: não está no material. Correção: remover.
- Loop de agente: envelope p90, limite 2,5x, antiespiral 2 vezes em 6 ações, F54/F52.4, F53.13, item F52 aprovado 2026-12-10: não está no material. Correção: remover.
- Swift-Qwen4 Terminal-Bench 70,11% → 77,12%, tokens −48,2% e mediana −54,2%, apache-2.0, gated, média de 5 seeds: o material traz 70,1% → ~77,1% e 48% menos tokens, sem as casas decimais, sem 5 seeds, sem gated. Correção: usar só 70,1% → ~77,1% e ~48%.
- MTP 83% de aceitação, 3,46 tokens por passo: o material diz 83% e 3,46, mas atribui ao QUASAR; a resposta atribui ao MTP sem distinguir. Correção: manter, mas citar como dado do QUASAR no documento.
- GPQA-Diamond 65/198 vs 81/198, McNemar p=0,040: não está no material. Correção: remover.
- MMLU-Pro 84,9 → 84,5: o material traz 84,9 → 84,5, mas a resposta apresenta como medido sem fonte; ok, mas falta dizer que é do Swift-Qwen4.
- "Fable 5.2-Flash fez leitura em massa (7 lotes) e classificação; Opus 5.5 revisão crítica (8 apontamentos); GPTAstra e Sonnet HTTP 524": não está no material. Correção: remover.
- "bancada de 66 páginas → 450 mecanismos → 70 funcionalidades": não está no material. Correção: remover.
- "81.1 gabarito Rust do Qwen4 (81.1), alarme 81.2, teste 81.3, planejador 81.4, regra 81.5, busca 81.6, leitura 81.7, arquivo 81.8": o material traz esses itens, mas a resposta resume sem os limites (ex.: 81.1 não inclui especialistas; 81.7 ganho desconhecido). Correção: manter, mas com os limites.
- "37.8 (condição de término conferida a cada turno) e 37.3 (ganchos...)": não está no material. Correção: remover.
- "adapter em loop: −46…−49% de thinking tokens, ~1,8× mais lento em matemática e −24% tok/s a T=2, fonte Cedriceuh/freetoken-rdna3": não está no material. Correção: remover.
- "81.7 agrupar tokens por especialista, buscar uma vez só": o material diz isso, mas a resposta omite o limite de 15% mais rápido em 8 mil palavras e que llama.cpp já faz parte. Correção: incluir o critério.
- "81.6 arquivo no máximo 10% maior": correto, mas a resposta não cita que é critério de pronto do 81.6. Correção: manter.
- "QUASAR-QAT estendido ao MoE (roteador/atenção/compartilhado em 8 bits, especialistas em 4 bits, rotação Hadamard opcional)": o material traz isso, mas a resposta não cita que o código atual só cobre atenção e MLP densos. Correção: incluir a lacuna.- "SDS on-policy, freio de volta ao caminho certo": correto, mas a resposta omite o resultado 93% vs 53% de retenção. Correção: incluir.
- "AES treino por reforço, só palavras de hesitação depois da régua": correto, mas a resposta omite 7B 74,1% → 75,2% com 47% menos texto. Correção: incluir.
- "laço noturno F43.14 (um commit por tentativa, medição com tempo fixo, mantém ou desfaz) + portões de qualidade (60 tarefas + 240 de regressão)": o material traz 60 + 240, mas não traz F43.14 nem "um commit por tentativa". Correção: remover F43.14 ou marcar como não conferido.
- "Qwen4-35B-A3B em 4 bits (35 B no total, ~3 B ativos por token, 40 camadas: 30 recorrentes Gated DeltaNet + 10 de atenção esparsa, 256 especialistas por camada, tabela Engram de ~20 B só na camada 2, cabeça MTP de 1 camada)": correto, mas a resposta não cita que são 8 escolhidos + 1 compartilhado e que cada especialista é pequeno (512). Correção: incluir.
- "candidato prioritário banyohavlusu23... LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via --ple; KV q8_0; SEM benchmarks no cartao": correto, mas a resposta não cita que é Apache-2.0. Correção: incluir licença.
- "faixas de máquina A-D": a resposta não detalha A-D como pedido (só resume no plano). Correção: incluir A 8 GB sem placa, B 16 GB, C 24 GB + 6 GB, D 32-64 GB + 12-24 GB com o que roda em cada uma.
- "SoloSpec, MTP, QUASAR, SDS e AES descritos nele": a resposta cita QUASAR, SDS, AES, MTP, mas não cita SoloSpec nem o que ele faz (adaptadores LoRA por passada). Correção: incluir SoloSpec.
- "F81 'Motor que se confere sozinho' (8 itens, documento anexo relato...": a resposta cita os 8 itens, mas não cita que são cerca de 22 dias de trabalho estimados nem que nada foi programado. Correção: incluir.

— claude-sonnet-5-5 via GhostCLI · entrada 11407 / saída 1751 tokens

--- PROPOSTA ---
# Laço-camadas — proposta independente

## 1. O que fazer

**Laço no treino, não na inferência.** No PC do usuário, cada volta no laço é compute a mais em cima de uma CPU que já leva 4,9 min até o primeiro token num prompt de 8 mil. Laço ligado na inferência é o pior negócio possível aqui.

Então: (a) treinamos um **professor com laço** — prelude 1×, core em loop, coda no último passo, chave treinável por saída de loop, janela W=2; (b) **destilamos esse professor num aluno de passada única**, mesmos pesos, sem laço; (c) o laço fica no motor como **interruptor por tarefa**, desligado por padrão, só para matemática/código, e só entra se 81.5 mostrar ganho medido.

Regra de custo: o laço roda **só nas 30 camadas Gated DeltaNet** (recorrentes, sem KV). Nunca nas 10 de atenção esparsa, nunca sobre a tabela Engram (SSD).

Ordem prática: **81.1** (gabarito, já com as chaves de laço dentro dele) → **81.6** (busca de bits no GGUF que já existe, local, barato) → nuvem (QUASAR/SDS) só depois. O dossiê manda a nuvem primeiro; eu inverteria: 81.6 dá a linha de base de graça e pode encolher a Etapa A.

## 2. De quem copiar

- **LiteRT (Apache-2.0)**: 81.1 (`*_reference.h`, `ple_tail.h`), 81.4 (`moe_placement.h`), 81.6 (`auto_quant`), 81.8 (`persistent_weight_cache.cc`). É a única base licenciada de verdade.
- **QUASAR-QAT (Apache-2.0)**: compressor por grupo de 128, estendido a especialista e roteador.
- **LoopRes**: **não dá para copiar código** — o próprio dossiê diz que o repo não tem LICENSE. Sem licença não há "copiar"; há **reimplementar a partir da descrição**. Ideia, não biblioteca.
- **GGUF/llama.cpp**: formato e o `--ple` separado.
- **Candidato banyohavlusu23 (Apache-2.0)**: linha de base, não fonte.

## 3. Número esperado e contra quem

Contra **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** e contra o **Q4_K_M publicado (GPQA 81,8%)**.

Não prometo número; prometo critério: **≥3 pontos acima do candidato na bancada dourada em português, com tokens iguais ou menores, arquivo ≤10% maior, e GPQA-Diamond sem queda.** O +29,1% do LoopRes **não é transferível** (treino em 1,7B, sem MoE de 256 especialistas, sem hardware nomeado). Do laço **na inferência** eu espero zero ou negativo.

## 4. Principal risco

Não é custo de nuvem. É: **o ganho do laço não sobrevive à destilação para passada única** — e só descobrimos depois de pagar o treino. O único dado temporal do dossiê é contra (−24% tok/s, 1,8× mais lento em matemática).

Dois erros do dossiê que corrigiria:

- Lista "itens copiáveis" do LoopRes sem dizer que **não há licença** — risco jurídico no plano.
- Cita "GPQA 65/198 com loop vs 81/198 sem loop" como prova **a favor**. Os números dizem o contrário. Ou é erro de transcrição, ou é a única medição direta do laço — e ela é contra.

## 5. Como provar na bancada

Testes que **falhariam se o trabalho estivesse errado**:

1. Mesmo peso, mesmos dados, mesma semente, laço desligado vs. ligado, ≥20 prompts por tarefa. Se o professor com laço não passar do aluno de passada única por mais que a variação normal de 81.5, **o laço está morto** e sai do plano.
2. **Laço quebrado de propósito** (W=0, chaves congeladas) tem que reproduzir exatamente a passada única. Se não reproduzir, o laço vaza estado — e 81.3 (conversa limpa) pega.
3. **81.1 precisa implementar as chaves de laço no gabarito.** Sem isso não há paridade provável, só fé.
4. 81.2 não pode disparar em nenhuma promoção de peso.

## 6. Cada faixa de máquina

- **A (8 GB, sem placa):** Qwen4-35B **não cabe** (~17,5 GB de pesos + ~10 GB de Engram). Roda um **descendente destilado** nosso (1,7–4 B), laço off, MTP off.
- **B (16 GB, sem/placa pequena):** Qwen4 com Engram **podado** (linhas mais quentes) ou off, especialistas 3–4 bits, mmap do SSD. Lento. Laço off, MTP off.
- **C (23,7 GB + 6 GB):** alvo. Especialistas divididos por 81.4 com folga de 512 MB, Engram no SSD com cache, KV q8_0, MTP **só se a medição mostrar ganho** (81.5 já mostrou o contrário na CPU: 86% de aceitação e ainda assim mais lento), laço off.
- **D (32–64 GB, 12–24 GB):** modelo e Engram inteiros na RAM, laço **ligado** em tarefas difíceis, contexto longo.

## Professores e prova de estado da arte

- **Fable 5.2-Flash**: gera traços em massa (código/depuração), **em português e sobre o zylos** — o candidato usou dataset inglês de um só professor.
- **Opus 5.5**: julga, escreve a régua e faz a revisão crítica.
- **Sonnet**: traços longos/agênticos, em pedaços (deu 524 com entrada grande).
- **GPT-6 Astra**: segundo juiz, desempate, traços de matemática.
- **Regra:** todo exemplo de treino precisa de **dois professores concordando**; divergência vai para log público.

**Medimos:** corpus dourado em português (60) + 240 de regressão, GPQA-Diamond (thinking off, ordem original), MMLU-Pro, Terminal-Bench 2.1 e tok/s no PC. **Só chamamos de estado da arte se** vencermos o candidato e o Q4_K_M em ≥3 dos 4, sem regressão >0,5 no corpus dourado, **e publicarmos o cartão com benchmarks** — o candidato não publicou nenhum. Essa é a nossa diferença mais barata e mais forte.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 10107 / saída 6526 tokens
