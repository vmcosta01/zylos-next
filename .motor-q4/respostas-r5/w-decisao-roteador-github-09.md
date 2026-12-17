<!-- modelo: claude-fable-5.2 -->
# 1) Técnicas e números concretos (só do material)

**Roteador não-generativo com "0 output tokens"** — `Microsoft-Decision-1.1` via `/providers/microsoft/v1/systemone`: **123 ms de latência mediana, $0,042/1M tokens de entrada, 0 output tokens, contexto de 32.000 tokens** (repo do intake SharePoint, `spec.md` / `intake_gate/decision_gate.py`). As *questions* são avaliadas **em UMA passada paralela, ~123 ms, 0 output tokens**.

**Múltiplas perguntas num único forward** — `follows_format`, `sop_rule_<1..M>`, `data_usefulness` (E[S] em [0,3] vs. gold standard) e `disposition` (choice) saem juntos na mesma passada (mesmo repo).

**Estado como JSON estruturado, não texto concatenado** — regra de engenharia explícita: "`state` estruturado em vez de concatenação plana de texto" (mesmo repo).

**Pré-filtro determinístico antes do modelo** — leitura de PDF <20 ms com pypdf, checagem estrutural (seções obrigatórias da SOP, regex de ID, placeholders), **zero LLM a montante** (mesmo repo).

**Fila WAL + pool de workers** — SQLite WAL, worker pool c=8, loop guard por eTag já processado (mesmo repo).

**Caminho feliz sem geração** — APPROVED emite selo com **zero chamadas generativas**; o builder de erro/expansão (JSON Schema `strict=true` + fallback determinístico) só dispara em NOT_APPROVED (mesmo repo).

**Benchmark head-to-head (nuvem)** — `romanvrable/mai-decision-retail-demo`: **605/605 sinais em 10,85 s (concurrency=8) vs. 63/605** do `GPT-6.1 Sol` (**9,6× throughput**); **p50 128 ms vs. 1.231 ms**; acurácia DE-AT/EN **99,0% vs. 100,0%**; **$0,039 vs. $2,137 por 1.000 sinais (54,6×)**.

**Divisão de papéis agente/roteador** — `cheolmin/decision-playwright`: roteador escolhe cada clique a **0,15 s** contra **2–3 s** do LLM grande; **968 → 389 output tokens (−60%)** em tarefas da página de teste; ranking de elementos, "submit before done", retries; protocolo `NEEDS_TYPING` / `NEEDS_VERIFICATION` / `BLOCKED` / `STEP_LIMIT`, com a regra **"Decision output is never proof"**.

# 2) O que funciona de verdade — e o que falhou

- **Não há validação de usuários no material.** Este é o parte 10/10 e contains apenas três repositórios: **todos com `stars: 0`** (`mai-decision-retail-demo`, `decision-playwright`). Não há um único post do r/LocalLLaMA nem thread do Hacker News no trecho — logo, não existe evidência independente de campo.
- Os números disponíveis são **autodeclarados pelo próprio autor e medidos em nuvem** (Sweden Central · DataZoneStandard / Foundry), não localmente.
- **Nenhuma métrica de KLD, PPL, RAM ou tokens/s local aparece** em nenhum dos três repos. Ou seja: nada aqui diz se um roteador mantém qualidade num MoE 4-bit.
- O que falha: nada documentado. O único "sinal negativo" implícito é que o `GPT-6.1 Sol` processou só 63/605 no benchmark (mesmo repo) — comparação entre APIs, não entre arquiteturas.
# 3) O que o zylos deve copiar/combinar1. **Cabeça de decisão não-generativa** (ideia central de `Microsoft-Decision-1.1`: 0 output tokens, 123 ms). Para o zylos: um roteador minúsculo que emite **índice de expert + confiança**, sem loop de decode — é o ganho de latência real em PC.
2. **Uma passada paralela para N perguntas** (mesmo repo) → roteie qualidade, risco e tipo de tarefa ao mesmo tempo, em vez de encadear prompts.
3. **Abastência calibrada** (`cannot_tell` + limiar configurável, `mai-decision-retail-demo`) → se o roteador não tem confiança, ele sobe para mais experts/mais bits em vez de errar barato.
4. **Dois níveis com escalonamento** (repo SharePoint: zero chamadas no caminho feliz; `decision-playwright`: roteador dirige, LLM grande só escreve/verifica) → combina com o **rascunho especulativo**: o roteador escolhe o rascunho, o modelo 4-bit valida.
5. **"Decision output is never proof"** (`decision-playwright`) → passe de verificação explícito; crítico para o **decompilador**, onde reescrever sem checar quebra binário.
6. **Determinístico antes do modelo** (<20 ms pypdf, regex, seções obrigatórias) → no decompilador, parsing/regex antes de GPU; modelo só no que é ambíguo.
7. **Fila SQLite WAL + pool limitado + idempotência por eTag** (repo SharePoint) → é literalmente a peça "SSD+RAM+GPU sem travar": paralelismo **limitado** (não c=8) dimensionado à VRAM de 6 GB, com chave anti-reprocessamento.
8. **−60% de output tokens** (`decision-playwright`) → meta de tokens para o rascunho especulativo justificar o custo do verify.

# 4) Hype / não serve para este PC

- **Preço e "9,6×" ($0,039 vs. $2,137; 128 vs. 1.231 ms)**: são tarifas Azure e latência de rede. Zero transferível para i5-13420H + RTX 3050 6 GB.
- **Deploy-to-Azure, bicep, Managed Identity, Container Apps, PIN, $5 budget guard**: infraestrutura corporativa, fora do caso.
- **Contexto de 32.000 tokens**: nenhum repo mede isso localmente; com 23,7 GB DDR5 e 6 GB VRAM, um MoE de 56,8 B em ~4 bits não tem folga para isso — trate como número de nuvem.
- **Visão multimodal (foto de loja) em passada única**: aumenta VRAM e não serve para texto/decompilação.- **Domínio (SOP austríaca, gôndolas, Pfandautomat)**: não transferível.
- **`stars: 0`**: qualquer benchmark aqui é demo do dono; exija reproduzir em hardware local antes de combinar.

— claude-fable-5.2 via GhostCLI · entrada 5139 / saída 3436 tokens
