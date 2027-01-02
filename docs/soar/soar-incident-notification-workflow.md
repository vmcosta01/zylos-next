# SOAR — Incidente → Notificação → Ticket → Documento

**Versão:** 1.1.0
**Data:** 2026-12-15
**Skill:** `soar-orchestration`
**Público:** a pessoa dona do zylos (que não programa) e o próprio agente zylos, que executa o procedimento.
**Gatilho:** alerta SEV-1 ou SEV-2 disparado pelo `AlertRulesEngine` do `zylos-sentinel`.

## Overview

Este workflow SOAR orquestra a resposta automatizada a incidentes críticos, conectando as etapas em sequência:

```
Alerta do Sentinel → Notificação de canal (Slack) → Ticket de incidente (Linear) → Registro (Notion)
```

Cada etapa é independente e o workflow é **best-effort**: a falha de uma etapa não bloqueia as seguintes. O disparo acontece quando um `TriggeredAlert` do `AlertRulesEngine` atinge severidade SEV-1 ou SEV-2.

**Componentes (caminhos reais no código):**

- `crates/zylos-sentinel/src/alert_rules.rs` — `AlertRulesEngine`, `AlertRule`, `TriggeredAlert`, cooldown
- `crates/zylos-sentinel/src/remediation.rs` — `RemediationGate` (remediação com aprovação humana) e `SoarRemediationEvent`
- `crates/zylos-sentinel/src/metrics.rs` — as cinco métricas canônicas avaliadas pelas regras
- `crates/zylos-integrations/src/slack.rs` — `SlackAdapter` (Web API, token `xoxb-`)
- `crates/zylos-integrations/src/linear.rs` — `LinearAdapter` (Personal Access Token + GraphQL)
- `crates/zylos-integrations/src/notion.rs` — `NotionAdapter` (Integration Token, API v1)
- `crates/zylos-integrations/src/channel.rs` — trait `ChannelAdapter` e `ChannelRegistry`
- `apps/zylos-gateway/src/notification_router.rs` — o roteador de notificações do gateway
- `apps/zylos-gateway/src/axiom_logging.rs` — logs estruturados (Axiom) para a linha do tempo
- `apps/zylos-gateway/src/soar_api.rs` — rotas `/soar/*` do gateway

## When to Use

- Entender o que acontece automaticamente quando um alerta SEV-1 ou SEV-2 dispara.
- Ajustar as regras YAML de alerta ou as regras de roteamento de notificação.
- Investigar por que uma notificação ou um ticket não chegou.
- Aprovar ou rejeitar uma remediação proposta pelo Sentinel.

Não use para: escrever runbook/playbook/SOP/POP (skills próprias) ou configurar dashboard (`aiops-observability`).

## Prerequisites

- Gateway rodando (`zylos iniciar` ou o script `zylos-start.sh`), saúde confirmada em `GET http://127.0.0.1:3000/api/v1/health`.
- Regras de alerta YAML carregadas pelo `AlertRulesEngine` (formato na seção Procedure).
- Tokens dos canais (Slack, Linear, Notion) cadastrados. Eles podem vir de variáveis de ambiente lidas por `IntegrationRegistry::init_channel_registry` ou do `TokenStore` de `zylos-integrations` (criptografado; a chave vem de `ZYLOS_VAULT_KEY`).
- Credenciais Sentry configuradas no gateway (o gateway já tem a dependência `sentry`); Axiom via `apps/zylos-gateway/src/axiom_logging.rs`.

## Procedure

### Passo 1 — Detecção do alerta (Sentinel)

O `AlertRulesEngine` avalia as métricas contra as regras YAML e devolve os `TriggeredAlert` (respeitando o cooldown, que evita alertas duplicados). As chaves de métrica disponíveis são: `cpu_percent`, `memory_percent`, `latency_p95_ms`, `error_rate_percent`, `queue_depth`.

Formato de uma regra (conforme o `alert_rules.rs`):

```yaml
name: high-error-rate
description: "Taxa de erro acima do limite"
metric: error_rate_percent
operator: ">"
threshold: 1.0
window_minutes: 5
severity: SEV-2
cooldown_minutes: 15
notify:
  - slack: "#alerts-zylos"
  - sentry: true
remediation:
  action: notify-oncall
  gated: true
```

**O que fazer:** para ver as métricas e os alertas do momento, abra `GET /api/v1/sentinel/metrics` e `GET /api/v1/sentinel/stats` no navegador do cockpit. Para ver os playbooks SOAR carregados, consulte `GET /api/v1/soar/playbooks`.

**Espera ver:** as métricas atuais e, se houver alerta aberto, a severidade, o valor observado e o limiar da regra. Só SEV-1 e SEV-2 acionam este workflow completo.

### Passo 2 — Notificação imediata (Slack)

O `NotificationRouter` do gateway formata a mensagem e envia pelo `SlackAdapter` via `ChannelAdapter::send_message`. O token do bot Slack começa com `xoxb-` e precisa dos escopos `chat:write`, `users:read`, `channels:read`, `groups:read`.

**O que fazer:** nada — o envio é automático. Para conferir se saiu, procure a mensagem no canal configurado na regra (`notify.slack`).

**Espera ver:** mensagem com `[SEV-X]`, o nome da regra, a descrição, o valor observado e o limiar. Se o Slack falhar, o erro vai para o log (Axiom) e o workflow segue; a tentativa pode ser repetida uma vez após alguns segundos.

**Idempotência:** o `cooldown_minutes` da regra impede notificações repetidas para o mesmo alerta dentro da janela.

### Passo 3 — Ticket de incidente (Linear)

O `LinearAdapter` usa **Personal Access Token** (gerado em `linear.app/settings/account/security/personal-access-tokens`) e API GraphQL. Importante contra o código: o que o adaptador suporta é `send_message` **como comentário em issue** (mais `list_users` e `list_chats` sobre issues/teams). **A criação automática de issue nova via mutação GraphQL não existe ainda no adaptador** — se for necessária, a pessoa cria a issue à mão ou pelo site do Linear e usa o adaptador para comentar nela.

**O que fazer (quando existe issue):** o gateway envia o comentário com os detalhes do alerta (severidade, regra, valor, limiar) e os links de correlação (evento Sentry, query do Axiom).

**Espera ver:** comentário novo na issue do Linear. Se o Linear falhar, o erro vai para o log e o workflow não bloqueia (best-effort).

### Passo 4 — Registro do incidente (Notion)

O `NotionAdapter` usa Internal Integration Token (começa com `ntn_` ou `secret_`) e API v1. Contra o código: o que o adaptador suporta é `send_message` **como comentário de página** (mais `list_users`, `list_chats` sobre databases e consulta de um database de calendário). **A criação automática de página de post-mortem com blocos filhos não existe ainda** — o registro inicial é um comentário na página do incidente; a página completa de post-mortem é escrita pela pessoa (ou pelo agente zylos) depois.

**O que fazer:** conferir que o comentário chegou na página do incidente no Notion. Se falhar, seguir sem bloquear.

**Espera ver:** comentário com o resumo do alerta e o horário do disparo.

### Passo 5 — Remediação com aprovação humana (quando a regra tem `remediation`)

Fluxo do `remediation.rs`: `TriggeredAlert` → `RemediationGate::propose` → proposta pendente (`rem-<n>`) → decisão humana → executor.

Regras de segurança (invariantes testadas no código):

1. O modo padrão é **dry-run**: nada é executado, só registrado.
2. Ações destrutivas (`restart`, `scale`) **sempre** exigem aprovação humana, mesmo que a regra diga `gated: false`.
3. Só `notify-oncall` (não destrutiva) pode rodar sozinha, e somente no modo `auto` com regra `gated: false` dentro do limite `max_auto_executions`.
4. O modo é lido de `SENTINEL_REMEDIATION_MODE` (`dry_run` | `require_approval` | `auto`); valor ausente ou inválido = dry-run.

**O que fazer:** abrir o cockpit, ver a proposta pendente na caixa de aprovações (`GET /api/v1/aprovacoes?estado=pendente`) e decidir com `POST /api/v1/sentinel/remediations/:id/approve` ou `POST /api/v1/sentinel/remediations/:id/reject` (corpo com a decisão e quem decidiu).

**Espera ver:** a proposta muda de estado (`aprovada`/`executada` ou `rejeitada`), a trilha de auditoria do gate registra o evento e um `SoarRemediationEvent` vai para o orquestrador SOAR (severidade `critical`/`high`/`medium`/`low`, categoria `anomaly`).

### Passo 6 — Correlação Sentry + Axiom

O gateway já tem a dependência `sentry` (captura de erro com stack trace) e escreve logs estruturados pelo `axiom_logging.rs`. Os links do evento Sentry e da query do Axiom no intervalo do incidente são anexados à notificação e ao ticket. Se não houver evento Sentry correspondente, a seção de correlação é simplesmente omitida.

**O que fazer:** abrir o link do Sentry para o stack trace e o link do Axiom filtrando a janela do incidente, ao investigar a causa.

**Espera ver:** erros do gateway correlacionados ao alerta e os logs estruturados da janela.

### Consultar o resultado

- `GET /api/v1/soar/events` — eventos SOAR registrados.
- `GET /api/v1/soar/execucoes` — execuções de playbooks SOAR.
- `GET /api/v1/soar/playbooks` — os playbooks SOAR carregados.

## Pitfalls

- **Cooldown ausente ou curto demais** = tempestade de notificações; cada regra precisa de `cooldown_minutes`.
- **Ação destrutiva sem gate** = risco inaceitável; `restart` e `scale` sempre passam por aprovação humana, sem exceção.
- **Modo `auto` ligado sem entender** = só `notify-oncall` roda sozinha; qualquer outra ação volta para dry-run em valor inválido.
- **Token de canal em texto plano** = vulnerabilidade; use o `TokenStore` de `zylos-integrations` (criptografado com chave de `ZYLOS_VAULT_KEY`).
- **Criar issue no Linear ou página no Notion por código** = não existe ainda; os adaptadores só comentam. Não invente mutação GraphQL nem payload de página.
- **Tratar uma falha de canal como falha do workflow** = cada etapa é best-effort; falha de uma não bloqueia as outras.

## No zylos

- **Onde o resultado mora:** eventos em `GET /api/v1/soar/events`; propostas de remediação no gate do Sentinel; registros de auditoria do gate; logs JSONL append-only do Sentinel; logs estruturados no Axiom.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler soar-orchestration` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em `docs/INDICE.md` (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** `docs/CONCEITOS-DESENVOLVIMENTO-IA.md` e a tabela de gatilhos em `AGENTS.md`.

## Verification

- Eventos de incidente normalizados e visíveis em `GET /api/v1/soar/events`.
- Notificação do Slack entregue no canal configurado para SEV-1/SEV-2.
- Remediação destrutiva nunca executada sem aprovação humana (conferir a trilha de auditoria do gate).
- Modo do gate confirmando com `SENTINEL_REMEDIATION_MODE`; sem a variável, dry-run.
- Testes do `AlertRulesEngine` verdes: `cargo test -p zylos-sentinel alert_rules`.
- Kill switch que paralisa a automação em menos de 2 segundos: **não existe ainda** (não há subcomando `halt` na CLI). Em caso de emergência, parar o gateway (`zylos parar` ou o script `zylos-stop.sh`) e decidir as propostas pendentes à mão.

---

*Documento conforme a skill `soar-orchestration`. Próxima revisão: após o primeiro incidente real processado por este workflow.*

## Ver também

- [SOAR — Auto-Remediação Gated do Sentinel](soar-sentinel-auto-remediation.md)
- [PB-Sentinel-Rules-Authoring — Guia de Criação de Regras de Alerta YAML](../../playbooks/pb-sentinel-rules-authoring.md)
- [RB-Sentinel-Threshold-Tuning — Runbook de Ajuste de Thresholds e Redução de Falsos Positivos](../../runbooks/rb-sentinel-threshold-tuning.md)
