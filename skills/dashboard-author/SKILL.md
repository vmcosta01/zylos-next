---
name: dashboard-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria dashboards como SO vivo com métricas em tempo real.
metadata:
  zylos:
    tags: [dashboard, monitoring, metrics, concept-14]
    related_skills: [continuous-monitoring, aiops-observability, goals-dashboard, soar-orchestration]
---
# Dashboard Author Skill

## When to Use
- Criar dashboard como sistema operacional vivo do projeto
- Definir métricas em tempo real, status de agentes, saúde do sistema
- Integrar logs, alertas e status de serviços externos
- Garantir que "se não está visível, não existe" (Conceito #14)

## Diferença Fundamental
| Tipo | Foco | Atualização | Exemplo |
|------|------|-------------|--------|
| **Dashboard Vivo** | SO do projeto: saúde, agentes, métricas, alertas | Tempo real / minutos | Grafana + ops-sentinel |
| **Goals Dashboard** | OKRs, milestones, progresso de metas | Diário / sob demanda | zylos-goals summary |
| **Relatório Estático** | Snapshot pontual de métricas | Manual / agendado | PDF semanal |

**Regra:** Dashboard não é página estática — é SO vivo com biblioteca viva. Métricas stale = falsa sensação de controle.

## Estrutura Obrigatória (5 Painéis)
Todo dashboard vivo DEVE conter:

### 1. Saúde do Sistema
- Status dos serviços (up/down/degraded)
- Latência p50/p95/p99
- Taxa de erro por serviço
- Uso de recursos (CPU, memória, disco)

### 2. Status de Agentes
- Agentes ativos/inativos
- Tarefas em execução/filas
- Taxa de sucesso por agente
- Tempo médio de execução

### 3. Métricas de Negócio
- KPIs definidos no PRD/EVALUATION.md
- Tendências (hora/dia/semana)
- Anomalias detectadas (z-score)
- Alertas ativos/silenciados

### 4. Logs e Eventos
- Stream de logs em tempo real
- Erros críticos destacados
- Eventos de segurança
- Mudanças de configuração

### 5. Alertas e Ações
- Alertas ativos com severidade
- Histórico de alertas recentes
- Ações recomendadas/automatizadas
- Link para runbooks/SOAR workflows

## Regras
- Dashboard é SO vivo, não página estática (Conceito #14)
- Métricas em tempo real ou near-real-time (< 1 min)
- Integração com ops-sentinel e health-check scripts
- Alertas só aparecem quando há ação necessária
- Cross-link: Dashboard → Continuous Monitoring → AIOps → SOAR
- Dados stale (> 5 min) devem ser visualmente destacados

## Pitfalls
- Dashboard com dados stale = falsa sensação de controle
- Métrica sem alerta = ruído ignorado
- Sem integração com sentinel = anomalias não detectadas
- Painel sem ação recomendada = operador perdido
- Dashboard só para devs = stakeholders cegos

## Verificação Pós-Criação
1. 5 painéis obrigatórios presentes
2. Métricas atualizam em < 1 min
3. Integração com ops-sentinel configurada
4. Alertas têm ações recomendadas
5. Links para runbooks/SOAR funcionam
6. Teste de dados stale passa (highlight visual)

## No zylos
- **Onde o resultado mora:** `apps/zylos-cockpit/` e `docs/rastreador.md`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler dashboard-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
