---
name: continuous-monitoring
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Configura agentes sentinelas de monitoramento diário.
metadata:
  zylos:
    tags: [monitoring, sentinel, health-check, concept-11]
    related_skills: [aiops-observability, soar-orchestration, pop-author, runbook-builder]
---
# Continuous Monitoring Skill

## When to Use
- Configurar agente sentinela para verificação diária de saúde do sistema
- Criar checklist de monitoramento automatizado (aplicação, backup, respostas, assinaturas)
- Definir relatório diário consolidado de status
- Garantir que monitoramento seja parte do sistema, não reação a falhas (Conceito #11)

## Diferença Fundamental
| Tipo | Foco | Frequência | Exemplo |
|------|------|-----------|--------|
| **AIOps/Sentinel** | Anomalias, métricas, alertas automáticos | Tempo real / minutos | Z-score > threshold |
| **Continuous Monitoring** | Saúde básica, backups, respostas, assinaturas | Diário | App up? Backup ok? Tickets respondidos? |
| **SOAR** | Orquestração de resposta a incidentes | Sob demanda / evento | Workflow WF-001 disparado |

**Regra:** Monitoramento contínuo é a camada base. AIOps/SOAR são camadas avançadas que dependem dele. Sem monitoramento básico, alertas avançados não têm baseline.

## Estrutura Obrigatória (Checklist Diário)
Todo agente de monitoramento contínuo DEVE verificar diariamente:

### 1. Aplicação Funcionando
- Health check endpoint responde 200
- Latência p95 dentro do SLA
- Taxa de erro < threshold definido
- Logs sem erros críticos nas últimas 24h

### 2. Backup do Banco
- Último backup completado com sucesso
- Integridade verificada (checksum/restore test)
- Retenção conforme política (hot/warm/cold)
- Tempo desde último backup < RPO definido

### 3. Respostas a Usuários
- Tickets/emails pendentes < threshold
- Tempo médio de resposta dentro do SLA
- Escalações não resolvidas > 24h listadas
- Feedback negativo recente triado

### 4. Status de Assinaturas/Serviços
- Licenças/assinaturas ativas e válidas
- Certificados SSL com > 30 dias de validade
- Serviços externos (APIs, CDNs) respondendo
- Custos dentro do budget mensal

### 5. Relatório Consolidado
- Resumo executivo (verde/amarelo/vermelho por categoria)
- Anomalias detectadas com severidade
- Ações recomendadas (se houver)
- Link para dashboard completo

## Regras
- Monitoramento é parte do sistema, não opcional (Conceito #11)
- Relatório diário consolidado é OBRIGATÓRIO
- Verificações devem ser automatizadas (não manuais)
- Alertas só disparam quando há ação necessária (evitar fadiga)
- Cross-link: Continuous Monitoring → AIOps Sentinel → SOAR Incident Response
- Nomenclatura: `scripts/monitor-daily.sh` ou cron job equivalente

## Pitfalls
- Monitoramento só quando algo quebra = reação tardia
- Sem relatório consolidado = sinais perdidos em logs
- Verificações manuais = inconsistência e esquecimento
- Alertas sem ação definida = ruído ignorado
- Backup sem teste de restore = falsa segurança

## Verificação Pós-Criação
1. Checklist cobre as 5 categorias obrigatórias
2. Verificações são automatizadas (script/cron)
3. Relatório consolidado gerado diariamente
4. Thresholds definidos com rationale
5. Links para dashboards e runbooks funcionam
6. Teste de execução bem-sucedido

## No zylos
- **Onde o resultado mora:** `runbooks/` (sentinela) e `docs/soar/`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler continuous-monitoring` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
