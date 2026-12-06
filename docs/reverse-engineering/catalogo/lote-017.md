# Catálogo — lote 017

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 5 · descartar 45 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [berriai/self-improving-agent](https://github.com/berriai/self-improving-agent) | garimpar | Código TS real e pequeno com laço 'propor → aprovar → abrir PR rascunho' já coberto em essência pelo F37.1, mas com detalhes de portão de aprovação e guardas de diff aproveitáveis |
| 2 | [blake-simpson/belmont](https://github.com/blake-simpson/belmont) | garimpar | Orquestrador CLI real em Go que decide o próximo passo do laço com regras determinísticas antes de consultar a IA, roda ondas paralelas em worktrees com mesclagem e guarda de escopo; mecanismos concretos que o plano cobre só em parte. |
| 3 | [block/buzz](https://github.com/block/buzz) | garimpar | Plataforma Nostr de agentes com ACP real, permission broker, auditoria em cadeia de hash por tenant e contabilidade tri-state de tokens de cache — mecanismos concretos, mas quase todos cobertos (ou planejados) pelo zylos; vale garimpar detalhes pontuais. |
| 4 | [browser-use/browser-harness-js](https://github.com/browser-use/browser-harness-js) | garimpar | Biblioteca TypeScript/MIT de sessão CDP persistente e REPL HTTP que é essencialmente um 'harness de navegador para agentes'; código real e pequeno, mas com mecanismos concretos (detecção de navegador via DevToolsActivePort, codegen de bindings CDP, REPL HTTP /eval) que iluminam itens de navegador/agente do plano, embora em JS e fora do núcleo Rust do zylos. |
| 5 | [buldee/ai-craftsman-superpowers](https://github.com/buldee/ai-craftsman-superpowers) | garimpar | Não é Rust nem gateway de agentes, mas tem código real e maduro de gate de qualidade determinístico, pipeline de fábrica de jobs multiagente e harness de benchmark por outcome que podem informar F37 e a infraestrutura de avaliação do zylos. |
| 6 | [benknightdark/neo-skills](https://github.com/benknightdark/neo-skills) | descartar | É um pacote de skills em Markdown (SKILL.md) com pequenos instaladores JS/Python para CLI de agentes; não há motor, orquestração nem mecanismo em Rust reaproveitável pelo zylos. |
| 7 | [bergside/awesome-design-skills](https://github.com/bergside/awesome-design-skills) | descartar | Repositório sem código: só Markdown (skills de design), imagens PNG e um index.json; nenhuma linha de código executável para reaproveitar. |
| 8 | [bgrgicak/wp-playground-ai-plugins](https://github.com/bgrgicak/wp-playground-ai-plugins) | descartar | Não há código real: é só um pacote de skills/plugins em Markdown para Claude/Gemini no WP Playground, sem nenhum byte de código e sem licença. |
| 9 | [bhanu91221/claude-sfdx-iq](https://github.com/bhanu91221/claude-sfdx-iq) | descartar | Plugin npm para Claude Code focado em Salesforce DX: instala arquivos Markdown de skills/agents/regras e hooks em projetos SFDX; nada de Rust, agentes próprios, gateway ou execução de código, e tudo que poderia servir já está coberto pelo plano. |
| 10 | [bhanu91221/sfdx-iq](https://github.com/bhanu91221/sfdx-iq) | descartar | É um plugin npm de prompts/hooks/agentes em Markdown para Salesforce DX com installer em Node.js; nada de mecanismo de agente/orquestração reaproveitável em Rust. |
| 11 | [bhvbhushan/codeledger](https://github.com/bhvbhushan/codeledger) | descartar | Plugin TypeScript para contabilidade de custos de sessões do Claude Code (e coletores de cline/codex/gemini) em SQLite + MCP + dashboard; código real e testado, mas fora do escopo do zylos. |
| 12 | [bidah/react-native-hifi](https://github.com/bidah/react-native-hifi) | descartar | Coleção de skills/prompts em Markdown para React Native/Expo com plugins de harness de terceiros (Claude/OpenCode/Codex/Gemini); quase sem código real e nada que o plano do zylos não cubra. |
| 13 | [bigkan8/verifiedx-agent-skills](https://github.com/bigkan8/verifiedx-agent-skills) | descartar | Repositório só de empacotamento de skills em Markdown (prompts/referências) para um produto externo chamado VerifiedX, sem código real de agentes; 5 KB de código, 1 script Python de validação de estrutura. |
| 14 | [billogic/harness-designing-plugin](https://github.com/billogic/harness-designing-plugin) | descartar | Não é Rust nem código de runtime: é um plugin de documentação/skills em Markdown para montar harness de agentes (arquivos .md com scripts auxiliares em bash/python), sem mecanismo executável reaproveitável ao zylos. |
| 15 | [bitcraft-apps/spec-first](https://github.com/bitcraft-apps/spec-first) | descartar | É um plugin/metodologia 'spec-first' para Claude Code (bash/bats/markdown), sem código de agente ou orquestração reutilizável pelo zylos. |
| 16 | [blackrock/advisor-center-agent-skills](https://github.com/blackrock/advisor-center-agent-skills) | descartar | Repositório sem nenhum código real (0 bytes de código, nenhum arquivo de código encontrado): são só arquivos Markdown de skills de domínio financeiro (advisor center do BlackRock), sem lógica executável aproveitável. |
| 17 | [blaxel-ai/agent-skills](https://github.com/blaxel-ai/agent-skills) | descartar | Repositório de skills/prompts de onboarding específicos do Blaxel (CLI `bl`, SDK Blaxel, sandboxes microVM deles), sem mecanismo genérico reaproveitável que o plano do zylos ainda não cubra; é conteúdo proprietário de plataforma concorrente, não código de orquestração de agentes. |
| 18 | [blueprint-studio-ai/claude-code-asset-generator](https://github.com/blueprint-studio-ai/claude-code-asset-generator) | descartar | Gerador de artefatos de distribuição de plugin MCP/skills em Python puro (manifests, headers, registry), sem motor de agentes nem mecanismo reaproveitável ao núcleo Rust do zylos. |
| 19 | [bmad-code-org/bmad-method](https://github.com/bmad-code-org/bmad-method) | descartar | Repositório de método/skills em Markdown com ferramentas Python de validação de docs; não há motor executável de agentes, apenas fixtures de eval e checadores de referência, nada reaproveitável ao Rust do zylos. |
| 20 | [bmad-code-org/bmad-method-wds-expansion](https://github.com/bmad-code-org/bmad-method-wds-expansion) | descartar | É essencialmente conteúdo didático de design (843 arquivos, só 10 de código, todos scripts Node de scaffolding de Markdown de specs de UI), sem mecanismo executável útil ao zylos. |
| 21 | [bngesp/jhipster-forge](https://github.com/bngesp/jhipster-forge) | descartar | Não há código real: 22 arquivos só de Markdown e JSON de configuração para plugin do Claude Code, sem nenhuma linguagem de programação (0 bytes de código). |
| 22 | [bob798/ai-skills](https://github.com/bob798/ai-skills) | descartar | Coleção de skills em Markdown com tutoriais e um agendador shell de CLI Claude; nada mecanicamente reaproveitável ao núcleo Rust do zylos e sem licença. |
| 23 | [bobby-beckmann/adversarial-review](https://github.com/bobby-beckmann/adversarial-review) | descartar | Plugin de slash commands e prompts para Claude Code com um shell script que chama o Codex CLI; não é código Rust e o mecanismo (revisão adversarial por agente externo) já está coberto pelo plano. |
| 24 | [bobkeijzer/productivity_pro](https://github.com/bobkeijzer/productivity_pro) | descartar | Não há código real: 9 arquivos, zero bytes de código, apenas Markdown, HTML e JSON de plugin (pacote de skills para Claude) |
| 25 | [boltz-bio/boltz-api-skills](https://github.com/boltz-bio/boltz-api-skills) | descartar | Repositório de skills/docs/plugins de distribuição para a API Boltz (biologia estrutural), sem mecanismo genérico reaproveitável ao zylos; o pouco de código real é um servidor MCP de domínio específico e scripts de empacotamento/release. |
| 26 | [box/box-for-ai](https://github.com/box/box-for-ai) | descartar | Não há código algum: é só documentação/skills em Markdown para integrar o Box via MCP/SDK, sem nada implementado nem reaproveitável. |
| 27 | [box/skills](https://github.com/box/skills) | descartar | Não há nenhum código real: 0 bytes de código, apenas Markdown de skills e JSON de manifesto para integrar o Box (armazenamento em nuvem), nada reaproveitável ao zylos. |
| 28 | [boyter/scc](https://github.com/boyter/scc) | descartar | Contador de linhas de código em Go (scc), ferramenta CLI madura mas sem nenhum mecanismo de agente/orquestração reaproveitável ao zylos |
| 29 | [bradselph/zero-trust-audit-team](https://github.com/bradselph/zero-trust-audit-team) | descartar | Sem nenhum código real: são só arquivos Markdown de prompts/comandos para o Claude Code (plugin), sem mecanismo reutilizável para um projeto Rust. |
| 30 | [bradselph/zero-trust-feature-team](https://github.com/bradselph/zero-trust-feature-team) | descartar | Não há nenhum código real: 23 arquivos, todos Markdown/JSON de configuração (prompts de agentes e comandos do Claude Code), zero bytes de código em qualquer linguagem. |
| 31 | [brainblend-ai/atomic-agents](https://github.com/brainblend-ai/atomic-agents) | descartar | Framework Python de agentes com boa engenharia (testes, MCP, tracing OpenTelemetry), mas é Python/Pydantic e todo mecanismo relevante já está coberto pelo plano do zylos; nada em Rust aproveitável diretamente. |
| 32 | [brainit-consulting/dreamforgesoftwareagentskills](https://github.com/brainit-consulting/dreamforgesoftwareagentskills) | descartar | Não há código de agentes: o repositório é só skills em Markdown para Claude Code (checklists/prompts), um script de instalação via curl e um app demo Next.js de newsletter para marketing. |
| 33 | [brainrot-creations/socials-claude-code-plugin](https://github.com/brainrot-creations/socials-claude-code-plugin) | descartar | Coleção de plugins MCP em JavaScript para serviços de consumo (AMC, Luma, MTA, OpenAI) e delegação a CLIs (codex, Cursor via ACP); mecanismos já cobertos pelo plano do zylos e fora do escopo Rust. |
| 34 | [breezeware-os/breezeware-claude-plugins](https://github.com/breezeware-os/breezeware-claude-plugins) | descartar | Coleção de skills/hooks em Markdown e bash para o Claude Code, sem Rust e sem mecanismo reaproveitável para o zylos; sem licença. |
| 35 | [briannaworkman/dev-squad-plugin](https://github.com/briannaworkman/dev-squad-plugin) | descartar | Não há nenhum código: só arquivos Markdown de prompts de subagentes e um comando para Claude Code, sem mecanismo reaproveitável em Rust. |
| 36 | [brightdata/skills](https://github.com/brightdata/skills) | descartar | Repositório é essencialmente documentação/tutorial de skills para os serviços pagos da Bright Data, com poucos scripts utilitários acoplados a esse serviço — nada de mecanismo genérico que o plano do zylos ainda não cubra. |
| 37 | [brilliantdirectories/brilliant-directories-mcp](https://github.com/brilliantdirectories/brilliant-directories-mcp) | descartar | MCP vertical específico da API SaaS do Brilliant Directories: quase tudo é documentação de endpoints e skills de conteúdo; o pouco código real (validação zod, checagens de drift) não traz mecanismo genérico que o plano não cubra. |
| 38 | [browser-use/benchmark](https://github.com/browser-use/benchmark) | descartar | É um runner de benchmark público de agentes de navegador (Python), sem mecanismo de agente reutilizável em Rust e sem licença; nada que o plano não cubra ou aproveite. |
| 39 | [browser-use/plugins](https://github.com/browser-use/plugins) | descartar | Repositório sem nenhum código real: 24 arquivos, 0 bytes de código, apenas JSONs de marketplace/manifestos e Markdown de skills — é um pacote de distribuição de plugins/skills para Claude/Cursor/Grok/QA, não uma implementação. |
| 40 | [browserless/claude-plugin](https://github.com/browserless/claude-plugin) | descartar | Não há código real: são só arquivos de configuração JSON, ícone e 9 SKILL.md de documentação (skills que empacotam a API do browserless para o Claude), zero bytes de código em nenhuma linguagem e sem licença. |
| 41 | [builderz-labs/mission-control](https://github.com/builderz-labs/mission-control) | descartar | Dashboard Next.js/TypeScript de orquestração de agentes; código real, mas todas as funcionalidades relevantes já estão cobertas pelas fases do zylos e a pilha (TS/React) não é reaproveitável num projeto Rust. |
| 42 | [buildinternet/releases-cli](https://github.com/buildinternet/releases-cli) | descartar | CLI em TypeScript para consultar e administrar um serviço de changelogs/indexação de releases (releases.sh); não é orquestração de agentes e nada do mecanismo é reaproveitável em Rust no zylos. |
| 43 | [buildkite/skills](https://github.com/buildkite/skills) | descartar | Repositório de documentação/skills em Markdown para o CI Buildkite; o único código real é um gerador Python de arquivos de steering a partir de SKILL.md, sem mecanismo reaproveitável ao zylos. |
| 44 | [buildshipgrowrepeat/nextjs-sanity-blog-skill](https://github.com/buildshipgrowrepeat/nextjs-sanity-blog-skill) | descartar | Não há código real: só arquivos de documentação/skill (Markdown e JSON) para criar blog Next.js+Sanity, nada reaproveitável ao zylos. |
| 45 | [builtform/launchpad](https://github.com/builtform/launchpad) | descartar | É um plugin de scaffolding/prompts para Claude Code (Python/TypeScript/markdown), não código Rust de agentes; mecanismos (sentinel, bootstrap, scaffold) não são reaproveitáveis ao zylos e o plano já cobre esse espaço (F37.2, F37.13, F38). |
| 46 | [bunsdev/claudeception](https://github.com/bunsdev/claudeception) | descartar | Sem código real: é só Markdown de skill/documentação e um shell script que imprime um lembrete de avaliação, sem mecanismo executável reutilizável. |
| 47 | [burnsbert/claude-arcanum](https://github.com/burnsbert/claude-arcanum) | descartar | Coleção de prompts/skills em Markdown para Claude Code mais um gerenciador Electron desse acervo; é conteúdo e UI de marketplace, sem mecanismo de orquestração reaproveitável ao núcleo Rust do zylos. |
| 48 | [bytedance-seed/m3-agent](https://github.com/bytedance-seed/m3-agent) | descartar | Código real, mas é um pipeline Python de memorização multimodal de vídeo (rostos/voz/memória em grafo) voltado a benchmark de QA, sem relação com agentes de IA em Rust nem com o gateway/CLI/cockpit do zylos |
| 49 | [c4milo/node-webkit-agent](https://github.com/c4milo/node-webkit-agent) | descartar | Proxy legado do protocolo DevTools do WebKit para depurar/perfilar processos Node.js em 2013-2014 (JS + addons C++ do V8), sem qualquer relação com agentes de IA, orquestração, MCP/ACP ou gateway de modelos, e sem licença declarada. |
| 50 | [cadbuildr/cadbuildr-ai-plugin](https://github.com/cadbuildr/cadbuildr-ai-plugin) | descartar | Não há código real: o repositório é só Markdown de skills, JSONs de manifest e um .mcp.json, sem nenhum byte de código em nenhuma linguagem. |

## Detalhe por repositório

### berriai/self-improving-agent — garimpar

- Código: 18 arquivos, 33 KB; linguagens: ts 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O fluxo proposta-em-JSON + guarda de snippet único + portão de aprovação antes do apply serve de referência para o item 37.1 (zylos cuidando dos próprios PRs) e dialoga com 37.5 (checkpoints/reverter). A ideia de risco declarado low/medium/high na proposta e callback de política antes de aplicar pode alimentar o portão do laço do agente (F14/34.18). Como é TypeScript e o zylos é Rust, o valor é conceitual, não de dependência.
- Já no plano: 37.1, 37.3, 37.5, 34.18

✓ Biblioteca exporta ferramentas write_improvement_proposal e apply_proposal que o agente usa para editar o próprio código-fonte via PR — `src/tools.ts` · `feedbackTools`
✓ A aplicação clona o repositório, garante limpeza do clone em cache (fetch/reset/prune de branches), cria branch, commita e abre PR rascunho pela API REST do GitHub — `src/apply.ts` · `applyProposal`
✓ Guarda de integridade: o originalSnippet deve aparecer exatamente uma vez no arquivo alvo ou a aplicação falha — `src/apply.ts` · `ensureClone`
✓ Portão de aprovação explícita: apply_proposal exige userConfirmedInThisMessage=true e ainda passa por callback de política onBeforeApply que pode rejeitar — `src/tools.ts` · `onBeforeApply`
✓ Propostas são persistidas como JSON com id aleatório URL-safe e validação de campos ao recarregar — `src/proposal.ts` · `saveProposal`
✓ Proposta tipada com campo de risco low/medium/high e motivo, injetada no corpo do PR — `src/proposal.ts` · `Proposal`
✓ Autenticação git com PAT via cabeçalho HTTP efêmero, sem persistir o token no .git/config — `src/apply.ts` · `execGitWithAuth`
✓ Integrações prontas como ferramentas MCP in-process do Claude Agent SDK e do pi-agent-core — `src/claude.ts` · `createFeedbackTools`

### blake-simpson/belmont — garimpar

- Código: 236 arquivos, 143 KB; linguagens: go 31 arq., sh 7 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviriam três mecanismos: as regras determinísticas de decisão do laço com fallback para IA (barato e testável, complementa 34.22 e 37.9), a guarda de escopo que reverte mudanças fora do escopo do marco, e o consumo único de steering por execução. O isolamento por worktree com ondas paralelas e mesclagem já tem parciais no plano.
- Já no plano: Parcial: 37.13, 37.15, 34.3, 34.22, 35.5, 32.10 cobrem subagentes, worktrees, coordenação no mesmo repositório e check-ins do coordenador; as regras determinísticas de laço, a guarda de escopo e o steering de consumo único não têm item equivalente.

✓ Laço automático decide a próxima ação por regras determinísticas (~80% dos casos) e só chama a IA quando as regras não decidem, com detecção de laço preso e pausa — `cmd/belmont/auto_decide.go` · `decideLoopActionSmart`
✓ Laço de execução lê estado do PROGRESS.md, aplica guardas duras, executa ação via CLI headless de ferramenta (claude/codex/gemini etc.) e grava histórico com SHA antes/depois — `cmd/belmont/auto_loop.go` · `runLoop`
✓ Executa marcos em ondas paralelas com isolamento por worktree git, mesclagem de volta ao ramo principal e preservação para retomada após falha/interrupção — `cmd/belmont/auto_parallel.go` · `runAutoParallel`
✓ Guarda de escopo tira um retrato do PROGRESS.md antes da ação e reverte mudanças de estrutura fora do escopo do marco; verificação de evidência roda depois de cada ação — `cmd/belmont/auto_loop.go` · `runScopeGuard`
✓ Detecção de monorepo (turborepo, nx, cargo, go etc.) e de workspaces com sinais de consumo de .env, usada para configurar ambiente dos worktrees — `cmd/belmont/main.go` · `monorepoType`
✓ Classificação pós-ação compara SHA pré/pós para saber o tipo de trabalho e quantos arquivos mudaram; mudanças só de documentação pulam a verificação — `cmd/belmont/auto_loop.go` · `classifyChanges`
✓ Suporte a camadas de modelo por agente (low/medium/high) com resolução de flags por ferramenta e fallback para modelos locais em ~/.belmont/local-llms.json — `cmd/belmont/main.go` · `modelTierConfig`
✓ Injeção de direção do usuário (steering) consumida uma única vez por execução do agente, antes do shell-out, evitando repetir a mesma instrução em iterações do marco — `cmd/belmont/auto_loop.go` · `consumePendingSteering`

### block/buzz — garimpar

- Código: 7331 arquivos, 719 KB; linguagens: rs 1245 arq., ts 1053 arq., dart 841 arq., tsx 763 arq., swift 96 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Detalhes para F25.2/F37.7 (contabilidade de tokens de cache com estado envenenável), para o 16.8 (cadeia de hash por tenant na auditoria) e para o guard de turno vazio/steer do F35.10. O resto — relay Nostr, huddle de áudio, NIP-FI — não serve.
- Já no plano: 25.2, 37.7 (cache de prompt), 16.8 (audit-log), 35.10 (preempção), 27.15-27.28 (ACP), F14/F15 (permissões e aprovação)

✓ Runtime de agente ACP compartilhado: monta contexto de prompt (base_prompt.md, MCP servers, timeout por turno, permission_mode) e recursos de inicialização de pool de agentes via subcomando configurável — `crates/buzz-acp/src/runtime.rs` · `AgentRuntime`
✓ Broker de permissões de ferramentas MCP com admissão process-wide, id allocation e cleanup abort-safe; toda chamada LLM de ferramenta passa por autorização antes de executar — `crates/buzz-agent/src/agent.rs` · `RunCtx`
✓ Contabilidade de tokens tri-state (Unseen/Exact/Poisoned) por sessão para input, output, tokens de cache lidos e escritos, para precificar cada rodada à taxa de cache — `crates/buzz-agent/src/lib.rs` · `Session`
✓ Auditoria tamper-evident por comunidade: cadeia de hash SHA-256 por (community_id, seq), com identity do tenant dobrada no hash e serialização por advisory lock do Postgres — `crates/buzz-audit/src/lib.rs` · `AuditService`
✓ Auth NIP-42/NIP-98 com replay guard atômico por comunidade, rate limiting por usuário/IP e escopos; AuthContext carrega scopes e pubkey do dono do agente — `crates/buzz-auth/src/lib.rs` · `Nip98ReplayGuard`
✓ Guarda de resposta: detecta turno terminando sem publicação (is_reply_shaped via sufixo __shell e comando) e injeta lembrete sintético como resultado de ferramenta — `crates/buzz-agent/src/agent.rs` · `is_reply_shaped`
✓ Steer de meio de turno: mensagens enfileiradas via canal mpsc são drenadas nas fronteiras de rodada e anexadas ao histórico como turnos de usuário sem reiniciar o turno — `crates/buzz-agent/src/agent.rs` · `steer`
✓ Recuperação de erros do provedor: remove blocos de imagem rejeitados preservando o par tool-call/tool-result e injeta mensagem de recuperação em truncamento por limite de tokens — `crates/buzz-agent/src/agent.rs` · `replace_unsupported_images`

### browser-use/browser-harness-js — garimpar

- Código: 33 arquivos, 668 KB; linguagens: ts 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão do codegen de bindings CDP a partir dos protocol.json e a conexão por DevToolsActivePort (que evita sondar /json) seriam referência direta para o navegador do desktop (F19.G) e para skills de navegador (35.9, 34.24); o REPL HTTP /eval com estado persistente é um modelo para o terminal vivo de agentes de terceiros (32.13). Não há código Rust aproveitável diretamente — é garimpo de técnica, não de dependência.
- Já no plano: Parcial: navegador/skills aparecem em F19.G, 32.14, 35.9, 34.24 e skills em 37.12; a técnica de conexão via DevToolsActivePort e o REPL HTTP persistente não estão cobertos explicitamente.

✓ Gera bindings TypeScript tipados para todos os domínios do CDP (comandos, params, returns) a partir de browser_protocol.json e js_protocol.json, emitindo bindDomains(transport) — `sdk/gen.ts` · `bindDomains`
✓ Sessão CDP persistente sobre um único WebSocket com flatten:true, injetando sessionId do target ativo em cada chamada — `sdk/session.ts` · `Session`
✓ Detecta navegadores Chromium em execução lendo o arquivo DevToolsActivePort dos diretórios de perfil e ordena por mtime para escolher o mais recente — `sdk/session.ts` · `detectBrowsers`
✓ Constrói a URL WebSocket a partir de port+path do DevToolsActivePort com retry por até 30s, cobrindo Chrome 144+ que não serve /json/version — `sdk/session.ts` · `readDevToolsActivePort`
✓ REPL HTTP em 127.0.0.1:9876 com /eval (JS cru com top-level await), /health e /quit, mantendo estado global entre requisições — `sdk/repl.ts` · `runSnippet`
✓ Espera por evento CDP específico com predicado e timeout (usável para navegação/rede), com cancelamento do listener — `sdk/session.ts` · `waitFor`
✓ Lista targets de página reais filtrando chrome:// e devtools:// via Target.getTargets em vez do endpoint HTTP /json — `sdk/session.ts` · `listPageTargets`
✓ Pasta interaction-skills com instruções por tarefa de interação (cookies, iframes, shadow-dom, uploads), formato de skill em SKILL.md — `SKILL.md` · `Session`

### buldee/ai-craftsman-superpowers — garimpar

- Código: 961 arquivos, 97 KB; linguagens: sh 99 arq., py 66 arq., php 42 arq., ts 21 arq., mjs 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O harness de benchmark por outcome com checks ocultos e self-test anti-oráculo serve de referência para os evals do zylos (22.6, 26.7, 31.9); o gate determinístico com baseline/ratchet e recusa de veredito falso-positivo inspira o portão do assimilador (34.4) e o detector de simulação (13.5); o export da doutrina por host se relaciona com ZYLOS.md/AGENTS.md (37.2). O pipeline da factory não é reaproveitável direto pois o plano já cobre coordenação de agentes em F31/37.15.
- Já no plano: 37.1, 37.2, 37.12, 37.13, 34.4, 34.18, 13.5, 22.6, 26.7; rodada F38 (obra/superpowers) já lista linha semelhante

✓ Benchmark de outcome que roda o agente headless por tarefa em repositório-semente, com dois braços (bare vs. plugin) e pontuação por checks ocultos que o agente não vê, com self-test usando stand-in para evitar vazamento do oráculo — `benchmarks/outcome/run.sh` · `_run_task`
✓ Spine determinístico de orquestração multiagente: CLI de factory com comandos init/queue/create/step/resync/feedback/reject, estados de job, worktrees, slots e fusão de branch entregue — `packs/factory/scripts/factorylib/cli.py` · `Pipeline`
✓ Quality gate standalone em bash que roda sem Claude Code, com exit codes 0/1/2 e recusa a dar veredito limpo quando uma biblioteca do motor falta (no verdict is not a clean verdict) — `ci/craftsman-ci.sh` · `_ci_source_engine`
✓ Exportação da doutrina de regras como bloco delimitado em AGENTS.md/Cursor/Copilot, com splice que preserva o resto do arquivo byte a byte e recusa marcadores órfãos ou duplicados — `ci/doctrine_splice.py` · `spliced`
✓ Projeção dos agentes Markdown como role files TOML para o Codex, com substituição de variável de host, sha256 de proveniência e proteção contra escrever através de symlink — `ci/agent_roles.py` · `render`
✓ Instalação de git hooks pre-commit/pre-push que reusam o mesmo motor do CI e fazem fallback ao binário mais novo quando o plugin muda de caminho — `ci/git-hooks.sh` · `git_hooks_install`
✓ Baseline/ratchet estrutural: fotografa as violações existentes uma única vez, com --re-baseline exigindo --reason e recusa de marcação silenciosa — `ci/craftsman-ci.sh` · `_photograph_into`
✓ Medição de custo e resultado por job (custo USD, confiança, round-trips corrigidos por humano) gravada para proporções de calibração — `packs/factory/scripts/factorylib/cli.py` · `_measure`

### benknightdark/neo-skills — descartar

- Código: 213 arquivos, 39 KB; linguagens: py 8 arq., js 6 arq., vue 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada além de inspiração editorial: o formato SKILL.md/evals e o validador de frontmatter tangenciam os itens 37.12 (skills completas) e 32.9 (integridade de skills) do plano, que já são mais ambiciosos. Os instaladores multi-agente (claude/codex/copilot) não agregam ao gateway/CLI do zylos.
- Já no plano: 37.12, 37.13, 32.9, F33/F38 (skills) já cobrem o terreno

✓ Instalador que copia o diretório de skills para ~/.gemini/antigravity-cli/skills, apenas cp recursivo com filtro — `bin/install-skills.js` · `main`
✓ Instalador de prompts de sistema que anexa/remover conteúdo entre marcadores HTML em CLAUDE.md/AGENTS.md etc. — `bin/install-system-instructions.js` · `installForAgent`
✓ Registry de prompts de sistema como strings exportadas (co-founder, git-commit, fact-check, minimal-output) — `bin/_system-instructions.js` · `INSTRUCTIONS`
✓ Mapa de caminhos de configuração por agente (claude, copilot, codex, agy) para instalação de skills/instruções — `bin/_utils.js` · `AGENTS`
✓ Validador estático de estrutura e frontmatter de SKILL.md (nome, descrição disparo-orientada, chaves suportadas) — `scripts/check-skills-syntax.py` · `validate_skill`
✓ Leitor não interativo de git diff e arquivos em JSON para revisão por agente — `skills/neo-code-review/scripts/git-diff-reviewer.py` · `get_working_tree_diff`
✓ Validador de relatório de requisitos em Markdown (seções obrigatórias e contagem de itens) — `skills/neo-clarification/scripts/validate-requirements.py` · `validate_markdown`
✗ ~40 skills são Markdown + templates (dotnet, rust, python, vue, rabbitmq, opentelemetry etc.), sem lógica executável além dos scripts utilitários — `skills/neo-harness/SKILL.md` · `SKILL.md`

### bergside/awesome-design-skills — descartar

- Código: 215 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada no nível de código. No máximo, os SKILL.md poderiam inspirar o formato de skills de design do item 37.12, mas isso é conteúdo de prompt, não mecanismo reaproveitável.
- Já no plano: 37.12 (skills completas) e 34.9 cobrem a mecânica de skills; nada deste repo adiciona além disso

✗ A árvore não contém nenhum arquivo de código-fonte (bytes de código: nenhuma); só .md, .png e .json — `skills/index.json` · `index`
✗ Repositório é uma coleção de 'skills' de design em Markdown com par SKILL.md/DESIGN.md por estilo (ex.: shadcn, bento, glassmorphism) — `skills/shadcn/SKILL.md` · `SKILL.md`
✗ Arquivo .DS_Store presente, indicando conteúdo de repositório de assets/documentos, não de projeto — `skills/.DS_Store` · `.DS_Store`
✗ Exemplos do registro são apenas capturas de tela PNG de estilos de marketing — `registry-examples/shadcn-marketing.png` · `shadcn-marketing.png`
✗ Sem trechos de código centrais: a análise do resumo informa '(nenhum arquivo de código encontrado)' — `README.md` · `README.md`
✗ Licença MIT num repositório só de documentação/imagens — `LICENSE` · `LICENSE`

### bgrgicak/wp-playground-ai-plugins — descartar

- Código: 18 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código; os 'arquivos centrais' retornam vazio e as linguagens em bytes de código são 'nenhuma'. — `README.md` · `(nenhum símbolo — sem código)`
✗ Skills definidas apenas como documentos Markdown, sem implementação executável. — `wp-playground/skills/wp-playground/SKILL.md` · `(nenhum símbolo — sem código)`
✗ Distribuição como plugin de marketplace do Claude Code, não como biblioteca ou serviço. — `.claude-plugin/plugin.json` · `(nenhum símbolo — sem código)`
✗ Extensão para Gemini declarada só por configuração JSON. — `gemini-extension.json` · `(nenhum símbolo — sem código)`
✗ Referências de documentação (blueprints, comandos de CLI, debugging) em Markdown, não lógica de programa. — `wp-playground/skills/wp-playground/references/blueprints.md` · `(nenhum símbolo — sem código)`
✗ Fluxos de GitHub Actions apenas para validar/sincronizar os plugins, sem lógica de agentes reaproveitável. — `.github/workflows/validate-plugin.yml` · `(nenhum símbolo — sem código)`

### bhanu91221/claude-sfdx-iq — descartar

- Código: 248 arquivos, 45 KB; linguagens: js 47 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: diagnóstico de ambiente (17.8, 27.14), catálogo de skills por índice de tokens (34.21, 37.12, 25.2), ganchos do laço do agente (37.3) e integridade de plugins/skills (32.9, 35.4) já cobrem tudo que seria aproveitável

✓ CLI 'csiq' que só despacha subcomandos (install, doctor, repair, pick, tokens) para scripts Node existentes — `scripts/csiq.js` · `COMMANDS`
✓ Diagnóstico de ambiente por shell (sf --version, git --version, configs de org) apenas com execSync e contagem de pass/warn/fail — `scripts/doctor.js` · `check`
✓ Estimador grosseiro de tokens (content.length/4) usado para anotar frontmatter de skills/agents e gerar index.md de catálogo — `scripts/estimate-tokens.js` · `estimateTokens`
✓ Instalador que copia arquivos de perfil (manifests/*.json) para .claude/ do projeto-alvo, sem lógica de agente — `scripts/install-apply.js` · `copyFile`
✓ Dry-run que só verifica existência de arquivos resolvidos de um manifest — `scripts/install-plan.js` · `resolvers`
✓ Seletor interativo de componentes por readline que monta um manifest JSON com contagem de tokens — `scripts/pick.js` · `runPicker`
✓ Descoberta de componentes lendo diretórios de agents/commands/hooks por extensão de arquivo — `scripts/list-installed.js` · `discoverComponents`
✓ Hooks são arquivos JSON e scripts de lint/scan de Apex/LWC/SOQL executados por CLI, não um laço de governança de agente — `scripts/hooks/post-edit-governor-scan.js` · `governor-scan`

### bhanu91221/sfdx-iq — descartar

- Código: 248 arquivos, 45 KB; linguagens: js 47 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada: é empacotamento de prompts e hooks específicos de Salesforce (Apex/LWC/SOQL) para o Claude Code, sem motor de execução, orquestração ou memória em Rust.
- Já no plano: não

✓ CLI de entrada do plugin apenas despacha subcomandos de instalação/status para outros scripts Node, sem lógica de agentes — `scripts/csiq.js` · `COMMANDS`
✓ Diagnóstico de ambiente roda binários externos (sf CLI, git, npm) via execSync e imprime veredictos pass/warn/fail — `scripts/doctor.js` · `tryExec`
✓ Instalador copia arquivos Markdown/JSON de agentes, skills e hooks para o diretório .claude do projeto alvo — `scripts/install-apply.js` · `copyFile`
✓ Dry-run que só verifica a existência dos arquivos de componentes de um perfil de manifesto — `scripts/install-plan.js` · `resolvers`
✓ Estimativa de tokens por heuristicas de tamanho (content.length/4) para skills e agentes em Markdown, sem nada executável — `scripts/estimate-tokens.js` · `estimateTokens`
✓ Seletor interativo que monta um manifesto JSON de componentes escolhidos pelo usuário — `scripts/pick.js` · `runPicker`
✓ Agents/commands são arquivos .md de prompts (ex.: agents/security-auditor.md, commands/code-review.md), não código com comportamento — `agents/security-auditor.md` · `security-auditor`

### bhvbhushan/codeledger — descartar

- Código: 104 arquivos, 25 KB; linguagens: ts 44 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Apenas a ideia de contabilizar custo de tokens por execução/ferramenta e orçamento, que o zylos já cobre melhor no item 35.2 (gasto aprovado e contabilizado em código) e nas cotas por tenant (16.7). O código em si é TypeScript, preso a formatos de dados do Claude Code/Cline/Codex/Gemini, sem mecanismo transferível.
- Já no plano: 35.2, 16.7, 25.2

✓ Servidor MCP em stdio que registra ferramentas de custo (uso, modelo, projeto, skill, orçamento) e faz scan periódico das sessões a cada 5 minutos — `src/index.ts` · `McpServer`
✓ Classificador heurístico de categoria de sessão por perfil de ferramentas (generation, debugging, devops, review, planning, mixed) — `src/classifier/categorize-session.ts` · `categorizeSession`
✓ Interface Collector com findDataFiles/validateFormat/parseFile para ler dados locais de outras CLIs de agente — `src/collectors/types.ts` · `Collector`
✓ Coletor que lê api_conversation_history.json do Cline e grava sessões com tokens/custo no SQLite — `src/collectors/cline-collector.ts` · `ClineCollector`
✓ Coletor de sessões JSONL do Codex CLI com cálculo de custo via tabela de preços — `src/collectors/codex-collector.ts` · `CodexCollector`
✓ Dashboard local em Hono servindo HTML/CSS/JS estáticos e rotas de API sobre o mesmo banco — `src/dashboard/server.ts` · `registerApiRoutes`
✓ CLI mínima que só inicia o dashboard ou mostra versão/ajuda — `src/cli.ts` · `command`
✓ Estado de sincronização por arquivo marca 'format_changed' quando o formato do provedor muda — `src/collectors/codex-collector.ts` · `sync_state`

### bidah/react-native-hifi — descartar

- Código: 254 arquivos, 34 KB; linguagens: js 3 arq., sh 3 arq., cjs 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial. O único mecanismo genérico — servir mockups HTML com eventos do usuário via WebSocket para o agente ver escolhas — é uma variação do que as fases de cockpit/cartões de aprovação (F15, F23, 31.5) já cobrem melhor em Rust; o resto são skills específicas de React Native/Expo.
- Já no plano: F15 (15.3, 15.8), F23 (23.5, 23.9), 31.5, 37.12 (skills)

✓ Servidor de brainstorm em Node zero-dependência implementa WebSocket RFC 6455 à mão (frames, ping/pong, masking) e serve HTML de telas com recarga ao vivo — `skills/brainstorming/scripts/server.cjs` · `decodeFrame`
✓ O agente empurra telas HTML para o servidor e recebe eventos de clique do usuário via WebSocket, gravados num arquivo de eventos em JSONL — `skills/brainstorming/scripts/server.cjs` · `handleMessage`
✓ Cliente injetado nas páginas captura cliques em elementos com data-choice e faz fila de eventos com reconexão — `skills/brainstorming/scripts/helper.js` · `sendEvent`
✓ Script de ciclo de vida do servidor em bash detecta Windows/Git Bash e ambientes que matam processos em background, com fallback para foreground — `skills/brainstorming/scripts/start-server.sh` · `FORCE_BACKGROUND`
✓ Plugin do OpenCode injeta o conteúdo de uma SKILL.md no system prompt via transform e mapeia nomes de ferramentas (TodoWrite→todowrite) — `.opencode/plugins/react-native-hifi.js` · `ReactNativeDrillPlugin`
✓ Utilitário TypeScript de espera por eventos de thread com polling, exemplo isolado de depuração de testes flaky — `skills/systematic-debugging/condition-based-waiting-example.ts` · `waitForEventCount`
✓ Bissecção em bash que roda testes um a um para descobrir qual teste cria estado/arquivo indesejado — `skills/systematic-debugging/find-polluter.sh` · `POLLUTION_CHECK`
✓ Repositório é essencialmente skills em Markdown (React Native, Expo, migração, profiling) com testes em shell, sem biblioteca reutilizável — `tests/skill-triggering/run-all.sh` · `run-test.sh`

### bigkan8/verifiedx-agent-skills — descartar

- Código: 120 arquivos, 5 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Único código executável é um validador de estrutura do próprio repositório, que só checa existência de arquivos e JSONs de manifestos — `scripts/validate_repo.py` · `_validate_plugin_skill_bundle`
✓ O script apenas valida frontmatter de arquivos .md de skills (nome, descrição), sem qualquer lógica de agente — `scripts/validate_repo.py` · `_validate_skill`
✓ As 'skills' são documentos de instrução para instalar/verificar o produto externo VerifiedX, não implementações — `skills/install-verifiedx/SKILL.md` · `install-verifiedx`
✓ Conteúdo é duplicado em quatro cópias idênticas (skills/, plugins/verifiedx/, claude/verifiedx/, cursor/verifiedx/), apenas empacotado para marketplaces diferentes — `plugins/verifiedx/skills/install-verifiedx/SKILL.md` · `install-verifiedx`
✓ Validação de marca do plugin é feita com strings literais no script — `scripts/validate_repo.py` · `main`
✗ Manifestos JSON só declaram nomes e caminhos dos plugins, sem implementação — `claude/verifiedx/.claude-plugin/plugin.json` · `plugin.json`

### billogic/harness-designing-plugin — descartar

- Código: 220 arquivos, 63 KB; linguagens: sh 4 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: não há Rust, daemon, gateway, MCP cliente/servidor nem execução de agentes — é conteúdo de contexto (skills/rubrics em Markdown) para humanos montarem harnesses. No máximo as rubrics (ex.: skill-quality) poderiam inspirar texto de skills do item 37.12, mas isso já está coberto pelo plano.
- Já no plano: 37.12 (skills completas) e 37.2 (instruções de projeto em arquivo) já cobrem o que o repo sugere; 27.x cobre MCP de verdade

✓ Script de release que só faz bump de versão nos manifests e tag git — automação de publicação, nada de agentes — `scripts/release.sh` · `release.sh`
✓ Calcula hash SHA-256 determinístico de plano para protocolo de adoção de regras; utilitário bash/jq isolado — `skills/hd-maintain/scripts/compute-plan-hash.sh` · `compute-plan-hash.sh`
✓ Verifica orçamento de linhas de arquivos sempre carregados e SKILL.md, emitindo JSON de violações; é checagem de docs, não runtime — `skills/hd-review/scripts/budget-check.sh` · `budget-check.sh`
✓ Detector em Python que faz probe de diretórios de harness (.claude, .agent, .windsurf) e de configs MCP em JSON, gerando relatório de setup — `skills/hd-setup/scripts/detect.py` · `detect.py`
✓ Detectores de servidores MCP lendo .mcp.json/.cursor/mcp.json apenas por nome, sem cliente nem transporte — `skills/hd-setup/scripts/detect.py` · `detect_mcp_servers`
✓ Shim de compatibilidade que só delega ao detect.py — `skills/hd-setup/scripts/detect-mode.sh` · `detect-mode.sh`
✗ Plugin empacotado para Claude/Codex/Cursor, sem código Rust; conteúdo é quase todo Markdown (skills, rubrics, agentes como .md) — `.claude-plugin/plugin.json` · `plugin.json`

### bitcraft-apps/spec-first — descartar

- Código: 126 arquivos, 28 KB; linguagens: sh 18 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Adaptadores de hook Stop do Claude que rodam validadores e bloqueiam a parada com decisão 'block' — `hooks/validate-implementation.sh` · `stop_hook_active`
✓ Segundo hook idêntico que valida a especificação no diretório .sf antes de permitir o Stop — `hooks/validate-spec.sh` · `stop_hook_active`
✓ Scanner awk que detecta asserções [[ ]] não-finais em corpos de teste bats, que falham silenciosamente — `scripts/check-bats-assertions.sh` · `scan_file`
✓ Verifica via git ls-files -s que cada script .sh rastreado está com modo executável 100755 no índice — `scripts/check-script-permissions.sh` · `100755`
✓ Valida que symlinks de skills não apontam para fora da própria pasta da skill — `scripts/check-skill-links.sh` · `dir_canon`
✓ Detecta bump de versão entre branch base e HEAD e valida CHANGELOG e semver — `scripts/check-version-changes.sh` · `detect_version_changes`
✓ Classifica arquivos alterados para exigir (ou não) bump de versão, com saída para GitHub Actions — `scripts/check-version-requirements.sh` · `analyze_changes`
✓ Sincroniza a versão do plugin entre VERSION, plugin.json e marketplace.json — `scripts/check-version-sync.sh` · `check_version`

### blackrock/advisor-center-agent-skills — descartar

- Código: 37 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Conteúdo são skills em Markdown para um assistente financeiro, com referências de design tokens e rendering, não implementações — `skills/ac360-capability-router/SKILL.md` · `references/design-tokens.md`
✓ Skills cobrem domínio de wealth management (portfólio, impostos, projeções), sem relação com gateway de modelos, sandbox, MCP ou orquestração de agentes — `skills/tax-and-capital-gains-analysis/SKILL.md` · `references/components.md`
✗ Árvore não contém nenhum arquivo de código (Rust, Python, JS etc.); só .md, .json de configuração e metadados de plugin Claude — `README.md` · `skills/ac360-capability-router`
✗ A estrutura é um plugin Claude (.claude-plugin) com templates de GitHub, sem motor de agentes próprio — `.claude-plugin/plugin.json` · `.github/workflows/dco.yml`
✗ Sumário confirma: 37 arquivos, tamanho 0 KB, linguagens nenhuma, trechos de código central ausentes — `LICENSE` · `Apache-2.0`

### blaxel-ai/agent-skills — descartar

- Código: 85 arquivos, 86 KB; linguagens: mjs 9 arq., py 2 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Apenas ideias de borda: o teste do workflow de publicação com fixture do `gh` e os limites anti-tar-bomb do skills_bundle.py poderiam inspirar detalhes do 32.9/35.4, mas nada disso é mecanismo novo para o zylos. O grosso é skill de CLI de terceiros.
- Já no plano: 32.9 e 35.4 (integridade/assinatura de skills, verificação SHA-256) já cobrem o que de aproveitável há aqui; o resto não

✓ Verificador que só confere regras de segurança textual nas skills (inventário de operações destrutivas idêntico entre skills, seção 'Deleting resources' presente), sem execução de agentes — `scripts/verify-delete-safety.mjs` · `INVENTORY`
✓ Construtor/validador de bundle tar.gz de skills com checagens de checksum SHA-256, limites de tamanho e rejeição de caminhos inseguros no tar — `scripts/skills_bundle.py` · `bounded_tar`
✓ Harness real de avaliação de onboarding que roda CLIs de agentes externos (codex, claude, cursor) com perfis de ambiente, isolamento em home temporário e flags de armado explícito — `scripts/onboarder-real-eval.mjs` · `assertRunArmed`
✓ Pacote de avaliação GUI (Computer Use) que só prepara fixtures e scorecard para execução manual em apps de desktop, sem operar a GUI — `scripts/onboarder-desktop-eval.mjs` · `prepareVector`
✓ Verificador de higiene do prompt que impõe literalmente centenas de snippets obrigatórios do prompt de onboarding (setup limitado, fronteiras de aprovação) — é controle de marketing/prompt, não código de agente — `scripts/verify-onboarder-prompt.mjs` · `requiredBasePromptSnippets`
✓ Teste de integração que instala as skills via `npx skills add` e valida JSON da lista global em home isolado — `scripts/verify-onboarder-skill-commands.mjs` · `requiredSkills`
✓ Suite unitária do bundle que inclui teste do workflow de publicação do GitHub Actions executado com fixture local do `gh`, sem credenciais — `scripts/test_skills_bundle.py` · `test_reproducible_bundle_from_committed_revision`
✗ O núcleo é documentação de CLI: a skill é gerada a partir de um template com referências por subcomando do `bl` (login, deploy, delete, workspaces), não lógica de agente — `skills/blaxel-cli/SKILL.template.md` · `HAND_WRITTEN_REFERENCES`

### blueprint-studio-ai/claude-code-asset-generator — descartar

- Código: 36 arquivos, 29 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de ideias: a recusa de headers com credenciais e a validação de endpoints MCP (HTTPS sem query/fragmento) poderiam inspirar checagens no zylos-mcp-servidor e no carregamento de skills/plugins (32.9, 35.4), mas são ~15 KB de Python específico do pipeline de publicação do autor. O mecanismo de chave de sign-in do Claude Code é detalhe de compatibilidade com host de terceiros, não do zylos.
- Já no plano: 32.9 e 35.4 já cobrem integridade/assinatura de plugins, skills e MCP; 27A cobre o servidor MCP. Não há mecanismo novo.

✓ Script que gera e sincroniza arquivos de distribuição (.claude-plugin, .codex-plugin, mcp.json, server.json) a partir de plugin.json e mcp.json canônicos, com checagem de drift — `scripts/sync_distribution.py` · `sync`
✓ Função que renderiza os manifests por host a partir dos dados portáveis, validando nome, versão semver e URL canônica do GitHub — `scripts/sync_distribution.py` · `render`
✓ Gera um único header de versão (X-Blueprint-Plugin) e recusa qualquer header que pareça carregar credencial, por regex de nomes — `scripts/sync_distribution.py` · `version_headers`
✓ Mantém a conexão do Claude Code byte-a-byte entre releases para não invalidar a chave de sign-in (sha256 de tipo/url/headers) — `scripts/sync_distribution.py` · `claude_code_connection`
✓ Reescreve uma sentença de versão nas skills Markdown, exigindo exatamente uma ocorrência do marcador pluginVersion — `scripts/sync_distribution.py` · `versioned_skill`
✓ Suíte de testes que verifica idempotência do sync, recusa de conexões com segredos (Authorization, Cookie, API-Key) e estabilidade da conexão legada entre releases — `scripts/test_distribution.py` · `DistributionTests`
✓ Teste que valida que conexões com credenciais, stdio, http sem TLS ou URL com query/token são rejeitadas — `scripts/test_distribution.py` · `test_refuses_secret_bearing_or_unsupported_connections`

### bmad-code-org/bmad-method — descartar

- Código: 1013 arquivos, 71 KB; linguagens: py 68 arq., mjs 8 arq., js 7 arq., ts 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Checador de frescor de ajuda que compara diffs git de skills e exige atualização de casos de eval quando rotas mudam — `tools/check_help_freshness.py` · `check_freshness`
✓ Compara TOMLs de roteamento de módulos entre snapshots git para detectar mudanças em [[routes]] — `tools/check_help_freshness.py` · `routing_routes_changed`
✓ Script de dogfood que instala skills via npx para agentes como claude-code e codex e roda setup.py de skill — `tools/dogfood.py` · `install_skills`
✓ Instalação dispara script de setup por skill e falha se reportar requisitos não atendidos — `tools/dogfood.py` · `setup_bmad`
✓ Validador determinístico de CSVs de catálogos de métodos sob skills/ (cabeçalhos, duplicatas, colunas obrigatórias) — `tools/validate_csvs.py` · `validate_csv_file`
✓ Varredura recursiva de todos os .csv sob um diretório raiz com relatório de achados — `tools/validate_csvs.py` · `scan_csvs`
✓ Validador de referências cruzadas de arquivos que extrai refs {project-root}/_bmad/ e paths relativos de skill em YAML e Markdown — `tools/validate_file_refs.py` · `resolve_ref`
✓ Extração de referências em Markdown ignora blocos de código e blocos JSON de exemplo para não gerar falso positivo — `tools/validate_file_refs.py` · `strip_code_blocks`

### bmad-code-org/bmad-method-wds-expansion — descartar

- Código: 843 arquivos, 39 KB; linguagens: js 7 arq., mjs 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que anexa um bloco de especificação de objeto (com ID derivado de página/seção/objeto) a um arquivo .md de página de UI — `src/scripts/wds-add-object.js` · `deriveObjectId`
✓ Insere o bloco gerado sob a seção correta do Markdown, criando o cabeçalho da seção se não existir — `src/scripts/wds-add-object.js` · `insertUnderSection`
✓ Script que adiciona tokens de espaçamento (direção/tipo/tamanho validados) às páginas de especificação — `src/scripts/wds-add-spacing.js` · `buildSpacingBlock`
✓ Gera um template completo de página de spec de UI (metadata, spacing, typography, states, checklist) como Markdown — `src/scripts/wds-init-page.js` · `buildTemplate`
✓ Gera/atualiza linhas de navegação entre páginas de um cenário em todos os arquivos .md — `src/scripts/wds-nav.js` · `updateNavInContent`
✓ Validador de páginas de spec: seções obrigatórias, kebab-case, IDs duplicados, prefixo e conteúdo SE/EN — `src/scripts/wds-validate.js` · `validatePage`
✓ Extração de IDs de objeto por regex de Markdown para checagem de unicidade — `src/scripts/wds-validate.js` · `extractObjectIds`
✗ Os demais 843 arquivos são Markdown de curso/método (SKILL.md, workflows em passos, guias), não código executável — `src/workflows/wds-0-alignment-signoff/SKILL.md` · `SKILL.md`

### bngesp/jhipster-forge — descartar

- Código: 22 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código executável; trechos centrais vazios ('nenhum arquivo de código encontrado') e bytes de código 'nenhuma' — `README.md` · `jhipster-forge`
✓ São comandos em Markdown para geração de entidades JHipster, não mecanismos implementados — `commands/forge-entity.md` · `forge-entity`
✓ Agentes declarados como arquivo de instruções em Markdown, sem lógica — `agents/forge-reviewer.md` · `forge-reviewer`
✓ Hooks declarados apenas como JSON de configuração do plugin Claude — `hooks/hooks.json` · `hooks`
✓ Manifestos de marketplace/plugin do Claude, sem implementação — `.claude-plugin/plugin.json` · `plugin`
✗ Skill de geração de entidades é documentação/tutorial, não código — `skills/entity-generation/SKILL.md` · `entity-generation`
✗ Licença MIT presente no repositório — `LICENSE` · `LICENSE`

### bob798/ai-skills — descartar

- Código: 85 arquivos, 21 KB; linguagens: sh 10 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Agendador CLI que roda `claude -p` em horários, com backends cron/launchd/systemd e registro de tarefas em YAML plano — `workflow/claude-scheduler/lib/backends/cron.sh` · `backend_register`
✓ Parser YAML plano próprio com fallback awk, comentários inline e valores entre aspas — `workflow/claude-scheduler/lib/common.sh` · `yaml_get`
✓ Escrita atômica de saída em arquivo temporário com mv em caso de sucesso — `workflow/claude-scheduler/lib/common.sh` · `atomic_write`
✓ Validação de nome de tarefa contra path traversal, metacaracteres de shell e injeção XML em plist/unit — `workflow/claude-scheduler/lib/common.sh` · `validate_task_name`
✓ CRUD de tarefas em diretórios com task.yaml e prompt.md, com scaffold via variáveis de ambiente — `workflow/claude-scheduler/lib/task.sh` · `task_scaffold`
✓ Conversão de SVG para PNG por cascata de ferramentas (qlmanage, rsvg-convert, inkscape, magick) — `creative/svg-to-png/scripts/convert-svg-to-png.sh` · `qlmanage`
✗ A maior parte do repositório são arquivos SKILL.md (documentação/instruções de prompt), não código executável; a única linguagem listada é sh, com 10 arquivos — `ai-engineering/prompt-optimizer/SKILL.md` · `SKILL.md`
✗ Sem arquivo de licença no repositório — `README.md` · `README.md`

### bobby-beckmann/adversarial-review — descartar

- Código: 8 arquivos, 7 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código reaproveitável: é um wrapper de CLI externa com prompts em markdown. No máximo, a ideia de 'revisão adversarial com veredito calibrado e contexto de revisão anterior' já está coberta pelos itens 37.17 (revisão de código sob pedido) e 34.11 (conselho multiprovedor).
- Já no plano: 37.17, 34.11, 27.10 (Codex CLI como agente externo)

✓ Script bash único que monta um prompt de revisão e invoca `codex exec --sandbox read-only` com timeout — `scripts/codex-review.sh` · `codex-review.sh`
✓ Dois tipos de revisão, 'plan' e 'code', selecionados por branch no script, com veredito fixo APPROVED/NEEDS_REVISION — `scripts/codex-review.sh` · `REVIEW_TYPE`
✓ Suporte a revisão de continuidade: recebe arquivo de revisão anterior e instrui o revisor a não escalar escopo — `scripts/codex-review.sh` · `PREV_REVIEW_SECTION`
✓ Define timeout configurável via variável de ambiente com fallback gtimeout/timeout — `scripts/codex-review.sh` · `CODEX_REVIEW_TIMEOUT`
✓ Comando de revisão definido apenas como markdown (prompt), não como código executável — `commands/adversarial-review.md` · `adversarial-review`
✓ Workflow adversarial empacotado como skill em markdown para o Claude Code — `skills/adversarial-workflow/SKILL.md` · `adversarial-workflow`
✗ Manifesto de plugin do marketplace do Claude Code — `.claude-plugin/plugin.json` · `plugin.json`

### bobkeijzer/productivity_pro — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código em linguagens de programação (relatório: 'nenhuma') — `README.md` · `nenhum símbolo de código presente no trecho`
✗ Arquivo de manifesto de plugin do Claude, não de um projeto Rust ou de agentes executáveis — `.claude-plugin/plugin.json` · `plugin.json (manifesto, sem código)`
✗ Skill de gerenciamento de memória documentada apenas em Markdown, sem implementação — `skills/memory-management/SKILL.md` · `SKILL.md (documento, sem função/struct)`
✗ Skill de gerenciamento de tarefas só em Markdown, sem lógica — `skills/task-management/SKILL.md` · `SKILL.md (documento, sem função/struct)`
✗ Dashboard é um único HTML estático, não um cockpit com estado/backend — `skills/dashboard.html` · `dashboard.html (HTML, sem símbolos de código)`
✗ Documentação de conectores sem implementação associada — `CONNECTORS.md` · `nenhum símbolo de código presente no trecho`
✗ Nenhum arquivo .rs, .py, .ts ou similar em toda a árvore de 9 arquivos — `LICENSE` · `nenhum símbolo de código presente no trecho`

### boltz-bio/boltz-api-skills — descartar

- Código: 288 arquivos, 17 KB; linguagens: py 24 arq., sh 9 arq., js 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em Node que registra recursos, prompts e ferramentas via SDK oficial e conecta por transporte stdio — `plugins/boltz-mcpb/server/index.js` · `McpServer`
✓ Ferramentas e formatação de resultado definidas em módulo separado e registradas com inputSchema e handler — `plugins/boltz-mcpb/server/index.js` · `toolDefinitions`
✓ Definições de recursos e prompts de orientação (guidance) servidos pelo servidor MCP — `plugins/boltz-mcpb/server/index.js` · `guidanceResources`
✓ Script que gera todas as superfícies de distribuição (Claude, Codex, MCPB) a partir das fontes canônicas — `scripts/generate-surfaces.sh` · `sync-claude-marketplace-plugin.sh`
✓ Empacotamento de plugins em zip/.mcpb com rsync, validação e pack via CLI da Anthropic — `scripts/package-plugins.sh` · `pack_mcpb_plugin`
✓ Release automatizada que espelha a extensão em repositório público via branch e PR com gh — `scripts/release-gemini-repo.sh` · `release-gemini-repo.sh`
✓ Scripts Python de análise científica de resultados (desordem, sítios, terminais) acoplados à skill de design de proteínas — `skills/boltz-protein-design/scripts/analyze_results.py` · `analyze_results.py`
✗ Testes de distribuição e fumaça do servidor MCP em JavaScript — `surfaces/mcpb/test/mcp-smoke.test.js` · `mcp-smoke.test.js`

### box/box-for-ai — descartar

- Código: 44 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas arquivos .md, .json e .mdc; nenhum arquivo de código em nenhuma linguagem (bytes de código: nenhuma) — `README.md` · `README`
✗ Pacote se distribui como plugin de agentes (Claude/Codex/Cursor/Gemini) via manifestos, não como biblioteca ou ferramenta executável — `plugin.json` · `plugin.json`
✗ Skill central ensina o agente a usar a API/CLI do Box para arquivos, pastas e permissões, apenas com instruções textuais — `skills/box/SKILL.md` · `SKILL.md`
✗ Skill de MCP orienta uso do servidor MCP do Box (busca, hubs, geração de docs), sem implementar servidor próprio — `skills/box-mcp/SKILL.md` · `SKILL.md`
✗ Referência de autenticação/setup do Box é documentação de API externa, não código de integração — `skills/box/references/auth-and-setup.md` · `auth-and-setup.md`
✗ Configuração aponta para o MCP do Box externo (mcp.json), dependência de serviço de terceiros — `mcp.json` · `mcp.json`
✗ Skills de fluxos jurídicos são templates de processo (contrato, intake, M&A) em prosa, sem automação executável — `skills/box-legal-workflows/SKILL.md` · `SKILL.md`

### box/skills — descartar

- Código: 44 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O resumo reporta 44 arquivos com 0 KB de código em qualquer linguagem — não há função, struct nem trecho de código em todo o repositório — `README.md` · `n/a (nenhum trecho de código existe no resumo)`
✗ O repositório é um pacote de skills/documentação para a plataforma Box, distribuído como plugin de agentes (marketplaces Claude, Codex, Cursor, Gemini) — `plugin.json` · `n/a (nenhum trecho de código existe no resumo)`
✗ Os arquivos centrais são SKILL.md e páginas de referência em Markdown (autenticação, CLI do Box, webhooks, operações em lote), ou seja documentação/tutorial, não implementação — `skills/box/references/auth-and-setup.md` · `n/a (nenhum trecho de código existe no resumo)`
✗ Até a seção de integração por SDK é só referência textual de uso das SDKs Python/TypeScript do Box, sem código do próprio repositório — `skills/box-sdk-development/references/typescript.md` · `n/a (nenhum trecho de código existe no resumo)`
✗ Não há seção de trechos de código no resumo (campo 'trechos dos arquivos centrais' vazio), confirmando que não é possível citar símbolos literais — `CHANGELOG.md` · `n/a (nenhum trecho de código existe no resumo)`

### boyter/scc — descartar

- Código: 2056 arquivos, 86 KB; linguagens: go 66 arq., sh 2 arq., py 2 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada além de talvez usar o binário scc como ferramenta externa de métricas de código; não há código de agente, orquestração, gateway ou MCP de agente a assimilar (o flag --mcp do main.go expõe o contador, não lógica de agente)
- Já no plano: não

✓ Contador SLOC por linguagem com CLI em cobra, saída CSV/JSON e estimativa COCOMO — `main.go` · `rootCmd`
✓ Descoberta e fusão de arquivos de configuração global e de projeto em tokens de CLI — `config.go` · `discoverConfigArgs`
✓ Tokenizer de configuração com suporte a aspas, comentários '#' e bloqueio de injeção de posicionais — `config.go` · `parseConfigArgs`
✓ Servidor de badges SVG HTTP que clona repositórios de provedores com allowlist — `cmd/badges/main.go` · `processUrlPath`
✓ Cálculo de categorias de badge (linhas, comentários, COCOMO) a partir de LanguageSummary — `cmd/badges/main.go` · `calculate`
✓ Funções de estimativa de esforço e custo COCOMO2 em Python — `cmd/badges/example.py` · `estimate_cost`
✓ Pipeline de benchmark com hyperfine comparando versões do scc e concorrentes — `benchmark.sh` · `build_hyperfine_args`

### bradselph/zero-trust-audit-team — descartar

- Código: 22 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável (0 bytes de código, 'nenhum arquivo de código encontrado'); a árvore é toda .md, .json e .git* — `README.md` · `README`
✓ Agentes são definidos apenas como documentos Markdown de prompt, sem implementação — `agents/audit-orchestrator.md` · `audit-orchestrator`
✓ Comandos são arquivos Markdown de slash-commands do Claude Code, não ferramentas programáticas — `commands/run.md` · `run`
✓ Fluxo de trabalho (triage, run, fix, re-verify) é orquestrado por texto de prompt, sem código de coordenação — `commands/triage.md` · `triage`
✗ Existe um plugin empacotado para o Claude Code (manifesto do plugin), não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Estado da auditoria é mantido em diretório de documentos, sem esquema ou store de dados — `audit-state/README.md` · `audit-state`

### bradselph/zero-trust-feature-team — descartar

- Código: 23 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um pacote de prompts de orquestração de equipe para o Claude Code, sem nenhum mecanismo implementável; as ideias (planejar-implementar-verificar) já estão cobertas pelas fases F31 e F37 do plano.
- Já no plano: F31 (coordenador de agentes/projetos), F37.13 (subagentes declarados em arquivo) e F37.15 (fluxos de muitos agentes)

✓ A árvore contém apenas arquivos .md, .json e metadados; nenhuma linguagem de programação aparece nas linguagens (nenhum byte de código) — `README.md` · `zero-trust-feature-team`
✓ Os 'agentes' são definidos como arquivos de prompt Markdown, não como código executável — `agents/feature-orchestrator.md` · `feature-orchestrator`
✓ Comandos de orquestração são instruções em Markdown para o Claude Code, não implementações — `commands/implement.md` · `implement`
✓ Estado da feature é mantido como documentação, sem lógica de software — `feature-state/README.md` · `feature-state`
✓ Licença MIT presente, mas não cobre falta de implementação — `LICENSE` · `MIT`
✗ O resumo declara explicitamente 'nenhum arquivo de código encontrado' nos trechos centrais — `.claude-plugin/plugin.json` · `plugin.json`

### brainblend-ai/atomic-agents — descartar

- Código: 546 arquivos, 47 KB; linguagens: py 193 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é biblioteca Python, e os padrões que o código implementa (contexto compartilhado entre agentes, rastro de spans por agente/ferramenta, MCP com testes de esquema) já estão cobertos pelas fases F14/F27/F37 do plano. No máximo serve como referência de teste de conformidade de esquemas MCP (27.28) e de orquestração com teto de chamadas (F31).
- Já no plano: F27 (27.1–27.5, 27.28 MCP), F14 (14.6 rastro/spans), F31 (coordenador), F22 (histórico/memória persistente), 34.11/37.13 (orquestração e subagentes)

✓ Agente genérico tipado por esquemas de entrada/saída com cliente instructor (OpenAI/GenAI) e gerador de prompt de sistema em três seções (background, steps, output_instructions) — `atomic-examples/basic-multimodal/basic_multimodal/main.py` · `AtomicAgent`
✓ Framework registra provedores de contexto (estado compartilhado de pesquisa, data atual) em cada agente, com orquestração plan→search→extract→reflect→write e teto rígido de chamadas — `atomic-examples/deep-research/deep_research/main.py` · `wire_context_providers`
✓ Histórico de chat persistido em SQLite como parte do contexto do agente — `atomic-agents/atomic_agents/context/chat_history.py` · `chat_history`
✓ Módulo de observabilidade com spans separados por agente, tentativa de LLM, ferramenta e payload, configurável via tracing_config — `atomic-agents/atomic_agents/observability/tracing.py` · `tracing_config`
✓ Servidor FastAPI de exemplo com sessões por usuário, streaming SSE e histórico de conversa em memória — `atomic-examples/fastapi-memory/fastapi_memory/main.py` · `get_or_create_agent`
✓ CLI Textual (assembler) para explorar e baixar ferramentas do ecossistema, não parte do runtime dos agentes — `atomic-assembler/atomic_assembler/app.py` · `AtomicAssembler`
✗ Conector MCP completo com serviço de definições, fábrica e transformador de esquemas, coberto por ~25 arquivos de teste (esquemas recursivos, paginação, refs não-objeto) — `atomic-agents/atomic_agents/connectors/mcp/schema_transformer.py` · `test_recursive_schemas`
✗ Exemplo de disclosure progressivo com registry de ferramentas, agente orquestrador e agente buscador de ferramentas — `atomic-examples/progressive-disclosure/progressive_disclosure/registry/tool_registry.py` · `tool_registry`

### brainit-consulting/dreamforgesoftwareagentskills — descartar

- Código: 95 arquivos, 12 KB; linguagens: tsx 13 arq., mjs 3 arq., ts 3 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (skills como documento são cobertas em espírito por 37.12/34.9, mas este repo não traz mecanismo novo)

✓ Página raiz do demo é apenas uma landing de newsletter que compõe componentes de apresentação (Hero, Features, NewsletterForm), sem lógica de agente — `demo-app/src/app/page.tsx` · `Home`
✓ Layout do demo é um template Next.js com fontes Google e ThemeProvider, nada de orquestração de agentes — `demo-app/src/app/layout.tsx` · `RootLayout`
✓ Componente do demo admite explicitamente que é um protótipo para testar a skill audit-my-app e que o formulário não envia e-mails reais — `demo-app/src/components/demo-banner.tsx` · `DemoBanner`
✓ Componente de 'sobre' é conteúdo de marketing da DreamForge Academy (cursos de agentes/n8n), sem código reutilizável — `demo-app/src/components/about.tsx` · `About`
✓ Instalação das skills é só download de arquivos Markdown via curl para .claude/skills/, sem binários nem biblioteca — `install.sh` · `SKILL.md`
✗ Skills (audit-my-app, security-scanner, start-an-app) são só documentos .md com referências e evals em JSON, sem implementação executável além de um script de contraste — `skills/audit-my-app/SKILL.md` · `AGENTS.md`

### brainrot-creations/socials-claude-code-plugin — descartar

- Código: 121 arquivos, 56 KB; linguagens: js 12 arq., sh 9 arq., py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: os dois mecanismos reais (delegação a CLIs de código e cliente ACP para Cursor) já são cobertos pelos itens 27.9–27.12 e 27.15–27.28 do plano, em Rust e com governança/aprovação em vez de 'allow-once' e bypass de sandbox. Os servidores MCP de serviços (Luma, MTA, AMC, OpenAI) são integrações de consumo sem valor arquitetural.
- Já no plano: F27: 27.9 (Claude Code), 27.10 (Codex CLI com --sandbox), 27.11 (ACP), 27.12 (codigo.delegar_*), 27.15–27.28 (ACP servidor/cliente/permissões); 35.4 e 32.9 cobrem integridade de plugins

✓ Servidor MCP stdio escrito à mão sobre JSON-RPC que expõe ferramentas de delegação ao Codex CLI, incluindo submit/status/result de tarefas em segundo plano com registro em Map — `plugins/codex/server/index.js` · `submitTask`
✓ Cliente ACP em Node que faz spawn do binário do agente com subcomando 'acp', inicializa sessão com session/new e serializa sessões com cadeia de promessas (_sessionLock) — `plugins/cursor-agents/server/index.js` · `ACPClient`
✓ Cliente ACP responde automaticamente 'allow-once' a qualquer pedido de permissão (session/request_permission), ignorando governança humana — `plugins/cursor-agents/server/index.js` · `_dispatch`
✓ Runner do Codex usa por padrão --dangerously-bypass-approvals-and-sandbox quando CODEX_SANDBOX não é definido — `plugins/codex/server/index.js` · `buildCodexArgs`
✓ Servidor MCP com SDK @modelcontextprotocol que consulta API remota de proxy público com cookie de sessão armazenado em arquivo de config do usuário — `plugins/amc-theatres/server/index.js` · `setStoredAmcCookie`
✓ Servidor MCP para chat/imagens da OpenAI lendo chave de ~/.config/openai-mcp/env.json — `plugins/openai/server/index.js` · `openaiPost`
✓ Script de empacotamento de plugins Claude em shell — `scripts/package-claude.sh` · `package-claude`
✗ Plugin de 'socials' é só prompts/skills em Markdown (agents/*.md, skills/*/SKILL.md) sem código de orquestração — `plugins/socials/plugin.json` · `plugin.json`

### breezeware-os/breezeware-claude-plugins — descartar

- Código: 69 arquivos, 30 KB; linguagens: sh 12 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador que detecta packs por regras (arquivo, diretório, dependência em package.json, glob) e copia skills para .claude/skills do projeto-alvo — `setup.sh` · `detect_pack`
✓ Regras de detecção são interpretadas por tipo (file_exists, dir_exists, package_json_dep, glob_exists) via case — `setup.sh` · `run_detection_rule`
✓ Hook de segurança que bloqueia comandos perigosos (rm -rf /, DROP DATABASE, force push) lendo tool_input.command — `plugins/common/hooks/safety-check.sh` · `COMMAND`
✓ Hook pós-edição que valida convenções de arquivos .feature do Cucumber (tags, Background com máx. 3 passos, máx. 10 cenários) — `plugins/cucumber/hooks/feature-lint-check.sh` · `ISSUES`
✓ Hook pós-edição que lint código Java de testes Playwright (proíbe Thread.sleep, XPath, waitForTimeout, exige @Step e @Slf4j) — `plugins/playwright/hooks/playwright-lint-check.sh` · `STEP_ANNOTATIONS`
✓ Gera CLAUDE.md no projeto-alvo a partir de template e registro de plugins, substituindo entre marcadores — `setup.sh` · `generate_claude_md`
✓ Hooks de detecção apenas ecoam convenções em texto quando acham dependência (ex.: @playwright/test ou react-native) — `plugins/react-native/hooks/detect-rn.sh` · `HAS_RN`

### briannaworkman/dev-squad-plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada em código; no máximo inspiração de nomes de papéis de subagentes, que o plano já cobre melhor (37.13 subagentes declarados em arquivo, F31 coordenador).
- Já no plano: 37.13, F31, F34.3

✓ O repositório não contém nenhum arquivo de código executável; 13 arquivos e zero bytes de código em qualquer linguagem — `README.md` · `README`
✓ Subagentes são definidos apenas como descrições em Markdown, não como implementação — `agents/backend-dev.md` · `backend-dev`
✓ Squad de papéis de desenvolvimento definido só em texto (backend, frontend, devops, revisor, etc.) — `agents/code-reviewer.md` · `code-reviewer`
✓ Coordenação do squad é um comando em Markdown para o Claude Code, não um orquestrador em código — `commands/dev-squad.md` · `dev-squad`
✓ Definição de agente de testes E2E apenas como prompt em Markdown — `agents/playwright-engineer.md` · `playwright-engineer`
✗ Empacotamento como plugin do Claude Code via metadados de marketplace em JSON, sem lógica própria — `.claude-plugin/plugin.json` · `plugin.json`

### brightdata/skills — descartar

- Código: 40 arquivos, 126 KB; linguagens: mjs 4 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: as skills são tutoriais para a API paga da Bright Data, não mecanismos genéricos. Só padrões de higiene (scrub de segredo em erros, timeout por cabeçalho/corpo, validação de frontmatter de skill em CI) poderiam inspirar itens já cobertos (F13.9, F26.2/26.3, 37.12).
- Já no plano: F13.9 (CI), F26.2/F26.3 (fuzzing/testes de mascaramento de chaves), 37.12 (skills completas)

✓ Script que verifica a chave de API da Bright Data e lista zonas por tipo, recusando enviar a chave a host que não seja brightdata.com — `skills/agent-onboarding/scripts/check-auth.mjs` · `findApiKey`
✓ Mascara a chave em qualquer texto impresso para nunca vazar o segredo em mensagens de erro — `skills/agent-onboarding/scripts/check-auth.mjs` · `scrub`
✓ Escolhe zona por tipo (não por nome), com preferência pelo nome legado do CLI e depois do registro de agente — `skills/agent-onboarding/scripts/check-auth.mjs` · `pickZone`
✓ Busca no catálogo de scrapers com cache local de 24 h e sonda de schema por trigger de corpo vazio — `skills/scrape/scripts/find-scraper.mjs` · `CACHE_PATH`
✓ Faz polling de snapshot/job até entregar os registros, com timeout separado para cabeçalho e corpo e tolerância a 404 inicial — `skills/scrape/scripts/poll.mjs` · `NOT_FOUND_GRACE_MS`
✓ Dispara job de coleta que gasta créditos, enviando exatamente um input com aviso de cobrança no stderr — `skills/scrape/scripts/trigger.mjs` · `parseArgs`
✓ Cliente HTTP autenticado que nunca lança exceção e classifica falha de transporte como status 0 com netError — `skills/scrape/scripts/trigger.mjs` · `call`
✗ Valida frontmatter YAML de todos os SKILL.md (name/description não vazios) num script de CI — `.github/scripts/check_skills.sh` · `check_skills`

### brilliantdirectories/brilliant-directories-mcp — descartar

- Código: 80 arquivos, 749 KB; linguagens: js 5 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o que há de genérico — servidor MCP completo, ferramentas HTTP/OpenAPI, skills — já está coberto por 27.1-27.5, 28.7-28.8 e 37.12)

✓ Servidor MCP npm valida argumentos de ferramentas convertendo JSON Schema para shapes zod, com coerção de strings numéricas — `mcp/input-validation.js` · `jsonSchemaToZodShape`
✓ Pré-processamento que converte string numérica não vazia em número antes da validação — `mcp/input-validation.js` · `coerceNumericString`
✓ Script que achata arquivos de skill em um system prompt por skill, com modo --check de drift determinístico — `scripts/flatten.py` · `check_refs`
✓ Verificação de que o zip da skill está em sincronia byte a byte com as fontes — `scripts/flatten.py` · `check_zip`
✓ Checagem de drift entre a spec OpenAPI do BD e listas de campos mantidas à mão, com códigos de saída 0/1/2 — `scripts/schema-drift-check.js` · `checkFamily`
✓ Conjuntos fixos de campos mantidos no eco de respostas de escrita (create/update) — `scripts/schema-drift-check.js` · `WRITE_KEEP_SETS`
✓ Bateria que resolve referências cruzadas entre arquivos da skill contra headings existentes — `scripts/skill-ref-check.py` · `headings`

### browser-use/benchmark — descartar

- Código: 171 arquivos, 88 KB; linguagens: py 58 arq., mjs 1 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O método de juiz por rubrica com findings estruturados e pesos aplicados em código, e a ideia de screenshots como evidência não controlada pelo agente, poderiam inspirar o avaliador noturno (F31.9, 26.7) — mas é Python e focado em navegador, não portável direto.
- Já no plano: 26.7 (refazer benchmarks), 31.9 (avaliação do coordenador no noturno), 34.3/34.5 (avaliador/CI); o mecanismo de judge por rubrica não está explicitamente coberto

✓ Orquestra lotes de avaliação despachando workflows do GitHub Actions e baixando artefatos JSON de resultados — `orchestrator.py` · `dispatch_batch`
✓ Executa tarefas do BU Bench V2 com o binário BrowserCode (agente externo de código), coletando métricas de passos, duração e custo — `bcode_eval.py` · `run_task`
✓ Sanitiza resultados para artefatos públicos com allowlist de campos, excluindo findings e tracebacks que citam rubricas — `bcode_results.py` · `public_result`
✓ Faz preflight do binário do agente: valida versão, chaves de provedor, catálogo de modelos congelado e capacidades (imagem, limites de token) — `bcode_runner.py` · `preflight`
✓ Grava screenshots independentes via CDP (websockets) vinculados ao número do passo da ferramenta — `bcode_runner.py` · `ScreenshotRecorder`
✓ Descriptografa dataset cifrado com Fernet derivado do nome do benchmark e valida rubrica e pesos — `evaluation.py` · `load_tasks`
✓ Juiz de findings emite um finding por item da rubrica (met/violated/not_assessable) com enum fixado ao esquema da tarefa; pontuação calculada em código — `findings_judge.py` · `findings_result_model`
✗ Adaptadores de múltiplos frameworks de agente (claude_code_harness, codex_harness, stagehand, but_rust etc.) com system_prompt por framework — `frameworks/claude_code_harness/run_task.py` · `run_task`

### browser-use/plugins — descartar

- Código: 24 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — não há mecanismo, apenas manifestos e textos de skills para hosts de terceiros (Claude, Cursor, Grok). No máximo, o padrão de packaging de skills (plugin.json + SKILL.md) é conhecimento já coberto pelo item 37.12 do plano.
- Já no plano: 37.12 (skills completas) e F33/34.9 (skills como pacote) já cobrem o que este formato de plugin/skill representa; não há código novo a aproveitar

✓ O repositório não contém nenhum arquivo de código executável (0 bytes de código, nenhuma linguagem detectada); é só documentação e manifestos JSON — `README.md` · `browser-use`
✗ Há manifestos de marketplace duplicados por cliente de agente, sem qualquer lógica compartilhada ou implementada — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Configuração MCP apenas declarativa apontando para o serviço externo browser-use, sem servidor nem cliente implementados no repositório — `browser-use/.mcp.json` · `.mcp.json`
✗ Skills são arquivos de instrução em Markdown para o agente ler, não código que faz algo — `cursor/skills/browser-use/SKILL.md` · `SKILL.md`
✗ Pacote 'qa' é só metodologia escrita em referência de skill, sem automação — `qa/skills/qa/references/methodology.md` · `methodology.md`
✗ Cada subpasta (browser-use, cursor, grok, qa) repete o mesmo padrão plugin.json + SKILL.md para distribuição em múltiplos hosts de agentes — `grok/.grok-plugin/plugin.json` · `plugin.json`

### browserless/claude-plugin — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Skill de scraping inteligente também é só documentação/ instructions — `skills/smart-scrape/SKILL.md` · `SKILL.md`
✗ O repositório não contém nenhum arquivo de código executável; as linguagens em bytes de código são 'nenhuma' e os trechos centrais dizem 'nenhum arquivo de código encontrado' — `README.md` · `nenhum símbolo de código existe no repositório`
✗ A 'skill' agent é apenas um documento Markdown de instruções, sem implementação — `skills/agent/SKILL.md` · `SKILL.md`
✗ A integração se dá por um servidor MCP externo configurado em JSON, não por código próprio — `.mcp.json` · `.mcp.json`
✗ Empacotamento como plugin do Claude Code é feito por metadados JSON de marketplace, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ Falta arquivo de licença, o que impede reaproveitamento seguro no zylos — `README.md` · `README.md`

### builderz-labs/mission-control — descartar

- Código: 814 arquivos, 79 KB; linguagens: ts 289 arq., tsx 94 arq., sh 10 arq., mjs 8 arq., cjs 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F23 (cockpit com dados reais), F31 (projetos com coordenador), F16 (tenants), F14/F15 (governança e aprovações), F22 (memória/RAG), F20 (daemon)

✓ Estado global do cockpit em zustand com tarefas, agentes, atividades, comentários e relatório standup — `src/index.ts` · `MissionControlStore`
✓ Versão estendida da store com tenants, projetos e sincronização com GitHub nas tarefas — `src/store/index.ts` · `Tenant`
✓ Adapters de framework com registro Map e fábrica para openclaw, crewai, langgraph, autogen e claude-sdk — `src/lib/adapters/index.ts` · `getAdapter`
✓ Middleware de segurança com allowlist de hosts em produção, CSRF por Origin e API keys com comparação em tempo constante — `src/proxy.ts` · `safeCompare`
✓ Tipos de sessões, agentes e arestas de fluxo para visualização de orquestração — `src/types/index.ts` · `FlowNode`
✓ Pedido de aprovação de execução de ferramenta com risco (low/critical), expiração e status — `src/store/index.ts` · `ExecApprovalRequest`
✓ Componente de captura de erro com fallback localizado e log estruturado — `src/components/ErrorBoundary.tsx` · `ErrorBoundary`
✗ Rotas de API para memória (grafo, busca, contexto) e exec-aprovals, indicando implementação real no backend — `src/app/api/memory/search/route.ts` · `route`

### buildinternet/releases-cli — descartar

- Código: 331 arquivos, 69 KB; linguagens: ts 136 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27 (27.1–27.6 já cobrem servidor MCP; 27.10/27.9 cobrem CLI de agentes externos)

✓ CLI com dezenas de comandos (fetch, search, changelog, webhook) que chama uma API REST remota via fetch com Bearer de API key — `src/api/core.ts` · `apiFetch`
✓ Servidor MCP via SDK @modelcontextprotocol com transporte stdio registrando ferramentas como search e get_latest_releases que fazem proxy para a API — `src/mcp/server.ts` · `server.registerTool`
✓ Camada de API de domínio de releases: organizações, produtos, fontes, coleções, follows e webhooks de usuário — `src/api/orgs.ts` · `listOrgs`
✓ Cliente de administração de OAuth clients e papéis de usuário do serviço remoto — `src/api/admin.ts` · `createOAuthClient`
✓ Saída JSON estruturada e erros tipados para consumo por agentes, com chaves de idempotência em mutações — `src/index.ts` · `wantsJson`
✓ Registro de mutações para trilha de auditoria das chamadas que alteram estado — `src/lib/mutation-log.ts` · `recordMutation`
✗ Autenticação por device flow/login do serviço remoto e gerência de credenciais — `src/lib/credentials.ts` · `isAuthenticated`

### buildkite/skills — descartar

- Código: 75 arquivos, 6 KB; linguagens: py 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera arquivos de steering em Markdown a partir dos SKILL.md dos skills, marcando-os como gerados — `scripts/build-power.py` · `write_steering_file`
✓ Parser próprio do frontmatter YAML limitado (escalar simples/entre aspas e blocos dobrados) para os SKILL.md — `scripts/build-power.py` · `parse_frontmatter`
✓ Reescreve links relativos references/ e examples/ nos corpos dos skills para caminhos do steering — `scripts/build-power.py` · `rewrite_links`
✓ Cria symlinks de references e examples do steering apontando para os diretórios dos skills — `scripts/build-power.py` · `ensure_symlink`
✓ Remove arquivos e diretórios órfãos do steering que não correspondem a skills ativos — `scripts/build-power.py` · `clean_orphans`
✗ Conjunto é principalmente documentação: skills do agente/API/cache/CLI/pipelines do Buildkite em Markdown com YAML de exemplo — `skills/buildkite-pipelines/SKILL.md` · `SKILL.md`
✗ Empacotamento como plugin do Claude/Cursor, não código de agente executável — `.claude-plugin/plugin.json` · `plugin.json`

### buildshipgrowrepeat/nextjs-sanity-blog-skill — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um plugin/skill do Claude sem nenhum arquivo de código; linguagens por bytes: nenhuma. — `README.md` · `nextjs-sanity-blog-skill`
✓ A skill central é só documentação de como construir blog em Next.js e Sanity. — `skills/building-blog/SKILL.md` · `building-blog`
✓ Licença MIT cobrindo os 8 arquivos, todos de conteúdo/documentação. — `LICENSE` · `MIT`
✗ Arquivo auxiliar com guia de estilo de imagens do blog, em Markdown puro. — `skills/building-blog/blog-image-style-guide.md` · `blog-image-style-guide`
✗ Arquivo auxiliar com requisitos técnicos do blog, em Markdown puro. — `skills/building-blog/blog-technical-requirements.md` · `blog-technical-requirements`
✗ Manifestos de plugin do Claude Code, apenas metadados de distribuição, sem lógica. — `.claude-plugin/plugin.json` · `plugin`
✗ Manifesto de marketplace do Claude Code, só registro do plugin, sem mecanismo executável. — `.claude-plugin/marketplace.json` · `marketplace`

### builtform/launchpad — descartar

- Código: 933 arquivos, 169 KB; linguagens: py 150 arq., sh 16 arq., ts 7 arq., mjs 4 arq., js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F37.2, F37.13, F38

✓ Pipelines de orquestração de slash commands de scaffold em Python puro, com sentinel de PID e travas flock, não relacionadas a gateway/modelos — `plugins/launchpad/scripts/lp_bootstrap/engine.py` · `run_bootstrap`
✓ Pipeline 6 passos que valida respostas de questionário e escreve scaffold-decision.json selado por SHA-256 — `plugins/launchpad/scripts/lp_pick_stack/engine.py` · `run_pipeline`
✓ Consumidor que materializa camadas de stack com recibo atômico O_CREAT\|O_EXCL e livro-razão de nonces — `plugins/launchpad/scripts/lp_scaffold_stack/engine.py` · `write_receipt`
✓ Utilitário de pipeline que invoca CLIs de IA com permissões perigosas (claude --dangerously-skip-permissions, codex --dangerously-bypass-approvals-and-sandbox) — `scripts/compound/lib.sh` · `ai_run`
✓ API TypeScript mínimo com apenas rota /health de CORS — sem gateway de modelos — `apps/api/src/app.ts` · `app`
✓ Atualização de identidade/PII com sentinel O_CREAT\|O_EXCL e re-selagem atômica do arquivo de decisão — `plugins/launchpad/scripts/lp_update_identity/engine.py` · `run_update_identity`
✓ Ponto de entrada CLI argparse que chama o motor de bootstrap em modo dry-run — `plugins/launchpad/scripts/lp_bootstrap/__main__.py` · `main`
✗ Projeto é um plugin de marketplace do Claude Code (agentes em markdown, skills, comandos slash), sem código Rust — `plugins/launchpad/.claude-plugin/plugin.json` · `plugin`

### bunsdev/claudeception — descartar

- Código: 10 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único arquivo executável é um hook de shell que apenas imprime um texto obrigando o agente a avaliar extração de conhecimento, sem lógica de extração — `scripts/claudeception-activator.sh` · `cat`
✓ A 'skill' é definida só como documentação em Markdown, sem implementação — `SKILL.md` · `claudeception`
✓ Instruções de instalação apontam para hooks do Claude Code via settings.json, não um sistema de skills próprio — `README.md` · `claude/settings.json`
✗ Exemplos são apenas arquivos SKILL.md de casos de depuração, sem código — `examples/nextjs-server-side-error-debugging/SKILL.md` · `claudeception`
✗ Modelo de skill de referência é texto de documentação, não ferramenta — `resources/skill-template.md` · `skill-template`
✗ Referências de pesquisa são citações em Markdown — `resources/research-references.md` · `research-references`

### burnsbert/claude-arcanum — descartar

- Código: 112 arquivos, 12 KB; linguagens: ts 17 arq., tsx 15 arq., py 4 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada além de ideias de produto: a ideia de um gerenciador de plugins/skills com staging, detecção de desatualização e revisão antes de aplicar tangencia os itens F27A/32.9/35.4 (integridade e assinatura de plugins/skills), mas o código é Electron/TypeScript e não traz mecanismo novo.
- Já no plano: 32.9, 35.4, 37.12

✓ O núcleo do repositório são ~40 arquivos de definição de agentes em Markdown (prompts), não código — `agents/ca-maestro-planner.md` · `ca-maestro-planner`
✓ Há um app Electron (React + Tailwind) que apenas instala/atualiza/removendo esses arquivos de um repositório de plugins via IPC — `package-manager/src/main/index.ts` · `IPC_CHANNELS.APPLY_CHANGES`
✓ O app faz verificação de desatualização comparando arquivos instalados com a fonte e git pull --ff-only — `package-manager/src/main/index.ts` · `checkStaleness`
✓ Mudanças são preparadas em staging antes de aplicar — `package-manager/src/main/services/StagingService.ts` · `StagingService`
✓ Varredura do repositório de plugins para listar recursos instaláveis — `package-manager/src/main/services/RepoScanner.ts` · `scanRepo`
✓ Preload expõe API tipada ao renderer via contextBridge com contextIsolation — `package-manager/src/preload/index.ts` · `contextBridge`
✗ Skills com scripts Python auxiliares para revisão de PR (coletar contexto e gerar HTML) — `skills/arc-pr-review/scripts/collect-pr-context.py` · `collect-pr-context`

### bytedance-seed/m3-agent — descartar

- Código: 38 arquivos, 41 KB; linguagens: py 21 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (memória/RAG do zylos, F22 e 34.20, é texto local com BM25+vetor, não grafo multimodal de vídeo)

✓ Loop agente decide entre responder ou buscar na memória de vídeo, com saída parseada por regex de Action/Content — `m3_agent/control.py` · `consumer`
✓ Memórias episódicas e semânticas são geradas por LLM multimodal e inseridas em grafo de vídeo com reforço/enfraquecimento de nós por similaridade de cosseno — `mmagent/memory_processing.py` · `update_video_graph`
✓ Grafo de memória persistido em pickle com equivalências de caracteres e truncagem por clipe — `m3_agent/control.py` · `truncate_memory_by_clip`
✓ Detecção e clusterização de rostos com insightface (RetinaFace+ArcFace) e mapeamento para nós do grafo — `mmagent/face_processing.py` · `process_faces`
✓ Processamento em streaming de vídeo em clipes, gerando memórias por segmento e salvando o grafo final — `m3_agent/memorization_memory_graphs.py` · `streaming_process_video`
✓ Busca na memória por embeddings com topk e filtro temporal por clipe — `mmagent/retrieve.py` · `search`
✓ Avaliação de respostas via LLM juiz com comparação contra ground truth — `m3_agent/control.py` · `eval_answer`

### c4milo/node-webkit-agent — descartar

- Código: 36 arquivos, 24 KB; linguagens: js 16 arq., cc 6 arq., h 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Expõe domínios do protocolo DevTools (Console, Profiler, Page, Network, Runtime, Inspector) via WebSocket, sem FileSystem nem Timeline — `lib/index.js` · `module.exports`
✓ RuntimeAgent avalia expressões com eval no global e serializa objetos remotos com objectId e decycle — `lib/runtime.js` · `RuntimeAgent`
✓ DebuggerAgent ativa o depurador do processo alvo enviando SIGUSR1 e conecta um DebuggerClient — `lib/debugger/index.js` · `DebuggerAgent`
✓ DevToolsAgent faz spawn de um processo proxy Node que serve o front-end do DevTools e despacha comandos JSON 'dominio.metodo' para os agentes carregados — `index.js` · `DevToolsAgent`
✓ ConsoleAgent intercepta console.log/warn/info/error/dir/debug e encaminha como notificações Console.messageAdded — `lib/console.js` · `ConsoleAgent`
✓ PageAgent é essencialmente stub: responde false/enable vazio para métricas de dispositivo, debug borders, FPS etc. — `lib/page.js` · `PageAgent`
✓ Addons nativos C++ de profiling de CPU e heap do V8 (cpu_profiler, heap_profiler, snapshot, profile_node) via node-gyp (binding.gyp) — `src/cpu_profiler.cc` · `cpu_profiler`
✓ helpers contém decycle (remoção de ciclos de referência no estilo JSONPath $ref, copiado de cycle.js de Crockford) usado para serializar objetos para o front-end — `lib/helpers.js` · `decycle`

### cadbuildr/cadbuildr-ai-plugin — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore com 14 arquivos, todos .md/.json/.toml, e o resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `cadbuildr-ai-plugin`
✓ Manifest de plugin para Cursor — `.cursor-plugin/plugin.json` · `plugin`
✓ Configuração de servidores MCP declarativa, sem implementação de cliente ou servidor MCP — `.mcp.json` · `mcpServers`
✓ Duplicação dos mesmos skills em diretórios ocultos (.agents/skills) e visíveis (skills/), sem lógica em nenhum dos dois — `.agents/skills/broker-viewer-setup/SKILL.md` · `SKILL`
✗ Manifest de plugin do Claude Code sem código associado — `.claude-plugin/plugin.json` · `marketplace`
✗ Skill em Markdown de setup/exportação, só instruções em texto — `skills/render-export/SKILL.md` · `SKILL`
✗ Skill de setup de fundação em Markdown — `skills/foundation-setup/SKILL.md` · `SKILL`
✗ Skill de cheat sheet em Markdown — `skills/foundation-cheatsheet/SKILL.md` · `SKILL`
