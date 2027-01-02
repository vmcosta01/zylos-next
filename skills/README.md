# Skills do zylos

Esta pasta é lida pelos bots: `skills.listar` mostra o nome e a descrição de cada skill, `skills.ler <nome>` traz as instruções e `skills.copiar` leva para o espaço de trabalho as que têm código. Uma skill é uma pasta com `SKILL.md` (cabeçalho `name:` e `description:`) ou com `skill.json`. Skill nova aparece sem reiniciar. O código que lê esta pasta está em [crates/zylos-ferramentas/src/skills.rs](../crates/zylos-ferramentas/src/skills.rs).

## Skills documentais

Portadas do Hermes Agent em 01/12/2026 (`AppData/Local/hermes/skills/software-development`). Cada uma implementa um conceito do [manifesto](../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e é carregada pelo gatilho da tabela do [AGENTS.md](../AGENTS.md), antes de escrever o documento. A seção "No zylos" no fim de cada `SKILL.md` diz onde o documento mora neste repositório. O teste [skills_documentais.rs](../crates/zylos-ferramentas/tests/skills_documentais.rs) falha se uma skill citada no `AGENTS.md` sumir desta pasta.

| Skill | O que faz |
|-------|-----------|
| [acceptance-criteria-author](acceptance-criteria-author/SKILL.md) | Define DoD e Out of Scope testáveis por spec/PRD. |
| [access-control-author](access-control-author/SKILL.md) | Define roles, permissões e boundaries server-side. |
| [agents-rules-author](agents-rules-author/SKILL.md) | Cria AGENTS.md/RULES.md com regras enforceáveis. |
| [aiops-observability](aiops-observability/SKILL.md) | Configure metrics, alerts, dashboards and anomaly detection. |
| [anti-slop-filter](anti-slop-filter/SKILL.md) | Valida entregas contra os 7 princípios anti-slop. |
| [app-flow-author](app-flow-author/SKILL.md) | Cria APP_FLOW.md com jornada e estados de UI. |
| [architecture-author](architecture-author/SKILL.md) | Cria ARCHITECTURE.md com UML e decisões técnicas. |
| [conferir-pronto](conferir-pronto/SKILL.md) | Confere a mudança com o zylos aberto antes de dizer que está pronta. |
| [continuous-monitoring](continuous-monitoring/SKILL.md) | Configura agentes sentinelas de monitoramento diário. |
| [dashboard-author](dashboard-author/SKILL.md) | Cria dashboards como SO vivo com métricas em tempo real. |
| [design-system-author](design-system-author/SKILL.md) | Cria DESIGN_SYSTEM.md com tokens e estados de UI. |
| [handoff-author](handoff-author/SKILL.md) | Cria HANDOFF_[fase].md com protocolo estruturado. |
| [implementation-plan-author](implementation-plan-author/SKILL.md) | Cria IMPLEMENTATION_PLAN.md com fases gateadas. |
| [isolated-audit](isolated-audit/SKILL.md) | Auditoria isolada contexto-zero que tenta REFUTAR. |
| [mordida-protocol](mordida-protocol/SKILL.md) | Enforce prova por mutação com 4 diagnósticos e sha256. |
| [playbook-author](playbook-author/SKILL.md) | Cria playbooks estratégicos com RACI e gates. |
| [pop-author](pop-author/SKILL.md) | Cria POPs para componentes específicos com rollback. |
| [pot-author](pot-author/SKILL.md) | Cria POTs (Procedimento Operacional Técnico) de tuning e benchmark. Nova no zylos: o Hermes não tinha. |
| [prd-author](prd-author/SKILL.md) | Cria PRDs com seções obrigatórias antes de codar. |
| [professional-loop](professional-loop/SKILL.md) | Enforce o ciclo READ→...→UPDATE DOCS em toda tarefa. |
| [project-memory-author](project-memory-author/SKILL.md) | Cria MEMORY.md, DECISIONS.md e TASKS.md estruturados. |
| [project-structure-author](project-structure-author/SKILL.md) | Cria PROJECT_STRUCTURE.md com scaffold padrão. |
| [review-prompts](review-prompts/SKILL.md) | Aplica os 6 templates de revisão do manifesto. |
| [runbook-builder](runbook-builder/SKILL.md) | Gera workflows multi-agente reutilizáveis como runbooks. |
| [soar-orchestration](soar-orchestration/SKILL.md) | Design SOAR workflows, event schemas and rules. |
| [sop-author](sop-author/SKILL.md) | Cria SOPs com estrutura obrigatória e cross-linking. |
| [spec-author](spec-author/SKILL.md) | Cria specs técnicas granulares antes de gerar código. |
| [staged-deploy-author](staged-deploy-author/SKILL.md) | Define pipeline LOCAL→PREVIEW→QA→PROD com gates. |
| [subagent-driven-dev](subagent-driven-dev/SKILL.md) | Decompõe tarefas em subagentes com single-writer. |
| [testing-checklist-author](testing-checklist-author/SKILL.md) | Cria TESTING.md com checklist estruturado por tipo. |

## Outras skills

| Skill | O que faz |
|-------|-----------|
| [pecas-3d](pecas-3d/SKILL.md) | Personagem para jogo que já anda, peça no Blender ou no Sculta sem ficar aberta ou partida, e física Jolt no Godot. |
| [jogos-godot](jogos-godot/SKILL.md) | Jogo no Godot que abre de primeira, jogado antes de entregar e melhorado em passadas. |
| [sculta](sculta/SKILL.md) | A linguagem do Sculta para `sculta.criar`: regras, limites e receitas. |
| [finance-csv](finance-csv/skill.json) | Lê extratos CSV, classifica e gera relatório (tem código Python). |
| [web-research-exa](web-research-exa/skill.json), [web-research-firecrawl](web-research-firecrawl/skill.json), [web-research-parallel](web-research-parallel/skill.json), [web-research-fallback](web-research-fallback/__init__.py) | Pesquisa na web por provedor, com fallback. |

O [GLOSSARY.md](GLOSSARY.md) traz os termos canônicos, o [index.json](index.json) é o catálogo do `zylos-skills` (gerado por `cargo xtask migrar-skills`) e o [schemas/skill.schema.json](schemas/skill.schema.json) é o contrato de `skill.json`.

Todo documento do repositório está listado em [docs/INDICE.md](../docs/INDICE.md).
