# SOAR: remediação do Sentinel com aprovação

**Versão:** 2.0.0 · **Data:** 2027-01-01 · **Código:** `crates/zylos-sentinel/src/remediation.rs`, `apps/zylos-gateway/src/sentinel_runtime.rs`, `apps/zylos-gateway/src/aiops.rs`

## 1. Visão geral

Regra do Sentinel com `remediation` cria uma **proposta** (`rem-<n>`) no `RemediationGate`. A proposta vira incidente do SOAR
(`origem = "sentinela"`), e os playbooks, que são fluxos com gatilho de incidente ([`playbooks/soar/`](../../playbooks/soar/README.md)), cuidam do resto. O
`soar-zylos-doente` acha a causa, avisa, reinicia sozinho o que travou e pede o sim nos outros casos. Operação: [runbook do Sentinel](../../runbooks/sentinel-aiops.md).

## 2. Ações

| Na regra | O que faz | Precisa do sim? |
|---|---|---|
| `notify-oncall` | abre o incidente; o aviso sai pelo playbook | não |
| `restart:<serviço>` | reinicia o zylos inteiro, seja qual for o nome escrito, se o daemon ou o app estão por cima | **sempre** |
| `scale:<serviço>:<n>` | falha com explicação: o zylos roda num computador só | **sempre** |

## 3. Modos (`SENTINEL_REMEDIATION_MODE`)

| Modo | Aviso | Aviso com `gated: true` | Reiniciar |
|---|---|---|---|
| `auto` (**padrão**, sem a variável) | sai sozinho, até `max_auto_executions` | espera o sim | espera o sim |
| `require_approval` | espera o sim | espera o sim | espera o sim |
| `dry_run` (também para valor inválido) | só registra | só registra | só registra; nem aceita aprovação |

Proposta sem resposta vence em 15 minutos (`approval_ttl_secs`). Aprovador vazio dá `400`; proposta que não existe, `404`; já decidida ou vencida, `409`.

## 4. Decidir uma proposta

Nas Aprovações do painel, ou pela API:

```bash
curl -X POST http://127.0.0.1:3000/api/v1/sentinel/remediations/rem-3/approve \
  -H 'content-type: application/json' -d '{"approver":"dona"}'
```

Se foi alarme falso, rejeite e [ajuste o limite](../../runbooks/rb-sentinel-threshold-tuning.md).

## 5. Auditoria

`GET /api/v1/sentinel/remediations` devolve `mode`, `proposals` e `audit`, com quem decidiu e quando.

## 6. Conferir

```bash
cargo test -p zylos-sentinel
cargo test -p zylos-gateway --lib sentinel_runtime
cargo test -p zylos-gateway --test soar_api zylos_doente
```

## Ver também

- [Playbook: Resposta a Anomalias AIOps — Sentinel](../../playbooks/aiops-anomaly-response.md)
- [Runbook: Sentinel do zylos — AIOps e detecção de anomalias](../../runbooks/sentinel-aiops.md)
- [SOAR — Incidente → Notificação → Ticket → Documento](soar-incident-notification-workflow.md)
- [POP — Integração Sentinel → Axiom (Ingestão de Métricas em Tempo Real)](../../playbooks/pop-sentinel-axiom-integration.md)
