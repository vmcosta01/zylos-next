# zylos-contrato

Vocabulário que o gateway e o cockpit (wasm) compartilham: constantes de protocolo e convenções, sem dependências

O que o gateway e o cockpit precisam combinar e antes cada um escrevia por conta própria (desembaraço C3). Sem dependências, para o cockpit (wasm) poder usar.

## O que tem dentro

- `erros`: F60.12: erros iguais em todo lugar.
- `robo`: O robô de cada bot (F49.20): forma e cor.

## Testar

```sh
cargo test -p zylos-contrato
```

## Documentos

- [Runbook: confiança verificável — provas e contratos (F58)](../../runbooks/rb-zylos-provado.md)
- [Runbook: sala de reunião própria, cifragem, visitantes (zylos)](../../runbooks/rb-zylos-sala-reuniao.md)
- [Runbook — zylos-gateway](../../runbooks/zylos-gateway.md)
- [POP — WASM Build Troubleshoot (Procedimento Operacional Padrão)](../../runbooks/pop-wasm-build-troubleshoot.md)
