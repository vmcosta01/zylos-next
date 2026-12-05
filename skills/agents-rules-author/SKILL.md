---
name: agents-rules-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria AGENTS.md/RULES.md com regras enforceáveis.
metadata:
  zylos:
    tags: [agents, rules, conventions, concept-4]
    related_skills: [prd-author, architecture-author, spec-author, project-structure-author]
---
# Agents Rules Author Skill

## When to Use
- Criar AGENTS.md ou RULES.md para novo projeto
- Definir convenções de código, segurança e boundaries para agentes
- Atualizar regras existentes após mudança de stack ou processo
- Auditar conformidade com Conceito #4

## Estrutura Obrigatória (8 Seções)
Todo AGENTS.md/RULES.md DEVE conter:

### 1. Contexto do Projeto
- Nome, linguagem, framework, propósito
- Links para PRD.md, ARCHITECTURE.md, SECURITY.md

### 2. Arquivos Obrigatórios Antes de Codar
- Lista de docs que o agente DEVE ler antes de qualquer tarefa
- Ordem de leitura recomendada

### 3. Convenções de Código
- Naming (crates, modules, types, functions, constants)
- Error handling (quando usar thiserror vs anyhow, proibição de unwrap)
- Async patterns (runtime, cancellation, blocking)
- Safety (unsafe policy, validation de inputs)
- Testing (TDD, cobertura, property-based)
- Documentation (doc comments, README por crate)

### 4. Regras de Segurança
- Secrets (nunca commitar, usar env vars)
- Authorization (server-side always)
- Sandboxing (WASM/Docker para tools terceiros)
- Input validation (serde, jsonschema)

### 5. Boundaries (O Que NÃO Mudar Sem Approval)
- Estrutura de crates/diretórios
- Dependências workspace-level
- Protocolos de comunicação
- Schema de banco de dados
- Configurações de CI/CD
- Próprio AGENTS.md

### 6. Loop Profissional Obrigatório
- READ → UNDERSTAND → PLAN → IMPLEMENT → TEST → REVIEW → FIX → COMMIT → UPDATE DOCS
- Cada etapa deve produzir artefato verificável

### 7. Auditoria Dupla Obrigatória
- Auditoria adversarial (juiz ≠ gerador) ao final de cada fase
- Auditoria isolada de verificação pós-correção
- Relatórios salvos em evals/audits/

### 8. Comandos Úteis
- Build, check, lint, format, test, coverage, audit, bench
- Comandos específicos do projeto

## Regras
- AGENTS.md criado ANTES de delegar à IA (Conceito #4)
- Regras devem ser específicas e enforceáveis (não genéricas)
- Hooks automáticos devem enforce regras quando possível
- Boundaries explícitos previnem mudanças não autorizadas
- Cross-link: AGENTS.md → PRD.md, → ARCHITECTURE.md, → SECURITY.md
- Revisão obrigatória após mudança de stack ou processo

## Pitfalls
- AGENTS.md genérico ("seja cuidadoso") = inútil
- Regra sem hook = sugestão ignorada
- Boundaries não definidos = agente muda arquitetura sem approval
- Loop profissional omitido = agente pula etapas
- Comandos desatualizados = agente usa flags erradas

## Verificação Pós-Criação
1. Todas as 8 seções presentes
2. Convenções específicas (não genéricas)
3. Boundaries explícitos
4. Loop profissional documentado
5. Comandos testados e funcionais
6. Links cruzados funcionam

## No zylos
- **Onde o resultado mora:** `AGENTS.md` e `RULES.md` (raiz).
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler agents-rules-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
