# POP — adicionar servidor MCP de terceiro (Procedimento Operacional Padrão)
**Versão:** 1.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-mcp-cliente.md / **Público:** a pessoa dona do sistema e o agente / **Tempo estimado:** depende do tamanho do caso

## 1. Objetivo
Adicionar um servidor MCP de terceiro ao zylos, para que as ferramentas dele apareçam como `mcp.<servidor>.<ferramenta>` e possam ser usadas pelos bots.

## 2. Pré-condições
- [ ] O gateway está rodando.
- [ ] Você sabe o nome do servidor, que será usado em `mcp.<servidor>.<ferramenta>`.
- [ ] Você sabe como o servidor é chamado: um comando local, com argumentos, ou uma URL HTTP.
- [ ] Se o servidor é HTTP e pede login, você sabe o nome dele no `mcp.toml` para fazer o login depois.

## 3. Procedimento
1. Escolha o nome do servidor. Use um nome curto, sem espaços. Se o servidor não conectar, ele aparece com a falha em `GET /api/v1/mcp/servidores` e não derruba os outros.
O que deve aparecer: o nome escolhido é o mesmo que você vai usar em `mcp.<servidor>.<ferramenta>`.
Se não aparecer: confira se o nome não tem espaços e se você não trocou o nome com o comando ou com a URL.
2. Acrescente o servidor ao `mcp.toml`. Para um servidor local, use `comando` e `args`. Para um servidor remoto, use `url`. Se o servidor pede uma chave, coloque-a em `cabecalhos`. Se você quer um efeito padrão para as ferramentas dele, use `efeito`; se quer um efeito por ferramenta, use `efeitos` com o nome original da ferramenta.
O que deve aparecer: o bloco `[[servidor]]` com `nome`, e `comando` com `args` ou `url`.
Se não aparecer: confira se o arquivo é o `mcp.toml` do zylos e se o bloco começa com `[[servidor]]`.
3. Se o servidor pede login, faça o login com `zylos-cli mcp login <NOME>`. Use o nome do servidor no `mcp.toml`. O comando abre o navegador e espera a volta no próprio computador.
O que deve aparecer: o navegador abre e a volta é recebida no próprio computador.
Se não aparecer: confira se o nome é o mesmo do `mcp.toml` e se o servidor responde 401 pedindo login.
4. Confira a lista de servidores com `zylos-cli mcp listar`. O comando mostra os servidores do `mcp.toml` e se há login guardado.
O que deve aparecer: o servidor novo na lista, com login guardado se ele usa login.
Se não aparecer: confira se o `mcp.toml` foi salvo e se o servidor conecta. Se o servidor não conecta, ele aparece com a falha em `GET /api/v1/mcp/servidores`.
5. Se o servidor usa login e você quer esquecer o login, use `zylos-cli mcp logout <NOME>`.
O que deve aparecer: o login do servidor é esquecido.
Se não aparecer: confira se o nome é o mesmo do `mcp.toml`.

## 4. Validação
- O servidor aparece em `zylos-cli mcp listar`.
- Se ele usa login, o login aparece como guardado.
- As ferramentas dele aparecem como `mcp.<servidor>.<ferramenta>`.

## 5. Como voltar atrás
- Para tirar o servidor, apague o bloco `[[servidor]]` dele do `mcp.toml`.
- Para esquecer o login, use `zylos-cli mcp logout <NOME>`.

## 6. Quando parar e pedir ajuda
- O servidor não aparece em `zylos-cli mcp listar`.
- O servidor aparece com falha em `GET /api/v1/mcp/servidores`.
- O login não abre o navegador nem recebe a volta.
- Você não sabe se o servidor é local ou remoto.

## 7. Itens cobertos
- 37.16: Cliente MCP: responde a pedidos do servidor (ping, roots, elicitation recusada), tarefas longas com progresso (até 30 min), aviso de lista mudada, `mcp.chamar` (inclusive ferramentas novas sem reconectar), `mcp.recursos` e `mcp.prompts`; parte 2: pedidos do servidor também no HTTP (SSE lido evento a evento) e prompts como comandos com barra (`/mcp__servidor__prompt`, `GET /api/v1/mcp/prompts`). parte 3 (#164) (cortado)
- 55.1: Testar o login OAuth do zylos (`zylos-cli mcp login`) contra o Gmail MCP oficial
- 55.2: Presets de configuração em `mcp.toml` para Gmail, Agenda, Drive, Docs, Planilha…
- 47.6: MCP: usar as skills que um servidor MCP oferece (`servidor:skill`, com cache) e…

Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

## Ver também

- [Runbook: usar servidores MCP de terceiros (zylos)](../runbooks/rb-zylos-mcp-cliente.md)
