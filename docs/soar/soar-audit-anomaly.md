# SOAR: Detecção e Resposta a Anomalias no Audit Log

**Data:** 2026-12-15
**Trigger:** Padrão suspeito detectado no audit log (spike de ações, recusas acima do normal, bot executando ações fora do padrão)
**Severity:** High (potencial comprometimento ou mau uso)
**Auto-Remediation:** Partial (alerta para a pessoa dona do sistema; o zylos NÃO reverte ações e hoje não existe rota para pausar um bot — ver Containment)

Este documento é para UMA pessoa que não programa e para o próprio agente zylos que executa o procedimento. O zylos roda no PC Windows dela: gateway local em `127.0.0.1:3000`, sem equipe, sem plantão, sem Kubernetes, Slack corporativo ou PagerDuty.

## Detection

O audit log é o banco SQLite do crate `crates/zylos-audit-log` (variável `ZYLOS_AUDITORIA_DB`). Ele grava toda ação externa com o hash SHA-256 dos argumentos (nunca o argumento em texto). As anomalias abaixo são checadas por consulta direta nesse banco ou pelas rotas de leitura do gateway.

### Sinais de anomalia

1. **Spike de volume:** mais que 3x a média diária de ações em 1 hora.
2. **Recusas acima do normal:** mais que 20% das ações com `approval_status = "refused"` em 24 horas.
3. **Bot fora do padrão:** um `bot_id` executando um `action_type` que nunca aparece no histórico dele.
4. **Horário incomum:** ações em horário em que nenhuma execução agendada deveria rodar.
5. **Alvo suspeito:** o mesmo `target` recebido por vários bots em pouco tempo.
6. **Bloqueio de segredo:** qualquer bloqueio por categoria `secret` no verificador de egress (`crates/zylos-egress`, `crates/zylos-agent-shield`).

### Como consultar

O que existe hoje no gateway para leitura:

- `GET /auditoria` — registros de acesso (login, tokens, decisões de aprovação, cofre, cotas; quem fez o quê e o status da resposta).
- `GET /evidence/stats` e `GET /evidence/entries` — resumo e entradas do livro de evidências (`crates/zylos-evidence-ledger`).
- `GET /aprovacoes/tratadas` e `GET /aprovacoes` — pedidos de aprovação decididos e pendentes.

**Importante:** a rota de listagem/exportação do audit log de ações com filtro (`GET /api/v1/audit/actions`, `GET /api/v1/audit/stats`, `GET /api/v1/audit/export`, citadas na documentação do crate) **não existe ainda** no gateway. Enquanto isso não existe, a consulta é feita direto no banco SQLite apontado por `ZYLOS_AUDITORIA_DB` (por exemplo com `sqlite3 %USERPROFILE%\.zylos\auditoria.db`), usando os campos do `AuditEntry`: `bot_id`, `action_type`, `target`, `approval_status`, `arguments_hash`, `created_at`.

Exemplo de checagem de spike (o zylos pode rodar e interpretar sozinho):

```sql
SELECT COUNT(*) FROM auditoria_log
WHERE created_at > datetime('now', '-1 hour');
```

(O nome exato da tabela vem das migrações em `crates/zylos-audit-log/migracoes/`; confira lá antes de rodar.)

## Containment

1. **Alertar a pessoa dona do sistema** pelo canal configurado no zylos (Discord, WhatsApp ou Telegram — rotas `/canais/discord`, `/canais/whatsapp` e variáveis `ZYLOS_TELEGRAM_*`). Sem Slack corporativo, sem e-mail de equipe, sem PagerDuty.
2. **Se for crítico (vazamento de segredo, pagamento):** hoje **não existe ainda** rota para pausar ou retomar um bot (nada como `POST /api/v1/bots/{bot_id}/pause` ou `/resume` nos fatos do código). A contenção possível é:
  - Não aprovar nenhuma pendência nova: conferir `GET /aprovacoes` e recusar pelo cockpit ou por `POST /aprovacoes/:id/decidir`.
  - Revogar regras "sempre permitir" que estejam aprovando sozinhas: ver `GET /aprovacoes/regras` e revogar com `POST /aprovacoes/regras/:id/revogar` (a regra fica no histórico).
  - Bloquear a saída de dados: ajustar as regras de egress em `GET /hermes/security/egress/rules` e `POST /hermes/security/egress/rules`.
3. **Preservar evidência:** exportar o livro de evidências com `GET /evidence/exportar` e conferir a integridade com `GET /evidence/verificar` (o livro é append-only e assinado com Ed25519, chave em `GET /evidence/chave`). Pela CLI: `zylos evidencias`.
4. **Publicar o evento** de anomalia no EventBus (`crates/zylos-live-comm`), por exemplo `AuditAnomalyDetected { bot_id, anomaly_type, severity }`, para o cockpit mostrar em `GET /eventos/painel`.

## Investigation

1. **Ver o contexto das ações suspeitas:** consultar o banco de `ZYLOS_AUDITORIA_DB` pelos registros do período e o acesso por `GET /auditoria`. Os argumentos aparecem só como hash (`arguments_hash`); para comparar com um pedido conhecido, use o mesmo cálculo de hash de `crates/zylos-approval/src/assinatura_local.rs` (`hash_argumentos`).
2. **Correlacionar com outros sinais:**
  - Aprovações pendentes ou expiradas no mesmo período (`GET /aprovacoes`, `GET /aprovacoes/tratadas`).
  - Bloqueios de egress no mesmo período (regras em `GET /hermes/security/egress/rules`).
  - Mudanças recentes em skills (`GET /skills/instaladas`) ou em ganchos (`crates/zylos-ganchos`).
3. **Classificar a causa raiz** (as mesmas cinco da arquitetura em `docs/soar/SOAR_ARCHITECTURE.md`):
  - **Falso positivo:** pico legítimo (por exemplo, um lote agendado).
  - **Bug no bot:** laço infinito, instrução mal interpretada.
  - **Prompt injection:** alguém manipulou o bot pelo chat.
  - **Credencial comprometida:** chave vazada ou uso sem autorização.
  - **Configuração errada:** regra ou approval gate mal configurado.

## Remediation

### Automática

- Alerta enviado pelo canal configurado (item 1 do Containment).
- Bundle de evidência gerado e conferido (`GET /evidence/exportar`, `GET /evidence/verificar`).
- Não existe remediation automática que reverta ações: o zylos nunca desfaz efeito no mundo por conta própria.

### Manual (após a investigação, sempre com a pessoa decidindo)

1. **Falso positivo:** ajustar o limiar do sinal e registrar a exceção no runbook [rb-zylos-audit-log.md](../../runbooks/rb-zylos-audit-log.md).
2. **Bug no bot:** corrigir a instrução/skill do bot e adicionar um caso de regressão (`crates/zylos-regressao`).
3. **Prompt injection:** revisar as defesas (`crates/zylos-agent-shield`) e criar um gancho que barra o padrão (`crates/zylos-ganchos`, rotas `/ganchos/aprovar` e `/ganchos/remover`).
4. **Credencial comprometida:** trocar o segredo no cofre (`crates/zylos-vault`, rotas `GET /cofre` e `PUT /cofre/:nome`) e auditar as ações desde o comprometimento no banco do audit log.
5. **Configuração errada:** revogar a regra que decidiu sozinha (`POST /aprovacoes/regras/:id/revogar`) — ela fica no histórico com quem revogou.

## Recovery

1. Como **não existe ainda** pausa/retomada de bot, a recuperação é: regras revogadas recriadas com cuidado (`POST /aprovacoes/regras/:id/revogar` só revoga; recriar é pelo fluxo normal de allow-always no cockpit), egress reajustado e pendências voltando a ser decididas pela pessoa.
2. Monitorar por 24 horas conferindo `GET /auditoria` e `GET /evidence/stats` para ver se o padrão anômalo volta.
3. Ajustar os limiares de detecção desta página se houve falso positivo.
4. Anotar a lição aprendida no runbook correspondente (abaixo).

## Post-Incident

| Item | Ação |
|------|------|
| Documentação | Atualizar o runbook [rb-zylos-audit-log.md](../../runbooks/rb-zylos-audit-log.md) com o novo sinal de anomalia |
| Regras | Ajustar limiares de aprovação/egress se foi falso positivo |
| Guardrails | Criar gancho de proteção em `crates/zylos-ganchos` se foi prompt injection |
| Instruções do bot | Corrigir a skill/instrução do bot para o comportamento não se repetir |
| Métricas | Incluir o novo sinal na lista "Sinais de anomalia" desta página |
| Retrospectiva | A pessoa revisa o caso com calma se foi critical ou teve impacto financeiro/legal |

## Bound POPs

- [pop-audit-log-export.md](../../playbooks/pop-audit-log-export.md) — para gerar o bundle de evidência
- [pop-approval-decide.md](../../playbooks/pop-approval-decide.md) — se a anomalia envolve aprovações

## Bound Runbooks

- [rb-zylos-audit-log.md](../../runbooks/rb-zylos-audit-log.md) — consultas e troubleshooting do audit log
- [rb-zylos-approval.md](../../runbooks/rb-zylos-approval.md) — se a anomalia envolve o sistema de aprovação

## Metrics

| Métrica | Alvo | Limiar de alerta |
|---------|------|------------------|
| Tempo até detectar | < 5 min | > 30 min |
| Tempo até conter | < 15 min | > 1 h |
| Taxa de falso positivo | < 10% | > 30% |
| Tempo até resolver | < 2 h | > 24 h |
| Recorrência em 30 dias | 0 | Qualquer recorrência pede revisão de causa raiz |

## Componentes

- `crates/zylos-audit-log` — audit log de ações (schema, store) e audit de acesso (`src/acesso.rs`); banco em `ZYLOS_AUDITORIA_DB`
- `crates/zylos-approval` — pedidos, regras e decisão assinada Ed25519 (`src/assinatura_local.rs`, `src/store.rs`)
- `crates/zylos-evidence-ledger` — livro de evidências append-only com raiz de Merkle e assinatura
- `crates/zylos-agent-shield` e `crates/zylos-egress` — bloqueio de PII/segredo na saída
- `crates/zylos-ganchos` — regras do dono que podem barrar ação no laço do agente
- `crates/zylos-vault` — cofre de credenciais AES-256-GCM
- `crates/zylos-live-comm` — EventBus e eventos para o cockpit (`GET /eventos/painel`)
- Runbook do audit log: `runbooks/rb-zylos-audit-log.md`
- Rotas do gateway usadas aqui: `/auditoria`, `/aprovacoes`, `/aprovacoes/tratadas`, `/aprovacoes/regras`, `/aprovacoes/regras/:id/revogar`, `/aprovacoes/:id/decidir`, `/canais/discord`, `/canais/whatsapp`, `/cofre`, `/evidence/exportar`, `/evidence/verificar`, `/evidence/stats`, `/evidence/chave`, `/eventos/painel`, `/ganchos/aprovar`, `/ganchos/remover`, `/hermes/security/egress/rules`, `/skills/instaladas`

**Não existe ainda:** rota para pausar/retomar um bot; rota de listagem/exportação do audit log de ações (`/api/v1/audit/actions`, `/api/v1/audit/stats`, `/api/v1/audit/export`); kill switch dedicado de SOAR. Enquanto isso, contenção e consulta seguem os passos acima.

## Ver também

- [POP — Mascaramento de Senha no Transcript (Procedimento Operacional Padrão)](../../playbooks/pop-password-masking.md)
