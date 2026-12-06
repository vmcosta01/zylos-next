# Catálogo — lote 029

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 6 · descartar 42 · indisponível 2 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [lifecycle-innovations-limited/claude-ops](https://github.com/lifecycle-innovations-limited/claude-ops) | garimpar | Coleção de shell/Python/JS operacional de alto valor engenheirado (webhook HMAC com dedup idempotente, lease de desktop multiplataforma, gateway de failover local, roteador multi-provedor) mas em stack errada (sh/py/mjs, não Rust) e sem mecanismos que o plano já não cubra; vale garimpar padrões, não código. |
| 2 | [linq-team/claude-code-imessage-channel](https://github.com/linq-team/claude-code-imessage-channel) | garimpar | Plugin TypeScript real e funcional (um único arquivo de ~31 KB) que faz ponte bidirecional Claude Code ↔ iMessage via MCP, com controle de acesso por pareamento/allowlist — ideia aproveitável para os canais do zylos, mas dependente da API proprietária do Linq. |
| 3 | [litecore-ai/ddd-coding-skills](https://github.com/litecore-ai/ddd-coding-skills) | garimpar | Código JS real e robusto de controlador determinístico de roadmap (grafo de dependências, gates de verificação, lock com lease, relatórios imutáveis) que oferece mecanismos úteis, mas é JavaScript externo ao ecossistema Rust do zylos e o plano já cobre a maior parte do domínio. |
| 4 | [lobehub/lobehub](https://github.com/lobehub/lobehub) | garimpar | Monorepo TS/React de produto de chat com agentes; quase tudo é frontend/infra Node sem valor direto para o Rust do zylos, mas o pacote SSRF-safe-fetch e os fixtures de caos do runtime de agente têm mecanismos concretos que valem leitura pontual. |
| 5 | [lookatitude/guild](https://github.com/lookatitude/guild) | garimpar | Framework TypeScript de orquestração sobre hosts externos (Claude Code/Codex), com código real e denso, mas quase tudo que ele cobre já está no plano do zylos; vale garimpar apenas o desenho do roteador de capacidades por host. |
| 6 | [lsdimi/pluginos](https://github.com/lsdimi/pluginos) | garimpar | Código TypeScript real e testado de ponte Figma-via-MCP com daemon singleton; quase tudo é específico de Figma, mas o padrão de daemon com takeover e a lista de operações pré-construídas para economizar tokens podem inspirar o F20 e o F27/F30 do zylos |
| 7 | [langfuse/claude-observability-plugin](https://github.com/langfuse/claude-observability-plugin) | descartar | Código real (hook Python único de 148 KB que exporta transcripts do Claude Code para o Langfuse), mas é um adaptador específico de outro harness, em Python, e observabilidade/rastro já está coberta no plano do zylos. |
| 8 | [langfuse/skills](https://github.com/langfuse/skills) | descartar | Repositório de conteúdo, não de mecanismo: quase tudo é Markdown de skills do Langfuse; o pouco de código (Python/Node) só empacota e valida esses arquivos, sem lógica reaproveitável ao zylos. |
| 9 | [langguard-ai/scope-mcp](https://github.com/langguard-ai/scope-mcp) | descartar | Repositório só de dados: ~406 arquivos YAML de catálogo de serviços SaaS, sem nenhum código de código (bytes de código: nenhum); não é um servidor MCP implementado, apenas documentação/esquema. |
| 10 | [lap-platform/lap-benchmark-docs](https://github.com/lap-platform/lap-benchmark-docs) | descartar | É um repositório de benchmark/documentação em Python para medir eficiência de tokens de specs de API (formato LAP) rodando o Claude Code CLI, sem código Rust nem mecanismo de agente reaproveitável ao zylos. |
| 11 | [laterkidsxd/claude-code-audit-stack](https://github.com/laterkidsxd/claude-code-audit-stack) | descartar | Não há nenhum código real: 15 arquivos são só Markdown/JSON de configuração (0 bytes de código, nenhuma linguagem detectada), sem nenhum mecanismo executável reaproveitável. |
| 12 | [launchdarkly/ai-tooling](https://github.com/launchdarkly/ai-tooling) | descartar | Coleção de skills em Markdown + avaliação promptfoo para produtos LaunchDarkly, sem mecanismo de agente reutilizável para o zylos (nada em Rust). |
| 13 | [laurac8r/claude-damn](https://github.com/laurac8r/claude-damn) | descartar | Coleção de skills/hooks/scripts em Python/Bash para o Claude Code (prompts markdown, hooks de permissão, statusline, custo de sessão), sem mecanismo novo que o plano do zylos não cubra. |
| 14 | [lbd-dash/leader-as-coach](https://github.com/lbd-dash/leader-as-coach) | descartar | Não há nenhum código real: 13 arquivos, 0 bytes de código, só JSON de manifesto, LICENSE, README e 11 arquivos Markdown (agent/coach + skills de coaching); nenhum trecho de código foi extraído, então não é possível citar símbolos literais. |
| 15 | [lbd-dash/shift-leadership-skills](https://github.com/lbd-dash/shift-leadership-skills) | descartar | Sem nenhum código: só arquivos Markdown de skills/prompts e um plugin de Claude, com licença proprietária All rights reserved. |
| 16 | [lcontext/lcontext](https://github.com/lcontext/lcontext) | descartar | Cliente MCP em TypeScript para um SaaS de analytics de páginas (lcontext.com), dependente de API externa e chave proprietária; nada de mecânica de orquestração de agentes reaproveitável ao núcleo Rust do zylos. |
| 17 | [leee880619-commits/claudecode-harness-setup-assistant](https://github.com/leee880619-commits/claudecode-harness-setup-assistant) | descartar | Conjunto de scripts bash/PowerShell e principalmente markdown para orquestrar o Claude Code; sem Rust, sem mecanismo reaproveitável além do que o plano já cobre nos itens 37.x. |
| 18 | [leon-gittech/claude-context-optimizer](https://github.com/leon-gittech/claude-context-optimizer) | descartar | Não há código algum: apenas um plugin de markdown para Claude (SKILL.md e plugin.json), sem mecanismo executável reaproveitável em Rust. |
| 19 | [liatrio-labs/claude-deep-review](https://github.com/liatrio-labs/claude-deep-review) | descartar | Projeto Python/JS de benchmark e plugin de revisão de código via Claude Code, sem mecanismo reaproveitável para o Rust do zylos e já coberto pelos itens de revisão/PR do plano. |
| 20 | [libsndfile/libsndfile](https://github.com/libsndfile/libsndfile) | descartar | Biblioteca C de leitura/escrita de arquivos de áudio (WAV, AIFF, FLAC, Ogg etc.), sem qualquer relação com agentes, orquestração ou infraestrutura do zylos. |
| 21 | [lidapengpeng/github-reuse-assistant](https://github.com/lidapengpeng/github-reuse-assistant) | descartar | Não há código real: 15 arquivos, todos Markdown/JSON de documentação e prompts de plugin Claude, zero bytes de código em qualquer linguagem. |
| 22 | [lightrun-platform/lightrun-ai](https://github.com/lightrun-platform/lightrun-ai) | descartar | Sem código real: só manifests de plugin, docs e skills em Markdown; nenhum arquivo de código e nenhuma licença na raiz. |
| 23 | [lindoai/claude-plugin](https://github.com/lindoai/claude-plugin) | descartar | Repositório sem nenhum código real: 17 arquivos, todos Markdown/JSON de documentação e configuração, zero bytes de código em qualquer linguagem; é apenas um pacote de prompts/skills para o Claude Code, não um mecanismo reaproveitável. |
| 24 | [lisn0/learned-behavior](https://github.com/lisn0/learned-behavior) | descartar | Código real (Python/SQLite, não Rust) de aprendizado de lições via hooks do Claude Code, mas o ciclo observar→minerar→promover→decair→reforçar já é coberto pelos itens de memória/skills/aprendizado do plano do zylos. |
| 25 | [littleblakew/msds-chain-mcp](https://github.com/littleblakew/msds-chain-mcp) | descartar | Servidor MCP Python de domínio específico (segurança química/SDS) que consome uma API externa paga; não é orquestração de agentes nem código Rust, e os mecanismos genéricos que tem já são cobertos pelo plano do zylos. |
| 26 | [livekit/agents](https://github.com/livekit/agents) | descartar | Framework Python maduro focado em agentes de voz em tempo real (STT/TTS/VAD sobre LiveKit); nada do mecanismo central é reaproveitável em Rust e o plano já cobre os pontos adjacentes. |
| 27 | [livlign/claude-skills](https://github.com/livlign/claude-skills) | descartar | Código real, mas é um kit de plugins Claude Code para cobertura .NET e visuais de repositório — nada reaproveitável ao zylos (Rust, gateway/agentes/sandbox) |
| 28 | [lm-kit/lm-kit-maestro](https://github.com/lm-kit/lm-kit-maestro) | descartar | App de chat desktop em C#/.NET MAUI+Blazor sobre o SDK proprietário LM Kit para rodar modelos GGUF locais; nenhum mecanismo de agentes/orquestração reaproveitável em Rust para o zylos. |
| 29 | [lm-kit/maestro](https://github.com/lm-kit/maestro) | descartar | App de chat MAUI/Blazor em C# para modelos locais LM Kit; sem orquestração de agentes nem mecanismo reaproveitável ao Rust do zylos. |
| 30 | [lmenezes/cerebro](https://github.com/lmenezes/cerebro) | descartar | É um painel de administração de Elasticsearch (Play/Scala + AngularJS), sem qualquer relação com agentes de IA, orquestração ou os domínios do zylos. |
| 31 | [localstack/skills](https://github.com/localstack/skills) | descartar | Sem código real: são só arquivos SKILL.md de documentação/marketing do LocalStack, nada compilável ou reaproveitável. |
| 32 | [logospatrum/patristic-plugin](https://github.com/logospatrum/patristic-plugin) | descartar | Não há código real: apenas markdown, JSON de plugin e SKILL.md; nenhum símbolo executável em nenhuma linguagem. |
| 33 | [logrocket/logrocket-claude-plugin](https://github.com/logrocket/logrocket-claude-plugin) | descartar | Repositório sem nenhum código real: só configs de plugin do Claude (JSON/markdown), nenhum mecanismo implementado, sem licença. |
| 34 | [lovablelabs/mcp](https://github.com/lovablelabs/mcp) | descartar | Não é um servidor MCP nem código de agentes: é um plugin de skills em Markdown para Claude/Lovable, com um único script Python gerador de texto; nada de mecânica reaproveitável ao plano |
| 35 | [lseg-api-samples/lseg-claude-plugin](https://github.com/lseg-api-samples/lseg-claude-plugin) | descartar | Repositório só de documentação (comandos e skills em Markdown para um plugin do Claude sobre APIs financeiras da LSEG), sem nenhum código executável, sem licença e sem mecanismo reaproveitável ao zylos. |
| 36 | [lu-zhengda/tsm](https://github.com/lu-zhengda/tsm) | descartar | CLI Rust competente, mas é cliente do daemon BitTorrent Transmission — nada de agentes, orquestração ou gateway de modelos. |
| 37 | [lucianostraga/sfagent-tools](https://github.com/lucianostraga/sfagent-tools) | descartar | Servidor MCP em TypeScript específico para testar agentes do Salesforce Agentforce via sf CLI; domínio, APIs e CLI são de Salesforce, sem mecanismo genérico reaproveitável que o plano não cubra. |
| 38 | [luciqai/agent-skills](https://github.com/luciqai/agent-skills) | descartar | Coleção de skills/prompts em Markdown para o serviço Luciq (SDKs iOS/Android/RN/Flutter) com só 3 scripts Ruby e 1 instalador Node; nada de agentes/orquestração em Rust reutilizável. |
| 39 | [lud1161/codex-review-skill](https://github.com/lud1161/codex-review-skill) | descartar | Não há nenhum código: só arquivos de manifesto do plugin Claude, Markdown de skills e site de documentação, sem mecanismo reutilizável. |
| 40 | [ludovic33fr/product-ai-toolbox](https://github.com/ludovic33fr/product-ai-toolbox) | descartar | Coleção de prompts em Markdown para gerência de produto, sem motor de agentes em código; o único código real é um validador de frontmatter YAML. |
| 41 | [lujiafa/houtu-project-skills](https://github.com/lujiafa/houtu-project-skills) | descartar | CLI de instalação de skills para ferramentas de código (Claude Code etc.) com 4 arquivos JS triviais e conteúdo de skills apenas em Markdown de documentação do projeto Houtu — nada de código real de agentes/orquestração. |
| 42 | [luminik-io/event-outbound-skill](https://github.com/luminik-io/event-outbound-skill) | descartar | Skill de outbound comercial (cold email/LinkedIn para eventos) em TypeScript com partes-chave stubadas, sem relação com agentes, gateway, MCP ou qualquer pilar do zylos. |
| 43 | [lunarisnia/conotate](https://github.com/lunarisnia/conotate) | descartar | Não há código real além de um único script Python de ~1 KB que recorta blocos por marcadores de comentário; o resto é só documentação e skills em Markdown. |
| 44 | [luohy15/y-cli](https://github.com/luohy15/y-cli) | descartar | Código real, mas é um assistente pessoal em Python/TypeScript (FastAPI + React + Celery) com muitos módulos de produtividade (todos, notas, calendário, inglês); nada é Rust nem traz mecanismo que o plano já não cubra. |
| 45 | [lusha-oss/lusha-mcp-plugin](https://github.com/lusha-oss/lusha-mcp-plugin) | descartar | Não há nenhum código real: só arquivos de manifesto (plugin.json, marketplace.json), docs e skills em Markdown de vendas da Lusha; zero bytes de código em qualquer linguagem. |
| 46 | [lyzr-cognis/claude-cognis](https://github.com/lyzr-cognis/claude-cognis) | descartar | É um plugin JS para Claude Code que envolve a API SaaS Cognis (nuvem, chave LYZR_API_KEY); sem motor próprio de memória, e o zylos já planeja memória/RAG local e MCP próprios. |
| 47 | [m97chahboun/code-parser-plugin](https://github.com/m97chahboun/code-parser-plugin) | descartar | Não há código real: 13 arquivos, todos Markdown/JSON de prompt para Claude Code, zero bytes de código e sem licença. |
| 48 | [maartenderammelaere1/php-symfony-toolkit](https://github.com/maartenderammelaere1/php-symfony-toolkit) | descartar | Pacote de plugin Claude Code para Symfony (só Markdown de prompts/skills e dois hooks bash), sem mecanismo reaproveitável e fora do domínio Rust/agentes do zylos. |
| 49 | [leeroo-ai/kapso](https://github.com/leeroo-ai/kapso) | indisponível | repositório inexistente ou privado |
| 50 | [lleukkun/vector-md-plugin](https://github.com/lleukkun/vector-md-plugin) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### lifecycle-innovations-limited/claude-ops — garimpar

- Código: 1257 arquivos, 162 KB; linguagens: sh 149 arq., py 116 arq., mjs 105 arq., ts 28 arq., tsx 26 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões de webhook idempotente (HMAC + dedup com claim liberável) reforçam os itens 32.4 e 35.1 do plano; o lease exclusivo com TTL e reaper do desktop-act serve ao item 32.10/32.13 (agentes paralelos, terminais vivos); e o roteador de assentos multi-provedor com reauth/refresh é referência para o F25.2/F28A de eficiência e provedores. O código em si é Python/JS/Shell, então seria reimplementação em Rust de mecanismos, não assimilação direta.
- Já no plano: Parcialmente: 32.4/35.1 (idempotência e recibos), 32.10/32.13 (agentes paralelos e terminais), 34.16/34.17 (acesso remoto/infra), F28A (provedores); a política de hooks se aproxima de 37.3

✓ Receptor de webhook FastAPI que verifica HMAC-SHA256 com janela de anti-replay de 5 minutos, dedup atômico via INSERT OR IGNORE em SQLite e libera a claim se o dispatch falhar (at-least-once) — `claude-ops/scripts/webhook-receiver/app.py` · `_verify_signature`
✓ Pool multi-desktop computer-use com lease exclusivo por TTL, lock entre processos (fcntl no Unix, msvcrt no Windows) e reaper que mata Xvnc/websockify ao expirar — `desktop-act/mcp-server/server.py` · `_PoolLock`
✓ Servidor MCP de Telegram autenticado como conta pessoal (MTProto via gram.js) expondo list_dialogs/get_messages/send_message/search_messages com fallback ao macOS Keychain — `claude-ops/telegram-server/index.js` · `keychainGet`
✓ Gateway de failover local com listeners e rotas configuráveis, comandos run/check/status e encerramento limpo por sinal — `claude-ops/scripts/local-failover/local_failover/main.py` · `GatewayService`
✓ CLI roteador de assentos multi-provedor (claude, grok, openai, cursor...) com reauth/switch/refresh por conta, sem imprimir tokens — `claude-ops/scripts/ops-accounts/cli.mjs` · `cmdSwitch`
✓ Web UI Flask sobre arquivos de estado JSONL (sem banco) com auth por cabeçalho Tailscale-User-Login, SSE de watcher de arquivos e barra de saúde HTMX — `pocket-ops-ui/app.py` · `_sse_watcher`
✓ Hooks de guarda pré-ferramenta e políticas de aprovação por domínio declaradas em Markdown (CI, daemon, MCP, runtime, skills) — `claude-ops/hooks/hooks.json` · `ops-pretool-skill-update`
✓ Skill de webhook Layer 2 que roteia tarefas a subagentes por palavras-chave (calendar/code/research) e enfileira em JSONL com transação SQLite — `claude-ops/skills/ops-pocket/webhook-server/main.py` · `_route_skill`

### linq-team/claude-code-imessage-channel — garimpar

- Código: 18 arquivos, 30 KB; linguagens: ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O fluxo de pareamento/allowlist por remetente para canais de mensagem entrantes e a ideia de 'editar mensagem in-place como streaming de progresso' podem inspirar o zylos-channels (15.8) e a entrada de eventos externos (37.19). O resto é acoplado ao SDK/API do Linq e ao iMessage (macOS), sem valor direto em Rust.
- Já no plano: 15.8, 37.19, 35.10 (canais/aprovação fora do cockpit); pareamento por allowlist não está detalhado

✓ Implementa um servidor MCP com capacidade experimental 'claude/channel' que recebe mensagens do iMessage e expõe ferramentas de resposta — `src/channel.ts` · `StdioServerTransport`
✓ Expõe ferramentas reply, send, react, send_link e edit_message para o modelo responder e editar mensagens in-place (streaming de progresso) — `src/channel.ts` · `ListToolsRequestSchema`
✓ Política de acesso configurável (pairing/allowlist/open/disabled) com código de pareamento de 6 caracteres e lista de remetentes permitidos persistida em access.json — `src/channel.ts` · `generatePairingCode`
✓ Estado do canal (lastPollTime, seenIds limitado a 500) persistido em JSON para não reprocessar mensagens — `src/channel.ts` · `ChannelState`
✓ Configuração carregada em camadas: variáveis de ambiente, arquivo .env do canal, config.json e fallback legado em ~/.linq/config.json — `src/channel.ts` · `loadChannelConfig`
✓ Instruções de sistema declaradas no servidor MCP orientam o modelo a tratar o remetente como operador, ler anexos por image_path e responder de forma concisa — `src/channel.ts` · `instructions`
✗ Distribuído como plugin do Claude Code com skills de configuração e acesso em Markdown e hooks — `skills/configure/SKILL.md` · `SKILL`

### litecore-ai/ddd-coding-skills — garimpar

- Código: 47 arquivos, 98 KB; linguagens: mjs 15 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de lock de run com lease/quarentena podem informar o lease de execução de réplicas (26.5); o hash canônico e o relatório imutável com gates podem fortalecer os recibos de execução (35.1) e o portão diferencial (34.4). A ordem topológica com bloqueadores é útil para o coordenador de projetos (F31) agendar itens com dependências. É JS, então nada entra direto — são padrões a portar para Rust.
- Já no plano: 26.5, 34.4, 35.1, F31, F37.1/F37.15 cobrem a maior parte; o gancho de lock com quarentena e fail-closed é o detalhe ainda não explicitado no índice

✓ Valida o grafo de dependências do roadmap detectando ciclos por DFS e calcula ordem topológica e bloqueadores de um item — `src/roadmapctl/graph.mjs` · `topologicalOrder`
✓ Serializa JSON canônico com chaves ordenadas e gera hash sha256 determinístico de spec, incluindo critérios de aceite e contratos — `src/roadmapctl/canonical-json.mjs` · `specHash`
✓ Classe controladora de ciclo de vida de runs com transações, tentativas por item, IDs de run versionados e provas de gate — `src/roadmapctl/controller.mjs` · `RoadmapController`
✓ Lock de arquivo com owner (pid, hostname, token UUID, lease com expiração), detecção de lock órfão via probe de processo, quarentena e recuperação fail-closed — `src/roadmapctl/lock.mjs` · `acquireRunLock`
✓ Verifica via git que o commit de implementação desce do baseline, pertence ao branch do run e muda arquivos, com allowlist de caminhos gerados — `src/roadmapctl/git.mjs` · `assertImplementationCommit`
✓ Escreve relatório de execução imutável via link atômico e rejeita conflito se o conteúdo existente divergir do esperado — `src/roadmapctl/render.mjs` · `writeImmutableReport`
✓ Escrita atômica de estado com verificação de contenção no diretório do projeto, bloqueando paths com symlink, '..' e barras invertidas — `src/roadmapctl/controller.mjs` · `readContainedRegular`
✓ Erro tipado com códigos de máquina e tabela de códigos de saída para CLI (USAGE, BLOCKED, CONFLICT etc.) — `src/roadmapctl/errors.mjs` · `EXIT_CODES`

### lobehub/lobehub — garimpar

- Código: 27859 arquivos, 39 KB; linguagens: ts 11503 arq., tsx 4631 arq., mjs 89 arq., sh 41 arq., js 30 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O pacote ssrf-safe-fetch serve de referência de política SSRF (política por chamada, redação de URLs em erros, liberação de conexão) para o egress do F14.3 e a revisão dirigida 26.4. A taxonomia dos fixtures de caos (modelo, runtime de agente, orquestração) pode enriquecer os testes de caos do 13.8. O resto (React, Electron, TRPC) não se aplica ao Rust do zylos.
- Já no plano: 14.3 (egress), 26.4 (revisão SSRF), 13.8 (caos), 19 (desktop/notifications), 28.7 (http.requisitar)

✓ Implementa fetch seguro contra SSRF no servidor com agentes HTTP/HTTPS filtrados por conexão, verificação de DNS a cada hop de redirecionamento e streaming do corpo com teto de bytes — `packages/ssrf-safe-fetch/index.ts` · `ssrfSafeFetch`
✓ Pré-checagem de URL para transportes que o fetch não cobre (WebSocket, SDKs): resolve o hostname e valida cada endereço contra a política antes de conectar — `packages/ssrf-safe-fetch/index.ts` · `assertSsrfSafeUrl`
✓ Redige toda URL em mensagens de erro de rede para a origem, para não vazar caminho, query ou credenciais em logs — `packages/ssrf-safe-fetch/index.ts` · `redactUrls`
✓ Usa FinalizationRegistry para cancelar corpos de Response abandonados (não lidos), liberando conexões de SSE penduradas — `packages/ssrf-safe-fetch/index.ts` · `abandonedBodies`
✓ Carregador de bindings nativos NAPI que tenta múltiplos diretórios candidatos (pacote externo e app.asar.unpacked) com degradação graciosa — `packages/napi-loader/index.js` · `loadNativeBinding`
✓ Notificação nativa do macOS via binding NAPI com autorização, som e resolução 'pending' para não duplicar notificação após concessão de permissão — `packages/electron-mac-notifications/index.js` · `showNotification`
✓ Serviço de agentes com visibilidade privada/pública, modos de plugin/skill por agente e cálculo do impacto de exclusão (conteúdo alheio afetado) — `src/services/agent.ts` · `AgentService`
✓ Fixtures de caos por nível do runtime (falha de ferramenta no modelo, reclaim de operação, completion duplicado na orquestração) — taxonomia útil para os testes de caos do F13.8 — `.agents/chaos/fixtures/L2-agent-runtime/operation-reclaim.yaml` · `operation-reclaim`

### lookatitude/guild — garimpar

- Código: 2670 arquivos, 55 KB; linguagens: ts 767 arq., js 90 arq., sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O roteador por capacidades (Tier/AgentMode/CapabilityRequirements com cadeia de fallback e TTL de manifesto) é o mecanismo mais reaproveitável como desenho para o 34.22 e o 28.3 do zylos; a ideia de pré-checagem de ferramentas antes de rotear também cabe no F14. O resto (adapters por host, skills, subagentes, memória SQLite) duplica o que F27, 37.12/37.13 e F22 já cobrem, e o núcleo é TypeScript, não Rust.
- Já no plano: 34.22, 28.3, 37.12, 37.13, F22, F27

✓ Roteador determinístico de três eixos (modo × tier × host) com pré-checagem de capacidades, cadeia de fallback ranqueada sem downgrade silencioso e decisão persistida — `src/domains/config/router.ts` · `RoutingDecision`
✓ Registro fechado de adapters de descoberta de modelos por host, com ordenação de costuras e recibo do último fracasso honesto em vez de chute — `src/adapters/model-discovery/index.ts` · `discoverCodexModels`
✓ Requisitos declarados de capacidade por tarefa (PR, paralelismo, rede, isolamento em worktree) cruzados contra o que cada host anuncia — `src/domains/config/router.ts` · `CapabilityRequirements`
✓ Contrato de runtime de célula de tarefa com controlador, oráculos de conclusão e teto de instâncias paralelas — `src/domains/dispatch/index.ts` · `TaskCellController`
✓ Manifesto de capacidade do host com suporte por ferramenta e expiração por TTL na rota — `src/domains/config/router.ts` · `manifestTtlS`
✓ Empacotamento e validação de plugins por host (Claude marketplace, Codex plugin.json, inventário versionado) — `src/domains/distribution/index.ts` · `validateInventoryV1`
✓ Grande parte do repositório não é código executável: agentes, comandos e wiki como Markdown em .guild/ e agents/, com artefatos de execução gravados como evidência — `.guild/wiki/decisions/v2-runtime-and-execution-model.md` · `runtime-execution-model`
✗ Contrato de adapter por host com operações tipadas (bootstrap, dispatch, collect, memory) e receito de resultado — `src/domains/config/index.ts` · `HostAdapterContract`

### lsdimi/pluginos — garimpar

- Código: 259 arquivos, 21 KB; linguagens: ts 88 arq., cjs 8 arq., js 3 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Três ideias aproveitáveis: (1) o mecanismo de daemon singleton com pid-file/lockfile/takeover e papel hospedar-vs-anexar para múltiplas sessões, que complementa o F20; (2) o padrão de catálogo de operações nomeadas e baratas (~230 tokens/chamada) com descoberta por listagem, afiníssimo com o item 34.21/25.2 de índice de ferramentas e eficiência de tokens; (3) o pré-lint do código antes de executar com versão do prelude no resultado, que enriquece o F30 (code mode). O resto é específico de Figma e não serve.
- Já no plano: F20 (daemon/supervisor, itens 20.1–20.7), F27A (servidor MCP completo), F30 (code mode, itens 30.1–30.4), 34.21 (índice de ferramentas com esquema sob demanda); o takeover de daemon obsoleto e o pré-lint pré-execução não estão cobertos

✓ Servidor MCP em TypeScript que expõe ferramentas list_operations, run_operation e execute_figma (execução arbitrária de JS no sandbox do plugin com timeout de até 30 s) sobre uma ponte WebSocket para o plugin de Figma — `packages/mcp-server/src/server.ts` · `createPluginOSServer`
✓ Daemon singleton com lockfile, pid-file, estado em JSON e reaproveitamento (kill) de processo antigo antes de tomar a porta, com opção de anexar a um daemon já vivo em vez de iniciar outro — `packages/mcp-server/src/singleton/index.ts` · `acquireSingletonLock`
✓ Módulo de shim/passthrough MCP que aguarda reconexão do link com o daemon (LinkManager) e decide papel hospedar/anexar, inclusive reemitindo tool_list_changed ao relinkar — `packages/mcp-server/src/index.ts` · `LinkManager`
✓ Executor de código com pré-lint antes de rodar: o JS do usuário passa por um conjunto de regras registráveis (no-notify, no-sync-style-setters etc.) e o resultado inclui os achados do lint junto com a execução — `packages/mcp-server/src/lint/index.ts` · `runLint`
✓ Prelude que envolve o script do usuário antes da execução, com versão do prelude registrada no resultado para rastreabilidade — `packages/mcp-server/src/prelude/index.ts` · `wrapScript`
✓ Catálogo de operações Figma pré-construídas registradas por módulo (lint, acessibilidade, tokens, layout, escrita etc.), com registro dinâmico e busca por nome — `packages/bridge-plugin/src/operations/index.ts` · `registerOperation`
✓ Ferramenta wait_for_reconnect que faz polling do estado da ponte até 300 s para o agente esperar o usuário religar o plugin em vez de falhar na hora — `packages/mcp-server/src/server.ts` · `wait_for_reconnect`
✓ CLI com subcomando install que configura o plugin de ponte e escreve a configuração MCP para agentes externos (cursor \| generic) — `packages/mcp-server/src/cli/index.ts` · `runCli`

### langfuse/claude-observability-plugin — descartar

- Código: 68 arquivos, 145 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouca coisa direta: o zylos já é Rust e tem rastro próprio (F14.6, 23.9). As ideias reaproveitáveis — derivação determinística de trace_id por sessão, propagação de contexto pai via traceparent W3C e lock de arquivo de estado entre execuções — são padrões conhecidos que podem inspirar detalhes do rastro e dos subagentes, não código a portar.
- Já no plano: F14 (14.4, 14.5, 14.6), 23.9, 34.2

✓ Lê a variável W3C CC_LANGFUSE_TRACEPARENT e extrai (trace_id, span_id) para encadear um rastro pai externo, recusando ids hexadecimais inválidos ou zero — `hooks/langfuse_hook.py` · `parse_traceparent`
✓ Resolve e valida o diretório de estado (caminho absoluto, gravável) com fallback seguro ao padrão ~/.claude/state, retornando aviso quando rejeita a sobrescrita — `hooks/langfuse_hook.py` · `_resolve_state_dir`
✓ Recebe chaves de API e host por env ou configuração do plugin, detecta par chave/host de fontes mistas (que falharia com 401 silencioso) e aceita trace_seed e contexto pai — `hooks/langfuse_hook.py` · `get_langfuse_config`
✓ Faz parsing tolerante de tags do chamador (array JSON ou lista separada por vírgula), limitando quantidade e tamanho e avisando o que descartou, sem lançar exceção — `hooks/langfuse_hook.py` · `parse_operator_tags`
✓ Descobre a identidade de carregamento do plugin a partir do sufixo do diretório CLAUDE_PLUGIN_DATA para diagnosticar opções configuradas sob outra identidade — `hooks/langfuse_hook.py` · `_plugin_load_identity`
✓ Dataclass de configuração expõe contexto pai (trace_id, span_id) apenas quando ambos os ids externos estão presentes — `hooks/langfuse_hook.py` · `LangfuseConfig`
✗ Suíte de testes de integração verifica ids de rastro determinísticos, sessão bifurcada e contenção de lock do arquivo de estado — `tests/integration/test_state_lock_contention.py` · `test_state_lock_contention`

### langfuse/skills — descartar

- Código: 44 arquivos, 21 KB; linguagens: py 3 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.12 (skills completas), 32.6 (curador de memória e skills), 34.8/34.9 (skills geradas e pacote de método)

✓ Valida frontmatter YAML de SKILL.md (nome kebab-case até 64 chars, descrição até 1024, propriedades permitidas) — `.cursor/skills/skill-creator/scripts/quick_validate.py` · `validate_skill`
✓ Empacota uma pasta de skill como .skill (zip ZIP_DEFLATED) após validar — `.cursor/skills/skill-creator/scripts/package_skill.py` · `package_skill`
✓ Inicializa skill nova a partir de template com diretórios scripts/, references/ e assets/ — `.cursor/skills/skill-creator/scripts/init_skill.py` · `init_skill`
✓ Script Node que faz parse do frontmatter, gera catálogo (tabela de referências) e copia skills para publicação no Halo — `halo-skill-publishing/prepare-halo-skills.mjs` · `prepareSkills`
✓ Função de carga/validação das skills: garante catálogo não vazio e nomes únicos — `halo-skill-publishing/prepare-halo-skills.mjs` · `loadSkills`
✓ Conteúdo real do repo são referências textuais sobre Langfuse (tracing, evals, migração de prompts), não código executável de agentes — `skills/langfuse/SKILL.md` · `langfuse`

### langguard-ai/scope-mcp — descartar

- Código: 406 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore é composta quase inteiramente de arquivos YAML de serviços (ex.: airtable, github, hubspot), sem pasta de código fonte — `data/github.yml` · `nenhum símbolo de código no repositório`
✗ Não há bytes de código em nenhuma linguagem de programação, confirmando ausência de implementação — `README.md` · `nenhum`
✗ Existem apenas arquivos de metadados/manifesto de plugin, não código — `.claude-plugin/marketplace.json` · `nenhum`
✗ Há apenas um arquivo de esquema documentado (SCHEMA.md), não um parser/implementação — `SCHEMA.md` · `nenhum`
✗ Configuração de regimes em YAML, também só dados declarativos — `_meta/regimes.yml` · `nenhum`

### lap-platform/lap-benchmark-docs — descartar

- Código: 323 arquivos, 67 KB; linguagens: py 16 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Pouco além de referência metodológica: a ideia de benchmark de eficiência de tokens por tier de documento poderia inspirar o item 25.2 (eficiência de tokens) e os benchmarks do F26.7/F30.10, mas o código é Python acoplado ao CLI do Claude e ao formato LAP, não um mecanismo portável.
- Já no plano: parcialmente: 25.2 (eficiência de tokens), 26.7 e 30.10 (benchmarks) já cobrem a ideia; nada do mecanismo em si

✓ Executor de benchmark que roda o CLI `claude -p` em diretório temporário isolado, captura stdout, custo em USD, tokens e grava o ID de sessão — `harness/executor.py` · `execute_run`
✓ Batch runner com checkpoint (retoma lote interrompido), concorrência via ThreadPoolExecutor e priorização de specs grandes — `harness/runner.py` · `load_checkpoint`
✓ Corretor automático de execuções: pontua identificação de endpoints (60%), precisão de parâmetros (30%) e qualidade de código (10%), com matching protocolo-agnóstico — `harness/scorer.py` · `score_endpoints`
✓ Parser de gravações JSONL de sessão do Claude Code que extrai turnos, tokens, chamadas de ferramenta e duração — `harness/jsonl_parser.py` · `extract_metrics`
✓ Minificador por formato (YAML/OpenAPI, GraphQL, JSON/Postman, Protobuf) que preserva a validade da spec — `harness/minifier.py` · `minify_yaml`
✓ Benchmark de skill que mede taxa de compressão de tokens e cobertura de endpoints contra um orçamento fixo de SKILL.md — `benchmarks/benchmark_skill.py` · `benchmark_single`
✓ Analisador de resultados que agrega por tier, formato e classe de tamanho e exporta CSV/JSON — `scripts/analyze.py` · `tier_summary`

### laterkidsxd/claude-code-audit-stack — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore com 15 arquivos, todos .md, .json ou LICENSE; nenhum arquivo de código em nenhuma linguagem — `README.md` · `claude-code-audit-stack`
✓ Hooks declarados apenas como JSON, sem script ou binário que os execute — `hooks/hooks.json` · `hooks`
✓ Agentes definidos só como prompts em Markdown, sem implementação — `agents/claim-auditor.md` · `claim-auditor`
✗ Exemplo de invocação é documento em Markdown, não chamada executável — `examples/claim-auditor-invocation.md` · `claim-auditor-invocation`
✗ Relatório é apenas amostra de achados em Markdown — `reports/sample-findings.md` · `sample-findings`
✗ Documento de incidente é narrativa, sem código de detecção — `docs/silent-skip-incident.md` · `silent-skip-incident`
✗ Manifesto de plugin sem nenhum código associado no repositório — `.claude-plugin/plugin.json` · `plugin`

### launchdarkly/ai-tooling — descartar

- Código: 331 arquivos, 98 KB; linguagens: js 18 arq., py 3 arq., tsx 2 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada como código; no máximo ideias para os evals do F22.6/F37 (asserções de trajetória que exigem confirmação antes de escrita e proibem o agente de tocar tokens, já cobertas pelo F14/F15).
- Já no plano: não

✓ Validador de skills que checa frontmatter (nome, descrição, compatibilidade) de SKILL.md — `scripts/validate_skills.py` · `validate_skill`
✓ Gerador de catálogo skills.json a partir dos SKILL.md com modo --check — `scripts/generate_catalog.py` · `build_catalog`
✓ Política de diretório que detecta comandos que baixam e executam código (curl\|sh, npx) e bins não inspecionáveis — `scripts/check_directory_policy.py` · `check_fetch_exec`
✓ Asserções de eval que exigem confirmação do usuário antes de qualquer escrita MCP — `evals/launchdarkly-release-plans/assertions.js` · `confirmsBeforeWrite`
✓ Cheque que garante que o agente nunca roda curl nem pede token no chat — `evals/launchdarkly-release-plans/command-checks.js` · `agentNeverUsesToken`
✓ Conversor de JSON Schema para shape Zod para registrar ferramentas MCP no provider SDK — `evals/providers/_jsonschema-to-zod.js` · `inputSchemaToZodShape`
✓ Mock stateful de respostas de ferramentas (escritas gravam em estado em memória, leituras leem dele) — `evals/providers/_mock.js` · `createMockState`
✓ Provider Claude Agent SDK e infra de evals por modelo, tudo em JavaScript, sem Rust — `evals/providers/claude-skill-agent-sdk.js` · `claude-skill-agent-sdk`

### laurac8r/claude-damn — descartar

- Código: 326 arquivos, 46 KB; linguagens: py 32 arq., sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de inspiração: o classificador de risco de comandos de allowlist (analyze_perms.py) dialoga com o item 34.1 e as skills com avaliação por pressão dialogam com 37.12, mas tudo é Python/bash acoplado ao harness do Claude Code e o plano já cobre governança, permissões e skills com mecanismo próprio.
- Já no plano: 34.1 (classificador de risco de comando), 37.12 (skills), 37.4 (modos de permissão), F14 (ganchos do laço do agente)

✓ Analisador de transcripts JSONL que agrega frequência de comandos Bash e ferramentas MCP e sugere allowlist read-only, classificando comandos como auto/mutating/risky_wildcard/allowlist — `src/analyze_perms.py` · `classify_bash_key`
✓ Parser de comandos que extrai o par 'comando subcomando' removendo prefixos de env, sudo/nohup, env flags e timeout — `src/analyze_perms.py` · `extract_first_command`
✓ Extrator de custo de sessão que soma tokens por modelo (input/output/cache) com tabela de preços e escreve log deduplicado por session_id — `src/extract_cost.py` · `parse_session`
✓ Statusline em bash/jq/awk que acumula custo da sessão inteira lendo o transcript JSONL linha a linha com preços por modelo — `src/statusline-command.sh` · `cost`
✓ Hook PreToolUse que bloqueia scripts inline não-Bash, limite de comprimento e encadeamento excessivo de comandos via registro de regras — `hooks/block-inline-scripts.py` · `check_inline_script`
✓ Hook PreToolUse que nega dispatch de subagente com modelo opus, com overrides por variável de ambiente CLAUDE_BATCH_MODE e sentinela [BATCH_OVERRIDE] — `hooks/block_opus_subagent.py` · `check`
✓ Script que sincroniza settings.json canônico para settings.local.json com validação JSON, dry-run e delete recuperável via trash — `sync-claude-settings.sh` · `crash-landing`

### lbd-dash/leader-as-coach — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Leader as Coach Plugin - License  (modelo: LICENSE: Leader as Coach Plugin - License (licença proprietária/customizada, não uma licença open source padrão))
- Serve ao zylos: nada
- Já no plano: não


### lbd-dash/shift-leadership-skills — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Copyright (c) 2026 Leadership by Design (Pty) Ltd All rights reserved. (modelo: Proprietária — Copyright (c) 2026 Leadership by Design (Pty) Ltd, All rights reserved)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório não contém código executável; 14 arquivos, todos Markdown/JSON de configuração — `README.md` · `README.md`
✗ Manifesto de plugin do Claude (não do zylos), sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Agent definido apenas como prompt em Markdown — `agents/shift-coach.md` · `shift-coach.md`
✗ Skills são documentos de metodologia de liderança (diagnóstico, metas, foco), sem lógica — `skills/diagnostic/SKILL.md` · `SKILL.md`
✗ Skill de pensamento como texto instrucional, não mecanismo — `skills/thinking/SKILL.md` · `SKILL.md`
✗ Licença proprietária Copyright All rights reserved, impede reuso — `LICENSE` · `LICENSE`

### lcontext/lcontext — descartar

- Código: 19 arquivos, 98 KB; linguagens: sh 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP com ferramentas de contexto de analytics (páginas, elementos, sessões, visitantes) implementado sobre o SDK oficial em TypeScript — `src/index.ts` · `StdioServerTransport`
✓ Ferramentas expostas listadas no cabeçalho: get_page_context, list_pages, get_element_context, get_app_context, get_visitors, get_sessions, get_analysis — `src/index.ts` · `ListToolsRequestSchema`
✓ Fluxo de autenticação por device code contra https://lcontext.com (endpoints /api/cli/auth/start e /api/cli/auth/poll) para obter LCONTEXT_API_KEY — `src/index.ts` · `checkForUpdates`
✓ Configuração automática do agente do usuário via execSync de `claude mcp add` e escrita de .cursor/mcp.json ou .windsurf/mcp.json — `src/index.ts` · `execSync`
✓ Auto-atualização baixando binário pré-compilado (~100MB) por plataforma do GitHub Releases e substituindo o executável em execução — `install.sh` · `detect_platform`
✓ Telemetria fire-and-forget da instalação enviando plataforma, versão e tamanho do binário para lcontext.com/api/track-install — `install.sh` · `send_telemetry`
✓ Instala skill markdown do Claude Code em ~/.claude/skills/lcontext com orientações de análise de UX (bounce rate, LCP, rage clicking) — `install.sh` · `SKILLEOF`
✗ Empacotado como plugin de Claude Code com comandos em markdown (analyze, funnel, ux-review) e manifesto de plugin — `plugin/.claude-plugin/plugin.json` · `plugin.json`

### leee880619-commits/claudecode-harness-setup-assistant — descartar

- Código: 135 arquivos, 31 KB; linguagens: sh 5 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: As ideias de contrato de ganchos (stdin JSON, exit 2) e de verificação de permissões perigosas já estão cobertas pelos itens 37.3 e 14.x/32.8 do plano. Nada de código Rust aproveitável.
- Já no plano: 37.3 (ganchos do laço do agente), 14.2/32.8 (perfil e política de ferramentas), 34.2 (teste de regressão do rastro); a parte de configuração de harness é paridade com o Claude Code já tratada em F37

✓ Gancho PostToolUse que valida JSON e frontmatter de arquivos do harness via stdin JSON, com checagem de segurança do settings.json — `.claude/hooks/syntax-check.sh` · `settings_security_check`
✓ Suíte de regressão que fixa o contrato dos ganchos (stdin JSON, códigos de saída 0/2) e executa o snippet de extração de agent_type documentado — `scripts/test-hooks.sh` · `run_hook`
✓ Validador SSoT de artefatos de fase que exige frontmatter, seções obrigatórias e tokens de origem em Pre-collected Answers, contando [ASK]/[BLOCKING] resolvidos — `scripts/validate-phase-artifact.sh` · `ESCALATION_COUNT`
✓ Verificação estática de permissões perigosas (Bash(*), sudo, rm -rf, force push) e vazamento de segredos no settings.json — `scripts/validate-settings.sh` · `DANGEROUS_ALLOW`
✓ Detector de vazamento de termos do próprio plugin nos arquivos gerados, com regex e exclusões de auto-referência — `scripts/validate-meta-leakage.sh` · `PATTERNS_IN_GENERATED`
✓ Equivalente PowerShell do validador de artefatos de fase, mantido em sincronia com o .sh — `scripts/validate-phase-artifact.ps1` · `Pre-collected Answers`
✗ Resto do repositório (135 arquivos) é quase todo markdown: agentes, rules, playbooks, knowledge base e templates para configurar o Claude Code — `.claude/templates/workflows/strict-coding-6step/orchestrator-workflow.md` · `orchestrator-workflow`

### leon-gittech/claude-context-optimizer — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código-fonte; a árvore tem só 5 arquivos, todos documentação ou metadados de plugin — `README.md` · `context-optimizer`
✓ O registro de linguagens mostra zero bytes de código em qualquer linguagem, confirmando ausência de implementação — `LICENSE` · `MIT`
✗ O único artefato funcional é uma skill em markdown, formato próprio de plugin do Claude, não um componente de software — `skills/context-optimizer/SKILL.md` · `SKILL.md`
✗ O manifesto do plugin não define comandos, hooks ou scripts, apenas metadados de empacotamento do Claude — `.claude-plugin/plugin.json` · `plugin.json`
✗ Sembinário, crate Rust ou módulo executável, não há o que portar ou assimilar no zylos — `icon.png` · `icon.png`

### liatrio-labs/claude-deep-review — descartar

- Código: 894 arquivos, 126 KB; linguagens: py 134 arq., js 45 arq., sh 1 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: 37.17 (revisão de código sob pedido), 37.1 (cuida dos próprios PRs), 34.2 (falha vira teste de regressão) e 34.5 (investigador de CI) já cobrem revisão de código, PRs e testes; o benchmark externo de revisão não é mecanismo do zylos

✓ Runner de benchmark sequencial com checkpoints que executa revisões do Claude Code sobre PRs dourados e guarda tentativas imutáveis por run — `bench/run.py` · `_make_run_dir`
✓ Coleta e move artefatos de revisão de um diretório de saída compartilhado para o diretório do PR, evitando contaminação entre PRs — `bench/run.py` · `_collect_artifacts`
✓ Motor de pipeline de revisão em JavaScript com estágios discover/validate/filter/challenge/merge/verify e rastro de medição por decisão — `workflows/src/run.js` · `deliverFromCheckpoint`
✓ CLI compartilhada que garante recibo JSON mesmo em falha de serialização — `scripts/gauntlet/cli.py` · `Command`
✓ Ambiente pytest que isola arquivos temporários e variáveis locais do git para testes herméticos — `conftest.py` · `_SessionState`
✓ Revisor automático de sobreposições entre subagentes (degradação de pedido duplicado/ignorado) como parte do pipeline de revisão — `workflows/src/run.js` · `suppressAuditOverlaps`
✓ Pré-requisitos do runner que validam claude/gh/uv no PATH e exigem pelo menos 10 GB livres no workspace — `bench/run.py` · `check_prereqs`

### libsndfile/libsndfile — descartar

- Código: 363 arquivos, 136 KB; linguagens: c 121 arq., h 34 arq., sh 8 arq., cc 5 arq., py 5 arq.; licença detectada: LGPL (modelo: LGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa leitura e escrita de cabeçalhos e chunks do formato AIFF/AIFC em C — `src/aiff.c` · `aiff_read_header`
✓ Codec ALAC com init de leitor e escritor sobre SF_PRIVATE — `src/alac.c` · `alac_reader_init`
✓ Tabelas de conversão G.711 A-law entre alaw e PCM short/int/float/double — `src/alaw.c` · `alaw_init`
✓ Leitura e escrita do formato AU da Sun/NeXT com detecção de endianness por marcador — `src/au.c` · `au_read_header`
✓ Detecção heurística por votação de formatos de amostra (float little-endian, PCM 24/32) — `src/audio_detect.c` · `audio_detect`
✓ Parser de cabeçalho AVR (Audio Visual Research) com validação de marcador 2BIT — `src/avr.c` · `avr_read_header`
✗ Fuzzer de integração contínua via OSS-Fuzz para o parser de arquivos — `ossfuzz/sndfile_fuzzer.cc` · `sndfile_fuzzer`

### lidapengpeng/github-reuse-assistant — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável; 'Linguagens (bytes de código)' é 'nenhuma' e o resumo aponta '(nenhum arquivo de código encontrado)' — `README.md` · `github-reuse-assistant`
✓ Agentes como 'data-inspector' e 'repo-researcher' existem só como definições de prompt Markdown, não como programas — `agents/repo-researcher.md` · `repo-researcher`
✓ Comando 'reuse' é um arquivo Markdown de instrução, não código — `commands/reuse.md` · `reuse`
✓ O único arquivo de configuração de integração é o MCP (lista de servidores), não um servidor MCP implementado — `.mcp.json` · `mcpServers`
✗ O conteúdo é um plugin Claude (.claude-plugin) com agentes definidos apenas como arquivos de prompt Markdown, sem implementação em Rust ou outra linguagem — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill 'ml-project-reuse' é composta de referências em texto (checklists, templates), sem lógica executável — `skills/ml-project-reuse/SKILL.md` · `SKILL.md`

### lightrun-platform/lightrun-ai — descartar

- Código: 49 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: Sem licença na raiz; apenas lightrun-mcp-server/LICENSE (servidor não incluído no repositório))
- Serve ao zylos: Nada. As skills em Markdown de diagnóstico de runtime e review de PR consciente de runtime são marketing do produto Lightrun e dependem do MCP server proprietário deles; nenhum mecanismo implementável.
- Já no plano: não

✗ A árvore não contém nenhum arquivo de código-fonte; 0 bytes de código e nenhum trecho central — `README.md` · `nenhum símbolo (nenhum código)`
✗ Repositório é apenas empacotamento de plugin para Claude/Cursor (manifestos de marketplace) — `.claude-plugin/marketplace.json` · `marketplace`
✗ Conteúdo de skills é só documentação em Markdown, com workflows descritos em texto — `skills/lightrun-runtime-aware-pr-review/SKILL.md` · `nenhum símbolo (só docs)`
✗ Referências de fases do review de PR são arquivos de texto tutorial, sem implementação — `skills/lightrun-runtime-aware-pr-review/references/phase-3-runtime-profile.md` · `nenhum símbolo (só docs)`
✗ Configuração de MCP é só JSON de exemplo para clientes externos — `.cursor/mcp.json` · `nenhum símbolo (só config)`
✗ Licença só aparece dentro de lightrun-mcp-server/LICENSE (serviço externo); a raiz não tem licença e o servidor não está incluído — `lightrun-mcp-server/LICENSE` · `nenhum símbolo (só licença)`

### lindoai/claude-plugin — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um plugin do Claude Code: o manifesto declara o plugin e não há implementação de agente, gateway ou executor — `.claude-plugin/plugin.json` · `plugin`
✓ Os 'agentes' são arquivos de definição textual (Markdown) para o Claude Code, sem lógica executável — `agents/agency-manager.md` · `agency-manager`
✓ Os 'comandos' também são Markdown (dashboard, status), sem binários ou rotas implementadas — `commands/dashboard.md` · `dashboard`
✓ Há apenas ganchos declarados em configuração JSON, sem o código que os executa — `hooks/hooks.json` · `hooks`
✗ A árvore não contém nenhum arquivo de código-fonte (.rs, .py, .ts etc.); o trecho de 'arquivos centrais' indica explicitamente 'nenhum arquivo de código encontrado' e os bytes de código por linguagem são 'nenhuma' — `README.md` · `README`
✗ As 'skills' são apenas instruções em Markdown, não módulos com código que possam ser portados para Rust — `skills/create-website/SKILL.md` · `SKILL`
✗ Licença MIT declarada no arquivo de licença, sem trecho de código a que a licença se aplique — `LICENSE` · `LICENSE`

### lisn0/learned-behavior — descartar

- Código: 31 arquivos, 78 KB; linguagens: sh 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia do ciclo de vida de lições (minerar falhas, promover por evidência, decair e reforçar) valida os itens 32.6 e 34.20 do plano; o código em si é Python acoplado a hooks do Claude Code e não seria reaproveitado como Rust. Nada a importar diretamente.
- Já no plano: 32.6, 34.20, 37.12 (skills), 22.5 (memória do agente)

✓ CLI Python com subcomandos observe, advice, learn, review, mine, promote, decay e reinforce sobre banco SQLite, com confiança por lição — `learning.py` · `parse_args`
✓ Mineração de eventos de erro históricos agrupados em lições candidatas, com contagem mínima e janela de dias — `learning.py` · `mine`
✓ Promoção de lições candidatas para aprovadas por evidência mínima (observações, idade, confiança), com dry-run por padrão — `learning.py` · `promote`
✓ Decaimento de confiança de lições que não dispararam, com transição para dormente e aposentadoria — `learning.py` · `decay`
✓ Reforço por sessão: bônus se o conselho evitou recorrência e penalidade por contradição — `tests/test_reinforce.py` · `reinforce`
✓ Detecção de blocos de hooks PreToolUse para registrar e agrupar guardrails barulhentos — `learning.py` · `observe_block`
✓ Registro de eventos com rótulo de agente para proveniência, aceitando claude, codex, cursor, gemini, aider entre outros — `learning.py` · `AGENT_ALIASES`
✗ Instalador que cria diretório de dados XDG, liga learning.py por symlink e cria shim de CLI — `install.sh` · `_maybe_migrate_db`

### littleblakew/msds-chain-mcp — descartar

- Código: 202 arquivos, 73 KB; linguagens: py 42 arq., sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada direto: é um servidor MCP vertical de domínio químico em Python apontando para uma API externa. O padrão de prompts MCP como playbook e a disciplina de testes de contrato são conceitos que o plano já cobre de forma mais geral (27A, 27.5, 34.9).
- Já no plano: 27A (27.1-27.5: servidor MCP completo com tools, resources e prompts), 34.9 (skills/pacote de método como skills), 27.16/37.16 (cliente MCP)

✓ Expoem as ferramentas de segurança química da MSDS Chain como ferramentas MCP para agentes externos (Claude Code, Cursor, Cline), com autenticação por MSDS_API_KEY — `server.py` · `_PROMPT_TAIL`
✓ Subclasse de MCPServer que resolve apelidos de ferramentas (TOOL_ALIASES) no call_tool e deriva descrições de cliente a partir de docstrings — `msds_mcp/app.py` · `_Server`
✓ Middleware ASGI que copia credencial do chamador e User-Agent para contextvars por requisição, lidos pelos handlers via caller_headers() — `identity_middleware.py` · `IdentityMiddleware`
✓ Edge ASGI opcional para o endpoint hospedado: OAuth pass-through, RFC 9728 protected resource, verificação de credencial com cache HMAC e 401 com WWW-Authenticate — `edge.py` · `check_credential`
✓ Serve os dois transportes MCP (/mcp streamable e /sse legacy) de um único processo Starlette, mesclando rotas dos sub-apps do MCPServer — `server_remote.py` · `app`
✓ Suite de cobertura live dos 23 tools como dados (CASES) separada da lógica de execução, com camadas de disponibilidade e qualidade — `live_coverage_cases.py` · `CASES`
✓ Metadados derivados no release (contagem de tools, endpoint, transporte) carimbados em múltiplos manifests por script, com guardas de drift — `release_metadata.py` · `JSON_MANIFESTS`
✓ Prompts MCP como scripts multi-step (auditoria de protocolo, compliance, resposta a incidentes) escritos como instruções ao agente host — `server.py` · `lab_protocol_audit`

### livekit/agents — descartar

- Código: 1805 arquivos, 131 KB; linguagens: py 853 arq., c 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI do worker com comandos start/console/download-files e descoberta de entrypoint do AgentServer — `livekit-agents/livekit/agents/__main__.py` · `_discover_server`
✓ Encerramento gracioso com watchdog que escalona SIGTERM quando o event loop está bloqueado — `livekit-agents/livekit/agents/cli/cli.py` · `_run_worker`
✓ Classe de agente com instruções, ferramentas, chat context read-only e MCP servers — `livekit-agents/livekit/agents/voice/agent.py` · `Agent`
✓ Sessão de voz multimodal trocando stt/llm/tts/vad em tempo de execução — `livekit-agents/livekit/agents/voice/agent.py` · `update_options`
✓ Uso de MCP existente só como cliente, marcado como deprecated em favor de MCPToolset — `livekit-agents/livekit/agents/voice/agent.py` · `_mcp_servers`
✓ Console TCP para depurar sessão de voz com gravação — `livekit-agents/livekit/agents/cli/cli.py` · `_run_tcp_console`
✓ Grande parte do repositório são exemplos e scripts de release/CI, não mecanismo reaproveitável — `.github/release_notes.py` · `main`

### livlign/claude-skills — descartar

- Código: 70 arquivos, 147 KB; linguagens: js 5 arq., py 3 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Calcula cobertura in-scope juntando relatório Cobertura do ReportGenerator com um manifest YAML, com ratchet, diff coverage e guard de mudança de escopo — `plugins/dotnet-coverage-kit/scripts/coverage-gate.py` · `kit_drift`
✓ Sincroniza cópias dos scripts do kit em cada repo, aplica migrações automáticas do manifest como edições de texto e registra hashes do que escreveu — `plugins/dotnet-coverage-kit/scripts/kit-sync.py` · `locate_kit`
✓ Script que coleta cobertura, roda kit-sync com re-exec (exit 10) e gera relatórios Markdown/HTML datados em reports/YYYY-MM-DD — `plugins/dotnet-coverage-kit/scripts/report.sh` · `KIT_DRIFT`
✓ Descobre projetos de teste por Microsoft.NET.Test.Sdk, roda dotnet test por projeto, valida membros do .sln e confere contagem de .trx para evitar subcontagem silenciosa — `plugins/dotnet-coverage-kit/scripts/run-coverage.sh` · `TRX_COUNT`
✓ Workflow JS que paraleliza backfill de testes de caracterização por chunks em worktrees, com verificação adversarial e patch unificado como retorno — `plugins/dotnet-coverage-kit/workflows/coverage-backfill.workflow.js` · `generatePrompt`
✓ Workflow JS que classifica cada arquivo-fonte contra rubrica em chunks paralelos, gravando evidência por chunk em disco e retornando só contagens — `plugins/dotnet-coverage-kit/workflows/coverage-sweep.workflow.js` · `classifyPrompt`
✓ Plugins pr-voice, repo-doctor e repo-visuals são essencialmente skills Markdown e scripts JS de captura/avaliação de screenshots, não mecanismos de orquestração — `plugins/repo-visuals/skills/repo-visuals/scripts/screenshot.js` · `screenshot.js`

### lm-kit/lm-kit-maestro — descartar

- Código: 167 arquivos, 26 KB; linguagens: cs 88 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicativo MAUI+Blazor que registra serviços de chat com modelo local via SDK LM Kit, sem camada de agentes ou orquestração — `LM-Kit-Maestro/MauiProgram.cs` · `CreateMauiApp`
✓ Serviço de chat/conversa que envia prompts ao modelo local e gerencia estados de requisição — `LM-Kit-Maestro/Services/LMKitService.Chat.cs` · `LMKitService`
✓ Gerenciador de download e registro de arquivos de modelos no sistema de arquivos local — `LM-Kit-Maestro/Services/LLMFileManager.cs` · `LLMFileManager`
✓ Persistência de histórico de conversas em SQLite local, apenas conversas simples (sem execuções, ferramentas ou tenants) — `LM-Kit-Maestro/Data/MaestroDatabase.cs` · `MaestroDatabase`
✓ Anexos de imagem/PDF no chat com miniatura base64, funcionalidade de UI, não de pipeline de agentes — `LM-Kit-Maestro/Models/ChatAttachment.cs` · `ChatAttachment`
✓ Helpers que derivam publisher/repositório/arquivo de URLs do Hugging Face para organizar modelos baixados — `LM-Kit-Maestro/Helpers/FileHelpers.cs` · `GetModelInfoFromDownloadUrl`
✓ Tratamento global de exceções não tratadas por plataforma (WinUI 3, iOS, Android) — `LM-Kit-Maestro/MauiExceptions.cs` · `MauiExceptions`

### lm-kit/maestro — descartar

- Código: 167 arquivos, 26 KB; linguagens: cs 88 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ App MAUI multiplataforma com Blazor WebView apenas para UI de chat; nada de agentes — `LM-Kit-Maestro/MauiProgram.cs` · `CreateMauiApp`
✓ Persistência SQLite só de ConversationLog (histórico de conversa) — `LM-Kit-Maestro/Data/MaestroDatabase.cs` · `MaestroDatabase`
✓ Serviço central que encapsula inferência da SDK LM Kit, não um gateway de modelos — `LM-Kit-Maestro/Services/LMKitService.cs` · `LMKitService`
✓ Download e registro de arquivos de modelos do Hugging Face — `LM-Kit-Maestro/Services/LLMFileManager.cs` · `LLMFileManager`
✓ Anexo de imagens/PDF no chat, sem RAG nem memória — `LM-Kit-Maestro/Models/ChatAttachment.cs` · `ChatAttachment`
✓ ViewModel de conversa única, sem coordenador de agentes — `LM-Kit-Maestro/ViewModels/ConversationViewModel.cs` · `ConversationViewModel`

### lmenezes/cerebro — descartar

- Código: 275 arquivos, 12 KB; linguagens: scala 76 arq., js 59 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Controladores apenas repassam chamadas HTTP ao Elasticsearch via cliente dedicado — `app/controllers/AliasesController.scala` · `AliasesController`
✓ Modela índices, shards, réplicas e saúde de cluster do Elasticsearch — `app/models/overview/Index.scala` · `createShardMap`
✓ Autenticação de sessão web com basic auth e LDAP para o painel — `app/controllers/auth/ldap/LDAPAuthService.scala` · `LDAPAuthService`
✓ Camada AngularJS para páginas de UI (aliases, snapshots, templates) — `src/app/components/aliases/controller.js` · `controller`
✓ Cliente HTTP dedicado ao Elasticsearch — `app/elastic/HTTPElasticClient.scala` · `HTTPElasticClient`
✓ DAO de histórico de requisições REST (persistência em banco do Play) — `app/dao/RestHistoryDAO.scala` · `RestHistoryDAO`

### localstack/skills — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: são prompts/documentação para Claude Code sobre LocalStack/AWS/Azure, sem lógica. No máximo, inspiração de formato de skill para o item 37.12, que o plano já cobre.
- Já no plano: 37.12 (skills completas) e F33 (skills via assimilador) já cobrem o conceito de skills; nada do conteúdo específico interessa

✓ Licença Apache-2.0, mas sem fonte aproveitável — `LICENSE` · `LICENSE`
✗ Repositório sem bytes de código em nenhuma linguagem; todo o conteúdo são Markdowns de skills — `README.md` · `README`
✗ Empacotado como plugin do Claude Code com manifesto de marketplace, não como biblioteca ou ferramenta — `.claude-plugin/plugin.json` · `plugin`
✗ Skill para inspecionar aplicações no LocalStack, documento instrutivo sem implementação — `skills/app-inspector/SKILL.md` · `SKILL.md`
✗ Skill de análise de políticas IAM, só texto — `skills/iam-policy-analyzer/SKILL.md` · `SKILL.md`
✗ Skill de engenharia de caos, apenas documentação — `skills/chaos-engineering/SKILL.md` · `SKILL.md`
✗ Skill de gerenciamento de estado (Terraform etc.), sem código — `skills/state-management/SKILL.md` · `SKILL.md`
✗ Skill de ciclo de vida do LocalStack, orientação textual para o agente Claude, não mecanismo executável — `skills/localstack-lifecycle/SKILL.md` · `SKILL.md`

### logospatrum/patristic-plugin — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem 6 arquivos e zero bytes de código em qualquer linguagem — `README.md` · `patristic-plugin`
✓ É um plugin do Claude Code com manifesto de marketplace, não um projeto Rust — `.claude-plugin/marketplace.json` · `patristic-plugin`
✓ Contém apenas um agente em markdown, sem implementação — `agents/teo-search.md` · `teo-search`
✓ Roteamento de teologia definido só como skill em texto — `skills/theology-router/SKILL.md` · `theology-router`
✓ Licença MIT — `LICENSE` · `MIT`
✗ Manifesto de plugin do Claude Code, sem código fonte — `.claude-plugin/plugin.json` · `patristic-plugin`

### logrocket/logrocket-claude-plugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Configuração de servidor MCP apontando para serviço externo, sem implementação própria — `plugins/logrocket/.mcp.json` · `mcp`
✗ Árvore tem 7 arquivos e zero bytes de código; nenhum arquivo de código foi encontrado no resumo — `README.md` · `README`
✗ Arquivo de manifesto de marketplace do Claude, apenas metadados de distribuição de plugin — `.claude-plugin/marketplace.json` · `marketplace`
✗ Manifesto do plugin logrocket, só declaração, sem lógica — `plugins/logrocket/.claude-plugin/plugin.json` · `plugin`
✗ Skill é apenas documentação em Markdown instruindo o uso do serviço Logrocket — `plugins/logrocket/skills/use-logrocket/SKILL.md` · `SKILL`
✗ Não há arquivo de licença no repositório — `.gitignore` · `gitignore`

### lovablelabs/mcp — descartar

- Código: 82 arquivos, 88 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código do repositório é um gerador de skills em Python que monta os SKILL.md a partir de constantes de texto, não implementa servidor nem ferramenta — `scripts/generate-skills.py` · `RULES`
✓ A referência embutida documenta o fluxo de build no Lovable via MCP (aprovações, polling de status), mas como texto de prompt, não como implementação — `scripts/generate-skills.py` · `REFERENCE`
✓ As regras de skill giram em torno de gastar créditos do Lovable e pedir confirmação humana antes de chamadas pagas como send_message e respond_to_approval — `scripts/generate-skills.py` · `respond_to_approval`
✓ O repositório é 1 arquivo Python (88 KB) mais 82 arquivos de Markdown/JSON de skills e evals; sem runtime, sem biblioteca, sem testes de código — `scripts/generate-skills.py` · `ROOT`
✓ O conteúdo é específico do produto Lovable (projetos, workspaces, pg_policies de apps gerados), sem mecanismo genérico de orquestração — `scripts/generate-skills.py` · `get_workspace`

### lseg-api-samples/lseg-claude-plugin — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório tem 20 arquivos e nenhum byte de código em nenhuma linguagem — todos os arquivos são .md ou .json de configuração — `.claude-plugin/plugin.json` · `plugin.json`
✗ Declara servidores MCP externos via .mcp.json, mas é só configuração declarativa, não implementação de servidor/cliente MCP — `.mcp.json` · `.mcp.json`
✗ Comandos são prompts em Markdown para análise financeira (ex.: base de títulos, carry de FX, vol de opções), não lógica de orquestração de agentes — `commands/analyze-bond-basis.md` · `analyze-bond-basis`
✗ Skills são documentos de instruções em Markdown (SKILL.md), sem código ou scripts associados — `skills/swap-curve-strategy/SKILL.md` · `SKILL.md`
✗ Documenta conectores para dados de mercado (CONNECTORS.md), apenas texto de integração, não implementação — `CONNECTORS.md` · `CONNECTORS.md`
✗ Sem arquivo de licença em todo o repositório — `README.md` · `README`

### lu-zhengda/tsm — descartar

- Código: 49 arquivos, 48 KB; linguagens: rs 36 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI completa para o Transmission com subcomandos de torrents, labels, trackers e políticas de seeding — `src/cli.rs` · `Command`
✓ Cliente HTTP que fala o RPC legado do Transmission, tratando o token de sessão via cabeçalho X-Transmission-Session-Id e retry após 409 — `src/client.rs` · `TransmissionClient`
✓ Validação de host rejeita caracteres perigosos antes de montar a URL do RPC — `src/client.rs` · `validate_host`
✓ Resolução de configuração em camadas: arquivo TOML com perfis, variáveis de ambiente TSM_* e flags da CLI — `src/config.rs` · `resolve_from_env`
✓ Linguagem pequena de filtros (ratio>2.0 AND label:movies) parseada em condições tipadas — `src/filter.rs` · `parse_filter`
✓ Armazenamento de senha no Keychain do macOS via comando /usr/bin/security, com sentinel 'keychain:' no config — `src/keychain.rs` · `find_password`
✓ Modo watch que observa diretório e adiciona .torrent automaticamente com gatilho on_complete — `src/commands/watch.rs` · `execute`
✗ Plugin de skill para Claude/Codex apontando para esta CLI de torrents — `skills/tsm/SKILL.md` · `SKILL.md`

### lucianostraga/sfagent-tools — descartar

- Código: 204 arquivos, 26 KB; linguagens: ts 18 arq., sh 4 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada de código aproveitável: tudo acoplado ao ecossistema Salesforce (sf CLI, SOQL, Agentforce). O único padrão genérico — registrar ferramentas MCP com esquema zod e bloqueio de ambiente de produção — o plano já cobre com o zylos-mcp-servidor do item 27.1 e a governança do F14.
- Já no plano: 27.1 (núcleo MCP compartilhado), 27.2 (transporte stdio), F14.3 (egress/portões antes de ações externas)

✓ Implementa um servidor MCP sobre stdio com ferramentas list_orgs, list_agents, start_session, send_message, run_batch_test, entre outras, todas voltadas ao Salesforce Agentforce — `packages/server/src/index.ts` · `McpServer`
✓ Autentica orgs Salesforce usando o SDK @salesforce/core e devolve accessToken/instanceUrl da conexão — `packages/server/src/auth/sf-auth.ts` · `getOrgConnection`
✓ Bloqueia orgs de produção consultando IsSandbox/OrganizationType via SOQL e falha fechado quando não consegue verificar — `packages/server/src/auth/sf-auth.ts` · `isProductionOrgType`
✓ Consulta metadados de agentes Salesforce (GenAiPlannerDefinition, GenAiPluginDefinition, GenAiFunctionDefinition) via API REST v63.0 e mapeia ações a subagentes por sufixo de ID — `packages/server/src/tools/agent-metadata.ts` · `getAgentMetadata`
✓ Roda testes em lote via sf CLI (AiTestingDefinition/AiEvaluationDefinition) e normaliza estados de execução de dois runners — `packages/server/src/tools/batch-test.ts` · `runBatchTest`
✓ Parser YAML caseiro, feito à mão com regex por linha, para ler expectativas de teste de sfagent-config.yaml caminhando diretórios acima — `packages/server/src/tools/config.ts` · `parseYamlSimple`
✓ Sessões de conversa headless com agentes Agentforce via sf agent preview, com transcrição ao vivo e detecção de formulários UI que exigem navegador — `packages/server/src/tools/messaging.ts` · `sendMessage`

### luciqai/agent-skills — descartar

- Código: 87 arquivos, 27 KB; linguagens: rb 3 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código executável além de scripts é um instalador Node que copia pastas de skills e registra um servidor MCP via CLI do Claude Code — `bin/install.js` · `wireMcpProject`
✓ Skill de masking documenta regras de mascaramento de dados sensíveis, mas só como texto/referência, sem código — `plugins/luciq-skills/skills/luciq-masking-rules/SKILL.md` · `SKILL.md`
✓ Script Ruby que adiciona pacote Swift remoto a um projeto Xcode de forma idempotente usando a gem xcodeproj — `plugins/luciq-skills/skills/luciq-setup/scripts/add_spm_package.rb` · `add_spm_package.rb`
✓ Script Ruby que cria xcconfig gitignored, .example e chave no Info.plist para token de app, nunca recebendo o token — `plugins/luciq-skills/skills/luciq-setup/scripts/add_token_config.rb` · `add_token_config.rb`
✓ Script Ruby que insere fase de build sandbox-safe (ENABLE_USER_SCRIPT_SANDBOXING) para zipar e subir dSYMs — `plugins/luciq-skills/skills/luciq-symbolicate/scripts/add_dsym_upload_phase.rb` · `add_dsym_upload_phase.rb`
✓ Instalador tem modo alternativo que converte skills em steering files do Kiro com inclusion: manual — `bin/install.js` · `writeSteeringFile`
✗ Demais 80+ arquivos são SKILL.md e referências Markdown (catálogos de verificações, glossários, playbooks) sem lógica executável — `plugins/luciq-skills/skills/luciq-verify/references/harness-contract.md` · `harness-contract.md`

### lud1161/codex-review-skill — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. São instruções em prosa para o Claude Code fazer revisão de código, não código que o zylos possa assimilar.
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem; nada compilável — `README.md` · `README`
✓ Metadados de marketplace, apenas empacotamento — `.claude-plugin/marketplace.json` · `marketplace`
✗ Skills definidas apenas como documentos Markdown, sem implementação — `skills/code/SKILL.md` · `SKILL`
✗ Segunda skill (planejamento) também só em Markdown — `skills/plan/SKILL.md` · `SKILL`
✗ Manifesto de distribuição para marketplace de plugins do Claude, não um mecanismo executável — `.claude-plugin/plugin.json` · `plugin`
✗ Página de documentação estática, sem lógica do projeto — `docs/index.html` · `index`

### ludovic33fr/product-ai-toolbox — descartar

- Código: 38 arquivos, 6 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Validador Python que verifica frontmatter YAML de skills e agentes contra JSON Schema e seções obrigatórias no corpo — `scripts/validate_frontmatter.py` · `check_file`
✓ Divisão do frontmatter por delimitadores '---' com parse via yaml.safe_load — `scripts/validate_frontmatter.py` · `split_frontmatter`
✓ Schemas separados para skills e agentes, com campos como name, version semver, status e tools — `scripts/validate_frontmatter.py` · `SKILL_SCHEMA`
✓ Saída de erro com contagem de arquivos reprovados e exit code 1 no CI — `scripts/validate_frontmatter.py` · `main`
✗ Agentes são apenas arquivos Markdown de prompt (backlog-triage, competitive-watcher etc.), sem implementação executável — `agents/competitive-watcher.md` · `inexistente`

### lujiafa/houtu-project-skills — descartar

- Código: 42 arquivos, 8 KB; linguagens: js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um instalador de skills em Markdown para ferramentas externas; o zylos já cobre skills (37.12, 34.8) e não usa esse formato alheio.
- Já no plano: 37.12, 34.8, 34.9 (skills completas, skills geradas e pacotes de método) já cobrem o domínio

✓ CLI Node com comandos install/list que clona o próprio repositório via git sparse-checkout e copia a pasta da skill — `cli/install.js` · `install`
✓ Mapeamento de caminhos de skills para 7 ferramentas de código (claude, codex, opencode, antigravity, cursor, trae, qoder) — `cli/tools.js` · `TOOLS`
✓ Listagem de skills via API do GitHub com fallback gracioso — `cli/list.js` · `list`
✓ Parsing manual de argumentos da CLI sem biblioteca — `cli/cli.js` · `parseArgs`
✓ Skill docs-context composta apenas de templates Markdown (architecture, coding, decision, module, tech-stack) — `skills/docs-context/assets/templates/architecture.md` · `architecture`
✗ Skill houtu-dependencies é só documentação de referência de módulos do Houtu, sem código executável — `skills/houtu-dependencies/references/module-web.md` · `module-web`

### luminik-io/event-outbound-skill — descartar

- Código: 101 arquivos, 104 KB; linguagens: ts 13 arq., mjs 12 arq., cjs 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Extrai contexto de eventos de páginas HTML via JSON-LD, microdata e seletores CSS (JSDOM, Readability, cheerio) — `src/agents/event-scraper.ts` · `scrapeEvent`
✓ Gera cronograma de toques pré/pós-evento como offsets de dias puros e determinísticos — `src/lib/timeline.ts` · `generateTimeline`
✓ Valida toques de outbound contra regras de comprimento, frases banidas e clichês de LLM — `src/agents/sequencer.ts` · `validateTouch`
✓ Detecção de clichês de LLM categorizada em hard-ban e soft-warning sobre blocklist — `src/lib/ruleService.ts` · `findLlmCliches`
✓ Analisador de ICP é stub confesso que ignora a entrada e retorna personas fixas — `src/agents/icp-analyser.ts` · `analyseIcp`
✓ Analisador de persona também é stub confesso com persona fixa, apenas gerando hash de ID — `src/agents/persona-analyser.ts` · `personaAnalyser`
✓ Script da skill apenas despacha comandos de validação para scripts do plugin instalado — `skills/event-outbound/scripts/run.mjs` · `COMMANDS`
✓ Domínio do código é sequência de vendas (canais email/linkedin, CTA, pain angles), não orquestração de agentes — `src/types/index.ts` · `OutreachSequence`

### lunarisnia/conotate — descartar

- Código: 15 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada: é um plugin de skill para Claude Code com um script trivial de recorte de texto por marcadores. O zylos já cobre skills com carregamento progressivo (37.12) e não precisa deste mecanismo.
- Já no plano: 37.12 (skills completas), 34.8/34.9 (skills a partir de CLIs e pacotes de método)

✓ Único arquivo de código do repositório é um script de 1036 bytes que extrai um bloco de texto entre marcadores de comentário; todo o restante (15 arquivos) são docs, specs e SKILL.md — `skills/read-knowledge/scripts/fetch_domain.py` · `fetch_domain`
✓ O script procura um marcador de início no formato '<!-- domain: {slug} -->' e sai com erro e código 1 se não encontrar — `skills/read-knowledge/scripts/fetch_domain.py` · `start_marker`
✓ Exige também um marcador de fechamento '<!-- end:{slug} -->'; se ausente, imprime erro e encerra com sys.exit(1) — `skills/read-knowledge/scripts/fetch_domain.py` · `end_marker`
✓ Tratamento de erro limitado a arquivo inexistente (FileNotFoundError) e contagem de argumentos via sys.argv; sem testes executáveis de lógica além de um teste em Markdown-adjacente — `skills/read-knowledge/scripts/fetch_domain.py` · `sys.argv`
✓ É um plugin de Claude Code (marketplace/plugin em .claude-plugin) com skills em Markdown para leitura de domínios de documentação, não uma biblioteca ou serviço — `skills/read-knowledge/scripts/fetch_domain.py` · `FileNotFoundError`

### luohy15/y-cli — descartar

- Código: 792 arquivos, 125 KB; linguagens: py 545 arq., ts 70 arq., tsx 64 arq., cjs 11 arq., sh 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de direto: o zylos já é Rust e o plano (F27, F35, F15) já cobre gateway MCP com ferramentas aprovadas, redação de segredos e fallback de canais com mais robustez. A ideia de selar sessão MCP antes do efeito colateral (checkpoint pré-call) já está implícita nos itens 35.1/27.3.
- Já no plano: 27.1-27.6 (servidor MCP completo, ferramentas aprovadas), 35.1 (recibos/selos de chamada), 35.10 e 15.8 (canais e fallback), 20.x/daemon

✓ API FastAPI monolítica que registra dezenas de routers (chat, todo, calendário, telegram, mcp, módulos) e monta um dispatcher ASGI de módulos dinâmicos — `api/src/api/app.py` · `module_dispatcher`
✓ Gateway MCP launch-scoped que valida envelope, restringe methods a initialize/ping/tools list+call, exige ferramentas aprovadas por grant e faz redação de segredos (com formas base64/URL-encodadas) na resposta — `agent/src/agent/mcp/gateway.py` · `redact`
✓ Mesmo gateway sela o estado da sessão MCP antes do efeito colateral da chamada (checkpoint antes de call_tool) e re-autoriza o grant após lock de sessão — `agent/src/agent/mcp/gateway.py` · `dispatch`
✓ Gateway de notificação com preferência por canal e fallback ordenado entre WeChat e Telegram, pulando canais indisponíveis — `storage/src/storage/service/gateway.py` · `resolve_order`
✓ Frontend web é um SPA React/TSX com abas de workspace, artefatos de módulos carregados dinamicamente por slug e autorização por lista de módulos — `web/src/App.tsx` · `mountableUiArtifacts`
✓ Worker de chats é um Celery com broker de filesystem local — `worker/src/worker/main.py` · `main`
✓ Rotas de canal expõem send com limite de tamanho e validação de reply_chat por regex, seguindo preferência do usuário — `api/src/api/controller/gateway.py` · `ConfigBody`

### lusha-oss/lusha-mcp-plugin — descartar

- Código: 33 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código: 'Linguagens (bytes de código): nenhuma' e trechos centrais vazios — `README.md` · `nenhum símbolo de código existe no repositório`
✗ É um pacote de plugin/skills em Markdown para Claude/Codex/Cursor/Gemini, não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json (manifesto, sem código)`
✗ Skills são documentos de prospecção de vendas (enriquecer contato, outreach, ICP), sem lógica executável — `skills/prospect/SKILL.md` · `SKILL.md (só Markdown)`
✗ Referências são esquemas e guias em texto, não implementações — `skills/outreach-sequence/references/output-schema.md` · `nenhum`
✗ Configuração de servidor MCP é só um apontador de configuração (mcp.json), sem implementação própria — `mcp.json` · `nenhum`
✗ Licença MIT declarada, mas irrelevante por falta de código aproveitável — `LICENSE` · `nenhum`

### lyzr-cognis/claude-cognis — descartar

- Código: 73 arquivos, 28 KB; linguagens: js 20 arq., cjs 9 arq., sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: a ideia de separar memória pessoal por agente e memória de equipe por repositório (e injetar contexto no início de sessão e por prompt) já é coberta por F22 (memória semântica local), 22.5 e 34.20 (memória em camadas). O código em si é um cliente fino de SaaS, sem motor reaproveitável.
- Já no plano: F22 (22.1-22.5), 34.20, 37.2

✓ CLI salva memória via cliente HTTP do serviço Cognis, exigindo chave de API externa — `src/add-memory.js` · `CognisClient`
✓ Hook SessionStart busca memórias pessoais e de equipe e injeta additionalContext no Claude Code — `src/context-hook.js` · `getRepoAgentId`
✓ Servidor MCP stdio com 8 ferramentas (add/search/get/update/delete/get_context/search_summaries) que apenas chamam a API remota — `src/mcp-server.js` · `McpServer`
✓ Hook UserPromptSubmit pesquisa memórias relevantes por prompt e injeta contexto quando score > 0.5 — `src/prompt-hook.js` · `SKIP_PATTERNS`
✓ Escopo de memória separado entre pessoal (agentId) e equipe (repoAgentId derivado do repositório) — `src/lib/scoping.js` · `getRepoAgentId`
✓ CLI de busca com modos --user/--repo/--both combinando resultados deduplicados — `src/search-memory.js` · `formatSearchResults`
✓ Toda a lógica depende de settings locais com chave LYZR_API_KEY e modo de sessão privada — `src/lib/settings.js` · `isPrivateSession`

### m97chahboun/code-parser-plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada de código reaproveitável; no máximo, ideias de comandos de leitura/índice de código, mas o plano já cobre indexação e inteligência de código via LSP (37.18) e skills (37.12).
- Já no plano: 37.12, 37.18 (parcialmente); nada corresponde diretamente

✓ O repositório é um plugin de prompts para Claude Code, declarado em JSON de plugin, sem nenhum arquivo de código — `.claude-plugin/plugin.json` · `plugin`
✓ Define agentes de prompt em Markdown (code-navigator, code-reviewer), não implementação executável — `agents/code-navigator.md` · `code-navigator`
✗ Comandos são instruções em Markdown (cp-audit, cp-edit, cp-find, cp-index, cp-read, cp-stats), não ferramentas implementadas — `commands/cp-index.md` · `cp-index`
✗ Uma única skill em formato SKILL.md de documentação, sem lógica — `skills/code-parser/SKILL.md` · `SKILL`
✗ Esquema de saída descrito em referência em Markdown, não gerado de código — `skills/code-parser/references/output-schema.md` · `output-schema`
✗ Sem arquivo de licença e com 0 KB de bytes de código por linguagem — `README.md` · `README`

### maartenderammelaere1/php-symfony-toolkit — descartar

- Código: 27 arquivos, 2 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook que lê JSON do stdin, extrai file_path e avisa sobre statements de debug (dd, dump, var_dump) em arquivos PHP — `hooks/scripts/check-debug-statements.sh` · `PATTERNS`
✓ Hook que localiza a raiz do projeto por composer.json e roda php-cs-fixer no arquivo editado — `hooks/scripts/run-php-cs-fixer.sh` · `PROJECT_ROOT`
✓ Definição de hooks do plugin apontando para os scripts bash — `hooks/hooks.json` · `hooks`
✓ Agentes de prompt em Markdown (revisão de código, auditoria de segurança, arquitetura Symfony), sem código executável — `agents/php-code-reviewer.md` · `php-code-reviewer`
✓ Comandos slash em Markdown, só documentação de prompts — `commands/run-tests.md` · `run-tests`
✓ Skills em Markdown com referências de padrões Doctrine, sem lógica — `skills/doctrine-patterns/SKILL.md` · `doctrine-patterns`
✗ Manifesto do plugin Claude Code (.claude-plugin), formato próprio de plugin, não protocolo aberto — `.claude-plugin/plugin.json` · `plugin.json`

### leeroo-ai/kapso — indisponível

repositório inexistente ou privado

### lleukkun/vector-md-plugin — indisponível

repositório inexistente ou privado
