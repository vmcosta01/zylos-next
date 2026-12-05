# Relatório de engenharia reversa por leitura: SapienXai/AgentOS
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
|---|---|
| Repo | SapienXai/AgentOS |
| Commit | `7be3934ff07f5ad0dc64e4974ee37b2b15f5807c` |
| Data | 2026-12-02T12:55:53+03:00 |
| Licença | MIT (`LICENSE:1`) |
| Linguagens | TypeScript (913 `.ts`, 188 `.tsx`, 46 `.mjs`, 12 `.cjs`, 6 `.js`), Rust (backend Tauri em `apps/desktop/src-tauri/src/main.rs`), JSON (333), Markdown (118) |
| Arquivos versionados | 1957 |

Este repositório **não é trivial**. Possui 1957 arquivos, uma camada de aplicação Next.js densa, um backend desktop em Rust via Tauri e uma bateria extensa de scripts de certificação de contrato contra o runtime OpenClaw. A rodada esperava "times de trabalhadores digitais com supervisão humana"; o código confirma integralmente essa expectativa através de serviços de força de trabalho, controle humano e provisionamento de workspaces.

## 2. Propósito e público

O README diz que o AgentOS é "an open-source operating layer for building and running teams of digital workers" (`README.md:12`). O código faz exatamente isso: fornece um painel de controle (Mission Control) onde um operador humano cria workspaces, define agentes, submete missões, aprova ações sensíveis e inspeciona execuções ao vivo. O público alvo são operadores humanos gerenciando múltiplos agentes de IA autônomos ou semiautônomos conectados a canais externos e ferramentas.

## 3. Arquitetura e stack

A arquitetura é uma aplicação web Next.js (`package.json:11`, `package.json:19`) servindo como plano de controle sobre o runtime OpenClaw.

*   **Frontend/SSR**: Next.js 16 (`package.json:85`), React 19 (`package.json:88`), TypeScript.
*   **Desktop**: Tauri 2 (`package.json:78`) com backend em Rust (`apps/desktop/src-tauri/src/main.rs:1`). O processo Rust gerencia o ciclo de vida da janela, bandeja do sistema e inicia o servidor Next.js embutido em modo release (`apps/desktop/src-tauri/src/main.rs:439`).
*   **Runtime de Agentes**: OpenClaw Gateway, acessado via cliente nativo WebSocket (`@openclaw/gateway-client` versão `2026.11.10` em `package.json:68`).
*   **Persistência de Estado**: Baseada em sistema de arquivos local (JSON atômico). Não há banco de dados relacional no próprio AgentOS; ele depende do estado do OpenClaw e grava seus próprios registros em diretórios como `.mission-control` (`lib/agentos/application/task-review-service.ts:71`).
*   **Validação**: Zod (`app/api/human-control/route.ts:2`).

## 4. Funcionalidades principais

### 4.1. Plano de Controle e Provisionamento de Workspace
O que faz: Orquestra a criação de um workspace completo a partir de um blueprint, aplicando composição, vinculando conhecimento e provisionando agentes.
Onde: `lib/agentos/application/workspace-provisioning-service.ts:254` (`startWorkspaceProvisioning`).
Como funciona: Usa uma máquina de estados persistida em arquivo JSON. Adquire um lease de provisionamento (`lib/agentos/application/workspace-provisioning-service.ts:330`) para evitar concorrência, executa passos ordenados (`validating`, `materializing`, `bootstrapping`, etc., definidos em `lib/agentos/application/workspace-provisioning-service.ts:91`) e permite retentativas automáticas se o estado falhar.

### 4.2. Força de Trabalho e Missões
O que faz: Projeta tarefas do OpenClaw em "missões" coesas com árvore de trabalho, linha do tempo e entregáveis.
Onde: `lib/agentos/application/workforce-service.ts:71` (`getWorkforceMissionList`).
Como funciona: Lê os registros de despacho e tarefas do snapshot do Mission Control, constrói sementes de missão (`lib/agentos/application/workforce-service.ts:156`) e projeta o estado consolidado verificando atenção humana pendente e status dos runtimes filhos.

### 4.3. Controle Humano (HITL)
O que faz: Permite que o operador aprove, negue, responda ou descarte itens de atenção gerados pelos agentes.
Onde: `app/api/human-control/action/route.ts:31`.
Como funciona: Valida a entrada com Zod (`app/api/human-control/action/route.ts:42`), exige permissão de produto `runtime.inspect` (`app/api/human-control/action/route.ts:43`), verifica se o item existe no snapshot atual para evitar mutações cegas (`app/api/human-control/action/route.ts:42`) e despacha o método nativo correspondente para o gateway OpenClaw (ex: `exec.approval.resolve` em `app/api/human-control/action/route.ts:114`).

### 4.4. Política de Ação no Navegador
O que faz: Bloqueia ou exige aprovação para ações sensíveis executadas por agentes em navegadores autenticados.
Onde: `lib/agentos/browser-accounts/action-policy.ts:20` (`evaluateBrowserActionPolicy`).
Como funciona: Testa a descrição da ação contra uma lista de expressões regulares estritas que cobrem mudanças de senha, MFA, compras e exclusões em massa (`lib/agentos/browser-accounts/action-policy.ts:3`). Se houver correspondência e infraestrutura de aprovação estiver disponível, retorna `require_approval`; caso contrário, `block`.

### 4.5. Operações Agendadas (Cron)
O que faz: Gerencia jobs cron nativos do OpenClaw com auditoria e verificação de segurança.
Onde: `lib/agentos/application/operations-service.ts:87` (`createOperation`).
Como funciona: Exige que o gateway anuncie capacidade de mutação cron (`lib/agentos/application/operations-service.ts:188`), verifica políticas de acesso a contas (`lib/agentos/application/operations-service.ts:193`) e grava cada mutação num registro de auditoria JSON (`lib/agentos/application/operations-service.ts:127`).

### 4.6. Revisão de Tarefas
O que faz: Registra decisões humanas (aceitar, continuar, retentar, descartar) sobre o resultado de uma tarefa.
Onde: `lib/agentos/application/task-review-service.ts:16` (`writeTaskReview`).
Como funciona: Persiste a resolução num arquivo nomeado pelo hash SHA-256 do ator e da chave da tarefa (`lib/agentos/application/task-review-service.ts:65`), usando escrita atômica com rename (`lib/agentos/application/task-review-service.ts:36`).

## 5. Modelo de extensão / integrações / APIs expostas

O AgentOS não expõe API pública para terceiros; ele consome a API do OpenClaw Gateway e expõe rotas internas da aplicação Next.js para sua própria interface.
*   **OpenClaw Gateway**: Integração profunda via WebSocket e métodos RPC (`chat.send`, `sessions.create`, `cron.add`, etc.). A matriz de capacidades é verificada dinamicamente (`lib/agentos/application/operations-service.ts:50`).
*   **Browser Worker**: Comunicação via socket Unix (`/tmp/agentos-browser-worker.sock`) ou HTTP remoto para gerenciar perfis e sessões do Chromium (`lib/agentos/browser-accounts/browser-worker-client.ts:143`).
*   **APIs Internas**: Rotas em `app/api/*` (ex: `app/api/gateway/control/route.ts:33` para start/stop/restart do gateway).

## 6. Estado, persistência, memória

Não há banco de dados SQL. Todo o estado do AgentOS é baseado em arquivos no sistema de arquivos:
*   **Registros de Provisionamento**: JSON atômico em `WORKSPACE_PROVISIONING_ROOT` (`lib/agentos/application/workspace-provisioning-service.ts:268`).
*   **Auditoria de Operações**: `registry.json` dentro do diretório `.mission-control/operations` (`lib/agentos/application/operations-service.ts:30`).
*   **Revisões de Tarefas**: Arquivos JSON individuais em `.mission-control/reviews/` (`lib/agentos/application/task-review-service.ts:66`).
*   **Políticas de Acesso**: `account-access-policy.json` (`lib/agentos/application/account-access-policy-service.ts:20`).
*   **Memória de Conhecimento**: Delegada ao OpenClaw via configuração de `extraPaths` apontando para `knowledge/sources` no workspace (`lib/agentos/application/workspace-native-knowledge-service.ts:25`).

## 7. Segurança

A postura de segurança é defensiva e centrada na proteção do operador:
*   **Redação de Segredos**: Funções dedicadas limpam erros e textos antes de enviá-los ao cliente (`lib/agentos/acl/openclaw.ts:19`, `lib/agentos/application/workforce-service.ts:278`).
*   **Autorização de Produto**: Rotas exigem permissões específicas (ex: `lifecycle.manage`, `runtime.inspect`, `security.manage`) verificadas por `requireAgentOsProductPermission` (`app/api/gateway/control/route.ts:34`).
*   **Preflight Nativo**: Mutações no gateway passam por `requireAgentOsOpenClawPreflight`, que valida escopos e classes de segurança (`app/api/human-control/action/route.ts:62`).
*   **Proteção de Instância**: Autenticação básica local com cookie de sessão para proteger o painel contra acesso indevido na rede (`app/api/auth/protection/route.ts:38`).
*   **Isolamento de Navegação Desktop**: O Tauri restringe a navegação da WebView estritamente ao loopback na porta permitida (`apps/desktop/src-tauri/src/main.rs:272`). URLs externas são abertas apenas via API nativa do sistema operacional após validação rigorosa, limitando até mesmo URLs de autenticação automática estritamente ao domínio `auth.openai.com` com parâmetros OAuth exatos (`apps/desktop/src-tauri/src/main.rs:391`).
*   **Política de Ação Sensível**: Regex bloqueia alterações de senha, compras e exclusões em massa no navegador automatizado (`lib/agentos/browser-accounts/action-policy.ts:7`).

## 8. Build, testes, CI

*   **Build Web**: `pnpm build` executa `next build` (`package.json:19`).
*   **Build Desktop**: `pnpm desktop:build` prepara assets, compila o binário Tauri e roda auditoria (`package.json:15`).
*   **Testes**: Node test runner nativo (`package.json:63`), Playwright para aceitação de canais no navegador (`package.json:64`).
*   **Certificação de Contrato**: Bateria massiva de scripts em `scripts/` (ex: `openclaw-runtime-certification.ts`, `openclaw-human-control-certification.ts`) que sobem gateways OpenClaw descartáveis em loopback, executam probes de métodos RPC, validam formas de resposta e garantem que o contrato do gateway não quebrou entre versões (`scripts/openclaw-runtime-certification.ts:140`).

## 9. Pontos de atenção e riscos

*   **Licença**: MIT (`LICENSE:1`). Permite uso comercial, modificação e distribuição. Risco legal baixo para adoção de ideias ou padrões.
*   **Acoplamento Extremo ao OpenClaw**: O AgentOS não é um motor de agentes independente; é uma UI/plano de controle acoplado aos métodos RPC exatos do OpenClaw Gateway. Se o OpenClaw mudar o contrato, o AgentOS quebra. A própria existência de dezenas de scripts de certificação de contrato prova esse risco.
*   **Persistência Frágil**: O uso intensivo de arquivos JSON locais com locks baseados em promises em memória (`lib/agentos/application/operations-service.ts:31`) significa que múltiplas instâncias do servidor ou reinicializações abruptas podem corromper o estado.
*   **Segurança de Regex**: A política de ação do navegador (`lib/agentos/browser-accounts/action-policy.ts:7`) usa regex heurística. Um agente instruído a usar sinônimos não listados pode contornar o bloqueio.

## 10. Escopo da leitura

Foi lido o manifesto do pacote, contratos TypeScript, serviços de provisionamento, força de trabalho, operações, revisão de tarefas, políticas de acesso, cliente de browser worker, ACL, roteadores da API Next.js, hooks de stream de tarefas, backend Rust do Tauri, scripts de certificação de runtime e controle humano, e relatórios de compatibilidade estática. Ficaram de fora os 188 arquivos TSX de componentes de UI detalhados e os 634 arquivos na pasta `docs/`.

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área

A rodada esperava "Times de trabalhadores digitais com supervisão humana" e indicou "já coberto". A leitura do código confirma que a expectativa era precisa: o AgentOS implementa exatamente orquestração multiagente com HITL, mas o faz como uma camada de apresentação e roteamento sobre o OpenClaw, utilizando JSON em disco e TypeScript. O zylos-next já possui a infraestrutura de execução nativa, segura e persistente que o AgentOS tenta orquestrar por cima de outro runtime.

*   **Coordenação Multiagente e Força de Trabalho**: O AgentOS projeta missões e árvores de trabalho (`lib/agentos/application/workforce-service.ts:341`). O zylos já tem `crates/zylos-swarm-orchestrator` (decomposição de tarefas, DAG de dependências, balanceamento de carga), `crates/zylos-empresa` (cargos, chefes, quadro de tarefas, orçamento) e `crates/zylos-bot-system` (DAGExecutor, LifecycleManager).
*   **Supervisão Humana (HITL)**: O AgentOS usa uma caixa de entrada de controle humano e aprovações via API (`app/api/human-control/action/route.ts:31`). O zylos cobre isso nativamente com `crates/zylos-approval` (portões HITL para ações externas) e `crates/zylos-agent-shield` (camada de segurança e filtragem).
*   **Provisionamento de Workspace**: O AgentOS tem uma máquina de estados complexa em TS para criar workspaces (`lib/agentos/application/workspace-provisioning-service.ts:254`). O zylos aborda isso via `crates/zylos-sandbox` (isolamento WASM/Docker por agente) e `crates/zylos-templates` (blueprints de agentes).
*   **Política de Acesso e Segurança**: O AgentOS bloqueia ações sensíveis via regex (`lib/agentos/browser-accounts/action-policy.ts:7`) e mantém políticas em JSON. O zylos utiliza `crates/zylos-router` (roteamento aterrado com coleira para impedir desvios de escopo) e `crates/zylos-egress` (detecção de PII/secrets antes do envio).
*   **Persistência de Auditoria e Revisão**: O AgentOS grava revisões e auditorias em arquivos JSON locais (`lib/agentos/application/task-review-service.ts:64`, `lib/agentos/application/operations-service.ts:30`). O zylos possui `crates/zylos-audit-log` (trilha de auditoria com hash de argumentos) e `crates/zylos-evidence-ledger` (log append-only assinado criptograficamente com Merkle tree).
*   **Conhecimento Nativo (RAG/Memória)**: O AgentOS configura caminhos extras no OpenClaw (`lib/agentos/application/workspace-native-knowledge-service.ts:147`). O zylos tem seu próprio motor em `crates/zylos-rag` e `crates/zylos-memory-system` (grafo de contexto com SQLite WAL).
*   **Desktop App**: O AgentOS usa Tauri (`apps/desktop/src-tauri/src/main.rs:1`). O zylos tem `apps/zylos-desktop` com gerenciamento de estado do gateway em Rust (`apps/zylos-desktop/src-tauri/src/estado.rs:13`).

**Veredito Final**

*   **Item 34.3 (coordenação multiagente)**: JÁ COBERTO. O `zylos-swarm-orchestrator` e `zylos-empresa` fornecem a coordenação via DAG e hierarquia de cargos nativamente em Rust, superando a projeção baseada em arrays JSON do AgentOS.
*   **Item 34.4 (portão diferencial)**: JÁ COBERTO. O `zylos-approval` implementa os portões HITL que o AgentOS faz via rotas HTTP para o OpenClaw.
*   **Item 34.1 (risco de comando)**: JÁ COBERTO. O `zylos-router` (coleira) e o `zylos-agent-shield` substituem as regex heurísticas de política de navegador do AgentOS por restrições determinísticas de escopo.
*   **Item 34.2 (rastro→teste de regressão)**: JÁ COBERTO. O `zylos-audit-log` e `zylos-cerebelo` (test-ratchet) cobrem a trilha de auditoria que o AgentOS salva em arquivos JSON soltos.
*   **SÓ IDEIA**: A máquina de estados de provisionamento com leases e retentativas atômicas (`lib/agentos/application/workspace-provisioning-service.ts:287`) é um padrão de resiliência robusto. Ideia: estender `zylos-task-durability` (crates/zylos-task-durability/src/lib.rs:168) que já fornece `Lease`, `TaskDurabilityEngine` e `ControlAction`, integrando ao `zylos-sandbox` (crates/zylos-sandbox/src/docker_sandbox.rs:205) ou `zylos-templates` (crates/zylos-templates/src/lib.rs:62) para garantir idempotência na criação de ambientes, usando a persistência SQLite existente em vez de `tokio::sync::Mutex` ad-hoc (apps/zylos-desktop/src-tauri/src/atualizacao.rs:110 usa `std::sync::Mutex`, não `tokio::sync::Mutex`), nunca copiando o código TypeScript. Motivo: o zylos já tem o motor de leases resiliente em `zylos-task-durability`, basta estendê-lo para setup de workspaces. [corrigido 02/12]

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 65 |
| Corretas de primeira | 65 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
