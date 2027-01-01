# zylos-mcp-servidor

Núcleo do servidor MCP do zylos (sem transporte HTTP): protocolo, versões, progresso, elicitation e o transporte stdio

## O que tem dentro

- `indisponivel`: Servidor que sobe mesmo sem o que precisa (F61.16).
- `stdio`: Transporte stdio (F27.2): uma mensagem JSON-RPC por linha na entrada e na saída.

## Testar

```sh
cargo test -p zylos-mcp-servidor
```

## Documentos

- [RB-zylos-servidor-mcp: o zylos como servidor MCP (F27A)](../../runbooks/rb-zylos-servidor-mcp.md)
- [Runbook: usar servidores MCP de terceiros (zylos)](../../runbooks/rb-zylos-mcp-cliente.md)
- [📚 Runbooks — Zylos-Next](../../runbooks/README.md)
