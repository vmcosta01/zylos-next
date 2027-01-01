# SOAR: Resposta a violação de autenticação (soar-auth-breach)

Data: 2026-12-15. Sistema: zylos-next, uso pessoal de UMA pessoa, rodando no PC Windows dela (gateway em `127.0.0.1:3000`, supervisionado pelo `zylos-daemon`). Este documento descreve o que o código faz hoje.

## Propósito

Procedimento para reagir quando alguém usa tokens do zylos de forma indevida: token vazado, login de desconhecido ou acesso com papel (role) menor do que deveria. O zylos é local e de uma pessoa só, então o "atacante" mais provável é um processo ou dispositivo que pegou um token, não um invasor remoto em escala. O procedimento é executado pela própria pessoa, com ajuda do agente zylos.

## Quando acionar

Acione este procedimento quando ocorrer um destes sinais:

- Um token JWT aparece em lugar que não deveria (arquivo compartilhado, log, repositório público).
- O console mostra tentativas de login ou tokens revogados/expirados sendo apresentados repetidamente. O middleware de autenticação registra avisos `revoked JWT presented`, `expired JWT presented` e `invalid JWT presented` (crate `crates/zylos-auth`).
- Um pedido autenticado alcançou algo que exigia papel `admin` usando papel `viewer` ou `editor` (checado por `zylos-auth::permissions`).
- O scanner de saúde (`crates/zylos-sentinel`, consultável em `GET /sentinel/metrics`) reporta incidente relacionado a autenticação.

## Severidade

**CRÍTICA**. Trate como urgência máxima do seu dia; não precisa de plantão nem escalação para outras pessoas (não existe equipe). Não há "notificação regulatória" nem "CISO": se dados saíram, o impacto é só seu.

## O que existe e o que não existe

Existe hoje no código:

- Emissão e validação de JWT HS256 (crate `crates/zylos-auth`, módulo `tokens`), com `ZYLOS_AUTH_SECRET` obrigatório (mínimo 32 bytes, sem valor padrão).
- Revogação por `jti` em memória e em banco SQLite persistente (`RevocationStore`, banco em `ZYLOS_REVOKED_DB`, padrão `data/revoked.db`), que sobrevive a reinício do gateway.
- Rotação de refresh token com detecção de reuso: apresentar um refresh token já usado revoga a família inteira.
- Rotas `POST /auth/login`, `POST /auth/logout`, `POST /auth/refresh`, `POST /auth/register`; listagem em `GET /tokens` e revogação de token de API em `DELETE /tokens/:id`.
- Trilha de auditoria de ações (`crates/zylos-audit-log`, rota `GET /auditoria`) e livro de evidências assinado (`crates/zylos-evidence-ledger`, rotas `GET /evidence/entries`, `GET /evidence/verificar`, `GET /evidence/stats`).

Não existe ainda (não invente comando):

- Bloqueio de IP ou lista de IPs banidos.
- Rota dedicada de revogação em lote por usuário/tenant; a revogação é por `jti` (interno) ou pelo logout.
- Comando de "kill switch" da automação (`zylos soar halt` não existe).
- Forçar desconexão de sessões WebSocket/CRDT de um usuário (o `PresenceTracker` existe no crate, mas não tem rota de administração).

## Procedimento

### Fase 1 — Contenção

1. Revogue os tokens de API comprometidos. Liste os tokens ativos e apague o afetado:
- Comando: `curl -s -H "Authorization: Bearer $ZYLOS_TOKEN" http://127.0.0.1:3000/tokens` e depois `curl -s -X DELETE -H "Authorization: Bearer $ZYLOS_TOKEN" http://127.0.0.1:3000/tokens/:id`.
- Esperado: a listagem devolve os tokens conhecidos; o `DELETE` responde com sucesso e o token some da lista.
2. Encerre a sessão afetada (revoga a família de refresh tokens):
- Comando: `curl -s -X POST http://127.0.0.1:3000/auth/logout` com o token comprometido no cabeçalho `Authorization`.
- Esperado: tentar usar o token depois disso devolve `401 Unauthorized`.
3. Confirme que a revogação sobrevive a reinício: reinicie o gateway com os scripts `zylos-stop.sh` e `zylos-start.sh` (ou deixe o `zylos-daemon` cuidar) e repita um pedido com o token revogado.
- Esperado: `401` mesmo depois do reinício, porque a denylist fica no banco `ZYLOS_REVOKED_DB`.
4. Se mais de um token está suspeito e você não sabe quais: siga direto para a rotação de segredo na Fase 3, que invalida todos os tokens de uma vez.

### Fase 2 — Investigação

1. Veja a trilha de auditoria das ações recentes:
- Comando: `curl -s -H "Authorization: Bearer $ZYLOS_TOKEN" http://127.0.0.1:3000/auditoria`.
- Esperado: lista de ações registradas (o conteúdo sensível é guardado como hash dos argumentos, para não expor dados).
2. Consulte o livro de evidências para saber se algo foi registrado durante o incidente:
- Comando: `curl -s http://127.0.0.1:3000/evidence/entries` e `curl -s http://127.0.0.1:3000/evidence/verificar`.
- Esperado: entradas assinadas com Ed25519; a verificação confirma a raiz de Merkle e aponta se a cadeia foi alterada.
3. Procure no console do gateway (saída do `zylos-daemon`) os avisos de token revogado, expirado ou inválido para estimar quando o uso indevido começou.
4. Verifique quais documentos colaborativos (CRDT) foram tocados:
- Comando: `curl -s http://127.0.0.1:3000/crdt/documents` e `curl -s http://127.0.0.1:3000/crdt/documents/:doc_id/versions`.
- Esperado: lista de documentos e das versões (snapshots) de cada um, mais recente primeiro.

### Fase 3 — Recuperação

1. Se o comprometimento pode ter alcançado o segredo de assinatura, troque `ZYLOS_AUTH_SECRET` por um valor novo de pelo menos 32 bytes no ambiente do gateway e reinicie com `zylos-stop.sh` e `zylos-start.sh`.
- Esperado: todo token emitido antes passa a falhar validação (o `iss`/`aud`/assinatura não batem) e devolve `401`.
2. Faça login de novo para gerar token novo:
- Comando: `curl -s -X POST http://127.0.0.1:3000/auth/login` com as credenciais, ou o subcomando `zylos login` da CLI.
- Esperado: resposta com access token novo (TTL curto, padrão 15 minutos) e refresh token opaco de uso único.
3. Se um documento colaborativo foi alterado por quem não devia, restaure a versão anterior pelo cockpit (a listagem de versões da Fase 2 mostra o que existia). A compactação de manutenção é `POST /crdt/documents/:doc_id/compact`.
4. Se o incidente veio de uma skill, plugin ou mod suspeito, desligue-o antes de continuar: `zylos mods` com o subcomando de desligar (`POST /mods/desligar`).

### Fase 4 — Depois do incidente

1. Rode a verificação geral de saúde: `zylos doutor` (subcomando `Doutor` da CLI) e confira `GET /api/v1/health` e `GET /health/detalhada`.
- Esperado: gateway respondendo e sem alarmes novos.
2. Registre um caso de regressão se a falha veio do próprio código, para a falha virar teste hermético (crate `crates/zylos-regressao`).
3. Se o zylos estiver em nível de autonomia que permite, peça a ele mesmo que proponha a correção documental (`POST /manifesto/sugerir`) e confira a deriva com `GET /manifesto/deriva`.
4. Atualize este documento com o que aprendeu. Toda mudança de documento entra no índice com `cargo xtask indice` e passa pela checagem de links com `cargo xtask links`. Para detalhes de operação da autenticação, veja `runbooks/rb-zylos-auth.md`; o formato de runbook executável é definido em `docs/soar/runbook-schema.yaml`.

## Verificação

- Token revogado devolve `401`, inclusive depois de reiniciar o gateway.
- `GET /evidence/verificar` confirma a integridade do livro de evidências.
- `GET /api/v1/health` responde que o gateway está saudável.
- Nenhum aviso novo de `invalid JWT presented` no console depois da rotação do segredo.

## Componentes

- `crates/zylos-auth/src/tokens.rs` — emissão, validação, rotação de refresh token e revogação por `jti`.
- `crates/zylos-auth/src/revocation_store.rs` — denylist persistente SQLite (`ZYLOS_REVOKED_DB`).
- `crates/zylos-auth/src/middleware.rs` — middleware que valida o Bearer e injeta `AuthContext`.
- `crates/zylos-auth/src/permissions.rs` e `crates/zylos-auth/src/roles.rs` — papéis e permissões (`admin`, `editor`, `viewer`, `service_account`).
- `crates/zylos-audit-log` — trilha de auditoria das ações.
- `crates/zylos-evidence-ledger` — livro de evidências assinado com raiz de Merkle.
- `crates/zylos-sentinel` — scanner de saúde e métricas (`GET /sentinel/metrics`).
- `crates/zylos-auth/src/crdt_persistence.rs` — versões e snapshots dos documentos colaborativos.
- `scripts/zylos-start.sh`, `scripts/zylos-stop.sh` — reinício do gateway para aplicar o segredo novo.

## Referências

- `crates/zylos-auth` (claims, tokens, revogação, middleware).
- Rotas do gateway: `/auth/login`, `/auth/logout`, `/auth/refresh`, `/tokens`, `/tokens/:id`, `/auditoria`, `/evidence/*`, `/crdt/*`, `/sentinel/metrics`.
- `runbooks/rb-zylos-auth.md` — operação corrente da autenticação no zylos.
- `docs/soar/runbook-schema.yaml` — formato dos runbooks executáveis do SOAR.

## Ver também

- [Playbook: Auth Setup (pb-auth-setup)](../../playbooks/pb-auth-setup.md)
