# zylos-repo-armadilha

Scanner de repositório hostil (item F54.1).

## O que tem dentro

- `diff`: Auditoria estática de diff (F58.1), antes de rodar qualquer build ou teste do código de um PR ou de um subagente.

## Testar

```sh
cargo test -p zylos-repo-armadilha
```

## Documentos

- [POP — Abrir um repositório desconhecido com segurança (Procedimento Operacional Padrão)](../../playbooks/pop-repo-hostil-e-comandos.md)
- [Runbook: risco de comandos, repositório hostil, segredos, recibos de saída, injeção (zylos)](../../runbooks/rb-zylos-risco-e-vazamento.md)
- [Runbook: o assimilador (zylos-assimilator)](../../runbooks/rb-zylos-assimilador.md)
- [RB-zylos-executores-codigo: Execução de Código sem Docker (F17)](../../runbooks/rb-zylos-executores-codigo.md)
