# zylos-extensao-ponte

Programa que liga a extensão do navegador ao zylos (native messaging).

Ponte entre a extensão do navegador e o gateway local (F87, 87.1).

## O que tem dentro

- `instalar`: Põe a extensão no computador e diz ao Chrome e ao Edge onde está a ponte.
- `integridade`: Confere se algum arquivo da extensão instalada foi trocado.
- `quadro`: Quadros do native messaging: tamanho `u32` na ordem da máquina e JSON em UTF-8.
- `repasse`: Repassa os pedidos do painel ao gateway local, um por tarefa.

## Testar

```sh
cargo test -p zylos-extensao-ponte
```

## Documentos

- [Runbook: Extensão do zylos no Chrome e no Edge](../../runbooks/rb-zylos-extensao.md)
- [Playbook: extensão do navegador fez ou mostrou algo estranho](../../playbooks/pb-extensao-comprometida.md)
