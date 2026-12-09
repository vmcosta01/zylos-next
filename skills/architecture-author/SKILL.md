---
name: architecture-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria ARCHITECTURE.md com UML e decisões técnicas.
metadata:
  zylos:
    tags: [architecture, design, uml, concept-2]
    related_skills: [prd-author, design-system-author, implementation-plan-author, agents-rules-author, project-structure-author, staged-deploy-author, council-decision]
---
# Architecture Author Skill

## When to Use
- Documentar arquitetura do sistema (HOW) antes de qualquer feature
- Registrar decisões arquiteturais (ADRs) em DECISIONS.md
- Atualizar arquitetura após mudança estrutural
- Auditar conformidade com Conceito #2

## Estrutura Obrigatória
1. **Tech Stack** — linguagens, frameworks, bancos, serviços externos
2. **Estrutura de Pastas** — mapa do repositório com propósito de cada diretório
3. **Diagrama UML/Fluxo** — OBRIGATÓRIO para sistemas complexos
4. **Fluxo de Dados** — como dados circulam entre componentes
5. **Padrões de API** — paginação, cache, autenticação, versionamento
6. **Decisões Arquiteturais** — tabela com decisão, alternativas rejeitadas, racional
7. **Escalabilidade** — estratégia de crescimento horizontal/vertical
8. **Deploy Strategy** — ambientes, pipeline, rollback

## Regras
- Arquitetura definida ANTES da implementação (Conceito #2)
- UML obrigatório para sistemas com >3 componentes interagentes
- Cada decisão arquitetural deve documentar alternativas rejeitadas
- Feature flags/toggles devem estar documentados na arquitetura
- Cross-link: ARCHITECTURE.md → PRD.md, → DESIGN_SYSTEM.md, → DECISIONS.md

## Pitfalls
- Arquitetura sem diagrama = agente inventa conexões
- Feature flag sem documentação = toggle órfão
- Decisão sem alternativas rejeitadas = escolha não fundamentada
- Arquitetura desatualizada = agente trabalha com contexto falso (violação #17)

## Verificação Pós-Criação
1. Diagrama UML presente (se sistema complexo)
2. Tech stack completo
3. Tabela de decisões com alternativas
4. Links cruzados funcionam
5. Data de última revisão preenchida

## No zylos
- **Onde o resultado mora:** `ARCHITECTURE.md` (raiz) e `docs/ADR-*.md`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler architecture-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
