## spencermarx/open-code-review (373a6c3, TypeScript/Markdown, MIT)
**O que é:** "OCR": CLI/plugin do Claude Code que revisa PRs com vários revisores (personas) e repete revisão→correção até APPROVE, com portão de CI que exige essa revisão antes da humana.
**Como funciona:**
- `.claude/skills/ocr-review-loop/SKILL.md`: laço revisão→correção até APPROVE, no máximo 5 rodadas; deixa marcadores no PR (`<!-- ocr-review-loop:review round=… verdict=… personas=… sha=… -->`), mínimo 2 personas; NEEDS DISCUSSION para no humano.
- `.github/scripts/ocr-review-gate.ts` + workflow `ocr-review-gate.yml`: lê os marcadores (veredito, personas, SHA coberto) e controla o rótulo `needs-ocr-review`.
- `openspec/changes/archive/*`: estado em SQLite, sessões com retomada, veredito canônico de 3 estados.
**Ideias novas para o zylos:**
- Marcadores de revisão legíveis por máquina no PR, conferidos por um check de CI (a revisão cobre o SHA atual?) — estende 48.3/50.1 e a regra de revisão multimodelo dos lotes.
- Veredito de 3 estados com "precisa discutir" = parada para o Victor — estende 50.4.
- Exigir ≥2 revisores distintos para valer — estende 50.5.
**Veredito:** garimpar (forte).
