# Runbook: Sentinel do zylos — AIOps e detecção de anomalias

**Versão:** 1.2
**Data:** 2026-12-15
**Gatilho:** Anomalia detectada pelo Sentinel, proposta de remediação pendente ou degradação de métricas
**Público-alvo:** A dona do zylos (que não programa) e o próprio agente zylos, que executa o procedimento
**Pré-requisitos:** Gateway rodando em `127.0.0.1:3000`; crate `zylos-sentinel` compilado junto ao gateway

---

## 1. Visão Geral

O Sentinel é o scanner de saúde do zylos, implementado no crate `crates/zylos-sentinel`. Ele:

- Roda detectores de saúde como funções puras (entrada → resultado), em ciclos a cada 120 segundos por padrão.
- Coleta cinco métricas canônicas: `cpu_percent`, `memory_percent`, `latency_p95_ms`, `error_rate_percent` e `queue_depth`.
- Detecta anomalias por linha de base e desvio (Z-score, `BaselineDetector`), sem modelo de ML.
- Agrupa falhas repetidas por assinatura normalizada (`IncidentSignature`) e limita a 5 incidentes por hora por assinatura.
- Limpa dados sensíveis das saídas (`sanitize_for_output`) e registra tudo em log JSONL append-only (`sentinel.jsonl`).
- Propõe remediação automática só através de um portão com aprovação humana (HITL), no `crates/zylos-sentinel/src/remediation.rs`.

O que o Sentinel **não** tem: dashboard Grafana, Prometheus, Slack, PagerDuty, plantão ou tickets. O acompanhamento é pelas rotas do gateway e pelo log JSONL.

---

## 2. Nível Senior

### Decisões de arquitetura

| Decisão | Alternativa rejeitada | Motivo |
|---------|----------------------|--------|
| Z-score sobre linha de base deslizante | Modelo de ML (LSTM, isolation forest) | Determinístico, explicável e latência desprezível; ADR-015: método estatístico antes de ML |
| Funções puras nos detectores | Detectores com estado e I/O | Testes determinísticos e scan reproduzível |
| Assinatura normalizada + rate limit por assinatura | Alertar a cada ciclo | Evita tempestade de alertas durante falha em cascata (5 incidentes/hora por assinatura) |
| Sanitizar antes de logar | Logar texto bruto | Tokens, chaves e e-mails nunca vão para o `sentinel.jsonl` |
| Gate de remediação em `dry_run` por padrão | Executar ação automática | Nada muda o sistema sem aprovação humana |

### Severidades e remediação

O crate usa três severidades de saúde: `Healthy`, `Degraded` e `Critical`. As regras YAML de alerta (`alert_rules.rs`) usam níveis como `SEV-1` a `SEV-4`, com tempo de resposta esperado por nível.

Regras de segurança do gate de remediação (invariantes testadas):

1. Modo padrão é `dry_run`: a ação só é registrada, nunca executada.
2. Ações destrutivas (`restart`, `scale`) exigem aprovação humana **sempre**, mesmo com `gated: false` na regra.
3. Só `notify-oncall` pode executar sozinha, e apenas em modo `auto` com regra `gated: false` e dentro do limite `max_auto_executions`.
4. Propostas expiram após `approval_ttl_secs`; toda decisão vira entrada de auditoria.

Exemplo de regra YAML aceita pelo `AlertRulesEngine`:

```yaml
name: taxa-de-erro-alta
description: "Taxa de erro acima de 1%"
metric: error_rate_percent
operator: ">"
threshold: 1.0
window_minutes: 5
severity: SEV-2
cooldown_minutes: 15
remediation:
action: restart:zylos-gateway
gated: true
```

### Runbook YAML

```yaml
name: sentinel-aiops
trigger: manual
agents:
- role: operadora
profile: dona-do-zylos
input: alerta ou proposta de remediação pendente
output: decisão (aprovar, rejeitar ou apenas observar)
steps:
- id: checar-saude
agent: operadora
action: conferir /api/v1/health e /sentinel/metrics
depends_on: []
- id: decidir-remediacao
agent: operadora
action: revisar propostas em /sentinel/remediations e aprovar ou rejeitar
depends_on: [checar-saude]
gates:
- after: checar-saude
criteria: gateway respondeu ok antes de qualquer decisão de remediação
```

---

## 3. Nível Pleno

### Variável de ambiente

| Variável | Valores | Padrão |
|----------|---------|--------|
| `SENTINEL_REMEDIATION_MODE` | `dry_run`, `require_approval`, `auto` | `dry_run` (valor ausente ou inválido volta para `dry_run`) |

### Rotas do gateway usadas por este runbook

| Rota | Método | O que devolve |
|------|--------|----------------|
| `/api/v1/health` | GET | Saúde geral do gateway |
| `/sentinel/metrics` | GET | Métricas canônicas do Sentinel |
| `/sentinel/stats` | GET | Estatísticas do Sentinel |
| `/sentinel/remediations` | GET | Propostas de remediação |
| `/sentinel/remediations/:id/approve` | POST | Aprova uma proposta (também em `/api/v1/sentinel/remediations/:id/approve`) |
| `/sentinel/remediations/:id/reject` | POST | Rejeita uma proposta |

### Comandos operacionais

```bash
# Saúde geral do gateway
curl http://127.0.0.1:3000/api/v1/health
# Esperado: resposta indicando que o gateway está de pé

# Ver as métricas do Sentinel
curl http://127.0.0.1:3000/sentinel/metrics
# Esperado: JSON com cpu_percent, memory_percent, latency_p95_ms, error_rate_percent, queue_depth

# Estatísticas do Sentinel
curl http://127.0.0.1:3000/sentinel/stats

# Ver propostas de remediação pendentes
curl http://127.0.0.1:3000/sentinel/remediations
# Esperado: lista com id (formato rem-<n>), ação, estado e valor que disparou

# Aprovar uma proposta (substitua <id> pelo id real)
curl -X POST http://127.0.0.1:3000/sentinel/remediations/<id>/approve

# Rejeitar uma proposta
curl -X POST http://127.0.0.1:3000/sentinel/remediations/<id>/reject
```

O log de auditoria fica no arquivo `sentinel.jsonl` no diretório de saída configurado em `SentinelConfig` (cada linha é um evento `scan_complete` ou `incident`, com alvo protegido por hash de privacidade).

**Não existe ainda:** subcomando dedicado do Sentinel na CLI `zylos`, e nem comandos de `backtest`, `silence`, `export`, `recalibrate` ou `feedback` para ele. Não invente esses comandos: o Sentinel se opera pelas rotas do gateway acima.

### Tabela de problemas comuns

| Sintoma | Causa provável | O que fazer |
|---------|----------------|-------------|
| `cpu_percent` ou `memory_percent` ausente na resposta | Fonte de sistema indisponível (procfs só no Linux) | No Windows a métrica fica ausente de propósito; nunca vale 0. Observe as outras métricas |
| Mesmo incidente não reaparece | Rate limit de 5 incidentes/hora por assinatura | Normal; a assinatura é liberada depois do intervalo |
| Proposta de remediação travada em `pending` | Aguardando aprovação humana | Decidir via approve ou reject antes de `approval_ttl_secs` expirar |
| Proposta executou sem nada mudar | Gate em `dry_run` (padrão) | Esperado: a ação só foi registrada; mudar `SENTINEL_REMEDIATION_MODE` se quiser executar |
| Alertas demais para a mesma métrica | Linha de base curta ou limiar baixo em `BaselineDetector` | Ajustar `window`, `min_samples` e `z_threshold` no código que monta o detector |

---

## 4. Nível Júnior

Passo a passo para investigar um alerta do Sentinel:

1. **Conferir se o gateway está vivo.** Comando: `curl http://127.0.0.1:3000/api/v1/health`. Esperado: resposta de saúde ok. Se falhar, reinicie o gateway pelo `zylos-daemon`.

2. **Ver as métricas do momento.** Comando: `curl http://127.0.0.1:3000/sentinel/metrics`. Esperado: JSON com as cinco métricas (alguma pode faltar se a fonte não existir). Entrada: nada. Saída: o valor atual de cada métrica.

3. **Ver o que o Sentinel registrou.** Comando: `curl http://127.0.0.1:3000/sentinel/stats`. Entrada: nada. Saída: estatísticas dos ciclos e incidentes. Detalhe completo de cada incidente está no arquivo `sentinel.jsonl`.

4. **Ver propostas de remediação.** Comando: `curl http://127.0.0.1:3000/sentinel/remediations`. Entrada: nada. Saída: lista de propostas com `id`, ação e estado. Portão de decisão: **siga para o passo 5 só depois de ler a ação proposta e entender o que ela faz**.

5. **Aprovar ou rejeitar.** Para aprovar: `curl -X POST http://127.0.0.1:3000/sentinel/remediations/<id>/approve`. Para rejeitar: `curl -X POST http://127.0.0.1:3000/sentinel/remediations/<id>/reject`. Esperado: estado da proposta muda para executada ou rejeitada, e a decisão entra na trilha de auditoria. Na dúvida, rejeite: rejeitar nunca quebra nada.

6. **Se algo continuar errado depois da decisão.** Comando: `zylos doutor`. Entrada: nada. Saída: diagnóstico do sistema. Se o problema persistir, anote o que viu (rota, métrica, assinatura do incidente) para virar caso de regressão depois.

### Regras de escalonamento

Aqui não há plantão nem pager: a responsabilidade é de uma pessoa. Então:

- Achado `Critical` no mesmo alvo mais de uma vez no mesmo dia: rode o passo 6 (`zylos doutor`) no mesmo dia, não deixe para depois.
- Proposta de remediação destrutiva (`restart`, `scale`): só aprove se você entendeu a ação; rejeite caso contrário.
- Métrica `Degraded` constante por vários ciclos: observe o `sentinel.jsonl` antes de aprovar qualquer coisa.

---

## 5. Referências Cruzadas

- **Crate:** `crates/zylos-sentinel` — `src/lib.rs` (scanner, incidentes, sanitização, log JSONL), `src/metrics.rs` (métricas e Z-score), `src/alert_rules.rs` (motor de regras YAML), `src/remediation.rs` (gate de remediação HITL).
- **Playbook pai:** [playbooks/aiops-anomaly-response.md](../playbooks/aiops-anomaly-response.md).
- **Workflow SOAR:** [docs/soar/soar-sentinel-auto-remediation.md](../docs/soar/soar-sentinel-auto-remediation.md); o gate também emite `SoarRemediationEvent` para o orquestrador SOAR.
- **POPs e runbooks relacionados:** [playbooks/pop-sentinel-alert-investigation.md](../playbooks/pop-sentinel-alert-investigation.md), [runbooks/rb-sentinel-threshold-tuning.md](rb-sentinel-threshold-tuning.md), [runbooks/fase7c-sentinel-aiops.md](fase7c-sentinel-aiops.md).
- **Documentação de conceitos:** `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`.
- **Índice de runbooks:** `runbooks/README.md` (atualizar a tabela deste runbook na mesma sessão em que ele mudar).

Checklist de autoconferência: os três níveis existem; cada passo do Nível Júnior tem entrada, comando e saída; há portão de decisão entre os passos 4 e 5; nenhum comando citado está ausente dos fatos do código; a data é 2026-12-15.
