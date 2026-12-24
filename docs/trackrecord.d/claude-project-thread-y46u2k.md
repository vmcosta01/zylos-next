### 2026-12-24 — 13.7 / F39.45: rodada noturna em série e só com modelos vivos

A noite 51494658144 (24/12) foi cancelada às ~04:51Z: ocupava os dois executores do PC e travava o `delegar`.

- 🟡 Um job do PC por vez: `ao-vivo` espera o `sandbox-nativo` (`needs` + `!cancelled()`) e roda com `max-parallel: 1`; o outro executor fica para o `delegar`. Modelos que começarem depois das 7h de Brasília continuam pulados.
- 🟡 Matriz só com os modelos que a GhostCLI serve em 24/12 (`GET /v1/models`: claude-sonnet-5-5, claude-gpt-6.3-astra, claude-opus-5-6, claude-fable-5.2; Sonnet também por texto). Hy4, DeepSeek, GLM-5.3, GLM-5.3-Flash e MiMo davam HTTP 404. `evolucao-skills` deixou o GLM-5.3-Flash.
- 🟡 Teto por execução 0,30 → 0,60 USD (preço pessimista): o gpt-6-astra passava do teto em 9 exemplos.
- 🟡 Sandbox nativo 60 → 120 min (com `-j 1` e target frio estourou no 4º bloco).
- 🟡 Prova formal: `--allow-anneal-unstable` saiu do `inspect --diff` (o anneal recusa os dois juntos).
- Hora: a agenda é 22h23 UTC (19h23 de Brasília) de propósito, porque o GitHub atrasa 5 a 8 h; saiu às 23h48 de Brasília, dentro da janela 23h–7h.
- Evidência: só a próxima noite real (aceite = noite com os jobs do PC em série e a tabela da F39.45 no resumo).
