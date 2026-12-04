---
name: testing-checklist-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria TESTING.md com checklist estruturado por tipo.
metadata:
  zylos:
    tags: [testing, tdd, checklist, quality, concept-6]
    related_skills: [test-driven-development, prd-author, verification-loop, evaluation-harness, spec-author, anti-slop-filter, mordida-protocol]
---
# Testing Checklist Author Skill

## When to Use
- Criar TESTING.md estruturado antes de implementar (Conceito #6)
- Definir checklist de testes por tipo (happy path, erro, regressão)
- Validar cobertura de testes pós-implementação
- Auditar conformidade com TDD e mordida

## Estrutura Obrigatória (TESTING.md)
| Tipo | Checklist | Status |
|------|-----------|--------|
| Happy Path | Fluxo principal funciona | ☐ |
| Validação | Inputs inválidos tratados | ☐ |
| Erro | Falhas recuperáveis | ☐ |
| Permissões | Acesso negado funciona | ☐ |
| Responsividade | Mobile/tablet/desktop | ☐ |
| Acessibilidade | Keyboard/screen reader | ☐ |
| Regressão | Features antigas intactas | ☐ |
| Performance | Render < threshold definido | ☐ |

## Regras
- Testes escritos ANTES ou EM PARALELO ao código (Conceito #6)
- Ciclo: Understand → Plan → Implement → Test → Review → Fix → Commit
- Teste verde do caminho feliz NÃO basta — ataque bordas, round-trip, isca real
- Mordida obrigatória: reverta o conserto e exija vermelho
- Otimizações de renderização são critérios de teste, não conceito separado
- Cross-link: TESTING.md → APP_FLOW.md, → IMPLEMENTATION_PLAN.md

## Pitfalls
- Teste só do caminho feliz = falso positivo
- Sem teste de regressão = feature nova quebra antiga
- Sem mordida = teste que passa mesmo com bug
- TESTING.md criado depois dos testes = doc pós-fato

## Verificação Pós-Criação
1. 8 tipos de teste presentes
2. Critérios objetivos por tipo
3. Thresholds de performance definidos
4. Links cruzados funcionam

## No zylos
- **Onde o resultado mora:** `TESTING.md` (raiz).
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler testing-checklist-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
