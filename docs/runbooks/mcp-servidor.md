# Runbook: servidor MCP do zylos

**Versão:** 1.0
**Data:** 1 de dezembro de 2026
**Gatilho:** um cliente MCP (Claude Code, Codex, Cursor, VS Code, Zed, Hermes) não conecta, não vê ferramentas ou bots, ou uma chamada fica parada ou é recusada
**Spec e guia:** [`docs/mcp.md`](../mcp.md)

---

## 1. Como as peças se ligam

```
cliente MCP ──stdio──> zylos-cli mcp ──HTTP──> gateway /api/v1/mcp ──> ferramentas, bots, caixa de aprovações, livro
cliente MCP ──────────────HTTP──────────────> gateway /api/v1/mcp
cliente MCP ──stdio──> zylos-cli mcp --autonomo ──> zylos-gateway --mcp-stdio (sem porta)
```

- `zylos-cli mcp` acha o gateway nesta ordem: `--gateway`/`ZYLOS_GATEWAY_URL`, o `~/.zylos/gateway.json` anunciado pelo gateway, e por fim **sobe um gateway embutido** (porta livre, pasta `~/.zylos/gateway-embutido`).
- O gateway embutido recebe `ZYLOS_SAIR_COM_ENTRADA=1` e sai quando a CLI some (o cano da entrada fecha), mesmo que o cliente mate a CLI com sinal.
- No stdio, a saída padrão é só do protocolo. Todo log vai para o stderr. Se o cliente reclamar de "JSON inválido", alguém está escrevendo no stdout.

## 2. Diagnóstico rápido (primeiros 60 segundos)

```bash
# 1. O gateway está de pé?
curl -s http://127.0.0.1:3000/api/v1/health

# 2. O servidor MCP responde? (mostra a versão negociada e o id da sessão)
curl -si http://127.0.0.1:3000/api/v1/mcp -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"teste","version":"1"}}}'

# 3. Pelo stdio, do jeito que o cliente chama
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' | zylos-cli mcp 2>/dev/null

# 4. O cliente vê o servidor?
claude mcp list
```

## 3. Sintomas e o que fazer

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| `nenhum gateway respondeu e não achei o zylos-gateway` | CLI sem gateway rodando e sem o binário por perto | Suba o gateway, ou ponha `zylos-gateway` ao lado da CLI / no PATH / em `ZYLOS_GATEWAY_BIN` |
| `o gateway embutido não respondeu em 60 s` | Gateway embutido não subiu | Veja o stderr do cliente (o log do gateway embutido vai para lá); confira espaço em disco e `~/.zylos/gateway-embutido` |
| HTTP 401 com `WWW-Authenticate: Bearer resource_metadata=...` | Gateway com `ZYLOS_AUTH_SECRET` e cliente sem token | Use `zylos-cli login` (a CLI manda o token) ou deixe o cliente fazer o OAuth (`/.well-known/oauth-protected-resource`) |
| HTTP 403 `este token pessoal não tem escopo mcp:ferramentas nem mcp:bots` | Token só com `ler` | Crie um token com `mcp:ferramentas` e/ou `mcp:bots` (ou `escrever`) |
| HTTP 403 `este token pessoal só serve ao servidor MCP` | Token do OAuth (só `mcp:*`) usado em outra rota | É o esperado. Para a API, use um token com `ler`/`escrever` |
| HTTP 403 `o perfil Hermes é de quem administra a instalação` | `?perfil=hermes` sem papel admin | Use uma conta admin do tenant da instalação (`ZYLOS_TENANT_INSTALACAO`) |
| HTTP 404 na sessão | Sessão expirou (6 h parada), o gateway reiniciou ou é de outra pessoa | O cliente deve mandar `initialize` de novo; reconectar resolve |
| `tools/list` sem nenhum `bot.*` | Nenhum bot exposto (padrão) ou token sem `mcp:bots` | `[mcp] expor_bots = ["nome"]` no `~/.zylos/mcp.toml` (ou `ZYLOS_MCP_FILE`), ou `zylos-cli mcp --bot nome`. Bot que não existe é ignorado; `mcp.toml` com erro expõe nenhum (aviso no log) |
| Chamada parada com "aguardando aprovação do pedido ..." | Ferramenta que pede aprovação esperando a caixa | Aprove no cockpit (Caixa de aprovações), no desktop, no Telegram ou `POST /api/v1/aprovacoes/<id>/decidir`. Regra "sempre permitir" na caixa evita pedir de novo |
| `ninguém aprovou X em N s; nada foi feito` | Prazo `ZYLOS_MCP_PRAZO_APROVACAO` (padrão 600 s) venceu | O pedido some da fila como recusado. Aumente o prazo ou aprove mais rápido |
| `X foi recusada no zylos` | Alguém negou, ou o egress bloqueou (segredo, destino fora da lista) | Veja o motivo no texto e o registro no livro de evidências (`mcp-<sessão>`) |
| `ferramenta desconhecida` | Nome fora do filtro `--ferramentas`, ferramenta interna (`humano.perguntar`), integração de outro tenant | Confira o filtro; `prefixo.*` aceita grupos |
| Bot demora e volta com estado `parada` | Prazo `ZYLOS_MCP_PRAZO_BOT` (1800 s) ou bot esperando resposta sem elicitation | Responda à pergunta do bot pelo cockpit, ou use um cliente com elicitation |
| `--autonomo`: ferramenta que pede aprovação sempre vence o prazo | Sem porta HTTP, ninguém alcança a caixa | Use um cliente com elicitation, uma regra "sempre permitir", ou o modo normal (com gateway) |

## 4. Onde olhar

- **Aprovações:** `GET /api/v1/aprovacoes` (bot `mcp`, resumo com o nome do cliente MCP).
- **Evidência:** livro de evidências, tag `mcp-<id da sessão>` para ferramentas; as execuções de bots têm a evidência normal da execução (`execucao_id` volta no resultado).
- **Rastro de um bot chamado pelo MCP:** recurso `zylos://execucoes/<execucao_id>/rastro` ou a aba Execuções do cockpit.
- **Clientes OAuth registrados e renovações:** `~/.zylos/oauth-mcp.json` (ou `ZYLOS_OAUTH_MCP_FILE`); só hashes dos refresh tokens. Os tokens de acesso aparecem em `GET /api/v1/tokens` com o nome `oauth: <cliente>` e podem ser revogados ali.

## 5. Recuperação

1. Cliente stdio travado: feche o cliente. Quando a entrada fecha, a CLI apaga a sessão no gateway e as chamadas em curso são canceladas. Os pedidos de aprovação abertos viram "cancelado pelo cliente MCP".
2. Token vazado: `DELETE /api/v1/tokens/<id>` revoga na hora. Para derrubar um cliente OAuth inteiro, apague a entrada dele em `oauth-mcp.json` com o gateway parado.
3. Depois de mudar `mcp.toml`, não precisa reiniciar: a lista de bots é lida a cada `tools/list`.

## 6. Validação

```bash
cargo test -p zylos-mcp-servidor
cargo test -p zylos-gateway --test mcp_servidor --test mcp_prazo --test mcp_stdio_binario --test oauth_mcp
cargo test -p zylos-cli mcp
```
