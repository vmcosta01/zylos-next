# Playbook SOAR: Aplicação de Guardrails (guardrail-enforcement)

**Versão:** 2.2 · **Data:** 2026-12-15 · **Próxima revisão obrigatória:** após qualquer incidente SEV-1/SEV-2 ou 2027-03-15
**Skill:** `playbook-author` · **Relacionadas:** `soar-orchestration`, `adversarial-panel`, `runbook-builder`

---

## 1. Visão Geral

**Cenário coberto:** um bot (AI employee) tentou fazer algo que uma regra de segurança proíbe, e o sistema precisa decidir entre deixar passar, bloquear ou pedir aprovação — e conter o bot quando a regra foi violada de verdade.

**Gatilhos de ativação:**
- Uma decisão `Block` ou `RequireApproval` do `GuardrailEnforcer` (`arquivo/modulos/zylos-personalities/guardrails.rs`), que avalia cada ação contra regras por papel, rotina e recurso, em ordem de prioridade; a primeira regra que casa decide, e sem regra nenhuma a ação é permitida.
- Uso de um capability token revogado ou expirado (`crates/zylos-agent-shield/src/capability_token.rs`).
- Saída de bot com secrets ou PII detectados (`output_sanitizer` e `AgentShield::check_outbound` em `crates/zylos-agent-shield`).
- Conexão outbound para host não autorizado (`NetworkEgressFilter` em `crates/zylos-agent-shield/src/network_egress.rs`).
- Pedido de execução de rotina sem plano aprovado (`PlanFirstGate` em `arquivo/modulos/zylos-personalities/plan_first_gate.rs`).

**SLA/RTO:** contenção automática em segundos (os módulos rodam no mesmo processo do gateway, sem fila externa). Não existe RPO aplicável: os eventos ficam no log de auditoria do shield (SQLite) e no livro de evidências. Não existe ainda um SLA formal medido por ferramenta.

**Runbooks referenciados (todos existem no repositório):**
- [runbooks/rb-zylos-egress.md](../runbooks/rb-zylos-egress.md) — regras de egress por agente e resposta a bloqueios.
- [runbooks/rb-zylos-approval.md](../runbooks/rb-zylos-approval.md) — aprovação humana (HITL) de ações paradas.
- [runbooks/rb-zylos-audit-log.md](../runbooks/rb-zylos-audit-log.md) — trilha de auditoria das ações.
- [runbooks/rb-zylos-governanca-agente.md](../runbooks/rb-zylos-governanca-agente.md) — governança e pisos do agente.
- [playbooks/pop-guardrail-rule-update.md](pop-guardrail-rule-update.md) — procedimento tático para mudar uma regra de guardrail.
- [playbooks/pop-egress-false-positive.md](pop-egress-false-positive.md) — quando um bloqueio de egress foi engano.
- [playbooks/pop-relay-token-revoke.md](pop-relay-token-revoke.md) — revogação de tokens de sessão.
- Arquitetura SOAR: [docs/soar/SOAR_ARCHITECTURE.md](../docs/soar/SOAR_ARCHITECTURE.md).

---

## 2. Nível Senior (papel: o dono do sistema, que decide)

**RACI:** como o zylos-next é de uso pessoal de UMA pessoa, há dois papéis:

| Atividade | Responsável | Aprova | Consultado | Informado |
|---|---|---|---|---|
| Decidir falso positivo × violação real | o dono | o dono | o agente zylos (resumo) | — |
| Contenção automática (revogar token, bloquear saída) | o agente zylos (sozinho) | — | — | o dono |
| Mudar ou desativar uma regra de guardrail | o dono | o dono | — | o agente zylos |
| Reaproveitar/relaxar egress e sanitizer | o dono | o dono | — | — |

**Severidade:**
- **SEV-1:** token revogado usado com sucesso, ou secrets reais saindo para fora. Ação imediata, sem esperar aprovação.
- **SEV-2:** bloqueio de egress para host interno (tentativa de SSRF, IP interno via `is_internal_ip`) ou saída com vários segredos mascarados.
- **SEV-3:** `RequireApproval` pendente no `PlanFirstGate` ou no fluxo de aprovações.
- **SEV-4:** bloqueio isolado de uma rotina sem repetição.

**Gates de decisão (objetivos, não subjetivos):**
- Gate 1 (detectar → conter): conter automaticamente SE desde que a decisão veio do `GuardrailEnforcer`, do `CapabilityTokenStore::validate_for_agent`, do `check_outbound` ou do `NetworkEgressFilter::check`. Não conter por chute de modelo.
- Gate 2 (conter → investigar): investigar SE o mesmo bot repetiu bloqueio parecido nas últimas decisões (`GuardrailEnforcer::recent_decisions`).
- Gate 3 (investigar → fechar): só fechar como falso positivo SE a mesma ação, repetida após ajuste de regra (pelo `pop-guardrail-rule-update.md`), retorna `Allow`; senão permanece bloqueada.

**Trade-offs:** o enforcement é em memória dentro do gateway (rápido, mas some ao reiniciar o processo); a trilha auditável durável é o log do shield e as evidências. Prioridade alta da regra vence: uma regra de `Block` com prioridade maior ganha de qualquer `Allow` — por isso regras novas entram com prioridade alta e o dono revisa.

---

## 3. Nível Pleno (papel: o agente zylos executando o procedimento)

**Fluxo de decisão:**
- SE severidade SEV-1 → revogar todos os tokens do bot (`CapabilityTokenStore::revoke_all_for_agent`), bloquear a ação, registrar evento crítico no log do shield → ir à investigação.
- SENÃO SE SEV-2 → validar a saída contra as regras do `OutputSanitizer::builtin`, recusar a conexão quando o `NetworkEgressFilter` devolver decisão de bloqueio (`EgressDecision::Bloqueado`) e registrar no audit → ir à investigação.
- SENÃO (SEV-3/4) → deixar a ação parada no gate de aprovação e notificar o dono.

**Onde olhar (comandos que existem hoje):**
- Saúde do gateway: `GET /api/v1/health` — espera-se `200`.
- Estatísticas do shield e auditoria: `GET /auditoria` — espera-se a lista de eventos de segurança recentes.
- Evidências: `GET /evidence/stats` e `GET /evidence/entries` — espera-se entradas das decisões tomadas.
- Aprovações pendentes: `GET /aprovacoes` e `GET /aprovacoes/tratadas` — decide-se com `POST /aprovacoes/:id/decidir`.
- Regras de egress: `GET /hermes/security/egress/rules` e `POST /hermes/security/egress/rules` — espera-se a regra por agente (`allowed_hosts`, `allowed_ports`, `deny_all`).

**Checklist de comunicação:** não existe canal externo integrado; a notificação ao dono é pela tela (cockpit/desktop) e pelas entradas de auditoria. Não existe ainda envio automático de mensagem para o dono em todos os casos.

**Procedimentos por fase:** diagnóstico e contenção usando os módulos de `crates/zylos-agent-shield`; ajuste de regras de personalidade/guardrail em `arquivo/modulos/zylos-personalities/guardrails.rs` (adicionar/remover regra via `GuardrailEnforcer::add_rule` / `remove_rule`, detalhado em `playbooks/pop-guardrail-rule-update.md`); revisão de bloqueios de egress em `playbooks/pop-egress-false-positive.md` e detalhes de runtime em `runbooks/rb-zylos-egress.md`. A contenção automática em caso de incidente maior segue o fluxo de `runbooks/rb-zylos-soar.md`.

**Métricas de sucesso:** taxa de falsos positivos abaixo de 5% (revisão pelo dono a cada mês); zero `Allow` após um `Block` confirmado para o mesmo recurso. Não existe ainda coleta automática dessas métricas para este fluxo.

---

## 4. Nível Júnior (passo a passo mecânico)

1. Veja se o gateway está de pé: `GET /api/v1/health`. Esperado: resposta `200`. Se não responder, pare e siga `runbooks/zylos-gateway.md` (queda do gateway).
2. Liste as decisões recentes de segurança: `GET /auditoria`. Esperado: eventos com tipo e severidade; procure os de severidade `Critical` ou `High`.
3. Liste as aprovações paradas: `GET /aprovacoes`. Esperado: ids pendentes. Não decida sozinho; apresente ao dono (a decisão usa `POST /aprovacoes/:id/decidir`, descrito em `runbooks/rb-zylos-approval.md`).
4. NUNCA faça isto sem o dono: mudar regras de guardrail, desativar regras, reemitir tokens revogados ou apagar entradas de auditoria.
5. Escale imediatamente ao dono se: o mesmo bot aparece em dois ou mais eventos críticos, OU um token revogado voltou a ser aceito, OU um segredo saiu sem máscara.

**Glossário:**
- **Guardrail:** regra que diz se uma ação de um bot é permitida, bloqueada ou precisa de aprovação.
- **Capability token:** permissão granular de um bot (domínio, ação, recurso), com TTL e revogação.
- **Sanitizer:** pipeline que troca segredos por `[REDACTED:<label>]` antes da saída.
- **Egress:** conexão que o bot faz para fora; só hosts na whitelist passam.

---

## 5. Referências Cruzadas

- **Runbooks:** `runbooks/rb-zylos-egress.md`, `runbooks/rb-zylos-approval.md`, `runbooks/rb-zylos-audit-log.md`, `runbooks/rb-zylos-governanca-agente.md`, `runbooks/rb-zylos-soar.md`, `runbooks/zylos-gateway.md`. Não existe ainda um runbook dedicado só a este cenário; quando for criado (padrão de `docs/soar/runbook-schema.yaml`), deve linkar de volta para cá.
- **SOAR/automação:** os módulos `arquivo/modulos/zylos-personalities/guardrails.rs`, `arquivo/modulos/zylos-personalities/plan_first_gate.rs`, `arquivo/modulos/zylos-personalities/rate_limiter.rs` e `crates/zylos-agent-shield/src/{capability_token,output_sanitizer,network_egress}.rs` executam a contenção dentro do gateway. Não existe ainda um workflow SOAR persistido no banco que orquestre estes passos sozinho (ver `playbooks/soar-workflows.md` e `docs/soar/SOAR_ARCHITECTURE.md`).
- **SOP/POP:** `playbooks/pop-guardrail-rule-update.md` (mudança de regras), `playbooks/pop-egress-false-positive.md` (bloqueio enganado), `playbooks/pop-approval-decide.md` (decidir aprovação), `playbooks/pop-audit-log-export.md` (exportar auditoria) e `playbooks/pop-relay-token-revoke.md` (revogar tokens).
- **Monitoramento:** `GET /evidence/stats`, `GET /evidence/entries`, `GET /auditoria`, `GET /hermes/security/egress/rules`. Não há dashboard externo; a visualização é pelo cockpit.
- **Código:** `crates/zylos-agent-shield/src/lib.rs` (`AgentShield`, log de auditoria em SQLite), `arquivo/modulos/zylos-personalities/guardrails.rs` (`GuardrailEnforcer`, `GuardrailRule`, `GuardrailDecision`).
- **Índice:** este documento está listado em `docs/INDICE.md` (`cargo xtask indice`; checagem de links por `cargo xtask links`).
- **Última revisão:** 2026-12-15 (2.2: substituída a referência a `runbooks/soar-guardrail-enforcement.md`, que não existe, por runbooks e POPs que existem; a 2.1 já descartara integrações inexistentes como Jira, Linear, Slack e rotas `POST /api/v1/soar/workflows/...`).

## Ver também

- [POP — Parada de Emergência e Desligamento do Controle do Computador (Desktop, F19.G) (Procedimento Operacional Padrão)](pop-desktop-controle-computador-emergencia.md)
- [POP — Preparar (e Remover) o Executor WSL `zylos-sandbox` (Procedimento Operacional Padrão)](pop-executor-wsl-preparar.md)
- [POP — Mascaramento de Senha no Transcript (Procedimento Operacional Padrão)](pop-password-masking.md)
- [RB-zylos-executores-codigo: Execução de Código sem Docker (F17)](../runbooks/rb-zylos-executores-codigo.md)
- [Runbook — zylos-personalities (Personalidades de Agentes)](../runbooks/zylos-personalities.md)
