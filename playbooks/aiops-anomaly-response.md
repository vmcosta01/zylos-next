# Playbook: Resposta a Anomalias AIOps — Sentinel

**Versão:** 2.2
**Data:** 2027-01-01
**Próxima revisão:** 2027-03-15 ou após o primeiro incidente SEV-1
**Autor:** zylos (agente)
**Gatilho:** alerta do Sentinel com severidade SEV-1 ou SEV-2, anomalia estatística detectada pelo `BaselineDetector`, ou verificação manual pela dona
**Público-alvo:** a dona do sistema (uma pessoa, que não programa) e o próprio agente zylos que executa o procedimento

---

## 1. Visão Geral

Este playbook define **o que fazer, quem decide e quando parar** quando o Sentinel (crate `crates/zylos-sentinel`) detecta uma anomalia no zylos. O zylos é um sistema pessoal, rodando no PC da dona (gateway em `127.0.0.1:3000`). Não existe equipe de plantão: quem decide é a dona; quem investiga e propõe é o agente zylos.

O Sentinel roda detectores puramente funcionais a cada ciclo (padrão: 120 segundos, configurável em `SentinelConfig`), gera incidentes com assinatura normalizada e respeita um limite de 5 incidentes por hora por assinatura. Toda remediação passa pelo `RemediationGate` (HITL): no modo padrão (`auto`) o aviso sai sozinho, e reiniciar por uma regra espera o sim da dona. O agente que cuida do zylos reinicia sozinho só o que travou, com limite. A causa provável vem do [agente que cuida do zylos](pop-zylos-doente.md).

**Runbooks associados:** [runbooks/sentinel-aiops.md](../runbooks/sentinel-aiops.md) é o runbook passo a passo do Sentinel. Complementam o fluxo [runbooks/rb-sentinel-threshold-tuning.md](../runbooks/rb-sentinel-threshold-tuning.md) (recalibrar limiares, depois do gate G3) e [playbooks/pop-sentinel-alert-investigation.md](pop-sentinel-alert-investigation.md) (investigação de um alerta específico).

**SLA/RTO/RPO:** não existe SLA externo nem clientes. Tempo-alvo interno: incidente SEV-1 (gateway fora) resolvido em menos de 30 minutos; SEV-2 (degradação) em menos de 2 horas. Não há perda de dados esperada: os bancos SQLite locais são versionados pelas migrações de `crates/zylos-migracoes`.

---

## 2. Nível Sênior — Estratégia e Decisão

Papéis neste sistema de uma pessoa só (RACI explícito, sem termos vagos):

| Atividade | Responsible | Accountable | Consulted | Informed |
|-----------|-------------|-------------|-----------|----------|
| Triagem inicial do alerta | agente zylos | dona | — | — |
| Classificação de severidade | agente zylos | dona | — | — |
| Aprovar contenção/remediação | dona | dona | agente zylos | — |
| Escalação para SEV-1 (parar tudo) | agente zylos | dona | — | — |
| Registro do que aconteceu | agente zylos | dona | — | — |
| Recalibrar limiares (`BaselineDetector`) | agente zylos | dona | — | — |

### Critérios de severidade

| Severidade | Condição | Exemplo concreto | Tempo-alvo |
|------------|----------|------------------|------------|
| SEV-1 | Gateway fora ou evidências comprometidas | `/api/v1/health` responde erro; verificação de integridade em `/evidence/verificar` falha | 30 min |
| SEV-2 | Degradação forte, mas o gateway responde | `latency_p95_ms` muito acima do baseline, `error_rate_percent` subindo | 2 h |
| SEV-3 | Degradação menor | Cockpit lento, métrica de `queue_depth` oscilando | mesmo dia |
| SEV-4 | Anomalia estatística sem impacto visível | Z-score entre 2.0 e 2.5 em uma métrica isolada | quando sobrar tempo |

O `AlertRulesEngine` classifica a severidade a partir das regras YAML (`metric`, `operator`, `threshold`, `severity`); as cinco métricas canônicas são `cpu_percent`, `memory_percent`, `latency_p95_ms`, `error_rate_percent` e `queue_depth`. A dona não precisa classificar na mão: usa o que o alerta diz.

### Gates de decisão

| Gate | Condição objetiva | Se aprovado | Se reprovado |
|------|-------------------|-------------|--------------|
| G1: é verdadeiro positivo? | Métrica confirma o alerta ao consultar `/sentinel/metrics` | Ir ao G2 | Registrar falso positivo; anomalias reais não voltam ao baseline do `BaselineDetector` |
| G2: contenção automática é segura? | Ação não é destrutiva (`is_destructive() == false`), o modo do gate permite e a regra diz `gated: false` dentro do limite `max_auto_executions` | Executar a ação não-destrutiva sozinho; nos outros casos, criar proposta para a dona aprovar | Proposta fica pendente até a dona aprovar antes de qualquer coisa |
| G3: o gateway está estável? | `/api/v1/health` e `/health/detalhada` respondem normais em duas checagens seguidas | Fechar incidente e registrar | Voltar ao G2 |
| G4: causa identificada? | Causa descrita junto com a assinatura do incidente | Documentar no registro do zylos | Agendar investigação mais funda no próximo ciclo |

### Trade-offs documentados

- **Contenção automática contra confirmação humana:** o `RemediationGate` só executa sozinho `notify-oncall` (não destrutiva), e apenas em modo `auto` com regra `gated: false` dentro do limite `max_auto_executions`. Ações destrutivas (`restart`, `scale`) exigem sempre aprovação da dona, mesmo em modo `auto`. O modo vem da variável `SENTINEL_REMEDIATION_MODE` (`dry_run` | `require_approval` | `auto`); sem a variável vale `auto`; valor inválido cai em `dry_run` (fail-safe).
- **Recalibração automática contra manual:** durante uma anomalia ativa, o valor anômalo não entra no baseline do `BaselineDetector` (para não "aprender" o incidente). Recalibrar limiares só depois do gate G3.

---

## 3. Nível Pleno — Fluxo de Decisão

### Fluxograma

```
Alerta do Sentinel → G1: verdadeiro positivo?
├─ NÃO → registrar falso positivo → fim
└─ SIM → usar a severidade do alerta
├─ SEV-1 → avisar a dona imediatamente → G2
├─ SEV-2 → investigar pelas rotas do Sentinel → G2
├─ SEV-3 → registrar e monitorar no próximo ciclo
└─ SEV-4 → anotar a métrica; olhar na revisão semanal

G2: contenção automática é segura?
├─ SIM (não destrutiva, modo auto, regra gated: false,
│ dentro de max_auto_executions) → o gate executa sozinho e registra → G3
└─ NÃO (destrutiva, ou exige aprovação) → proposta pendente
até a dona aprovar → G3

G3: gateway estável?
├─ SIM → documentar → G4
└─ NÃO → voltar ao G2
```

### Tabela de escalação (uma pessoa só)

| Condição | Quem age | Como | Prazo |
|----------|----------|------|-------|
| SEV-1 confirmado | dona (avisada pelo agente) | aviso no cockpit e na CLI | imediato |
| SEV-1 sem resolução em 15 min | dona decide parar o gateway | encerramento limpo (`POST /api/v1/sistema/encerrar`) ou desligar o serviço do daemon | imediato |
| SEV-2 sem resolução em 1 h | agente resume o estado e pede decisão | resumo no cockpit | 15 min |
| Proposta de remediação pendente | dona | aprovar ou rejeitar a proposta | antes de agir fora do gate |

Não existem canais externos de escalação (PagerDuty, Slack, telefone): tudo acontece no cockpit e na CLI da própria máquina.

### Checklist de comunicação (registro interno)

- [ ] Alerta registrado com assinatura do incidente (o Sentinel já grava em JSONL append-only)
- [ ] Decisão de cada gate anotada (quem decidiu: dona ou agente)
- [ ] Propostas de remediação com estado final (`approved`, `rejected`, `executed`, `expired`)
- [ ] Depois de SEV-1 ou SEV-2, registro do que aconteceu no mesmo dia

Métricas de sucesso deste playbook: nenhum SEV-1 sem decisão da dona em 30 minutos; zero execuções de ação destrutiva sem aprovação (o gate garante); falso positivo em menos de 20% dos alertas SEV-3/SEV-4.

---

## 4. Nível Júnior — Triagem Inicial (a dona ou o agente executando)

### O que fazer ao ver um alerta do Sentinel

1. **Ver o estado geral do Sentinel.** No navegador, abrir `http://127.0.0.1:3000/sentinel/stats`. Esperado: contadores de incidentes e assinaturas rastreadas.
2. **Ver as métricas atuais.** Abrir `http://127.0.0.1:3000/sentinel/metrics`. Esperado: os valores de `cpu_percent`, `memory_percent`, `latency_p95_ms`, `error_rate_percent` e `queue_depth`. Comparar com o valor que o alerta reportou.
3. **Ver as propostas de remediação pendentes.** Abrir `http://127.0.0.1:3000/sentinel/remediations`. Esperado: lista de propostas com estado. Nenhuma ação destrutiva executa sozinha.
4. **Se houver proposta pendente e você concordar:** aprovar em `POST /sentinel/remediations/:id/approve` ou rejeitar em `POST /sentinel/remediations/:id/reject` (o agente pode fazer isso pelo cockpit; a dona confirma). Esperado: proposta muda de estado e aparece na trilha de auditoria do gate.
5. **Conferir a saúde do gateway:** abrir `http://127.0.0.1:3000/api/v1/health` e, com mais detalhe, `http://127.0.0.1:3000/health/detalhada`. Se o `/api/v1/health` não responder, é SEV-1: voltar ao gate G2 e avisar a dona imediatamente.
6. **Para o passo a passo completo**, seguir [runbooks/sentinel-aiops.md](../runbooks/sentinel-aiops.md); para investigar um alerta específico, seguir [playbooks/pop-sentinel-alert-investigation.md](pop-sentinel-alert-investigation.md).
7. **Nunca** ignorar um alerta SEV-1, mesmo que pareça falso positivo. Sempre registrar a decisão.

Não existe ainda: subcomando dedicado da CLI para consultar alertas do Sentinel (use as rotas acima pelo navegador ou pelo cockpit).

### Glossário

- **Assinatura de incidente:** código normalizado (detector + alvo + motivo) que agrupa ocorrências da mesma causa; evita repetir alertas (limite de 5 por hora por assinatura).
- **Z-score:** medida de quão longe uma métrica está da média do baseline; limiar configurável no `BaselineDetector`.
- **HITL:** human-in-the-loop — a máquina propõe, a pessoa aprova.
- **Contenção:** ação para limitar o dano; aqui, sempre via proposta do `RemediationGate`.
- **Dry-run:** modo em que o gate só registra o que faria, sem executar.

---

## 5. Referências Cruzadas

- **Runbook principal:** [runbooks/sentinel-aiops.md](../runbooks/sentinel-aiops.md). Recalibração de limiares: [runbooks/rb-sentinel-threshold-tuning.md](../runbooks/rb-sentinel-threshold-tuning.md).
- **SOAR:** as propostas do gate viram `SoarRemediationEvent` drenados por `drain_soar_events()` e o gateway os converte para `ZylosSecurityEvent` do orquestrador SOAR; o workflow correspondente está em [docs/soar/soar-sentinel-auto-remediation.md](../docs/soar/soar-sentinel-auto-remediation.md).
- **SOP/POP associado:** [playbooks/pop-sentinel-alert-investigation.md](pop-sentinel-alert-investigation.md) (investigação do alerta) e [playbooks/pop-evidencias-verificacao-independente.md](pop-evidencias-verificacao-independente.md) (verificação de integridade via `/evidence/verificar`, crate `crates/zylos-evidence-ledger`).
- **Componentes:** `crates/zylos-sentinel` (`lib.rs` — scanner, assinaturas e limitador; `metrics.rs` — métricas e anomalias; `alert_rules.rs` — regras YAML; `remediation.rs` — gate HITL); `crates/zylos-evidence-ledger` (verificação de evidências).
- **Rotas do gateway:** `/sentinel/metrics`, `/sentinel/stats`, `/sentinel/remediations`, `/sentinel/remediations/:id/approve`, `/sentinel/remediations/:id/reject`, `/api/v1/health`, `/health/detalhada`, `/evidence/verificar`, `/api/v1/sistema/encerrar`
- **Playbooks relacionados:** [arquivo/operacao/playbooks/incident-response.md](../arquivo/operacao/playbooks/incident-response.md) (resposta geral a incidentes) e [playbooks/pb-sentinel-rules-authoring.md](pb-sentinel-rules-authoring.md) (escrever regras de alerta).
- **Última revisão:** 2026-12-15 — **próxima revisão obrigatória:** 2027-03-15, ou imediatamente após o primeiro incidente SEV-1/SEV-2 real

## Ver também


