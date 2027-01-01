# POP — Decidir um pedido de aprovação (Procedimento Operacional Padrão)

**Versão:** 1.3
**Data:** 2026-12-15
**Playbook Relacionado:** [`pb-approval-gate-setup.md`](./pb-approval-gate-setup.md)
**Runbook Relacionado:** `runbooks/rb-zylos-aprovacao-unica.md`
**Público:** a pessoa dona do zylos (e o próprio agente zylos, quando executa o procedimento)
**Tempo Estimado:** 3-8 minutos

## Objetivo

Padroniza a decisão de um pedido de aprovação pendente (HITL) no zylos: a pessoa confere o que o agente quer fazer, escolhe uma das decisões válidas (`allow_once`, `allow_session`, `allow_always`, `refuse`) e registra a decisão pela UI do cockpit ou por uma das rotas de decidir do gateway em `http://127.0.0.1:3000`.

## Pré-Condições

- [ ] O gateway está no ar: `curl -s http://127.0.0.1:3000/api/v1/health` responde sem erro.
- [ ] Existe pelo menos um pedido pendente: `curl -s http://127.0.0.1:3000/aprovacoes` lista pedidos com estado `pending` (ou `curl -s http://127.0.0.1:3000/aprovacoes/grupos` mostra grupos de pedidos equivalentes).
- [ ] Você tem em mãos o `id` do pedido que vai decidir (do passo anterior ou do card no cockpit).
- [ ] Se a variável `ZYLOS_APROVACAO_ASSINADA=1` estiver ligada, a chave local de aprovação existe (`ZYLOS_APROVACAO_CHAVE_ARQUIVO`, por padrão `~/.zylos/aprovacao.chave`) — categorias como `payment`, `delete_resource`, `send_message`, `sign_document` e `deploy` exigem assinatura Ed25519 da própria máquina.

**Regra:** se o gateway não responde, não decida nada: use o daemon para trazê-lo de volta antes de continuar.

## Procedimento

### Passo 1: Ler o pedido e o contexto (1-2 minutos)
```bash
curl -s http://127.0.0.1:3000/aprovacoes/{id}
```
**Output esperado:** JSON do pedido com `bot_id`, `tool_name`, `action_category`, `arguments`, o `hash` de equivalência e o estado `pending`. Se vários pedidos são "a mesma coisa", aparecem juntos em `/aprovacoes/grupos`.
**Se falhar:** `404` = id errado ou pedido já decidido; confira a lista em `curl -s http://127.0.0.1:3000/aprovacoes`.

### Passo 2: Avaliar o risco da ação (1-2 minutos)
```bash
# Conferir os argumentos exatos no JSON do passo 1 antes de qualquer decisão
```
**Output esperado:** você entendeu o que a ferramenta faz no mundo. Categorias que sempre pedem aprovação: `send_message`, `deploy`, `payment`, `sign_document`; `delete_resource` pede em produção; `read_sensitive` pede quando há PII; `low_risk` não pede por padrão.
**Se falhar:** se os argumentos não fazem sentido ou contêm dados sensíveis que não deveriam sair, pule direto para a decisão `refuse` no passo 4.

### Passo 3: Escolher a decisão (1 minuto)
```bash
# Decisões válidas (ApprovalDecision): allow_once, allow_session, allow_always, refuse
```
**Output esperado:** uma escolha clara:
- `allow_once`: aprova só esta instância.
- `allow_session`: aprova até fechar o cockpit.
- `allow_always`: cria uma regra persistente (bot + ferramenta + categoria, com escopo opcional). Use só para ações seguras e recorrentes.
- `refuse`: a ação não executa; o agente recebe o motivo para ajustar.
**Se falhar:** na dúvida entre `allow_once` e `allow_always`, escolha `allow_once` — dá para promover depois.

### Passo 4: Registrar a decisão (1 minuto)
Via cockpit: clique no botão correspondente no card de approval e confirme que o card passa para o estado final. Para `allow_session`, esta é a via recomendada: o cockpit sabe a sessão em que a aprovação vale.
Via rota — o gateway tem duas rotas de decidir, uma com o prefixo `/api/v1/` e outra sem:
```bash
curl -X POST http://127.0.0.1:3000/api/v1/aprovacoes/{id}/decidir \
-H "Content-Type: application/json" \
-d '{"decisao": "aprovar", "lembrar": "nunca"}'
```
(A rota equivalente sem o prefixo é `POST /aprovacoes/{id}/decidir`; use uma das duas.)
**Output esperado:** `200` com o pedido devolvido no estado final. Mapeamento documentado: `allow_once` = `"lembrar":"nunca"`; `allow_always` = `"lembrar":"bot"` (ou `"sempre"` para todos os bots); `refuse` = `"decisao":"negar"`. Para `allow_session` não existe ainda um mapeamento documentado nos campos dessa rota: use o botão do cockpit para essa decisão.
**Se falhar:** `410` = pedido expirado (o `ao_expirar` do bot já agiu); `409` = já decidido, confira com o `GET` do passo 1; `403`/`503` = sem permissão para decidir de onde a chamada veio; se a categoria exige assinatura local, assine pela CLI (`zylos aprovacoes assinar`) em vez do curl.

### Passo 5: Confirmar o efeito (1 minuto)
```bash
curl -s http://127.0.0.1:3000/aprovacoes/{id}
```
**Output esperado:** estado `approved` ou `refused`, com `decidido_por` e `decidida_em` preenchidos. Em caso de `allow_always`, `curl -s http://127.0.0.1:3000/aprovacoes/regras` mostra a regra nova.
**Se falhar:** se o estado não mudou, repita o passo 4; se persistir, vá para § Rollback e verifique o histórico do pedido em `curl -s http://127.0.0.1:3000/aprovacoes/tratadas`.

## Validação Pós-Execução

- [ ] O pedido aparece com estado final em `curl -s http://127.0.0.1:3000/aprovacoes/tratadas`.
- [ ] Com `allow_once`/`allow_session`: a ação executou (ou vai executar) logo após a decisão.
- [ ] Com `allow_always`: a próxima ação idêntica é resolvida pela regra, sem card novo (aparece como resolvida automaticamente).
- [ ] Com `refuse`: a ação não executou e o motivo ficou registrado no pedido.
- [ ] A decisão ficou no registro de auditoria: `curl -s http://127.0.0.1:3000/auditoria`.

## Rollback

**Quando acionar:** aprovou por engano e a ação ainda não causou dano irreversível, ou criou uma regra `allow_always` errada.

1. **Se a decisão foi `allow_once` ou `allow_session` e a ação já executou:** não existe desfazer automático. Verifique o resultado da ação e mitigue manualmente o que ela fez.
2. **Se criou uma regra `allow_always` por engano**, revogue-a:
```bash
curl -X POST http://127.0.0.1:3000/aprovacoes/regras/{id_da_regra}/revogar
```
**Output esperado:** a regra para de aprovar e fica só no histórico (a regra vencida/revogada não aprova nada novo).
3. **Se recusou por engano:** reenvie o pedido ao agente; um card novo será gerado e você decide de novo.
4. **Validação pós-rollback:** `curl -s http://127.0.0.1:3000/aprovacoes/regras` não mostra mais a regra ativa; a execução do agente seguiu ou parou como esperado.

## Quando NÃO Usar Este POP

- Vários pedidos iguais esperando decisão em lote → decida pelo grupo em `POST /aprovacoes/grupos/{hash}/decidir` (detalhes no runbook `rb-zylos-aprovacao-unica.md`).
- Configurar as categorias e os limites que geram aprovação (política) → use o playbook `pb-approval-gate-setup.md`.
- Depurar por que uma aprovação não foi criada ou expirou sozinha → use o runbook `rb-zylos-aprovacao-unica.md`.
- Revisar regras que o sistema aplicou sozinho (resolvidas por regra, sem card) → veja `list_auto_resolved`/aba Activity do cockpit; não decida à mão.

## Notas de operação para uma pessoa só

- Não existe equipe de plantão nem escalation para "security team" ou "frontend team": quando algo repetir (pedidos expirando seguidos, cards em loop para o mesmo bot), descreva o padrão ao agente zylos e peça investigação; o histórico de decisões está em `/aprovacoes/tratadas` e a auditoria em `/auditoria`.
- Pedidos vencidos saem da lista de pendentes e são avisados uma única vez pelo gateway; lembretes de meio de prazo também são gerados pelo próprio gateway.
- A assinatura local (Ed25519) usa a chave de `~/.zylos/aprovacao.chave` (ou `ZYLOS_APROVACAO_CHAVE_ARQUIVO`) e vale tanto para o CLI quanto para o desktop.

## Ver também

- [SOAR: Approval Timeout Response](../docs/soar/soar-approval-timeout.md)
- [SOAR: Detecção e Resposta a Anomalias no Audit Log](../docs/soar/soar-audit-anomaly.md)
- [Playbook: Estratégia de Resolução de Conflitos Multi-Agente](conflict-resolution.md)
- [POP — Parada de Emergência e Desligamento do Controle do Computador (Desktop, F19.G) (Procedimento Operacional Padrão)](pop-desktop-controle-computador-emergencia.md)
- [POP — Preparar (e Remover) o Executor WSL `zylos-sandbox` (Procedimento Operacional Padrão)](pop-executor-wsl-preparar.md)
- [RB-zylos-approval: Runbook Operacional](../runbooks/rb-zylos-approval.md)
- [RB-zylos-aprovacao-unica: Caixa Única de Aprovações (F15)](../runbooks/rb-zylos-aprovacao-unica.md)
- [RB-zylos-servidor-mcp: o zylos como servidor MCP (F27A)](../runbooks/rb-zylos-servidor-mcp.md)
