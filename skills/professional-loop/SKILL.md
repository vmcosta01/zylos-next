---
name: professional-loop
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Enforce o ciclo READ→...→UPDATE DOCS em toda tarefa.
metadata:
  zylos:
    tags: [loop, workflow, process, layer-3]
    related_skills: [handoff-author, verification-loop, project-memory-author, agents-rules-author, subagent-driven-dev, isolated-audit]
---
# Professional Loop Skill

## When to Use
- Enforcement do Loop Profissional Obrigatório em toda feature/tarefa
- Validar que nenhuma etapa foi pulada (READ→UNDERSTAND→PLAN→IMPLEMENT→TEST→REVIEW→FIX→COMMIT→UPDATE DOCS)
- Auditar conformidade com Camada 3 do Manifesto v3.1
- Treinar agentes no ciclo profissional completo

## O Loop Profissional (9 Etapas Obrigatórias)
| # | Etapa | Artefato Verificável | Gate |
|---|-------|---------------------|------|
| 1 | READ | Docs relevantes lidas (PRD, ARCH, SPEC) | Lista de docs confirmada |
| 2 | UNDERSTAND | Resumo do problema em próprio palavras | Resumo escrito |
| 3 | PLAN | Spec/plano aprovado antes de codar | Spec aprovada |
| 4 | IMPLEMENT | Código escrito seguindo spec | Código commitado |
| 5 | TEST | Testes escritos e passando | Testes verdes |
| 6 | REVIEW | Code review por par/auditor | Review APPROVED |
| 7 | FIX | Correções aplicadas se necessário | Fix commitado |
| 8 | COMMIT | Commit atômico com mensagem descritiva | Hash do commit |
| 9 | UPDATE DOCS | Docs atualizadas (MEMORY, DECISIONS, README) | Docs commitadas |

**Regra:** Este loop é INEGOCIÁVEL. Pular etapas = trabalho inválido. Cada etapa deve produzir artefato verificável.

## Procedimento de Enforcement
1. Antes de iniciar tarefa: verificar etapa 1 (READ)
2. Durante implementação: validar etapas 2-4
3. Após implementação: exigir etapas 5-7
4. Antes de merge: confirmar etapas 8-9
5. Se etapa pulada: bloquear e exigir completude

## Regras
- Loop é obrigatório para TODA feature/tarefa (Camada 3)
- Cada etapa produz artefato verificável (não verbal)
- Etapa pulada = trabalho inválido, independente de resultado
- Cross-link: Professional Loop → Handoff → Memory → Verification Loop
- Auditor pode exigir evidência de qualquer etapa

## Pitfalls
- Agente pula READ e começa a codar = contexto errado
- IMPLEMENT sem PLAN = código sem direção
- TEST depois de COMMIT = teste pós-fato
- UPDATE DOCS esquecido = docs desatualizadas
- Loop tratado como sugestão = violação sistêmica

## Verificação Pós-Criação
1. 9 etapas documentadas com artefatos
2. Procedimento de enforcement definido
3. Gate de bloqueio por etapa pulada configurado
4. Links para handoff/memory/verification funcionam
5. Teste de loop completo executado com sucesso

## No zylos
- **Onde o resultado mora:** todo ciclo de trabalho.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler professional-loop` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
