# arquivo/

Código que saiu da compilação na fase F24 (docs/PLANO-100.md): crates e módulos que nenhum app
usava. Fica aqui, com o histórico do git, para consulta e para ser trazido de volta se uma fase
precisar. Não é membro do workspace (`exclude = ["arquivo"]` no `Cargo.toml` da raiz), não roda
no CI e não entra no detector de simulação (`examples/tests/regras.rs`).

O teste `examples/tests/arquitetura.rs` garante que não voltem a aparecer crates sem dono no
workspace: todo crate precisa ser dependência (direta ou não) de um app, teste, exemplo, `xtask`
ou ter binário próprio, ou estar na lista `RESERVADOS` com a tarefa do TRACKRECORD que vai ligá-lo.

**Para trazer algo de volta:** `git mv arquivo/crates/X crates/X`, incluir em `members` e ligar a
um app no mesmo PR (senão o teste de arquitetura falha). Os `Cargo.toml` daqui usam
`workspace = true`, então só compilam de novo dentro do workspace.

## Crates (`arquivo/crates/`)

Conferido em 2026-12-01 com `cargo metadata` sobre o master `6acc349`: nenhum pacote do
workspace dependia deles.

| Crate | O que era | Onde está a função hoje / quem pode reaproveitar |
|---|---|---|
| `zylos-a2m` | Mensagens agente-a-agente com arquivos (SQLite) | Substituído pelo A2A padrão (27.17). Consultar para anexos e recibos de entrega |
| `zylos-ag-ui` | Tipos e codificação AG-UI | Reimplementado em `zylos-agente::agui` (tradutor de eventos) e `zylos-gateway::agui_api`. O pacote AG-UI reutilizável é a 25.1j |
| `zylos-bot-system` | Ciclo de vida de agentes, DAG, P2P, DSL de workflow (fase 0-2) | Agente: `zylos-agente` (subagentes, durável); DAG: `zylos-fluxos` |
| `zylos-brief` | Resumo da manhã (calendário e metas eram TODO) | Sem equivalente. O "o que precisa de você" está na aba Triagem do cockpit, que lê as APIs reais. Pode virar fluxo de exemplo na F25 |
| `zylos-cerebelo` | Checkpoint/rollback com shadow-git e catraca de testes | Sem dono. Consultar na 25.1e (minerador de skills, otimizador) ou 25.1l (laço testa-corrige) |
| `zylos-core` | Tipos base (AgentId, CoreError) que nenhum crate usava | Cada crate tem os seus; nada a reaproveitar |
| `zylos-docker` | Contêiner por agente com aprovação | `zylos-sandbox::docker_sandbox` e `executor_conteiner` (F17) |
| `zylos-learn` | Laço aprender, persistir, aplicar | Sem dono. Consultar na 25.1e |
| `zylos-mobile` | Servidor MCP para o celular (fase 3), com chave, limite e anexos próprios. Nenhum programa o abria. Arquivado em 2027-01-01 | O app é `apps/zylos-celular` e o pareamento vive em `zylos-gateway` (`relay_api`, `celular/`), da F29. O servidor MCP de verdade é `zylos-mcp-servidor` com `zylos-gateway::mcp_servidor_api` (F27.1) |
| `zylos-model-config` | Modelo por bot com herança global, bot, conversa | Modelo por bot já vive no `zylos-gateway::bots_api` e em `zylos-pensar` (provedores, F28) |
| `zylos-proof` | Motor de prova com 5 níveis de "ground" | Livro de evidências (`zylos-evidence-ledger`, F14) e `zylos-verification` (3 níveis) |
| `zylos-resolver` | DAG com fronteira BFS e checkpoint | `zylos-fluxos` e `zylos-agente::duravel` |
| `zylos-spaces` | Páginas markdown hierárquicas (aba Docs) | O cockpit não tem aba Docs; `spaces_api.rs` do gateway é outro conceito (grupo de conversas e agentes). Documentos indexados: `documentos_api.rs` |
| `zylos-task-durability` | Lease SQL com heartbeat, circuit breaker | Execução durável: `zylos-agente::duravel`. O lease para várias réplicas é a 26.5: trazer daqui quando ela começar |
| `zylos-templates` | Modelos de bot compartilháveis | Personas: `zylos-personalities` (F9); assistente inicial do desktop (F19.C1) |
| `zylos-triage` | Triagem em dois estágios (regras e modelo) | Triagem de mensagens do SOAR: `zylos-soar::triage_message` (também arquivado). Aba Triagem do cockpit lê APIs reais |
| `zylos-router` | Roteamento "grounded" com limites e canais Feishu/WeChat (fase 2). Arquivado em 2026-12-09 | A 25.1k fez o roteamento de modelos em `zylos-agente::roteador` (`CerebroRoteado`) e os canais Discord/WhatsApp em `zylos-gateway::canais_nativos` |
| `zylos-soar` | Motor de playbooks SOAR próprio e `webhook.rs` (sem autenticação, nunca montado). Arquivado no F20 (20.5, 2026-12-02) | O SOAR real são fluxos com gatilho de incidente (F21, ADR-063, `zylos-gateway::soar_api` + `zylos-fluxos`) |

## Módulos (`arquivo/modulos/`)

Partes de crates vivos que nenhum código chamava e que o detector de simulação (13.5) marcava
para a F24.

| Arquivo | O que era | Onde está a função hoje |
|---|---|---|
| `zylos-browser/headless.rs` | Navegador "headless" que inventava título e tempo de carga | `zylos-browser::cdp` (Chrome de verdade) |
| `zylos-browser/fingerprint.rs` | Impressão digital determinística do navegador | Sem uso |
| `zylos-browser/context.rs` | Contexto por agente com caixa de permissões | Sem uso; aprovações vivem no `zylos-approval` (F15) |
| `zylos-sandbox/browser_antidetect.rs` | Pool de perfis anti-detecção | Sem uso |
| `zylos-sandbox/browser_profile_store.rs` | Índice SQLite de perfis de navegador | `cdp::OpcoesNavegador::perfil` |
| `zylos-sandbox/screen_share.rs` | VNC que rodava `echo` no lugar do servidor | Ver o computador: `zylos-computer-view` |
| `zylos-sandbox/secure_input.rs` | Digitação de credencial simulada | Segredos: `zylos-vault` e cofre por tenant do gateway |

Arquivados em 2026-12-30, na limpeza das peças soltas (`docs/deriva/pecas-soltas.txt`). Vieram do
código inicial, e nenhum programa os usava:

| Arquivo | O que era | Onde está a função hoje |
|---|---|---|
| `zylos-agent-shield/output_sanitizer.rs` | Limpeza de segredos na saída | `zylos-egress` (`varredura` e `mascara`) |
| `zylos-agent-shield/resource_limiter.rs` | Limites de CPU, memória e processos | `zylos-sandbox` (`executor_conteiner` e `docker_sandbox`) |
| `zylos-auth/crdt.rs` e `presence.rs` | Edição a várias mãos e quem está na página | `zylos-gateway::crdt_sync` |
| `zylos-live-comm/gateway.rs`, `auth.rs`, `openapi.rs` e `rate_limit.rs` | Um segundo gateway, com login por JWT de senha padrão no código, limite de pedidos e descrição da API | `zylos-gateway`, com `zylos-auth` no login; cada rota cara tem o seu teto, sem um limite geral de pedidos |
| `zylos-live-comm/equivalence_approval.rs` | Aprovação reaproveitada por ação igual | `zylos-approval` (ADR-014) |
| `zylos-live-comm/sentinel.rs` e `soar_bridge.rs` | Alertas e ponte com o SOAR | `zylos-sentinel` e `zylos-gateway::soar_api` |
| `zylos-live-comm/task_durability.rs` | Fila de tarefas com posse por prazo (lease) e heartbeat | Retomar execução: `zylos-agente::duravel`. A posse por prazo, para várias réplicas, é a 26.5: ver também o crate `zylos-task-durability` acima |
| `zylos-memory-system/task_store.rs` | Fila de tarefas em SQLite; nem era compilada | `zylos-agente::duravel` |
| `zylos-memory-system/auto_improvement.rs` | Laço de melhoria | `zylos-evolucao` |
| `zylos-memory-system/lancedb_adapter.rs` e `qdrant_adapter.rs` | Bancos de vetores de fora, atrás de opções nunca ligadas | O índice local de `zylos-rag` |
| `zylos-memory-system/rerank.rs` | Reordenação por pesos fixos, a partir de um resumo da pesquisa | `zylos-rag` reordena com um modelo, sem pesos nem resumo |
| `zylos-memory-system/session_goal.rs` | Meta da sessão com critérios e provas | `zylos-agente::objetivo` |
| `zylos-personalities/guardrails.rs` | Regras por papel e recurso | `zylos-agente::governanca` |
| `zylos-personalities/plan_first_gate.rs` | Plano aprovado antes de agir | `plano.apresentar` e o modo de plano de `zylos-agente` (`modos` e `plano_tarefa`) |
| `zylos-personalities/rate_limiter.rs` | Limite por papel | `zylos-gateway::cotas` |
| `zylos-skills/scheduler.rs` | Rotinas por horário ou gatilho, em memória | Os gatilhos do zylos: `zylos-gateway::gatilhos_api` |
| `zylos-skills/miner.rs` | Mineração de skills nos registros | O minerador de `zylos-evolucao` |
| `zylos-skills/debt.rs` | Lista de marcas `shortcut:` no código, com nota por arquivo. Arquivado em 2027-01-01 | Sem uso; a dívida do projeto à vista fica em `docs/deriva/` |
| `zylos-skills/export.rs` | Cópia de skills para os formatos do Cursor e do Claude. Arquivado em 2027-01-01 | As skills já são `SKILL.md`, que o Claude Code lê direto |
| `zylos-skills/glossary.rs` | Índice de termos para juntar ao contexto. Arquivado em 2027-01-01 | Sem uso em código; os termos estão em `skills/GLOSSARY.md` |
| `zylos-skills/hierarchy.rs` | Três níveis de skill (planejar, domínio, operação única). Arquivado em 2027-01-01 | Sem uso; a escolha de skill é `zylos-skills::escolha` |
| `zylos-skills/trajectory.rs` | Conversão de um handoff em contrato de skill. Arquivado em 2027-01-01 | O minerador de `zylos-evolucao` aprende skills das execuções |
| `zylos-verification/ground_adapter.rs` | Ponte com o `zylos-proof`, já arquivado | Sem uso |
| `zylos-agent-shield/host_allocator.rs` | Contador de memória do processo, que só valia para quem o chamasse. Arquivado em 2027-01-01 | Os limites de `zylos-sandbox`, para o que o bot executa |
| `zylos-live-comm/cache.rs` | Cache de respostas HTTP da tela. Arquivado em 2027-01-01 | Sem uso; o zylos é local |
| `zylos-live-comm/outcome.rs` | Resultado "não sei se deu certo" para escrita que caiu no meio. Arquivado em 2027-01-01 | Sem uso neste formato; a execução durável é `zylos-agente::duravel` |
| `zylos-memory-system/context_room.rs` | Pacote versionado de fontes, decisões e tarefas. Arquivado em 2027-01-01 | Sem uso; a conversa e o projeto guardam o contexto |
| `zylos-memory-system/document_spaces.rs` | Páginas com versão e dono. Arquivado em 2027-01-01 | Documentos indexados: `documentos_api.rs` |
| `zylos-memory-system/migration.rs` | Importação das memórias do Hermes. Arquivado em 2027-01-01 | Sem uso; a ponte com o Hermes já tinha saído na F27.7 |
| `zylos-memory-system/mental_models.rs` | Modelo de cada pessoa, com busca por semelhança. Arquivado em 2027-01-01 | Sem uso; as memórias da pessoa vivem no grafo de contexto |
| `zylos-memory-system/typed_semantic.rs` | Embrulho da memória por tipo. Arquivado em 2027-01-01 | `MemoryKind`, no próprio grafo |
| `zylos-personalities/routine_catalog.rs` | Catálogo de rotinas por papel. Arquivado em 2027-01-01 | Os gatilhos: `zylos-gateway::gatilhos_api` |
| `zylos-verification/finding_validator.rs` | Achado conferido por três ou mais fontes. Arquivado em 2027-01-01 | `AdversarialPanel`, no mesmo pacote |
| `zylos-verification/rsi.rs` | Experimento em fases travadas. Arquivado em 2027-01-01 | `zylos-avaliacao` e `zylos-evolucao` |
| `zylos-verification/screenshot_verification.rs` | Conferência de captura de tela. Arquivado em 2027-01-01 | `zylos-visual-qa` |
| `zylos-verification/tot_reasoning.rs` | Busca de raciocínio em árvore. Arquivado em 2027-01-01 | Sem uso |

## Ficaram no workspace sem dono, reservados

Nenhum hoje. O `zylos-mobile`, o último, foi arquivado quando a F29 entregou o celular por outro caminho.
O `zylos-visual-qa` ganhou dono na F39.102: o `zylos-rastreador`. O `zylos-hermes-adapter`, que também estava aqui, foi
apagado na F27.7: o perfil Hermes vive no servidor MCP do gateway.
