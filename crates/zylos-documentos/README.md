# zylos-documentos

F33 trilha C: o zylos se corrige pelos próprios documentos. Plano: seção F33 de
[`docs/PLANO-100.md`](../../docs/PLANO-100.md); manifesto:
[`docs/CONCEITOS-DESENVOLVIMENTO-IA.md`](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md).

| Módulo | Tarefa | O que faz |
|---|---|---|
| `catalogo` | 33.14 | Quais arquivos são documentos, seção do `docs/INDICE.md` e título (veio do `xtask`, PR #97) |
| `familia` | 33.14 | As 5 famílias do manifesto, o tipo de cada documento e a autonomia para corrigir |
| `indice` | 33.14 | Índice com pares `.md` ↔ `.runbook.yaml` e os 15 obrigatórios da camada 5 |
| `busca` | 33.15 | O documento operacional certo para um incidente do SOAR (lexical, sem rede) |
| `deriva` | 33.16 | Auditor de deriva entre documento e código, com catraca (`docs/deriva/base.txt`) |
| `portao` | 33.15 | Portão da correção: só o documento e os pares, `.md` e `.yaml` juntos, esquema do runbook, sem deriva nova |
| `correcao` | 33.15 | O ciclo: achar, executar, verificar, corrigir, portão, ensaio, aplicar, pós-incidente |
| `metodo` | 33.15 + 34.9 | Interrogate (achado só com execução) e log de decisões em TSV e no livro de evidências |

## Famílias e autonomia

| Família | Exemplos | Quem corrige |
|---|---|---|
| Operacionais | runbooks, playbooks, SOPs, POPs, POTs, SOAR, `*.runbook.yaml` | o zylos, sozinho, depois do portão e do ensaio (nível 1) |
| Memória do projeto | `TASKS.md`, `DECISIONS.md`, `MEMORY.md`, handoffs, pós-incidentes | o zylos, sozinho (nível 1) |
| Contratos | `PRD.md`, `ARCHITECTURE.md`, `SECURITY.md`, design, specs | só com aprovação do Victor (nível 2) |
| Plano e prova | `docs/PLANO-100.md`, `docs/TRACKRECORD.md`, testes, auditorias | só com aprovação (nível 2) |
| Manifesto | o manifesto, `AGENTS.md`, `RULES.md`, as skills documentais | só com aprovação (nível 2) |

Guias, README de pacote, pesquisa e histórico ficam fora das famílias e fora do ciclo.

## Comandos

```
cargo xtask indice          # docs/INDICE.md com a tabela das famílias
cargo xtask deriva          # catraca: falha com deriva nova
cargo xtask deriva --base   # regrava a linha de base depois de corrigir documentos
```

Rotas do gateway: `GET /api/v1/manifesto/documentos`, `GET /api/v1/manifesto/deriva` e
`POST /api/v1/manifesto/sugerir`. Operação: [`rb-zylos-documentos.md`](../../runbooks/rb-zylos-documentos.md).
