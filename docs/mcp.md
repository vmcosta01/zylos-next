# O zylos como servidor MCP (F27A)

Especificação e guia do servidor MCP do zylos. Tarefas 27.1 a 27.7 de `docs/PLANO-100.md`; o estado de cada uma está em `docs/TRACKRECORD.md`.

O MCP (Model Context Protocol) é o jeito que Claude Code, Claude Desktop, Cursor, VS Code, Codex, Zed e Hermes usam para chamar ferramentas de outros programas. O zylos fala MCP nos dois sentidos:

- **cliente** (já existia): servidores do `~/.zylos/mcp.toml` viram ferramentas `mcp.<servidor>.<ferramenta>` dos bots (`docs/agente.md`);
- **servidor** (este documento): os outros programas usam as ferramentas e os bots do zylos, com a mesma governança de uma execução normal: aprovação humana (F15), egress (F14), livro de evidências (F14.4) e identidade por tenant (F16).

## 1. Requisitos (contrato)

| # | O quê | Como se prova |
|---|---|---|
| R1 | Um núcleo do protocolo sem HTTP (`crates/zylos-mcp-servidor`), usado pelos dois transportes | Os mesmos testes de protocolo passam por stdio e por HTTP |
| R2 | Versão negociada: `2025-11-25`, `2025-06-18`, `2025-03-26` e `2024-11-05`. Pedido de versão desconhecida recebe a mais nova | Teste de compatibilidade com as quatro: `initialize`, `tools/list`, `tools/call`; campos que a versão não conhece somem |
| R3 | `zylos-cli mcp` fala MCP por stdio (stdout só protocolo, log no stderr) | Teste de ponta a ponta com o binário: um cliente MCP em Rust sobe `zylos-cli mcp` e chama ferramenta |
| R4 | Ferramenta que pede aprovação **não é recusada**: abre um pedido na caixa única (F15) e espera a decisão, mandando `notifications/progress` enquanto espera. Prazo `ZYLOS_MCP_PRAZO_APROVACAO` (segundos, padrão 600) | Teste: chamada fica esperando, aprovação pela rota `/api/v1/aprovacoes/:id/decidir` destrava; recusa e prazo vencido devolvem `isError` |
| R5 | Se o cliente declara `elicitation`, a pergunta "aprovar?" também vai para a tela dele e a resposta é registrada no zylos como decisão do pedido (quem decidiu = dono da conexão). Como quem responde é o programa do cliente (que pode estar sob prompt injection), por padrão isso só vale no modo local sem login e sem token pessoal; com login a decisão é sempre da caixa (`ZYLOS_MCP_APROVAR_NO_CLIENTE`) | Teste com cliente que responde a `elicitation/create` |
| R6 | O egress vale igual: segredo do operador num argumento bloqueia; dado pessoal pede aprovação conforme o `[egress]` padrão | Teste: chamada com segredo bloqueada sem abrir pedido |
| R7 | Cada chamada vira entrada no livro de evidências (execução `mcp-<sessão>`, bot `mcp`) | Teste confere a entrada |
| R8 | Bots como ferramentas `bot.<nome>`: entrada `{tarefa, contexto?, arquivos?}`, saída `{resposta, execucao_id, custo}`. A execução é uma execução normal (durável, rastro, aprovações próprias). Nenhum bot por padrão; `[mcp] expor_bots` no `mcp.toml`. `--bot X` escolhe um dos expostos (fora deles, só para quem administra a instalação) | Teste com modelo falso: `bot.calc` responde e a execução aparece em `/execucoes` |
| R9 | Recursos: coleções de documentos (F22), rastros de execução, memória do bot. Prompts: as personas (F9) | Teste: `resources/list`, `resources/read`, `prompts/list`, `prompts/get` |
| R10 | Identidade: com login, toda chamada leva um token. Token pessoal precisa do escopo `mcp:ferramentas` (ferramentas) ou `mcp:bots` (bots); JWT do login vale para tudo que o papel deixa. Leitor não chama nada que escreve | Testes de escopo e papel |
| R11 | OAuth 2.1 para clientes remotos (especificação de autorização do MCP): metadados do recurso protegido (RFC 9728) e do servidor de autorização (RFC 8414), registro dinâmico (RFC 7591), código com PKCE S256 | Teste do fluxo completo: registro → autorização → token → chamada MCP |
| R12 | Perfil Hermes (`?perfil=hermes` ou `zylos-cli mcp --perfil hermes`): skills, memória, aprovação e orquestração do Hermes como ferramentas e recursos MCP reais, pelo mesmo núcleo | Teste do perfil |

**Fora do escopo** (F27): delegar a Claude Code/Codex (27.8 a 27.14), ACP (27.15 a 27.28) e A2A (27.17 a 27.19) ficam em outra frente. Não há fluxo SSE "solto" (`GET /api/v1/mcp` responde 405, o que a especificação permite); notificações `list_changed` não são mandadas. Paginação: a lista vem inteira, sem `nextCursor`. O servidor não pede *sampling* nem *roots* ao cliente e não aceita subscrição de recursos (`resources/subscribe`).

**Estados de erro**: método desconhecido → `-32601`; parâmetro ruim ou ferramenta desconhecida → `-32602`; recurso inexistente → `-32002`; falha da ferramenta, recusa, bloqueio do egress e prazo vencido → resultado com `isError: true` e o motivo em texto (o modelo do cliente lê e se ajusta). Sem identidade → HTTP 401 com `WWW-Authenticate` apontando os metadados do OAuth.

## 2. Como funciona

```
Claude Code ──stdio──▶ zylos-cli mcp ──HTTP (POST /api/v1/mcp, SSE)──▶ gateway ──▶ zylos-mcp-servidor (núcleo)
Cursor/remoto ─────────────────────────HTTP──────────────────────────▶ gateway ──▶        │
zylos-cli mcp --autonomo ──▶ zylos-gateway --mcp-stdio (motor no processo, sem porta) ──▶ │
                                                                                          ▼
                                       ferramentas, bots, caixa de aprovações, egress, livro, documentos
```

- **Núcleo** (`crates/zylos-mcp-servidor`): `initialize` (negociação), `ping`, `tools/*`, `resources/*`, `prompts/*`, `notifications/cancelled`, progresso e pedidos do servidor para o cliente (`elicitation/create`). Não sabe nada de HTTP nem do gateway: quem o usa implementa o trait `Backend`.
- **Gateway** (`apps/zylos-gateway/src/mcp_servidor_api.rs`): implementa o `Backend` com o estado das execuções e expõe `POST/DELETE /api/v1/mcp`. Quando o cliente aceita `text/event-stream`, a resposta de `tools/call` vem em SSE com o progresso e as perguntas antes do resultado; senão, em JSON.
- **CLI** (`zylos-cli mcp`): ponte stdio ↔ HTTP. Acha o gateway por `--gateway`, `ZYLOS_GATEWAY_URL`, `gateway.json` em `ZYLOS_DADOS` ou `~/.zylos` (F20.1) ou `http://127.0.0.1:3000`. Se nenhum responde, sobe um gateway embutido (`zylos-gateway` ao lado do executável ou no `PATH`) numa porta livre, com token de processo, e o encerra ao sair. `--autonomo` roda o motor dentro de um processo só, sem porta HTTP (`zylos-gateway --mcp-stdio`).

### Ferramenta que pede aprovação

1. O egress decide: bloquear (fim, `isError`), exigir aprovação ou liberar.
2. Se a ferramenta pede aprovação por padrão (efeito `escrita_externa` ou `irreversivel`) ou o egress exigiu, abre um pedido na caixa única: bot `mcp`, categoria pelo efeito, resumo com o nome do cliente MCP e os argumentos. Uma regra "sempre permitir" do bot `mcp` (ou `*`) aprova sozinha.
3. Espera: progresso a cada 15 s ("aguardando aprovação do pedido …"), pergunta pelo `elicitation/create` se o cliente suporta e a regra de R5 deixa, até o prazo. Recusa, prazo vencido (o pedido é fechado como recusado, "prazo do MCP venceu") e cancelamento pelo cliente (`notifications/cancelled` ou conexão caída: o pedido é fechado como recusado) não rodam a ferramenta.
4. Roda a ferramenta no espaço `mcp-<sessão>` do tenant e grava a evidência com quem aprovou.

### Bots como ferramentas

`bot.<nome>` começa uma execução normal (`POST /bots/:nome/executar` por dentro) com a identidade do chamador. Progresso a cada mudança de estado. Se a execução para pedindo aprovação, o pedido vai para a caixa como sempre e, com elicitation, também para o cliente; a decisão vale para a execução. `arquivos` aceita nomes de arquivos já enviados por `/api/v1/files` ou `{ "nome": "...", "conteudo": "texto" }` (guardado no `/files` do tenant e anexado). Prazo `ZYLOS_MCP_PRAZO_BOT` (segundos, padrão 1800): depois dele a resposta diz que a execução continua e como acompanhá-la. Cancelar a chamada cancela a execução.

### Recursos e prompts

| URI | O quê |
|---|---|
| `zylos://documentos/<colecao>` | A coleção: documentos e trechos |
| `zylos://documentos/{colecao}/buscar/{consulta}` (modelo) | Busca híbrida na coleção |
| `zylos://execucoes/<id>/rastro` | Spans da execução (as 20 mais recentes aparecem na lista) |
| `zylos://bots/<nome>/memoria` | Memória do bot (`MEMORIA.md` e fatos) |

Prompts: cada persona instalada vira um prompt `persona.<id>` com o argumento opcional `tarefa`.

## 3. Configuração

`~/.zylos/mcp.toml` (o mesmo arquivo dos servidores consumidos):

```toml
[mcp]
expor_bots = ["pesquisador"]     # bots que viram ferramentas (nenhum por padrão)
```

| Variável | Padrão | O quê |
|---|---|---|
| `ZYLOS_MCP_PRAZO_APROVACAO` | `600` | Segundos que uma chamada MCP espera a aprovação |
| `ZYLOS_MCP_PRAZO_BOT` | `1800` | Segundos que `bot.<nome>` espera a execução |
| `ZYLOS_MCP_TOKEN` | — | Token fixo extra exigido em `POST /api/v1/mcp` (compatibilidade) |
| `ZYLOS_MCP_APROVAR_NO_CLIENTE` | `local` | Quando a resposta do cliente (elicitation) aprova: `local` = só no modo local sem login e sem token pessoal; `sim` = também com login, para quem pode aprovar; `nao` = nunca (só a caixa) |
| `ZYLOS_URL_PUBLICA` | — | Endereço de fora do gateway (`https://zylos.exemplo.com`). Com `ZYLOS_AUTH_SECRET`, a trava "só desta máquina" aceita esse `Host`/`Origin`, e é por ele que clientes remotos chegam ao OAuth e ao MCP. Sem login, nada de fora entra |

## 4. Configurar os clientes

Todos usam o mesmo comando. Com login no gateway, crie um token pessoal com os escopos do MCP e passe em `ZYLOS_TOKEN` (ou `zylos-cli login` uma vez):

```bash
curl -X POST http://127.0.0.1:3000/api/v1/tokens -H "Authorization: Bearer $JWT" \
  -d '{"nome": "claude-code", "escopos": ["mcp:ferramentas", "mcp:bots"]}'
```

**Atalho** (F57.1): `zylos-cli mcp inscrever <claude-code|claude-desktop|cursor|vscode|zed> [--bot X]` põe a entrada abaixo no arquivo do programa sem estragá-lo (grava de uma vez, guarda o original em `<arquivo>.zylos-<carimbo>.bak`, mantém comentários, BOM e CRLF e volta ao original se o resultado não conferir). `--desfazer` tira só a entrada do zylos; `--arquivo` aponta outro arquivo. O comando gravado é o caminho completo do `zylos-cli` em uso. O Codex (TOML) fica à mão.

**Claude Code**

```bash
claude mcp add zylos -- zylos-cli mcp
claude mcp add zylos-pesquisa -- zylos-cli mcp --bot pesquisador      # só um bot
claude mcp add --transport http zylos http://127.0.0.1:3000/api/v1/mcp   # direto no HTTP
```

**Claude Desktop** (`claude_desktop_config.json`), **Cursor** (`~/.cursor/mcp.json`) e **Windsurf**:

```json
{ "mcpServers": { "zylos": { "command": "zylos-cli", "args": ["mcp"], "env": { "ZYLOS_TOKEN": "zyl_pat_..." } } } }
```

**VS Code** (`.vscode/mcp.json`):

```json
{ "servers": { "zylos": { "type": "stdio", "command": "zylos-cli", "args": ["mcp"] } } }
```

**Codex CLI** (`~/.codex/config.toml`):

```toml
[mcp_servers.zylos]
command = "zylos-cli"
args = ["mcp"]
```

**Zed** (`settings.json`):

```json
{ "context_servers": { "zylos": { "command": { "path": "zylos-cli", "args": ["mcp"] } } } }
```

**Hermes**: `zylos-cli mcp --perfil hermes` ou `http://127.0.0.1:3000/api/v1/mcp?perfil=hermes`.

Opções de `zylos-cli mcp`: `--bot X` (só o bot X), `--ferramentas a,b` (só estas; aceita `prefixo.*`), `--perfil hermes`, `--gateway URL` (ou `--gateway-url`), `--token T`, `--autonomo`.

## 5. Identidade e OAuth

- Sem `ZYLOS_AUTH_SECRET` (modo local): quem chega por 127.0.0.1 é o dono local; o HTTP de fora é recusado pelo gateway como sempre.
- Clientes remotos: precisam de login (`ZYLOS_AUTH_SECRET`) e de `ZYLOS_URL_PUBLICA` com o endereço pelo qual chegam (atrás de um proxy HTTPS). Outro `Host` continua recusado (proteção contra DNS rebinding).
- Com login: `Authorization: Bearer` com JWT ou token pessoal. Escopos de token pessoal: `ler`, `escrever`, `mcp:ferramentas`, `mcp:bots`. `mcp:ferramentas` libera as ferramentas, recursos e prompts; `mcp:bots` libera os `bot.*`; `escrever` vale pelos dois. Um token só com escopos `mcp:*` só serve para `/api/v1/mcp` (403 nas outras rotas). O perfil Hermes exige papel admin.
- OAuth 2.1 (clientes remotos que seguem a especificação de autorização do MCP):
  - `GET /.well-known/oauth-protected-resource` e `/.well-known/oauth-protected-resource/api/v1/mcp` (RFC 9728);
  - `GET /.well-known/oauth-authorization-server` (RFC 8414);
  - `POST /oauth/registrar` (registro dinâmico, RFC 7591; só `redirect_uri` em `https` ou em `http://127.0.0.1`/`localhost`);
  - `GET/POST /oauth/autorizar` (página de consentimento do zylos: com login, a pessoa cola um token do zylos que já tem, JWT ou token pessoal com `escrever`; no modo local, só quem está na própria máquina aperta "Permitir". Código com PKCE `S256` obrigatório, vale 60 s, uso único);
  - `POST /oauth/token` (`authorization_code` e `refresh_token`). O token de acesso é um token pessoal `mcp:ferramentas mcp:bots` da pessoa que entrou, válido por 30 dias, revogável em `/api/v1/tokens`. O `refresh_token` vale 90 dias e gira a cada uso; se o token de acesso foi revogado, a renovação é recusada (o cliente autoriza de novo). No máximo 500 clientes registrados: um registro novo só tira um cliente sem renovação viva.
- No máximo 32 sessões MCP abertas por pessoa (a mais parada sai). Recursos e prompts pedem `mcp:ferramentas`; a memória de um bot só aparece para quem pode chamar o bot (ou administra a instalação). As chamadas diretas a `memoria.*` usam uma memória do MCP por tenant.
- A resposta 401 traz `WWW-Authenticate: Bearer resource_metadata="<url>"`.

## 6. Diagnóstico

Ver `runbooks/rb-zylos-servidor-mcp.md`.

Quando o zylos não consegue subir com `--mcp-stdio` (configuração inválida, banco travado por
outro processo, pasta de dados sem permissão), o servidor MCP sobe assim mesmo (F61.16): o
`initialize` responde normalmente, `tools/list` mostra só `zylos.estado`, e qualquer chamada
devolve `isError` com o motivo e o que fazer, em vez de a conexão cair sem explicação. Depois
de corrigir, reinicie o servidor no cliente.
