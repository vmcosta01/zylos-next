# Runbook — zylos-swarm-orchestrator (Orquestração Multi-Agente)

**Versão:** 1.1
**Data:** 2026-12-15
**Crate:** `crates/zylos-swarm-orchestrator`
**Dependências:** `petgraph`, `sqlx`, `tokio`, `serde`, `serde_json`, `chrono`, `uuid`, `thiserror`, `sha2`, `hex`, `zylos-migracoes`

---

## 1. Visão Geral

O `zylos-swarm-orchestrator` é o orquestrador de enxame do gateway. Ele divide trabalho
grande em unidades pequenas, guarda as dependências entre elas num DAG e entrega cada
unidade a um agente com capacidade e folga. O que ele faz:

- Decomposição de tarefas em unidades atômicas de trabalho (`Task`)
- DAG de dependências com ordenação topológica (`petgraph`) e detecção de ciclo
- Atribuição de agentes com balanceamento de carga e casamento de capacidades
- Máquina de estados de execução com retry (máximo configurado por tarefa, padrão 3)
- Persistência SQLite WAL para recuperar o estado depois de um travamento
- Circuit breaker de hop count (`hop_count.rs`) que impede loops infinitos de spawns
aninhados (limite padrão: 8, ajustável com `hop_count_max` no `rules.json` via
`set_hop_limit`)

**Módulos:**
- `src/lib.rs` — tipos (`Task`, `TaskState`, `SwarmAgent`, `ScheduleResult`, `SwarmStats`,
`TaskQuery`) e o `SwarmOrchestrator` com CRUD, agendamento e estatísticas
- `src/hop_count.rs` — o circuit breaker de profundidade de spawns
- Migrações do banco no padrão do `zylos-migracoes` (versão = `PRAGMA user_version`)

**Integração:** o `zylos-gateway` monta o orquestrador e expõe as rotas
`GET /api/v1/agents`, `POST /api/v1/agents` e `GET /api/v1/swarm/topology`
(em `apps/zylos-gateway/src/agents_api.rs`). O banco fica em `ZYLOS_SWARM_DB`.

---

## 2. Nível Senior — Arquitetura e Decisões

### 2.1 Por que petgraph + SQLite?

| Alternativa | Rejeitada porque |
|-------------|------------------|
| Banco externo (PostgreSQL, Redis) | Uso pessoal numa máquina só: SQLite WAL basta e não adiciona serviço para instalar |
| Estado só em memória | Sem recuperação: reiniciar o gateway perdia o enxame |
| Biblioteca de grafo própria | `petgraph` é consolidado: toposort O(V+E) e detecção de ciclo prontas |

### 2.2 Máquina de estados de tarefa

`Pending → Ready → Running → Done`; de `Running` pode ir para falha após esgotar os
retries, e `Cancelled` e `Blocked` (esperando algo de fora) fecham os estados. As
transições são validadas em `transition_task`; transição inválida devolve
`SwarmError::InvalidTransition`. Estado terminal se consulta com `Task::is_terminal`.

### 2.3 Algoritmo de agendamento (`schedule`)

1. Pega as tarefas em estado `Ready`
2. Ordena por prioridade
3. Para cada tarefa: filtra agentes ativos com `current_load < max_concurrent_tasks`
(o mesmo cálculo de `SwarmAgent::available_capacity`) e, quando a tarefa declara
`capabilities`, exige casamento exato (`SwarmAgent::can_handle`)
4. Atribui ao agente com menor carga; tarefa sem agente elegível vai para
`unassignable_tasks` no `ScheduleResult`
5. O `schedule` inteiro roda sob o guard do hop count (RAII): chamadas aninhadas de
`schedule` além do limite devolvem erro de circuito aberto — ele protege contra
recursão infinita, não contra atribuições paralelas na mesma rodada

### 2.4 Trade-offs

| Aspecto | Decisão | Motivo |
|---------|---------|--------|
| Casamento de capacidades | Exato, não difuso | Simples e previsível; difuso não tem ganho claro aqui |
| Detecção de ciclo | `validate_dag` (toposort) antes de agendar | Impede deadlock; custo O(V+E) aceitável |
| Datas | Coluna RFC 3339 obrigatória; data ilegível é erro, nunca "agora" | Estado guardado nunca mente |
| Concorrência no `:memory:` | Pool com cuidado (regressão corrigida: conexões sem as tabelas) | Testes rápidos sem perder integridade |
| Migrações | Padrão `zylos-migracoes` (`user_version`) | Banco antigo abre na versão nova sem perder dados |

### 2.5 Medidas de desempenho

Não existem benchmarks medidos e publicados para este crate ainda. Se precisar de números,
rode os testes e meça por conta própria; não cite alvos sem medição.

---

## 3. Nível Pleno — Operação e Integração

### 3.1 Build e testes

Comando: `cargo test -p zylos-swarm-orchestrator`
Esperado: `test result: ok` com todos os testes passando (lifecycle, transições de estado,
DAG, agendamento, casamento de capacidades, esgotamento de retry, hop count). Confira a
contagem exata na saída do comando.

### 3.2 API pública (exemplos reais)

`SwarmOrchestrator::open(caminho)` abre ou cria o store (o caminho pode ser `:memory:`
para testes). Depois:

- `add_task(&task)` e `get_task(id)` / `update_task(&task)` / `query_tasks(&TaskQuery)`
- `transition_task(...)` muda estado com validação; `complete_task(...)` conclui com
resultado; `retry_task(id)` repete uma tarefa falhada se ainda houver retry
- `initialize_ready_tasks()` promove tarefas sem dependências pendentes de `Pending`
para `Ready`; `promote_ready_dependents()` faz o mesmo quando uma dependência termina
- `register_agent(&agent)` / `get_agent(id)` / `list_agents()` / `heartbeat(agent_id)`
- `schedule()` devolve `ScheduleResult` (pares tarefa→agente, tarefas sem dependências
resolvidas e tarefas sem agente elegível)
- `release_agent_slot(task_id)` libera a vaga do agente ao concluir/falhar
- `agent_task_summaries()`, `list_child_tasks()`, `stats()` (o `SwarmStats`)
- `validate_dag()` verifica ciclos; `set_hop_limit(max)` ajusta o circuit breaker

Construtores: `Task::new(nome, descrição)` com `with_priority`, `with_dependencies`,
`with_capabilities`, `with_payload`, `with_parent`; `SwarmAgent::new(id, nome)` com
capacidades e `max_concurrent` (padrão 1). Tarefa nova começa em `Pending`, 3 retries,
UUID v4.

### 3.3 Variáveis de ambiente

| Variável | Papel |
|----------|-------|
| `ZYLOS_SWARM_DB` | Onde fica o banco SQLite do swarm (usado pelo gateway) |

Variáveis como `SWARM_MAX_RETRIES` ou `SWARM_RETRY_BASE_MS` não existem ainda: o máximo
de retries é campo da própria `Task` e o limite de hops vem do `rules.json`
(`hop_count_max`, lido por quem monta o orquestrador e aplicado com `set_hop_limit`).

### 3.4 Checklist operacional

- [ ] Banco acessível e na última versão de migração (padrão `zylos-migracoes`)
- [ ] Agentes registrados com as capacidades corretas (`GET /api/v1/agents`)
- [ ] `validate_dag()` sem erro (sem ciclo)
- [ ] Nenhum agente com carga no teto (carga < `max_concurrent_tasks`)
- [ ] Circuito de hops aberto? `hop_guard().is_open()` — se sim, revise spawns aninhados

### 3.5 Troubleshooting

| Sintoma | Causa provável | O que fazer |
|---------|----------------|-------------|
| `CycleDetected` | Dependências circulares | `validate_dag()` para achar o ciclo; ajustar `with_dependencies` |
| Tarefa presa em `Pending` | Dependência nunca conclui | Ver a dependência com `get_task`; concluir, cancelar ou ajustar dependências |
| `unassignable_tasks` crescendo | Nenhum agente com capacidade ou folga | Registrar agente com as capacidades (`POST /api/v1/agents`) ou revisar as capacidades exigidas |
| `CircuitOpen` | Spawns aninhados além do limite (padrão 8) | Redesenhar o fluxo para não aninhar tanto; se o limite é pequeno demais, aumentar `hop_count_max` no `rules.json` |
| Retry esgotado | Falha persistente na execução | Ver o erro na tarefa (`get_task`); dividir a tarefa em partes menores (`with_parent`) |
| Transição recusada (`InvalidTransition`) | Estado atual não permite | Consultar o estado com `get_task` antes de mover |
| Erro "no such table" em testes | Regressão antiga do pool `:memory:` | Já corrigida; se reaparecer, rodar `cargo test -p zylos-swarm-orchestrator` e abrir caso de regressão |

---

## 4. Nível Júnior — Execução Guiada (para você ou para o agente zylos)

### 4.1 Conferir que compila

Passo: rodar a checagem do crate.
Comando: `cargo check -p zylos-swarm-orchestrator`
Entrada: nada. Saída esperada: `Finished` sem erro.

### 4.2 Rodar os testes

Passo: rodar a suíte de testes do crate.
Comando: `cargo test -p zylos-swarm-orchestrator`
Entrada: nada. Saída esperada: `test result: ok` e nenhuma falha; anote a contagem que
aparecer.

### 4.3 Ver os agentes do swarm pelo gateway

Passo: com o `zylos-gateway` rodando, listar os agentes registrados.
Comando: `curl -s http://127.0.0.1:3000/api/v1/agents`
Entrada: gateway no ar. Saída esperada: JSON com a lista de agentes (id, nome, estado,
capacidades, carga, tarefas). Sem agente registrado, a lista vem vazia — nada é inventado.

### 4.4 Ver a topologia do enxame

Passo: conferir nós e arestas (controle e dependências entre tarefas).
Comando: `curl -s http://127.0.0.1:3000/api/v1/swarm/topology`
Entrada: gateway no ar. Saída esperada: JSON com os nós (gateway, orquestrador, agentes)
e as arestas.

Observação: não existe rota de estatísticas do swarm (tipo `stats`) exposta no gateway
ainda; as estatísticas só saem pela API Rust (`SwarmOrchestrator::stats()`).

### 4.5 Registrar um agente novo

Passo: registrar (ou atualizar) um agente no swarm.
Comando: `curl -s -X POST http://127.0.0.1:3000/api/v1/agents -H "Content-Type: application/json" -d "{\"nome\":\"meu-agente\",\"capacidades\":[\"rust\"],\"max_concurrent\":2}"`
Entrada: o corpo com nome obrigatório (capacidades e máximo opcionais). Saída esperada:
confirmação de registro; conferir depois com `GET /api/v1/agents`.

### 4.6 Quando parar e pedir ajuda (gate humano)

- Teste falhando e você não entende o porquê: pare, guarde a saída completa do
`cargo test` e peça ao agente do zylos para investigar antes de mudar código.
- `CircuitOpen` repetindo: não aumente o limite sem antes entender quem está aninhando
os spawns; peça análise ao agente.
- Banco do swarm aparentemente corrompido: não apague por conta própria; faça cópia do
arquivo apontado por `ZYLOS_SWARM_DB` antes de qualquer tentativa.

### 4.7 Glossário

| Termo | Definição |
|-------|-----------|
| **DAG** | Grafo direcionado sem ciclos que modela as dependências entre tarefas |
| **Toposort** | Ordenação em que cada tarefa vem depois das suas dependências |
| **Capability** | Etiqueta de habilidade declarada por agente e exigida por tarefa (casamento exato) |
| **Load balancing** | Distribuição das tarefas pelo agente com menor carga atual |
| **Retry** | Nova tentativa de uma tarefa falhada; cada tarefa declara o máximo (padrão 3) |
| **Hop count** | Profundidade de spawns aninhados; o circuit breaker bloqueia acima do limite |
| **Crash recovery** | O estado do enxame sobrevive a reinícios porque fica no SQLite WAL |

---

## 5. Referências Cruzadas

- Código: `crates/zylos-swarm-orchestrator/src/lib.rs` e `crates/zylos-swarm-orchestrator/src/hop_count.rs`
- Manifesto do crate: `crates/zylos-swarm-orchestrator/Cargo.toml`
- Rotas do gateway: `apps/zylos-gateway/src/agents_api.rs`
- Migrações (padrão compartilhado): `crates/zylos-migracoes`
- Índice de documentos: `docs/INDICE.md` (atualize com `cargo xtask indice` depois de editar este runbook)

Não existem ainda: playbook pai em `playbooks/`, workflow SOAR correspondente e
`docs/soar/runbooks/*.runbook.yaml` para este crate. Quando forem criados, linque-os aqui
e atualize o índice de runbooks.

## Complemento de 2026-12-30: tarefa travada pela que falhou (96.8)

Quando uma tarefa falha ou é cancelada, todas as que dependem dela param, com o motivo "parada: depende de", o nome da tarefa e o que houve com ela.

No app, isso aparece na tela Empresas: a tarefa que espera por outra mostra "parada: depende de", o número e o nome da que falhou ou foi recusada. O botão "Trabalhar" na tarefa que falhou a repete, e as outras se soltam quando ela terminar.

1. Leia o motivo e abra a tarefa citada.
2. Conserte a causa e mande tentar de novo **essa** tarefa. As dependentes voltam para a fila sozinhas.

| Item | O que entrega | Onde está no código |
|---|---|---|
| 96.8 | Tarefa que falha avisa as que dependem dela | `crates/zylos-swarm-orchestrator/src/lib.rs` e `crates/zylos-empresa/src/lib.rs` |

## Ver também

- [Runbook — zylos-goals (Sistema de Metas e OKRs)](zylos-goals.md)
- [Runbook — zylos-personalities (Personalidades de Agentes)](zylos-personalities.md)
