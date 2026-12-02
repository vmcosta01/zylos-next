---
name: sop-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria SOPs com estrutura obrigatória e cross-linking.
metadata:
  zylos:
    tags: [sop, operations, procedures, governance]
    related_skills: [playbook-author, runbook-builder, pop-author, soar-orchestration]
---
# SOP Author Skill

## When to Use
- Criar novo Standard Operating Procedure para qualquer processo recorrente
- Padronizar procedimentos executados por múltiplas pessoas ou agentes
- Documentar fluxos operacionais que precisam de consistência entre execuções
- Atualizar SOP existente após mudança de processo ou post-mortem

## Diferença Fundamental
| Tipo | Foco | Público | Exemplo |
|------|------|---------|--------|
| **Playbook** | Estratégia, decisão, governança ("o quê", "quando", "quem") | Tech Lead, SRE Senior | Quando declarar SEV-1 |
| **SOP** | Procedimento padronizado repetível ("como fazer consistentemente") | Todos os níveis + agentes | Triagem de incidentes, deploy canary |
| **POP** | Procedimento operacional específico de um componente ("como operar X") | DevOps, SRE | Restart do gateway, backup do DB |
| **Runbook** | Execução técnica passo-a-passo com comandos exatos | Pleno, Júnior, Agentes | Comandos de debug, scripts de recovery |

**Regra:** SOP é mais amplo que POP (pode abranger múltiplos componentes). POP é mais específico que SOP (foca em um único componente/operação). Ambos são mais táticos que playbooks e mais procedimentais que runbooks.

## Estrutura Obrigatória (5 Seções)
Todo SOP DEVE seguir esta ordem exata:

### 1. Cabeçalho Padronizado
```markdown
# SOP — {Nome do Procedimento} (Standard Operating Procedure)

**Versão:** {X.Y}
**Data:** {YYYY-MM-DD}
**Playbook Relacionado:** [`{playbook}.md`](./{playbook}.md)
**Runbooks Relacionados:** `{runbook1}.md`, `{runbook2}.md`
**Público:** {roles específicos}
```

### 2. Objetivo e Escopo
- **Objetivo:** Uma frase descrevendo o que este SOP padroniza
- **Escopo (aplica-se a):** Lista explícita de cenários/componentes cobertos
- **Não aplica-se a:** Lista explícita de exclusões (evita uso incorreto)

### 3. Matriz de Decisão / Classificação
- Tabela com critérios objetivos para classificação/categorização
- Cada linha: condição → ação → responsável
- Sem subjetividade: "se X então Y", nunca "avalie se parece Z"

### 4. Procedimento Passo-a-Passo
- Steps numerados com tempo máximo estimado por step
- Comandos/scripts quando aplicável (bloco de código)
- Outputs esperados após cada step (para validação)
- Pontos de verificação (checkpoints) com critérios de sucesso/falha
- Branch points: "Se falhar no step N → vá para § Rollback"

### 5. Critérios de Encerramento e Referências
- Checklist de conclusão (todos os itens devem ser marcados)
- Condições de sucesso mensuráveis
- Links para playbook pai, runbooks filhos, SOAR workflows, dashboards
- Data da próxima revisão obrigatória

## Regras
- Todo SOP DEVE referenciar pelo menos um playbook (estratégia) E pelo menos um runbook (execução)
- Cross-linking tridirecional obrigatório: SOP → Playbook, SOP → Runbook(s), SOP → SOAR workflow (se existir automação)
- Nomenclatura: `sop-{nome-procedimento}.md` (lowercase, hífens)
- Localização: `playbooks/` (SOPs são procedimentos operacionais padronizados, ficam junto com playbooks)
- Versionamento: major.minor (major = mudança de fluxo, minor = ajuste de detalhe)
- Revisão obrigatória: após todo incidente SEV-1/2 relacionado OU a cada 90 dias
- Nunca incluir decisões estratégicas no SOP (vai para o playbook)
- Nunca incluir comandos de debug profundo no SOP (vai para o runbook)

## Pitfalls
- Escrever SOP sem matriz de decisão → vira lista de tarefas sem critério de classificação
- Misturar estratégia com procedimento → SOP vira playbook confuso
- Falta de checkpoint entre steps → erro propagado sem detecção
- Não definir "não aplica-se a" → SOP usado em cenário errado
- Comandos sem output esperado → executor não sabe se step funcionou
- Esquecer cross-link para SOAR → automação e procedimento manual divergem

## Verificação Pós-Criação
Após criar/atualizar um SOP:
1. Validar que todas as 5 seções estão presentes
2. Confirmar links para playbook e runbook existem
3. Verificar que nomenclatura segue padrão `sop-*.md`
4. Atualizar índice em `playbooks/README.md`
5. Se SOAR workflow existe, adicionar link bidirecional

## No zylos
- **Onde o resultado mora:** `playbooks/sop-*.md`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler sop-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
