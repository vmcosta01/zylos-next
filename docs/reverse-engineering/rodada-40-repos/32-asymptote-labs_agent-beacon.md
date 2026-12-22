## asymptote-labs/agent-beacon (14e5945, Go/TypeScript, MIT)
**O que é:** Agente local de telemetria ("camada de memória") que captura sessões de 20+ harnesses (Claude Code, Cursor, Codex etc.), normaliza em eventos OTel e transforma o histórico em memória revisada e reutilizável.
**Como funciona:**
- `pkg/asymptoteobserve/runtimelogappend.go` + `runtimelogrotate.go`: um único append com trava e deduplicação; a rotação nunca apaga o que ainda não foi enviado (mínimo de 50 arquivos).
- `pkg/asymptoteobserve/learning_skill.go`: memória aprovada vira SKILL.md com nome determinístico, proveniência (`beacon_memory_id`) e gatilho.
- `beacon-sandbox/check/verdict.go`: veredito como função pura dos artefatos no disco; INCONCLUSIVE não silencia achados graves.
**Ideias novas para o zylos:**
- Importar sessões de outros agentes (Claude Code, Cursor, Codex) do PC do Victor para a memória do zylos, com revisão antes de virar skill — estende F33 (autoaprendizado) e F22.
- Eventos marcados "observado" vs "inferido" — estende 23.9.
- Veredito INCONCLUSIVE que ainda deixa falhas graves reprovarem — estende 34.18/F36.
- Rotação de log que respeita envio pendente — estende 46.5.
**Veredito:** garimpar (forte).
