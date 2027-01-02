# RB-zylos-servidor-mcp: o zylos como servidor MCP (F27A)

**Versão:** 1.0
**Data:** 2026-12-01
**Fase:** F27A — Servidor MCP completo (27.1 a 27.7)
**Componentes:** `crates/zylos-mcp-servidor` (protocolo, sem HTTP), `apps/zylos-gateway` (`mcp_servidor_api.rs`, `oauth_mcp.rs`, `api_auth.rs`, `caixa_aprovacoes.rs`, `tokens_pessoais.rs`, `main.rs --mcp-stdio`), `apps/zylos-cli` (`mcp.rs`, comando `zylos-cli mcp`), `crates/zylos-ferramentas/src/mcp.rs` (`[mcp] expor_bots`)
**Spec e guia dos clientes:** [`docs/mcp.md`](../docs/mcp.md)
**POP Relacionado:** [`pop-mcp-conectar-cliente.md`](../playbooks/pop-mcp-conectar-cliente.md)
**Decisões de aprovação:** [`rb-zylos-aprovacao-unica.md`](./rb-zylos-aprovacao-unica.md), [`pop-approval-decide.md`](../playbooks/pop-approval-decide.md)
**Plano:** [PLANO-100 §F27](../docs/PLANO-100.md) · **Status:** [TRACKRECORD §F27](../docs/TRACKRECORD.md)

> Este runbook cobre o zylos **oferecendo** MCP. O zylos **usando** servidores MCP de fora
> (`mcp.<servidor>.<ferramenta>`) está em [`docs/agente.md`](../docs/agente.md) e não muda aqui.

---

## 1. Visão Geral

```
cliente MCP ──stdio──> zylos-cli mcp ──HTTP──> gateway /api/v1/mcp ──> ferramentas, bots, caixa, livro
cliente MCP ─────────────HTTP───────────────> gateway /api/v1/mcp
cliente MCP ──stdio──> zylos-cli mcp --autonomo ──> zylos-gateway --mcp-stdio (sem porta)
```

- **Ferramentas:** as do Registro, inclusive as que pedem aprovação. Essas **esperam** a decisão na caixa única, com progresso a cada 15 s, até `ZYLOS_MCP_PRAZO_APROVACAO` (600 s). Se o cliente tem *elicitation*, a pergunta aparece também na tela dele; a decisão fica registrada no zylos. Egress (F14) antes e evidência no livro depois.
- **Bots:** `bot.<nome>` (`{tarefa, contexto?, arquivos?}` → `{resposta, execucao_id, custo, estado}`), execuções normais. Só os de `[mcp] expor_bots` (nenhum por padrão) ou o de `--bot`.
- **Recursos:** `zylos://documentos/<coleção>`, `zylos://documentos/{colecao}/buscar/{consulta}`, `zylos://execucoes/<id>/rastro`, `zylos://bots/<nome>/memoria`. **Prompts:** `persona.<id>`.
- **Perfil Hermes** (`--perfil hermes`, só admin): `hermes.skills.*`, `hermes.memoria.*`, `hermes.aprovacao.pedir`, `hermes.orquestrar` e todos os bots. Substitui o antigo crate zylos-hermes-adapter, que era só configuração e foi apagado na F27.7.
- **Identidade:** tokens pessoais com `mcp:ferramentas` / `mcp:bots` (`escrever` vale pelos dois) e OAuth 2.1 para clientes remotos.

---

## 2. Nível Senior

### 2.1 Decisões

| Decisão | Por quê |
|---|---|
| Protocolo num crate sem HTTP (`zylos-mcp-servidor`) com trait `Backend` | Os dois transportes (HTTP e stdio) e o modo autônomo usam o mesmo código; o teste de compatibilidade roda sem gateway |
| `zylos-cli mcp` é cliente do gateway por padrão | Execução, aprovação, rastro e evidência ficam num lugar só; o cliente MCP não vira um segundo motor |
| Pedido de aprovação "avulso" na caixa (`Ponte::abrir_avulso`) | A chamada MCP não é uma execução de bot; mesmo assim entra na mesma fila, regras "sempre permitir" e prazo |
| Elicitation só aprova no modo local por padrão (`ZYLOS_MCP_APROVAR_NO_CLIENTE=local`) | Quem responde é o programa do cliente, que pode estar sob prompt injection; com login a decisão é sempre da caixa. Quando vale, passa por `decidir_com_regra` e fica registrada |
| Token do OAuth é um token pessoal `mcp:*` de 30 dias | Revogável em `/api/v1/tokens`; recusado (403) fora de `/api/v1/mcp` |
| Gateway embutido sai quando a entrada fecha (`ZYLOS_SAIR_COM_ENTRADA=1`) | Clientes matam a CLI com sinal; sem isso o embutido ficava órfão |

### 2.2 Versões do protocolo

Negociadas no `initialize`: `2025-11-25`, `2025-06-18`, `2025-03-26`, `2024-11-05`. Campos que dependem da versão (`title`, `outputSchema`, `structuredContent`, elicitation desde `2025-06-18`; `annotations` desde `2025-03-26`) só vão para quem os entende. Teste: `crates/zylos-mcp-servidor/tests/protocolo.rs`.

### 2.3 Fora de escopo (F27A)

Fluxo SSE solto (`GET /api/v1/mcp` devolve 405, o que a especificação permite), notificações `list_changed`, paginação (`nextCursor`), *sampling* e *roots* do cliente, subscrição de recursos. Agentes externos, ACP e A2A são F27B/C (27.8+). Lista completa em [`docs/mcp.md`](../docs/mcp.md) §1.

---

## 3. Nível Pleno

### 3.1 Build e testes

```bash
cargo test -p zylos-mcp-servidor
cargo test -p zylos-gateway --test mcp_servidor --test mcp_prazo --test mcp_stdio_binario --test oauth_mcp
cargo test -p zylos-gateway --lib mcp            # mcp_servidor_api e oauth_mcp
cargo test -p zylos-gateway --lib tokens_pessoais
cargo test -p zylos-gateway --lib api_auth
cargo test -p zylos-cli mcp                  # ponte (unidade)
cargo test -p zylos-cli --test mcp_cli      # binário: anunciado, embutido, --autonomo
```

### 3.2 Configuração

| Onde | Chave | Padrão | Efeito |
|---|---|---|---|
| `~/.zylos/mcp.toml` (ou `ZYLOS_MCP_FILE`) | `[mcp] expor_bots = ["x"]` | nenhum | Bots que viram `bot.<nome>`; lido a cada `tools/list` |
| ambiente | `ZYLOS_MCP_PRAZO_APROVACAO` | 600 | Segundos esperando a caixa |
| ambiente | `ZYLOS_MCP_PRAZO_BOT` | 1800 | Segundos esperando um bot |
| ambiente | `ZYLOS_MCP_TOKEN` | — | Token fixo extra em `POST /api/v1/mcp` (compatibilidade) |
| ambiente | `ZYLOS_OAUTH_MCP_FILE` | `~/.zylos/oauth-mcp.json` | Clientes OAuth e hashes dos refresh tokens |
| ambiente | `ZYLOS_URL_PUBLICA` | `Host` do pedido | Endereço de fora: base dos metadados OAuth e, com login, `Host` aceito pela trava "só desta máquina" (clientes remotos) |
| ambiente | `ZYLOS_MCP_APROVAR_NO_CLIENTE` | `local` | Quando o elicitation aprova (`local`, `sim`, `nao`) |
| CLI | `--bot`, `--ferramentas a,b.*`, `--perfil hermes`, `--gateway`, `--token`, `--autonomo` | — | Ver [`docs/mcp.md`](../docs/mcp.md) §4 |

### 3.3 Rotas

`POST/DELETE /api/v1/mcp` (sessão em `mcp-session-id`; `tools/call` responde em SSE), `GET /.well-known/oauth-protected-resource[/api/v1/mcp]`, `GET /.well-known/oauth-authorization-server`, `POST /oauth/registrar`, `GET/POST /oauth/autorizar`, `POST /oauth/token`.

### 3.4 Troubleshooting

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| `nenhum gateway respondeu e não achei o zylos-gateway` | CLI sem gateway rodando e sem o binário por perto | Suba o gateway, ou ponha `zylos-gateway` ao lado da CLI, no PATH ou em `ZYLOS_GATEWAY_BIN` |
| `o gateway embutido não respondeu em 60 s` | Embutido não subiu | Leia o stderr do cliente (o log do embutido vai para lá); confira disco e `~/.zylos/gateway-embutido` |
| Cliente reclama de JSON inválido no stdio | Algo escreveu no stdout | No stdio o stdout é só do protocolo; log vai para o stderr. Veja se há um wrapper imprimindo |
| 401 com `WWW-Authenticate: Bearer resource_metadata=...` | Gateway com login e cliente sem token | `zylos-cli login` (a CLI manda o token) ou deixe o cliente fazer o OAuth |
| 403 `não tem escopo mcp:ferramentas nem mcp:bots` | Token só com `ler` | Token com `mcp:*` ou `escrever` |
| 403 `só serve ao servidor MCP` | Token do OAuth usado fora do MCP | Esperado. Para a API, use token com `ler`/`escrever` |
| 403 `o perfil Hermes é de quem administra a instalação` | `--perfil hermes` sem admin | Conta admin do tenant da instalação (`ZYLOS_TENANT_INSTALACAO`) |
| 404 na sessão | Sessão parada há 6 h, gateway reiniciou ou sessão de outra pessoa | Reconectar (novo `initialize`) |
| Nenhum `bot.*` em `tools/list` | Nada em `expor_bots`, bot inexistente, `mcp.toml` com erro (aviso no log), token sem `mcp:bots`, ou `--bot` de um bot não exposto (só admin abre bot fora da lista) | Corrigir o `mcp.toml` |
| Cliente remoto recebe 403 "Host não é desta máquina" | Falta `ZYLOS_URL_PUBLICA` com o endereço de fora, ou o gateway está sem login | Configurar os dois; o proxy deve repassar o `Host` público |
| Renovação recusada "o acesso deste cliente foi revogado" | Alguém revogou o token `oauth: <cliente>` ou o refresh passou de 90 dias | O cliente autoriza de novo |
| A pergunta de aprovação não aparece no cliente | Com login ou token pessoal o elicitation não aprova (padrão) | Aprovar na caixa; ou `ZYLOS_MCP_APROVAR_NO_CLIENTE=sim` se o risco for aceito |
| `ferramenta desconhecida` | Fora do `--ferramentas`, interna (`humano.perguntar`) ou integração de outro tenant | Conferir o filtro |
| `ninguém aprovou X em N s; nada foi feito` | Prazo venceu; o pedido sai da fila como recusado | Aprovar mais rápido, aumentar o prazo ou criar regra "sempre permitir" |
| `X foi recusada no zylos` | Negado, ou egress bloqueou | Motivo no texto; registro no livro com a tag `mcp-<sessão>` |
| `--autonomo`: ferramenta com aprovação vence o prazo | Sem porta HTTP a caixa só é alcançada por quem usa o mesmo banco (outro gateway na mesma pasta) | Cliente com elicitation (vale, é modo local), regra "sempre permitir" ou o modo normal |

---

## 4. Nível Júnior

### 4.1 Ver se o servidor responde (1 min)

```bash
curl -si http://127.0.0.1:3000/api/v1/mcp -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"teste","version":"1"}}}'
```

**Esperado:** `200`, cabeçalho `mcp-session-id` e `"protocolVersion":"2025-06-18"` no corpo.

### 4.2 Ver se o cliente enxerga o zylos (1 min)

```bash
claude mcp list
```

**Esperado:** `zylos: ... - √ Connected`. Se não: [`pop-mcp-conectar-cliente.md`](../playbooks/pop-mcp-conectar-cliente.md).

### 4.3 Uma chamada parou "aguardando aprovação" (1 min)

```bash
curl -s http://127.0.0.1:3000/api/v1/aprovacoes        # procure bot_id "mcp"
curl -s -X POST http://127.0.0.1:3000/api/v1/aprovacoes/<id>/decidir \
  -H 'content-type: application/json' -d '{"decisao":"aprovar"}'
```

**Esperado:** a chamada no cliente termina logo depois. No cockpit, a Caixa de aprovações mostra o pedido com o nome do cliente MCP no resumo.

### 4.4 Quando escalar

| Situação | Para quem |
|---|---|
| Pedido do MCP com argumentos suspeitos | Negar e avisar o Tech Lead |
| Token vazado | Revogar já (`DELETE /api/v1/tokens/<id>`) e avisar o Tech Lead |
| Gateway embutido acumulando processos | Pleno (ver §2.1, `ZYLOS_SAIR_COM_ENTRADA`) |

---

## 5. Referências Cruzadas

- Código: `crates/zylos-mcp-servidor/src/{lib,stdio}.rs`, `apps/zylos-gateway/src/{mcp_servidor_api,oauth_mcp,api_auth,caixa_aprovacoes,tokens_pessoais}.rs`, `apps/zylos-cli/src/mcp.rs`
- Testes: `apps/zylos-gateway/tests/{mcp_servidor,mcp_prazo,mcp_stdio_binario,oauth_mcp}.rs`, `apps/zylos-cli/tests/mcp_cli.rs`, `crates/zylos-mcp-servidor/tests/protocolo.rs`
- Aprovação: [`rb-zylos-aprovacao-unica.md`](./rb-zylos-aprovacao-unica.md) · Egress e livro: [`rb-zylos-governanca-agente.md`](./rb-zylos-governanca-agente.md)

## Complemento de 2026-12-25: zylos como servidor MCP

### Como usar (passo a passo simples)

1. Suba o provedor falso na porta 8790:

`cargo run -p zylos-e2e --example modelo_falso -- 8790 &`

2. Suba o exemplo do gateway na porta 8791, apontando para o provedor falso:

`cargo run -p zylos-e2e --example servidor_agui -- http://127.0.0.1:8790/v1 8791`

3. Espere a linha `pronto http://127.0.0.1:8791`. Isso quer dizer que o gateway aceita pedidos.

4. Aponte o cliente CopilotKit para `POST /api/v1/agui/run` ou para `POST /api/v1/agui/:bot/run`.

5. Sem o bot no caminho, o bot vem de `forwardedProps.bot`.

6. O cliente pode mandar `tools`, `state` e `context` no pedido.

7. O cliente lê os eventos que chegam em SSE.

8. Se a execução esperar aprovação ou resposta, o fluxo fica aberto.

9. O fluxo acaba em `RUN_FINISHED` ou `RUN_ERROR`.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `cargo run -p zylos-e2e --example modelo_falso -- 8790 &` | Sobe o provedor falso na porta 8790 |
| `cargo run -p zylos-e2e --example servidor_agui -- http://127.0.0.1:8790/v1 8791` | Sobe o gateway de exemplo na porta 8791 |

| Rota | O que faz |
|---|---|
| `POST /api/v1/agui/run` | Executa um bot com o `RunAgentInput` do AG-UI |
| `POST /api/v1/agui/:bot/run` | Executa o bot indicado no caminho |
| `GET /api/v1/execucoes/:id/eventos` | Manda os eventos já emitidos e depois os novos, em SSE |

| Campo do pedido | O que faz |
|---|---|
| `threadId` | Vira a conversa |
| `runId` | Vira o id da execução |
| `messages` | Mensagens da conversa |
| `forwardedProps` | Propriedades repassadas; `forwardedProps.bot` escolhe o bot sem o bot no caminho |
| `state` | Estado compartilhado com o cliente |
| `tools` | Ferramentas que o cliente executa |
| `context` | Vai para o prompt de sistema |

| Constante | Valor |
|---|---|
| `ESTADO_ATUALIZAR` | `estado.atualizar` |
| `MAX_CHAVES` | 50 |
| `MAX_BYTES` | 64 * 1024 |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| A linha `pronto http://127.0.0.1:8791` não aparece | O gateway de exemplo não subiu | Confira o comando e a porta 8791 |
| O cliente não vê as ferramentas do cliente | O pedido não trouxe `tools` | Mande `tools` no pedido |
| O estado não muda no cliente | O modelo não chamou `estado.atualizar` | Confira se o pedido trouxe `state` |
| O fluxo fica aberto sem acabar | A execução espera aprovação ou resposta | Decida a aprovação ou responda a pergunta |
| O fluxo acaba com `RUN_ERROR` | A execução falhou | Confira o pedido e o provedor |
| Eventos repetidos ou perdidos ao reconectar | Reconexão sem ponto de partida | Reconecte com `Last-Event-ID` ou `?desde=N` |

### Limites e riscos

- O estado compartilhado tem no máximo 50 chaves.
- O estado compartilhado tem no máximo 64 * 1024 bytes.
- As ferramentas do cliente terminam a execução com `TOOL_CALL_START/ARGS/END` e `RUN_FINISHED`.
- O cliente roda a ferramenta e manda o resultado no próximo pedido, como mensagem `tool`.
- O `state` vai no `STATE_SNAPSHOT` do começo e no prompt de sistema.
- O modelo muda o estado com `estado.atualizar` e cada mudança sai num `STATE_DELTA`.
- O `context` vai para o prompt de sistema.
- O fluxo fica aberto enquanto espera aprovação ou resposta.
- O cliente AG-UI 1.0 manda `protocolVersion`.
- Para o cliente AG-UI 1.0, a pausa acaba o fluxo e o pedido seguinte traz a resposta em `resume`.
- O código não oferece um comando para isso: ligar o cliente CopilotKit oficial.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 25.1j | CopilotKit/OpenMausBot: teste com cliente CopilotKit oficial, pacote `@zylos/agui`, STATE_DELTA do cliente | `crates/zylos-agente/src/cliente.rs` (ferramentas do cliente que terminam a execução com a chamada, estado compartilhado com `estado.atualizar` → `STATE_DELTA`, contexto da tela no sistema), `agui.rs` (snapshot com o estado do cliente), `apps/zylos-gateway/src/agui_api.rs` (`tools`, `state`, `context`), `apps/zylos-gateway/tests/agui_cliente.rs`, `tests/zylos-e2e/examples/servidor_agui.rs` |

## Ver também

- [POP — Conectar e desconectar a conta Google Workspace (MCP) (Procedimento Operacional Padrão)](../playbooks/pop-google-workspace-conectar.md)
- [Runbook: usar servidores MCP de terceiros (zylos)](rb-zylos-mcp-cliente.md)
