# zylos-terminais

Terminais vivos (PTY) para agentes de terceiros, com detecção de "esperando você" por manifesto (F32.13).

Crate `zylos-terminais`: terminais vivos (PTY) para agentes de terceiros.

## O que tem dentro

- `comando`: Comando com fim marcado (76.9): o texto digitado termina com uma linha que imprime a marca, o código de saída e a pasta.
- `estado`: Detecção de estado de agentes a partir de um manifesto de padrões.
- `marcas`: O que as marcas do shell (OSC 633/133) contam sobre um terminal aberto: se há comando rodando, com que código o último terminou e em que pasta ele está (76.9).
- `terminal`: Um PTY vivo: o programa roda dentro, a saída fica guardada e o estado vem do manifesto.

## Testar

```sh
cargo test -p zylos-terminais
```

## Documentos

- [Runbook: terminais vivos (`crates/zylos-terminais`, F32.13)](../../runbooks/rb-zylos-terminais.md)
- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](../../runbooks/rb-zylos-retomada.md)
