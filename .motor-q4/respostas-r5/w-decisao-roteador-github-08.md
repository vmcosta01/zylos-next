<!-- modelo: claude-opus-5-5 -->
## Aviso de escopo
Este bloco (parte 9/10) **não contém posts do r/LocalLLaMA nem do HN**: é quase todo sobre "decision models" em nuvem (Microsoft‑Decision‑1.1 via Foundry, Gemini Decision 1). Não há KLD, PPL, tok/s, RAM nem nenhum dado de quantização 4‑bit/MoE local. O que serve ao zylos é a **arquitetura do roteador** e o **método de avaliação**, não números de inferência local.

## 1) Técnicas concretas, com número medido
- **romanvrable/mai-decision-xbox-demo** (readme): replay medido de 605 itens na Foundry — 605 itens Microsoft‑Decision‑1.1 em **15,6 s, p50 = 141 ms, US$ 0,0165**; contra 67 itens GPT‑6.1 Sol em 15,7 s, **p50 = 1.626 ms, US$ 0,1085** ⇒ **9,1× throughput, 59× menos custo**. Mais: `choice`+`score`+`noul` em **uma única passagem, sem decoding autoregressivo**, e **abstenção calibrada** ("sei quando não sei").
- **jrcruciani/trismegistus** (readme): roteador em 3 estágios **Triage → Modulation → Call**; **5 perguntas ortogonais** (`tier`, `effort`, `trap_risk`, `needs_plan`, `task_shift`) em 1 forward pass com **0 tokens de saída** (US$ 0,042/1M input); triagem **"<1 ms / ~110 ms warm"**; **fast-path de 0 ms** que pula a RTT quando `forced_s2`, `err_streak`, diff multi‑hunk ou stacktrace já exigem System 2 (**nunca desce para System 1**); preserva **Head+Tail (60% início + 40% fim, default 4000 chars)** + sinais estruturais (`has_images`, `has_stacktrace`, `has_diff`, `has_code_blocks`); *step pacing* só para scouts read‑only (default 2 leituras, <6000 chars); `LocalLogitsBackend` avalia as perguntas **em paralelo sob um deadline global de wall‑clock**; política declarativa versionada com `(policy_version, rule_id)` gravado em `ledger.db` e replay por `--policy` em `benchmarks/run_heldout.py`; circuit‑breaker `ModelHealthTracker` e fail‑open.
- **jspoelstra/msft-decision** (Ticker Lens): regra de agregação explícita — peso por impacto **High=1, Medium=2/3, Low=1/3, Cannot tell=0**, medidor −100..+100; histórias neutras puladas e contadas; **falha permanece "Unscored", nunca neutra**.
- **taswar/Decision-1-1-vs-Gemini-...-CSharp-Sample**: protocolo de comparação — 3 tarefas idênticas, `RUNS=5`, serviços **alternados a cada rodada** (mesmas condições de rede), publicando a **mediana**.
- **makautzn/microsoft-decision-lab** e **phenixita/decisionplayground**: padrão **gate barato → modelo de chat** e modo **recorded/replay** (exemplos gravados abrem sem credencial).
- **W3C Strategic Highlights (set/2019)** e **henry9028/market-report**: puro ruído no corpus.

## 2) O que funciona de verdade / o que falhou
- O único número de campo é auto‑declarado num readme de repo com **0 stars** (xbox-demo); é replay de nuvem, não inferência local. O "Artificial Analysis Decision Index v2.1 (+6 pontos, 2,2× mais rápido)" é citado de material da própria Microsoft, medido no demo.
- **O que falhou/não existe aqui**: nenhuma validação independente. O próprio microsoft-decision-lab diz que *"nothing in it benchmarks the model"*; o sample da taswar imprime tabela com *placeholders, not real results*. Trismegistus tem 1 star e números de readme (preço, latência warm) sem harness publicado. **Não há nenhum relato de usuário local** neste trecho.

## 3) O que o zylos deve copiar
- **Router de passagem única, 0 tokens gerados** (trismegistus/xbox-demo): um classificador minúsculo local que devolve N eixos de uma vez — `tamanho_de_contexto`, `precisao_necessaria`, `risco_de_armadilha`, `precisa_de_planos`, `troca_de_tarefa` — e decideExperts do MoE sem pagar decoding. É o que sustenta o p50 de ~141 ms vs ~1.626 ms no exemplo.
- **Regra de ouro: nunca quebrar o KV‑cache quente** (trismegistus: objetivo de design). No i5+RAM+GPU, reescrever o prefixo a cada turno mata o benefício; o roteador deve ser determinístico e ficar **no início do prompt**, para o prefixo permanecer reaproveitável entre SSD/RAM/VRAM.
- **Fast‑path determinístico antes do modelo** (trismegistus): se sinais estruturais (stacktrace, diff, blocos de código) já indicam "decompilar/analisar binário", **pula o roteador** e vai direto ao caminho caro — e **jamais faz downgrade às cegas** quando o roteador não viu a evidência (a "veto" de downgrades text‑only).
- **Abstenção + escala de impacto** (xbox-demo + Ticker Lens): para tarefas de decompilação, saída = probabilidade calibrada + bucket "não sei", e peso 1 / 2/3 / 1/3 / 0 na agregação. Isso é o que separa "melhor que as existentes" de "mais rápido e errado".
- **Harness de medição replicável**: política em JSON versionado, `(policy_version, rule_id)` em ledger e replay em held‑out (trismegistus), mais mediana com **N=5 e alternância A/B** (taswar). É assim que o zylos prova superioridade em vez de alegar.
- **Modo recorded** (decisionplayground / decision-lab): gravar saídas douradas para testar pipeline sem rodar o modelo de 35B — essencial num laptop.

## 4) Hype / não serve para o nosso PC
- Todo o Azure: Foundry, App Service B1, Container Apps, `minReplicas:1`, Managed Identity/RBAC, `disableLocalAuth`, Presenter PIN + budget de US$ 5 (xbox-demo, Ticker Lens) — irrelevantes offline.
- Slides de palco: canvas 60 fps, partículas Bézier, waffle histograms, badges "Done 605" (xbox-demo) — apresentação, não motor.
- Preços por 1M tokens e comparações de custo (US$ 0,0165 vs 0,1085) — não traduzem para inferência local em 4 bits.
- **Falta crítica**: este bloco não traz nada sobre MoE, offload RAM↔VRAM, speculative decoding ou GGUF. Isso tem que vir das outras partes do corpus; não dá para concluir nada sobre desempenho local a partir dele.

— claude-opus-5-5 via GhostCLI · entrada 11593 / saída 4549 tokens
