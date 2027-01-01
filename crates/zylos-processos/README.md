# zylos-processos

Árvore de processos que some inteira: matar um comando mata também os filhos e netos dele.

Processos filhos do zylos: encerrar um comando encerra tudo o que ele abriu.

## O que tem dentro

- `arvore`: Árvore de processos que some inteira (F65.1).
- `console`: Um console invisível para o serviço que nasceu sem nenhum (defeito 133).
- `ninhada`: Marca de subagente: um processo filho sabe que foi delegado pelo zylos, sem confundir com um programa sem relação que herdou a variável por acaso.
- `saida`: A saída deste processo não passa para um filho que vai viver mais que ele (defeito 150).

## Testar

```sh
cargo test -p zylos-processos
```

## Documentos

- [Runbook: zylos-daemon — Supervisor do Gateway](../../runbooks/zylos-daemon.md)
- [Runbook: delegar a Claude/Codex, ACP nas duas direções, A2A, coordenação de agentes no mesmo repositório (zylos)](../../runbooks/rb-zylos-agentes-externos.md)
- [RB-zylos-executores-codigo: Execução de Código sem Docker (F17)](../../runbooks/rb-zylos-executores-codigo.md)
