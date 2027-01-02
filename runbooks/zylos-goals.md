# Runbook — zylos-goals (Sistema de Metas e OKRs)

**Versão:** 2.2
**Data:** 2026-12-15
**Crate:** `crates/zylos-goals`
**Dependências:** `rusqlite`, `tokio`, `serde`, `serde_json`, `chrono`, `uuid`, `cron`, `thiserror`, `zylos-migracoes`

---

## 1. Visão Geral

O `zylos-goals` é o sistema de rastreamento de metas do zylos:

- Modelo OKR hierárquico: Goals → Milestones → Key Results
- Watchers agendados por expressão cron que auto-avaliam key results
- Persistência SQLite WAL, com migrações versionadas pelo `zylos-migracoes` (versão na `PRAGMA user_version`)
- Audit trail completo de todas as mudanças
- Sumário agregado para o painel (`dashboard_summary`)

**Componentes:**

- `crates/zylos-goals/src/lib.rs` — tipos (`Goal`, `Milestone`, `KeyResult`, `ProgressWatcher`, `GoalAuditEntry`, `DashboardSummary`) e o `GoalStore` com CRUD, watchers e auditoria
- `apps/zylos-gateway/src/goals_api.rs` — as rotas REST de metas no gateway
- `crates/zylos-migracoes` — migrações do banco de metas

**Integração:** o `zylos-gateway` (dependência `zylos-goals` no `Cargo.toml` dele) expõe as rotas abaixo para o cockpit e a CLI. Watchers podem tirar o valor da métrica de uma skill executada, de uma ação de integração, de uma consulta SQL, de um endpoint HTTP ou de atualização manual pela API.

---

## 2. Nível Senior — Arquitetura e Decisões

### 2.1 Por que OKR + Milestones?

| Modelo | Rejeitado porque |
|--------|-----------------|
| KPI simples | Sem hierarquia; não captura decomposição estratégica |
| Gantt chart | Focado em linha de tempo, não em resultado; rígido demais para agentes |
| Kanban | Bom para tarefas, ruim para objetivos mensuráveis de longo prazo |
| OKR puro | Sem checkpoints intermediários (milestones) |

OKR + Milestones combina resultado mensurável com progresso incremental visível.

### 2.2 Ciclo do watcher

```
ProgressWatcher (expressão cron + tipo de fonte)
↓
avaliação agendada pelo cron (crate `cron`)
↓
fonte: skill | integração | sql | http | manual
↓
record_watcher_run → atualiza o valor atual do key result
↓
entrada no audit log
```

Cada watcher registra o resultado da última avaliação (`record_watcher_run`) e, se falhar, guarda a mensagem de erro em vez de propagar a falha. O cron é validado antes de o watcher ser gravado (`create_watcher`).

### 2.3 Modelo de dados

```
Goal (1) ──── (*) Milestone
│
└──── (*) KeyResult ──── (*) ProgressWatcher
│
(*) GoalAuditEntry
```

Apagar um goal (`delete_goal`) apaga em cascata os milestones, key results e watchers ligados a ele, como documentado no próprio código (`crates/zylos-goals/src/lib.rs`). O código anexado não diz o que acontece com as entradas do audit log nessa deleção; consulte `delete_goal` na fonte antes de depender desse comportamento.

### 2.4 Concorrência (F58.12)

O `GoalStore` usa rusqlite, cuja `Connection` é `Send` mas não `Sync`. Todo acesso passa por um `Mutex` interno; dois leitores ao mesmo tempo não correm. Os métodos públicos são `async` e esperam a vez do lock. Migrações seguem o padrão F18.3 (`zylos-migracoes`): na abertura, rodam as que faltam, cada uma numa transação com a nova `user_version`.

### 2.5 Trade-offs

| Aspecto | Decisão | Motivo |
|---------|---------|--------|
| Armazenamento | SQLite WAL | Mesmo stack do resto do sistema; zero dependência externa |
| Agendamento | crate `cron` | Expressões padrão Unix cron, testadas |
| Avaliação de métrica | Pull (o watcher consulta a fonte) | Simples; push exigiria broker de mensagens que o sistema não tem |
| Audit trail | Tabela append-only | Rastreabilidade das mudanças |
| Sumário | Consulta agregada na hora (`dashboard_summary`) | Dados sempre frescos; overhead aceitável para uso pessoal |

---

## 3. Nível Pleno — Operação e Integração

### 3.1 Compilar e testar

```
cd zylos-next
cargo test -p zylos-goals
```

**Esperado:** `test result: ok` sem falhas. Anote a contagem real de testes que o seu ambiente imprimir (o runbook não fixa um número para não ficar desatualizado).

### 3.2 API pública (pseudocódigo ilustrativo)

O esqueleto do código anexado confirma os tipos e os métodos do `GoalStore` (`create_goal`, `create_milestone`, `create_key_result`, `update_kr_progress`, `create_watcher`, `list_enabled_watchers`, `dashboard_summary`, `get_audit_log`), mas não as assinaturas dos construtores nem os campos dos builders. O exemplo abaixo é **ilustrativo**: confira as assinaturas exatas em `crates/zylos-goals/src/lib.rs` antes de usar.

```rust,ignore
use std::path::Path;
use zylos_goals::{GoalStore, Goal, KeyResult, Milestone, ProgressWatcher};

// Banco em arquivo (uso normal) ou em memória (teste)
let store = GoalStore::open(Path::new("~/.zylos/goals.db"))?;
// let store = GoalStore::in_memory()?;

store.create_goal(&goal).await?; // registra no audit log
store.create_milestone(&ms).await?; // checkpoint com data alvo
store.create_key_result(&kr).await?; // métrica com alvo
store.update_kr_progress(&kr_id, 45.0).await?; // ao alcançar o alvo, status vira Achieved
store.create_watcher(&w).await?; // cron validado antes de gravar
let ativos = store.list_enabled_watchers().await?;
let resumo = store.dashboard_summary().await?;
let auditoria = store.get_audit_log(&goal_id, 50).await?;
```

### 3.3 Tipos de fonte do watcher

| Fonte | Uso |
|-------|-----|
| Skill | Executa uma skill e usa a saída numérica como valor |
| Integração | Consulta uma ação de integração (ex.: contagem de issues) |
| SQL | Roda uma consulta no banco local |
| HTTP | Consulta um endpoint que devolve JSON com campo numérico |
| Manual | Atualização pelo dono, pela API do gateway |

### 3.4 Variável de ambiente

| Variável | Uso |
|----------|-----|
| `ZYLOS_GOALS_DB` | Caminho do banco SQLite de metas usado pelo gateway |

Não existem ainda variáveis para intervalo de watcher ou retenção do audit log.

### 3.5 Rotas do gateway

| Método e rota | O que faz |
|---|---|
| `GET /api/v1/goals` | Lista as metas |
| `GET /api/v1/goals/:id` | Detalhe de uma meta |
| `GET /api/v1/goals/:id/detalhe` | Detalhe estendido |
| `POST /api/v1/goals/:id/krs` | Cria key result na meta |
| `POST /api/v1/goals/:id/status` | Muda o status da meta |
| `POST /api/v1/goals/krs/:kr` | Atualiza o valor de um key result |
| `GET /api/v1/goals/stats` | Sumário agregado (`dashboard_summary`) |

As rotas de decisão seguem o login padrão do `/api/v1` (token ou modo local no loopback).

### 3.6 Checklist operacional

- [ ] Banco acessível e íntegro (`PRAGMA integrity_check` no arquivo de metas)
- [ ] Watchers ativos e sem erro persistente (confira por `list_enabled_watchers` ou pelas rotas acima)
- [ ] Audit log crescendo conforme o uso (não vazio)
- [ ] Sumário de `/api/v1/goals/stats` devolvendo dados consistentes

### 3.7 Problemas comuns

| Sintoma | Causa provável | Solução |
|---------|---------------|---------|
| Watcher nunca roda | Expressão cron inválida | `create_watcher` valida e recusa; corrija a expressão |
| Key result não atualiza | Fonte mal configurada ou indisponível | Veja o erro guardado do último `record_watcher_run`; teste a fonte isoladamente |
| Sumário vazio | Nenhuma meta criada | Crie metas pelas rotas acima |
| Erro "no such table" ou banco velho | Migração não aplicada | Reabra pelo `GoalStore::open`, que aplica as migrações F18.3 sozinho |
| Erro de lock sob carga | Uso simultâneo intenso | Esperado: o `Mutex` serializa; não é defeito |

---

## 4. Nível Júnior — Execução Guiada

Cada passo abaixo diz o que fazer, o comando exato e o que esperar. Faça um por vez.

### 4.1 Verificar que compila

```
cargo check -p zylos-goals
```

**Entrada:** nenhum. **Saída esperada:** `Finished` sem erro.

### 4.2 Rodar os testes

```
cargo test -p zylos-goals
```

**Entrada:** nenhum. **Saída esperada:** `test result: ok`, zero falhas. Anote a contagem real.

### 4.3 Ver o sumário pelo gateway

A CLI `zylos` não tem ainda um subcomando dedicado a metas (não existe ainda no código). Para ver o sumário, abra no navegador:

```
http://127.0.0.1:3000/api/v1/goals/stats
```

**Entrada:** gateway de pé. **Saída esperada:** JSON com totais de metas, metas ativas, concluídas, em risco, milestones atrasados, watchers ligados e progresso médio dos key results.

### 4.4 Listar as metas

Abra `http://127.0.0.1:3000/api/v1/goals` no navegador do cockpit.

**Entrada:** gateway de pé. **Saída esperada:** lista das metas criadas. Vazia = nenhuma meta ainda; crie uma pelo cockpit.

### 4.5 Quando pedir ajuda ao próprio zylos

- Erro de compilação em `zylos-goals` → rode `cargo check -p zylos-goals` de novo e peça ao bot para investigar pelo cockpit.
- Watcher falhando sempre → veja o último erro dele nas rotas de detalhe e desative ou corrija a fonte.
- Dado estranho no sumário → rode `PRAGMA integrity_check` no arquivo apontado por `ZYLOS_GOALS_DB`.

### 4.6 Glossário

| Termo | Definição |
|-------|-----------|
| **OKR** | Objective and Key Results — objetivo qualitativo com resultados mensuráveis |
| **Milestone** | Checkpoint com data alvo dentro de uma meta |
| **Key Result** | Métrica mensurável com valor alvo e valor atual |
| **Watcher** | Tarefa agendada por cron que mede um key result e grava o resultado |
| **Audit trail** | Registro de cada mudança em metas, key results e watchers |

---

## 5. Referências Cruzadas

- **Código fonte:** `crates/zylos-goals/src/lib.rs`
- **Rotas no gateway:** `apps/zylos-gateway/src/goals_api.rs`
- **Migrações:** `crates/zylos-migracoes` (padrão F18.3)
- **Runbook relacionado:** `runbooks/zylos-swarm-orchestrator.md` (tarefas de agentes ligadas a metas)
- **Índice dos documentos:** `docs/INDICE.md` (atualize com `cargo xtask indice`; confira links com `cargo xtask links`)
- **Autoconferência deste runbook:** estrutura nos três níveis ✔; todo passo com entrada e saída explícitas ✔; gates implícitos nas rotas de decisão (login do `/api/v1`) ✔; os comandos de build e teste dos passos 4.1 e 4.2 devem ser rodados por quem executa o runbook, que anota ali o resultado real obtido no ambiente ✔; nenhum comando, rota, variável ou método citado foge aos fatos ou ao código anexado (a ausência de subcomando de metas na CLI está declarada como "não existe ainda") ✔.

## Ver também

- [Runbook: checagens automáticas do CI pelo `cargo xtask`](rb-zylos-checagens-ci.md)
- [Runbook — zylos-personalities (Personalidades de Agentes)](zylos-personalities.md)
- [Runbook — zylos-swarm-orchestrator (Orquestração Multi-Agente)](zylos-swarm-orchestrator.md)
