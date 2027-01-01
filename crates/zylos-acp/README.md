# zylos-acp

Agent Client Protocol (ACP) nos dois sentidos: o zylos como agente de editores (Zed, JetBrains, Neovim) e como cliente de agentes ACP (Claude Code, Codex, Gemini CLI).

Agent Client Protocol (ACP) no zylos, nos dois sentidos (F27C).

## O que tem dentro

- `agente`: O zylos como agente ACP (27.15, 27.20 a 27.23): o editor abre `zylos-cli acp` como processo filho e conversa por stdio.
- `cliente`: O zylos como cliente ACP (27.16, 27.25): abre um agente externo como processo filho, conversa com ele e atende o que ele pede.
- `fichas`: Fichas de agentes ACP: como abrir cada agente externo (27.16).
- `rastro`: Rastro do fio por sessão (F59.11, completa 37.16): com `ZYLOS_RASTRO_FIO=<pasta>`, cada sessão de protocolo (ACP, cliente MCP por stdio e por HTTP, cliente A2A) grava tudo o que vai e vem num arquivo `<protocolo>-<sessão>.jsonl` da pasta, uma linha por mensagem
- `rpc`: JSON-RPC 2.0 nos dois sentidos, uma mensagem por linha (o transporte stdio do ACP).
- `terminal`: Receita do terminal de agente (F59.5, parte da 32.13): ler a saída de um terminal em pedaços sem estragar texto nem perder as marcas de integração do shell.

## Testar

```sh
cargo test -p zylos-acp
```

## Documentos

- [Runbook: delegar a Claude/Codex, ACP nas duas direções, A2A, coordenação de agentes no mesmo repositório (zylos)](../../runbooks/rb-zylos-agentes-externos.md)
- [Runbook: usar servidores MCP de terceiros (zylos)](../../runbooks/rb-zylos-mcp-cliente.md)
- [Runbook: terminais vivos (`crates/zylos-terminais`, F32.13)](../../runbooks/rb-zylos-terminais.md)
- [RB-zylos-aprovacao-unica: Caixa Única de Aprovações (F15)](../../runbooks/rb-zylos-aprovacao-unica.md)
