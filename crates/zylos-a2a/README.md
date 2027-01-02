# zylos-a2a

A2A (Agent2Agent) 1.0 no zylos: tipos do protocolo, mapeamento de estados e cliente JSON-RPC com SSE.

## O que tem dentro

- `cliente`: Cliente A2A (27.18): descobre o agente pelo cartão e fala JSON-RPC, com SSE no fluxo.
- `enderecos`: Endereços que o zylos não alcança nem a pedido do operador (F34.15): link-local e metadados de nuvem.

## Testar

```sh
cargo test -p zylos-a2a
```

## Documentos

- [Runbook: delegar a Claude/Codex, ACP nas duas direções, A2A, coordenação de agentes no mesmo repositório (zylos)](../../runbooks/rb-zylos-agentes-externos.md)
- [RB-zylos-aprovacao-unica: Caixa Única de Aprovações (F15)](../../runbooks/rb-zylos-aprovacao-unica.md)
