---
name: app-flow-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria APP_FLOW.md com jornada e estados de UI.
metadata:
  zylos:
    tags: [app-flow, user-journey, ui-states, concept-18]
    related_skills: [prd-author, design-system-author, implementation-plan-author, review-prompts]
---
# APP_FLOW Author Skill

## When to Use
- Mapear jornada do usuário antes de codar UI (Conceito #18)
- Documentar telas, ações, respostas e estados obrigatórios
- Validar cobertura de estados antes de implementar
- Auditar conformidade com DESIGN_SYSTEM.md

## Estrutura Obrigatória
Para cada tela/fluxo:
1. **Entrada** — como o usuário chega nesta tela
2. **Ações Possíveis** — lista de interações disponíveis
3. **Respostas do Sistema** — feedback para cada ação
4. **Estados Obrigatórios** — loading, empty, error, success, validation, disabled
5. **Saída/Recuperação** — para onde vai após ação ou como recupera de erro

## Regras
- APP_FLOW.md é OBRIGATÓRIO antes de qualquer UI (Conceito #18)
- Cada tela DEVE listar todos os 6 estados obrigatórios
- Fluxo testável manualmente antes de codar
- Insumo para proof.mjs (prova de cobertura de estados)
- Cross-link: APP_FLOW.md → DESIGN_SYSTEM.md, → PRD.md, → TESTING.md

## Pitfalls
- Começar a codar telas sem APP_FLOW.md = trabalho inválido
- Tela implementada sem estado de erro definido = bug de UX
- Estados listados mas não testados = doc falsa
- Fluxo sem recuperação de erro = usuário preso

## Verificação Pós-Criação
1. Todas as telas do PRD mapeadas
2. 6 estados documentados por tela
3. Entradas e saídas definidas
4. Links cruzados funcionam

## No zylos
- **Onde o resultado mora:** `APP_FLOW.md` (raiz).
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler app-flow-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
