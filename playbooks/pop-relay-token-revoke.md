# POP — Revogação de Tokens do Relay do Desktop (Procedimento Operacional Padrão)

**Versão:** 2.1
**Data:** 2026-12-15
**Skill:** `pop-author`
**Runbook Relacionado:** [`runbooks/rb-zylos-desktop-app.md`](../runbooks/rb-zylos-desktop-app.md)
**Playbook Relacionado:** [`playbooks/pb-incidente-seguranca.md`](./pb-incidente-seguranca.md)
**Público:** a dona do zylos (a pessoa sentada neste PC) e o próprio agente zylos executando o procedimento
**Tempo Estimado:** 10-15 minutos

## Componentes

- `apps/zylos-gateway/src/hermes_desktop_api.rs` — rotas do relay do desktop (`/hermes/desktop/relay/...`)
- `apps/zylos-gateway/src/relay_api.rs` — API do relay no gateway
- `apps/zylos-gateway/src/webrtc_relay.rs` — relay WebRTC
- `apps/zylos-desktop/src-tauri/` — app desktop que usa o relay
- Variáveis: `ZYLOS_RELAY_DB`, `ZYLOS_MAX_RELAY_SESSIONS`, `ZYLOS_HERMES_TOKEN`

## 1. Objetivo

Revogar tokens de dispositivos pareados com o relay do desktop do zylos, por perda do aparelho, suspeita de comprometimento ou descomissionamento.

O relay antigo (`zylos-desktop::relay_server`) foi apagado do código em 2026-11-29 (F19.A1). O relay que existe hoje fica no gateway (`relay_api.rs` e as rotas `/hermes/desktop/relay/...`), em `127.0.0.1:3000`. Este POP descreve só o que existe hoje.

## 2. Pré-Condições

- [ ] O gateway está de pé: `curl http://127.0.0.1:3000/api/v1/health` responde `{"status":"ok",...}`
- [ ] Você está na mesma máquina do gateway (as rotas de decisão aceitam conexão local; com login ligado, precisa de `Authorization: Bearer <token>`)
- [ ] Se `ZYLOS_HERMES_TOKEN` está configurado, você tem o valor dele à mão
- [ ] Você sabe qual dispositivo quer revogar (nome ou id — veja no Passo 1)
- [ ] O banco do relay (`ZYLOS_RELAY_DB`, por padrão na pasta de dados do gateway) não precisa de cópia antes: revogar token não apaga dados de execução

Se o gateway não responde ao health, não comece: suba o gateway primeiro (pelo desktop ou pelo daemon).

## 3. Procedimento

### Passo 1: Listar os dispositivos pareados (2 min)

Sem login na rede (modo local, mesma máquina):

```bash
curl http://127.0.0.1:3000/hermes/desktop/relay/devices
```

Com `ZYLOS_HERMES_TOKEN` configurado, mande o token:

```bash
curl http://127.0.0.1:3000/hermes/desktop/relay/devices \
-H "Authorization: Bearer $TOKEN"
```

**Output esperado:** uma lista JSON com os dispositivos pareados (cada um com id e dados de exibição). Lista vazia = não há nenhum pareado, não há nada a revogar; pare aqui.

**Se falhar:** 401/403 → o token está errado ou a rota pede identidade; confira `ZYLOS_HERMES_TOKEN`. Conexão recusada → o gateway não está de pé; volte à pré-condição.

### Passo 2: Revogar o token do dispositivo (3 min)

A revogação é feita pela rota de revogação de tokens do relay:

```bash
curl -X DELETE http://127.0.0.1:3000/hermes/desktop/relay/tokens/revoke \
-H "Authorization: Bearer $TOKEN" \
-H "Content-Type: application/json" \
-d '{"token_id": "ID_DO_TOKEN"}'
```

**Output esperado:** resposta 200 confirmando a revogação. Repita para cada token a revogar.

**Se falhar:** id inexistente volta erro sem mudar nada — confira o id no Passo 1. 401/403 → mesma ação do Passo 1.

### Passo 3: Conferir que o dispositivo não é mais aceito (2 min)

Use o token revogado num pedido ao relay e confira que ele é recusado (o relay devolve erro de autorização em vez de atender).

**Output esperado:** erro de autorização (não 200) para o token revogado.

**Se falhar (o token revogado ainda é aceito):** reinicie o gateway para limpar estado em memória e repita o Passo 2. Se persistir, anote o caso no livro de evidências do gateway (`GET /evidence/stats` confirma que o registro funciona) e revise `relay_api.rs` antes de nova tentativa.

### Passo 4: Reparear o dispositivo legítimo, se for o caso (5 min)

Se o aparelho é bom e só o token velho foi revogado, pareie de novo:

```bash
curl -X POST http://127.0.0.1:3000/hermes/desktop/relay/pair \
-H "Authorization: Bearer $TOKEN" \
-H "Content-Type: application/json" \
-d '{}'
```

Há também o pareamento por código (`POST /hermes/desktop/relay/pair-code`), que é o caminho preferido pelo app.

**Output esperado:** resposta de pareamento com o novo token (só uma vez; o valor não reaparece em listagens).

**Se falhar:** confira que o controle do celular/acesso está ligado no desktop (Preferências) e que `ZYLOS_MAX_RELAY_SESSIONS` não está em 0.

## 4. Validação Pós-Execução

- [ ] `GET /hermes/desktop/relay/devices` mostra só os dispositivos que devem continuar
- [ ] O token revogado é recusado (Passo 3)
- [ ] O health segue bom: `curl http://127.0.0.1:3000/api/v1/health` → `{"status":"ok",...}`
- [ ] Os logs do gateway nos minutos seguintes não mostram erro novo do relay
- [ ] Se o gateway com login ligado: a auditoria registrou a ação — `curl http://127.0.0.1:3000/api/v1/auditoria` mostra o pedido de revogação

## 5. Rollback

Acione quando: você revogou o token do dispositivo errado e o aparelho parou de funcionar.

1. Pareie o dispositivo de novo pelo Passo 4 (não dá para "desrevogar" um token: um token novo é gerado, e o velho continua morto — é de propósito).
2. No app do aparelho, apague o pareamento antigo e refaça com o token/código novo.
3. Valide: `GET /hermes/desktop/relay/devices` mostra o aparelho, e o app volta a falar com o relay.

Não há comando de desfazer a revogação no código (não existe ainda). O rollback é sempre o reparo (novo pareamento).

## 6. Quando NÃO Usar Este POP

- Problema geral do relay (sessões não conectam, sem envolvimento de token) → veja [`runbooks/rb-zylos-desktop-app.md`](../runbooks/rb-zylos-desktop-app.md) e [`playbooks/pot-relay-quality-tuning.md`](./pot-relay-quality-tuning.md), não este POP.
- Revogar tokens de login do gateway (JWT / tokens pessoais) → use as rotas `/tokens` (listagem) e `DELETE /tokens/:id` (revogação), não as rotas do relay; um subcomando `zylos tokens` na CLI não existe ainda. Para revogar a sessão de login inteira, vale `POST /auth/logout`.
- Parar o relay por completo numa emergência → use [`playbooks/pop-relay-emergency-stop.md`](./pop-relay-emergency-stop.md).
- Desligar o acesso do celular por inteiro → é a opção "Permitir acesso do celular" no desktop, não uma revogação de token.

## 7. Segurança

- Tokens revogados não voltam a valer; novo pareamento gera token diferente.
- O relay atende só nesta máquina; o limite de sessões é `ZYLOS_MAX_RELAY_SESSIONS`.
- O app pareado fala por TLS 1.3 com a impressão do certificado fixada (o certificado próprio é gerado pelo gateway na porta do celular — F29), sem depender de autoridade externa.

## 8. Histórico

| Versão | Data | Mudança |
|--------|------|---------|
| 1.0 | 2026-11-11 | Criação (relay server do desktop, depois apagado) |
| 2.0 | 2026-12-15 | Reescrita sobre o relay atual do gateway (`relay_api.rs`); rotas do relay server antigo removidas |
| 2.1 | 2026-12-15 | Playbook relacionado aponta para `playbooks/pb-incidente-seguranca.md` (que existe); referência a subcomando inexistente na CLI corrigida para as rotas `/tokens` |

## Ver também

- [POP — Parar bot que controla o celular e revogar o pareamento (Procedimento Operacional Padrão)](pop-celular-parar-controle.md)
- [Playbook SOAR: Aplicação de Guardrails (guardrail-enforcement)](soar-guardrail-enforcement.md)
