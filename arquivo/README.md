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

## Ficaram no workspace sem dono, reservados

Ver `RESERVADOS` em `examples/tests/arquitetura.rs`: `zylos-mobile` (25.3 e F29).
O `zylos-visual-qa` ganhou dono na F39.102: o `zylos-rastreador`. O `zylos-hermes-adapter`, que também estava aqui, foi
apagado na F27.7: o perfil Hermes vive no servidor MCP do gateway.
