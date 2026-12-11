## scoutapp/corral (95020ad, Go + TS/React, MIT)
**O que é:** Sandbox "modo perigoso" para Claude Code: container Docker com firewall de lista de domínios, proxy que injeta as credenciais reais (o agente nunca as vê), Docker-in-Docker para apps do agente e painel web ao vivo para vários projetos/PRs.
**Como funciona:**
- `sandbox/allowlist-proxy/main.go` + `transparent.go`: proxy explícito e transparente (SNI), lista de domínios cifrada (AES-256-GCM) no host, iptables só deixa sair o usuário do proxy; recarrega com SIGHUP; log ALLOWED/BLOCKED por pedido.
- `host/proxy-addon.py` (mitmweb no host): termina TLS e injeta credenciais; `sandbox/dind/cert-injector` reescreve Dockerfiles em memória para confiar na CA.
- `internal/prreview/*`: forense git (`forensics.go`, churn e % de correções), grafo de chamadas tree-sitter (`callgraph.go`), ranking de blocos por risco (`ai.go`, `blocks.go`), revisão com prompts substituíveis.
**Ideias novas para o zylos:**
- Credencial nunca entra no sandbox: o proxy injeta o token real, o container só tem um falso — estende 16.5/F17.
- Lista de domínios de saída com recarga a quente e log por pedido — estende 14.3.
- Priorizar revisão por churn/correções no git + grau no grafo de chamadas — estende 38.6.
- Worktree por conversa com fila de merge por repositório (`pr_merge_sandbox.go`) — estende 37.1/F54.
**Veredito:** garimpar (forte).
