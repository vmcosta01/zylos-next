# zylos-ganchos

Ganchos do laço do agente (F37.3): regras do dono que rodam antes e depois das ações e podem bloquear, reescrever, acrescentar contexto ou manter o agente trabalhando.

## O que tem dentro

- `aprovacoes`: Aprovação na instalação: um `ganchos.toml` só vale depois que o dono aprova.
- `config`: O arquivo `ganchos.toml`: uma lista de `[[gancho]]`.
- `diagnostico`: Diagnóstico de ganchos: explica por que um gancho não disparou.
- `prova`: Prova de que cada gancho roda e quanto custa (F57.5), para o `zylos-cli doutor`.
- `rodar`: Os tipos que rodam aqui mesmo
- `saude`: 63.6 — Gancho que falha fica quieto e o laço segue.

## Testar

```sh
cargo test -p zylos-ganchos
```

## Documentos

- [Runbook: Ganchos do laço do agente e modos de permissão](../../runbooks/rb-zylos-ganchos-modos.md)
- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](../../runbooks/rb-zylos-retomada.md)
- [Runbook: conversa no cockpit e CLI (zylos)](../../runbooks/rb-zylos-chat.md)
- [POP — Instalar, conferir permissões, desligar e revogar um mod (Procedimento Operacional Padrão)](../../playbooks/pop-mods-instalar-revogar.md)
