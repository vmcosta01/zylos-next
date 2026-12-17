---
name: handoff-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria HANDOFF_[fase].md com protocolo estruturado.
metadata:
  zylos:
    tags: [handoff, orchestration, multi-agent, concept-8]
    related_skills: [implementation-plan-author, agent-coordinator, supervisor-patterns, professional-loop, project-memory-author]
---
# Handoff Author Skill

## When to Use
- Criar mensagem de handoff entre fases/agentes (Conceito #8)
- Documentar contexto aprovado e artefatos gerados
- Registrar blockers e perguntas abertas
- Garantir transição estruturada em orquestração multi-agente

## Estrutura Obrigatória (HANDOFF_[fase].md)
1. **Contexto Aprovado** — o que foi validado até aqui
2. **Artefatos Gerados** — paths dos arquivos produzidos
3. **Blockers Conhecidos** — problemas identificados
4. **Próximo Passo Esperado** — o que o receptor deve fazer
5. **Perguntas Abertas** — dúvidas pendentes

## Regras
- Handoff é artefato salvo em disco, nunca verbal (Conceito #8)
- Agente receptor confirma entendimento antes de executar
- O handoff começa com data e hora (UTC) e manda conferir branches e PRs abertos antes de agir (54.17)
- Track-record medido alimenta escolha de agentes (agent-track)
- Cross-link: HANDOFF_[fase].md → IMPLEMENTATION_PLAN.md, → MEMORY.md

## Pitfalls
- Handoff verbal em conversa = contexto perdido
- Agente seguinte repete trabalho já feito = desperdício
- Blockers não documentados = problema recorrente
- Sem confirmação de entendimento = execução equivocada

## No zylos
- **Onde o resultado mora:** `docs/handoffs/HANDOFF_F<N>.md`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler handoff-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).

## Verificação Pós-Criação
1. 5 seções presentes
2. Paths de artefatos válidos
3. Próximo passo claro e acionável
4. Salvo em disco como HANDOFF_[fase].md
