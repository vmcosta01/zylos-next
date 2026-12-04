# Catálogo — lote 808

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 3 · descartar 47 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [human-agent-society/coral](https://github.com/human-agent-society/coral) | garimpar | Orquestrador Python real de agentes de código autônomos com gateway LiteLLM embutido, sandbox por provedor, laço eval/grader e heartbeat — código sólido, mas em Python e o plano já cobre a maioria dos mecanismos; serve mais como referência de design que como código reaproveitável. |
| 2 | [supabase/cli-monorepo-sandbox](https://github.com/supabase/cli-monorepo-sandbox) | garimpar | É a CLI do Supabase (Go, DevOps de banco/edge functions) sem relação direta com agentes, mas contém um mecanismo pequeno, concreto e reaproveitável: detecção por variáveis de ambiente de que a CLI está sendo invocada por um agente de código, com flag de anulação; o resto é SQL/diff/migrações que o plano já cobre ou não usa. |
| 3 | [supabase/rusty_v8](https://github.com/supabase/rusty_v8) | garimpar | Crate real e maduro de bindings Rust para o V8 (MIT, testes, CI, exemplos) que pode substituir o QuickJS como motor JS do sandbox/code mode, mas pesado de compilar e o plano já cobre JS com QuickJS. |
| 4 | [human-agent-society/reef-eval](https://github.com/human-agent-society/reef-eval) | descartar | Framework Python de avaliação de benchmarks (Harbor) com tarefas embutidas em Docker; código real, mas não é componente de agente Rust reutilizável para o zylos. |
| 5 | [supabase/.github](https://github.com/supabase/.github) | descartar | É apenas um repositório de configuração organizacional do GitHub (templates de issue/PR, workflow de quadro, funding) — nenhum código real, 0 bytes de código, nada executável ou reaproveitável. |
| 6 | [supabase/actions](https://github.com/supabase/actions) | descartar | Não há código nenhum: só 5 workflows do GitHub Actions e um README, sem licença e sem bytes de código; não há mecanismo em Rust nem nada reaproveitável para o zylos. |
| 7 | [supabase/atlasctl](https://github.com/supabase/atlasctl) | descartar | Código Go real e bem feito, mas é uma CLI declarativa para medições de rede do RIPE Atlas — nada compartilha domínio ou mecanismo com o zylos. |
| 8 | [supabase/benchmarks](https://github.com/supabase/benchmarks) | descartar | É infraestrutura de benchmark de carga do Supabase (Terraform + k6 + PocketBase em Go/Svelte), sem relação com agentes de IA em Rust; sem licença declarada. |
| 9 | [supabase/builderday](https://github.com/supabase/builderday) | descartar | Site de evento (Builder Day) em Next.js/TypeScript, sem licença; nada de agentes, gateway, execução de código ou mecanismos reaproveitáveis ao zylos. |
| 10 | [supabase/gcp-bigquery-client](https://github.com/supabase/gcp-bigquery-client) | descartar | Cliente async de BigQuery em Rust com código real, mas sem nenhum mecanismo geral reaproveitável pelo zylos — é SDK de um serviço específico do GCP, fora do escopo do plano. |
| 11 | [supabase/go-tpc](https://github.com/supabase/go-tpc) | descartar | Ferramenta de benchmark TPC-C/TPC-H em Go, sem relação com agentes de IA em Rust; o plano já cobre benchmarks próprios (26.7, 30.10) e nada aqui é reaproveitável. |
| 12 | [supabase/hack-the-base](https://github.com/supabase/hack-the-base) | descartar | Aplicação Next.js/Supabase de demo de autenticação (template do hackathon, incluída sem licença), sem Rust nem mecanismo aproveitável para o zylos. |
| 13 | [supabase/hibp](https://github.com/supabase/hibp) | descartar | Cliente Go pequeno e bem feito para checar senhas vazadas no Pwned Passwords (k-anonimato SHA-1), sem relação com agentes de IA Rust e mecanismo já replicável em poucas linhas. |
| 14 | [supabase/homebrew-tap](https://github.com/supabase/homebrew-tap) | descartar | É apenas um tap do Homebrew com fórmulas Ruby que apontam para binários prontos da Supabase CLI e do dbdev; não há mecanismo reaproveitável, é só distribuição de instaladores. |
| 15 | [supabase/instantdb-to-supabase](https://github.com/supabase/instantdb-to-supabase) | descartar | App web Next.js/TypeScript de migração pontual InstantDB→Supabase (schema, dados, auth, storage), domínio e stack sem relação com o núcleo Rust de agentes do zylos. |
| 16 | [supabase/jit-db-gatekeeper](https://github.com/supabase/jit-db-gatekeeper) | descartar | Módulo PAM em Go/cgo para autenticar conexões PostgreSQL do Supabase (senha/PAT/JWT); não tem Rust, agente, gateway nem ferramenta de IA — sem sobreposição com o zylos. |
| 17 | [supabase/libxgen](https://github.com/supabase/libxgen) | descartar | O repositório não tem nenhum código: a árvore contém apenas o LICENSE, sem arquivos de código para avaliar. |
| 18 | [supabase/middleware](https://github.com/supabase/middleware) | descartar | Biblioteca TypeScript de composição de middleware para fetch handlers web (CORS, feature flags, getEnv multi-runtime); nada toca agentes, gateway de modelos, execução de código, memória ou qualquer mecanismo do zylos. |
| 19 | [supabase/middleware-openfeature](https://github.com/supabase/middleware-openfeature) | descartar | Middleware TypeScript (Supabase/Vercel) para resolução de feature flags OpenFeature; não há nada em Rust nem mecanismo aplicável ao núcleo de agentes do zylos. |
| 20 | [supabase/multiplayer.dev](https://github.com/supabase/multiplayer.dev) | descartar | Demo de chat/cursors em tempo real sobre o serviço hosted do Supabase (Next.js/React), sem mecanismo reaproveitável para um projeto Rust de agentes de IA; aproxima-se só de UI colaborativa, que não é objetivo do zylos. |
| 21 | [supabase/nix-auth-service](https://github.com/supabase/nix-auth-service) | descartar | Scaffolding Python/Nix para gerar esqueletos de serviços systemd (system-manager) da Supabase; nada de Rust, agentes, gateway, execução sandboxada ou mecanismo reaproveitável ao zylos. |
| 22 | [supabase/nix-skel-service](https://github.com/supabase/nix-skel-service) | descartar | Scaffold Nix/CI para empacotar serviços Go do Supabase; Python e Nix, sem Rust nem agente de IA, nada mecanicamente reaproveitável ao zylos. |
| 23 | [supabase/orb-sync-engine](https://github.com/supabase/orb-sync-engine) | descartar | Motor de sincronização de faturamento (Orb) para PostgreSQL, TypeScript/Fastify; domínio e tecnologia sem relação com o zylos, sem mecanismo reaproveitável. |
| 24 | [supabase/plug_caisson](https://github.com/supabase/plug_caisson) | descartar | Biblioteca Elixir pequena para descomprimir corpos de requisição HTTP (gzip/deflate/brotli/zstd) num plug; nada relacionado a agentes de IA, Rust ou qualquer mecanismo do zylos. |
| 25 | [supabase/productions](https://github.com/supabase/productions) | descartar | É um site estático de landing page Next.js para um álbum do Supabase, sem mecanismo reaproveitável para agentes de IA. |
| 26 | [supabase/pulumi-atlas](https://github.com/supabase/pulumi-atlas) | descartar | É só um wrapper fino de Pulumi/Terraform (ponte) para o RIPE Atlas em Go, sem mecanismo reaproveitável para agentes de IA em Rust; nada de gateway, sandbox, memória, MCP ou coordenação de agentes. |
| 27 | [supabase/pulumi-supabase-analytics](https://github.com/supabase/pulumi-supabase-analytics) | descartar | É um provedor Pulumi gerado automaticamente para Logflare/Supabase Analytics — SDKs e boilerplate de infraestrutura como código, sem mecanismo reaproveitável para agentes de IA em Rust. |
| 28 | [supabase/rust-postgres](https://github.com/supabase/rust-postgres) | descartar | É o driver Postgres maduro rust-postgres mantido sob a Supabase; código real e de alta qualidade, mas é biblioteca de cliente de banco, sem relação com gateway/agentes/ferramentas do zylos. |
| 29 | [supabase/scoop-bucket](https://github.com/supabase/scoop-bucket) | descartar | Repositório sem código: são só manifestos JSON de bucket do Scoop e workflows de CI, nada aproveitável ao zylos. |
| 30 | [supabase/sdaudit](https://github.com/supabase/sdaudit) | descartar | Código Go real e bem testado, mas é um auditor de unit files do systemd, sem relação com agentes de IA; só tangencia o zylos na geração do serviço systemd (F20.3), que não precisa de um auditor externo. |
| 31 | [supabase/sdk](https://github.com/supabase/sdk) | descartar | Tooling TypeScript/Go/Python do SDK do Supabase (typegen PostgREST e matriz de conformidade de API), sem relação com agentes de IA em Rust nem mecanismo reaproveitável pelo zylos. |
| 32 | [supabase/shared-types](https://github.com/supabase/shared-types) | descartar | Pacote de tipos/enum TypeScript para a plataforma Supabase (dashboards, permissões FGA, notificações de infra de Postgres) — sem mecanismo executável reaproveitável ao zylos e sem arquivo de licença. |
| 33 | [supabase/slim-services](https://github.com/supabase/slim-services) | descartar | É uma infraestrutura de empacotamento/release (shell/Nix/TS) dos serviços Supabase em imagens magras; nada de agentes de IA, gateway, MCP ou RAG que o plano não cubra melhor. |
| 34 | [supabase/smart-office-demo](https://github.com/supabase/smart-office-demo) | descartar | Demo Next.js/Supabase de escritório inteligente (salas, sensores simulados, tickets fake), TypeScript/Deno sem relação com os mecanismos do zylos e sem licença. |
| 35 | [supabase/supabase-embedded-dashboard](https://github.com/supabase/supabase-embedded-dashboard) | descartar | Dashboard React/Next embutido para gerenciar um projeto Supabase (tabelas, auth, storage, logs, secrets via API de management) — útil só a quem usa Supabase, sem mecanismo reaproveitável para o núcleo Rust do zylos; os únicos trechos com lógica são geração de SQL de introspecção e formulários Zod de config |
| 36 | [supabase/supabase-go](https://github.com/supabase/supabase-go) | descartar | SDK cliente em Go para Supabase (auth, PostgREST, telemetria); nenhum mecanismo de agente, gateway ou orquestração relevante ao zylos. |
| 37 | [supabase/supabase-kt-plugins](https://github.com/supabase/supabase-kt-plugins) | descartar | Plugins Kotlin Multiplatform do cliente Supabase (auth nativa em Compose, GraphQL, fetchers de imagem) sem qualquer relação com agentes de IA, gateway ou orquestração em Rust; não há mecanismo reaproveitável pelo zylos. |
| 38 | [supabase/supabase-micro](https://github.com/supabase/supabase-micro) | descartar | Cliente Supabase em MicroPython para IoT; código real mas sem nenhum mecanismo reaproveitável para o Rust do zylos (o plano já cobre HTTP, auth e storage com crates próprios). |
| 39 | [supabase/supabase.ai](https://github.com/supabase/supabase.ai) | descartar | Sem nenhum código: apenas um index.html de 0 KB, sem licença, sem função, struct ou símbolo algum para avaliar. |
| 40 | [supabase/supamonitor](https://github.com/supabase/supamonitor) | descartar | Extensão pgrx para PostgreSQL de 2 KB que só proíbe DELETE sem WHERE num hook de parse — nada aplicável ao zylos, sem licença. |
| 41 | [supabase/tanstack-db](https://github.com/supabase/tanstack-db) | descartar | Código real e bem feito, mas é um adaptador TypeScript de coleções TanStack DB para o PostgREST/Realtime do Supabase — nada aproveitável para um projeto Rust de agentes. |
| 42 | [supabase/terraform-provider-ripe-atlas](https://github.com/supabase/terraform-provider-ripe-atlas) | descartar | Provedor Terraform em Go para medições de rede RIPE Atlas, sem qualquer relação com agentes de IA, gateway de modelos, execução sandboxada ou coordenação de agentes do zylos. |
| 43 | [supabase/terraform-provider-supabase](https://github.com/supabase/terraform-provider-supabase) | descartar | Provider Terraform em Go para gerenciar projetos Supabase via API; nada de agentes, execução de código ou infraestrutura do zylos. |
| 44 | [supabase/terraform-provider-supabase-analytics](https://github.com/supabase/terraform-provider-supabase-analytics) | descartar | Provider Terraform em Go para a API do Logflare (analytics): CRUD de endpoints/sources e consulta de logs, sem nenhum mecanismo reaproveitável para agentes de IA em Rust. |
| 45 | [supabase/test-public-private-invoke](https://github.com/supabase/test-public-private-invoke) | descartar | Não há nenhum código: só 4 arquivos de configuração/README, sem bytes de código, sem licença e sem mecanismo aproveitável. |
| 46 | [supabase/ts-to-rls-demo](https://github.com/supabase/ts-to-rls-demo) | descartar | É só um playground web (React/Vite/Monaco) que executa a DSL de terceiros 'ts-to-rls' via new Function para gerar SQL de RLS do Postgres; a biblioteca real não está no repositório e não há mecanismo próprio reaproveitável ao zylos em Rust. |
| 47 | [supabase/ubuntu-cis-audit](https://github.com/supabase/ubuntu-cis-audit) | descartar | Scanner CIS de conformidade em Go, sem mecanismo reutilizável para agentes de IA nem para qualquer fase do plano do zylos |
| 48 | [supabase/ubuntu-nix-sbom](https://github.com/supabase/ubuntu-nix-sbom) | descartar | Gerador Go de SBOM SPDX para Ubuntu (dpkg) e Nix, pequeno e especializado em ferramentas de supply-chain; nada ligado a agentes de IA ou às capacidades do zylos. |
| 49 | [supabase/virtiofsd](https://github.com/supabase/virtiofsd) | descartar | Daemon de sistema de arquivos (FUSE/vhost-user para VMs) sem qualquer relação com agentes de IA, gateway, ferramentas ou qualquer área do zylos |
| 50 | [supabase/xpg](https://github.com/supabase/xpg) | descartar | Resumo sem nenhum byte de código real (nada de C/Nix nos trechos); é só árvore de arquivos e infra de build Nix de extensões PostgreSQL, sem código aproveitável ao zylos. |

## Detalhe por repositório

### human-agent-society/coral — garimpar

- Código: 3711 arquivos, 55 KB; linguagens: py 94 arq., tsx 15 arq., sh 7 arq., ts 5 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referências de design para itens existentes do plano: o disjuntor de rajada de crashes enriqueceria o 34.10/34.13 (resiliência de turno e hibernação), o heartbeat por platô (pivot com epsilon) é mecanismo concreto para o 35.5 (check-ins proativos por regra) e o gateway com chave por agente reforça o 27.6/35.1 (identidade e recibos). Nada para portar diretamente — é Python e o zylos já tem gateway, sandbox e grader próprios nas fases F17/F18/F21.
- Já no plano: parcial: gateway por agente (27.6, 35.1), sandbox (F17/32.5), heartbeat/check-ins (35.5), resiliência de reinício (34.10); mecanismo novo é o pivot por platô de avaliação e o disjuntor de rajada de crashes (sem item dedicado; aproximação em 34.18/F36)

✓ Roda agentes de código como subprocessos com protocolo de runtime plugável, captura de session_id, kill de grupo de processo e watchdog; suporta claude_code, codex, opencode, kiro, cursor entre outros runtimes — `coral/agent/runtime.py` · `AgentRuntime`
✓ Gateway LiteLLM embutido com middleware que emite chave de proxy por agente para rastrear qual agente fez cada chamada de modelo — `coral/gateway/server.py` · `GatewayManager`
✓ Sandbox por provedor (srt: Seatbelt/bubblewrap) com rede open/allowlist, isolamento por usuário OS e negação de leitura de segredos do host — `coral/config.py` · `SandboxConfig`
✓ Laço de avaliação com grader em daemon, fila por agente (max_pending_per_agent), worker pool paralelo e direção maximize/minimize — `coral/config.py` · `GraderConfig`
✓ Ações de heartbeat configuráveis (reflect, consolidate, pivot por platô com epsilon, lint_wiki) disparadas por intervalo ou platô de avaliação — `coral/config.py` · `HeartbeatActionConfig`
✓ Disjuntor de rajada de crashes: pausa o agente após N reinícios na janela em vez de respawnar em loop — `coral/config.py` · `restart_burst_threshold`
✓ Dashboard web em Starlette com API de DAG, notas, skills, leaderboard, steering e eventos SSE servindo SPA React — `coral/web/app.py` · `create_app`
✓ Alocação mista de agentes por atribuição (runtime/modelo/quantidade por entrada), sobrepondo agents.count — `coral/config.py` · `AgentAssignmentConfig`

### supabase/cli-monorepo-sandbox — garimpar

- Código: 703 arquivos, 21 KB; linguagens: go 280 arq., ts 13 arq., sh 8 arq., js 2 arq., exs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de detecção de agente por variáveis de ambiente (com override auto/yes/no) serve para o zylos reconhecer quando sua CLI é chamada por Claude Code, Codex, ACP etc. (27.8-27.12, 37.4) e ajustar saída/permissões; o fluxo do bumpdoc ilustra o 37.1 (cuidar dos próprios PRs). Todo o resto (migrações, diff de schema, inspect de Postgres, edge functions Deno) não serve.
- Já no plano: Parcialmente: 27.8-27.12 e 37.4/37.1 cobrem integração com agentes externos e PRs próprios, mas nenhum item cobre explicitamente detecção de 'modo agente' por variáveis de ambiente

✓ Detecta se a CLI foi invocada por um agente de código checando variáveis de ambiente de Cursor, Gemini, Codex, Claude Code, Copilot, Devin e outros, incluindo artefatos em disco como /opt/.devin — `internal/utils/agent/agent.go` · `IsAgent`
✓ Expõe uma flag global com modos auto/yes/no que permite ao agente forçar ou desligar a detecção, e uma função que resolve o modo automático — `internal/utils/agent.go` · `IsAgentMode`
✓ Define um tipo de flag enumerada para o modo de agente com valores permitidos e padrão auto — `internal/utils/agent.go` · `AgentMode`
✓ Cliente HTTP para a API de serviços que escolhe cabeçalhos de autenticação (apikey e Bearer) conforme o formato do token, com prefixo sb_ tratado como só apikey — `pkg/fetcher/gateway.go` · `NewServiceGateway`
✓ Ferramenta interna que cria branch no GitHub, atualiza arquivo de documentação de referência e abre PR automaticamente quando o conteúdo muda — `tools/bumpdoc/main.go` · `updateRefDoc`
✓ Gerador de changelog que agrupa notas de release por prefixo de commit (feat, fix, chore(deps)) e converte Markdown para formato do Slack — `tools/changelog/main.go` · `showChangeLog`
✓ Servidor local de edge functions Deno que valida JWT híbrido (JWKS assimétrico com fallback para segredo HS256 legado) e cria workers com limites de memória e CPU — `internal/functions/serve/templates/main.ts` · `verifyHybridJWT`
✓ Ponto de entrada da CLI que apenas delega ao executor de comandos cobra — `main.go` · `Execute`

### supabase/rusty_v8 — garimpar

- Código: 142 arquivos, 199 KB; linguagens: rs 69 arq., py 6 arq., sh 2 arq., cc 1 arq., hpp 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Poderia ser o motor JS alternativo (ou substituto do QuickJS) no executor WASM/JS do F17 (17.4) e dar runtime mais completo para o code mode do F30 (módulo `zylos` em JS, 30.2), com isolamento por Context/security token e alocador de memória controlado pelo host. Custo: build do V8 é pesado (build.rs com GN/Ninja, download de deps) — avaliar binário pré-compilado ou manter QuickJS como padrão.
- Já no plano: 17.3, 17.4, 30.2 cobrem execução JS/WASM com QuickJS e Python WASI; V8 como motor alternativo não está coberto

✓ Expõe o V8 em Rust com inicialização controlada por máquina de estados global (initialize_platform, initialize, dispose) — `src/V8.rs` · `initialize_platform`
✓ Compila e executa scripts JavaScript a partir do Rust com HandleScope e Context — `src/lib.rs` · `HandleScope`
✓ Fornece alocador de ArrayBuffer implementável em Rust via vtable (memória do JS controlada pelo host) — `src/array_buffer.rs` · `RustAllocatorVtable`
✓ Bindings C++ gerados por bindgen cobrindo Isolate, Context, Promise, Module, WASM e inspector — `src/binding.cc` · `v8__Isolate__New`
✓ Suporta módulos ES, snapshots e WebAssembly streaming (CompiledWasmModule/WasmStreaming exportados) — `src/lib.rs` · `WasmStreaming`
✓ Permite execução rápida de APIs nativas do host dentro do JS via fast_api — `src/binding.hpp` · `v8__CFunction`
✓ Isolamento entre contextos por security token (contexts separados no mesmo isolate) — `src/context.rs` · `v8__Context__SetSecurityToken`
✗ Testes de compile_fail garantem que handles/scope não escapam de lifetime (segurança de memória da FFI) — `tests/compile_fail/handle_scope_escape_lifetime.rs` · `handle_scope_escape_lifetime`

### human-agent-society/reef-eval — descartar

- Código: 7040 arquivos, 56 KB; linguagens: sh 888 arq., py 877 arq., rs 13 arq., c 10 arq., cpp 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (avaliação via F30.10/F32 benchs já cobre benchs internos; não há mecanismo novo)

✓ CLI que roda tarefas de benchmark e grava resultados em store retomável — `reef_eval/cli.py` · `cmd_run`
✓ Orquestrador de episódios com resultados append-only e concorrência — `reef_eval/lab.py` · `Lab`
✓ Budget modela tempo/submissões/tokens e injeta via variáveis de ambiente REEF_EVAL_* — `reef_eval/budget.py` · `Budget`
✓ Executores variados (Harbor em containers, local, fake) — `reef_eval/__init__.py` · `HarborExecutor`
✓ Streams com estado carregado entre episódios (aprendizado contínuo) — `reef_eval/stream.py` · `Stream`
✓ Biblioteca de métricas sobre o store — `reef_eval/__init__.py` · `metrics`
✓ Tarefas do benchmark com Dockerfile e grader próprio, não biblioteca de agentes — `tasks/_template/environment/Dockerfile.judge` · `judge_config.json`

### supabase/.github — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Workflow que sincroniza issues para um board organizacional (ProjectV2), sem lógica de software — `.github/workflows/add_to_everything_board.yml` · `on`
✗ Árvore contém só arquivos Markdown/YAML de metadados do GitHub; nenhum arquivo de código em nenhuma linguagem — `FUNDING.yml` · `FUNDING.yml é arquivo declarativo, sem símbolos de código`
✗ Template de issue de bug apenas com campos de formulário — `.github/ISSUE_TEMPLATE/1.Bug_report.md` · `1.Bug_report.md é template Markdown, sem símbolos`
✗ Template de pull request só com checklist textual — `PULL_REQUEST_TEMPLATE.md` · `PULL_REQUEST_TEMPLATE.md é template Markdown, sem símbolos`
✗ Política de segurança do Supabase, documento sem código — `SECURITY.md` · `SECURITY.md é documento Markdown, sem símbolos`
✗ Arquivo de templates de workflow reutilizáveis para outras orgs, mesmo conteúdo do workflow acima — `workflow-templates/add_to_everything_board.yml` · `workflow-templates/add_to_everything_board.yml é YAML de GitHub Actions, sem símbolos Rust/TS`

### supabase/actions — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas 5 arquivos de workflow do GitHub Actions e um README, nenhum arquivo de código em Rust ou outra linguagem — `README.md` · `README`
✓ Workflow de bloqueio de merge, governança de repositório sem lógica de produto — `.github/workflows/block-merge.yml` · `block-merge`
✓ Workflow de stale (marcar issues inativas), automação de manutenção — `.github/workflows/stale.yml` · `stale`
✗ Workflow de CI Python, único arquivo de automação com conteúdo potencial, mas sem trecho de código exibido no resumo — `.github/workflows/python-ci.yml` · `python-ci`
✗ Workflow de rotulagem de issues, automação de repositório e não de produto — `.github/workflows/label-issues.yml` · `label-issues`
✗ Workflow de notificação no Slack, infraestrutura de repositório — `.github/workflows/slack-notify.yml` · `slack-notify`
✗ Resumo indica 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado', confirmando ausência de código real — `README.md` · `nenhum arquivo de código encontrado`

### supabase/atlasctl — descartar

- Código: 59 arquivos, 23 KB; linguagens: go 31 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI declarativa (cobra) com subcomandos refresh, select, plan e apply para gerenciar medições do RIPE Atlas — `cmd/atlasctl/root.go` · `newRootCmd`
✓ Fluxo plan/apply com diff entre estado desejado e estado vivo da API, antes de aplicar mudanças — `cmd/atlasctl/apply.go` · `LiveDiff`
✓ Injeção de dependências para trocar clientes de API por fakes em testes — `cmd/atlasctl/deps.go` · `Deps`
✓ Cliente que cria, para e ajusta sondas participantes de medições via API do RIPE Atlas (biblioteca goat) — `pkg/atlasapi/apply.go` · `ApplyClient`
✓ Seleção de sondas por coortes com pontuação e relatório de cobertura — `pkg/selection/select.go` · `Select`
✓ Estimativa de consumo de créditos por medição com totais diário e semanal — `pkg/plan/credits.go` · `EstimateCredits`
✓ Estado persistido em arquivo YAML, com detecção de drift e avisos — `pkg/plan/state.go` · `LoadState`
✗ Cache de sondas em disco com TTL e opção de desabilitar atualização — `pkg/snapshot/snapshot.go` · `CachedProbeSource`

### supabase/benchmarks — descartar

- Código: 443 arquivos, 26 KB; linguagens: svelte 67 arq., go 19 arq., js 16 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Orquestra benchmarks em nuvem via Terraform: instala o binário do Terraform e aplica/destroi scripts de benchmark com envs e vars vindos do banco — `internal/execution/run.go` · `runBenchmark`
✓ Fila serial via cron (gocron, 15s) que roda um benchmark pendente por vez e atualiza status pending/running/success/fail no PocketBase — `internal/execution/cron.go` · `runBenchmarks`
✓ Comenta resultados de benchmark em PRs do GitHub, criando ou editando um comentário persistido no banco — `internal/gh/client.go` · `AddOrUpdateComment`
✓ Endpoint HTTP que valida nome de run por regex e insere run com status pending no PocketBase via Echo — `internal/run/handler.go` · `NewHandler`
✓ Descompacta arquivo de script de benchmark enviado (zip etc.) para diretório de trabalho antes de aplicar Terraform — `internal/archive/unpack.go` · `Unpack`
✓ Estrutura da aplicação ligando PocketBase, executor Terraform, cliente GitHub e agendador — `internal/execution/app.go` · `App`
✓ Dashboards Svelte (web) apenas de UI administrativa do supabench, sem lógica de agentes — `web/src/App.svelte` · `loadAppName`

### supabase/builderday — descartar

- Código: 485 arquivos, 88 KB; linguagens: ts 201 arq., tsx 142 arq., mjs 21 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ MCP é um proxy Deno que só repassa JSON-RPC via POST ao site, com chave por caminho e CORS aberto — `supabase/functions/mcp/index.ts` · `Deno.serve`
✓ Controle de palco do evento: press do remote passa por action de servidor que valida papel de host e chama act() pura — `lib/stage/server.ts` · `drive`
✓ Verificação de permissão de palco por papel (host/super admin) contra tabelas do Supabase — `lib/stage/server.ts` · `stageRights`
✓ Motor de renderização canvas/WebGL do globo/roda de cidades, puramente visual para o evento — `components/wheel/engine.ts` · `createWheel`
✓ Layout raiz do site Next.js com fontes, metadados e scripts de tema/sessão antes do primeiro paint — `app/layout.tsx` · `RootLayout`
✓ Página inicial do evento com relógio em tempo de requisição e modo demo semeado — `app/page.tsx` · `Home`
✗ Rotas OAuth próprias para o evento (autorizar, token, resource, register) voltadas a editores no dia do hackathon — `app/api/oauth/token/route.ts` · `route`

### supabase/gcp-bigquery-client — descartar

- Código: 190 arquivos, 85 KB; linguagens: rs 154 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE; o resumo marca 'sem arquivo de licença', mas os dois arquivos existem na árvore))
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente assíncrono de BigQuery que agrega handlers de API de dataset, tabela, job, tabledata, rotina, modelo, projeto e storage — `src/lib.rs` · `Client`
✓ Builder que monta o Client a partir de várias formas de autenticação (service account, workload identity, installed flow, ADC) — `src/client_builder.rs` · `ClientBuilder`
✓ Trait de autenticador cloneável que só expõe access_token, com implementações para service account, installed flow, ADC e authorized user via yup-oauth2 — `src/auth.rs` · `Authenticator`
✓ Consulta SQL com paginação completa via stream assíncrono, esperando job_complete com sleep de 200 ms entre checagens — `src/job.rs` · `query_all`
✓ API de datasets com create/list/get/patch/update/delete/delete_if_exists via REST bearer token — `src/dataset.rs` · `DatasetApi`
✓ Enum de erros próprio cobrindo auth, requisição, colunas inválidas, erros tonic e pool de conexões — `src/error.rs` · `BQError`
✓ ~140 structs de modelo geradas a partir do documento de descoberta do BigQuery REST API — `src/model/mod.rs` · `mod`

### supabase/go-tpc — descartar

- Código: 135 arquivos, 52 KB; linguagens: go 71 arq., sh 1 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de benchmark com subcomandos tpcc, tpch, ch e rawsql registrados via cobra — `cmd/go-tpc/main.go` · `registerTpcc`
✓ Executor de workloads com threads, backoff exponencial com jitter e timeout por transação — `cmd/go-tpc/misc.go` · `runLoop`
✓ Agrupa múltiplos alvos de banco num driver único com round-robin de conexões — `cmd/go-tpc/main.go` · `MuxDriver`
✓ Admissão de conexões por predicado SQL antes de usar cada conexão física — `pkg/connadmit/connadmit.go` · `Admitter`
✓ Coletor de métricas com histogramas de latência — `pkg/measurement/hist.go` · `hist`
✓ Servidor PostgreSQL falso para testes do driver, com BEGIN/COMMIT e SELECT 1 — `internal/tpctest/tpctest.go` · `ServePostgres`
✓ Sink de saída em CSV/SQL para descarregar resultados de workload — `pkg/sink/sql.go` · `sink`
✗ Geração de dados TPC-H com dbgen próprio em Go (lineitem, orders, part etc.) — `tpch/dbgen/lineitem.go` · `lineitem`

### supabase/hack-the-base — descartar

- Código: 52 arquivos, 12 KB; linguagens: tsx 26 arq., ts 11 arq., js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente Supabase no servidor apenas cria `createServerClient` com cookies do Next.js, boilerplate padrão do template @supabase/ssr — `dec-24/utils/supabase/server.ts` · `createClient`
✓ Middleware só repassa a requisição para `updateSession` (refresh de sessão), sem lógica própria — `dec-24/middleware.ts` · `middleware`
✓ Server actions de signup/login/reset apenas chamam `supabase.auth.*` com captcha e redirects; regra ad-hoc bloqueia e-mails de um domínio — `dec-24/app/actions.ts` · `signUpAction`
✓ Layout raiz é UI de portal de notícias (tema, header com auth, footer), sem nada de agentes — `dec-24/app/layout.tsx` · `RootLayout`
✓ Página inicial apenas renderiza Hero e lista de boletins — `dec-24/app/page.tsx` · `Index`
✓ Componentes são shadcn/ui genéricos de aviso de variáveis de ambiente e mensagens de formulário — `dec-24/components/env-var-warning.tsx` · `EnvVarWarning`
✓ Projeto é TypeScript/React (26 arquivos tsx, 11 ts), nenhum arquivo Rust; pastas como `super-private-do-not-enter` indicam desafio CTF de hackathon, não ferramenta — `dec-24/package.json` · `next`
✗ Sem arquivo de licença na árvore — `README.md` · `README`

### supabase/hibp — descartar

- Código: 11 arquivos, 10 KB; linguagens: go 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente que consulta a API de senhas vazadas com k-anonimato: envia só os 5 primeiros caracteres hex do SHA-1 como prefixo e busca o sufixo localmente — `pwned.go` · `PwnedClient`
✓ Método Check que faz sha1.Sum da senha, separa prefixo/sufixo e verifica contra os sufixos parseados da resposta — `pwned.go` · `Check`
✓ Dedupe de requisições concorrentes com mesmo prefixo via mapa de caixas de refcount e sync.OnceValues — `pwned.go` · `doCheck`
✓ Parser de linhas 'sufixo:contagem' com regex e busca binária quando os sufixos estão ordenados — `pwned.go` · `pwnedLinePattern`
✓ Interface opcional de cache de respostas (prefixo -> sufixos) injetável no cliente — `pwned.go` · `PwnedCache`
✓ Pools de buffers reutilizáveis (sync.Pool) para o corpo da resposta e para a fatia de sufixos — `pools.go` · `bufferPool`
✓ Caixa de contagem de referência genérica com Acquire/Release e callback OnRelease — `utils.go` · `refcountBox`
✓ Tipo de erro para resposta HTTP inesperada da API, carregando a resposta original — `errors.go` · `ErrorUnexpectedResponse`

### supabase/homebrew-tap — descartar

- Código: 6 arquivos, 5 KB; linguagens: rb 4 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença no repositório; fórmulas declaram MIT do CLI upstream)
- Serve ao zylos: Nada de código; no máximo é um exemplo trivial de como distribuir binários por Homebrew, algo sem relevância para as fases do plano (o zylos já planeja instaladores assinados no 26.9 e distribuição própria).
- Já no plano: 26.9 (release 2.0 com instaladores assinados) já cobre distribuição; nada deste repo agrega

✓ Fórmula que instala o binário dbdev baixado de releases do GitHub, com SHA-256 por plataforma (macOS arm/intel, Linux arm64/amd64) — `Formula/dbdev.rb` · `Dbdev`
✓ Fórmula beta da Supabase CLI (v3.6.0-beta.13) que baixa tarballs e instala o binário, com teste que verifica a versão — `Formula/supabase-beta.rb` · `SupabaseBeta`
✓ Fórmula estável da Supabase CLI (v3.5.0) com URLs e hashes por SO/arquitetura e teste de `--version` — `Formula/supabase.rb` · `Supabase`
✓ Fórmula da versão 2.x da CLI que declara conflito com a fórmula `supabase` e instala condicionalmente um binário extra `supabase-go` se existir — `Formula/[e-mail removido]` · `SupabaseAT2`
✓ Sem arquivo de licença no repositório (as fórmulas apenas declaram `license "MIT"` do binário upstream) — `Formula/supabase.rb` · `Supabase`
✗ Workflow de automerge no CI do tap (única infraestrutura além das fórmulas) — `.github/workflows/automerge.yml` · `automerge`

### supabase/instantdb-to-supabase — descartar

- Código: 240 arquivos, 66 KB; linguagens: ts 73 arq., tsx 9 arq., cjs 2 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de jobs de importação em máquina de fases (analyzing→schema→rows→links→verify→reports→cleanup) com lock por advisory_lock e rollback seguro — `src/workflow/engine.ts` · `executeImportStep`
✓ Converte permissões do InstantDB em políticas RLS e SQL do Postgres — `src/import/permissions.ts` · `compilePermissions`
✓ Gera artefatos de migração SQL e relatório de verificação persistidos em tabela de artifacts — `src/workflow/engine.ts` · `verifyMigration`
✓ Telemetria opcional para PostHog com IDs deduplicados por hash e respeito a DNT — `src/telemetry/server.ts` · `captureJobProgress`
✓ Cálculo de retry baseado em Retry-After e x-ratelimit-reset com backoff exponencial — `src/platform-retry.ts` · `retryDeadline`
✓ Upload do backup pelo navegador com polling de progresso e controle de cancelamento — `src/client/import-page.tsx` · `ImportPage`
✓ Tela de handoff final exibe métricas verificadas, SQL das políticas e prompts para agente revisar itens manuais — `src/client/import-handoff.tsx` · `ImportHandoff`
✓ Credenciais do projeto de destino cifradas por job e decifradas no servidor — `src/server/credentials.ts` · `decryptTarget`

### supabase/jit-db-gatekeeper — descartar

- Código: 109 arquivos, 14 KB; linguagens: go 3 arq., c 1 arq., h 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Módulo PAM escrito em Go com cgo que autentica conexões ao Postgres via pam_sm_authenticate — `pam_jwt_pg.go` · `pam_sm_authenticate_go`
✓ Descobre o mecanismo de autenticação pelo formato do token: senha, PAT (prefixo sbp_/supabase_pat_) ou JWT — `authenticator.go` · `discoverAuthenticator`
✓ Autenticação por senha faz ping num banco Postgres local (authdbsupabase) via lib/pq para validar credenciais — `authenticator.go` · `authPassword`
✓ Autenticação PAT/JWT chama uma API HTTP externa com Bearer e valida o papel retornado contra o usuário — `authenticator.go` · `authApi`
✓ Configuração do módulo aceita apenas duas opções: trustLocal e apiUrl — `config.go` · `configFromArgs`
✓ Wrappers C que expõem os símbolos PAM exigidos (authenticate, acct_mgmt, setcred, sessões) — `pam_jwt_pg.c` · `pam_sm_authenticate`
✓ Validação de permissão: só permite assumir o papel se Role.Role for igual ao nome do usuário — `authenticator.go` · `isPermitted`

### supabase/libxgen — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore do repositório contém um único arquivo, o LICENSE, e nenhum código — `LICENSE` · `LICENSE`
✓ O resumo reporta 1 arquivo, 0 KB e nenhuma linguagem com bytes de código — `LICENSE` · `LICENSE`
✓ A seção de trechos dos arquivos centrais está vazia, sem função, struct ou classe algum para citar — `LICENSE` · `LICENSE`

### supabase/middleware — descartar

- Código: 66 arquivos, 51 KB; linguagens: ts 13 arq., js 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Compositor de middleware em forma de cebola que dobra um array de entradas em chamadas aninhadas e valida colisões/pré-requisitos em tempo de tipo — `src/core/pipeline.ts` · `pipeline`
✓ Primitiva que define middleware de chave única cujo run pode ser async generator para observar a resposta do handler (response seam) — `src/core/define-middleware.ts` · `defineMiddleware`
✓ Empacota uma série de middleware de chave única num só, com chaves internas ocultadas/restauradas na fronteira via snapshot por símbolo — `src/core/define-composite.ts` · `defineComposite`
✓ Abstração de acesso a variáveis de ambiente portátil entre Node, Deno, Bun e Cloudflare Workers, capturando bindings por requisição — `src/core/runtime.ts` · `getEnv`
✓ Proxy de Request que cacheia o corpo lido uma vez, permitindo leituras repetidas (text/json/formData) por middleware de verificação de assinatura — `src/core/runtime.ts` · `bufferRequest`
✓ Middleware embutido de feature flag que avalia a requisição e responde 404 quando desabilitada — `src/middleware/feature-flag/index.ts` · `withFeatureFlag`
✓ Middleware CORS embutido — `src/middleware/cors/with-cors.ts` · `withCors`
✗ Testes de runtime em Bun, Deno e Cloudflare Workers confirmam portabilidade alvo exclusivamente de fetch handlers web — `test/runtimes/workers/runtime.test.ts` · `runtime.test`

### supabase/middleware-openfeature — descartar

- Código: 89 arquivos, 40 KB; linguagens: ts 12 arq., mjs 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Middleware que resolve feature flags OpenFeature por requisição e contribui os valores em ctx.flags, com fallback ao default em caso de erro do provedor — `src/with-open-feature.ts` · `withOpenFeatureRuntime`
✓ Resolve uma flag despachando pelo tipo do default (boolean/string/number/object) e retorna o default no catch — `src/with-open-feature.ts` · `resolveFlag`
✓ Interface estrutural de cliente com os quatro métodos get*Details, evitando depender do server-sdk — `src/types.ts` · `FlagClient`
✓ Tipos utilitários que alargam literais de default ao tipo base e modelam as flags resolvidas — `src/types.ts` · `Widen`
✓ Conjunto de sobrecargas bespoke para tipar o middleware com genérico de contexto acumulado upstream — `src/with-open-feature-types.ts` · `WithOpenFeature`
✓ Script que compila testes de tipo negativos e confere que cada marcador @expect-error corresponde a um diagnóstico real de tsc — `scripts/check-negative-types.mjs` · `readDiagnostics`
✓ Suíte de smoke com sondas independentes (ok/failed/blocked) para carregar o SDK e provedores no runtime Deno — `smoke/deno/main.ts` · `probeFlagType`

### supabase/multiplayer.dev — descartar

- Código: 52 arquivos, 10 KB; linguagens: tsx 26 arq., ts 12 arq., mjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Cria cliente Supabase server-side lendo cookies do Next.js para autenticação SSR — `lib/supabase/server.ts` · `createServerClient`
✓ Middleware de sessão redireciona para /auth/login quando não há usuário autenticado — `lib/supabase/middleware.ts` · `updateSession`
✓ Middleware raiz apenas delega ao updateSession do Supabase — `middleware.ts` · `middleware`
✓ Página principal monta chat, cursors e avatares em tempo real por 'roomName' do Supabase Realtime — `app/page.tsx` · `RealtimeCursors`
✓ Filtro de palavrões em inglês usando a biblioteca obscenity antes de exibir mensagens — `lib/profanity-filter.ts` · `containsProfanity`
✓ Cliente browser do Supabase com heartbeat de realtime configurado — `lib/supabase/client.ts` · `createBrowserClient`
✗ Hook de scroll automático do chat é utilitário de UI React, sem lógica de agentes — `hooks/use-chat-scroll.tsx` · `use-chat-scroll`

### supabase/nix-auth-service — descartar

- Código: 23 arquivos, 22 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Script interativo que gera um esqueleto de service.nix para system-manager com unit systemd (Restart on-failure, wantedBy system-manager.target) — `scripts/create-service.py` · `write_service_nix`
✓ Script que empacota um serviço Go com Nix: valida tarball do GitHub via curl HEAD e calcula hash SRI com nix-prefetch-url — `scripts/package-go.py` · `prefetch_source`
✓ Calcula vendorHash do Go por tentativa com hash falso e extração do hash real do stderr do nix build — `scripts/package-go.py` · `compute_vendor_hash`
✓ Gera matrix do GitHub Actions a partir da saída do nix-eval-jobs, ordenando jobs por closures topológicas — `nix/packages/github-matrix/github_matrix.py` · `sort_pkgs_by_closures`
✓ Filtra derivações duplicadas e jobs com requiredSystemFeatures nixos-test, parseando erros de avaliação — `nix/packages/github-matrix/github_matrix.py` · `parse_nix_eval_line`
✓ Mapeia sistemas Nix para runners do GitHub Actions (blacksmith 8vcpu, macos-latest) — `nix/packages/github-matrix/github_matrix.py` · `BUILD_RUNNER_MAP`
✗ Repositório é tooling de infra de build (flake, devShells, workflows nix-build/nix-eval), sem código de produto de autenticação apesar do nome — `flake.nix` · `main`

### supabase/nix-skel-service — descartar

- Código: 20 arquivos, 19 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada. É um template de empacotamento Nix para serviços Go do Supabase com CI de matrix; não há Rust, agentes, gateway, MCP nem qualquer mecanismo relacionado ao zylos.
- Já no plano: não

✓ Script interativo de scaffolding que empacota um serviço Go via Nix, coletando owner/repo/ref por prompt e gravando .package-config.json — `scripts/package-go.py` · `main`
✓ Valida a referência do GitHub com HTTP HEAD via curl antes de prefetch — `scripts/package-go.py` · `validate_github_ref`
✓ Calcula vendorHash do Go construindo com hash falso e extraindo o hash real do stderr do nix build — `scripts/package-go.py` · `compute_vendor_hash`
✓ Gera matrix do GitHub Actions a partir da saída do nix-eval-jobs, separando packages e checks por sistema — `nix/packages/github-matrix/github_matrix.py` · `run_nix_eval_jobs`
✓ Ordena pacotes por fechamento de dependências com ordenação topológica antes de emitir a matrix — `nix/packages/github-matrix/github_matrix.py` · `sort_pkgs_by_closures`
✓ Mapeia sistemas Nix para runners específicos (blacksmith x86/arm, macos-latest) — `nix/packages/github-matrix/github_matrix.py` · `BUILD_RUNNER_MAP`
✓ Detecta pacotes de extensão PostgreSQL e extrai a versão do caminho do atributo — `nix/packages/github-matrix/github_matrix.py` · `is_extension_pkg`

### supabase/orb-sync-engine — descartar

- Código: 82 arquivos, 30 KB; linguagens: ts 34 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Sincroniza entidades de faturamento Orb (faturas, clientes, planos, preços, assinaturas) para o Postgres via API e webhooks — `packages/orb-sync-lib/src/orb-sync.ts` · `OrbSync`
✓ Roteia dezenas de tipos de webhook de billing (invoice.issued, subscription.cost_exceeded etc.) para funções de sincronização — `packages/orb-sync-lib/src/orb-sync.ts` · `processWebhook`
✓ Upsert em lote com proteção por timestamp para evitar gravar dado mais antigo sobre dado novo — `packages/orb-sync-lib/src/database/postgres.ts` · `upsertManyWithTimestampProtection`
✓ Gera SQL de upsert dinamicamente a partir de um esquema JSON declarado por entidade — `packages/orb-sync-lib/src/database/postgres.ts` · `constructUpsertSql`
✓ Extração do ciclo de faturamento a partir dos line items da fatura — `packages/orb-sync-lib/src/invoice-utils.ts` · `getBillingCycleFromInvoice`
✓ Serviço HTTP Fastify com métricas Prometheus, Sentry e rotas /health, /sync e /webhooks — `apps/node-fastify/src/app.ts` · `createApp`
✓ Verificação de assinatura de webhook com rotação de segredo (primário e alternativo) — `packages/orb-sync-lib/src/orb-sync.ts` · `orbWebhookSecretAlt`

### supabase/plug_caisson — descartar

- Código: 30 arquivos, 12 KB; linguagens: ex 4 arq., exs 2 arq.; licença detectada: sem arquivo de licença (modelo: MIT (declarada em mix.exs; sem arquivo LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Plug que lê e descomprime corpos de requisição com content-encoding gzip/deflate/br/zstd — `lib/plug_caisson.ex` · `read_body`
✓ Comportamento extensível com callbacks init/deinit/process para algoritmos novos — `lib/plug_caisson.ex` · `@callback process`
✓ Implementação gzip/deflate via zlib com limite de tamanho contra zipbomb — `lib/plug_caisson/zlib.ex` · `chunked_inflate`
✓ Suporte a Brotli opcional, ativo só se a dependência existir — `lib/plug_caisson/brotli.ex` · `PlugCaisson.Brotli`
✓ Suporte a Zstandard opcional via ezstd com contexto de descompressão — `lib/plug_caisson/zstandard.ex` · `PlugCaisson.Zstandard`
✓ Testes incluem corpus e teste de zipbomb (bomb.gz) — `test/plug_caisson/gzip_test.exs` · `gzip_test`
✓ Projeto Mix Elixir MIT, 12 KB, sem relação com o ecossistema Rust do zylos — `mix.exs` · `PlugCaisson.MixProject`

### supabase/productions — descartar

- Código: 63 arquivos, 15 KB; linguagens: js 3 arq., tsx 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Página única que embute um vídeo do YouTube e links para plataformas de streaming (YouTube, Spotify, Apple Music, Bandcamp, SoundCloud) — `app/page.tsx` · `Index`
✓ Layout raiz apenas com metadados (título, openGraph) e ícones/favicon; sem lógica de aplicação — `app/layout.tsx` · `RootLayout`
✓ Componente de link social que só renderiza um SVG com ícone — `app/page.tsx` · `SocialLink`
✓ Configuração de tema Tailwind com poucas cores customizadas, sem componentes funcionais — `tailwind.config.js` · `module.exports`
✗ Árvore dominada por arquivos de favicon/PNG (a maior parte dos 63 arquivos), indicando site promocional — `app/favicon/site.webmanifest` · `manifest.json`

### supabase/pulumi-atlas — descartar

- Código: 22 arquivos, 2 KB; linguagens: go 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Provider Pulumi que apenas faz bridge do terraform-provider-ripe-atlas via pf.ShimProvider, sem lógica própria — `provider/resources.go` · `Provider`
✓ Ponto de entrada do resource provider que só injeta o schema.json embutido e chama o main da ponte — `provider/cmd/pulumi-resource-ripe-atlas/main.go` · `main`
✓ Gerador de SDK que só chama tfgen.Main com o provider embutido — `provider/cmd/pulumi-tfgen-ripe-atlas/main.go` · `tfgen.Main`
✓ Recurso único exposto: ripeatlas_measurement, mapeado para Measurement; nada de agentes ou execução de código — `provider/resources.go` · `MakeResource`
✓ Config do provider é só api_key marcada como segredo e defaults de namespace/snapshot — `provider/resources.go` · `SchemaInfo`
✓ Marcação de versão trivial, sem lógica — `provider/version/version.go` · `Version`
✓ Repositório é 2 KB de código em 22 arquivos, majoritariamente Go de ponte, sem tests de lógica de negócio — `go.mod` · `module`

### supabase/pulumi-supabase-analytics — descartar

- Código: 156 arquivos, 5 KB; linguagens: go 24 arq., ts 13 arq., cs 10 arq., py 9 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Provider Pulumi do Logflare que apenas embute o schema.json e delega ao bridge do Terraform — `provider/cmd/pulumi-resource-logflare/main.go` · `tfbridge.Main`
✓ Gerador de SDKs Pulumi que só chama o tfgen do bridge — `provider/cmd/pulumi-tfgen-logflare/main.go` · `tfgen.Main`
✓ SDK Node.js totalmente gerado por pulumi-language-nodejs, com lazyLoad de exports — `sdk/nodejs/index.ts` · `lazyLoad`
✓ Registro de módulos de recurso no runtime do Pulumi, sem lógica própria — `sdk/nodejs/index.ts` · `registerResourceModule`
✓ Enum de região placeholder gerado (valores HERE/OVER_THERE), sem dados reais — `sdk/nodejs/types/enums/region/index.ts` · `Region`
✓ Action de CI trivial que só repassa variáveis de ambiente para o GITHUB_OUTPUT — `.github/actions/esc-action/index.js` · `fs.createWriteStream`
✗ SDK Go gerado com apenas utilitários padrão do Pulumi — `sdk/go/logflare/internal/pulumiUtilities.go` · `pulumiUtilities`

### supabase/rust-postgres — descartar

- Código: 194 arquivos, 63 KB; linguagens: rs 115 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT/Apache-2.0 (LICENSE-APACHE e LICENSE-MIT por crate; sem LICENSE na raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente Postgres síncrono com transações e cópia binária — `postgres/src/lib.rs` · `Client`
✓ Cliente assíncrono sobre Tokio com conexão TLS plugável — `tokio-postgres/src/lib.rs` · `connect_tls`
✓ Implementação de TLS via native-tls com channel binding — `postgres-native-tls/src/lib.rs` · `MakeTlsConnector`
✓ TLS via OpenSSL com callback de configuração por domínio — `postgres-openssl/src/lib.rs` · `MakeTlsConnector`
✓ Serialização/desserialização do protocolo Postgres de baixo nível — `postgres-protocol/src/lib.rs` · `IsNull`
✓ Suporte a replicação lógica e física com atualizações de standby — `postgres-replication/src/lib.rs` · `LogicalReplicationStream`
✓ Derives ToSql/FromSql para enums, domínios e tipos compostos — `postgres-derive/src/lib.rs` · `derive_tosql`
✓ Conversões de tipos Rust para tipos Postgres com Type/Kind — `postgres-types/src/lib.rs` · `WrongType`

### supabase/scoop-bucket — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo de manifesto de pacote do Scoop para o CLI do Supabase, apenas metadados JSON (versão, URL, hash), sem código executável — `supabase.json` · `supabase`
✓ Manifesto do bucket Scoop para a versão beta do CLI, mesmo formato de metadados de instalação — `supabase-beta.json` · `supabase`
✓ Manifesto para a versão estável v2 do CLI, apenas definição de pacote de instalador — `supabase-v2-stable.json` · `supabase`
✓ Arquivo de metadados do bucket (dbdev), sem lógica — `dbdev.json` · `dbdev`
✗ Workflow de CI do GitHub para mesclar PRs automaticamente (automerge), automação de repositório, não produto — `.github/workflows/automerge.yml` · `automerge`
✗ Lista de donos de código do repositório, configuração de revisão — `.github/CODEOWNERS` · `CODEOWNERS`

### supabase/sdaudit — descartar

- Código: 92 arquivos, 65 KB; linguagens: go 44 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI completa em Go com comandos scan, check, boot, deps e security, saída text/JSON/SARIF — `cmd/sdaudit/main.go` · `runScan`
✓ Parser próprio de unit files do systemd em seções e diretivas — `internal/analyzer/parser.go` · `ParseUnitFile`
✓ Análise de tempo de boot via exec de systemd-analyze blame e critical-chain — `internal/analyzer/systemd.go` · `AnalyzeBoot`
✓ Multigrafo tipado de dependências entre units sobre gonum, com tipos de aresta Requires/Wants/BindsTo/After etc. — `internal/graph/graph.go` · `EdgeType`
✓ Detectores concretos de refs pendentes e inconsistências After/Requires — `internal/graph/analysis.go` · `FindOrderingIssues`
✓ TUI interativa em bubbletea para o resultado do scan — `internal/tui/app.go` · `Run`
✗ Regras de segurança por diretiva (NoNewPrivileges, ProtectSystem, capabilities) — `internal/rules/security/sec001_no_new_privileges.go` · `sec001`

### supabase/sdk — descartar

- Código: 364 arquivos, 15 KB; linguagens: ts 82 arq., go 14 arq., dart 5 arq., py 5 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É tooling de conformidade e geração de tipos para SDKs do Supabase, sem agentes, gateway, sandbox nem RAG; a única ideia tangencial (checar que símbolos citados existem) já é coberta e generalizada pelo item 38.1 do plano.
- Já no plano: 38.1 (teste que confere que tipos citados na doc existem) cobre a única ideia análoga; o resto, não

✓ Extrator em Go que imprime a superfície pública da API de um SDK em JSON para consumo pelos scripts da capability-matrix — `packages/go-symbol-extractor/main.go` · `extractProject`
✓ CLI que valida a matriz de capacidades em YAML contra schema JSON e specs, com modos validate e report — `packages/capability-matrix/src/cli.ts` · `run`
✓ Introspecção de banco Postgres que roda nove consultas SQL em paralelo para gerar metadados de tipos — `packages/postgrest-typegen/src/introspection/index.ts` · `introspect`
✓ Geração de tipos para múltiplas linguagens (TypeScript, Go, Python, Swift, Dart, JSON) com registro de linguagens extensível — `packages/typegen/src/languages/index.ts` · `languages`
✓ Extrator de símbolos Python que parseia um projeto e devolve JSON de símbolos — `packages/python-symbol-extractor/python_symbol_extractor/__main__.py` · `parse_python_project`
✓ Geradores de código por linguagem exportados do pacote postgrest-typegen — `packages/postgrest-typegen/src/generation/index.ts` · `generateTypescript`
✓ Suite de testes de conformidade por linguagem via workflows de CI que validam paridade de símbolos dos SDKs — `.github/workflows/validate-sdk-compliance-javascript.yml` · `run`

### supabase/shared-types — descartar

- Código: 18 arquivos, 30 KB; linguagens: ts 6 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca que só exporta módulos de tipos: nenhum código executável além de enums e interfaces — `src/index.ts` · `events`
✓ Enum de nomes de serviços da infraestrutura Supabase (Kong, Gotrue, PostgREST etc.) — `src/constants.ts` · `ServiceNames`
✓ Enum enorme de permissões estilo FGA por organização/projeto do dashboard Supabase — `src/permissions.ts` · `FgaPermissions`
✓ Enums de eventos de ciclo de vida de projeto (pausa, restore, PITR, migração de instância) — `src/events.ts` · `ProjectEvents`
✓ Tipos de notificações da plataforma com payloads específicos de upgrade de Postgres — `src/notifications.ts` · `NotificationName`
✓ Payloads internos de rotação de JWT secret e agendamento de backup — `src/projects.ts` · `UpdateJwtSecretPayload`
✗ Sem arquivo LICENSE na árvore (18 arquivos, ~30 KB) — `package.json` · `Publish`

### supabase/slim-services — descartar

- Código: 251 arquivos, 78 KB; linguagens: sh 116 arq., py 10 arq., ts 4 arq., mjs 4 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é engenharia de empacotamento de serviços de banco/backend em imagens magras, sem relação com agentes, executores de código, memória ou protocolos do zylos; as ideias de release imutável e auditoria de binários já são cobertas por F13.9/F26.6 (SBOM, proveniência).
- Já no plano: 13.9, 26.6 (SBOM/proveniência, cargo deny); nada do núcleo de agentes

✓ Pipeline de build e release de 13 serviços Supabase (postgres, auth, storage, postgrest, studio etc.) via Nix e Docker — `scripts/lib.sh` · `SERVICES`
✓ Contrato de artefatos 'portáveis' autossuficientes (sem container) com registro das libs do host esperadas — `scripts/lib.sh` · `portable_host_libs_json`
✓ Auditoria hermética de artefatos ELF/Mach-O: resolve dependências com o loader embutido e rejeita vazamento de /nix/store — `scripts/audit-portable-artifact.sh` · `bundled_loader`
✓ Sweeper de PRs de bot que aprova e enfileira merge automático e revoga aprovação se outro ator empurrou na branch — `scripts/bot-pr-auto-merge.ts` · `sweepBotPrs`
✓ Módulo que substitui fs-xattr com sidecar JSON em filesystems sem xattr, incluindo varredura com lock e cursor — `services/storage/overlay/fs-xattr/index.js` · `sweepSidecars`
✓ Guarda de release que recusa publicar sobre tag já publicada (revisões imutáveis) — `scripts/assert-revision-unpublished.sh` · `assert-revision-unpublished`
✗ Arquivamento determinístico do rootfs com derivação Nix e metadados de tamanho no manifest — `scripts/archive-artifact.sh` · `release_version`

### supabase/smart-office-demo — descartar

- Código: 164 arquivos, 52 KB; linguagens: tsx 52 arq., ts 40 arq., mjs 2 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (repositório sem LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Detector de violação de capacidade que consulta leituras de sensor dos últimos 5 minutos e cria tickets de serviço, com estados avançados simulados por setTimeout (queued→processing→assigned→resolved) — `supabase/functions/capacity-violation-detector/index.ts` · `CapacityViolationDetector`
✓ Simulador de dados de sensor que gera ocupação, temperatura, ruído e qualidade do ar de forma pseudo-realista, inclusive forçando uma violação de capacidade aleatória no fim — `supabase/functions/sensor-data-simulator/index.ts` · `SmartSensorDataGenerator`
✓ Simulador de reservas que usa OpenAI para gerar títulos de reunião e um agendador probabilístico de slots por 3 semanas — `supabase/functions/room-booking-simulator/index.ts` · `BookingScheduler`
✓ Busca natural de salas que usa a SDK 'ai' com tool calling forçado para converter texto livre em entrada estruturada e chamar a busca — `supabase/functions/room-natural-search/index.ts` · `searchRoom`
✓ Edge function de embedding local via pipeline de transformers com pooling mean e normalização — `supabase/functions/embedder/index.ts` · `embedder`
✓ Fluxo pgflow executado por EdgeWorker com passos de embedding e geração de descrição — `supabase/functions/flow-rooms-apply-ai-processing/index.ts` · `EdgeWorker`
✓ Tipos centrais do dashboard com tipos branded e type guards sobre tipos gerados do Supabase — `src/types/index.ts` · `ServiceTicket`

### supabase/supabase-embedded-dashboard — descartar

- Código: 96 arquivos, 33 KB; linguagens: tsx 69 arq., ts 11 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um cliente de management API do Supabase em TypeScript/React, sem agente, gateway, sandbox ou RAG. No máximo, o padrão de navegação em pilha (SheetNavigationContext) é triviai e o cockpit Leptos do zylos já tem navegação própria.
- Já no plano: não

✓ Gera SQL de introspecção de tabelas/colunas do Postgres, filtrando schemas de sistema como information_schema e pg_catalog — `lib/pg-meta/index.ts` · `listTablesSql`
✓ Gera consultas de log para várias tabelas de log do Supabase (edge, postgres, auth, pg_cron etc.) com cross join unnest de metadata — `lib/logs.ts` · `LogsTableName`
✓ Esquemas Zod para atualizar configuração do GoTrue (provedores de e-mail, telefone/SMS, Google OAuth) com labels de formulário — `lib/schemas.ts` · `authConfigUpdateSchema`
✓ Componente de diálogo que navega entre gerenciadores (Database, Storage, Auth, Users, Secrets, Logs) por stack de sheets, com layout distinto para mobile — `components/supabase-manager/index.tsx` · `SupabaseManagerDialog`
✓ Contexto React com pilha de navegação (push/pop/popTo/reset) para as telas do gerenciador — `app/contexts/SheetNavigationContext.tsx` · `SheetNavigationProvider`
✓ Tipos Zod de tabelas, colunas, chaves primárias e relações do Postgres retornados pela pg-meta — `lib/pg-meta/types.ts` · `postgresTableSchema`
✓ UI é essencialmente shadcn/ui pré-gerada (63 componentes boilerplate em components/ui) com lógica própria mínima — `components/ui/table.tsx` · `Table`

### supabase/supabase-go — descartar

- Código: 271 arquivos, 29 KB; linguagens: go 84 arq., sh 26 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente HTTP genérico de configuração com opções funcionais (retry, headers, logger) para o SDK Supabase — `core/configuration/configuration.go` · `Configuration`
✓ Cliente PostgREST com builder de consultas tipado e filtros — `postgrest/builder.go` · `builder`
✓ Vocabulário de paginação por número de página para chamadas de listagem — `core/pagination/pagination.go` · `Parameters`
✓ Teste de telemetria que valida o header X-Client-Info enviado pelo SDK — `telemetrytest/main.go` · `observedClientInformationHeader`
✓ Verificador de URLs em comentários com política de domínios e avisos de CI — `tools/go/commentchecker/main.go` · `loadPolicy`
✓ Identidade de módulos do SDK para telemetria — `core/modules.go` · `ModulePath`
✗ Módulo de autenticação com sessão, autorefresh e MFA — `auth/autorefresh.go` · `autorefresh`

### supabase/supabase-kt-plugins — descartar

- Código: 119 arquivos, 10 KB; linguagens: kt 63 arq., swift 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin GraphQL que instala um interceptor Apollo injetando apikey e Bearer token nos cabeçalhos das requisições — `ApolloGraphQL/src/commonMain/kotlin/io/supabase/graphql/ApolloHttpInterceptor.kt` · `ApolloHttpInterceptor`
✓ Testes do interceptor verificam Authorization 'Bearer $token' para apikey, auth token e accessToken customizado — `ApolloGraphQL/src/commonTest/kotlin/ApolloHttpInterceptorTest.kt` · `testInterceptor`
✓ Ponte nativa em Swift que chama GIDSignIn e devolve o idToken via completion handler — `ComposeAuth/src/swift/nativeBridge/GoogleSignInController.swift` · `GoogleSignInController`
✓ Componentes de formulário de autenticação com validação de senha e campos de email/telefone para Compose — `ComposeAuthUI/src/commonMain/kotlin/io/supabase/compose/auth/ui/FormValidator.kt` · `FormValidator`
✓ Fetcher que carrega imagens do Storage do Supabase para uso com as bibliotecas Coil e Coil3 — `Coil3Integration/src/commonMain/kotlin/io/supabase/coil/SupabaseStorageFetcher.kt` · `SupabaseStorageFetcher`
✓ Utilitários de teste que criam um SupabaseClient mockado para os testes dos plugins — `test-common/src/commonMain/kotlin/io/supabase/testing/SupabaseClientMock.kt` · `createMockedSupabaseClient`
✗ Composable de login com Google nativo que retorna idToken via callback e trata cancelamento (código de erro -5) — `ComposeAuth/src/appleMain/kotlin/io/supabase/compose/auth/composable/GoogleAuth.kt` · `GoogleAuth`

### supabase/supabase-micro — descartar

- Código: 29 arquivos, 45 KB; linguagens: py 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente Supabase sem dependências para MicroPython com PostgREST, Storage e auth — `src/supabase_micro/__init__.py` · `SupabaseClient`
✓ Query builder PostgREST com encadeamento de métodos (select/eq/limit/order/execute) — `src/supabase_micro/postgrest.py` · `PostgrestQueryBuilder`
✓ Cliente HTTP bruto sobre socket+ssl, com leitura de Content-Length, chunked e EOF — `src/supabase_micro/http.py` · `HTTPClient`
✓ Auth GoTrue com sessão em memória, refresh de token e decodificação de JWT sem verificar assinatura — `src/supabase_micro/auth.py` · `AuthClient`
✓ Upload/download/list/delete de arquivos em bucket via multipart/form-data — `src/supabase_micro/storage.py` · `StorageBucket`
✓ Utilitários próprios de parse de URL, url-encode e corpo multipart compatíveis com MicroPython — `src/supabase_micro/utils.py` · `build_multipart_body`
✗ Testes de auth incluem variante específica para MicroPython — `tests/test_auth_micropython.py` · `test_auth_micropython`

### supabase/supabase.ai — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém um único arquivo, index.html, sem linguagens com bytes de código detectados — `index.html` · `—`
✗ O trecho de código central está vazio: nenhum arquivo de código encontrado no repositório — `index.html` · `—`
✗ Não há arquivo de licença no repositório — `index.html` · `—`

### supabase/supamonitor — descartar

- Código: 8 arquivos, 2 KB; linguagens: rs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada. Guardar-rail de SQL específico de extensão PostgreSQL; o zylos usa SQLite nos stores e não incorpora extensões pgrx.
- Já no plano: não

✓ Instala um hook post_parse_analyze que inspeciona cada Query analisada no PostgreSQL — `src/lib.rs` · `_PG_init`
✓ Rejeita DELETE sem cláusula WHERE com pânico na análise da query — `src/lib.rs` · `delete_must_have_a_where`
✓ Encadeia com o hook anterior via pg_guard_ffi_boundary preservando o hook previo — `src/lib.rs` · `PREV_POST_PARSE_ANALYZE_HOOK`
✓ Testes de integração com SPI criando tabela e verificando DELETE com WHERE — `src/lib.rs` · `test_delete_with_where`
✓ Teste de erro esperado para DELETE sem WHERE — `src/lib.rs` · `test_delete_without_where`
✓ É uma extensão empacotada como .so/.control do PostgreSQL, não um serviço independente — `supamonitor.control` · `supamonitor`
✓ Binário auxiliar de embedding pgrx gerado pelo cargo pgrx — `src/bin/pgrx_embed.rs` · `pgrx_embed`

### supabase/tanstack-db — descartar

- Código: 55 arquivos, 46 KB; linguagens: ts 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cria coleções sincronizadas com tabelas Supabase, com opções de realtime e chaves compostas — `src/db.ts` · `supabaseCollectionOptions`
✓ Traduz filtros de subconjunto (where/order/limit) para a query string do PostgREST — `src/postgrest-filters/load-subset-options-to-search.ts` · `loadSubsetOptionsToSearch`
✓ Faz paginação por offset com contagem exata, contornando o teto db-max-rows do servidor — `src/functions.ts` · `fetchAllPages`
✓ Divide predicados IN grandes que estouram o limite de URL em chunks concorrentes com aborto conjunto — `src/functions.ts` · `loadChunks`
✓ Assina mudanças do Supabase Realtime e escreve insert/update/delete na coleção local — `src/realtime.ts` · `attachSupabaseListeners`
✓ Empurra agregações (count/sum/avg/min/max) para o servidor quando a consulta é agregação pura — `src/query-once.ts` · `isServerAggregate`
✓ Monta requisições PostgREST manualmente reusando auth e headers do supabase-js — `src/postgrest-request.ts` · `postgrestRequest`
✓ Gerencia troca de canais realtime com canal pendente e fallback para assinatura sem filtro — `src/realtime.ts` · `subscribeToChanges`

### supabase/terraform-provider-ripe-atlas — descartar

- Código: 36 arquivos, 50 KB; linguagens: go 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Expõe um recurso Terraform `ripeatlas_measurement` que cria medições RIPE Atlas (ping, traceroute, DNS, TLS, HTTP) com blocos de cohortes que dividem um pool de sondas — `provider/measurement.go` · `measurementResource`
✓ Roda validação em tempo de plano, incluindo seleção de sondas antes do apply e preservação de msm_id de cohortes existentes — `provider/measurement.go` · `ModifyPlan`
✓ Valida blocos de opções contra o tipo de medição e enums/ranges (protocolos ICMP/UDP/TCP, classes DNS IN/CHAOS) — `provider/options.go` · `validateOptions`
✓ Converte blocos de opções do HCL em estruturas de configuração da biblioteca atlasctl, com valor nulo mapeado para 'não definido' — `provider/options.go` · `buildMsmOptions`
✓ Monta clientes de API RIPE Atlas a partir de api_key via config ou variável de ambiente RIPE_ATLAS_API_KEY — `provider/provider.go` · `providerClients`
✓ Suporta fonte de sondas em arquivo snapshot ou cache com TTL que se atualiza da API RIPE, com fallback por variáveis de ambiente — `provider/provider.go` · `buildProbeSource`
✓ Binário servido como plugin Terraform via providerserver do framework da HashiCorp — `main.go` · `main`

### supabase/terraform-provider-supabase — descartar

- Código: 178 arquivos, 30 KB; linguagens: go 25 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Provider Terraform construído sobre o terraform-plugin-framework, que serve o provider via providerserver com endereço do registry — `main.go` · `providerserver.Serve`
✓ Gerador de código que varre arquivos Go com go/ast para encontrar construtores New* que retornam resource.Resource ou datasource.DataSource e escreve um registry_gen.go — `internal/generate/registry/main.go` · `constructorKind`
✓ Recurso supabase_apikey com CRUD real contra a API do Supabase, usando o cliente gerado por OpenAPI github.com/supabase/cli/pkg/api — `internal/provider/apikey_resource.go` · `APIKeyResource`
✓ Lógica de import de API key com resolução de múltiplos formatos de ID (ref/nome, ref/nome/tipo, UUID) e detecção de chaves legadas — `internal/provider/apikey_resource.go` · `resolveAPIKeyImportID`
✓ Pacote de erros tipados para a API remota, com NotFoundErr e helper errors.As para detectar not-found — `internal/errs/not_found.go` · `NewNotFoundErr`
✓ Plan modifier que compara JSON semanticamente (não textual) para decidir RequiresReplace, com decoder UseNumber para inteiros grandes — `internal/planmodifiers/json.go` · `RequiresReplaceIfJSONChanged`
✓ Helpers de teste de aceitação que geram nomes aleatórios com crypto/rand e prefixo fixo — `internal/acctest/random.go` · `RandomName`

### supabase/terraform-provider-supabase-analytics — descartar

- Código: 46 arquivos, 261 KB; linguagens: go 7 arq.; licença detectada: MPL-2.0 (modelo: MPL-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Provider Terraform implementado com terraform-plugin-framework, com data source de consulta a endpoints Logflare e resources para endpoints e sources — `provider/provider.go` · `logflareProvider`
✓ Data source que consulta um endpoint do Logflare por token e converte o resultado JSON em valores dinâmicos do Terraform — `provider/endpoint_query_data_source.go` · `EndpointQueryDataSource`
✓ Resource CRUD (Create/Read/Update/Delete) de endpoints de query via cliente OpenAPI gerado — `provider/endpoints_resource.go` · `EndpointResource`
✓ Resource de sources do Logflare com quota de API, TTL de tabela BigQuery e notificações Slack/webhook — `provider/sources_resource.go` · `SourceResource`
✓ Cliente HTTP inteiramente gerado por oapi-codegen a partir de api/openapi.yaml (222 KB de código gerado) — `internal/pkg/api/client.gen.go` · `ClientWithResponses`
✓ Autenticação via access token (variável LOGFLARE_ACCESS_TOKEN) injetado como header Bearer no cliente — `provider/provider.go` · `Configure`
✓ Binário do provider servido via providerserver do plugin-framework, endereço registry.terraform.io/logflare/logflare — `main.go` · `providerserver.Serve`

### supabase/test-public-private-invoke — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém src/ nem crates; só workflows de GitHub Actions e CODEOWNERS — `.github/workflows/integration-trigger.yml` · `integration-trigger`
✓ Workflow de 'doorbell' de integração pública, típico de teste de infraestrutura do Supabase, não de produto — `.github/workflows/public-integration-doorbell.yml` · `public-integration-doorbell`
✗ A árvore tem apenas 4 arquivos e nenhum código fonte em nenhuma linguagem — `README.md` · `README`
✗ Sem arquivo de licença e sem trechos de código central extraídos — `README.md` · `README`

### supabase/ts-to-rls-demo — descartar

- Código: 21 arquivos, 18 KB; linguagens: js 4 arq., tsx 3 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Componente que importa a biblioteca externa ts-to-rls e monta declarções globais no Monaco para autocompletar a DSL — `src/components/RLSTester.tsx` · `handleEditorWillMount`
✓ Executa o código do usuário passando policy, column, auth, session, from, currentUser e policies como argumentos de new Function — `src/components/RLSTester.tsx` · `executeCode`
✓ Exemplos embutidos apenas como strings de template (políticas de ownership, multi-tenant, roles) — `src/components/RLSTester.tsx` · `EXAMPLES`
✓ Script de build que copia ou concatena arquivos .d.ts do node_modules para embutir os tipos no editor — `scripts/copy-types.js` · `copyFileSync`
✓ Configuração de lint padrão de app React, sem lógica de domínio — `eslint.config.js` · `tseslint`
✓ Configuração de tema/cores Tailwind do playground — `tailwind.config.js` · `content`
✓ Bootstrap padrão do React StrictMode, sem nada de agentes, gateway ou RLS próprio — `src/main.tsx` · `createRoot`

### supabase/ubuntu-cis-audit — descartar

- Código: 53 arquivos, 25 KB; linguagens: go 15 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Cobra que gera especificação de baseline CIS da máquina em YAML ou JSON — `scanner/cmd/cis-generate-spec/main.go` · `rootCmd`
✓ Exclusões padrão de caminhos (/proc, /sys, /tmp) e scanners desabilitados (port, process) — `scanner/internal/config/defaults.go` · `DefaultExclusions`
✓ Configuração em três camadas de precedência (padrões > arquivo YAML > flags) com casamento de glob — `scanner/internal/config/loader.go` · `IsPathExcluded`
✓ Varre o sistema de arquivos com filepath.WalkDir capturando permissões e dono via syscall.Stat_t — `scanner/internal/scanners/files.go` · `buildFileSpec`
✓ Lê /etc/group e parser de linhas groupname:password:gid:users — `scanner/internal/scanners/groups.go` · `getGroups`
✓ Executa sysctl -a e filtra parâmetros de kernel excluídos por padrão glob — `scanner/internal/scanners/kernel_params.go` · `parseKernelParams`
✓ Scanner de comandos CIS é um no-op explícito, placeholder para checagens futuras — `scanner/internal/scanners/commands.go` · `CommandScanner`
✓ Logger estruturado com formatos json/logfmt via charmbracelet/log — `scanner/internal/logger/logger.go` · `Setup`

### supabase/ubuntu-nix-sbom — descartar

- Código: 19 arquivos, 27 KB; linguagens: go 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com subcomandos ubuntu/nix/combined que gera SBOM SPDX 2.3 e salva em JSON — `cmd/sbom/main.go` · `combinedCommand`
✓ Lê pacotes instalados executando dpkg-query e filtra os com status instalado — `internal/ubuntu/generator.go` · `getInstalledPackages`
✓ Extrai licença e copyright lendo /usr/share/doc/<pacote>/copyright e normaliza para identificadores SPDX — `internal/ubuntu/generator.go` · `normalizeLicense`
✓ Envolve o sbomnix externo via exec.Command para gerar SBOM de derivações Nix — `internal/nix/wrapper.go` · `Wrapper`
✓ Define structs SPDX (Document, Package, Relationship, ExternalRef) com tags JSON — `internal/spdx/types.go` · `Document`
✓ Calcula checksum SHA-256 dos arquivos de um pacote dpkg quando include-files está ativado — `internal/ubuntu/generator.go` · `calculatePackageChecksum`
✗ Funde SBOMs Ubuntu e Nix num documento só, renumerando SPDXIDs com prefixos e validando CPE 2.3 — `internal/merge/merger.go` · `Merger.Merge`

### supabase/virtiofsd — descartar

- Código: 51 arquivos, 248 KB; linguagens: rs 38 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 E BSD-3-Clause (LICENSE-APACHE e LICENSE-BSD-3-Clause presentes; dupla licença com copyright Intel/Chromium/Red Hat))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa o protocolo FUSE completo, despachando todos os opcodes (lookup, read, write, setxattr etc.) para uma trait FileSystem genérica — `src/server.rs` · `handle_message`
✓ Tabela de despacho mapeia opcodes como Opcode::Lookup, Opcode::Readdirplus e Opcode::SetupMapping para métodos do servidor — `src/server.rs` · `Server`
✓ Implementa filesystem passthrough com armazenamento de inodes, file handles e limites de FDs do hóspede — `src/passthrough/mod.rs` · `PassthroughFs`
✓ Serializa e desserializa o estado interno do FS para migração de VM, com reconstrução de caminhos via /proc/self/fd e verificação TOCTTOU — `src/passthrough/device_state/mod.rs` · `SerializableFileSystem`
✓ Mapeia UIDs/GIDs entre host e hóspede com RangeMap, suportando squash, faixas e proibição explícita de IDs — `src/soft_idmap/mod.rs` · `IdMap`
✓ Binary CLI (clap) que roda como backend vhost-user com opções de sandbox (namespace/chroot), seccomp (kill/log/trap) e políticas de cache — `src/main.rs` · `Opt`
✓ Projeto é um daemon de hypervisor: copyright Intel/Chromium OS/Red Hat, crate publicado como virtiofsd com módulos fuse, vhost_user e seccomp — `src/lib.rs` · `Error`

### supabase/xpg — descartar

- Código: 52 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' nos trechos centrais — `README.md` · `xpg`
✓ Placa de exemplo de extensão PostgreSQL em C, não Rust — `examples/hello/src/hello.c` · `hello`
✓ SQL de extensão de exemplo (control/sql), sem lógica reaproveitável — `examples/hello/sql/hello.sql` · `hello`
✗ Projeto é infra de build Nix de PostgreSQL com patches, não um sistema executável — `nix/postgresql/default.nix` · `xpg-core`
✗ CI de extensão PostgreSQL reutilizável via GitHub Actions — `.github/workflows/reusable_extension_ci.yml` · `ci`
✗ Suites de versões 12 a 19 do PostgreSQL empacotadas em Nix — `nix/postgresql/16.nix` · `postgresql`
✗ Nada na árvore toca gateway de modelos, agentes, MCP, sandbox, RAG ou SOAR — `default.nix` · `xpg`
