---
name: playbook-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria playbooks estratégicos com RACI e gates.
metadata:
  zylos:
    tags: [governance, strategy, incident-response]
    related_skills: [runbook-builder, sop-author, pop-author, soar-orchestration, council-decision, adversarial-panel]
---
# Playbook Author Skill

## When to Use
- Criar playbooks estratégicos para categorias de eventos (incidentes, releases, onboarding)
- Definir RACI, critérios de escalação e fluxos de decisão
- Atualizar playbooks existentes após post-mortem ou mudança organizacional
- Auditar cobertura de playbooks vs runbooks

## Diferença Fundamental (Fontes: TecnetOne, SolarWinds, Cutover, Belago)
- **Playbook** = O QUÊ fazer, QUANDO, QUEM decide, COMO escalar (estratégia)
- **Runbook** = COMO fazer passo a passo (tática)
- Um playbook referencia múltiplos runbooks; nunca o contrário
- Playbook é para líderes/coordenadores; runbook é para executores/agentes

## Estrutura Obrigatória (3-Tier Depth)
Todo playbook DEVE conter estas 5 seções nesta ordem exata, com conteúdo específico por nível de senioridade:

### 1. Visão Geral (todos os níveis leem)
- Nome do cenário coberto
- Gatilho de ativação (alerta, evento manual, cron)
- SLA/RTO/RPO aplicáveis
- Lista de runbooks referenciados (com links)

### 2. Nível Senior (Tech Lead / Arquiteto / SRE Senior)
- Matriz RACI completa (Responsible, Accountable, Consulted, Informed)
- Critérios de severidade (SEV-1 a SEV-4) com exemplos concretos
- Gates de decisão com condições objetivas (não subjetivas)
- Trade-offs documentados (por que este fluxo e não outro)
- Referências a ADRs e post-mortems relacionados

### 3. Nível Pleno (Dev Pleno / On-call Engineer)
- Fluxograma de decisão em texto estruturado (IF/THEN/ELSE)
- Tabela de escalação: condição → quem contatar → canal → timeout
- Checklist de comunicação interna/externa com templates
- Runbooks acionáveis por fase (diagnóstico → contenção → recuperação)
- Métricas de sucesso do playbook (MTTR alvo, % de falsos positivos)

### 4. Nível Júnior (Dev Júnior / Estagiário / Agente Automatizado)
- Passo a passo de triagem inicial com outputs esperados
- Scripts/comandos de verificação rápida (copiar-colar)
- Regras claras de quando NÃO agir e escalar imediatamente
- Glossário de termos específicos do cenário

### 5. Referências Cruzadas
- Links para runbooks operacionais
- Links para dashboards de monitoramento
- Links para canais de comunicação (Slack, PagerDuty)
- Data da última revisão e próximo review obrigatório

## Tipos de Playbook Padrão
| Tipo | Gatilho | Exemplo |
|------|---------|--------|
| Incident Response | Alerta crítico ou reporte manual | API fora do ar, vazamento de dados |
| Disaster Recovery | Perda de datacenter/região | Failover para região secundária |
| Deploy/Release | Nova versão aprovada | Release v2.5.0 em produção |
| Onboarding | Novo membro na equipe | Jornada de 4 semanas |
| Capacity Planning | Métrica de uso > threshold | CPU > 80% por 7 dias [exemplo] |
| Vendor Pivot | Fornecedor descontinuado | Migração de cloud provider |

## Regras
- Todo playbook DEVE ter pelo menos um runbook associado E referenciar workflows SOAR que o implementam
- Playbooks operacionais DEVEM referenciar SOPs/POPs relevantes como procedimentos táticos filhos
- Cross-linking tridirecional obrigatório: Playbook → Runbooks (execução), Playbook → SOAR (automação), Playbook → SOPs/POPs (procedimentos), e todos devem linkar de volta para este playbook
- Gates de decisão são obrigatórios entre fases críticas
- RACI deve ser explícito, não implícito
- Revisão obrigatória após todo incidente SEV-1/SEV-2
- Versionamento semântico (major.minor.patch)
- Nunca incluir comandos técnicos detalhados no playbook (vai para o runbook)

## Pitfalls
- Colocar passos técnicos no playbook → move para runbook, deixe apenas a decisão
- Esquecer o nível júnior → devs novos ficam perdidos em cenários de crise
- RACI vago ("equipe") → sempre nomear cargo/papel específico
- Falta de gate de decisão → playbook vira lista de tarefas sem critério de parada
- Não atualizar após post-mortem → playbook desatualizado é pior que nenhum playbook
- Usar write_file para recriar documentos existentes sem ler primeiro → write_file recusa sobrescrita se o arquivo não foi lido na sessão atual; use patch para edições cirúrgicas ou leia o arquivo completo antes de reescrever

## No zylos
- **Onde o resultado mora:** `playbooks/*.md`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler playbook-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).

## Autoconferência
1. O documento tem as seções obrigatórias na ordem (Visão Geral, Nível Senior, Nível Pleno, Nível Júnior, Referências Cruzadas).
2. A matriz RACI nomeia cargos ou papéis específicos, sem termos vagos como "equipe".
3. Há gates de decisão com condições objetivas entre as fases críticas.
4. Pelo menos um runbook está referenciado, com links cruzados entre playbook, runbook, SOAR e SOP/POP.
5. O corpo do playbook não traz comandos técnicos detalhados; a execução está nos runbooks citados.
6. A versão consta no cabeçalho e a data da próxima revisão está definida.
