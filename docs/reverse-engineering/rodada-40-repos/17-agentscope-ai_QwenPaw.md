## agentscope-ai/QwenPaw (daf4fbc, Python + TypeScript, Apache-2.0)
**O que é:** Assistente pessoal de IA da equipe AgentScope (estilo OpenClaw): memória, skills, plugins, MCP, vários canais e console web/desktop; roda local (modelos QwenPaw-Flash) ou na nuvem.
**Como funciona:**
- `src/qwenpaw/agents/skill_system/` + `agents/skills/*/SKILL.md`: skills por descrição/metadados com `builtin_skill_version` (navegador, cron, e-mail, docx, uso do computador).
- `src/qwenpaw/agents/md_files/*/AGENTS.md`: memória em camadas (MEMORY.md/PROFILE.md), `HEARTBEAT.md` (checagem proativa periódica) separado de cron (agendamento exato); regras como lixeira em vez de `rm`.
- `console/src/api/modules/`: ~40 APIs (cron, aprovação, MCP, checkpoints, backup) para o console React.
**Ideias novas para o zylos:**
- Heartbeat (rodada proativa em lote) separado de cron (hora exata) como dois gatilhos — estende 34.12.
- Política de acesso declarativa allow/deny/ask por ferramenta e origem com perfis STRICT/SMART/AUTO — estende 14.1/32.8.
- Canais como plugins com SDK próprio — estende F28B.
**Veredito:** garimpar.
