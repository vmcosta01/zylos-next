# POP — Revogação de tokens de acesso (Procedimento Operacional Padrão)

**Versão:** 2.2
**Data:** 2026-12-15
**Playbook Relacionado:** [`playbooks/pb-auth-setup.md`](../playbooks/pb-auth-setup.md)
**Runbook Relacionado:** [`runbooks/rb-zylos-auth.md`](../runbooks/rb-zylos-auth.md) (este documento é `runbooks/pop-token-revoke.md`)
**Público:** a dona do zylos (a própria pessoa, sentada neste PC) e o agente zylos executando o procedimento
**Tempo Estimado:** 10-15 minutos

## Objetivo
Este POP padroniza a revogação de tokens JWT e tokens pessoais ativos do gateway quando uma credencial pode ter vazado ou precisa ser invalidada.

## Pré-Condições
- [ ] O gateway está no ar: `curl http://127.0.0.1:3000/api/v1/health` responde `ok`.
- [ ] Você tem em mãos o token que quer revogar (o JWT ou o id do token pessoal), se o objetivo é revogar um token específico.
- [ ] Para rotacionar o segredo, você definiu o novo valor de `ZYLOS_AUTH_SECRET` com **32 bytes ou mais** (o gateway recusa segredos menores e não existe segredo de reserva no código).
- [ ] Você sabe que este é o seu PC local (gateway em `127.0.0.1:3000`); não há outro ambiente para avisar.
- [ ] Se você pretende reiniciar o gateway no Passo 4, há um backup recente da pasta de dados: `zylos-gateway dados backup [saida.zip]` (comando do próprio binário; o backup é feito com o gateway rodando, mas a restauração — usada no Rollback — pede o gateway **parado**; ver `apps/zylos-gateway/src/backup.rs`).

Se qualquer pré-condição não se cumpre, resolva-a antes de começar. Em particular: sem o segredo novo de tamanho suficiente, pule o Passo 4.

## Procedimento

### Passo 1: Revogar o token de acesso (logout) (2 minutos)
A rota de logout valida e revoga o token informado: o `jti` dele entra na lista de revogados em memória e no banco persistente (`crates/zylos-auth/src/revocation_store.rs`, `crates/zylos-auth/src/tokens.rs`).
```bash
curl -X POST http://127.0.0.1:3000/api/v1/auth/logout \
-H "Authorization: Bearer $TOKEN_COMPROMETIDO"
```
**Output esperado:** resposta HTTP `200` com corpo de confirmação em JSON.
**Se falhar:** `401` significa que o token já não vale (vencido ou revogado) — nesse caso o passo já está cumprido. `503` significa que o gateway não tem `ZYLOS_AUTH_SECRET` configurado; vá direto ao Passo 4.

### Passo 2: Revogar um token de atualização (refresh), se houver (1 minuto)
O mesmo endpoint aceita o refresh token no corpo e revoga a família inteira dele (rotação com detecção de reuso está em `crates/zylos-auth/src/tokens.rs`).
```bash
curl -X POST http://127.0.0.1:3000/api/v1/auth/logout \
-H "Content-Type: application/json" \
-d '{"refresh_token": "<o refresh token comprometido>"}'
```
**Output esperado:** HTTP `200`. Apresentar de novo esse refresh depois devolve `401`.
**Se falhar:** `400` com erro de corpo inválido: confira o JSON. Se não há refresh token para revogar, siga adiante.

### Passo 3: Revogar tokens pessoais, se o vazamento envolver um deles (2 minutos)
Os tokens pessoais (`zyl_pat_...`) ficam num banco próprio e são listados e apagados por rotas próprias (`apps/zylos-gateway/src/tokens_pessoais.rs`).
```bash
curl http://127.0.0.1:3000/api/v1/tokens -H "Authorization: Bearer $TOKEN_VALIDO"
curl -X DELETE http://127.0.0.1:3000/api/v1/tokens/<id> \
-H "Authorization: Bearer $TOKEN_VALIDO"
```
**Output esperado:** a listagem em JSON e, no `DELETE`, confirmação de sucesso; depois da remoção, o token apagado **deixa de aparecer** na listagem de `GET /api/v1/tokens`.
**Se falhar:** `401` — use um token válido da própria dona (no modo local, conectando pelo `127.0.0.1`, as rotas comuns continuam abertas; veja `apps/zylos-gateway/src/api_auth.rs`).

### Passo 4: Rotacionar o segredo (somente se o próprio `ZYLOS_AUTH_SECRET` pode ter vazado) (5 minutos)
Não existe rota de revogação em massa por usuário no gateway (algo como "revogar tudo do usuário X" **não existe ainda**). A forma de invalidar todos os tokens de uma vez é trocar o segredo de assinatura e reiniciar: com outro segredo, todo token antigo falha na validação.
```bash
export ZYLOS_AUTH_SECRET="<novo-segredo-com-no-minimo-32-caracteres>"
scripts/zylos-stop.sh
scripts/zylos-start.sh
curl http://127.0.0.1:3000/api/v1/health
```
**Output esperado:** o health responde `ok` e o gateway sobe com o segredo novo. Qualquer token emitido antes passa a devolver `401` em todas as rotas protegidas.
**Se falhar:** o gateway não sobe com segredo menor que 32 bytes — verifique o valor e reinicie de novo. Em último caso, vá para § Rollback.

## Validação Pós-Execução
- [ ] O token revogado devolve `401`: `curl http://127.0.0.1:3000/api/v1/bots -H "Authorization: Bearer $TOKEN_COMPROMETIDO"` não passa do middleware (`TokenError::Revoked` → `401`).
- [ ] Um login novo emite token válido: `POST /api/v1/auth/login` com o `ZYLOS_AUTH_BOOTSTRAP_TOKEN` configurado devolve um JWT que funciona.
- [ ] A revogação sobrevive a reinício: a lista persistente está em `ZYLOS_REVOKED_DB` (padrão `data/revoked.db`).
- [ ] O evento aparece no registro de auditoria: `curl http://127.0.0.1:3000/api/v1/auditoria` lista as ações de acesso (`apps/zylos-gateway/src/auditoria.rs`).
- [ ] Depois da rotação do segredo, o cockpit e a CLI voltam a funcionar com login novo (os tokens antigos dos dois foram invalidados de propósito).

## Rollback
Acione o rollback se, após trocar o segredo, algo essencial parou de funcionar e você precisa voltar atrás rápido.
1. Restaure o valor anterior de `ZYLOS_AUTH_SECRET` no ambiente.
2. Pare e suba o gateway de novo:
```bash
scripts/zylos-stop.sh
scripts/zylos-start.sh
curl http://127.0.0.1:3000/api/v1/health
```
3. Valide: o health responde `ok` e um token **que não foi revogado** emitido antes da troca volta a ser aceito com o segredo antigo de volta. Atenção: os tokens cujo `jti` foi revogado no Passo 1 continuam negados, porque a denylist persiste no banco (`ZYLOS_REVOKED_DB`) e independe do segredo.
4. Os JTI já gravados na lista de revogados continuam lá; não existe comando de administração da lista ainda — as entradas expiram sozinhas quando o `exp` do token passa (limpeza por `purge_expired`).
5. Se o problema foi a pasta de dados e você precisa restaurar um backup: pare o gateway (`scripts/zylos-stop.sh`) e rode `zylos-gateway dados restaurar <arquivo.zip>`. A pasta atual vai para `<pasta>.antes-<data>`; depois suba com `scripts/zylos-start.sh`.

## Quando NÃO Usar Este POP
- O problema é um comando ou ferramenta perigosa em execução, não um token → use o fluxo de aprovações (`POST /api/v1/aprovacoes/:id/decidir`) ou `POST /api/v1/approval/resolve`.
- O vazamento é de um segredo de provedor de modelo (chave de API de Ollama, OpenAI etc.) → revogue a chave no provedor e troque-a no cofre (`GET /api/v1/cofre`, `PUT /api/v1/cofre/:nome`), não neste POP.
- O token comprometido é de canal (Discord, WhatsApp, Telegram) → rotacione o token no canal e atualize a variável correspondente (`ZYLOS_DISCORD_BOT`, `ZYLOS_WHATSAPP_TOKEN`, `ZYLOS_TELEGRAM_TOKEN`), depois reinicie o gateway.
- O problema é a configuração inicial da autenticação do gateway → veja [`playbooks/pb-auth-setup.md`](../playbooks/pb-auth-setup.md) e [`runbooks/rb-zylos-auth.md`](../runbooks/rb-zylos-auth.md).

## Componentes
- `crates/zylos-auth/src/tokens.rs` — emissão, validação, revogação por `jti` e de refresh.
- `crates/zylos-auth/src/revocation_store.rs` — denylist persistente em SQLite (`ZYLOS_REVOKED_DB`).
- `crates/zylos-auth/src/claims.rs` — os `Claims` (inclui `jti`, `exp`, `iss`, `aud`).
- `apps/zylos-gateway/src/auth_api.rs` — as rotas `/api/v1/auth/login`, `/api/v1/auth/refresh`, `/api/v1/auth/logout`.
- `apps/zylos-gateway/src/api_auth.rs` — quem passa em cada rota, modo local e revalidação de streams.
- `apps/zylos-gateway/src/tokens_pessoais.rs` — tokens pessoais e as rotas `/api/v1/tokens` e `/api/v1/tokens/:id`.
- `apps/zylos-gateway/src/auditoria.rs` — a rota `/api/v1/auditoria` e o registro dos eventos de acesso.
- `apps/zylos-gateway/src/backup.rs` — `zylos-gateway dados backup` e `zylos-gateway dados restaurar`.

## Ver também


