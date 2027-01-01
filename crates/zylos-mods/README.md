# zylos-mods

Mods do zylos (F41): pacote mod.toml com permissões e assinatura, caixa de areia wasm, ganchos wasm, modo seguro.

Crate de mods do zylos: lê e valida o `mod.toml` de cada mod.

## O que tem dentro

- `aprovacao`
- `caixa`
- `catalogo`: Catálogo assinado de mods: um índice JSON assinado que lista mods disponíveis para instalar ou atualizar.
- `criar`: Criação e compilação de mods gerados a pedido no chat.
- `fontes`: Fontes de catálogo de mods (60.9).
- `gerente`
- `pacote`
- `recursos`: Leitura e validação de temas (TOML) e estilos de resposta (Markdown com cabeçalho TOML) vindos de mods.
- `tela`: Descrição declarativa de tela dos mods.

## Testar

```sh
cargo test -p zylos-mods
```

## Documentos

- [Runbook: mods do zylos (zylos)](../../runbooks/rb-zylos-mods.md)
- [📚 Runbooks — Zylos-Next](../../runbooks/README.md)
- [Runbook: Ganchos do laço do agente e modos de permissão](../../runbooks/rb-zylos-ganchos-modos.md)
- [POP — Instalar, conferir permissões, desligar e revogar um mod (Procedimento Operacional Padrão)](../../playbooks/pop-mods-instalar-revogar.md)
