### 2027-01-01 — Roteiro único de conferência (skill `conferir-pronto`)

- Toda mudança que não é só de texto passa por um roteiro só antes de ser dada como pronta: ligar um zylos separado, usar como a pessoa usaria, tentar quebrar e contar o que foi visto (`skills/conferir-pronto/SKILL.md`, com atalho em `.claude/skills/`).
- `zylos-cockpit-navegador --ligar` sobe o gateway e o painel de verdade numa pasta isolada, com modelo de mentira por roteiro (`apps/zylos-cockpit/navegador/src/ligar.rs`).
