---
name: project-memory-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria MEMORY.md, DECISIONS.md e TASKS.md estruturados.
metadata:
  zylos:
    tags: [memory, decisions, tasks, documents, concept-7]
    related_skills: [handoff-author, implementation-plan-author, prd-author, architecture-author]
---
# Project Memory Author Skill

## When to Use
- Criar/atualizar MEMORY.md com estado atual do projeto
- Registrar decisões técnicas em DECISIONS.md (ADRs)
- Manter TASKS.md como board estruturado de trabalho
- Garantir que contexto sobreviva entre sessões (Conceito #7)

## Diferença Fundamental
| Arquivo | Propósito | Atualização |
|---------|-----------|-------------|
| **MEMORY.md** | Estado atual, lições, failed approaches, comandos | A cada sessão |
| **DECISIONS.md** | ADRs com contexto, decisão, racional, consequências | Sempre que decisão técnica for tomada |
| **TASKS.md** | Board estruturado (Next/Progress/Done/Blocked/Backlog) | Continuamente |

**Regra:** Se não está em disco, não existe na próxima sessão. Documentos vivos são o cérebro persistente do projeto.

## Estrutura Obrigatória

### MEMORY.md (Template Mínimo)
```markdown
## Decisions
- [DATA] Decisão X porque Y

## Current State
- O que está funcionando
- O que está em progresso

## Known Issues
- Bugs abertos com impacto

## Lessons Learned
- O que aprendemos nesta sprint

## Failed Approaches
- O que tentamos e NÃO funcionou (evitar repetição)

## Useful Commands
- Comandos frequentes do projeto
```

### DECISIONS.md (Formato ADR)
```markdown
## ADR-{NNN}: {Título}
- **Data:** YYYY-MM-DD
- **Status:** Proposed | Accepted | Deprecated | Superseded
- **Contexto:** Por que esta decisão é necessária
- **Decisão:** O que foi decidido
- **Alternativas Consideradas:** Opções rejeitadas com rationale
- **Consequências:** Impactos positivos e negativos
- **Referências:** Links para specs, PRs, issues
```

### TASKS.md (Board Estruturado)
```markdown
## Next (Priorizado)
- [ ] Task 1 — descrição breve

## In Progress (Máx 3)
- [~] Task 2 — quem está trabalhando

## Completed
- [x] Task 3 — link para artefato/PR

## Blocked
- [!] Task 4 — razão + dependência

## Backlog
- [ ] Task 5 — futuro
```

## Regras
- Documentos atualizados a cada sessão (Conceito #7, #17)
- MEMORY.md NUNCA é dump de conversa — é resumo estruturado
- Failed approaches documentados previnem repetição de erros
- TASKS.md tem limite de 3 itens em In Progress
- DECISIONS.md usa formato ADR com alternativas rejeitadas
- Cross-link: MEMORY.md ↔ DECISIONS.md ↔ TASKS.md ↔ HANDOFF_[fase].md

## Pitfalls
- Memory.md como dump de conversa = inútil para próxima sessão
- Task board sem seção "Blocked" = blockers invisíveis
- DECISIONS.md sem alternativas rejeitadas = escolha não fundamentada
- Documentos desatualizados = agente trabalha com contexto falso
- Lições aprendidas não documentadas = erros repetidos

## Verificação Pós-Criação
1. MEMORY.md tem todas as 6 seções do template
2. DECISIONS.md segue formato ADR
3. TASKS.md tem as 5 seções do board
4. Failed approaches documentados
5. Links cruzados entre os 3 arquivos funcionam
6. Data de última atualização preenchida

## No zylos
- **Onde o resultado mora:** `MEMORY.md`, `DECISIONS.md` e `TASKS.md` (raiz).
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler project-memory-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
