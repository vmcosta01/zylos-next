<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas/ideias concretas que aparecem no material

**Trismegistus** (`jrcruciani/trismegistus`, v1.1.0) é a única peça com números:
- Roteador cognitivo de 3 estágios **Triage → Modulation → Call**, com triagem "`<1ms / ~110ms warm`" e fast-path S2 em `0ms` quando `forced_s2`, `err_streak`, diff multi-hunk ou stacktrace já impõem System 2 — **nunca** downgradando para System 1 (README).
- Backend de decisão avalia **5 perguntas ortogonais em 1 forward pass** (`tier`, `effort`, `trap_risk`, `needs_plan`, `task_shift`) com **0 tokens de saída**, custo declarado de **$0,042/1M tokens de entrada**, multimodal e **32K de contexto** (README).
- Truncamento **Head+Tail: 60% início + 40% fim, default 4000 chars**, mais sinais estruturais `has_images`, `has_stacktrace`, `has_diff`, `has_code_blocks`; veto de downgrade quando o backend não consegue inspecionar a imagem (README).
- Políticas **declarativas versionadas** (`policies/default_v1.json`), cada decisão registra `(policy_version, rule_id)` em `ledger.db`, com replay em `benchmarks/run_heldout.py` (README).
- `LocalLogitsBackend` avalia **todas as perguntas concorrentemente** (`ThreadPoolExecutor`) sob **um deadline global**; `ModelHealthTracker` é circuit-breaker com **fail-open**; thresholds empíricos 2D + hardening de "false-S1"; *step pacing* só para passos de leitura (default `read_streak <= 2`, `< 6000` chars, sem stacktrace) (README).
- Regra de ouro do autor: nunca quebrar **KV-cache quente**, nunca trocar de modelo só para cortar custo; tokens só caem se resultarem em mais rápido com precisão igual/maior (README).

**Taswar/Decision-1-1-vs-Gemini-Decision-1-CSharp-Sample** — não mede nada (tabela com placeholders), mas traz método: 3 casos (ticket-text, screenshot, invoice-pdf), `RUNS` default **5**, alternância dos serviços a cada rodada para igualar rede, **mediana** de latência + tokens de entrada + custo; tipos de pergunta `choice`, `score`, `noul` (probabilidade); e a API da Microsoft aceita **só imagem**, PDF reportado como `not supported` (README).

**W3C Strategic Highlights (2019)** e **henry9028/Application-Monitoring-...Market** são ruído/SEO; nada sobre decisão ou inferência local.

## 2) O que funciona de verdade e o que falhou

- Não há no material nenhum relato de usuário, nem KLD, PPL, tok/s ou RAM: a parte 8 está poluída (doc W3C + relatório de mercado). Logo, **não existe validação prática local aqui**.
- Tudo que se sabe do Trismegistus é autodeclaração do README, não medição independente; e ele foi "tuned" para **Copilot + Foundry**, com failover OpenRouter/Vercel.
- Falha documentada explicitamente: o caso PDF não é suportado por um dos backends (Taswar) e o benchmark ainda publica placeholders (Taswar).
## 3) O que o zylos deve copiar/combinar

1. **"5 perguntas em 1 forward, 0 tokens de saída"** (Trismegistus): o roteador do zylos deve ser um classificador de logits, não geração — um único passe decide tier/effort/needs_plan/task_shift.
2. **`LocalLogitsBackend` + deadline global** (Trismegistus): em Rust, `tokio` com um único orçamento de tempo cobrindo roteador + draft + alvo; é o que evita "travar" ao usar SSD+RAM+GPU juntos.
3. **Políticas versionadas + `ledger` + replay de heldout** (Trismegistus): sem isso não dá para provar que a versão 4-bit é melhor; com isso, cada decisão fica auditável.
4. **Metodologia de benchmark do Taswar**: mesmas entradas, alternar backends por rodada, `RUNS>=5`, **mediana** — é o mínimo para alegar superioridade.
5. **Head+Tail 60/40 + flags estruturais** (Trismegistus) aplicado ao "decompilador": truncar binário/desmontagem preservando início e fim e marcando `has_stacktrace`/`has_code_blocks`-equivalentes.
6. **Fail-open + circuit breaker + "nunca downgrada" + KV-cache preservado** (Trismegistus): roteador e rascunho especulativo devem **compartilhar o mesmo prefixo de KV** e degradar para o caminho padrão em vez de derrubar o processo.
7. Interface `noul` (probabilidade calibrada) em vez de rótulo duro.
8. Lacuna: **nada no material cobre offload SSD+RAM+GPU** — essa parte não está resolvida por essa coleta.

## 4) Hype / não serve para o PC

- Microsoft-Decision-1.1 e Gemini Decision 1 são **APIs em nuvem**; os `$0,042/1M` e 32K de contexto não se traduzem para o i5-13420H. Copie a arquitetura, não o backend.
- "`<1ms / ~110ms warm`", "warm TLS Keep-Alive" e "sub-ms fast-path" (Trismegistus) dependem de RTT de rede; localmente meaningless.
- *Cross-Family Critique Gate* e *multi-provider specialty delegation* exigem vários modelos simultâneos — inviável com 6 GB de VRAM.
- As 5 perguntas de triagem podem custar caro demais: nada no material mede isso; meça antes, ou o roteador vira gargalo do MoE A3B.
- Doc W3C/2019 (WebGPU, WebXR, EPUB) e o repo de "market report": ignore.

— claude-sonnet-5-5 via GhostCLI · entrada 10442 / saída 3322 tokens
