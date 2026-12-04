---
name: design-system-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria DESIGN_SYSTEM.md com tokens e estados de UI.
metadata:
  zylos:
    tags: [design-system, ui, tokens, accessibility, concept-3]
    related_skills: [prd-author, architecture-author, app-flow-author, dashboard-author]
---
# Design System Author Skill

## When to Use
- Definir contrato visual ANTES de qualquer UI (Conceito #3)
- Criar/atualizar tabela de tokens (cores, tipografia, espaçamento)
- Documentar estados obrigatórios por componente
- Auditar acessibilidade e consistência visual

## Estrutura Obrigatória
### Tabela de Tokens
| Token | Valor | Uso |
|-------|-------|-----|
| Cores primárias/secundárias/neutras | Hex/RGB/HSL | Branding, feedback, fundos |
| Tipografia (família, tamanhos, pesos) | px/rem | Hierarquia visual |
| Espaçamento (escala modular) | px/rem | Consistência espacial |
| Sombras (elevações) | box-shadow | Profundidade |
| Border-radius | px | Cantos |
| Breakpoints responsivos | px | Adaptação |

### Estados de UI Obrigatórios por Componente
- Loading (skeleton/spinner)
- Empty (zero data, estado inicial)
- Error (falha recuperável, mensagem clara)
- Success (confirmação positiva)
- Validation (erro de input inline)
- Disabled (ação indisponível, razão visível)

## Regras
- Tokens definidos ANTES da UI (Conceito #3)
- Labels e tooltips em TODOS os elementos interativos (acessibilidade)
- Cada componente documentado com os 6 estados obrigatórios
- Agente segue design system; nunca inventa estilo ad-hoc
- Cross-link: DESIGN_SYSTEM.md → APP_FLOW.md, → PRD.md

## Pitfalls
- Design system sem tabela de cores = agente inventa paleta
- Componente sem estado de erro = tela branca em falha
- Acessibilidade tratada como feature futura = violação
- Estados documentados mas não implementados = doc falsa

## Verificação Pós-Criação
1. Tabela de tokens completa (6 categorias)
2. 6 estados documentados por componente
3. Acessibilidade coberta (labels, tooltips)
4. Links cruzados funcionam

## No zylos
- **Onde o resultado mora:** `DESIGN_SYSTEM.md` (raiz).
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler design-system-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
