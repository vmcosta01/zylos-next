# Segurança Camada Zero — Zylos-Next

Atualizado em 2026-12-24 (F26.1) · base master 06304b3d. Conferidos de novo no código: §2 (vetores),
§3.0, §5, §6, §8 a §10. O restante é a leitura de 2026-12-01 (82a7f56).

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
| Com login (um ou vários tenants) | `ZYLOS_AUTH_SECRET` ≥ 32 bytes; JWT emitido com `ZYLOS_AUTH_BOOTSTRAP_TOKEN` | Toda rota `/api/v1` exige JWT ou token pessoal `zyl_pat_...`, menos health e `/auth/login`/`/auth/refresh`. A identidade vem do token (`tenant`, dono `tenant:sub`, papéis). O isolamento por tenant é feito handler a handler e **não está garantido** (o que foi conferido está em §3.0). Quem administra a instalação é papel amplo do tenant `local` ou de `ZYLOS_TENANT_INSTALACAO` |
| Desktop (gateway embutido) | `ZYLOS_TOKEN_PROCESSO` gerado a cada partida | Além do acima, todo pedido (menos a saúde) precisa do token do processo, que só o app e o cockpit dele conhecem |

## 2. Threat Model

### Assets críticos
| Asset | Sensibilidade | Proteção no código hoje |
|---|---|---|
| Chaves de provedor e segredos do operador | Crítica | Desktop: cofre do sistema (Credential Manager / Keychain / Secret Service, crate `keyring`), só nomes em `desktop.json`; gateway: `.env`/ambiente; egress varre argumentos atrás delas |
| Chave de assinatura do livro | Crítica | `zylos-vault` (AES-256-GCM, Argon2id), item `livro.chave_assinatura`; senha em `ZYLOS_COFRE_SENHA` ou gerada em `~/.zylos/cofre.senha` (0600 no Unix) |
| Livro de evidências | Alta | Entradas Ed25519 encadeadas por hash, raiz Merkle, SQLite persistente; verificação por terceiro com `zylos-verificar` |
| Decisões de aprovação | Alta | Só `admin` do mesmo tenant (com segredo) ou loopback (sem segredo); autoria sobrescrita pelo `sub` do token; registradas na auditoria de acesso |
| Tela, mouse e teclado do usuário | Crítica | Controle do computador pelo agente: desligado de fábrica, aprovação por padrão, regras por bot, `Esc` global (§5). Computer-view do cockpit: sessão só do tenant que a criou; a tela desta máquina, só de quem administra a instalação (§3.0) |
| Execuções, threads, fluxos, documentos e demais dados dos bots | Alta | SQLite com colunas `tenant`/`dono`, conferidas handler a handler; espaços de trabalho por tenant (F16, no master desde o #80). Isolamento **não garantido** até a auditoria da F16 (§3.0) |
| Eventos do barramento (aprovações, estados de bot, alertas do Sentinela) | Alta | O barramento é da instalação inteira e não tem tenant: `/api/v1/events` e `/api/v1/ws` só atendem quem administra a instalação (§3.0) |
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
5. **SSRF pelas ferramentas web/navegador** — `endereco_proibido` (`zylos-ferramentas/src/web.rs`)
   confere cada endereço depois de resolver o nome, e de novo a cada redirecionamento. Recusa, em
   IPv4: redes privadas, loopback, link-local (inclui `169.254.169.254`), não especificado,
   broadcast, documentação, multicast, `0.0.0.0/8`, `100.64.0.0/10`, `192.0.0.0/24`,
   `198.18.0.0/15` e `240.0.0.0/4`. Em IPv6: loopback, não especificado, multicast, `fc00::/7`,
   `fe80::/10`, `fec0::/10`, `2001:db8::/32` e `fd00:ec2::254`; IPv4 embutido em IPv6 passa pela
   regra do IPv4. Com agentes remotos (A2A) e nós da federação, que podem estar na rede local, só
   link-local e metadados de nuvem são recusados. O navegador tem um limite: ver §10.
6. **Cadeia de suprimentos** — `cargo deny` bloqueante no CI (13.9 ✅). Exceções em `deny.toml`
   com motivo: RUSTSEC-2026-0543 (rever no F24), RUSTSEC-2026-0620 (não se aplica em stable). A RUSTSEC-2026-0459
   (SQLite < 3.54) saiu na 13.11: `sqlx` 0.9.1 e `rusqlite` 0.43 embutem o SQLite 3.54.
7. **Token vazando em log** — a camada de log não grava a query string (onde vai o
   `?access_token=`); há teste para isso em `apps/zylos-gateway/src/lib.rs`.
8. **Execução de comandos no desktop pelo webview** — CSP real (`tauri.conf.json`:
   `default-src 'self'`, `frame-src 'none'`, `object-src 'none'`, `form-action 'none'`) e
   capabilities mínimas (19.D1, 19.D2 ✅).

9. **Conector MCP malicioso** — antes de confiar, `zylos-cli mcp verificar <nome>` lista as
   ferramentas e aponta nome repetido, descrição que tenta dar ordens ao modelo e esquema inválido.
   Não usa nenhuma ferramenta do conector (só chama um nome que não existe, para ver se ele avisa o
   erro), mas um conector local é um programa e começa a rodar para ser inspecionado (F39.97).
10. **Login MCP iniciado por outra pessoa** — a volta do navegador pede um código de 6 caracteres
    que só aparece no terminal de quem começou, com 5 tentativas (F39.60).
11. **Webhook que se passa por canal nativo** — mensagens de `/canais/webhook` têm chave de
    conversa própria e um corpo que diz `telegram`, `discord` ou `whatsapp` vira
    `webhook:<canal>`, sem herdar o vínculo de ninguém (F34.15).
12. **Aprovação que vale demais** — "aprovar nesta execução" cobre a mesma ferramenta e categoria,
    na mesma conversa, por até 8 horas, só na memória. Ação de risco alto ou irreversível, gasto e
    pedido com várias chamadas sempre perguntam de novo; recusar desfaz (F34.15).

## 3. Regras de Acesso (RBAC)

Estado do código no `master` 82a7f56 (F16 no master desde o #80). A F16 tem as 9 tarefas ✅ e os
3 aceites marcados no TRACKRECORD, mas **não está concluída**: falta a dupla auditoria de fase
(`evals/audits/f16-audit.md` e `f16-audit-v2.md`).

### 3.0 Isolamento por tenant: o que vale e o que não vale

**O isolamento por tenant é feito handler a handler; NÃO está garantido até a
`evals/audits/f16-audit.md` e a `f16-audit-v2.md` saírem APPROVED.** Não existe uma camada única
que filtre por tenant: cada handler recebe a `Identidade` e decide. Cada rodada de auditoria
destes documentos achou um ponto de entrada novo, então a lista abaixo pode estar incompleta.

As três exceções anotadas em 82a7f56 foram fechadas (conferido em 06304b3d):

1. **Computer-view, REST e WebSocket.** Os handlers de `computer_view_api.rs` e o WebSocket de
   `webrtc_relay.rs` conferem o tenant da sessão (`sessao_do_tenant`); outro tenant recebe 404.
   Criar sessão pede papel que executa, e a sessão que mostra a tela desta máquina é só de quem
   administra a instalação.
2. **Barramento `/api/v1/events` e `/api/v1/ws`.** Continua sem tenant, porque é da instalação
   inteira, mas só quem administra a instalação assina (`rotas_do_barramento` em `lib.rs`; teste
   `tests/barramento_da_instalacao.rs`).
3. **Relay do computer-view.** O canal só nasce para sessão que existe e é do tenant de quem pede.
   Cada tenant tem teto de sessões abertas (`ZYLOS_COMPUTER_VIEW_SESSOES_POR_TENANT`, padrão 8),
   abaixo do teto geral de 64.

O `apps/zylos-daemon` não tem mais `POST /soar/events`: a rota responde 404.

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
de `grep IdentidadeAdmin apps/zylos-gateway/src`.
O computer-view não usa esse extrator, mas faz a mesma conferência ao abrir a tela desta máquina.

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
| Assumir/liberar controle de computador remoto (`POST`/`DELETE /computer-view/sessions/:id/control`) | ✅ | ❌ 403 | ✅ | ❌ 503 | ❌ 404 |
| Listar e ver sessões de `/computer-view/sessions` | ✅ | ✅ | ✅ | ✅ [^1] | ❌ 404 / fora da lista |
| Criar e encerrar sessão de `/computer-view/sessions` (a tela desta máquina: só quem administra a instalação) | ✅ | ❌ 403 | ✅ | ✅ [^1] | ❌ 404 |
| Assistir à tela de uma sessão pelo WebSocket `/ws/computer-view/:session_id` (`webrtc_relay.rs`; token em `?access_token=`) | ✅ | ✅ | ✅ | ✅ [^1] | ❌ 404 |
| Receber o barramento de eventos (`GET /api/v1/events` SSE, `/api/v1/ws`) | ✅ se administra a instalação | ❌ 403 | ✅ | ✅ [^1] | ❌ 403 |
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
  garantido até a `f16-audit.md` e a `-v2` APPROVED (§3.0).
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
  `.route(...)` não pedir `Identidade` e não estiver em `tests/rotas_sem_identidade.txt`, com o
  motivo ao lado. Limite: ele confere que o handler **pede** a `Identidade`, não que a **usa**;
  sozinho, não prova isolamento.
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
vault externo (HashiCorp/AWS) e KMS, rotação automática de 90 dias, `trivy` no CI (o `gitleaks`
roda em `segredos.yml`), criptografia SQLite com SEE, endpoint `/api/v1/gdpr/delete-user`, rate limit por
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
- **Tela do PC no celular (F95, `celular/tela.rs`):** nasce proibida para cada aparelho e só o dono
  libera, no PC, `ver` ou `mexer`. O app pede o PIN ou a digital a cada abertura; há uma sessão por
  vez, com prazo (15 minutos, até 30), barra no PC com botão Parar, e o mouse do dono tira a mão do
  celular. O log guarda quem, quando e o motivo do fim; nunca o texto nem as teclas.
- **Arquivos e texto do PC no celular (F95, `celular/pasta.rs` e `celular/arquivos.rs`):** só leitura, só
  da pasta que o dono escolheu no PC, e só para aparelho liberado para a tela. O caminho aceita apenas
  nomes comuns, e o resultado, com os atalhos resolvidos, precisa estar dentro da pasta. Pasta que contém
  os dados do zylos é recusada. Cada download gasta um PIN ou uma digital. O texto copiado exige a sessão
  aberta no modo `mexer`. O log guarda o aparelho e o tamanho, nunca o nome nem o conteúdo.
- **Entrada remota pelo cockpit (`webrtc_relay`/`remote_input`):** só com a variável de entrada
  ligada **e** a captura local ligada (o injetor vai no gateway desde a F95; antes era uma feature à
  parte); fora disso continua desligada e o log diz por quê. Logout ou token vencido derruba a entrada de uma
  conexão aberta. Servidores VNC só os de `ZYLOS_VNC_ALLOW_HOSTS` (vazia = nenhum).

## 6. Pipeline de entrega
- CI: `fmt`, `clippy -D warnings`, testes Linux e Windows, Docker real, caos com `kill -9`,
  `cargo deny`, E2E do desktop instalado, detector de simulação (`examples/tests/regras.rs`).
- Release por tag com `SHA256SUMS.txt`; atualizador do desktop assinado (chave pública em
  `tauri.conf.json`; a chave privada ainda precisa virar segredo do repositório).
- Cada release leva a lista de componentes de cada programa (SBOM CycloneDX, `*.cdx.json`) e uma
  prova de origem assinada pelo GitHub; conferir com
  `gh attestation verify ARQUIVO --repo vmcosta01/zylos-next` (F26.6; vale a partir da próxima tag).
- O CI noturno roda 6 alvos de fuzz (`fuzz/`): argumentos de ferramenta, condições do SOAR, links
  `zylos://`, egress, importação do Langflow e rastreador (F26.2).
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
   gateway (`backup_gateway.rs`, 19.E2). Backup e restauração: `zylos-gateway dados backup` e
   `dados restaurar` (F18.4 ✅).
4. **Evidência:** exportar e verificar o livro (`/evidence/exportar`, `/evidence/verificar`,
   `zylos-cli evidencias`, `zylos-verificar`) e ler a auditoria de acesso (`GET /auditoria`).
5. **Lições:** registradas em `DECISIONS.md` e no log do TRACKRECORD.

## 8. Planejado (não pronto)
- F16 está no master desde o #80, mas **não concluída**: falta a dupla auditoria de fase
  (`evals/audits/f16-audit.md` e `f16-audit-v2.md`). Pontos que a auditoria deve olhar (achados
  nesta leitura, §3): (1) a **classe** "isolamento feito handler a handler": conferir que cada
  handler **usa** a identidade, não só que a pede (§3.4); (2) papéis `operador`/`aprovador` sem
  caminho de emissão e `editor` caindo em `leitor`; (3) token pessoal criado no modo local
  (`dono_tenant`) que continua válido depois de ligar `ZYLOS_AUTH_SECRET` ([^2]); (4) convivência
  do `local_guard` com o modo servidor.
- 15.8 aprovação fora do cockpit; 14.8 conferência visual do painel do livro.
- F18.6 cabeçalhos de segurança para o cockpit servido pelo gateway.
- F21.5 chave de auditoria do SOAR no cofre (hoje `ZYLOS_SOAR_AUDIT_KEY` no ambiente).
- F27.6 identidade no MCP; F27.22 permissões ACP = aprovação do F15.

## 9. Aplicativo de mesa e sandbox

- **Comandos que a tela pode chamar:** cada janela tem a sua lista em
  `apps/zylos-desktop/src-tauri/capabilities/`. A principal só chama os comandos do cockpit; a de
  pergunta rápida, quatro; a de artefato instalado como app, quatro, sem cofre, pastas nem
  configuração. Nenhuma tem acesso direto a arquivos, terminal ou abertura de programas.
- **Links `zylos://`:** só destinos conhecidos são aceitos (`deep_link.rs`); o recusado não vai para
  o registro.
- **Registro do app:** segredos conhecidos e formatos de chave são trocados antes de aparecer na
  tela ou no diagnóstico (`logs.rs`).
- **API de sandbox** (`/api/v1/sandboxes`): cada sandbox é do tenant de quem criou (outro recebe
  404), criar e rodar pede papel que executa, há cota por tenant, e `ZYLOS_SANDBOX_API=0` desliga.

## 10. Limites conhecidos

- O navegador confere só o endereço final da página. Um redirecionamento ou um pedido feito pela
  própria página pode alcançar um endereço interno antes da conferência.
- O `local_guard` aceita qualquer porta de `localhost`: outro programa web desta máquina passa por
  ele. No app de mesa, o token do processo ainda barra.
- O login do gateway só aceita JWT com segredo (HS256/384/512); não há login por provedor externo
  (JWKS).

## Referências
- [Manifesto, Conceitos #12 e #13](docs/CONCEITOS-DESENVOLVIMENTO-IA.md) · [AGENTS.md](./AGENTS.md) · [ARCHITECTURE.md](./ARCHITECTURE.md)
- [docs/seguranca.md](docs/seguranca.md) · [docs/ADR-014-aprovacao-canonica.md](docs/ADR-014-aprovacao-canonica.md) · [docs/TRACKRECORD.md](docs/TRACKRECORD.md)
