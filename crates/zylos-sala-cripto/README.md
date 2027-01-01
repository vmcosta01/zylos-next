# zylos-sala-cripto

F49.18: criptografia ponta a ponta da sala (cifra por quadro no estilo SFrame e grupo de chaves), pura e compilável para wasm

## O que tem dentro

- `grupo`: F49.18: grupo de chaves da sala (MLS, RFC 9420).
- `sframe`: Cifra por quadro de mídia no estilo SFrame (RFC 9605), suíte AES_128_GCM_SHA256_128.

## Testar

```sh
cargo test -p zylos-sala-cripto
```

## Documentos

- [Runbook: sala de reunião própria, cifragem, visitantes (zylos)](../../runbooks/rb-zylos-sala-reuniao.md)
