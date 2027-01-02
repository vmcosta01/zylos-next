# POP — Conectar um Cliente MCP ao zylos (Procedimento Operacional Padrão)

**Versão:** 1.0
**Data:** 2026-12-01
**Runbook Relacionado:** [`runbooks/rb-zylos-servidor-mcp.md`](../runbooks/rb-zylos-servidor-mcp.md)
**Guia dos clientes:** [`docs/mcp.md`](../docs/mcp.md) §4
**SOAR:** nenhum
**Plano/Status:** [PLANO-100 §F27](../docs/PLANO-100.md) · [TRACKRECORD 27.1 a 27.7](../docs/TRACKRECORD.md)
**Público:** quem usa Claude Code, Codex, Cursor, VS Code, Zed ou Hermes no mesmo computador do zylos (ou contra um gateway com login)
**Tempo Estimado:** 5 minutos

---

## 1. Objetivo

Deixar um cliente MCP usando as ferramentas e os bots do zylos, com as aprovações caindo na caixa única e a evidência no livro.

## 2. Pré-Condições

- `zylos-cli` e `zylos-gateway` instalados (o desktop instala os dois) e no PATH, ou o caminho completo à mão.
- Saber se o gateway tem login (`ZYLOS_AUTH_SECRET`). Com login: um token do zylos (`zylos-cli login`) ou o OAuth do cliente.
- Saber quais bots expor. **Regra:** nenhum bot é exposto por padrão; exponha só os que a pessoa do cliente pode usar.

## 3. Procedimento

### Passo 1: Estado antes (1 min)

```bash
curl -s http://127.0.0.1:3000/api/v1/health     # gateway local de pé? (sem gateway a CLI sobe um embutido)
cat ~/.zylos/mcp.toml 2>/dev/null                # bots já expostos
```

### Passo 2: Escolher os bots (1 min, opcional)

Acrescente ao `~/.zylos/mcp.toml` (o arquivo também guarda os servidores MCP que o zylos usa; não apague o resto):

```toml
[mcp]
expor_bots = ["pesquisador"]
```

Não precisa reiniciar nada: a lista é lida a cada `tools/list`.

### Passo 3: Registrar o zylos no cliente (1 min)

```bash
claude mcp add zylos -- zylos-cli mcp                       # Claude Code (stdio)
claude mcp add zylos -- zylos-cli mcp --bot pesquisador     # só um bot
codex mcp add zylos -- zylos-cli mcp                        # Codex
```

Para Claude Desktop, Cursor, VS Code, Zed e Hermes, use os blocos prontos de [`docs/mcp.md`](../docs/mcp.md) §4. Para um cliente remoto por HTTP, aponte para `https://<gateway>/api/v1/mcp` e deixe o cliente fazer o OAuth.

### Passo 4: Conferir a conexão (1 min)

```bash
claude mcp list
```

**Output esperado:** `zylos: zylos-cli mcp - √ Connected`.
**Se aparecer "Failed to connect":** rode o comando do cliente à mão (`zylos-cli mcp`, digite nada e feche com Ctrl+D) e leia o erro no terminal; tabela de sintomas no runbook §3.4.

### Passo 5: Primeira chamada com aprovação (1 min)

Peça ao cliente algo que use uma ferramenta que sai da máquina (por exemplo, mandar uma mensagem). A chamada fica "aguardando aprovação"; aprove na Caixa de aprovações do cockpit, no desktop ou por `POST /api/v1/aprovacoes/<id>/decidir`.

## 4. Validação Pós-Execução

- [ ] `claude mcp list` (ou o equivalente do cliente) mostra o zylos conectado
- [ ] `tools/list` mostra os `bot.*` esperados e nenhum outro
- [ ] Uma chamada que pede aprovação apareceu na caixa com o nome do cliente no resumo e terminou depois da decisão
- [ ] O livro de evidências tem a entrada da chamada (tag `mcp-<sessão>`)

## 5. Rollback

1. Tirar do cliente: `claude mcp remove zylos` (ou apagar o bloco `zylos` da configuração do cliente).
2. Tirar os bots: apagar a seção `[mcp]` do `~/.zylos/mcp.toml`.
3. Com OAuth: revogar o token `oauth: <cliente>` em `GET/DELETE /api/v1/tokens` (cockpit, aba **Tokens e cofre**).
4. Nada mais muda no zylos: não há migração nem estado a desfazer.

## 6. Quando NÃO Usar Este POP

- Para o zylos **usar** um servidor MCP de fora: é `[[servidor]]` no mesmo `mcp.toml`, ver [`docs/agente.md`](../docs/agente.md).
- Para expor o perfil Hermes: exige conta admin; ver runbook §1.
- Para Claude Code ou Codex como **agentes** chamados pelos bots do zylos: F27B, outro procedimento.

## Ver também


