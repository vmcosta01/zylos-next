# zylos-risco-comando

Classificador determinístico do raio de explosão de comandos de shell (34.1), porte do jcode-command-risk (MIT).

Classificador determinístico de risco de comando de shell por **raio de explosão** (item 34.1 do `docs/PLANO-100.md`, estágio 1 do revisor de comandos 32.2).

## O que tem dentro

- `bancada`: 54.4: bancada do guarda de comandos.

## Testar

```sh
cargo test -p zylos-risco-comando
```

## Documentos

- [Runbook: risco de comandos, repositório hostil, segredos, recibos de saída, injeção (zylos)](../../runbooks/rb-zylos-risco-e-vazamento.md)
- [Runbook: juízes, portão de regressão, bateria, experimentos, medição de harness (zylos)](../../runbooks/rb-zylos-avaliacao-juizes.md)
- [POP — Validação de Skill Contracts (Procedimento Operacional Padrão)](../../playbooks/pop-skill-contract-validation.md)
- [POP — Abrir um repositório desconhecido com segurança (Procedimento Operacional Padrão)](../../playbooks/pop-repo-hostil-e-comandos.md)
