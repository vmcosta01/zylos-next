# zylos-extensao-nucleo

Regras puras da extensão do zylos para Chrome e Edge.

## O que tem dentro

- `acao`: Preencher e clicar (87.7 e 87.8): o que sai da aba, o que pede o sim e como a proposta do modelo vira passos conferidos.
- `citacao`: Confere se uma citação aparece na página, palavra por palavra.
- `cookies`: Quais cookies de um site vão para o login de um bot (F32.14).
- `identidade`: Identidade fixa da extensão e do canal de mensagens nativas.
- `mensagem`: Mensagens entre o painel, a ponte e o gateway.
- `pagina`: O que da página pode sair da aba: tira campos sensíveis, cartões, texto invisível e segredos da URL.
- `rotas`: Lista fechada de rotas que a extensão pode chamar.
- `sites`

## Testar

```sh
cargo test -p zylos-extensao-nucleo
```

## Documentos

- [Runbook: Extensão do zylos no Chrome e no Edge](../../runbooks/rb-zylos-extensao.md)
- [Runbook: Logins dos bots no navegador](../../runbooks/rb-zylos-logins-dos-bots.md)
