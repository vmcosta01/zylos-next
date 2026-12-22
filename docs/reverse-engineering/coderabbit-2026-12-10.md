# CodeRabbit — análise para o zylos (2026-12-10)

Fonte: documentação pública (docs.coderabbit.ai). O CodeRabbit é serviço em nuvem de código fechado; não há código para ler.

## O que é
Revisor de código por IA que entra no GitHub como app: a cada PR, comenta linha a linha, resume a mudança e responde quando chamado no PR. Tem CLI (inclusive Windows) e extensões de editor para revisar antes do PR.

## Planos (2026-12)
- Free: resumos de PR e poucas revisões pela CLI/editor.
- Open Source: para repositórios públicos, sem custo, com os recursos do antigo plano Team; 1 a 10 revisões de PR por hora conforme a popularidade, 100 a 300 arquivos por revisão.
- Essentials, Advanced e Enterprise: pagos, com mais revisões por hora, segurança (bloqueio de merge) e SSO.

## Recursos relevantes
1. Revisão automática de cada PR, com resumo e comentários por linha.
2. Lê sozinho AGENTS.md e CLAUDE.md; aceita instruções por pasta (`path_instructions` no `.coderabbit.yaml` ou arquivos em `.coderabbit/instructions/`).
3. Regras ast-grep e verificações de passa/não passa antes do merge (planos pagos).
4. Aprendizados: guarda as correções feitas nas respostas; `@coderabbitai emit path instructions` abre um PR com as regras aprendidas nos últimos 7 dias.
5. CLI com modo agente: saída NDJSON e `--gate major`, que sai com código 2 quando há achado grave. Exige login e internet.
6. Novos módulos: Triage (fila priorizada de PRs), Explain (PR navegável), Verify (testa o app rodando numa sandbox), Coding Agent.

## O que o zylos já tem
- Revisão por autor e auditor de modelos diferentes, com teto de gasto: `crates/zylos-prs/src/revisao.rs`.
- Lições da fila de merge: `crates/zylos-prs/src/licoes.rs`.
- Regras de merge sem perguntar, conferidas no diff: `crates/zylos-prs/src/regras.rs`.
- Fila em lotes com divisão ao meio: `crates/zylos-prs/src/fila.rs`.
- Explicação de conflitos por outro modelo: `crates/zylos-prs/src/revisor.rs`.

## Decisão
Victor escolheu (2026-12-10) **não instalar** o CodeRabbit no repositório e só trazer as ideias: F48 (48.1 a 48.6) no `docs/PLANO-100.md`.

## Fontes
- https://docs.coderabbit.ai/management/plans.md
- https://docs.coderabbit.ai/llms.txt
- https://docs.coderabbit.ai/pr-reviews/review-instructions.md
- https://docs.coderabbit.ai/cli
