---
name: prd-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria PRDs com seções obrigatórias antes de codar.
metadata:
  zylos:
    tags: [prd, requirements, product, concept-1]
    related_skills: [architecture-author, implementation-plan-author, app-flow-author, spec-author, agents-rules-author, acceptance-criteria-author, review-prompts, anti-slop-filter, evaluation-harness]
---
# PRD Author Skill

## When to Use
- Criar Product Requirements Document para novo produto ou feature
- Definir WHAT + WHY antes de qualquer implementação
- Atualizar PRD existente após mudança de escopo ou pivot
- Auditar PRD contra os 22 conceitos canônicos (#1)

## Estrutura Obrigatória (Seções)
Todo PRD DEVE conter:
1. **Visão do Produto** — problema real e específico a resolver
2. **Target Users Específicos** — persona com nome, dor, comportamento atual (nunca "todos")
3. **Features Core** — lista priorizada com referência a APP_FLOW.md
4. **Research Summary** — o que foi investigado antes de definir
5. **Definition of Done** — critérios objetivos e verificáveis de completude
6. **Out of Scope** — lista explícita do que NÃO será feito nesta versão
7. **Métricas de Sucesso** — mensuráveis e versionadas
8. **Requisitos Funcionais/UX/Performance** — testáveis

## Regras
- Nenhum código é escrito sem PRD aprovado (Conceito #1)
- DoD e Out of Scope são OBRIGATÓRIOS e revisados por auditor adversarial
- Target users nunca podem ser genéricos ("todos", "usuários")
- Métricas de sucesso devem ter baseline e target numérico
- PRD é documento vivo: atualizado quando escopo muda
- Cross-link obrigatório: PRD → ARCHITECTURE.md, PRD → APP_FLOW.md, PRD → IMPLEMENTATION_PLAN.md

## Pitfalls
- PRD sem "Out of Scope" = scope creep garantido
- PRD com "usuários: todos" = produto para ninguém
- DoD diz "funciona" sem critério testável = declaração vazia
- Métrica sem baseline = impossível medir progresso
- PRD criado depois do código = documentação pós-fato (violação #4 anti-slop)

## Verificação Pós-Criação
1. Todas as 8 seções presentes
2. Target users específicos (não genéricos)
3. DoD com critérios testáveis
4. Out of Scope explícito
5. Métricas com baseline + target
6. Links para ARCHITECTURE.md e APP_FLOW.md existem

## No zylos
- **Onde o resultado mora:** `PRD.md` (raiz).
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler prd-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
