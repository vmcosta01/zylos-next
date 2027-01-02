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
- Comando: `curl -s -H "Authorization: Bearer $TOKEN" http://127.0.0.1:3000/crdt/documents`
- Esperado: lista de documentos; vazia é resposta válida se ninguém editou nada ainda.

### Passo 5 — Ver versões de um documento
- O que fazer: listar os snapshots persistidos.
- Comando: `curl -s -H "Authorization: Bearer $TOKEN" http://127.0.0.1:3000/crdt/documents/SEU_DOC/versions`
- Esperado: lista de versões, mais recente primeiro. Vazio se o documento nunca foi compactado.

### Passo 6 — Compactar um documento com muitos updates pendentes
- O que fazer: gerar uma nova versão de snapshot.
- Comando: `curl -s -X POST -H "Authorization: Bearer $TOKEN" http://127.0.0.1:3000/crdt/documents/SEU_DOC/compact`
- Esperado: confirmação da compactação; `pending_updates` volta a zero.

### Passo 7 — Rodar a coleta de lixo do CRDT
- O que fazer: apagar versões obsoletas (mais de 30 dias) e documentos vazios abandonados.
- Comando: `curl -s -X POST -H "Authorization: Bearer $TOKEN" http://127.0.0.1:3000/crdt/gc`
- Esperado: um relatório (`GcReport`) com o que foi removido. A versão corrente de cada documento nunca é removida.

### Passo 8 — Sair (logout)
- O que fazer: revogar o token em uso.
- Comando: `curl -s -X POST -H "Authorization: Bearer $TOKEN" http://127.0.0.1:3000/auth/logout`
- Esperado: confirmação; o `jti` entra na lista de revogação persistente e o token deixa de funcionar imediatamente.

### Passo 9 — Conferir a revogação
- O que fazer: repetir uma chamada protegida com o token já revogado.
- Comando: `curl -s -H "Authorization: Bearer $TOKEN" http://127.0.0.1:3000/crdt/documents`
- Esperado: `401 Unauthorized`. Isso confirma que a revogação sobrevive mesmo a um reinício do gateway (o banco `ZYLOS_REVOKED_DB` mantém o registro).

### Regras de escalação (para uma pessoa só)
- Se o login falhar para qualquer conta, confira `ZYLOS_AUTH_SECRET` antes de qualquer outra coisa.
- Se um documento parecer perdido, rode `GET /crdt/documents/:doc_id/versions` — se houver versão, restaure a partir dela; se não houver versão nem updates, o documento estava vazio e foi removido pelo GC, o que é esperado.
- Não existe ainda endpoint para purgar presença obsoleta ou gerenciar usuários por HTTP; o `PresenceTracker::prune_stale` é chamado pelo próprio código, não por rota.

## Referências Cruzadas
- Código: `crates/zylos-auth/src/lib.rs`, `crates/zylos-auth/src/tokens.rs`, `crates/zylos-auth/src/claims.rs`, `crates/zylos-auth/src/middleware.rs`, `crates/zylos-auth/src/revocation_store.rs`, `arquivo/modulos/zylos-auth/crdt.rs`, `crates/zylos-auth/src/crdt_persistence.rs`, `arquivo/modulos/zylos-auth/presence.rs`, `crates/zylos-auth/src/roles.rs`, `crates/zylos-auth/src/permissions.rs`
- Migrações: `crates/zylos-auth/migracoes/revocation_store/001_inicial.sql` (e as do esquema `crdt` em `crates/zylos-auth/src/crdt_persistence.rs`), aplicadas pelo padrão de `crates/zylos-migracoes`
- Consumidor principal: `apps/zylos-gateway` (rotas `/auth/*` e `/crdt/*`), frontend `apps/zylos-cockpit` para edição colaborativa
- Contrato compartilhado: `crates/zylos-contrato`
- Playbook pai: não existe ainda um `playbooks/pop-*.md` dedicado a autenticação; workflow SOAR correspondente: não existe ainda.

## Complemento de 2026-12-25: login, tenant e isolamento

Este complemento cobre o login, o tenant e o isolamento entre pessoas.
Ele não repete o que o documento já diz sobre o JWT do `zylos-auth`.

### Como usar (passo a passo simples)

1. Conferir o gateway.
   Comando: `curl -s http://127.0.0.1:3000/api/v1/health`
   Esperado: resposta de saúde. Se não responder, o problema não é de login.

2. Entrar com o login do navegador.
Use `POST /auth/login` e guarde o token devolvido.
Sem `ZYLOS_AUTH_SECRET`, o serviço falha fechado: não há segredo padrão.

3. Criar um token pessoal para a CLI.
No cockpit, na aba Tokens, crie o token com nome, escopos e validade.
O valor aparece uma vez só. Guarde-o em um lugar seguro.
O código não oferece um comando para criar o token pela CLI.

4. Guardar o token na CLI.
Comando: `zylos-cli login`
O token fica em `~/.zylos/cli.toml` (ou em `ZYLOS_CLI_CONFIG`).
O comando lê o valor da entrada padrão, nunca da linha de comando.

5. Usar a CLI com o token guardado.
Comando: `zylos-cli bot executar <NOME> <TAREFA>`
Se houver `--token` ou `ZYLOS_TOKEN`, eles valem antes do arquivo.

6. Sair.
Comando: `zylos-cli logout`
Isso apaga o token guardado pelo login.

7. Conferir o isolamento.
Uma execução de outro tenant responde 404, não 403.
Isso vale para ver, cancelar, decidir, responder e bifurcar.
O mesmo vale para os eventos em `/execucoes/:id/eventos`.

8. Guardar uma chave no cofre do tenant.
Use `PUT /api/v1/cofre/:nome` com o valor no corpo.
Só dono ou admin do tenant pode guardar ou apagar.
A lista em `GET /api/v1/cofre` mostra só os nomes, nunca os valores.

9. Conferir a cota do tenant.
Use `GET /api/v1/cotas` para ver a cota e o uso do seu tenant.
Quem administra a instalação ajusta com `PUT /api/v1/cotas/:tenant`.

10. Conferir a auditoria.
Use `GET /api/v1/auditoria` para ver o que foi registrado.
Dono ou admin do tenant veem o tenant. Quem administra a instalação
vê todos com `?todos=1`.

### Comandos, variáveis e falhas

| Comando | Para que serve |
|---|---|
| `zylos-cli login` | Guarda um token pessoal em `~/.zylos/cli.toml` |
| `zylos-cli logout` | Apaga o token guardado pelo login |
| `zylos-cli bot executar <NOME> <TAREFA>` | Dá uma tarefa ao bot |
| `zylos-cli bot decidir <EXECUCAO>` | Aprova ou recusa o que uma execução espera |
| `zylos-cli bot responder <EXECUCAO> <RESPOSTA>` | Responde a pergunta de uma execução |
| `zylos-cli task status <ID>` | Mostra o estado de uma execução |
| `zylos-cli task cancel <ID>` | Cancela uma execução |

| Variável | Para que serve | Padrão |
|---|---|---|
| `ZYLOS_AUTH_SECRET` | Segredo HMAC dos JWT (mínimo 32 bytes) | sem padrão; vazio = falha fechada |
| `ZYLOS_TOKENS_DB` | Banco dos tokens pessoais | `~/.zylos/tokens.db` |
| `ZYLOS_CLI_CONFIG` | Arquivo do token da CLI | `~/.zylos/cli.toml` |
| `ZYLOS_COFRES_DIR` | Pasta dos cofres por tenant | não definido no pacote |
| `ZYLOS_COFRE_SENHA` | Senha da instalação para derivar as chaves | não definido no pacote |
| `ZYLOS_COTAS_ARQUIVO` | Arquivo das cotas por tenant | `~/.zylos/cotas.json` |
| `ZYLOS_COTA_SIMULTANEAS` | Padrão de execuções simultâneas por tenant | sem ela, sem cota |
| `ZYLOS_COTA_CUSTO_DIARIO_USD` | Padrão de custo diário por tenant | sem ela, sem cota |
| `ZYLOS_COTA_SANDBOXES` | Padrão de sandboxes por tenant | sem ela, sem cota |
| `ZYLOS_AUDITORIA_DB` | Banco da auditoria de acesso | `~/.zylos/auditoria.db` |
| `ZYLOS_TENANT_INSTALACAO` | Tenant da instalação | não definido no pacote |

| Rota | Para que serve |
|---|---|
| `POST /api/v1/tokens` | Cria um token pessoal; devolve o valor uma vez |
| `GET /api/v1/tokens` | Lista os seus tokens; dono ou admin veem os do tenant |
| `DELETE /api/v1/tokens/:id` | Revoga um token pessoal |
| `GET /api/v1/cofre` | Lista só os nomes do cofre do tenant |
| `PUT /api/v1/cofre/:nome` | Guarda uma chave no cofre do tenant |
| `DELETE /api/v1/cofre/:nome` | Apaga uma chave do cofre do tenant |
| `GET /api/v1/cotas` | Mostra a cota e o uso do tenant |
| `PUT /api/v1/cotas/:tenant` | Ajusta a cota de um tenant |
| `GET /api/v1/auditoria` | Mostra a auditoria de acesso |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `401` em todas as rotas | Sem `ZYLOS_AUTH_SECRET`, ou segredo curto ou trocado | Corrigir a variável e reiniciar o gateway |
| `401` com token pessoal | Token expirado, revogado ou de outro tenant | Criar um token novo na aba Tokens |
| `404` ao abrir uma execução | A execução é de outro tenant | Abrir uma execução do seu próprio tenant |
| `403` ao alterar uma execução | Papel sem permissão, ou não é o dono | Usar uma conta com papel amplo ou o dono |
| `422` ao guardar no cofre | A chave foi recusada pelo provedor (HTTP 401 ou 403) | Conferir a chave e guardar de novo |
| `404` ao revogar um token | O token é de outro tenant | Revogar um token do seu próprio tenant |
| Execução nova não começa | Cota de simultâneas ou de custo diário esgotada | Esperar uma execução terminar ou ajustar a cota |
| Cofre de um tenant não abre com a senha de outro | Comportamento esperado: a senha é derivada por tenant | Usar a senha derivada do próprio tenant |

### Limites e riscos

- Sem `ZYLOS_AUTH_SECRET`, o serviço falha fechado. Não há segredo padrão.
- O token pessoal aparece uma vez só. Se perder, crie outro.
- O token pessoal não cria outro token. Isso pede o login de verdade.
- Um token pessoal tem no máximo os papéis de quem o criou.
- O máximo é 50 tokens ativos por pessoa, com validade de 1 a 365 dias.
- Só o SHA-256 do segredo fica no banco. O valor completo não fica guardado.
- Ler é só do mesmo tenant. Alterar pede mesmo tenant e papel ou dono.
- Recurso de outro tenant responde 404, para não revelar que ele existe.
- O cofre guarda só nomes na lista. Os valores nunca saem na listagem.
- A auditoria guarda só ação, caminho e status. Nunca corpo nem segredo.
- A cota de custo soma as execuções do tenant criadas hoje, em UTC.
- Subagentes não ocupam vaga de simultâneas, mas contam no custo diário.
- O item 29.B5 tem código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 16.1 | Migração do banco de execuções para `user_version = 2`, com colunas `tenant` e `dono` | `crates/zylos-agente/src/duravel.rs` |
| 16.2 | Extrator único de identidade com papéis e regra de visibilidade por tenant | `apps/zylos-gateway/src/identidade.rs` |
| 16.3 | Filtro por tenant em todas as stores de execuções | `apps/zylos-gateway/src/execucoes_api.rs` |
| 16.4 | Arquivos por tenant, com pasta separada para os outros tenants | `apps/zylos-gateway/src/execucoes_api.rs` |
| 16.5 | Cofre por tenant, com senha derivada por HMAC-SHA256 | `apps/zylos-gateway/src/cofre_tenant.rs` |
| 16.6 | Tokens pessoais com escopos, papéis e validade | `apps/zylos-gateway/src/tokens_pessoais.rs` |
| 16.7 | Cotas por tenant de simultâneas, custo diário e sandboxes | `apps/zylos-gateway/src/cotas.rs` |
| 16.8 | Auditoria de acesso com tenant, ator, ação e status | `apps/zylos-gateway/src/auditoria.rs` |
| 16.9 | Eventos SSE filtrados por visibilidade de tenant | `apps/zylos-gateway/src/agui_api.rs` |
| 16.10 | Achados das auditorias pós-merge, com sessão por tenant | `apps/zylos-gateway/src/execucoes_api.rs` |
| 16.11 | Tetos e ciclo de vida: mapa de execuções, espaço e rastreios por tenant | `apps/zylos-gateway/src/execucoes_api.rs` |
| 29.B5 | `exigir_auth` aceita o aparelho; autoria e aparelho na evidência | `apps/zylos-gateway/src/api_auth.rs` |

## Ver também

- [Playbook: Auth Setup (pb-auth-setup)](../playbooks/pb-auth-setup.md)
- [POP: CRDT Conflict Resolution (pop-crdt-conflict-resolve)](pop-crdt-conflict-resolve.md)
- [POP — Revogação de tokens de acesso (Procedimento Operacional Padrão)](pop-token-revoke.md)
- [POT: CRDT Sync Tuning (pot-crdt-sync-tuning)](pot-crdt-sync-tuning.md)
- [Runbook: sala de reunião própria, cifragem, visitantes (zylos)](rb-zylos-sala-reuniao.md)
