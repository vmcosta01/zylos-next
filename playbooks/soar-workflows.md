# SOAR Workflow: Resposta a Incidentes e Automação do Zylos-Next

## Visão Geral

- **Cenário coberto:** como o zylos detecta um problema de saúde da máquina, decide se pode corrigir sozinho e quando pede aprovação da dona do computador.
- **Gatilho de ativação:** o Sentinel roda uma varredura de saúde em intervalos fixos (padrão de 120 segundos no código de `crates/zylos-sentinel`). Também pode ser consultado manualmente pelas rotas do gateway.
- **SLA/RTO/RPO:** não existe SLA formal (nada disso no código). Objetivo prático: incidente visto no mesmo ciclo de varredura; correção automática só de ação não destrutiva; tudo que reinicia serviço ou muda infraestrutura espera a dona aprovar.
- **Runbooks referenciados:** `runbooks/rb-zylos-approval.md` e `playbooks/pop-approval-decide.md` (citados no código de `crates/zylos-approval`).
- Este sistema é pessoal: UMA pessoa usa o zylos no próprio PC Windows, com o gateway em 127.0.0.1:3000, supervisionado pelo daemon (`apps/zylos-daemon`). Não há plantão, equipe nem serviço externo de alerta.

---

## Nível Senior

Neste sistema, quem decide é sempre a dona do computador (ou o próprio zylos, quando a ação é segura). Não há cargos de equipe, então a matriz usa papéis do código.

### Matriz RACI

| Papel | Detectar (Sentinel) | Classificar (triage) | Aprovar | Executar (remediação) |
|---|---|---|---|---|
| Sentinel (`zylos-sentinel`) | R | C | I | I |
| Triage engine (`zylos-live-comm/src/triage.rs`) | I | R | C | I |
| Dona do computador | I | C | A/R | A |
| Gate de remediação (`zylos-sentinel/src/remediation.rs`) | I | I | R | R |

R = faz, A = responde pelo resultado, C = é consultado, I = é informado.

### Severidade

O crate `crates/zylos-sentinel` usa três níveis (`Severity`): `Healthy`, `Warning`, `Critical`. As regras YAML do motor de alertas (`crates/zylos-sentinel/src/alert_rules.rs`) aceitam `SEV-1` a `SEV-4`. Regra prática:

- **Warning:** um detector falhou, o sistema ainda funciona. O gate pode registrar em dry-run.
- **Critical:** serviço falhando ou inacessível. Ação destrutiva (`restart`, `scale`) sempre exige aprovação humana, mesmo com a regra YAML dizendo `gated: false`.

### Gates de decisão

- **Gate 1 — pode automatizar?** O modo do gate é lido da variável `SENTINEL_REMEDIATION_MODE` (`dry_run` | `require_approval` | `auto`). Valor ausente ou inválido volta para `dry_run` (à prova de falha).
- **Gate 2 — ação destrutiva?** `restart` e `scale` nunca executam sem aprovação, em nenhum modo.
- **Gate 3 — já foi decidido antes?** O `EquivalenceApprovalService` (`arquivo/modulos/zylos-live-comm/equivalence_approval.rs`) calcula um hash BLAKE3 da ação; pedido equivalente e ainda válido reusa a aprovação existente em vez de perguntar de novo. No `zylos-approval` (ADR-014) o mesmo pedido tem o `hash_equivalencia` em SHA-256, e pedidos iguais ficam agrupados.

### Trade-offs

- Prefere-se `dry_run` como padrão porque o custo de perder um incidente é menor que o de executar uma correção errada sozinho.
- A escalação (`EscalationTool` em `arquivo/modulos/zylos-live-comm/equivalence_approval.rs`) é o único caminho sempre aberto: funciona mesmo sem nenhuma permissão configurada, como saída de emergência.

---

## Nível Pleno

### Fluxo de decisão (texto estruturado)

1. O Sentinel roda o ciclo: `run_scan_cycle` executa os detectores, gera incidentes com assinatura normalizada (`IncidentSignature`) e aplica o limitador de taxa (padrão de 5 incidentes por hora por assinatura, no `SentinelConfig`).
2. SE a assinatura já foi reportada dentro do intervalo, ENTÃO o incidente é suprimido e só entra no log JSONL (`sentinel.jsonl`).
3. O item vai para o triage engine (`crates/zylos-live-comm/src/triage.rs`), que devolve um veredito.
4. SE o veredito permite automação, ENTÃO o gate de remediação propõe a ação conforme o modo.
5. SE o veredito é que precisa da dona, ENTÃO abre-se um pedido de aprovação HITL no `zylos-approval` (o único tipo de pedido do sistema, ADR-014).
6. A dona decide pelo cockpit (rotas `/aprovacoes` e `/aprovacoes/:id/decidir`) ou pela CLI (`zylos aprovacoes`), possivelmente com assinatura local Ed25519 quando `ZYLOS_APROVACAO_ASSINADA=1`.
7. Aprovado: o gate executa via executor. Negado: registra e não repete.

### Escalação

Não há equipe para escalar. A escalação existe como **ferramenta sempre disponível** (`EscalationTool`): quando o zylos não pode decidir, ele registra uma `EscalationRequest` e para, esperando a dona.

| Condição | O que acontece | Onde ver | Timeout |
|---|---|---|---|
| Veredito precisa de pessoa | Pedido de aprovação HITL criado | `/aprovacoes` no cockpit | O prazo é o `expires_at` do próprio pedido |
| Proposta de remediação pendente | Aparece em `/sentinel/remediations` | Cockpit | `approval_ttl_secs` do `GateConfig`; expira sem decisão |
| Ação destrutiva em modo `auto` | Ainda assim espera aprovação | `/sentinel/remediations` | Sem timeout automático além do TTL |

### Checklist de comunicação

Não existe Slack, PagerDuty nem canal externo. A comunicação com a dona acontece por:

- Cockpit: aprovações pendentes em `/aprovacoes`; eventos no barramento (`approvals.requested` e `approvals.resolved`, publicados pelo `crates/zylos-live-comm/src/approval.rs`).
- Log JSONL do Sentinel (`sentinel.jsonl`, append-only), com dados sensíveis removidos por `sanitize_for_output`.

### Métricas de sucesso

- Nenhum incidente `Critical` com ação destrutiva executado sem aprovação humana (invariante do código).
- Incidentes suprimidos pelo limitador de taxa não devem esconder falhas novas: a assinatura volta a reportar após `IncidentRateLimiter::reset`.
- Toda decisão gera `RemediationAuditEntry` e `SoarRemediationEvent`, rastreáveis na trilha de auditoria do gate.

### Runbooks por fase

- Diagnóstico: rota `/sentinel/metrics` (métricas canônicas do Sentinel) e `/health/detalhada` (saúde do gateway).
- Contenção: decidir aprovações pendentes (runbook `runbooks/rb-zylos-approval.md`).
- Recuperação: aprovar ou recusar proposta em `/sentinel/remediations/:id/approve` ou `/sentinel/remediations/:id/reject`.

---

## Nível Júnior

Aqui o executor é o próprio agente zylos, seguindo o passo a passo. A dona só precisa entender o que cada aviso significa.

### Triagem inicial (passo a passo)

1. Olhe a tela de aprovações do cockpit ou peça `GET /aprovacoes`. Esperado: lista de pedidos pendentes, o mais antigo primeiro.
2. Veja os grupos de pedidos iguais em `GET /aprovacoes/grupos`: pedidos com o mesmo hash de equivalência podem ser decididos de uma vez em `/aprovacoes/grupos/:hash/decidir`.
3. Para cada pedido, leia o resumo e a categoria da ação. Categorias `send_message`, `deploy`, `payment`, `sign_document` e `delete_resource` **sempre** pedem aprovação — isso é do código (`crates/zylos-approval/src/schema.rs`), não de configuração.
4. Confira se existe regra "sempre permitir" que cobre o pedido: `GET /aprovacoes/regras`. Se existir regra ativa, o pedido é resolvido sozinho (`auto_resolve`) e aparece em `/aprovacoes/tratadas`.
5. Para decidir: `POST /aprovacoes/:id/decidir` com a decisão (`allow_once`, `allow_session`, `allow_always` ou `refuse`). Pela CLI, use o subcomando `zylos aprovacoes`.
6. Verifique o estado das remediações do Sentinel: `GET /sentinel/remediations`. Proposta pendente espera você; proposta em dry-run não executou nada.

### Comandos de verificação rápida

- `curl http://127.0.0.1:3000/api/v1/health` — esperado: resposta com o estado do gateway.
- `curl http://127.0.0.1:3000/sentinel/stats` — esperado: contadores do Sentinel.
- `curl http://127.0.0.1:3000/sentinel/remediations` — esperado: lista de propostas com estado e quem decidiu.

### Quando NÃO agir

- Não force o modo `auto` via `SENTINEL_REMEDIATION_MODE` para tentar "resolver mais rápido". Modo inválido ou ausente já volta para `dry_run` de propósito.
- Não aprove um pedido sem entender a ação descrita no resumo. Recusar é seguro; aprovar sem ler não.
- Não repita manualmente uma ação que falhou com resultado desconhecido (timeout ou 5xx): o `Resultado::Desconhecido` (`crates/zylos-approval/src/politica.rs`) existe justamente porque não se sabe se o efeito aconteceu. Deixe o triage e o gate classificarem.

### Glossário

- **Assinatura de incidente:** marca normalizada de um incidente; mesma causa raiz produz a mesma assinatura e evita alerta repetido.
- **Hash de equivalência:** impressão digital de um pedido de aprovação; pedidos iguais são decididos juntos.
- **Dry-run:** o gate registra o que faria, mas não executa nada.
- **HITL:** human-in-the-loop — a dona decide.
- **DLQ:** fila de mortos do barramento de eventos (`list_dead_letters` do `EventStore` em `crates/zylos-live-comm/src/event_persistence.rs`), para eventos que não conseguiram ser entregues.

---

## Referências Cruzadas

- **Runbooks e POPs:** `runbooks/rb-zylos-approval.md` — como decidir aprovações; `playbooks/pop-approval-decide.md` — procedimento de decisão. Os dois apontam de volta para este playbook.
- **SOAR:** o `soar_bridge` (`arquivo/modulos/zylos-live-comm/soar_bridge.rs`) e os `SoarRemediationEvent` do gate conectam este documento ao orquestrador SOAR.
- **Componentes:**
- `crates/zylos-sentinel/src/lib.rs` — scanner, incidentes, limitador de taxa, log JSONL.
- `crates/zylos-sentinel/src/alert_rules.rs` — regras YAML, severidade, cooldown.
- `crates/zylos-sentinel/src/metrics.rs` — métricas canônicas e detecção de anomalia por Z-score.
- `crates/zylos-sentinel/src/remediation.rs` — gate HITL de remediação.
- `arquivo/modulos/zylos-live-comm/sentinel.rs` — integração do Sentinel com o gateway.
- `crates/zylos-live-comm/src/triage.rs` — motor de triagem.
- `arquivo/modulos/zylos-live-comm/equivalence_approval.rs` — hash de equivalência e escalação.
- `arquivo/modulos/zylos-live-comm/task_durability.rs` — tarefas duráveis.
- `arquivo/modulos/zylos-live-comm/outcome.rs` — classificação de resultado, fora da compilação.
- `crates/zylos-approval/src/store.rs` — store de aprovações e grupos equivalentes.
- **Dashboards:** não existe Grafana nem monitoração externa. A visão é o cockpit web local (`apps/zylos-cockpit`) e as rotas `/sentinel/metrics`, `/sentinel/stats` e `/eventos/painel`.
- **Versão e revisão:** playbook versão 1.0.0. Última revisão em 2026-12-15. Próxima revisão obrigatória: 2027-01-15, ou imediatamente após qualquer incidente `Critical`.

## Ver também

- [Runbook: checagens automáticas do CI pelo `cargo xtask`](../runbooks/rb-zylos-checagens-ci.md)
