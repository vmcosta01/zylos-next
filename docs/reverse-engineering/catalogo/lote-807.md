# Catálogo — lote 807

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 2 · descartar 48 · tempo do lote: 10 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [supabase/evals](https://github.com/supabase/evals) | garimpar | Framework de evals em TypeScript para agentes CLI (Claude Code, Codex, OpenCode) com parsers de transcript, sandbox Docker e juiz LLM — mecanismos concretos reaproveitáveis como referência para os evals do zylos (22.6, F36, F37). |
| 2 | [supabase/mcp](https://github.com/supabase/mcp) | garimpar | Servidor MCP TypeScript completo e bem testado; mecanismos de confirmação por elicitação assinada (HMAC+TTL) e observação de chamadas de ferramenta podem inspirar o F27A/F15, mas o domínio é Supabase, não núcleo do zylos. |
| 3 | [mobile-next/create-mobilewright](https://github.com/mobile-next/create-mobilewright) | descartar | É apenas um scaffold TypeScript (`npm init mobilewright`) que gera arquivos de projeto de teste mobile; sem agente, gateway, MCP ou qualquer mecanismo reaproveitável pelo zylos em Rust. |
| 4 | [mobile-next/devicekit-ios-h264](https://github.com/mobile-next/devicekit-ios-h264) | descartar | Código real, mas é streaming H.264/Opus da tela do iPhone via ReplayKit em Swift/Objective-C — nada aplicável a um projeto Rust de agentes de IA. |
| 5 | [mobile-next/milliways](https://github.com/mobile-next/milliways) | descartar | App de demonstração de restaurante (Kotlin/Swift, tema Guia do Mochileiro) com cardápio, pedidos e cupom fixo; nada de IA, agentes ou protocolos e sem licença. |
| 6 | [mobile-next/mobile-next-assets](https://github.com/mobile-next/mobile-next-assets) | descartar | O repositório não contém código algum: são só 5 arquivos de imagem/vídeo (banners e demo do mobile-mcp), sem licença e sem bytes de código. |
| 7 | [mobile-next/mobilewright-cli](https://github.com/mobile-next/mobilewright-cli) | descartar | Não há código real: 4 arquivos (~0 KB), nenhum trecho de código recuperável, então nada pode ser verificado ou aproveitado. |
| 8 | [mobile-next/mobilewright-examples](https://github.com/mobile-next/mobilewright-examples) | descartar | Repositório de exemplos/tutorial do framework mobilewright (testes E2E de apps móveis em TypeScript/Swift/Dart), sem código Rust e sem mecanismo reaproveitável ao zylos. |
| 9 | [mobile-next/mobilewright-mcp](https://github.com/mobile-next/mobilewright-mcp) | descartar | Repositório praticamente vazio (4 arquivos, ~0 KB), com um único index.js sem nenhum trecho de código disponível — nada avaliável e nada reaproveitável. |
| 10 | [mobile-next/playground](https://github.com/mobile-next/playground) | descartar | App de demonstração mobile (SwiftUI/Kotlin) com telas fictícias para testar ferramentas de automação UI, sem nada reaproveitável em Rust para o zylos. |
| 11 | [mobile-next/react-device-view](https://github.com/mobile-next/react-device-view) | descartar | Biblioteca React/TypeScript para visualizar e controlar telas de dispositivos móveis remotos (emulação de aparelho no navegador); não é Rust nem tem mecanismo aproveitável pelo zylos. |
| 12 | [mobile-next/worldtourdemoapp](https://github.com/mobile-next/worldtourdemoapp) | descartar | App demo SwiftUI de turismo/compras (listas estáticas e carrinho fake), sem qualquer relação com agentes de IA, gateway, MCP ou Rust; nada reaproveitável ao zylos. |
| 13 | [supabase/auth](https://github.com/supabase/auth) | descartar | Servidor de autenticação completo em Go (GoTrue) para SaaS multiusuário — domínio e linguagem fora do escopo do zylos, cujo plano já cobre identidade/tenant e segurança por conta própria. |
| 14 | [supabase/auth-helpers](https://github.com/supabase/auth-helpers) | descartar | Biblioteca TypeScript deprecated de integração de autenticação do Supabase com frameworks web (Next.js, Remix, SvelteKit), sem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 15 | [supabase/dbdev](https://github.com/supabase/dbdev) | descartar | É um registro de pacotes SQL para extensões Postgres (CLI + site Next.js + migrações Supabase), sem nenhum mecanismo de agente, gateway, sandbox ou memória que o zylos aproveite. |
| 16 | [supabase/edge-runtime](https://github.com/supabase/edge-runtime) | descartar | Runtime Deno/V8 para funções edge em JS/TS com pool de workers e esbuild/eszip — mecanismo completamente diferente da escada de executores do zylos (WASM, Landlock, Seatbelt, Job Object) e incompatível com a filosofia de sandbox nativo sem Node/JS no F17. |
| 17 | [supabase/etl](https://github.com/supabase/etl) | descartar | É um serviço de CDC/ETL em Rust (replicação lógica do Postgres para BigQuery/ClickHouse/Snowflake/DuckLake), sem qualquer relação com agentes de IA, gateway de modelos ou MCP; nada do plano cobre nem precisa disso. |
| 18 | [supabase/headless-vector-search](https://github.com/supabase/headless-vector-search) | descartar | Edge Function Deno minúscula (OpenAI ada-002 + rpc match_page_sections + streaming de completion) que duplica o que a F22 do plano já cobre com stack local própria; nada reaproveitável para Rust/zylos. |
| 19 | [supabase/iceberg-js](https://github.com/supabase/iceberg-js) | descartar | Cliente TypeScript do Apache Iceberg REST Catalog, código real e bem testado, mas totalmente fora do escopo de agentes de IA do zylos (sem gateway, ferramentas, memória, sandbox ou coordenação). |
| 20 | [supabase/index_advisor](https://github.com/supabase/index_advisor) | descartar | Não há código real analisável (0 bytes de código, nenhum trecho fonte; só scripts SQL de migração de extensão PostgreSQL e testes regressivos SQL), e é um domínio alheio ao zylos. |
| 21 | [supabase/libcluster_postgres](https://github.com/supabase/libcluster_postgres) | descartar | Estratégia libcluster em Elixir (descoberta de nós BEAM via Postgres LISTEN/NOTIFY), sem relação com Rust, agentes de IA ou qualquer componente do zylos. |
| 22 | [supabase/pg_crdt](https://github.com/supabase/pg_crdt) | descartar | Extensão C de Postgres que expõe CRDTs do Automerge como tipos SQL — código real e competente, mas fora do ecossistema Rust do zylos e sem mecanismo que o plano não cubra. |
| 23 | [supabase/pg_graphql](https://github.com/supabase/pg_graphql) | descartar | Extensão PostgreSQL (pgrx) que expõe um banco relacional como API GraphQL por transpilação GraphQL→SQL; mecanismo sem relação com gateway de modelos, agentes, MCP ou qualquer fase do plano do zylos. |
| 24 | [supabase/pg_jsonschema](https://github.com/supabase/pg_jsonschema) | descartar | Extensão PostgreSQL (pgrx) de validação JSON Schema em SQL; mecanismo competente mas sem relação com agentes de IA do zylos. |
| 25 | [supabase/pg_net](https://github.com/supabase/pg_net) | descartar | Extensão C para PostgreSQL que faz HTTP assíncrono dentro do banco; mecanismo interessante (fila em tabela + worker com epoll/kqueue + libcurl) mas fora do escopo Rust do zylos, cujas necessidades de HTTP/fila já estão cobertas pelas ferramentas e fases existentes. |
| 26 | [supabase/pg_netstat](https://github.com/supabase/pg_netstat) | descartar | Extensão PostgreSQL (pgx) de captura de pacotes com pcap e background worker — mecanismo totalmente fora do escopo do zylos e sem sobreposição com o plano. |
| 27 | [supabase/pg-toolbelt](https://github.com/supabase/pg-toolbelt) | descartar | Biblioteca TypeScript real e madura de migração/gerência de esquema PostgreSQL (pg-delta, pg-topo), sem qualquer mecanismo aplicável a agentes de IA em Rust. |
| 28 | [supabase/postgres](https://github.com/supabase/postgres) | descartar | É infraestrutura de build/implantação do banco PostgreSQL da Supabase (Ansible, Nix, CI AWS, Go CLIs), sem qualquer mecanismo de agente de IA, gateway de modelos, MCP, RAG ou sandbox reaproveitável pelo zylos. |
| 29 | [supabase/postgres-meta](https://github.com/supabase/postgres-meta) | descartar | Biblioteca TypeScript/Node para introspecção e administração de metadados do PostgreSQL via SQL e API REST — domínio útil mas já coberto pelo zylos com SQLite/RAG, sem mecanismo reaproveitável em Rust que o plano não tenha. |
| 30 | [supabase/realtime](https://github.com/supabase/realtime) | descartar | Servidor multilocatário de realtime em Elixir/Phoenix (broadcast/presence/CDC do Postgres) sem nenhum mecanismo aplicável a agentes de IA; nada que o plano do zylos não cubra com formas próprias. |
| 31 | [supabase/server](https://github.com/supabase/server) | descartar | SDK TypeScript de middleware de auth/cliente para Supabase Edge Functions (Hono/H3/Elysia/NestJS), sem código Rust e sem mecanismo genérico novo para o zylos — a única sobreposição conceitual (OAuth 2.1 Protected Resource para MCP) já é coberta pela F27. |
| 32 | [supabase/setup-cli](https://github.com/supabase/setup-cli) | descartar | GitHub Action TypeScript para instalar o Supabase CLI mais um sweeper de PRs do Dependabot; nada que toque nos domínios do zylos |
| 33 | [supabase/splinter](https://github.com/supabase/splinter) | descartar | Coleção de lints SQL para PostgreSQL (views de auditoria de banco, RLS, chaves, índices) com empacotamento em Python; nada de agentes, gateway, Rust ou execução de código, irrelevante ao zylos. |
| 34 | [supabase/ssr](https://github.com/supabase/ssr) | descartar | SDK TypeScript de cookies de autenticação do Supabase, sem relação com agentes de IA em Rust; nada do mecanismo é reaproveitável pelo plano. |
| 35 | [supabase/storage](https://github.com/supabase/storage) | descartar | Armazenamento de objetos estilo S3 em TypeScript/Postgres: código real e sólido, mas domínio sem relação com agentes de IA do zylos; só 2 arquivos Rust (fila SQS) e nada do plano depende de storage de objetos. |
| 36 | [supabase/supabase](https://github.com/supabase/supabase) | descartar | Monorepo TS/React do backend Supabase (studio, docs, UI, api-types); nada de agentes de IA em Rust e os trechos centrais são só barrels de exportação e tipos OpenAPI. |
| 37 | [supabase/supabase-action-example](https://github.com/supabase/supabase-action-example) | descartar | Exemplo de tutorial do Supabase Actions (CI + Terraform para remotes), sem mecanismo reaproveitável ao Rust do zylos |
| 38 | [supabase/supabase-csharp](https://github.com/supabase/supabase-csharp) | descartar | SDK cliente C# do Supabase (auth, storage, functions, realtime): código real e bem testado, mas é biblioteca de acesso a serviço externo, sem mecanismo aplicável ao núcleo Rust de agentes do zylos. |
| 39 | [supabase/supabase-flutter](https://github.com/supabase/supabase-flutter) | descartar | SDK Dart/Flutter para Supabase (PostgREST, auth, realtime, storage): código real e bem testado, mas cliente de BaaS em Dart, sem mecanismo reaproveitável para o Rust do zylos. |
| 40 | [supabase/supabase-grafana](https://github.com/supabase/supabase-grafana) | descartar | Pilha de observabilidade (Grafana+Prometheus via shell/Docker) para projetos Supabase hospedados, sem código Rust nem mecanismo reaproveitável ao zylos; o único trecho real é um script de bootstrap em bash. |
| 41 | [supabase/supabase-js](https://github.com/supabase/supabase-js) | descartar | SDK cliente TypeScript do Supabase (auth, postgrest, realtime, storage, functions): código real e de qualidade, mas em TypeScript e para um serviço externo, sem mecanismo reaproveitável ao Rust do zylos além de ideias genéricas já cobertas pelo plano. |
| 42 | [supabase/supabase-kt](https://github.com/supabase/supabase-kt) | descartar | SDK cliente Kotlin Multiplataforma do Supabase (Auth/Postgrest/Realtime/Functions): nada relacionado a agentes de IA, execução, RAG ou coordenação; será descartado. |
| 43 | [supabase/supabase-py](https://github.com/supabase/supabase-py) | descartar | SDK cliente Python do Supabase (auth, postgrest, realtime, functions, typegen): código real e de qualidade, mas é biblioteca cliente de BaaS em Python, sem mecanismo reaproveitável para o núcleo Rust do zylos nem coberto por lacuna do plano. |
| 44 | [supabase/supabase-swift](https://github.com/supabase/supabase-swift) | descartar | SDK cliente do Supabase em Swift para iOS/macOS — nada disso toca o núcleo Rust de agentes do zylos; o código real é cliente HTTP de backend (Auth, PostgREST, Storage, Realtime), não orquestração de agentes. |
| 45 | [supabase/supautils](https://github.com/supabase/supautils) | descartar | É uma extensão PostgreSQL em C para governança de DDL no Supabase; nada interage com agentes, gateways de modelo ou qualquer peça do zylos. |
| 46 | [supabase/supavisor](https://github.com/supabase/supavisor) | descartar | Pooler de conexões PostgreSQL em Elixir/Phoenix, sem relação com agentes de IA; o único código Rust é um NIF de parser de SQL, fora do escopo do zylos. |
| 47 | [supabase/vault](https://github.com/supabase/vault) | descartar | Código real e bem feito (extensão Postgres em C com libsodium), mas é específico do PostgreSQL e o zylos não usa Postgres nem precisaria de criptografia determinística em coluna; o cofre por tenant já está no plano em Rust. |
| 48 | [supabase/vecs](https://github.com/supabase/vecs) | descartar | Cliente Python para pgvector no PostgerSQL do Supabase; o zylos usa SQLite/sqlite-vec local e já cobre RAG no F22, então nada reaproveitável. |
| 49 | [supabase/walrus](https://github.com/supabase/walrus) | descartar | Sem nenhum trecho de código real na amostra: é uma extensão PostgreSQL de captura de WAL (SQL/testes de regressão), sem Rust nem mecanismo aplicável ao zylos. |
| 50 | [supabase/wrappers](https://github.com/supabase/wrappers) | descartar | Framework Rust para FDWs do Postgres (pgrx), com acoplamento total ao Postgres e ao ecossistema Supabase; nada disso é reaproveitável em agentes de IA, e o plano já cobre integrações por rotas próprias (F27, F28). |

## Detalhe por repositório

### supabase/evals — garimpar

- Código: 1545 arquivos, 85 KB; linguagens: ts 451 arq., tsx 20 arq., mjs 8 arq., sh 2 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de arquitetura para os evals do agente (22.6: conjunto de avaliação; 34.2: fixtures gravadas) e para o laço de melhoria do F36 (juiz LLM, parsers de transcript canônicos, agentes CLI como candidatos). Os benchmarks de segurança multi-tenant (RLS cross-tenant leak) inspiram testes do F16.
- Já no plano: 22.6, 34.2, F36 (36.2, 36.6), 37.2

✓ Motor genérico que compõe runner+parser de agentes CLI num AgentHarness, com arquivamento de sessão e adaptação de transcript — `packages/core/src/agents/engine.ts` · `createCliAgent`
✓ Parser dedicado que transforma o transcript JSONL do Claude Code em eventos canônicos — `packages/core/src/agents/claude-code/index.ts` · `claudeCodeParser`
✓ Parser dedicado do Codex, ligado ao runner pelo mesmo registro de agentes — `packages/core/src/agents/codex/index.ts` · `codexRunner`
✓ Juiz LLM com rubrica integrado ao contexto de pontuação das evals — `packages/core/src/index.ts` · `JudgeResult`
✓ Camada de adaptação de transcript para visões agnósticas de harness (agentReport, toolCalls) — `packages/core/src/parsers/adapt.ts` · `adaptTranscript`
✓ Sandbox Docker com stack Supabase local e contexto de pontuação para evals — `packages/sandbox/src/index.ts` · `buildLocalStackScoringContext`
✓ Benchmark CLI com métricas, migrações e worktrees testadas — `evals/cli/build-cli-004-worktree-stacks/metrics.ts` · `metrics`
✗ Benchmarks prontos com fixtures SQL, verificação de vazamento entre tenants e RAG com permissões — `evals/benchmark/build-tests-001-rls-tenant-isolation/EVAL.ts` · `EVAL`

### supabase/mcp — garimpar

- Código: 274 arquivos, 56 KB; linguagens: ts 101 arq., tsx 18 arq., mjs 5 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O fluxo de elicitação com requestState assinado por HMAC, TTL e vínculo ao principal é um modelo concreto para o item 27.3 (ferramentas MCP que pedem aprovação) e reforça o F15/32.2; o padrão de observer/onToolCall com fatos tipados serve de referência para o rastro do F14. O restante (tools específicas de Supabase/PostgREST, MCP Apps) é domínio externo sem reaproveito direto.
- Já no plano: 27.1-27.6 (F27A servidor MCP), F15 (15.1-15.9), F14.6; a parte de confirmação assinada dialoga com 35.1/35.4

✓ Servidor MCP do Supabase com grupos de features (account, database, debugging, development, docs, functions, branching, feedback, notebooks, storage) filtrados pelas capacidades da plataforma — `packages/mcp-server-supabase/src/server.ts` · `createSupabaseMcpServer`
✓ Confirmação de ferramentas custosas/destrutivas via elicitação multi-round-trip com codec HMAC de requestState, TTL configurável (padrão 600s) e vínculo ao principal do pedido — `packages/mcp-server-supabase/src/server.ts` · `createRequestStateCodec`
✓ CLI que serve o servidor por stdio ou HTTP local (com bind-address, allowed-host e http-token), lendo token de flag ou variável de ambiente — `packages/mcp-server-supabase/src/cli.ts` · `startLocalHttpEntry`
✓ Framework MCP genérico reutilizável com definição tipada de tools/resources, observação de chamadas (onToolCall, RequestObserver) e suporte a tools/resources dinâmicos por contexto — `packages/mcp-utils/src/server.ts` · `createMcpServer`
✓ Suporte experimental a MCP Apps: negociação da extensão por capabilities do cliente, URIs de views (issues, create_project, create_branch) e metadados de view em _meta — `packages/mcp-server-supabase/src/apps/index.ts` · `clientSupportsApps`
✓ Servidor MCP para PostgREST que expõe ferramenta de request HTTP genérica e conversão SQL -> requisição PostgREST — `packages/mcp-server-postgrest/src/server.ts` · `createPostgrestMcpServer`
✓ Coleta de segredos em modo URL com template validado que exige placeholders {ref} e {name} — `packages/mcp-server-supabase/src/server.ts` · `assertValidConnectUrlTemplate`
✓ Cliente da Content API via GraphQL que carrega e minifica o esquema e permite setUserAgent por requisição — `packages/mcp-server-supabase/src/content-api/index.ts` · `createContentApiClient`

### mobile-next/create-mobilewright — descartar

- Código: 21 arquivos, 33 KB; linguagens: ts 5 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI interativo (Node) que pergunta linguagem, plataforma iOS/Android e bundleId e escreve arquivos de projeto — `src/index.ts` · `askQuestions`
✓ Instala dependências via execSync após montar um plano de instalação com pacotes @latest — `src/index.ts` · `installDependencies`
✓ Detecta bundle ID de apps iOS parseando project.pbxproj com expressões regulares — `src/detect.ts` · `findIosAppBundleId`
✓ Detecta applicationId Android lendo build.gradle(.kts) e fallback para o namespace — `src/detect.ts` · `findAndroidApplicationId`
✓ Detecta apps Expo lendo app.json e extraindo bundleIdentifier/package — `src/detect.ts` · `detectExpoApps`
✓ Detecta o gerenciador de pacotes (npm/pnpm/yarn/bun) por lockfile, campo packageManager e user agent — `src/package-manager.ts` · `detectPackageManager`
✓ Gera conteúdo de config/teste/tsconfig e ajusta .gitignore do projeto criado — `src/project.ts` · `createConfigContent`
✓ Diagnóstico pós-instalação que reporta cópias duplicadas do Playwright caminhando node_modules — `src/project.ts` · `findInstallProblem`

### mobile-next/devicekit-ios-h264 — descartar

- Código: 41 arquivos, 19 KB; linguagens: swift 20 arq., c 1 arq., h 1 arq.; licença detectada: LICENSE: Functional Source License, Version 1.1, ALv2 Future License  (modelo: Functional Source License 1.1 (com ALv2 futura) — licença não livre no presente, restritiva)
- Serve ao zylos: nada
- Já no plano: não

✓ Broadcast Upload Extension captura amostras de vídeo/áudio do ReplayKit e as encaminha para um streamer — `BroadcastUploadExtension/SampleHandler.swift` · `SampleHandler`
✓ Codifica vídeo H.264 com controle de bitrate ao vivo e responde a comandos JSON-RPC (setBitrate, requestKeyFrame, pause, resume, stop) — `BroadcastUploadExtension/ScreenStreamer.swift` · `ScreenStreamer`
✓ Servidor TCP local (127.0.0.1) via Network.framework que entrega NALUs e quadros Opus para clientes conectados — `BroadcastUploadExtension/TCPServer.swift` · `TCPServer`
✓ Encoder H.264 próprio sobre VideoToolbox com manipulação de NAL e re-encoding do último quadro como IDR — `h264-codec/Sources/h264-codec/H264Encoder.swift` · `H264Encoder`
✓ Encoder de áudio Opus em C com conversor de formato para CMSampleBuffer — `opus-codec/Sources/OpusEncoder/OpusEncoder.c` · `OpusEncoder`
✓ App SwiftUI que inicia automaticamente o broadcast manipulando o RPSystemBroadcastPickerView — `devicekit.h264/BroadcastStarterView.swift` · `BroadcastStarterView`
✗ Há testes unitários dos codecs em Swift — `h264-codec/Tests/h264-codecTests/h264_codecTests.swift` · `h264_codecTests`

### mobile-next/milliways — descartar

- Código: 127 arquivos, 15 KB; linguagens: kt 17 arq., swift 14 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ App de exemplo de pedidos de restaurante com carrinho, desconto por cupom fixo "MARVIN" e totais calculados — `ios/Milliways/Models/OrderManager.swift` · `OrderManager`
✓ Modelo de item de menu apenas com nome, descrição, preço e cor, sem qualquer integração externa — `ios/Milliways/Models/MenuItem.swift` · `MenuItem`
✓ Uso de CoreLocation com verificação de proximidade a coordenada fixa apenas como piada temática — `ios/Milliways/Models/LocationFetcher.swift` · `LocationFetcher`
✓ Validação de e-mail intencionalmente incorreta (aceita string sem @), marcada como bug proposital de demo — `ios/Milliways/Views/EditProfileView.swift` · `EditProfileView`
✓ Tela de entrega com contador de tempo aleatório de milhões de minutos, puro efeito visual — `ios/Milliways/Views/DeliveryView.swift` · `DeliveryView`
✓ Espelho Android em Compose com as mesmas telas de menu e pedido, sem lógica de backend — `android/app/src/main/java/com/mobilenext/Milliways/model/OrderManager.kt` · `OrderManager`
✓ Testes em TypeScript apenas de conformance/UI de mobile, sem código de servidor ou agente — `tests/milliways.test.ts` · `milliways`
✓ Pedidos anteriores e estatísticas do usuário são dados fixos gravados no código — `ios/Milliways/Views/AccountView.swift` · `AccountView`

### mobile-next/mobile-next-assets — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com apenas 5 arquivos de mídia, nenhum arquivo de código — `mobile-next-banner.png` · `(nenhum símbolo — não há código)`
✗ Vídeo de demonstração do mobile-mcp, sem implementação — `mobile-mcp-demo-mobile-next-1080.mp4` · `(nenhum símbolo — não há código)`
✗ Imagens de divulgação, sem licença no repositório — `mobile-next-main-banner.png` · `(nenhum símbolo — não há código)`

### mobile-next/mobilewright-cli — descartar

- Código: 4 arquivos, 0 KB; linguagens: js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença Apache-2.0 definida no repositório — `LICENSE` · `LICENSE`
✗ O repositório tem apenas 4 arquivos e 0 KB de código, sem nenhum trecho de código central recuperado — `package.json` · `package.json`
✗ O único arquivo de código é um JavaScript, mas sem conteúdo disponível para análise — `index.js` · `index.js`
✗ Existe um workflow de publicação no GitHub Actions — `.github/workflows/publish.yml` · `publish.yml`

### mobile-next/mobilewright-examples — descartar

- Código: 89 arquivos, 11 KB; linguagens: ts 4 arq., swift 3 arq., h 1 arq., dart 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ App de demonstração Flutter usado como alvo de testes, com widgets comuns (TextField, Checkbox, lista) e repros de bugs do framework — `flutter/lib/main.dart` · `DemoHomePage`
✓ Configuração do framework mobilewright para testes em Android, com projeto nomeado 'android' — `android-custom-activity/mobilewright.config.ts` · `defineConfig`
✓ Configuração de teste apontando para o app demo da Sauce Labs via bundleId Android — `sauce-labs-my-demo-app/mobilewright.config.ts` · `defineConfig`
✓ Testes Playwright de webview rodando tanto em desktop (Chromium) quanto em iOS/Android — `web-tests-on-desktop-and-mobile/playwright.config.ts` · `devices`
✓ Template boilerplate de AppDelegate iOS do Flutter, sem lógica própria — `flutter/ios/Runner/AppDelegate.swift` · `AppDelegate`
✓ Teste XCTest vazio, apenas comentário de exemplo do template — `flutter/ios/RunnerTests/RunnerTests.swift` · `RunnerTests`
✗ Total de 89 arquivos com apenas 11 KB de código, majoritariamente assets, configs de build (Gradle/Xcode) e locks — `README.md` · `README`

### mobile-next/mobilewright-mcp — descartar

- Código: 4 arquivos, 0 KB; linguagens: js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença Apache-2.0 presente, mas não há código avaliado sob ela — `LICENSE` · `LICENSE`
✗ Árvore tem só 4 arquivos, sem nenhum subdiretório ou módulo real — `package.json` · `package.json`
✗ Único arquivo de código é um index.js, mas o resumo não traz nenhum trecho ('nenhum arquivo de código encontrado') — `index.js` · `index.js`
✗ Sem testes, sem crate Rust, sem servidor MCP implementado visível na árvore — `index.js` · `index.js`
✗ Só existe workflow de publicação, sem CI de testes — `.github/workflows/publish.yml` · `publish.yml`

### mobile-next/playground — descartar

- Código: 105 arquivos, 22 KB; linguagens: swift 14 arq., kt 13 arq., java 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Tela de formulário SwiftUI com controles de UI marcados com accessibilityIdentifier para automação de teste — `ios/playground/BasicUIScreen.swift` · `BasicUIScreen`
✓ Tela de rede que dispara requisições HTTP por URLSession.shared, sessão custom e Alamofire só para exibir o resultado na UI — `ios/playground/NetworkScreen.swift` · `NetworkScreen`
✓ Provedor de GPS com CLLocationManager exibindo coordenadas — `ios/playground/LocationScreen.swift` · `LocationProvider`
✓ Linha de arrastar e soltar com DragGesture apenas como cenário de teste de UI — `ios/playground/DragAndDropRow.swift` · `DragAndDropRow`
✓ Tela que lista argumentos e variáveis de ambiente do processo para leitura pela árvore de acessibilidade — `ios/playground/LaunchInfoScreen.swift` · `LaunchInfoScreen`
✓ Navegador com rotas para telas de exemplo (WebView, permissões, preferências) sem lógica de produto — `ios/playground/ContentView.swift` · `ContentView`
✓ Atividade Android equivalente de UI básica, parte do mesmo app playground — `android/app/src/main/java/com/mobilenext/playground/BasicUIActivity.kt` · `BasicUIActivity`

### mobile-next/react-device-view — descartar

- Código: 59 arquivos, 40 KB; linguagens: ts 22 arq., tsx 11 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente JSON-RPC com reconexão para falar com um backend de dispositivos (mobiledeck), exportado como uso avançado — `src/rpc/JsonRpcClient.ts` · `JsonRpcClient`
✓ Cliente de dispositivo com métodos como screenCaptureStart sobre o RPC, com variante no-op — `src/rpc/DeviceClient.ts` · `DeviceClient`
✓ Três classes de streaming de vídeo do aparelho: WebRTC, AVC (H.264) e MJPEG — `src/streams/WebRtcStream.ts` · `WebRtcStream`
✓ Componente principal que conecta ao servidor, recebe frames (MJPEG/AVC/WebRTC), desenha em canvas e manda toques/gestos — `src/DeviceView.tsx` · `DeviceView`
✓ Skins de aparelho (Pixel 9, iOS/Android nine-patch) desenhadas como moldura data-URI ao redor do stream — `src/DeviceSkins.ts` · `getDeviceSkinForDevice`
✓ Tela de boot falsa com barra de progresso temporizada por plataforma até o primeiro frame real chegar — `src/BootScreen.tsx` · `BootScreen`
✓ Barra lateral de controles do dispositivo (screenshot, home, volume, power, instalar app) — `src/DeviceControls.tsx` · `DeviceControls`
✓ Hook de interação que converte tap/gesto/teclado em chamadas ao cliente do dispositivo — `src/hooks/useDeviceInteraction.ts` · `useDeviceInteraction`

### mobile-next/worldtourdemoapp — descartar

- Código: 21 arquivos, 10 KB; linguagens: swift 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Tela inicial é apenas Navegação para duas telas demo (culinária e loja) com imagem de fundo estática — `WorldTour/ContentView.swift` · `ContentView`
✓ Lista de cidades e pratos totalmente hardcoded, sem rede, dados ou lógica de negócio — `WorldTour/ContentView.swift` · `CitiesListView`
✓ Carrinho de compras com itens fixados em código e Checkout sem ação (comentário vazio) — `WorldTour/ContentView.swift` · `ShoppingCartView`
✓ Modelo de item do carrinho é struct de dados trivial, sem persistência ou serviço — `WorldTour/ContentView.swift` · `CartItem`
✓ Linha de carrinho é só UI de +/- quantidade e remoção — `WorldTour/ContentView.swift` · `CartItemRow`
✓ Ponto de entrada padrão do app SwiftUI, sem qualquer inicialização de serviço, daemon ou agente — `WorldTour/WorldTourDemoApp.swift` · `WorldTourDemoApp`

### supabase/auth — descartar

- Código: 560 arquivos, 13 KB; linguagens: go 228 arq., sh 5 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F16 (identidade e isolamento por tenant: 16.2, 16.5, 16.8) já cobre o domínio de identidade/auditoria que este código address; nada do mecanismo Go de auth SaaS é reaproveitável

✓ Servidor HTTP sobre chi com handler que retorna erro tipado e middleware de contexto — `internal/api/router.go` · `apiHandler`
✓ Implementação de servidor OAuth 2.1 com serviço de tokens próprio — `internal/api/oauthserver/server.go` · `Server`
✓ Servidor SCIM 2.0 (RFC 7643) com endpoints de schemas e resource types — `internal/api/scim/server.go` · `ServiceProviderConfig`
✓ Migrações embutidas no binário aplicadas via pop (GoBuffalo) com tabela schema_migrations — `cmd/migrate_cmd.go` · `EmbeddedMigrations`
✓ CLI de administração para criar/remover usuários com papéis e audience JWT — `cmd/admin_cmd.go` · `adminCreateUser`
✓ Encerramento gracioso com sinais e timeout de limpeza para profiler/métricas/traces — `main.go` · `WaitForCleanup`
✓ Filtro de vulnerabilidades no CI que ignora CVEs sem correção upstream com justificativa — `hack/vulncheck-filter/main.go` · `run`

### supabase/auth-helpers — descartar

- Código: 218 arquivos, 10 KB; linguagens: ts 40 arq., js 2 arq., tsx 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote nextjs exporta fábricas de cliente Supabase por contexto de renderização (páginas, servidor, middleware) — `packages/nextjs/src/index.ts` · `createPagesBrowserClient`
✓ Pacote shared reexporta utilidades de cookie para sessão Supabase — `packages/shared/src/index.ts` · `parseSupabaseCookie`
✓ Pacote shared também exporta adaptador de storage baseado em cookie e criação de cliente — `packages/shared/src/index.ts` · `cookieAuthStorageAdapter`
✓ Projeto usa tsup para empacotar o pacote nextjs em cjs com dts — `packages/nextjs/tsup.config.ts` · `tsup`
✓ Presets de ESLint compartilhados entre os pacotes do monorepo — `packages/config/eslint-preset.js` · `module.exports`
✓ Pacote ssr publicado como @supabase/ssr versão 0.1.0, dependente de @supabase/supabase-js — `packages/ssr/tsup.config.bundled_i6zwd190p1m.mjs` · `package_default`
✓ Configuração tsup do pacote shared aponta entryPoints para src/index.ts em formato cjs e esm — `packages/shared/tsup.config.ts` · `tsup`

### supabase/dbdev — descartar

- Código: 222 arquivos, 30 KB; linguagens: tsx 60 arq., ts 32 arq., rs 14 arq., mjs 2 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o plano cobre skills/plugins em 37.12, 32.9 e 35.4, mas como artefatos locais assinados, não como registro SQL de extensões Postgres)

✓ CLI Rust com subcomandos install/add/uninstall/publish/login/list para gerenciar pacotes SQL em bancos Postgres — `cli/src/main.rs` · `Commands`
✓ Cliente HTTP de registro que publica pacote e versões via RPC do Supabase (publish_package, publish_package_version) — `cli/src/client.rs` · `publish_package_version`
✓ Troca de access token por JWT de vida curta antes de publicar — `cli/src/client.rs` · `redeem_access_token`
✓ Consulta de pacote e versões (SQL incluído) no registro via PostgREST — `cli/src/client.rs` · `get_package_versions`
✓ Instalação remota de pacote nem está implementada: retorna erro 'not yet supported' quando a fonte é Package — `cli/src/main.rs` · `RegistrySource`
✓ Geração de migração SQL que instala um pacote no banco — `cli/src/main.rs` · `payload_from_package`
✓ Tipos de requisição de publicação com semver, requires e default_version — `cli/src/client.rs` · `PublishPackageRequest`

### supabase/edge-runtime — descartar

- Código: 1869 arquivos, 42 KB; linguagens: ts 334 arq., rs 205 arq., js 58 arq., mjs 49 arq., sh 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor HTTP em Rust com TLS opcional, tokens de terminação e encerramento gracioso, encaminhando requisições a workers Deno via canal mpsc — `crates/base/src/server.rs` · `TerminationTokens`
✓ Permissões de runtime com padrões configuráveis, no estilo Deno, para o worker de usuário — `crates/base/src/runtime/permissions.rs` · `get_default_permissions`
✓ Pacoteamento de módulos TS/JS em um bundle eszip a partir do grafo de módulos Deno, com transpile e emit — `crates/deno_facade/graph.rs` · `create_eszip_from_graph_raw`
✓ Extração de um eszip (arquivo binário com fontes) para pasta no disco, com migração entre versões v1/v2 — `crates/deno_facade/lib.rs` · `extract_from_file`
✓ Sistema de arquivos virtual (VFS) com camadas prefix/s3/static/tmp sobre o resolvedor npm do Deno — `crates/fs/lib.rs` · `VfsOpts`
✓ Medição de tempo de CPU por thread e escopo bloqueante que acumula CPU usada fora do V8, para limites de execução — `crates/base_rt/src/lib.rs` · `BlockingScopeCPUUsage`
✓ Coleta de estatísticas de heap V8 do worker (tamanho, memória externa, pico) para checagem de limite de memória — `crates/base_mem_check/src/lib.rs` · `WorkerHeapStatistics`
✗ Pool de workers com duas estratégias de supervisor (por requisição e por worker) para isolar código de usuário em runtimes V8 separados — `crates/base/src/worker/supervisor/strategy_per_request.rs` · `strategy_per_request`

### supabase/etl — descartar

- Código: 652 arquivos, 16 KB; linguagens: rs 341 arq., tsx 15 arq., ts 11 arq., sh 6 arq., py 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Serviço replicador que roda pipelines de replicação lógica do Postgres com estado Initializing/Running/Stopping e desligamento gracioso — `crates/etl-replicator/src/core.rs` · `start_replicator_with_config`
✓ Destinos de data warehouse atrás de feature flags (bigquery, clickhouse, ducklake, snowflake) — `crates/etl-destinations/src/lib.rs` · `recovery`
✓ Primitivas Postgres reutilizáveis: acesso à fonte, nomeação de replication slots, store de metadados e TLS via rustls com compile_error se nenhuma feature de TLS for habilitada — `crates/etl-postgres/src/lib.rs` · `slots`
✓ Coordenação de manutenção externa com store em Postgres e Kubernetes, pausas e histórico de operações — `crates/etl-maintenance/src/lib.rs` · `PostgresExternalMaintenanceStore`
✓ Servidor de health probes axum com rotas /livez e /readyz para Kubernetes — `crates/etl-replicator/src/core.rs` · `spawn_health_server`
✓ Configuração via YAML/ambiente com tipos compartilhados de pipeline, destino e segredos — `crates/etl-config/src/lib.rs` · `load_config`
✓ Telemetria própria com listener, métricas e tracing estruturado para o serviço de ETL — `crates/etl-telemetry/src/lib.rs` · `listener`
✓ Streaming dedicado ao Snowflake com batch, canal e offset token para CDC de alta vazão — `crates/etl-destinations/src/snowflake/streaming/mod.rs` · `offset_token`

### supabase/headless-vector-search — descartar

- Código: 11 arquivos, 6 KB; linguagens: ts 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (22.1–22.3, 22.7) e 34.7 já cobrem embeddings, busca híbrida e citações com stack local; o repositório é dependente de Supabase/OpenAI e em TypeScript/Deno, não Rust

✓ Função HTTP que recebe ?query=, modera o conteúdo via OpenAI e gera embedding com text-embedding-ada-002 — `supabase/functions/vector-search/index.ts` · `createEmbedding`
✓ Busca vetorial real feita no banco via RPC com threshold, contagem e tamanho mínimo de conteúdo — `supabase/functions/vector-search/index.ts` · `match_page_sections`
✓ Montagem de contexto com teto de 1500 tokens contados pelo GPT3Tokenizer antes do prompt — `supabase/functions/vector-search/index.ts` · `GPT3Tokenizer`
✓ Prompt estilo RAG que responde só com o contexto e admite não saber — `supabase/functions/vector-search/index.ts` · `codeBlock`
✓ Proxy do streaming SSE da OpenAI direto na resposta HTTP — `supabase/functions/vector-search/index.ts` · `serve`
✓ Erros tipados para usuário e aplicação com respostas JSON de status 400/500 — `supabase/functions/_utils/errors.ts` · `ApplicationError`
✓ Assert de variável de ambiente obrigatória em runtime Deno — `supabase/functions/_utils/env.ts` · `ensureGetEnv`
✓ Cliente Supabase com service role apontando para o schema docs — `supabase/functions/vector-search/index.ts` · `createClient`

### supabase/iceberg-js — descartar

- Código: 72 arquivos, 49 KB; linguagens: ts 16 arq., mjs 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente REST do Apache Iceberg com operações de namespaces e tabelas, resolvida de forma lazy via GET /v1/config — `src/catalog/IcebergRestCatalog.ts` · `IcebergRestCatalog`
✓ Codificação de namespace multipart do spec com separador %1F e encode por parte — `src/catalog/namespaces.ts` · `namespaceToPath`
✓ Commit de tabelas com requisitos e updates alinhados ao spec OpenAPI — `src/catalog/tables.ts` · `commitTable`
✓ Uniões discriminadas de TableUpdate e TableRequirement do spec Iceberg — `src/catalog/types.ts` · `TableUpdate`
✓ Erros tipados incluindo detecção exata de CommitStateUnknownException — `src/errors/IcebergError.ts` · `IcebergError`
✓ Camada HTTP com bearer/header/custom auth e tratamento de 304 — `src/http/createFetchClient.ts` · `createFetchClient`
✓ Pin da versão do spec OpenAPI do apache/iceberg usado nos testes de conformidade — `src/spec-version.ts` · `ICEBERG_REST_SPEC_TAG`

### supabase/index_advisor — descartar

- Código: 40 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: The PostgreSQL License  (modelo: The PostgreSQL License)
- Serve ao zylos: nada
- Já no plano: não

✓ O núcleo é uma função SQL embutida em script de migração de extensão, sem código Rust ou compilável para o ecossistema do zylos — `index_advisor--0.1.0.sql` · `index_advisor`
✓ CI apenas roda pre-commit e testes SQL do PostgreSQL, sem build de biblioteca consumível — `.github/workflows/test.yml` · `test`
✗ É uma extensão PostgreSQL (não Rust): a árvore só tem scripts de migração SQL e arquivo de controle de extensão; nenhum trecho de código fonte foi encontrado na análise — `index_advisor.control` · `index_advisor`
✗ Testes regressivos do PostgreSQL via pgtap-style: arquivos .sql com .out esperado, não testes em Rust — `test/sql/integration.sql` · `integration`
✗ O recurso central (recomendar índices) depende do HypoPG carregado no servidor de banco, domínio de DBA, não de agente de IA — `test/sql/hypopg_reset_qualified.sql` · `hypopg_reset_qualified`
✗ Licença é PostgreSQL License, permissiva, mas irrelevante pois não há componente reaproveitável em Rust — `LICENSE` · `LICENSE`

### supabase/libcluster_postgres — descartar

- Código: 24 arquivos, 5 KB; linguagens: exs 2 arq., ex 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada: é uma biblioteca Elixir para formar clusters de nós BEAM via Postgres NOTIFY, mecanismo alheio ao gateway/daemon Rust do zylos.
- Já no plano: não

✓ Implementa uma estratégia libcluster que usa Postgres LISTEN/NOTIFY para descobrir a topologia do cluster, conectando nós que se anunciam por heartbeat — `lib/strategy.ex` · `LibclusterPostgres.Strategy`
✓ Roda como GenServer que abre conexão Postgrex e uma conexão de notificações, escutando um canal configurável — `lib/strategy.ex` · `handle_continue`
✓ Envia heartbeat periódico com NOTIFY contendo o nome do nó, com intervalo padrão de 5.000 ms — `lib/strategy.ex` · `heartbeat`
✓ Ao receber notificação de outro nó, conecta via Cluster.Strategy.connect_nodes — `lib/strategy.ex` · `handle_info`
✓ Nome do canal padrão deriva do cookie do nó, com caracteres não alfanuméricos substituídos por underscore — `lib/strategy.ex` · `clean_cookie`
✓ Depende do ecossistema Elixir (libcluster ~> 3.3 e postgrex), não é código Rust nem expõe serviço reutilizável — `mix.exs` · `deps`
✗ Tem teste real da estratégia, não é só documentação — `test/strategy_test.exs` · `strategy_test`

### supabase/pg_crdt — descartar

- Código: 78 arquivos, 11 KB; linguagens: c 39 arq., h 7 arq., py 2 arq., sh 1 arq.; licença detectada: LICENSE.md: The PostgreSQL License  (modelo: The PostgreSQL License (LICENSE.md))
- Serve ao zylos: Nada diretamente: é C para Postgres, não Rust, e o zylos usa SQLite. O conceito de sincronização CRDT não está no plano e, mesmo se estivesse, haveria opções Rust (automerge-rs, yrs) mais adequadas.
- Já no plano: não

✓ Extensão Postgres que embute a biblioteca C do Automerge (CRDT) e expõe seus valores como tipos SQL com tratamentos de erro próprios — `src/automerge/automerge.c` · `_abort_cb`
✓ Objeto de mudança do Automerge implementado como Expanded Object Header do Postgres, com achatamento para armazenamento em disco — `src/automerge/autochange/autochange.c` · `new_expanded_autochange`
✓ Serialização plana do CRDT com cabeçalho varlena de 32 bits para limite de 1 GB — `src/automerge/autochange/autochange.h` · `autochange_FlatAutochange`
✓ Funções SQL que extraem ator e hash de uma mudança CRDT — `src/automerge/autochange/autochange_get_change_hash.c` · `autochange_get_change_hash`
✓ Documento Automerge tipado (put/splice de texto, contadores, marcas) exposto ao Postgres — `src/automerge/autodoc/autodoc_put_text.c` · `autodoc_put_text`
✓ Conversão bidirecional entre JSONB do Postgres e documento Automerge — `src/automerge/autodoc/autodoc_to_jsonb.c` · `autodoc_to_jsonb`
✓ Interface SQL da extensão (tipos e funções automerge--0.0.1) — `src/automerge/automerge--0.0.1.sql` · `automerge`

### supabase/pg_graphql — descartar

- Código: 319 arquivos, 306 KB; linguagens: rs 12 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ É uma extensão PostgreSQL em Rust via pgrx, com função SQL `_internal_resolve` que recebe query GraphQL e devolve JSONB resolvido — `src/lib.rs` · `resolve`
✓ Transpila seleções GraphQL em SQL, cobrindo inserções com validação de argumentos por tipo — `src/builder.rs` · `InsertBuilder`
✓ Implementa o esquema de introspecção GraphQL completo (__Type, __Field, __Directive) refletindo tabelas/colunas do banco — `src/graphql.rs` · `__Schema`
✓ Distingue valor ausente de null com um tipo próprio espelhando serde_json::Value — `src/gson.rs` · `Value`
✓ Faz merge de campos duplicados de queries respeitando argumentos idênticos — `src/merge.rs` · `merge`
✓ Erro central tipado com thiserror substituindo strings — `src/error.rs` · `GraphQLError`
✓ Nomes de campos/argumentos GraphQL centralizados em constantes — `src/constants.rs` · `args`

### supabase/pg_jsonschema — descartar

- Código: 29 arquivos, 43 KB; linguagens: rs 6 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de cache de validadores JSON Schema compilados (canônico + LRU + cache por callsite) poderia inspirar validação de argumentos de ferramentas/gateway, mas o código é inseparável do pgrx/PostgreSQL e o zylos já pode usar o crate `jsonschema` diretamente.
- Já no plano: não

✓ Define funções SQL imutáveis e parallel-safe que validam instâncias json/jsonb contra um JSON Schema, retornando bool ou lista de erros — `src/lib.rs` · `jsonb_matches_schema`
✓ Cria um tipo Postgres `jsonschema` que canonicaliza o esquema, compila via crate jsonschema e registra casts de json/jsonb para ele — `src/compiled/mod.rs` · `JsonSchema`
✓ Implementa cache L1 por callsite em `fn_extra` com callback de MemoryContext para liberar o validador compilado — `src/compiled/callsite.rs` · `fn_extra_get_or_compile`
✓ Usa cache L2 thread-local LRU (capacidade 128) mapeando esquema canônico para Arc de validador, explorando o backend PostgreSQL mono-threaded — `src/compiled/cache.rs` · `get_or_insert`
✓ Lê jsonb detoastado como bytes brutos sem desserializar, evitando cópia na validação — `src/raw.rs` · `RawJsonb`
✓ Argumento de esquema mantém o Datum original e compara bytes armazenados (ponteiro TOAST) antes de decodificar, para cache por igualdade de bytes — `src/compiled/arg.rs` · `SchemaArg`
✓ Testes pg verificam reutilização do validador compilado entre chamadas e troca de esquema no mesmo callsite — `src/lib.rs` · `test_callsite_cache_refresh_on_schema_change`
✓ Shell scripts de release verificam consistência de versão entre Cargo.toml e META.json — `scripts/check-version.sh` · `HAS_MISMATCH`

### supabase/pg_net — descartar

- Código: 92 arquivos, 37 KB; linguagens: h 6 arq., c 5 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (28.7 http.requisitar e 34.12 gatilhos/webhook já cobrem o papel dele dentro do zylos)

✓ Consome uma fila de pedidos HTTP em tabela do Postgres via DELETE...RETURNING com planos SPI preparados e salvos — `src/core.c` · `consume_request_queue`
✓ Monta handles libcurl com timeout limitado por GUC (DEFAULT_MAX_TIMEOUT_MS 600000) e rejeita métodos fora de GET/POST/DELETE — `src/core.c` · `init_curl_handle`
✓ Rejeita cabeçalhos com CRLF para impedir injeção de header, sem vazar o valor no erro — `src/core.c` · `crlf_header_rejection`
✓ Worker em segundo plano com estado em memória compartilhada (átomos, latch, condition variable) para comunicação entre backends — `src/core.h` · `WorkerState`
✓ Loop de eventos próprio com epoll no Linux e kqueue no macOS/BSD, incluindo timerfd para os prazos do curl multi — `src/event.c` · `wait_event`
✓ Mensagem de timeout detalhada decompondo DNS, handshake TCP/SSL e tempo HTTP a partir dos timers do curl — `src/errors.c` · `detailed_timeout_strerror`
✓ Grava as respostas (status, conteúdo, headers em JSONB, erro) na tabela net._http_response e expira por TTL — `src/core.c` · `delete_expired_responses`
✗ Testes Python de ponta a ponta cobrindo CRLF, TTL, privilégios e callbacks de transação — `test/test_http_header_crlf.py` · `test_http_header_crlf.py`

### supabase/pg_netstat — descartar

- Código: 11 arquivos, 16 KB; linguagens: rs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Extensão Postgres escrita em Rust com pgx que registra background worker do PostgreSQL no _PG_init — `src/lib.rs` · `bg_worker_main`
✓ Captura pacotes de rede com libpcap filtrando TCP por porta e direção (dst/src) — `src/lib.rs` · `create_capture`
✓ Armazena estatísticas em memória compartilhada do Postgres protegida por PgLwLock — `src/lib.rs` · `Stats`
✓ Agrega pacotes/bytes por intervalo em slots circulares de até 60 posições por dispositivo (máx. 4 dispositivos) — `src/lib.rs` · `Slot`
✓ Expõe função SQL tabela netstat() com velocidades calculadas (pacotes e bytes por segundo) — `src/lib.rs` · `netstat`
✓ Configuração via GUCs do Postgres (devices, interval, capture_loopback, parâmetros pcap) — `src/lib.rs` · `ConfigLoader`
✓ Ring buffer em memória compartilhada com escrita circular e created_at — `src/lib.rs` · `write`
✓ Usa estruturas heapless (sem alocação) para dispositivos e slots — `src/lib.rs` · `HLVec`

### supabase/pg-toolbelt — descartar

- Código: 2391 arquivos, 41 KB; linguagens: ts 179 arq., mjs 1 arq., js 1 arq., sh 1 arq.; licença detectada: LICENSE: PostgreSQL License  (modelo: PostgreSQL License)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote pg-delta expõe API pública de extração, planejamento e aplicação de mudanças de esquema Postgres (extract/plan/apply/prove) — `packages/pg-delta/src/index.ts` · `plan`
✓ Motor de diff entre catálogos com base de fatos e arestas de dependência — `packages/pg-delta/src/core/index.ts` · `buildFactBase`
✓ CLI pgdelta com comandos plan, apply, render, prove, schema export/apply/lint — `packages/pg-delta/src/cli/main.ts` · `cmdPlan`
✓ Ordenação topológica de SQL por análise estática (pg-topo) — `packages/pg-topo/src/index.ts` · `analyzeAndSort`
✓ Portão de benchmark A/B em CI contra Postgres real com workers alternados — `packages/pg-delta/scripts/bench/run.ts` · `startWorkers`
✓ Plugin de cobertura de testes para Bun/Istanbul — `packages/bun-istanbul-coverage/src/index.ts` · `setupCoverage`
✓ Perfis de integração específicos de extensões Supabase (pg_cron, pgmq, pg_partman, vault) — `packages/pg-delta/src/integrations/index.ts` · `supabaseProfile`

### supabase/postgres — descartar

- Código: 981 arquivos, 38 KB; linguagens: sh 52 arq., go 31 arq., py 5 arq.; licença detectada: LICENSE: The PostgreSQL License  (modelo: The PostgreSQL License)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Go que compara o tempo de inicialização de contêineres PostgreSQL usando eBPF e parsing de log, com subcomandos profile e compare — `nix/packages/pg-startup-profiler/cmd/pg-startup-profiler/main.go` · `rootCmd`
✓ Scanner de sistema em Go que gera e valida especificações de baseline (genspec, validate, split) para detectar desvio de configuração — `nix/packages/supascan/cmd/supascan/main.go` · `rootCmd`
✓ Script de limpeza de recursos AWS órfãos (instâncias Packer/testinfra, volumes, grupos de segurança, snapshots) com dry-run padrão — `ci/cleanup-ami-build-resources.sh` · `terminate`
✓ Script que gera payload Slack com tabela de resumo de limpeza por região via jq — `ci/build-slack-payload.sh` · `region_row`
✓ Script que compara dependências de extensões PostgreSQL entre base e PR construindo as variantes psql_15, psql_17 e psql_orioledb-17 com Nix — `ci/extensions-diff.sh` · `compare_versions`
✓ Script que analisa mudanças de fechamento de dependências e tamanho do closure por variante PostgreSQL entre base e PR — `ci/postgresql-diff.sh` · `analyze_variant_deps`
✓ Script que descobre execuções Packer/testinfra mais antigas que 48 horas por tags AWS e as agrupa por ID de execução — `ci/cleanup-stale-ami-build-resources.sh` · `ids`

### supabase/postgres-meta — descartar

- Código: 165 arquivos, 21 KB; linguagens: ts 79 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe agregadora que expõe query SQL e submódulos de metadados (colunas, roles, policies, triggers etc.) — `src/lib/PostgresMeta.ts` · `PostgresMeta`
✓ API REST Fastify com rotas por domínio do Postgres e hook que decripta string de conexão do cabeçalho x-connection-encrypted com AES — `src/server/routes/index.ts` · `addHook`
✓ Parser/deparser/formatador de SQL usando pgsql-parser e prettier-plugin-sql — `src/lib/Parser.ts` · `Parse`
✓ Geração de tipos a partir dos metadados do banco, com load shedding 503 quando a fila de formatação enche — `src/server/routes/generators/index.ts` · `generateTypes`
✓ Grant/revoke de privilégios de coluna gerando blocos PL/pgSQL dinâmicos com pg-format — `src/lib/PostgresMetaColumnPrivileges.ts` · `grant`
✓ Servidor com app admin separada, shutdown gracioso via close-with-grace e destruição do pool de workers de formatação — `src/server/server.ts` · `closeWithGrace`
✓ App Fastify com Swagger/OpenAPI, métricas de requisição, Sentry e rota /health — `src/server/app.ts` · `build`
✗ Testes de integração contra Postgres real via docker-compose com certos SSL — `test/db/docker-compose.yml` · `docker-compose.yml`

### supabase/realtime — descartar

- Código: 1037 arquivos, 63 KB; linguagens: ex 336 arq., exs 67 arq., sh 12 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Roteador HTTP com pipelines autenticados por JWT e blocklist de tokens, além de rotas de administração de tenants (reload, shutdown, health) — `lib/realtime_web/router.ex` · `check_auth`
✓ Pool de roteadores GenServer que mantém a ordem das mensagens por tópico usando particionamento por phash2 do tópico — `lib/realtime/messages/router.ex` · `start_pool`
✓ Página de status pública do cluster que agrega latência entre nós por região, com regra de maioria em vez de pior caso e detecção de nós obsoletos — `lib/realtime_web/live/status_live/index.ex` · `node_status`
✓ Inspector LiveView que conecta a um canal, envia mensagens e faz track de presence, exibindo estado de transporte/canal/postgres — `lib/realtime_web/live/inspector_live/index.ex` · `health_idle`
✓ Configuração extensa por variáveis de ambiente com cotas por tenant (eventos/s, joins/s, bytes/s, canais por cliente) e parâmetros de gen_rpc — `config/runtime.exs` · `tenant_max_events_per_second`
✓ Script de inicialização que gera certificados TLS para distribuição Erlang e sobe migrações antes do serviço — `run.sh` · `generate_certs`
✓ Módulo de extensões que lê configurações de banco por tipo a partir do environment da aplicação — `lib/extensions/extensions.ex` · `db_settings`

### supabase/server — descartar

- Código: 186 arquivos, 24 KB; linguagens: ts 78 arq., mjs 3 arq., js 2 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é TypeScript para o runtime Deno/Edge do Supabase, não componente Rust reutilizável. No máximo referência conceitual de RFC 9728 para proteger um servidor MCP, que o índice já prevê no F27A (27.1–27.6).
- Já no plano: F27 (27.1–27.7 servidor MCP completo) e F16 (16.1–16.8 identidade por tenant/JWT); gateway HTTP já coberto pela F18

✓ Wrapper `withSupabase` que verifica credenciais (JWT de usuário, chave publishable, chave secret) e injeta um cliente Supabase no contexto antes de rodar o handler — `src/index.ts` · `withSupabase`
✓ Middleware OAuth 2.1 Protected Resource (RFC 9728) que responde metadata de recurso protegido e `WWW-Authenticate`, pensado para servir APIs/MCP em Supabase Edge Functions — `src/oauth-protected-resource/with-oauth-protected-resource.ts` · `withOAuthProtectedResource`
✓ Detecção de runtime de Edge Functions via variáveis de ambiente `SUPABASE_FUNCTION_SLUG`/`SB_EXECUTION_ID` ou runtime Deno — `src/oauth-protected-resource/runtime.ts` · `isEdgeFunctions`
✓ Verificação de JWT Bearer contra JWKS (inline ou URL remota) com validação de `aud` e `iss`, rejeitando token inválido com 401 e não rejeitando requisição sem token — `src/middleware/claims/index.ts` · `withClaims`
✓ Middleware que cria sob demanda (lazy, memoizado por requisição) um cliente admin autenticado com chave secret que ignora Row-Level Security — `src/middleware/admin-client/index.ts` · `withSupabaseAdminClient`
✓ Middleware de cliente Postgres direto com pool compartilhado e query por template literal, bypass explícito de RLS — `src/middleware/postgres-admin/index.ts` · `withPostgresAdminClient`
✓ Cliente Supabase escopado à identidade do chamador (token Bearer anexado só quando verificado em modo `user`) para políticas de RLS aplicarem — `src/middleware/client/index.ts` · `withSupabaseClient`

### supabase/setup-cli — descartar

- Código: 26 arquivos, 42 KB; linguagens: ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Resolve a versão do pacote npm `supabase` lendo lockfiles bun/pnpm/npm do workspace com extração de versão e integrity — `src/main.ts` · `resolvePackage`
✓ Valida a integridade do pacote comparando o integrity do lockfile com o do registro npm — `src/main.ts` · `verifyPackageIntegrity`
✓ Escolhe manifest npm como o instalador oficial: latest se corresponder, senão a maior versão não deprecada — `src/main.ts` · `pickManifest`
✓ Baixa binário do CLI dos GitHub Releases com mapeamento de plataforma/arquitetura e suporte a musl — `src/main.ts` · `RELEASE_PLATFORMS`
✓ Sweep de PRs do Dependabot: aprova e enfileira auto-merge só para atualizações patch/minor — `.github/scripts/bot-pr-auto-merge.ts` · `sweepBotPrs`
✓ Classifica a proveniência do branch: qualquer push de ator que não o bot marca o PR como tainted e revoga a aprovação — `.github/scripts/bot-pr-auto-merge.ts` · `assessProvenance`
✓ Revoga aprovação e auto-merge quando o PR está em hold (label, draft ou aprovação dispensada) — `.github/scripts/bot-pr-auto-merge.ts` · `ApprovalGuardViolation`

### supabase/splinter — descartar

- Código: 150 arquivos, 10 KB; linguagens: py 3 arq.; licença detectada: LICENSE: The PostgreSQL License  (modelo: The PostgreSQL License)
- Serve ao zylos: nada
- Já no plano: não

✓ Cada lint é uma view SQL do PostgreSQL nomeada lint."NNNN_nome", validada por script que confere registro, teste, doc e nav — `bin/check_lints.py` · `check`
✓ Script que concatena os lints em um único splinter.sql unindo as queries com union all — `bin/compile.py` · `compile_sql`
✓ Gera splinter.json, manifesto versionado (CalVer) com nome, categorias e query de cada lint extraídos por regex do SQL — `bin/compile_json.py` · `build_manifest`
✓ 32 lints de saúde/segurança de banco Postgres (RLS desabilitada, chaves estrangeiras sem índice, colunas sensíveis expostas, security definer) — `lints/0001_unindexed_foreign_keys.sql` · `lint."0001_unindexed_foreign_keys"`
✓ Header de setup injeta buckets públicos do storage em variável de configuração antes dos lints — `bin/compile.py` · `HEADER`
✗ Testes pg_regress com fixtures e saídas esperadas para cada lint — `test/sql/queries_are_unionable.sql` · `queries_are_unionable`
✗ Hooks de pre-commit e release via GitHub Actions publicam splinter.json como artefato — `.github/workflows/release.yml` · `release.yml`

### supabase/ssr — descartar

- Código: 50 arquivos, 48 KB; linguagens: ts 15 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um SDK JS de sessão/cookies do Supabase; o zylos é Rust com autenticação própria por tenant (F16), sem uso de Supabase.
- Já no plano: não

✓ Cria cliente Supabase para navegador com sessão persistida em cookies e cache de cliente único — `src/createBrowserClient.ts` · `createBrowserClient`
✓ Cria cliente Supabase para SSR com inicialização de sessão lazy (skipAutoInitialize) e escrita de cookies em eventos de auth — `src/createServerClient.ts` · `createServerClient`
✓ Monta storage a partir das opções de cookies, com caminhos para browser (document.cookie) e servidor (getAll/setAll obrigatórios) — `src/cookies.ts` · `createStorageFromOptions`
✓ Decodifica valor de cookie fatiado com prefixo base64- e trata chunks corrompidos como ausentes — `src/cookies.ts` · `decodeChunkedCookieValue`
✓ Reconhece chaves de verificador PKCE por padrão de nome e índice de fluxos pendentes — `src/cookies.ts` · `isPkceVerifierSlotKey`
✓ Limpa cookies de auth por escopo (domínio/caminho) com Set-Cookie Max-Age=0 para migrações — `src/clearAuthCookiesAtScopes.ts` · `clearAuthCookiesAtScopes`
✓ Tipos públicos de métodos de cookies, incluindo cabeçalhos anti-cache obrigatórios no setAll — `src/types.ts` · `SetAllCookies`
✓ Aviso único por processo quando o pacote consome ainda usa @supabase/auth-helpers-* — `src/warnDeprecatedPackage.ts` · `warnIfUsingDeprecatedAuthHelpersPackage`

### supabase/storage — descartar

- Código: 1007 arquivos, 14 KB; linguagens: ts 473 arq., rs 2 arq., sh 1 arq., js 1 arq., cjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: zylos não precisa de backend de storage de objetos S3/TUS nem de catálogo Iceberg. No máximo referência arquitetural (grupos de shutdown ordenados, multitenancy por tenant-id), mas o plano já cobre equivalentes (F16, 18.7).
- Já no plano: não (domínios vizinhos já cobertos: F16 identidade/isolamento por tenant, 18.7 encerramento limpo, 34.17 upload retomável TUS no gateway)

✓ Servidor Fastify que registra rotas de bucket, objeto, S3, resumable (TUS), render, CDN, health, iceberg e vector com prefixos — `src/app.ts` · `build`
✓ Upload retomável TUS exposto em 'upload/resumable' — `src/http/routes/index.ts` · `tus`
✓ Plugins HTTP de autenticação por JWT e apikey, validação de cabeçalhos, métricas e tracing — `src/http/plugins/index.ts` · `jwt`
✓ Sessão assinada via AWS Signature V4 para o protocolo S3 compatível — `src/http/plugins/signature-v4.ts` · `signature-v4`
✓ Plugin de identidade de tenant por requisição (multi-tenant) — `src/http/plugins/tenant-id.ts` · `tenant-id`
✓ Multitenância com migrações separadas (multitenant/ e tenant/, 100+ arquivos SQL) e notificação de atualização de tenant via PubSub — `src/start/server.ts` · `runMultitenantMigrations`
✓ Encerramento ordenado por grupos de desligamento (HTTP, migrações, fila, dependências) ligado a sinais — `src/start/server.ts` · `bindShutdownSignals`
✓ Pasta Rust isolada com apenas um crate de fila SQS, sem lógica central do serviço — `rust/crates/queue/src/lib.rs` · `queue`

### supabase/supabase — descartar

- Código: 18480 arquivos, 17 KB; linguagens: tsx 3641 arq., ts 2665 arq., vue 57 arq., mjs 38 arq., js 37 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote de tipos gerados a partir de OpenAPI da API de gestão, sem lógica de agentes — `packages/api-types/index.ts` · `paths`
✓ Barrel de módulos comuns (auth, telemetry, feature flags) do app web — `packages/common/index.tsx` · `Providers`
✓ Toolbar de desenvolvimento com stub por ambiente, utilidade de UI interna — `packages/dev-tools/index.ts` · `DevToolbarProvider`
✓ Dados estáticos de planos, regiões e limites de disco da plataforma — `packages/shared-data/index.ts` · `INSTANCE_DISK_LIMITS`
✓ Barrel gigante de componentes de UI React (shadcn, ícones, temas) — `packages/ui/index.tsx` · `ThemeProvider`
✓ Ferramenta Node de geração de ícones a partir de SVGs — `packages/build-icons/src/main.mjs` · `buildIcons`
✓ Sistema de feature flags por usuário da plataforma — `packages/common/enabled-features/index.ts` · `isFeatureEnabled`
✗ Grande volume de skills/agent docs para Claude/Codex (Markdown e scripts), não código executável de agente — `.agents/skills/ask-the-docs/reference/llm-agent-surface.md` · `llm-agent-surface`

### supabase/supabase-action-example — descartar

- Código: 14 arquivos, 11 KB; linguagens: ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo único de código TS contém só tipos gerados do schema do Supabase (tabelas employees, storage buckets/objects), sem lógica — `types.gen.ts` · `Database`
✓ Testes SQL de banco sobre a tabela employees, não testes de software — `supabase/tests/employees.test.sql` · `employees`
✓ Configurações Terraform que apontam projetos Supabase de preview e produção por ambiente — `supabase/remotes/preview.tf` · `preview`
✓ Teste SQL empacotado com pgTAP estilo Supabase, sem teste unitário de lógica — `supabase/tests/employees.test.sql` · `employees`
✗ Migração SQL trivial que cria tabela de funcionários com duas colunas — `supabase/migrations/20220810154537_new_employee.sql` · `new_employee`
✗ Workflow de CI que só roda testes SQL do Supabase, sem código de aplicação — `.github/workflows/ci.yaml` · `ci`

### supabase/supabase-csharp — descartar

- Código: 1909 arquivos, 17 KB; linguagens: cs 1206 arq., sh 18 arq., ts 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente de Funções que invoca edge functions com opções de região e aprovação de teste — `packages/Functions/Functions/Client.cs` · `Client`
✓ Execução de HTTP com regras de retry configuráveis e propagação de contexto W3C — `packages/Core/Core/Http/RetryExecutor.cs` · `RetryExecutor`
✓ Sanitizador de URL para diagnóstico que oculta dados sensíveis em telemetria — `packages/Core/Core/Diagnostics/UrlSanitizer.cs` · `UrlSanitizer`
✓ Ferramenta interna que valida declarações de capacidades do SDK contra o código-fonte real — `packages/CapabilityMatrix/CapabilityMatrix/DeclaredInSource/CapabilityDeclarations.cs` · `CapabilityDeclarations`
✓ Portão de qualidade em shell que compara baselines de avisos de compilação e falha se piorarem — `scripts/quality-gate/fixtures-compare-baselines/run.sh` · `baseline_case`
✓ Função edge de exemplo em Deno que verifica JWT antes de rotear para workers — `supabase/functions/main/index.ts` · `verifyJWT`
✗ Autenticação com fluxos de sign-in, magic link, OTP e SSO serializados em payloads verificados — `packages/Gotrue/Gotrue.Tests/Authentication/Data/SignUpApprovalTests.cs` · `SignUpApprovalTests`

### supabase/supabase-flutter — descartar

- Código: 934 arquivos, 10 KB; linguagens: dart 258 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente PostgREST para Dart com builders de consulta tipados e filtros — `packages/postgrest/lib/src/postgrest_query_builder.dart` · `PostgrestQueryBuilder`
✓ Pacote Dart que junta auth, banco, realtime, funções e storage num cliente único — `packages/supabase/lib/src/supabase_client.dart` · `SupabaseClient`
✓ Cliente de autenticação com admin API, MFA, SSO e passkeys — `packages/supabase_auth/lib/src/auth_client.dart` · `AuthClient`
✓ Biblioteca cliente do REST Catalog do Apache Iceberg em Dart — `packages/iceberg/lib/src/iceberg_rest_catalog.dart` · `IcebergRestCatalog`
✓ Utilitários compartilhados: retry com backoff, PKCE, valores Postgres, redação — `packages/supabase_common/lib/src/backoff.dart` · `backoff`
✓ Inicializador de testes com persistência em memória, HTTP mockado e realtime simulado — `packages/supabase_flutter/lib/testing.dart` · `initializeTestSupabase`
✓ Stream reativa de mudanças do banco filtradas — `packages/supabase/lib/src/supabase_stream_builder.dart` · `SupabaseStreamBuilder`
✓ Integração Flutter com storage de sessão via SharedPreferences e deep links — `packages/supabase_flutter/lib/src/shared_preferences_auth_async_storage.dart` · `SharedPreferencesAuthAsyncStorage`

### supabase/supabase-grafana — descartar

- Código: 25 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de entrada gera o prometheus.yml a partir de um template, substituindo placeholders com sed — `entrypoint.sh` · `__SUPABASE_PROJECT_REF__`
✓ Modo multi-projeto descobre os projetos pela API do Supabase com curl e filtra IDs com jq — `entrypoint.sh` · `https://api.supabase.com/v1/projects`
✓ Extrai a chave service_role de cada projeto via filtro jq e injeta no alvo do Prometheus — `entrypoint.sh` · `__SUPABASE_SERVICE_ROLE_KEY__`
✓ Proteção por senha configurada por variáveis de ambiente do Grafana e reset da senha de admin — `entrypoint.sh` · `GF_SECURITY_ADMIN_PASSWORD`
✓ Subprocessos do container (Grafana e Prometheus) são orquestrados pelo supervisord — `entrypoint.sh` · `supervisord`
✓ Cria diretórios de dados persistentes para Grafana e Prometheus dentro do container — `entrypoint.sh` · `/data/grafana/data`
✓ Sem SUPABASE_ACCESS_TOKEN, exige SUPABASE_PROJECT_REF e SUPABASE_SERVICE_ROLE_KEY e sai com erro se faltarem — `entrypoint.sh` · `SUPABASE_PROJECT_REF`

### supabase/supabase-js — descartar

- Código: 598 arquivos, 11 KB; linguagens: ts 120 arq., js 11 arq., mjs 5 arq., sh 3 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código direto; é TypeScript acoplado ao serviço Supabase. No máximo serve de referência de API para o gateway/cockpit exporem auth e realtime, mas o plano já cobre esses mecanismos com desenho próprio.
- Já no plano: não como dependência; os mecanismos equivalentes (SSE e eventos em 16.9/27.19, tokens em 16.6, cofre em 16.5, storage/vetores em F22) já estão cobertos pelo plano

✓ Cliente Supabase que junta auth, postgrest, realtime, storage e functions num único ponto de entrada com createClient tipado por generics de esquema — `packages/core/supabase-js/src/index.ts` · `createClient`
✓ Cliente de autenticação com suporte a PKCE, WebAuthn/passkeys, carteiras web3 (Ethereum e Solana) e armazenamento de sessão — `packages/core/auth-js/src/GoTrueClient.ts` · `GoTrueClient`
✓ API de administração de auth separada do cliente de usuário — `packages/core/auth-js/src/GoTrueAdminApi.ts` · `GoTrueAdminApi`
✓ Builder de consultas para PostgREST com parser dedicado de select e inferência de tipos de resultado — `packages/core/postgrest-js/src/select-query-parser/parser.ts` · `parser`
✓ Retentativa de fetch com retry para chamadas HTTP do PostgREST — `packages/core/postgrest-js/src/fetchWithRetry.ts` · `fetchWithRetry`
✓ Cliente realtime com canais, presença e filtros de mudanças do Postgres sobre WebSocket abstraído por fábrica — `packages/core/realtime-js/src/RealtimeChannel.ts` · `RealtimeChannel`
✓ Fechaduras de navegador (navigatorLock/processLock) para coordenar acesso concorrente à sessão — `packages/core/auth-js/src/lib/locks.ts` · `navigatorLock`
✓ Cliente de storage com subclientes para vetores (buckets, índices e dados vetoriais) — `packages/core/storage-js/src/index.ts` · `StorageVectorsClient`

### supabase/supabase-kt — descartar

- Código: 800 arquivos, 7 KB; linguagens: kt 627 arq., ts 2 arq., swift 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente de autenticação com gerenciamento de sessão, PKCE e utilitários JWT — `Auth/src/commonMain/kotlin/io/supabase/auth/SessionManager.kt` · `SessionManager`
✓ App Compose Multiplataforma que troca tela de login por conteúdo conforme SessionStatus — `demos/multiplatform-deeplinks/common/src/commonMain/kotlin/io/github/jan/supabase/common/App.kt` · `SessionStatus`
✓ App desktop de deep links que usa trava de instância única (unique4j) e importa sessão do fragmento da URL — `demos/multiplatform-deeplinks/desktop/src/main/kotlin/Main.kt` · `Unique4jImpl`
✓ Cliente Realtime com canais e presença — `Realtime/src/commonMain/kotlin/io/supabase/realtime/RealtimeChannelImpl.kt` · `RealtimeChannelImpl`
✓ Cliente Postgrest com builder de filtros e executor de requisições — `Postgrest/src/commonMain/kotlin/io/supabase/postgrest/query/filter/PostgrestFilterBuilder.kt` · `PostgrestFilterBuilder`
✓ Cliente de Edge Functions com suporte a SSE — `Functions/src/commonMain/kotlin/io/supabase/functions/FunctionServerSentEvent.kt` · `FunctionServerSentEvent`
✓ Demo de chat Compose Multiplataforma (desktop) com Koin e ViewModel — `sample/chat-demo-mpp/desktop/src/jvmMain/kotlin/Main.kt` · `ChatViewModel`
✓ Função de teste de integração em Deno que serve SSE — `integration-test/supabase/functions/sse/index.ts` · `Deno.serve`

### supabase/supabase-py — descartar

- Código: 457 arquivos, 118 KB; linguagens: py 105 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é SDK Python de cliente Supabase, sem mecanismo aplicável ao gateway, agente ou cockpit Rust do zylos. No máximo, a técnica unasync (async gerando sync) é um padrão conhecido, não um código aproveitável.
- Já no plano: não

✓ Cliente de autenticação com fluxos PKCE controlados por flow_id persistido em storage, com teto de 5 fluxos pendentes e validação de flow_id por regex — `src/auth/src/supabase_auth/_pkce.py` · `_PKCEFlow`
✓ Cliente HTTP de auth parametrizado por IO síncrono/assíncrono genérico, com cache de JWKS com TTL de 600s e política de refetch com bloqueio — `src/auth/src/supabase_auth/client.py` · `SupabaseAuthHttpClient`
✓ Admin API de auth com MFA (delete/update/list factor) e administração de clientes OAuth 2.1 (criar, regenerar secret) — `src/auth/src/supabase_auth/admin_api.py` · `SupabaseAuthAdminMFA`
✓ Tratamento de logout com escopos e tolerância a sessão já revogada (403 com USER_NOT_FOUND ou SESSION_NOT_FOUND) — `src/auth/src/supabase_auth/_sign_out.py` · `_is_already_signed_out`
✓ Geração sincrônica de tipos a partir de GeneratorMetadata lido do stdin, com códigos de saída 64/65 — `src/typegen/src/supabase_typegen/__main__.py` · `main`
✓ Cliente realtime com canais, presence e transporte pluggable — `src/realtime/src/realtime/channel.py` · `RealtimeChannel`
✓ Geração da variante síncrona do SDK a partir da assíncrona via unasync com substituições nominais — `src/auth/scripts/run-unasync.py` · `unasync`
✗ Cliente PostgREST com builders de filtro/imutáveis e executor de tabela — `src/postgrest/src/postgrest/request_builder.py` · `SyncRequestBuilder`

### supabase/supabase-swift — descartar

- Código: 1077 arquivos, 43 KB; linguagens: swift 281 arq., sh 22 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote Swift que agrega bibliotecas cliente do Supabase (Auth, Functions, PostgREST, Realtime, Storage, StorageIceberg) para plataformas Apple — `Package.swift` · `PostgrestMacrosPlugin`
✓ Macro de compilação de plugin Swift para o PostgREST, dependendo de swift-syntax — `Package.swift` · `SwiftCompilerPlugin`
✓ Trait opcional de OpenTelemetry condicionada em dependências dos targets — `Package.swift` · `OpenTelemetry`
✓ Binário utilitário de typegen que lê stdin e escreve stdout/stderr e sai com código de resultado — `tools/supabase-typegen/Sources/SupabaseTypegen/main.swift` · `run`
✓ Script de conformidade de SDK que extrai o grafo de símbolos público e confere entradas obsoletas contra sdk-compliance.yaml — `scripts/check-compliance.sh` · `dump-symbol-graph`
✓ Script que transforma trechos Swift do README em funções de teste compiladas — `scripts/check-doc-snippets.sh` · `DocSnippetsTests`
✓ Script de detecção de mudanças que quebram a API comparando com um commit de base — `scripts/check-for-breaking-api-changes.sh` · `diagnose-api-breaking-changes`
✓ Testes de integração dependem de instância Supabase local via `supabase start`, com fixtures e migrations SQL no repositório — `Package.swift` · `IntegrationTests`

### supabase/supautils — descartar

- Código: 156 arquivos, 34 KB; linguagens: c 15 arq., h 15 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Intercepta CREATE/ALTER/DROP/COMMENT ON EXTENSION e decide se roda elevado a superusuário conforme política — `src/extensions.c` · `handle_extension_stmt`
✓ Executa scripts before-create.sql/after-create.sql por extensão com substituição de placeholders e detecção de dependência cíclica — `src/extension_custom_scripts.c` · `run_custom_script`
✓ Protege contra injeção SQL em placeholders de nome/schema/versão de extensão — `src/extension_custom_scripts.c` · `substitute_variables`
✓ Restringe especificação de versão de extensão para não-superusuários (erro ou aviso) — `src/extensions.c` · `restrict_version_specification`
✓ Sanitiza o search_path ao elevar privilégios para impedir execução de código não confiável — `src/extensions.c` · `sanitize_search_path`
✓ Concede permissão de DROP TRIGGER por papel/tabela configurada em JSON — `src/drop_trigger_grants.c` · `is_current_role_granted_table_drop_trigger`
✓ Anula funções de event trigger não seguras fazendo-as virar select version() — `src/event_triggers.c` · `force_noop`
✗ Possui suíte de testes de regressão SQL com saídas esperadas, incluindo testes de escalonamento de privilégio — `test/sql/no_fdw_validator_privilege_escalation.sql` · `no_fdw_validator_privilege_escalation`

### supabase/supavisor — descartar

- Código: 514 arquivos, 80 KB; linguagens: ex 183 arq., exs 43 arq., sh 7 arq., rs 1 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Proxy de protocolo PostgreSQL que decodifica mensagens do backend (autenticação, ready_for_query, copy, etc.) — `lib/supavisor/protocol/server.ex` · `decode_pkt`
✓ Pool de conexões por tenant com modos transaction/session/proxy e despacho para nó remoto do cluster — `lib/supavisor.ex` · `start_dist`
✓ Roteador Phoenix com API autenticada por JWT/HMAC, JWKS e rotas de tenants, pools, clusters e métricas — `lib/supavisor_web/router.ex` · `check_auth`
✓ NIF Rust (via rustler) que usa libpg_query para detectar vazamento de estado de sessão em queries (SET, LISTEN, temp tables, advisory locks) — `native/pgparser/src/lib.rs` · `session_leak`
✓ Circuit breaker com janela deslizante e janitor para proteger os pools — `lib/supavisor/circuit_breaker.ex` · `CircuitBreaker`
✓ Cache de credenciais e segredos de tenant com criptografia (Cloak) e invalidação distribuída — `lib/supavisor.ex` · `del_all_cache`
✓ Limitação de taxa por token externa para autenticação JIT, com janela de uso — `priv/jit/jit_api_service/server.py` · `SimpleHandler`
✗ Autenticação de clientes com múltiplos métodos incl. SCRAM-SHA-256 e JIT — `lib/supavisor/client_handler/auth_methods.ex` · `auth_methods`

### supabase/vault — descartar

- Código: 29 arquivos, 17 KB; linguagens: c 3 arq., h 2 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: 16.5 (cofre por tenant em crates/zylos-vault) e 35.7 já cobrem cofre de chaves e mascaramento de dados sensíveis em Rust; nada aqui agrega

✓ Implementa AEAD determinístico XChaCha20 (S2V + cifra de fluxo) para permitir busca por igualdade em dados cifrados — `src/crypto_aead_det_xchacha20.c` · `crypto_aead_det_xchacha20_encrypt`
✓ Expõe funções SQL de criptografia por id de chave com derivação de subchaves via crypto_kdf (chave raiz + contexto de 8 bytes) — `src/pgsodium.c` · `pgsodium_crypto_aead_det_encrypt_by_id`
✓ Deriva subchaves por (id, contexto) a partir de uma chave secreta global do servidor — `src/pgsodium.h` · `pgsodium_derive_helper`
✓ Carrega a chave raiz na inicialização do Postgres executando um script externo definido pela GUC vault.getkey_script — `src/supabase_vault.c` · `_PG_init`
✓ Aloca buffers de segredo com callback de zeramento de memória ao fim do contexto — `src/pgsodium.h` · `_pgsodium_zalloc_bytea`
✓ Zera a memória do texto claro ao falhar a verificação do MAC na descriptografia — `src/crypto_aead_det_xchacha20.c` · `crypto_aead_det_xchacha20_decrypt_detached`
✓ Gera o dump do SQL da extensão removendo objetos dependentes antes do pg_dump — `scripts/dump_extension.sh` · `supabase_vault`
✗ Testes de regressão SQL com saída esperada versionada — `test/sql/test.sql` · `test`

### supabase/vecs — descartar

- Código: 47 arquivos, 51 KB; linguagens: py 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: F22 (22.1 a 22.4: embeddings ONNX locais, sqlite-vec, busca híbrida BM25, fatiamento por estrutura) já cobre o mesmo papel sem depender de Postgres/pgvector

✓ Cliente conecta ao PostgreSQL e garante o schema e a extensão pgvector via SQL — `src/vecs/client.py` · `Client`
✓ Criação de índices IVFFlat e HNSW com medidas cosine, l2, inner product e l1 — `src/vecs/collection.py` · `IndexMethod`
✓ Pipeline de adapters (passos encadeados) que transformam mídia em vetores antes de upsert/query — `src/vecs/adapter/base.py` · `AdapterStep`
✓ Fatiamento de Markdown por cabeçalho como passo de adapter, com skip durante query — `src/vecs/adapter/markdown.py` · `MarkdownChunker`
✓ Adapter no-op padrão que apenas repassa registros com dimensão fixa — `src/vecs/adapter/noop.py` · `NoOp`
✓ Hierarquia de exceções específicas do domínio vetorial — `src/vecs/exc.py` · `VecsException`
✗ Coleção de vetores com upsert em lote (chunks de 500) usando ON CONFLICT DO UPDATE — `src/vecs/collection.py` · `Collection.upsert`

### supabase/walrus — descartar

- Código: 123 arquivos, 0 KB; linguagens: sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório é uma extensão PostgreSQL distribuída como SQL migração versionada, não um projeto em Rust — `sql/walrus--0.1.sql` · `(nenhum símbolo literal: o resumo diz 'nenhum arquivo de código encontrado', só há a árvore de arquivos)`
✗ A captura de mudanças depende do wal2json, com migração dedicada de suporte à versão 2.4 — `sql/walrus_migration_0001_support_wal2json_2_4.sql` · `wal2json (literal no nome do arquivo; sem trecho para citar função)`
✗ Filtros de assinante por operação (insert/update/delete) são testados de ponta a ponta com expected files — `test/expected/test_update_action_filter.out` · `test_update_action_filter (literal no nome; sem trecho de código)`
✗ Correção de vazamento de papel (role leak) ao aplicar RLS no assinante, com teste de regressão próprio — `test/expected/test_apply_rls_role_leak.out` · `test_apply_rls_role_leak (literal no nome; sem trecho de código)`
✗ Suporte a selecionar colunas por assinante e replicação com replica identity full para registros antigos — `test/sql/test_old_record_replica_identity_full.sql` · `test_old_record_replica_identity_full (literal no nome; sem trecho de código)`
✗ Há um shell script único de código (installcheck) e 1 arquivo sh no total; o resto é SQL, testes e configuração — `bin/installcheck` · `(sem trecho de código para citar símbolo)`

### supabase/wrappers — descartar

- Código: 378 arquivos, 31 KB; linguagens: rs 136 arq., py 7 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Trait central define callbacks de FDW do Postgres (begin_scan, iter_scan, end_scan, begin_modify, insert), não anything de agente ou modelo — `supabase-wrappers/src/lib.rs` · `ForeignDataWrapper`
✓ Macro proc-macro gera handler/validator/meta exportados como funções SQL do Postgres via pgrx — `supabase-wrappers-macros/src/lib.rs` · `wrappers_fdw`
✓ Crate raiz inicializa provedor de crypto do rustls e registra a extensão com pg_module_magic, provando dependência de ser extensão do Postgres — `wrappers/src/lib.rs` · `pg_module_magic`
✓ Interface de células tipadas limitada aos tipos mapeados pelo pgrx (bool, f64, i64, String, Timestamp, JsonB) — `supabase-wrappers/src/lib.rs` · `Cell`
✓ FDW genérico de OpenAPI empacotado como componente WASM com interface WIT própria, servido dentro do Postgres — `wasm-wrappers/fdw/openapi_fdw/src/lib.rs` · `OpenApiFdw`
✓ Testes de integração dependem de servidores mock em Python e docker-compose, não de harness de agente — `wrappers/dockerfiles/airtable/server.py` · `AirtableMockServer`
✓ Módulo de pushdown de quals/sorts/limit para o planner do Postgres, conceito específico de banco relacional — `supabase-wrappers/src/qual.rs` · `Qual`
