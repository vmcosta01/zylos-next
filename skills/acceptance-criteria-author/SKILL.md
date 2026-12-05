---
name: acceptance-criteria-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Define DoD e Out of Scope testáveis por spec/PRD.
metadata:
  zylos:
    tags: [dod, out-of-scope, acceptance, concept-20]
    related_skills: [prd-author, spec-author, testing-checklist-author, verification-loop]
---
# Acceptance Criteria Author Skill

## When to Use
- Definir Definition of Done (DoD) com critérios objetivos e verificáveis
- Documentar Out of Scope explícito para PRD, spec ou fase
- Garantir que nenhum trabalho seja considerado completo sem DoD verde (Conceito #20)
- Auditar conformidade de critérios antes de promover entrega

## Estrutura Obrigatória

### Definition of Done (DoD)
| Critério | Verificação | Status |
|----------|-------------|--------|
| Todos os testes unitários passam | `cargo test -p <crate>` | ☐ |
| Clippy clean sem warnings | `cargo clippy -- -D warnings` | ☐ |
| Coverage ≥ threshold definido | `cargo llvm-cov` | ☐ |
| Docs atualizadas (README, CHANGELOG) | Review manual | ☐ |
| Security scan limpo | `cargo audit` | ☐ |
| Performance dentro do SLA | Benchmark comparado | ☐ |
| Auditoria adversarial APPROVED | Relatório em evals/audits/ | ☐ |

### Out of Scope
Lista explícita do que NÃO será feito nesta versão/fase/spec:
- Feature X → adiada para v2.0
- Integração Y → depende de API externa não disponível
- Refatoração Z → risco alto, postergada

**Regra:** Sem DoD = trabalho infinito. Sem Out of Scope = scope creep. Ambos revisados por auditor adversarial.

## Regras
- DoD e Out of Scope são OBRIGATÓRIOS em toda spec/PRD/fase (Conceito #20)
- Critérios DEVEM ser testáveis (não "funciona bem")
- DoD é insumo para panel.mjs e verification-loop
- Out of Scope verificado por scope-guard hook
- Cross-link: DoD → TESTING.md → EVALUATION.md → HANDOFF_[fase].md
- Revisão obrigatória por auditor ≠ gerador

## Pitfalls
- DoD diz "funciona" sem critério testável = declaração vazia
- Spec sem seção "Out of Scope" = agente inventa features
- DoD sem métrica de performance = regressão invisível
- Out of Scope implícito = expectativa desalinhada
- DoD aprovado pelo mesmo agente que implementou = viés

## Verificação Pós-Criação
1. DoD tem ≥ 5 critérios testáveis
2. Out of Scope lista ≥ 3 exclusões explícitas
3. Cada critério tem comando/teste de verificação
4. Links para TESTING.md e EVALUATION.md funcionam
5. Review por auditor ≠ gerador documentado

## No zylos
- **Onde o resultado mora:** seções DoD e Fora do escopo do `PRD.md` e de cada fase do `docs/PLANO-100.md`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler acceptance-criteria-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
