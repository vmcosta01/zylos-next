# Segurança Camada Zero — Zylos-Next

Atualizado em 2026-12-01 · base master 82a7f56 (com o #80, F16)

## Princípio Fundamental
Segurança é definida **antes** do código (Conceito #12) e a autorização é verificada **no
servidor** (Conceito #13). Este arquivo separa três coisas que a versão de 2026-11-05 misturava:
o que **está no código** do `master` 82a7f56 (conferido lendo o código; inclui a F16, no master
desde o #80), o que está **no código mas sem a auditoria de fase**, e o que é **plano**. Status vem do [TRACKRECORD](docs/TRACKRECORD.md).
Ver também [ARCHITECTURE.md](./ARCHITECTURE.md), [AGENTS.md](./AGENTS.md), [PRD.md](./PRD.md) e
[specs/SECURITY-MODEL.md](specs/SECURITY-MODEL.md).

## 1. Modos de operação

| Modo | Como liga | O que vale |
|---|---|---|
| Local sem login (padrão) | sem `ZYLOS_AUTH_SECRET` | Gateway em `127.0.0.1`; `local_guard` recusa `Origin` de outro site e `Host` que não seja desta máquina (anti DNS rebinding). Todo pedido recebe a identidade do dono do tenant `local` (`local:dono`, papel `dono_tenant`); rotas de decisão só pelo loopback, com autoria `local:<nome>`. `ZYLOS_APROVACAO_LOCAL=0` fecha as decisões. Conexão de fora numa rota de decisão recebe 503. Tokens pessoais não são conferidos neste modo |
| Com login (um ou vários tenants) | `ZYLOS_AUTH_SECRET` ≥ 32 bytes; JWT emitido com `ZYLOS_AUTH_BOOTSTRAP_TOKEN` | Toda rota `/api/v1` exige JWT ou token pessoal `zyl_pat_...`, menos health e `/auth/login`/`/auth/refresh`. A identidade vem do token (`tenant`, dono `tenant:sub`, papéis). O isolamento por tenant é feito handler a handler e **não está garantido** (exceções conhecidas em §3.0). Quem administra a instalação é papel amplo do tenant `local` ou de `ZYLOS_TENANT_INSTALACAO` |
| Desktop (gateway embutido) | `ZYLOS_TOKEN_PROCESSO` gerado a cada partida | Além do acima, todo pedido (menos a saúde) precisa do token do processo, que só o app e o cockpit dele conhecem |

## 2. Threat Model

### Assets críticos
| Asset | Sensibilidade | Proteção no código hoje |
|---|---|---|
| Chaves de provedor e segredos do operador | Crítica | Desktop: cofre do sistema (Credential Manager / Keychain / Secret Service, crate `keyring`), só nomes em `desktop.json`; gateway: `.env`/ambiente; egress varre argumentos atrás delas |
| Chave de assinatura do livro | Crítica | `zylos-vault` (AES-256-GCM, Argon2id), item `livro.chave_assinatura`; senha em `ZYLOS_COFRE_SENHA` ou gerada em `~/.zylos/cofre.senha` (0600 no Unix) |
| Livro de evidências | Alta | Entradas Ed25519 encadeadas por hash, raiz Merkle, SQLite persistente; verificação por terceiro com `zylos-verificar` |
| Decisões de aprovação | Alta | Só `admin` do mesmo tenant (com segredo) ou loopback (sem segredo); autoria sobrescrita pelo `sub` do token; registradas na auditoria de acesso |
| Tela, mouse e teclado do usuário | Crítica | Controle do computador pelo agente: desligado de fábrica, aprovação por padrão, regras por bot, `Esc` global (§5). Computer-view do cockpit (captura e entrada remota da máquina da instalação): **sem isolamento por tenant** (§3.0, item 1) |
| Execuções, threads, fluxos, documentos e demais dados dos bots | Alta | SQLite com colunas `tenant`/`dono`, conferidas handler a handler; espaços de trabalho por tenant (F16, no master desde o #80). Isolamento **não garantido** até a auditoria da F16 (§3.0) |
| Eventos do barramento (aprovações, estados de bot, alertas do Sentinela) | Alta | **Sem tenant**: `/api/v1/events` e `/api/v1/ws` entregam tudo a qualquer identidade (§3.0, item 2) |
| Chaves de provedor e tokens de integração por tenant | Crítica | Cofre `zylos-vault` por tenant (`ZYLOS_COFRES_DIR`, senão `~/.zylos/cofres`), senha derivada por HMAC-SHA256 da senha da instalação e do tenant; `GET /cofre` só devolve nomes |
| Tokens pessoais | Crítica | `zyl_pat_<id>_<segredo>` mostrado uma vez; só o SHA-256 do segredo em `ZYLOS_TOKENS_DB` (senão `~/.zylos/tokens.db`); validade de 1 a 365 dias (padrão 90); até 50 ativos por pessoa |

### Vetores de ataque e mitigação atual
1. **Injeção de instruções em resultado de ferramenta** — `zylos-egress::injecao` pontua sinais
   (ignorar instruções, papel embutido, pedido de segredo, URL de exfiltração); acima do limiar o
   laço entrega o texto dentro de `<dados_nao_confiaveis>`. Não bloqueia (F14.7 ✅).
2. **Exfiltração de segredo pelo agente** — `GovernancaEgress` varre os argumentos das
   ferramentas que enviam dados para fora atrás de segredos do operador, chaves de API e dados
   pessoais, conforme o `[egress]` do bot; resultado é liberar, exigir aprovação ou bloquear
   (bloqueio não tem aprovação). Argumentos bloqueados vão redigidos para o rastro (F14.3 ✅).
3. **Página web atacando o gateway local** — `local_guard` (Origin/Host) + CORS só para origens
   locais (ou `ZYLOS_CORS_ORIGINS`) + token do processo no desktop.
4. **Fuga do sandbox de código** — escada `docker → podman → wasm`; contêiner sem rede, só
   leitura, sem capacidades, limites de memória/CPU/processos; WASM sem sockets, só `/work`,
   memória e tempo cortados. WSL tem isolamento fraco e fica fora da escada padrão, com aprovação
   a cada execução (`codigo.executar_wsl`) — ver [docs/execucao-codigo.md](docs/execucao-codigo.md).
5. **SSRF pelas ferramentas web/navegador** — tratado em `zylos-ferramentas` (`web.rs`,
   `navegador.rs`). [VERIFICAR] a lista exata de destinos bloqueados.
6. **Cadeia de suprimentos** — `cargo deny` bloqueante no CI (13.9 ✅). Exceções em `deny.toml`
   com motivo: RUSTSEC-2026-0543 (rever no F24), RUSTSEC-2026-0620 (não se aplica em stable). A RUSTSEC-2026-0459
   (SQLite < 3.54) saiu na 13.11: `sqlx` 0.9.1 e `rusqlite` 0.43 embutem o SQLite 3.54.
7. **Token vazando em log** — a camada de log não grava a query string (onde vai o
   `?access_token=`); há teste para isso em `apps/zylos-gateway/src/lib.rs`.
8. **Execução de comandos no desktop pelo webview** — CSP real (`tauri.conf.json`:
   `default-src 'self'`, `frame-src 'none'`, `object-src 'none'`, `form-action 'none'`) e
   capabilities mínimas (19.D1, 19.D2 ✅).

## 3. Regras de Acesso (RBAC)

Estado do código no `master` 82a7f56 (F16 no master desde o #80). A F16 tem as 9 tarefas ✅ e os
3 aceites marcados no TRACKRECORD, mas **não está concluída**: falta a dupla auditoria de fase
(`evals/audits/f16-audit.md` e `f16-audit-v2.md`).

### 3.0 Isolamento por tenant: o que vale e o que não vale

**O isolamento por tenant é feito handler a handler; NÃO está garantido até a
`evals/audits/f16-audit.md` e a `f16-audit-v2.md` saírem APPROVED.** Não existe uma camada única
que filtre por tenant: cada handler recebe a `Identidade` e decide. Cada rodada de auditoria
destes documentos achou um ponto de entrada novo, então a lista abaixo pode estar incompleta.

Exceções conhecidas em 82a7f56 (conferidas no código; comportamento não executado):

1. **Computer-view inteiro, REST e WebSocket.** Os 8 handlers de `/computer-view/sessions`
   (`computer_view_api.rs`: `push_frame`, `list_sessions`, `get_session`, `create_session`,
   `terminate_session`, `take_control`, `release_control`, `get_screenshot`) e o WebSocket
   `/ws/computer-view/:session_id` (`webrtc_relay.rs`: `ws_computer_view`, que repassa os quadros
   em `handle_ws_socket`) recebem `_quem: Identidade` e não a usam. A captura local e a entrada
   remota agem **na máquina da instalação**. Para a **entrada** basta `admin` de qualquer tenant:
   `rota_admin` só confere o papel `admin`, `take_control` não confere tenant, a concessão grava o
   `tenant:sub` de quem pediu e a entrada só compara esse valor (`remote_input.rs`). Com as três
   travas ligadas (feature `input-injection`, variável de entrada e captura local), um `admin` de
   outro tenant digita e clica na máquina da instalação. Para a **tela** basta qualquer identidade
   (`get_screenshot`, o WS). `DELETE /computer-view/sessions/:id` não está em `rota_admin`: qualquer
   identidade encerra sessões.
2. **Barramento global `/api/v1/events` (SSE) e `/api/v1/ws`.** Vêm do crate `zylos-live-comm`
   (`routes.rs::create_router`, `ws.rs::ws_handler`), montados no gateway por
   `create_sse_router(state.event_bus)`. Não pedem `Identidade`, e o `EventEnvelope` não tem campo
   de tenant. O gateway publica nesse barramento eventos de aprovação (`approvals_api.rs`), de
   estado de bot (`bots_api.rs`) e alertas do Sentinela (`sentinel_runtime.rs`); qualquer token
   válido de qualquer tenant recebe todos.
3. **Relay do computer-view.** `WebRtcRelayState::get_or_create_channel` cria canal para qualquer
   `session_id`, sem conferir se a sessão existe, até o teto `DEFAULT_MAX_RELAY_SESSIONS = 64`;
   depois disso novas conexões ao WS recebem 503 ("relay session limit reached"). Qualquer
   identidade esgota o teto com ids inventados.

Fora da F16, para o F20/F26: o `apps/zylos-daemon` abre servidor próprio com `POST /soar/events`
sem autenticação, só atrás do seu `local_guard` (`apps/zylos-daemon/src/main.rs`, rotas montadas
com `local_guard::so_desta_maquina` e nenhuma outra camada).

### 3.1 Papéis definidos

Desde o #80 há duas camadas de papel, e é preciso ler as duas:

1. **Papéis do token JWT** (`/auth/login`): só os de `KNOWN_ROLES` em `auth_api.rs` (`admin`,
   `editor`, `viewer`, `service_account`); papel desconhecido dá 400.
2. **Papéis da `Identidade`** (`apps/zylos-gateway/src/identidade.rs`), que são os que os
   handlers conferem: `dono_tenant`, `admin`, `operador`, `aprovador`, `leitor`.
   `Identidade::do_token` traduz o token (aceita os nomes antigos `viewer`/`owner`/`operator`/
   `approver`); papel que não traduz é ignorado e, sem nenhum, a pessoa vira `leitor`.

| Papel da Identidade | Descrição (código) | Como se obtém hoje |
|---|---|---|
| `dono_tenant` | Papel amplo: mexe em tudo do tenant | Modo local sem login (`Identidade::local()`: tenant `local`, dono `local:dono`); não há como emiti-lo pelo `/auth/login`. **Mas** um token pessoal criado no modo local herda `dono_tenant` (tenant `local`), e esse token passa a valer se a instalação depois ligar `ZYLOS_AUTH_SECRET` (ver [^2]) |
| `admin` | Papel amplo: mexe em tudo do tenant | Token com `admin` |
| `operador` | Executa e aprova | **Nenhum caminho de emissão encontrado**: o login não aceita `operador`/`operator`, e o token pessoal só carrega papéis que o criador já tem [VERIFICAR se é intencional] |
| `aprovador` | Só aprova | Idem ao `operador` [VERIFICAR] |
| `leitor` | Só lê | Token com `viewer`, e também `editor` e `service_account`, que não traduzem para nenhum papel e caem em `leitor` [VERIFICAR se é intencional] |

Identidade do dono: `tenant:sub` (o mesmo `sub` em outro tenant é outra pessoa).
**Quem administra a instalação** (`IdentidadeAdmin`): papel amplo **e** tenant `local` ou o de
`ZYLOS_TENANT_INSTALACAO`. É o extrator das rotas que mexem na máquina inteira (segurança,
Sentinela, Hermes, provedores, servidores MCP, dispositivos pareados, integrações, cotas de outro
tenant); sem identidade é 401, com outro papel ou outro tenant é 403. A lista exata de rotas sai
de `grep IdentidadeAdmin apps/zylos-gateway/src`. **Exceção:** o computer-view também mexe na
máquina da instalação (captura e entrada remota) e **não** usa `IdentidadeAdmin` (§3.0, item 1).

### 3.2 Matriz de permissões

Regra única (`identidade.rs`): **ler** = mesmo tenant; **alterar** (cancelar, decidir, apagar) =
mesmo tenant e (papel amplo ou o próprio dono); **executar** = `operador` ou papel amplo;
**aprovar** = `operador`, `aprovador` ou papel amplo. Nos handlers que aplicam a regra, recurso
de outro tenant responde **404** (não 403, para não contar que existe). A regra só vale onde o
handler a aplica; a coluna "outro tenant" abaixo descreve o código lido, não uma garantia (§3.0).

| Operação | `admin` (token) | `leitor` (token `viewer`/`editor`/`service_account`) | dono local (sem segredo, loopback) | sem segredo, conexão que não é loopback | outro tenant |
|---|---|---|---|---|---|
| Ler recursos do próprio tenant (`/bots`, `/execucoes`, `/documentos`, `/aprovacoes`...) | ✅ | ✅ | ✅ | ✅ [^1] | ❌ 404 / lista vazia |
| Executar bot (`POST /bots/:nome/executar`, `/perguntar`) | ✅ | ❌ 403 | ✅ | ✅ [^1] | — |
| Cancelar execução | ✅ (qualquer do tenant) | ❌ 403 | ✅ | ✅ [^1] | ❌ 404 |
| Decidir aprovação (`/aprovacoes/:id/decidir`, `/aprovacoes/grupos/:hash/decidir`, `/approvals/resolve`, `/approval/resolve`) | ✅ | ❌ 403 | ✅ | ❌ 503 | ❌ 404 |
| Revogar regra lembrada | ✅ | ❌ 403 | ✅ | ❌ 503 | ❌ 404 [VERIFICAR] |
| Aprovar/recusar/responder pela execução (`/execucoes/:id/decidir`, `/responder`) | ✅ | ❌ 403 | ✅ | ❌ 503 | ❌ 404 |
| Aprovar/rejeitar remediação do Sentinela (`IdentidadeAdmin`) | ✅ se administra a instalação | ❌ 403 | ✅ | ❌ 503 | ❌ 403 |
| Assumir/liberar controle de computador remoto (`POST`/`DELETE /computer-view/sessions/:id/control`) | ✅ | ❌ 403 | ✅ | ❌ 503 | **sem filtro de tenant**: `admin` de outro tenant assume a concessão e, com as três travas ligadas, digita e clica na máquina da instalação (§3.0, item 1) |
| Demais rotas de `/computer-view/sessions` (listar, criar, ver, **encerrar com `DELETE /computer-view/sessions/:id`**, print, empurrar quadro) | ✅ | ✅ (o `DELETE` da sessão não está em `rota_admin`) | ✅ | ✅ [^1] | **sem filtro de tenant**: qualquer identidade, inclusive `leitor` de outro tenant, lista e encerra sessões alheias |
| Assistir à tela de uma sessão pelo WebSocket `/ws/computer-view/:session_id` (`webrtc_relay.rs`; token em `?access_token=`) | ✅ | ✅ | ✅ | ✅ [^1] | **sem filtro de tenant**: `ws_computer_view` recebe `_quem: Identidade` e não a usa, e `handle_ws_socket` repassa os quadros da sessão sem conferir o tenant; qualquer token válido de outro tenant assiste à tela da máquina da instalação. O WS também cria canal para `session_id` inventado, até o teto de 64; depois, 503 para todos (§3.0, item 3) |
| Receber o barramento de eventos (`GET /api/v1/events` SSE, `/api/v1/ws`; crate `zylos-live-comm`) | ✅ | ✅ | ✅ | ✅ [^1] | **sem filtro de tenant**: não pedem `Identidade` e o `EventEnvelope` não tem tenant; aprovações, estados de bot e alertas do Sentinela de todos os tenants (§3.0, item 2) |
| Rotas da instalação (`IdentidadeAdmin`) | ✅ se tenant `local` ou `ZYLOS_TENANT_INSTALACAO` | ❌ 403 | ✅ | ✅ [^1] | ❌ 403 |
| Criar token pessoal (`POST /tokens`) | ✅ (papéis ≤ os seus) | ✅ (papéis ≤ os seus) | ✅ [^2] | ✅ [^1] [^2] | — |
| Listar/revogar tokens pessoais | do tenant todo | só os seus | do tenant | do tenant [^1] | ❌ 404 |
| Cofre do tenant: listar nomes (`GET /cofre`) / gravar e apagar (`PUT`/`DELETE /cofre/:nome`) | ✅ / ✅ | ✅ / ❌ 403 | ✅ / ✅ | ✅ / ✅ [^1] | só o próprio |
| Ver a própria cota (`GET /cotas`) / definir cota (`PUT /cotas/:tenant`) | ✅ / só admin da instalação | ✅ / ❌ 403 | ✅ / ✅ | ✅ / ✅ [^1] | — |
| Ler auditoria (`GET /auditoria`; `?todos=1`) | do tenant; `todos` só admin da instalação | ❌ 403 | ✅ | ✅ [^1] | — |
| Emitir JWT (`/auth/login`) | só com `ZYLOS_AUTH_BOOTSTRAP_TOKEN` (≥ 32 bytes) | idem | 503 sem `ZYLOS_AUTH_SECRET` | idem | — |
| Registrar usuário (`/auth/register`) | 501 | 501 | 501 | 501 | 501 |

Observações conferidas no código:
- As rotas de decisão passam por **duas** travas: o middleware `exigir_auth` exige o texto
  `admin` nas claims (`eh_admin`), e o handler exige `pode_aprovar()`. Por isso, com login, só
  `admin` decide; `operador`/`aprovador` seriam barrados no middleware mesmo que existissem.
- Token pessoal com escopo `ler` só faz `GET`/`HEAD` (403 no resto); token pessoal não cria outro
  token (403); tokens pessoais só são aceitos quando há `ZYLOS_AUTH_SECRET`.

[^1]: O gateway escuta em `127.0.0.1` por padrão; conexão que não é loopback só existe se alguém
expuser o gateway com `ZYLOS_LISTEN` sem configurar `ZYLOS_AUTH_SECRET`. Nesse caso a identidade
dada é a do dono local, o que torna obrigatório configurar o segredo antes de expor. Além disso, o
`local_guard` (camada mais externa, sem variável para desligar, sem mudança no #80) responde 403 a
todo pedido cujo `Host` não seja `localhost`/`127.0.0.1`/`[::1]`; um cliente que não é navegador
pode mandar `Host: localhost` e passar, por isso a autenticação não deve depender dessa trava.
Como o modo servidor com vários tenants convive com essa trava: [VERIFICAR].
[^2]: Sem `ZYLOS_AUTH_SECRET` o `exigir_auth` não valida tokens pessoais, mas `POST /tokens`
funciona e grava o token com a identidade do modo local: papéis `[dono_tenant]`, tenant `local`
(`post_token` usa os papéis de quem pede quando o corpo não traz `papeis`). Se a instalação depois
ligar `ZYLOS_AUTH_SECRET`, `TokensPessoais::validar` só confere o hash e a validade (até 365 dias),
não o modo em que o token nasceu. O token vira `Identidade` com `dono_tenant` no tenant `local`,
isto é, **quem administra a instalação** (`administra_a_instalacao()`), e abre as rotas
`IdentidadeAdmin` (segurança, Sentinela, Hermes, provedores, servidores MCP, dispositivos,
integrações, cotas de outros tenants). As rotas de decisão continuam fechadas para ele, porque o
middleware exige o texto `admin` nas claims. Antes de ligar o login numa instalação que já rodou
sem ele, revogue os tokens pessoais existentes (`DELETE /tokens/:id`). [lido no código, não
executado]

### 3.3 Boundaries negativos (o que ninguém pode)
- **Isolamento entre tenants não é um limite garantido.** É feito handler a handler e não está
  garantido até a `f16-audit.md` e a `-v2` APPROVED. Exceções conhecidas (detalhe em §3.0):
  computer-view inteiro, REST e WS (entrada remota e captura agem na máquina da instalação; basta
  `admin` de qualquer tenant para a entrada e qualquer identidade para a tela); barramento
  `/api/v1/events` e `/api/v1/ws` sem tenant; relay do computer-view esgotável com `session_id`
  inventado.
- Só quem administra a instalação lê a auditoria de todos (`?todos=1`) e define cotas de outros
  tenants (handlers `get_auditoria` e `put_cota`).
- Ninguém registra decisão em nome de outra pessoa: o campo de autoria do corpo (`resolved_by`,
  `decidido_por`, `revogada_por`, `revoked_by`, `quem`, `approver`, `user_id`) é sobrescrito com
  o `sub` do token (na concessão de controle remoto, `tenant:sub`), ou com `local:<nome>` no modo local.
- Token pessoal nunca carrega papel que o criador não tem, nunca cria outro token e, com escopo
  `ler`, nunca escreve. O valor aparece uma vez; o banco guarda só o SHA-256 do segredo.
- Um cofre de tenant não abre com a senha de outro (senha derivada por HMAC-SHA256 do tenant).
- Veredito `Bloquear` da governança não pode ser aprovado por ninguém, nem `admin`.
- O agente não age nas janelas do próprio Zylos nem digita em campo de senha ou janela com cara
  de login (19.G3); bot sem lista de aplicativos liberados não usa o computador.
  A lista compara nomes (o do executável e o que o sistema mostra), não a assinatura: ela limita o
  que o bot alcança, mas não reconhece um programa malicioso que use o nome de um liberado.
- Sem `ZYLOS_AUTH_SECRET` válido, `/auth/login` responde 503 (sem segredo de reserva).

### 3.4 Enforcement server-side
- Ordem das camadas (`apps/zylos-gateway/src/lib.rs`, de fora para dentro): `local_guard` → CORS
  → limite de taxa → log → `security_headers` → Sentinela → `token_processo` → `exigir_auth` →
  `auditar` → handler.
- `exigir_auth` põe a `Identidade` em todo pedido `/api/v1` não público (a do token, ou a do modo
  local). Os handlers a recebem pelo extrator `Identidade` (sem ela, 401).
- O teste `apps/zylos-gateway/tests/rotas_com_identidade.rs` lê **só os arquivos de
  `apps/zylos-gateway/src`** (`read_dir(raiz.join("src"))`) e falha se um handler montado ali com
  `.route(...)` não pedir `Identidade` e não estiver em `tests/rotas_sem_identidade.txt` (hoje 6
  exceções: `login`, `refresh`, `register`, `logout`, `get_esquemas` e `post_validar`). Limites:
  (a) rotas montadas a partir de crates ficam fora do teste, como `/events` e `/ws` do
  `zylos-live-comm`; (b) o teste confere que o handler **pede** a `Identidade`, não que a **usa**
  (os 8 handlers de computer-view e o WS do relay passam com `_quem`). Ele não prova isolamento.
  O arquivo de exceções ainda traz um bloco **comentado** "Ainda sem filtro por tenant" com 14
  módulos, que o teste não lê; a maioria já usa `IdentidadeAdmin` ou filtra por tenant, e os que
  ignoram a identidade em dado de tenant são `computer_view_api` e `webrtc_relay` [limpar o bloco].
- Stores com colunas `tenant`/`dono` (`identidade::colunas_de_tenant`); linhas antigas migram
  para o tenant `local`. Execuções: `user_version = 2` em `zylos-agente::duravel`.
- Arquivos por tenant: tenants que não são o `local` têm os espaços de trabalho em
  `<espacos>/.tenants/<pasta_do_tenant>/`; `pasta_do_tenant` troca por hexadecimal qualquer nome
  com caractere fora de `[A-Za-z0-9_-]`.
- SSE de execução (`/execucoes/:id/eventos`) responde 404 para outro tenant (16.9).
- Cotas por tenant: `ZYLOS_COTA_SIMULTANEAS`, `ZYLOS_COTA_CUSTO_DIARIO_USD` e `PUT /cotas/:tenant`;
  passar da cota dá 429 `cota-do-tenant`.
- JWT HS256 (`jsonwebtoken`), TTL de acesso padrão de 15 min (máximo 24 h), refresh opaco com
  rotação e detecção de reuso, revogação persistente em SQLite (`revocation_store.rs`).
- Limite de taxa por IP (`ZYLOS_RATE_LIMIT_RPS`, padrão 100), igual para todos os papéis.

### 3.5 Auditoria de acesso (F16.8)
- `crates/zylos-audit-log/src/acesso.rs` (`AcessoStore`): tenant, ator, ação, alvo (o caminho),
  status e sucesso; nunca corpo de pedido nem valor de segredo. Banco `ZYLOS_AUDITORIA_DB`,
  senão `~/.zylos/auditoria.db`.
- O middleware `auditar` registra criar e revogar token pessoal, decisões de aprovação (rota nova
  e antigas), revogação de regra, cofre e cotas, inclusive tentativas negadas pelos handlers. O
  login se registra no próprio handler, com sucesso e falha.
- Limite: `auditar` fica **por dentro** do `exigir_auth`, então recusas do próprio middleware
  (401 token inválido, 403 não-admin numa rota de decisão, 503 decisão sem loopback) não chegam à
  auditoria; delas só fica o `warn` no log ("JWT recusado", "token pessoal recusado")
  [VERIFICAR se 403/503 do middleware vão para algum log].
- Leitura: `GET /api/v1/auditoria` (papel amplo do tenant; `?todos=1` só para quem administra a
  instalação).

## 4. Secrets Policy (o que o código faz)
1. Nenhum segredo no repositório; `.env.example` só com nomes.
2. Fichas de provedor guardam só o **nome** da variável (`nome_chave`), nunca o valor
   ([docs/provedores-locais.md](docs/provedores-locais.md)); sem `nome_chave` o pedido vai sem
   `Authorization`.
3. Desktop: chaves digitadas vão para o cofre do sistema; a importação do `.env` do Hermes
   confere cada chave lendo de volta antes de apagar o arquivo (19.B9).
4. Valores guardados no cofre (o do livro e o do tenant da execução) entram na varredura do egress
   e nunca saem numa chamada.
5. Cofre por tenant (F16.5): ao montar o agente, a chave do provedor vem primeiro do cofre do
   tenant e, sem ela lá, da instalação; os tokens de integração (Slack, Notion, Linear) vêm só do
   cofre do tenant, fora o tenant `local`, que também usa os da instalação.
6. Tokens pessoais: só o hash fica guardado; a CLI guarda o seu em `~/.zylos/cli.toml` com
   `zylos-cli login`.
7. Mascaramento de senhas em JSON (`password_masking.rs`) e de chaves no texto (chaves curtas
   demais não são trocadas, para não estragar palavras comuns — `zylos-pensar`).
8. Rotação da chave do livro: entrada `rotacao_chave` com a chave anterior assinando a nova; a
   verificação aceita as duas.

**Não implementado** (estava na versão anterior como regra, mas não existe no código nem no CI):
vault externo (HashiCorp/AWS) e KMS, rotação automática de 90 dias, `gitleaks` e `trivy` no CI
ou em pre-commit, criptografia SQLite com SEE, endpoint `/api/v1/gdpr/delete-user`, rate limit por
papel, lockout após falhas de login, relatórios SOC2/ISO27001. (Rate limit por **tenant** existe na forma de cotas de execução e custo, F16.7; por papel, não.) Se algum voltar a ser requisito,
entra como tarefa no plano, não como regra deste arquivo.

## 5. Controle do computador e entrada remota

- **Controle pelo agente (F19.G ✅, #75):** desligado de fábrica nas Preferências; ligado, o
  desktop abre um servidor só em `127.0.0.1` com token novo a cada partida e passa
  `ZYLOS_COMPUTADOR_URL`/`ZYLOS_COMPUTADOR_TOKEN` ao gateway embutido. As ferramentas
  `computador.*` pedem aprovação por padrão. Barra "o agente está controlando o computador",
  `Esc` global para tudo e cancela a execução; um print por ação vai para
  `<dados>/computador/<execução>/` e o caminho para o rastro. Regras: aplicativos por bot,
  títulos bloqueados (senha, banco), nada de texto em campo de senha.
- **Entrada remota pelo cockpit (`webrtc_relay`/`remote_input`):** só com o gateway compilado com
  `--features input-injection`, a variável de entrada ligada **e** a captura local ligada; fora
  disso continua desligada e o log diz por quê. Logout ou token vencido derruba a entrada de uma
  conexão aberta. Servidores VNC só os de `ZYLOS_VNC_ALLOW_HOSTS` (vazia = nenhum).

## 6. Pipeline de entrega
- CI: `fmt`, `clippy -D warnings`, testes Linux e Windows, Docker real, caos com `kill -9`,
  `cargo deny`, E2E do desktop instalado, detector de simulação (`examples/tests/regras.rs`).
- Release por tag com `SHA256SUMS.txt`; atualizador do desktop assinado (chave pública em
  `tauri.conf.json`; a chave privada ainda precisa virar segredo do repositório).
- Instalador Windows sem assinatura de código (19.D4 ➖, decisão do Victor): o SmartScreen avisa.
- macOS sem assinatura/notarização (falta conta Apple Developer, 19.D5 🟡).
- Ambientes `preview`/`prod`: existem `deploy-preview.yml` e `deploy-prod.yml`; [VERIFICAR] o que
  publicam. A versão anterior descrevia LOCAL → PREVIEW → QA → PROD com k6, OWASP ZAP e
  blue-green; nada disso foi encontrado nos workflows.

## 7. Incident Response
1. **Detecção:** Sentinela (`/sentinel/*`), notificações do desktop, CLI `zylos-cli doutor` e `logs`.
2. **Contenção:** `Esc` global para o controle do computador; cancelar execução
   (`POST /execucoes/:id/cancelar`); revogar regra lembrada; logout revoga o token; revogar token
   pessoal (`DELETE /tokens/:id`); baixar a cota do tenant (`PUT /cotas/:tenant`).
3. **Erradicação e recuperação:** desktop guarda cópia dos bancos antes de trocar a versão do
   gateway (`backup_gateway.rs`, 19.E2). Backup/restauração geral é F18.4 ⬜.
4. **Evidência:** exportar e verificar o livro (`/evidence/exportar`, `/evidence/verificar`,
   `zylos-cli evidencias`, `zylos-verificar`) e ler a auditoria de acesso (`GET /auditoria`).
5. **Lições:** registradas em `DECISIONS.md` e no log do TRACKRECORD.

## 8. Planejado (não pronto)
- F16 está no master desde o #80, mas **não concluída**: falta a dupla auditoria de fase
  (`evals/audits/f16-audit.md` e `f16-audit-v2.md`). Pontos que a auditoria deve olhar (achados
  nesta leitura, §3): (1) a **classe** "isolamento feito handler a handler", não só os pontos já
  achados: varrer também as rotas montadas a partir de crates e conferir que cada handler **usa**
  a identidade, não só que a pede (§3.4); (2) as exceções conhecidas do §3.0: computer-view
  inteiro, REST e WS, com entrada e captura na máquina da instalação (`admin` de qualquer tenant
  assume a entrada, qualquer identidade vê a tela, `DELETE /computer-view/sessions/:id` fora de
  `rota_admin`), barramento `/api/v1/events` e `/api/v1/ws` sem tenant, relay esgotável com
  `session_id` inventado (teto 64); (3) papéis `operador`/`aprovador` sem caminho de emissão e
  `editor` caindo em `leitor`; (4) token pessoal criado no modo local (`dono_tenant`) que continua
  válido depois de ligar `ZYLOS_AUTH_SECRET` e abre as rotas de quem administra a instalação
  ([^2]); (5) bloco comentado em `tests/rotas_sem_identidade.txt`; (6) convivência do
  `local_guard` com o modo servidor.
- F20/F26: `POST /soar/events` do `apps/zylos-daemon` sem autenticação, só atrás do `local_guard` (§3.0).
- 15.8 aprovação fora do cockpit; 14.8 conferência visual do painel do livro.
- F18.6 cabeçalhos de segurança para o cockpit servido pelo gateway.
- F21.5 chave de auditoria do SOAR no cofre (hoje `ZYLOS_SOAR_AUDIT_KEY` no ambiente).
- F26.1 modelo de ameaças atualizado, F26.2 fuzzing, F26.4 revisão de segurança dirigida,
  F26.6 SBOM e proveniência.
- F27.6 identidade no MCP; F27.22 permissões ACP = aprovação do F15.

## Referências
- [Manifesto, Conceitos #12 e #13](docs/CONCEITOS-DESENVOLVIMENTO-IA.md) · [AGENTS.md](./AGENTS.md) · [ARCHITECTURE.md](./ARCHITECTURE.md)
- [docs/seguranca.md](docs/seguranca.md) · [docs/ADR-014-aprovacao-canonica.md](docs/ADR-014-aprovacao-canonica.md) · [docs/TRACKRECORD.md](docs/TRACKRECORD.md)
