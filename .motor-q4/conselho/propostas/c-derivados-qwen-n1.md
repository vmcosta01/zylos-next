<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- F81.1: diz que a miniatura do Google inclui o rascunho rápido, mas não os especialistas — o material diz que a miniatura inclui o rascunho rápido, mas não os especialistas. Correção: manter, mas a resposta não cita que o Google compara só o resultado final e que apontar a camada é acréscimo nosso.
- F81.2: diz que a lista é das 32 próximas palavras — o material diz 32, correto. Mas a resposta não menciona que os limites do Google servem de ponto de partida e serão recalibrados. Correção: adicionar essa ressalva.
- F81.3: diz que a segunda resposta diferente indica sobra — correto. Mas a resposta não menciona que o Google achou um defeito real assim. Correção: adicionar.
- F81.4: diz que o planejador decide antes de carregar — correto. Mas a resposta não menciona que o Google usa folga de 512 MB e que o custo de trazer da memória deve ser pesado. Correção: adicionar.
- F81.5: diz que a queda deve ser maior que a variação normal — correto. Mas a resposta não menciona que a meta é 20 perguntas e o mínimo absoluto é 3. Correção: adicionar.
- F81.6: diz que busca quais partes aguentam 4 bits e quais precisam de 8 — correto. Mas a resposta não menciona que o roteiro começa com tudo em 4 bits e devolve 8 bits só às partes mais frágeis. Correção: adicionar.- F81.7: diz que agrupa palavras por especialista — correto. Mas a resposta não menciona o bloco de até 256 palavras na CPU e que a previsão é só no fim do texto. Correção: adicionar.
- F81.8: diz que grava primeiro num arquivo provisório — correto. Mas a resposta não menciona a conferência rápida dos primeiros e últimos 4 KB e o SHA-256 antes do primeiro uso. Correção: adicionar.
- Ordem sugerida: a resposta coloca 81.1, depois 81.2 e 81.3, depois 81.4 e 81.8, e por fim 81.7, 81.5 e 81.6 — o material sugere 81.1, depois 81.2 e 81.3, depois 81.4 e 81.8, e por fim 81.7, 81.5 e 81.6. Correção: manter a ordem, mas a resposta não menciona que os itens 81.4 a 81.8 são reforços de itens da F68.
- Professores: a resposta lista Opus, Fable, Sonnet, GPT-6 Astra e Nemotron — o material lista Opus, Fable, Sonnet, GPT-6 Astra e Nemotron. Correção: manter, mas a resposta não menciona que o Nemotron só entra se a licença permitir.
- Candidato prioritário: a resposta diz que ele entra no top-5 da bancada — o material diz que ele entra no top-5 da bancada. Correção: manter, mas a resposta não menciona que ele é o único derivado do próprio Qwen4-35B-A3B com essas três frentes juntas.
- Números de quantização: a resposta cita KL 0,080 / top-1 93,5% do Geode q4i — o material diz KL 0,080 / top-1 93,5%. Correção: manter, mas a resposta não menciona que o Geode é de outro modelo e outra placa.
- Swift-Qwen4: a resposta cita +7,01 pp em Terminal-Bench 2.1 e −54,2% de tokens de pensamento — o material diz +7,01 pp e −54,2%. Correção: manter, mas a resposta não menciona que é auto-relatado.
- BigBang-v1: a resposta cita 76,5; 58,4; 54,2; 68,6; 50,0; FS-R 46,2 vs 40,7; HLE 50,3 vs 48,2 — o material diz os mesmos números. Correção: manter, mas a resposta não menciona que é auto-relatado.
- Qwen3.6-35B-A3B: a resposta cita GSM8K 87,87/89,08 e MMLU 83,73 — o material diz os mesmos números. Correção: manter, mas a resposta não menciona que é o baseline de referência.
- Faixas de máquina: a resposta diz que A é 8 GB sem placa, B é 16 GB sem placa ou placa pequena, C é 24 GB + placa de 6 GB, D é 32-64 GB + placa de 12-24 GB — o material diz as mesmas faixas. Correção: manter, mas a resposta não menciona que a faixa A não roda o 35B e deve fingir que roda.
- Risco principal: a resposta diz que é a extensão do QUASAR ao MoE — o material diz que é a extensão do QUASAR ao MoE. Correção: manter, mas a resposta não menciona que se os especialistas não aguentarem 4 bits, o plano desaba e sobra só poda.
- Critérios de prova: a resposta lista 6 critérios — o material lista 6 critérios. Correção: manter, mas a resposta não menciona que o critério 4 é trocar o professor gerador (Fable → Opus) e que se não mudar a nota, o ganho é do harness, não da destilação.
- F81.1: a resposta diz que a miniatura do Google inclui o rascunho rápido, mas não os especialistas — o material diz que a miniatura inclui o rascunho rápido, mas não os especialistas. Correção: manter, mas a resposta não menciona que o Google compara só o resultado final e que apontar a camada é acréscimo nosso.
- F81.2: a resposta diz que a lista é das 32 próximas palavras — o material diz 32, correto. Mas a resposta não menciona que os limites do Google servem de ponto de partida e serão recalibrados. Correção: adicionar essa ressalva.
- F81.3: a resposta diz que a segunda resposta diferente indica sobra — correto. Mas a resposta não menciona que o Google achou um defeito real assim. Correção: adicionar.
- F81.4: a resposta diz que o planejador decide antes de carregar — correto. Mas a resposta não menciona que o Google usa folga de 512 MB e que o custo de trazer da memória deve ser pesado. Correção: adicionar.
- F81.5: a resposta diz que a queda deve ser maior que a variação normal — correto. Mas a resposta não menciona que a meta é 20 perguntas e o mínimo absoluto é 3. Correção: adicionar.
- F81.6: a resposta diz que busca quais partes aguentam 4 bits e quais precisam de 8 — correto. Mas a resposta não menciona que o roteiro começa com tudo em 4 bits e devolve 8 bits só às partes mais frágeis. Correção: adicionar.
- F81.7: a resposta diz que agrupa palavras por especialista — correto. Mas a resposta não menciona o bloco de até 256 palavras na CPU e que a previsão é só no fim do texto. Correção: adicionar.
- F81.8: a resposta diz que grava primeiro num arquivo provisório — correto. Mas a resposta não menciona a conferência rápida dos primeiros e últimos 4 KB e o SHA-256 antes do primeiro uso. Correção: adicionar.
- Ordem sugerida: a resposta coloca 81.1, depois 81.2 e 81.3, depois 81.4 e 81.8, e por fim 81.7, 81.5 e 81.6 — o material sugere 81.1, depois 81.2 e 81.3, depois 81.4 e 81.8, e por fim 81.7, 81.5 e 81.6. Correção: manter a ordem, mas a resposta não menciona que os itens 81.4 a 81.8 são reforços de itens da F68.
- Professores: a resposta lista Opus, Fable, Sonnet, GPT-6 Astra e Nemotron — o material lista Opus, Fable, Sonnet, GPT-6 Astra e Nemotron. Correção: manter, mas a resposta não menciona que o Nemotron só entra se a licença permitir.
- Candidato prioritário: a resposta diz que ele entra no top-5 da bancada — o material diz que ele entra no top-5 da bancada. Correção: manter, mas a resposta não menciona que ele é o único derivado do próprio Qwen4-35B-A3B com essas três frentes juntas.
- Números de quantização: a resposta cita KL 0,080 / top-1 93,5% do Geode q4i — o material diz KL 0,080 / top-1 93,5%. Correção: manter, mas a resposta não menciona que o Geode é de outro modelo e outra placa.
- Swift-Qwen4: a resposta cita +7,01 pp em Terminal-Bench 2.1 e −54,2% de tokens de pensamento — o material diz +7,01 pp e −54,2%. Correção: manter, mas a resposta não menciona que é auto-relatado.
- BigBang-v1: a resposta cita 76,5; 58,4; 54,2; 68,6; 50,0; FS-R 46,2 vs 40,7; HLE 50,3 vs 48,2 — o material diz os mesmos números. Correção: manter, mas a resposta não menciona que é auto-relatado.
- Qwen3.6-35B-A3B: a resposta cita GSM8K 87,87/89,08 e MMLU 83,73 — o material diz os mesmos números. Correção: manter, mas a resposta não menciona que é o baseline de referência.
- Faixas de máquina: a resposta diz que A é 8 GB sem placa, B é 16 GB sem placa ou placa pequena, C é 24 GB + placa de 6 GB, D é 32-64 GB + placa de 12-24 GB — o material diz as mesmas faixas. Correção: manter, mas a resposta não menciona que a faixa A não roda o 35B e deve fingir que roda.
- Risco principal: a resposta diz que é a extensão do QUASAR ao MoE — o material diz que é a extensão do QUASAR ao MoE. Correção: manter, mas a resposta não menciona que se os especialistas não aguentarem 4 bits, o plano desaba e sobra só poda.
- Critérios de prova: a resposta lista 6 critérios — o material lista 6 critérios. Correção: manter, mas a resposta não menciona que o critério 4 é trocar o professor gerador (Fable → Opus) e que se não mudar a nota, o ganho é do harness, não da destilação.

— claude-opus-5-6 via GhostCLI · entrada 14037 / saída 2416 tokens

--- PROPOSTA ---
# Parecer independente — derivados-qwen

## 1. O que fazer

Ordem: **(a)** fechar o orçamento de memória abrindo o `config.json` e olhando o tamanho real dos arquivos — uma hora, e sem isso tudo é palpite; **(b)** 81.1, gabarito em Rust; **(c)** bancada 68.1/68.2 medindo o Qwen4 de verdade; **(d)** só então nuvem.

Concordo com o dossiê em pôr 81.1 primeiro. Discordo em cinco pontos.

**D1 — o alvo de quantização está errado.** O dossiê mira "KL ≤ 0,08 e top-1 ≥ 93,5% (Geode q4i)". Em MoE com 256 especialistas, essas são as métricas erradas como alvo principal: uma perturbação pequena troca o especialista escolhido e o top-1 despenca sem o texto piorar na mesma proporção. Métrica primária deve ser **concordância de roteamento** (% de tokens que escolhem o mesmo conjunto de 8+1) e nota de tarefa. KL e top-1 viram secundários. E o número do Geode é de outro modelo e outra placa: é ordem de grandeza, não meta.

**D2 — a tabela Engram não deve ser "lida do SSD", deve ser opcional.** O dossiê planeja cache LRU e prefetch. Eu acrescento: destilar o modelo para funcionar **sem** a tabela, ou com tabela 4× menor. É a maior fonte de lentidão medida (4,9 min até a primeira palavra em 8 mil) e a maior barreira para "cabe em qualquer computador". Um modelo que degrada pouco sem Engram vale mais que um motor esperto lendo do SSD.

**D3 — o dossiê nunca faz a conta.** Corpo ~36 B (se 56,8 B total for real) a 4 bits ≈ 18 GB, mais as partes em 8 bits. Com Windows sobram ~17–18 GB de RAM e ~4,5 GB de placa. Não fecha com a folga de 512 MB do 81.4. É preciso cortar: poda de especialistas medida no **nosso** corpus em português (não em MMLU) + low-rank nos especialistas fracos. O dossiê cita REAP e SVD na seção 2.1 e não coloca nenhum no plano. Coloca.

**D4 — não destreinar os roteadores.** O r-1 propõe "roteadores treinados em segunda fase". Em MoE isso é o caminho mais curto para o colapso de especialistas. Manter congelado; se tocar, só com perda de balanceamento e medindo entropia de uso antes/depois.

**D5 — SDS e AES não juntas.** Primeiro SDS (ensinar), depois AES (encurtar). AES num modelo que ainda não aprendeu o comportamento só encurta a resposta errada.

Sobre rascunho: a cabeça MTP é o rascunhador padrão; SoloSpec entra para trocar adaptador por passada. Mas a nossa medição (86% de aproveitamento e ainda assim mais lento) manda: **quem decide ligar ou desligar é a velocidade medida no PC**, não a aceitação.

## 2. De quem copiar

- **LiteRT** (`google-ai-edge/litert`, Apache-2.0): gabaritos (81.1), guard (81.2), planejador (81.4), `auto_quant` (81.6). Copiar código, não o runtime.
- **QUASAR-QAT** (Apache-2.0): compressão aprendida por grupo de 128. A lacuna — não cobre especialista nem roteador — é o nosso trabalho, não cópia.
- **SDS** (2608.07935) e **AES** (2611.11901): receita do Swift.
- **SelfForge**: laço com portão. Não copiar a base "sem travas" da geração 4.
- **llama.cpp/ggml** (MIT): dequant, KV q8_0, agrupamento de especialistas (81.7) e segunda opinião para o gabarito.
- **banyohavlusu23/…Fable-5-Coding-Distilled-GGUF** (Apache-2.0) e **DSFFGFG456/fable-5-coding-and-debugging-traces** (CC-BY-4.0): receita de LoRA e dados.

## 3. Número esperado e contra quem

Contra o candidato prioritário, no mesmo harness e **com a tabela Engram na mesma configuração** — ele publica sem a tabela via `--ple`; comparar com a nossa ligada é injusto. Meta honesta: **+3 a +6 pontos em código/depuração em português, ≥30% menos tokens de raciocínio com nota igual, e cartão publicado** com harness, temperatura e nº de tarefas — o que ele não tem. Não prometer Terminal-Bench 77 nem BFCL 98,5: são auto-relatos de outra base.

## 4. Principal risco

A extensão do QUASAR ao MoE. Se os especialistas não aguentarem 4 bits com destilação, o plano desaba e sobra só poda. Mitigação: rodada pequena de nuvem (~100 M de tokens, uma camada) antes de gastar US$ 150–400.

## 5. Como provar na bancada

Critérios que **falhariam** se o trabalho estivesse errado:

1. Erro posto de propósito no gabarito (81.1) tem que ser apontado **na camada certa**. Se aparecer só no resultado final, o gabarito não serve.
2. Compressão exagerada de propósito (81.2) tem que reprovar. Se passar, o alarme é decorativo.
3. Sobra de estado de propósito (81.3) tem que dar resposta diferente.
4. Trocar o professor gerador (Fable → Opus) tem que mudar a nota. Se não mudar, o ganho é do harness, não da destilação.
5. **Julgador não-LLM obrigatório**: código compila e passa no teste. Nota de juiz LLM sem isso não conta — juiz é circular.
6. tok/s medido no PC C. Ganho do 81.7 só vale se aparecer aqui.

## 6. Faixas de máquina

- **A (8 GB, sem placa):** o 35B não roda e não deve fingir que roda. O produto aqui é o **aluno destilado** (1,5–4 B, 4 bits, 1–2,5 GB) saído da mesma receita.
- **B (16 GB, sem/placa pequena):** aluno de 7–9 B a 4 bits. O 35B só com poda agressiva e Engram desligado — experimental.
- **C (23,7 GB + 6 GB):** alvo. Corpo ~18 GB a 4 bits após poda, Engram no SSD opcional, KV q8_0, planejador 81.4 com folga medida de verdade. Poucos tok/s; o problema é o TTFT em contexto longo.
- **D (32–64 GB + 12–24 GB):** tudo residente. É aqui que rodam QAT, destilação e os números que vão para o cartão.

## Professores

Opus gera raciocínio longo e julga qualidade; Fable gera traços de código e depuração; Sonnet revisa em lote e marca vazamento de idioma; GPT-6 Astra julga formato e tool-call; Nemotron só entra se a licença permitir. Regra: cada professor gera **e** julga uma coisa diferente, e nenhum julga o que ele mesmo gerou.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 13785 / saída 5955 tokens
