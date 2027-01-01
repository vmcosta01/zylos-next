# zylos-fatos

Fatos do bot com tempo e origem: grafo bitemporal (F39.62) e perfil do usuário com proveniência (F39.16).

Fatos que o bot guarda sobre o mundo e sobre a pessoa, sempre com tempo e origem.

## O que tem dentro

- `codigo`: Ligações do código como fatos (F39.63): quem chama o quê, o que depende de quê e que teste cobre o quê, cada uma com o commit em que valia.
- `grafo`
- `perfil`

## Testar

```sh
cargo test -p zylos-fatos
```

## Documentos

- [Runbook: memória e medição (F39, grupo D)](../../runbooks/memoria-e-medicao.md)
- [Runbook: memória, fatos, perfil, notas, sincronização (zylos)](../../runbooks/rb-zylos-memoria-do-bot.md)
- [Runbook: mapa de código, LSP, revisão de código, modo programador, code mode (zylos)](../../runbooks/rb-zylos-mapa-codigo.md)
