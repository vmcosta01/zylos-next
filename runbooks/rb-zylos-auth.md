# Runbook: zylos-auth (rb-zylos-auth)

## Visão Geral
O crate `crates/zylos-auth` guarda a autenticação e a colaboração do zylos-next. Ele faz quatro coisas:

- Emite e valida tokens JWT (Bearer) com papéis (RBAC) e isolamento por tenant (`tokens.rs`, `claims.rs`, `roles.rs`, `permissions.rs`).
- Guarda os JWTs revogados num banco SQLite que sobrevive a reinícios do gateway (`revocation_store.rs`).
- Sincroniza documentos colaborativos no formato Yjs por WebSocket (`crdt.rs`) e persiste o estado em SQLite com snapshots, versões e coleta de lixo (`crdt_persistence.rs`).
- Acompanha quem está presente numa sessão de edição (`presence.rs`) e protege rotas com o middleware Axum (`middleware.rs`).

Este runbook descreve o que o código faz hoje e como uma única pessoa (ou o próprio agente zylos) opera esse subsistema no PC pessoal, com o gateway rodando em `127.0.0.1:3000`.

## Nível Senior
- **Modelo de token:** access token JWT assinado com HS256, TTL padrão de 900 s (máximo aceito: 24 h, `MAX_ACCESS_TTL_SECS`). O segredo vem de `ZYLOS_AUTH_SECRET`; sem a variável, o serviço falha fechado — não existe segredo padrão no código. O segredo precisa ter pelo menos 32 bytes (`MIN_SECRET_LEN`).
- **Rotação de refresh:** `create_token_pair` emite um refresh token opaco de uso único (TTL padrão de 7 dias). Reapresentar um refresh já usado é tratado como roubo: toda a família do token é revogada e volta `TokenError::Revoked`.
- **Revogação:** negar por `jti` em memória, com espelho persistente em SQLite (`RevocationStore`, caminho padrão `data/revoked.db`, configurável por `ZYLOS_REVOKED_DB`). Entradas expiradas são apagadas por `purge_expired`.
- **Alternativa rejeitada:** segredo de reserva embutido no código. Foi eliminado no endurecimento F11.11.2 porque um segredo fixo em repositório público anula a assinatura.
- **CRDT:** protocolo compatível com y-sync/y-websocket. O log de updates é gravado em SQLite antes de retransmitir aos outros clientes. Compactação (`CrdtStore::compact`) gera nova versão de snapshot; o GC (`CrdtStore::gc`) remove apenas versões não-correntes mais antigas que 30 dias (`DEFAULT_RETENTION_MS`) e documentos vazios abandonados — a versão corrente nunca é apagada.
- **Compensação (trade-off):** os claims ficam stateless (rápido, sem consulta a banco por request), o que exige a lista de revogação como contrapeso; o store persistente cobre o caso do gateway reiniciar.

## Nível Pleno

### Variáveis de ambiente

| Variável | Para que serve | Padrão |
|---|---|---|
| `ZYLOS_AUTH_SECRET` | Segredo HMAC de assinatura dos JWT (mínimo 32 bytes) | sem padrão; vazio = falha fechada |
| `ZYLOS_REVOKED_DB` | Caminho do banco de JWTs revogados | `data/revoked.db` |

Não existe variável dedicada ao banco CRDT no crate; o caminho do banco é definido por quem abre o `CrdtStore` (no gateway).

### Checklist de funcionamento
1. Gateway no ar: `curl -s http://127.0.0.1:3000/api/v1/health` — espera-se resposta ok.
2. Login válido: `POST /auth/login` devolve access token e, quando usado o par, refresh token.
3. Rota protegida sem token devolve `401 Unauthorized`.
4. Documentos CRDT listáveis: `GET /crdt/documents` com token válido devolve a lista.

### Solução de problemas

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| `401` em todas as rotas | `ZYLOS_AUTH_SECRET` vazia, curta demais (menos de 32 bytes) ou trocada desde a emissão | Corrigir a variável e reiniciar o gateway; tokens antigos ficam inválidos |
| `401` com token aparentemente válido | Token expirado (TTL de 15 min) ou `jti` revogado | Renovar com `POST /auth/refresh` |
| `401` logo depois de renovar | Refresh token reapresentado (rotação detectou reuso) | Comportamento esperado; fazer login de novo com `POST /auth/login` |
| `403 Forbidden` em rota alcançável | Papel do token não concede a permissão | Usar uma conta com papel `admin` ou `editor` adequado |
| Edições colaborativas não chegam | Cliente WebSocket desconectado | Reconectar em `/crdt/sync/:doc_id` |
| Documento antigo sumiu da lista | GC removeu documento vazio abandonado (sem snapshot e sem updates) | Normal; conteúdo real nunca é removido pelo GC |

## Nível Júnior
Passo a passo executável (pela pessoa ou pelo agente zylos). Entrada: gateway no ar. Saída de cada passo indicada.

### Passo 1 — Conferir o gateway
- O que fazer: verificar que o serviço está de pé.
- Comando: `curl -s http://127.0.0.1:3000/api/v1/health`
- Esperado: resposta de saúde do gateway. Se não responder, o problema não é do zylos-auth; olhar o gateway/daemon antes de continuar.

### Passo 2 — Entrar (registrar e logar)
- O que fazer: criar conta (se preciso) e obter token.
- Comando: `curl -s -X POST http://127.0.0.1:3000/auth/register -H "Content-Type: application/json" -d '{"nome":"eu","senha":"..."}'` e depois `curl -s -X POST http://127.0.0.1:3000/auth/login -H "Content-Type: application/json" -d '{"nome":"eu","senha":"..."}'`
- Esperado: JSON com o token de acesso (e refresh token quando emitido em par). Guarde o token para os próximos passos.

### Passo 3 — Conferir que rota protegida rejeita sem token
- O que fazer: pedir a lista de documentos CRDT sem cabeçalho de autorização.
- Comando: `curl -s http://127.0.0.1:3000/crdt/documents`
- Esperado: `401 Unauthorized`.

### Passo 4 — Listar documentos colaborativos
- O que fazer: repetir a chamada com o token.
- Comando: `curl -s -H "Authorization: Bearer SEU_TOKEN" http://127.0.0.1:3000/crdt/documents`
- Esperado: lista de documentos; vazia é resposta válida se ninguém editou nada ainda.

### Passo 5 — Ver versões de um documento
- O que fazer: listar os snapshots persistidos.
- Comando: `curl -s -H "Authorization: Bearer SEU_TOKEN" http://127.0.0.1:3000/crdt/documents/SEU_DOC/versions`
- Esperado: lista de versões, mais recente primeiro. Vazio se o documento nunca foi compactado.

### Passo 6 — Compactar um documento com muitos updates pendentes
- O que fazer: gerar uma nova versão de snapshot.
- Comando: `curl -s -X POST -H "Authorization: Bearer SEU_TOKEN" http://127.0.0.1:3000/crdt/documents/SEU_DOC/compact`
- Esperado: confirmação da compactação; `pending_updates` volta a zero.

### Passo 7 — Rodar a coleta de lixo do CRDT
- O que fazer: apagar versões obsoletas (mais de 30 dias) e documentos vazios abandonados.
- Comando: `curl -s -X POST -H "Authorization: Bearer SEU_TOKEN" http://127.0.0.1:3000/crdt/gc`
- Esperado: um relatório (`GcReport`) com o que foi removido. A versão corrente de cada documento nunca é removida.

### Passo 8 — Sair (logout)
- O que fazer: revogar o token em uso.
- Comando: `curl -s -X POST -H "Authorization: Bearer SEU_TOKEN" http://127.0.0.1:3000/auth/logout`
- Esperado: confirmação; o `jti` entra na lista de revogação persistente e o token deixa de funcionar imediatamente.

### Passo 9 — Conferir a revogação
- O que fazer: repetir uma chamada protegida com o token já revogado.
- Comando: `curl -s -H "Authorization: Bearer SEU_TOKEN" http://127.0.0.1:3000/crdt/documents`
- Esperado: `401 Unauthorized`. Isso confirma que a revogação sobrevive mesmo a um reinício do gateway (o banco `ZYLOS_REVOKED_DB` mantém o registro).

### Regras de escalação (para uma pessoa só)
- Se o login falhar para qualquer conta, confira `ZYLOS_AUTH_SECRET` antes de qualquer outra coisa.
- Se um documento parecer perdido, rode `GET /crdt/documents/:doc_id/versions` — se houver versão, restaure a partir dela; se não houver versão nem updates, o documento estava vazio e foi removido pelo GC, o que é esperado.
- Não existe ainda endpoint para purgar presença obsoleta ou gerenciar usuários por HTTP; o `PresenceTracker::prune_stale` é chamado pelo próprio código, não por rota.

## Referências Cruzadas
- Código: `crates/zylos-auth/src/lib.rs`, `crates/zylos-auth/src/tokens.rs`, `crates/zylos-auth/src/claims.rs`, `crates/zylos-auth/src/middleware.rs`, `crates/zylos-auth/src/revocation_store.rs`, `crates/zylos-auth/src/crdt.rs`, `crates/zylos-auth/src/crdt_persistence.rs`, `crates/zylos-auth/src/presence.rs`, `crates/zylos-auth/src/roles.rs`, `crates/zylos-auth/src/permissions.rs`
- Migrações: `crates/zylos-auth/migracoes/revocation_store/001_inicial.sql` (e as do esquema `crdt` em `crates/zylos-auth/src/crdt_persistence.rs`), aplicadas pelo padrão de `crates/zylos-migracoes`
- Consumidor principal: `apps/zylos-gateway` (rotas `/auth/*` e `/crdt/*`), frontend `apps/zylos-cockpit` para edição colaborativa
- Contrato compartilhado: `crates/zylos-contrato`
- Playbook pai: não existe ainda um `playbooks/pop-*.md` dedicado a autenticação; workflow SOAR correspondente: não existe ainda.
