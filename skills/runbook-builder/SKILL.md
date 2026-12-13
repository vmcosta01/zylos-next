---
name: runbook-builder
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Gera workflows multi-agente reutilizáveis como runbooks.
metadata:
  zylos:
    tags: [orchestration, workflow, automation]
    related_skills: [sop-author, pop-author, playbook-author, soar-orchestration, dev-team-session, council-decision, verification-loop]
---
# Runbook Builder Skill

## When to Use
- Write operational runbooks for individual crates, apps, or system phases
- Document multi-agent workflows as reusable YAML pipelines
- Create or update a centralized runbook index/README
- Audit runbook coverage gaps across a workspace

## Crate/App Runbook Structure (3-Tier Depth)
Every crate/app runbook MUST follow this exact section order:
1. **Visão Geral** — purpose, modules, integration points (all levels read this)
2. **Nível Senior** — architecture decisions, rejected alternatives, benchmarks, security model, trade-off tables
3. **Nível Pleno** — build/test commands, public API examples, env vars table, operational checklists, troubleshooting table
4. **Nível Júnior** — step-by-step execution with exact commands and expected output, escalation rules
5. **Referências Cruzadas** — links to source paths, phase runbooks, specs, handoffs

Pitfall: Never skip the 3-tier structure even for small crates — junior devs need executable steps, seniors need decision rationale; collapsing tiers produces docs that serve neither.

Pitfall: The 3-tier structure applies to ALL runbooks and playbooks, not just crate-level docs. Phase runbooks, integration guides, deployment procedures, and operational playbooks must all follow the same Senior/Pleno/Júnior depth separation. User preference (m02472) is universal across documentation types.

## Runbook Index Maintenance
When creating new runbooks, ALWAYS update the central `runbooks/README.md` in the same session:
1. Add entry to the appropriate table (Fase / Sprint / Crate-App / Task)
2. Update metrics table (total runbooks, crates documented, tests covered)
3. Add to gaps section if component is placeholder-only

Pitfall: Use `patch` instead of `write_file` for README updates after any partial read — `write_file` refuses overwrite when the file was read with offset/limit pagination, and retrying the same write loops indefinitely.

## Multi-Agent Workflow Runbooks (YAML)
```yaml
name: [nome-runbook]
trigger: [manual|cron|event]
agents:
  - role: [papel]
    profile: [perfil-do-bot]
    input: [o que recebe]
    output: [o que entrega]
steps:
  - id: step1
    agent: [role]
    action: [descrição]
    depends_on: []
gates:
  - after: step1
    criteria: [condição de aprovação]
```

## Rules
- Every runbook step must have explicit input/output
- Gates are mandatory between critical phases
- Runbooks must be versioned and testable
- Every runbook MUST reference its parent playbook (strategy) and corresponding SOAR workflow (orchestration) if one exists
- Crate-specific runbooks SHOULD reference corresponding POPs in `playbooks/pop-*.md` for standardized operational procedures
- Tridirectional cross-linking is mandatory: Runbook → Playbook, Runbook → SOAR, Runbook → POP/SOP (if applicable), and all must link back to this runbook
- Crate runbooks require real test counts and verified commands, not placeholders
- Coverage audit: list all crates/apps, cross-reference against existing runbooks, document gaps in README

## Project-Level Documentation (Task 7.2.2 Pattern)
When completing a major phase, produce these six docs in the repo root or `docs/`:
1. `README.md` — Quick start (<5 min), architecture overview, crate/test summary table, feature list, config reference
2. `docs/ARCHITECTURE.md` — C4 diagrams (System Context, Container, Component), data flow, design decisions table with ADR refs
3. `docs/DEPLOYMENT.md` — Bare metal + Docker + K8s guides, env vars table, production checklist, performance targets, troubleshooting
4. `docs/CONTRIBUTING.md` — Dev workflow, code standards, commit conventions, testing requirements, error handling patterns
5. `docs/MIGRATION.md` — Upgrade path from predecessor system, breaking changes, rollback plan
6. `docs/FAQ.md` — Top 20 questions covering general, architecture, operations, development, troubleshooting, performance

Pitfall: Create all six docs in parallel batches when finishing a phase — deferring them produces stale docs that diverge from implementation; writing them immediately after tests pass ensures accuracy.

## No zylos
- **Onde o resultado mora:** `runbooks/*.md` e `docs/soar/runbooks/*.yaml`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler runbook-builder` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).

## Autoconferência
1. O runbook segue os três níveis (Senior, Pleno, Júnior), mais Visão Geral e Referências Cruzadas.
2. Todo passo tem entrada e saída explícitas.
3. Há gates de decisão entre as fases críticas.
4. O runbook aponta o playbook pai e o workflow SOAR correspondente, quando houver.
5. Os comandos de build e teste foram rodados e os resultados reais estão no documento, sem marcadores.
6. O índice `runbooks/README.md` foi atualizado na mesma sessão.
