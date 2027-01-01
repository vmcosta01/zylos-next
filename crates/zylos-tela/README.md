# zylos-tela

Tela do PC no celular: pedaços que mudaram, mensagens do stream e ritmo (F95)

F95: a tela do PC no celular, sem rede nem sistema. O gateway fotografa e envia; aqui ficam os pedaços que mudaram (`quadro`), as mensagens do stream (`mensagem`) e a regulagem da qualidade (`ritmo`). Contratos em `docs/f95-pc-no-celular/CONTRATOS.md`.

## O que tem dentro

- `mensagem`
- `placa`: F95 95.3: comprime a tela em H.264 com a placa de vídeo, pelo Media Foundation, com o menor atraso.
- `quadro`
- `ritmo`
- `video`: F95 95.3: as contas da tela em vídeo H.264.

## Testar

```sh
cargo test -p zylos-tela
```
