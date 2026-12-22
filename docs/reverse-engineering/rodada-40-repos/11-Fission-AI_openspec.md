## Fission-AI/OpenSpec (e6dd0c8, TypeScript, MIT)
**O que é:** CLI de desenvolvimento guiado por especificação: cada mudança vira deltas de spec revisáveis antes do código, depois mesclados nas specs vivas.
**Como funciona:**
- `src/core/planning-home.ts`: raiz `openspec/` com `specs/` (verdade atual) e `changes/<nome>/` (proposta, deltas, design, tarefas).
- `src/core/artifact-graph/`: grafo de artefatos com dependências; `status --json` marca done/ready/blocked pela existência de arquivos e gera instruções por artefato (context/rules/template).
- `skills/openspec-*.md` (12 skills: propose, apply, verify, sync, archive...): validação de tarefas por checkbox, mescla delta→spec, verificação tripla (completude, correção, coerência).
**Ideias novas para o zylos:**
- Deltas de spec (ADDED/MODIFIED/REMOVED/RENAMED com cenários WHEN/THEN) mesclados com validação — novo; estende F15/F45.
- Grafo de artefatos com estado por existência de arquivo e instrução por etapa — estende 45.1/45.2.
- Verificação tripla com "não se aplica/não verificado" honestos — estende 32.3/50.8.
- Arquivar várias mudanças resolvendo conflitos pela evidência no código — estende 34.3/F31.
**Veredito:** garimpar (forte).
