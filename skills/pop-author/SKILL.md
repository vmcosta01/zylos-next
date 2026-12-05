---
name: pop-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria POPs para componentes específicos com rollback.
metadata:
  zylos:
    tags: [pop, operations, procedures, component-specific]
    related_skills: [runbook-builder, sop-author, playbook-author, soar-orchestration]
---
# POP Author Skill

## When to Use
- Criar procedimento operacional para um componente específico (gateway, DB, sandbox, etc.)
- Documentar operações recorrentes que exigem sequência exata de passos
- Padronizar manutenção preventiva/corretiva de infraestrutura
- Criar procedimento de rollback ou recovery para um sistema específico

## Diferença: POP vs SOP vs Runbook
| Dimensão | POP | SOP | Runbook |
|----------|-----|-----|--------|
| **Escopo** | Um componente/operação específica | Processo transversal (múltiplos componentes) | Execução técnica detalhada |
| **Exemplo** | Restart do gateway | Triagem de incidentes | Debug de memory leak |
| **Profundidade** | Procedimento completo com pré/pós-condições | Fluxo classificado com branches | Comandos exatos com outputs |
| **Público** | Quem opera o componente | Quem executa o processo | Quem faz debug/implementação |
| **Localização** | `playbooks/pop-*.md` | `playbooks/sop-*.md` | `runbooks/*.md` |

**Regra:** POP é o nível mais granular de documentação procedural. Se cobre múltiplos componentes ou tem matriz de classificação complexa, é SOP. Se é puramente comandos de debug sem procedimento operacional, é runbook.

## Estrutura Obrigatória (7 Seções)
Todo POP DEVE seguir esta ordem exata:

### 1. Cabeçalho Padronizado
```markdown
# POP — {Nome da Operação} (Procedimento Operacional Padrão)

**Versão:** {X.Y}
**Data:** {YYYY-MM-DD}
**Playbook Relacionado:** [`{playbook}.md`](./{playbook}.md)
**Runbook Relacionado:** `runbooks/{componente}.md`
**Público:** {roles específicos}
**Tempo Estimado:** {X-Y minutos}
```

### 2. Objetivo
Uma frase descrevendo exatamente qual operação este POP padroniza.

### 3. Pré-Condições
Checklist obrigatório antes de iniciar:
- [ ] Acessos/permissões necessários
- [ ] Backups realizados
- [ ] Ferramentas/comandos disponíveis
- [ ] Janela de manutenção (se aplicável)
- [ ] Comunicações prévias (stakeholders notificados)

**Regra:** Se qualquer pré-condição não for atendida, NÃO iniciar. Resolver pré-condição primeiro ou escalar.

### 4. Procedimento (Passos Numerados)
Cada passo DEVE conter:
- Número sequencial
- Comando/script em bloco de código
- Output esperado (para validação imediata)
- Tempo máximo estimado
- Ação em caso de falha (inline ou referência a § Rollback)

Formato:
```markdown
### Passo N: {Descrição} ({tempo})
\`\`\`bash
{comando}
\`\`\`
**Output esperado:** `{output}`
**Se falhar:** {ação corretiva ou "vá para § Rollback"}
```

### 5. Validação Pós-Execução
Checklist de verificação após completar todos os passos:
- [ ] Health check positivo
- [ ] Métricas dentro do baseline
- [ ] Logs sem erros nos primeiros N segundos/minutos
- [ ] Funcionalidade verificada end-to-end
- [ ] Log de auditoria registrado

### 6. Rollback
Procedimento de reversão completo:
- Trigger conditions (quando acionar rollback)
- Passos de rollback numerados
- Validação pós-rollback
- Notificações obrigatórias

### 7. Quando NÃO Usar Este POP
Lista explícita de cenários onde este POP NÃO se aplica, com referência ao documento correto:
- Cenário X → Use `{documento-correto}.md`
- Cenário Y → Use `{outro-documento}.md`

## Regras
- Todo POP DEVE referenciar exatamente um runbook do componente correspondente
- Todo POP DEVE referenciar pelo menos um playbook (estratégia pai)
- Cross-linking tridirecional: POP → Playbook, POP → Runbook, POP → SOAR workflow (se automação existir)
- Nomenclatura: `pop-{componente-operacao}.md` (lowercase, hífens)
- Localização: `playbooks/` (POPs são procedimentos operacionais, ficam junto com playbooks/SOPs)
- Versionamento: major.minor
- Revisão obrigatória: após toda execução que resultou em rollback OU a cada 180 dias
- Tempo estimado é OBRIGATÓRIO no cabeçalho
- Rollback é OBRIGATÓRIO (nunca omitir, mesmo que pareça trivial)
- "Quando NÃO usar" é OBRIGATÓRIO (previne uso incorreto)

## Pitfalls
- Escrever POP sem seção de rollback → operador fica sem saída em caso de falha
- Falta de output esperado nos passos → operador não sabe se step funcionou
- Pré-condições vagas ("verifique se está ok") → sempre especificar comando/check exato
- Não definir "quando NÃO usar" → POP usado em cenário errado causa dano
- Tempo estimado ausente → operador não sabe se está demorando demais
- Misturar múltiplos componentes em um POP → dividir em POPs separados
- Rollback incompleto (só mata processo, não restaura estado) → rollback deve reverter TODAS as mudanças

## Verificação Pós-Criação
Após criar/atualizar um POP:
1. Validar que todas as 7 seções estão presentes
2. Confirmar que TODO passo tem output esperado
3. Confirmar que rollback reverte TODAS as mudanças do procedimento
4. Verificar links para playbook e runbook existem
5. Confirmar nomenclatura segue padrão `pop-*.md`
6. Atualizar índice em `playbooks/README.md`
7. Se SOAR workflow automatiza este POP, adicionar link bidirecional

## No zylos
- **Onde o resultado mora:** `docs/pops/pop-*.md`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler pop-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
