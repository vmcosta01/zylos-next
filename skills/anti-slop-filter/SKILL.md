---
name: anti-slop-filter
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Valida entregas contra os 7 princípios anti-slop.
metadata:
  zylos:
    tags: [quality, anti-slop, filter, layer-2]
    related_skills: [verification-loop, santa-verification, prosa-linter, adversarial-panel, isolated-audit, mordida-protocol]
---
# Anti-Slop Filter Skill

## When to Use
- Validar qualquer entrega (código, doc, spec) contra os 7 Princípios Anti-Slop
- Filtrar outputs medíocres antes de promover para review/merge
- Auditar conformidade com Camada 2 do Manifesto v3.1
- Treinar agentes a reconhecer e evitar slop

## Os 7 Princípios Anti-Slop (Checklist)
| # | Princípio | Verificação | Pass? |
|---|-----------|-------------|-------|
| 1 | Nunca aceite "parece funcionar" como prova | Há artefato verificável (teste, screenshot, log, métrica)? | ☐ |
| 2 | Nunca comece a codar sem spec aprovada | Spec existe e foi aprovada antes do código? | ☐ |
| 3 | Nunca pule o estado de erro | Estados de erro definidos e testados? | ☐ |
| 4 | Nunca documente depois | Doc criada ANTES ou EM PARALELO ao código? | ☐ |
| 5 | Nunca confie em memória de conversa | Contexto salvo em disco (Memory.md, DECISIONS.md)? | ☐ |
| 6 | Nunca promova agente sem benchmark | Métricas versionadas existem e passam? | ☐ |
| 7 | Nunca omita o Out of Scope | Out of Scope explícito na spec/PRD/fase? | ☐ |

**Regra:** Entrega que falha em QUALQUER princípio = rejeitada. Não há exceções. Anti-slop é filtro binário: passa ou não passa.

## Procedimento de Validação
1. Receber entrega (código, doc, spec, PR)
2. Aplicar checklist dos 7 princípios
3. Se TODOS passam → promover para review/merge
4. Se QUALQUER falha → rejeitar com motivo específico
5. Registrar resultado no log de auditoria

## Regras
- Anti-slop aplica-se a TODA entrega (Camada 2)
- Filtro é binário: 7/7 = passa, <7 = rejeita
- Motivo de rejeição deve citar princípio violado
- Cross-link: Anti-Slop → Verification Loop → SANTA → Adversarial Panel
- Log de validação obrigatório para auditoria

## Pitfalls
- Aplicar anti-slop só em código (ignorar docs/specs) = cobertura incompleta
- Checklist subjetivo ("parece bom") = filtro inútil
- Sem log de validação = auditoria impossível
- Rejeitar sem motivo específico = agente não aprende
- Anti-slop como sugestão (não gate) = slop entra

## Verificação Pós-Criação
1. Checklist cobre os 7 princípios
2. Procedimento de validação documentado
3. Log de auditoria configurado
4. Links para verification-loop/SANTA funcionam
5. Teste de entrega boa (passa) e ruim (rejeita) executado

## No zylos
- **Onde o resultado mora:** qualquer entrega, antes do PR.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler anti-slop-filter` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
