---
name: spec-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria specs técnicas granulares antes de gerar código.
metadata:
  zylos:
    tags: [spec, requirements, technical, concept-5]
    related_skills: [prd-author, implementation-plan-author, testing-checklist-author, test-driven-development]
---
# Spec Author Skill

## When to Use
- Criar especificação técnica para cada feature/tarefa antes de gerar código
- Definir contexto, constraints e critérios de aceitação testáveis por tarefa
- Documentar arquivos relevantes e testes esperados para implementação
- Garantir que nunca se codifique sem spec aprovada (Conceito #5)

## Diferença Fundamental
| Tipo | Escopo | Público | Exemplo |
|------|--------|---------|---------|
| **PRD** | Produto inteiro (WHAT + WHY) | Stakeholders, PM | "Build a todo app" |
| **Spec** | Uma feature/tarefa específica (HOW) | Dev, Agente | "Add CRUD for tasks with SQLite" |
| **APP_FLOW** | Jornada do usuário (telas/estados) | Designer, Frontend | "Task list screen states" |
| **Implementation Plan** | Sequência de fases com gates | Tech Lead | "Phase 1: DB schema + CRUD" |

**Regra:** Nunca "build my app" — sempre spec granular por tarefa. Spec é o contrato entre quem planeja e quem implementa.

## Estrutura Obrigatória (6 Seções)
Toda spec DEVE conter:

### 1. Contexto
- Qual PRD/feature esta spec cobre
- Qual fase do IMPLEMENTATION_PLAN.md
- Dependências de outras specs/tasks

### 2. Tarefa
- Descrição objetiva do que será implementado
- Escopo delimitado (uma feature, não o produto inteiro)
- Out of scope da tarefa (o que NÃO entra aqui)

### 3. Arquivos Relevantes
- Lista explícita de arquivos que serão criados/modificados
- Paths completos
- Dependências externas (crates, packages, APIs)

### 4. Constraints
- Regras técnicas obrigatórias (linguagem, framework, padrão)
- Limites de performance (latência, memória, throughput)
- Regras de segurança aplicáveis
- Compatibilidade (versões, backward compat)

### 5. Critérios de Aceitação
- Lista de condições testáveis (não subjetivas)
- Cada critério deve ter um teste ou verificação associada
- Formato: "DADO X, QUANDO Y, ENTÃO Z" (BDD) ou equivalente

### 6. Testes Esperados
- Lista de testes que devem ser escritos (ANTES ou EM PARALELO ao código)
- Tipos: unit, integration, e2e, property-based
- Cobertura mínima esperada

## Regras
- Spec escrita ANTES de gerar código (Conceito #5)
- Critérios de aceitação DEVEM ser testáveis (não "funciona rápido")
- Arquivos relevantes DEVEM estar listados (agente não adivinha escopo)
- Out of scope da tarefa é OBRIGATÓRIO (previne scope creep intra-tarefa)
- Cross-link: Spec → PRD.md, Spec → IMPLEMENTATION_PLAN.md, Spec → TESTING.md
- Nomenclatura: `specs/<feature>-<tarefa>.md` ou inline no PRD
- Review obrigatório por auditor adversarial antes de implementar

## Pitfalls
- Spec diz "deve funcionar rápido" sem métrica = critério vazio
- Spec sem arquivos listados = agente adivinha escopo e erra
- Spec sem out of scope = agente adiciona features não solicitadas
- Critérios subjetivos ("código limpo") = impossível verificar
- Spec criada depois do código = documentação pós-fato (violação)
- Especificar solução em vez de problema = limita criatividade do agente

## Verificação Pós-Criação
1. Todas as 6 seções presentes
2. Critérios de aceitação são testáveis (não subjetivos)
3. Arquivos relevantes listados com paths
4. Out of scope da tarefa definido
5. Links para PRD e Implementation Plan funcionam
6. Review aprovado por auditor antes de implementar

## No zylos
- **Onde o resultado mora:** `specs/*.md`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler spec-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
