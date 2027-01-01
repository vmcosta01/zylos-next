# zylos-migracoes

F18.3: migrações numeradas dos bancos SQLite, pela PRAGMA user_version

F18.3: migrações versionadas dos bancos SQLite, num padrão só.

## O que tem dentro

- `saude`: Saúde dos bancos SQLite do zylos (F57.2): o doutor confere cada banco com `PRAGMA integrity_check` e, com `--curar`, copia com `VACUUM INTO`, refaz os índices e troca, guardando o original; se não der, guarda o original e o programa recria.

## Testar

```sh
cargo test -p zylos-migracoes
```

## Documentos

- [Runbook: checagens automáticas do CI pelo `cargo xtask`](../../runbooks/rb-zylos-checagens-ci.md)
- [Runbook — zylos-goals (Sistema de Metas e OKRs)](../../runbooks/zylos-goals.md)
- [Runbook — zylos-personalities (Personalidades de Agentes)](../../runbooks/zylos-personalities.md)
- [Runbook — zylos-swarm-orchestrator (Orquestração Multi-Agente)](../../runbooks/zylos-swarm-orchestrator.md)
