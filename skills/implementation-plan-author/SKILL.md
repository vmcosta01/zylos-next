---
name: implementation-plan-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria IMPLEMENTATION_PLAN.md com fases gateadas.
metadata:
  zylos:
    tags: [implementation-plan, phases, gates, concept-19]
    related_skills: [prd-author, architecture-author, task-tracker, verification-loop, spec-author, acceptance-criteria-author, handoff-author, professional-loop]
---
# Implementation Plan Author Skill

## When to Use
- Decompor features em fases com entregáveis verificáveis (Conceito #19)
- Criar plano de implementação antes de codar
- Definir gates de verificação entre fases
- Auditar conformidade com vertical slices

## Estrutura Obrigatória por Fase
Cada fase DEVE conter:
1. **Objetivo** — uma frase do que esta fase entrega
2. **Tarefas Numeradas** — atômicas, com dependências explícitas
3. **Entregável Verificável** — artefato concreto (código, teste, doc)
4. **Critérios de Aceitação** — testáveis, não subjetivos
5. **Out of Scope da Fase** — o que NÃO entra nesta fase
6. **Gate de Verificação** — condição objetiva para avançar à próxima fase

## Regras
- Uma fase de cada vez; gate verde antes da próxima (Conceito #19)
- Vertical slices preferidas sobre camadas horizontais
- Cada fase gera artefato provável (teste, screenshot, log)
- Gate usa verificar-gate hook quando disponível
- Cross-link: IMPLEMENTATION_PLAN.md → PRD.md, → TASKS.md, → HANDOFF_[fase].md
- Planos multi-fase unificados DEVEM incluir: tabela de compliance Manifesto (10 camadas), matriz de documentos obrigatórios por fase/tipo, apêndice de skills auto-invocadas por gatilho, timeline com paralelismo explícito, riscos e mitigações, decisões arquiteturais pendentes (ADRs)
- Todo documento operacional (playbook, POP, runbook, SOAR, POT) listado na matriz DEVE ser gerado via a skill documental correspondente (pasta `skills/` do zylos) — write_file direto viola Layer 9 do Manifesto
- TrackRecord e DecisionsLog criados junto com o plano, não depois

## Pitfalls
- Agente recebe "build the entire app" = violação
- Fase N+1 começa sem gate verde na fase N = violação
- Tarefa não-atômica = impossível verificar completude
- Critério de aceitação subjetivo ("funciona bem") = inútil
- Sem out-of-scope por fase = scope creep intra-fase
- Plano multi-fase sem matriz documental = documentos esquecidos ou criados sem skill
- ADRs listados mas sem critérios de decisão/validação = decisões adiadas indefinidamente
- Paralelismo implícito (não documentado) = conflitos de dependência em execução
- TrackRecord criado após início da fase = entradas cronológicas perdidas

## Verificação Pós-Criação
1. Todas as fases têm as 6 subseções
2. Gates definidos com critérios objetivos
3. Dependências entre tarefas explícitas
4. Links para PRD.md e TASKS.md funcionam
5. Vertical slices identificadas
6. Matriz de documentos por fase preenchida (se multi-fase)
7. Skills documentais mapeadas por gatilho (se multi-fase)
8. TrackRecord e DecisionsLog existem e estão cross-linkados
9. ADRs pendentes têm critérios de decisão e validação definidos

## No zylos
- **Onde o resultado mora:** `docs/PLANO-100.md` e `docs/IMPLEMENTATION_PLAN.md`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler implementation-plan-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
