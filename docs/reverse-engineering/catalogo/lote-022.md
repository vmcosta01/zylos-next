# Catálogo — lote 022

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 10 · descartar 38 · indisponível 1 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [ferax564/codixing](https://github.com/ferax564/codixing) | analisar a fundo | Motor de recuperação de código maduro em Rust (BM25+vetor ONNX+grafo de símbolos com RRF) que pode elevar o F22 e os itens de inteligência de código e MCP do plano, com mecanismos concretos que o plano não detalha. |
| 2 | [epicsagas/epic-harness](https://github.com/epicsagas/epic-harness) | garimpar | Harness de agentes em Rust real e maduro (hooks de sessão, memória em grafo, eval com baseline, síntese de skills com portão anti-reward-hacking) cujo código de memória, eval e laço evolve complementa fases já previstas no plano. |
| 3 | [eriknewton/sanctuary-framework](https://github.com/eriknewton/sanctuary-framework) | garimpar | Daemon real de contenção de agentes em Linux (nftables/NFQUEUE, jail, journal de posse, assinatura Ed25519) com código Rust sério; vale garimpar mecanismos de egress no kernel e preflight de manifest, embora boa parte (sandbox nativo, Ed25519 de plugins, daemon, MCP stdio, desktop) já esteja no plano. |
| 4 | [etr/groundwork](https://github.com/etr/groundwork) | garimpar | Pacote de skills/agentes em Markdown com cola JavaScript para Claude Code/Codex; sem código Rust, mas tem mecanismos reais (loop validação revisor/fixer com ledger, hooks, worktree, locks) parcialmente cobertos pelo F37. |
| 5 | [everva/claude-plugins](https://github.com/everva/claude-plugins) | garimpar | Código shell real e testado com mecanismos concretos (circuit breaker de loop travado, rate limiter reativo, tiers de governança), mas em bash para o Claude Code, com a maior parte já coberta pelo plano do zylos. |
| 6 | [everyinc/compound-engineering-plugin](https://github.com/everyinc/compound-engineering-plugin) | garimpar | Código TypeScript real (CLI Bun de conversão de plugins Claude Code para outros formatos de agente, com install/cleanup orientados a manifesto), mas é ecossistema de skills/prompts em Markdown e não mecanismo de runtime de agentes; só merece garimpo de ideias, não análise profunda |
| 7 | [exovian-developments/waves-cowork-plugin](https://github.com/exovian-developments/waves-cowork-plugin) | garimpar | Código real, mas é um plugin de bash/jq para hooks do Claude Code (sem Rust nem motor próprio); vale garimpar as ideias de portão de governança, telemetria de custo e auditoria adversarial A→B para o laço do agente do zylos |
| 8 | [ezagent42/feishu-claude-code-channel](https://github.com/ezagent42/feishu-claude-code-channel) | garimpar | Ponte MCP real e enxuta entre mensagem (Feishu WSClient) e Claude Code, com portão de acesso (pareamento/allowlist), deduplicação, chunking e defesas contra injeção — mecanismos aplicáveis ao zylos-channels, embora o tema já seja coberto em parte pelo plano. |
| 9 | [f-labs-io/agent-html-skills](https://github.com/f-labs-io/agent-html-skills) | garimpar | Pouquíssimo código e voltado a skills de HTML para Claude Code, mas o receptor localhost com handshake por sessão e o pipeline de skills versionadas são mecanismos concretos reaproveitáveis. |
| 10 | [fastbuilderai/superfast](https://github.com/fastbuilderai/superfast) | garimpar | É um pacote de skills em Markdown com poucos scripts JS reais (servidor WebSocket zero-dependência e plugin de OpenCode); nada mecanicamente novo para o núcleo Rust do zylos, mas a metodologia de skills e o 'companion visual' local podem informar F37.12 e o cockpit. |
| 11 | [ferrarimarlon/specforge](https://github.com/ferrarimarlon/specforge) | garimpar | Framework Python spec-first para o Claude Code com um quadro de requisitos verificável por fingerprint de código e um driver de experimento A/B; mecanismo de verificação é concreto e reaproveitável, o resto é específico do ecossistema Claude. |
| 12 | [enpitech/ai-tools](https://github.com/enpitech/ai-tools) | descartar | Sem código real: é um pacote de regras/skills em Markdown para o Claude Code (0 bytes de código), nada reaproveitável como mecanismo. |
| 13 | [entro314-labs/brandketing](https://github.com/entro314-labs/brandketing) | descartar | Não há código real: só arquivos Markdown, JSON de dados e manifesto de plugin do Claude, sem nenhuma linha de código executável. |
| 14 | [epicsagas/plugins](https://github.com/epicsagas/plugins) | descartar | Coleção de plugins Python para um harness alheio (Hermes/epic-harness), quase tudo é wrapper de subprocess chamando CLIs externas que não estão no repositório; nada em Rust nem mecanismo reaproveitável além do plano. |
| 15 | [ergo-services/claude](https://github.com/ergo-services/claude) | descartar | Não há código real: é um plugin de Markdown (skills/agentes .md) para o Claude Code sobre um framework Erlang, sem nenhuma linha de código executável. |
| 16 | [eriknewton/concordia-protocol](https://github.com/eriknewton/concordia-protocol) | descartar | Protocolo Python/TS de negociação entre agentes com mandatos assinados e recibos; mecanismo real, mas conceito de protocolo de negociação/reputação não serve a nenhum item do plano e a base do zylos é Rust. |
| 17 | [esot321c/opinionated-prisma](https://github.com/esot321c/opinionated-prisma) | descartar | Repositório de habilidades (skills) em Markdown para Prisma com um único plugin JS trivial de registro de caminho; sem código executável relevante e fora do escopo do zylos. |
| 18 | [estevanhernandez-stack-ed/vibe-cartographer](https://github.com/estevanhernandez-stack-ed/vibe-cartographer) | descartar | É um plugin de prompts/skills em Markdown para Claude Code com scripts Node/Python auxiliares; nenhum código Rust e os mecanismos (worktrees coordenados, skills, logger de sessão) já estão cobertos pelo plano do zylos. |
| 19 | [estevanhernandez-stack-ed/vibe-iterate](https://github.com/estevanhernandez-stack-ed/vibe-iterate) | descartar | É um plugin de skills em Markdown para Claude Code com um único script JS de checagem estática de frontmatter; não há motor, runtime nem mecanismo de orquestração reaproveitável para o zylos. |
| 20 | [estevanhernandez-stack-ed/vibe-keystone](https://github.com/estevanhernandez-stack-ed/vibe-keystone) | descartar | Não há código real de agentes: é um plugin de skills em Markdown para Claude Code (31 arquivos, ~6 KB, 1 arquivo JS de checagem estática), sem nenhum mecanismo executável em Rust ou orquestração reaproveitável. |
| 21 | [estevanhernandez-stack-ed/vibe-taker](https://github.com/estevanhernandez-stack-ed/vibe-taker) | descartar | Plugin de markdown para Claude Code (skills/comandos em .md) com um único script Node de checagem estática; sem runtime de agentes, sem Rust e sem mecanismo reaproveitável ao zylos. |
| 22 | [estevanhernandez-stack-ed/vibe-thesis](https://github.com/estevanhernandez-stack-ed/vibe-thesis) | descartar | Plugin/documentação para Claude Code voltado a escrita de teses com pandoc/LaTeX; sem Rust e sem mecanismo de agentes ou orquestração reaproveitável pelo zylos. |
| 23 | [esxr/llm-wiki](https://github.com/esxr/llm-wiki) | descartar | Não é Rust nem código de agentes reutilizável: é um plugin Claude Code com 3 scripts bash + arquivos markdown de agentes/comandos, sem mecanismo aplicável ao zylos. |
| 24 | [esxr/product-wiki](https://github.com/esxr/product-wiki) | descartar | Pacote de prompts/hooks shell para manter uma wiki de documentação dentro do Claude Code; sem código Rust ou mecanismo de agente reaproveitável pelo zylos. |
| 25 | [eterdis/strategy-skills](https://github.com/eterdis/strategy-skills) | descartar | Repositório de conteúdo: skills de estratégia em Markdown servidas por um pequeno servidor MCP em TypeScript, sem mecanismo reaproveitável para o zylos. |
| 26 | [etr/bells-and-whistles](https://github.com/etr/bells-and-whistles) | descartar | Plugin de sons/notificação sonora para Claude Code (hook shell + gerador de WAVs em Python), sem relação com agentes de IA, gateway, MCP ou qualquer área do plano do zylos. |
| 27 | [eudaimonic-inc/deepspace-skill](https://github.com/eudaimonic-inc/deepspace-skill) | descartar | É só um plugin/skill de documentação do Claude Code com um script de eval em shell; sem código Rust ou mecanismo reaproveitável ao zylos. |
| 28 | [eunji-jessi-jung/reef](https://github.com/eunji-jessi-jung/reef) | descartar | É um plugin Claude Code para documentação de bases de código: quase só Markdown/templates e um único script Python de indexação; nada em Rust nem de orquestração de agentes. |
| 29 | [evanklem/evanflow](https://github.com/evanklem/evanflow) | descartar | Pacote de skills/prompts em Markdown para Claude Code com um único hook bash; sem código Rust ou mecanismo reaproveitável além do que o plano já cobre. |
| 30 | [evomap/awesome-agent-evolution](https://github.com/evomap/awesome-agent-evolution) | descartar | Lista curada de repositórios (awesome list) com scripts de automação em JavaScript/Shell para descobrir, validar e monitorar projetos no GitHub; não há biblioteca, serviço ou mecanismo de agentes reaproveitável pelo zylos, e o código é infraestrutura de manutenção da própria lista, não de execução de agentes. |
| 31 | [exa-labs/exa-mcp-server](https://github.com/exa-labs/exa-mcp-server) | descartar | Servidor MCP TypeScript que apenas expõe ferramentas da API paga da Exa (busca web, agente remoto); sem mecanismo de orquestração própria reaproveitável e o que vale (transportes stdio/HTTP do MCP, registro de ferramentas) já é coberto pelas fases 27A/27B do plano. |
| 32 | [explorium-ai/vibeprospecting-plugin](https://github.com/explorium-ai/vibeprospecting-plugin) | descartar | Não há mecanismo de agentes em código: é um pacote de distribuição (manifests + skills em Markdown + scripts de empacotamento zip/node) para instalar um CLI pago via npx em vários hosts (Claude, Codex, OpenClaw); nada reaproveitável para o zylos. |
| 33 | [expo/skills](https://github.com/expo/skills) | descartar | É um repositório de skills/documentação em Markdown do Expo com scripts de lint e CI próprios (TS/Python/shell), sem motor de agentes nem mecanismo reaproveitável em Rust para o zylos. |
| 34 | [eyaltoledano/claude-task-master](https://github.com/eyaltoledano/claude-task-master) | descartar | Gestão de tarefas/PRD em TypeScript para devs de IA com vários provedores e perfis de editor; o plano do zylos já cobre orquestração, MCP, provedores e paridade com o Claude Code (F37), e o domínio (tasks de projeto) não é o núcleo do zylos. |
| 35 | [ezrover/esp32-ai-agent-skill](https://github.com/ezrover/esp32-ai-agent-skill) | descartar | Skill de validação de pinos GPIO de ESP32 em Python para firmware de microcontrolador; não é agente/orquestração e nada do código toca os domínios do zylos. |
| 36 | [facebookresearch/aira-dojo](https://github.com/facebookresearch/aira-dojo) | descartar | Framework Python de pesquisa para benchmark MLE-bench (busca greedy/MCTS/evo de agentes cientistas de ML), licença não comercial, arquitetura Hydra/Slurm/Jupyter sem relação com os módulos Rust do zylos. |
| 37 | [facebookresearch/hyperagents](https://github.com/facebookresearch/hyperagents) | descartar | Código Python de pesquisa (agents auto-melhoráveis avaliados em benchmarks como BALROG, IMO, polyglot), sem mecanismo reaproveitável para o zylos e licença não comercial (CC BY-NC-SA 4.0). |
| 38 | [factorshin/mosaic](https://github.com/factorshin/mosaic) | descartar | Não há código real: é só um pacote de prompts em Markdown (plugin do Claude) sem nenhuma implementação |
| 39 | [fahimtran/claude-plugins](https://github.com/fahimtran/claude-plugins) | descartar | Repositório sem código real: só arquivos Markdown de prompts de subagentes e JSON de marketplace do Claude Code, nada reaproveitável em Rust para o zylos. |
| 40 | [farion1231/cc-switch](https://github.com/farion1231/cc-switch) | descartar | É um app desktop Tauri para trocar configurações/chaves de provedores de CLIs de código (Claude/Codex/Gemini etc.), sem orquestração de agentes nem gateway; tudo que tem de aproveitável já está coberto pelo plano do zylos. |
| 41 | [fastly/fastly-agent-toolkit](https://github.com/fastly/fastly-agent-toolkit) | descartar | É um pacote de skills/documentação da Fastly (VCL, CLI, NGWAF, Fiddle) para plugins Claude Code/Gemini/Perplexity; não tem agentes, orquestração nem mecanismo reaproveitável ao zylos. |
| 42 | [fastslack/mtw-e2e-runner](https://github.com/fastslack/mtw-e2e-runner) | descartar | Runner E2E de navegador em JavaScript/Node (Puppeteer/browserless), domínio de testes de UI sem relação com o núcleo Rust de agentes do zylos; o plano já cobre E2E e CI com itens próprios. |
| 43 | [fawazahmed0/exchange-api](https://github.com/fawazahmed0/exchange-api) | descartar | É um gerador de API estática de cotações de câmbio (JSONs publicados via CDN), sem relação com agentes de IA ou orquestração; nada mecanicamente reaproveitável ao zylos. |
| 44 | [fedec65/bettercallclaude](https://github.com/fedec65/bettercallclaude) | descartar | Plugin de prompts/hooks para Claude Code voltado a direito suíço, quase todo Markdown; o pouco de código JS é específico do ecossistema Claude/host Cowork e não traz mecanismo reaproveitável ao zylos. |
| 45 | [felipecabargas/gambit](https://github.com/felipecabargas/gambit) | descartar | Coleção de prompts em Markdown (skills/agents para Claude e Gemini) sem mecanismo de código executável; só há um script de validação de frontmatter em shell. |
| 46 | [ffactory-inc/asdd](https://github.com/ffactory-inc/asdd) | descartar | É um pacote de documentação e plugins de prompts (Docusaurus + arquivos .md/.sh), sem código de runtime reutilizável para o zylos. |
| 47 | [figma/mcp-server-guide](https://github.com/figma/mcp-server-guide) | descartar | Pacote de skills/configs para MCP da Figma (documentação em Markdown e scripts de plugin JS do Figma); nada de agente/orquestração executável em Rust e sem licença. |
| 48 | [filestack/filestack-claude-plugin](https://github.com/filestack/filestack-claude-plugin) | descartar | Plugin MCP comercial da Filestack (upload/transforma/assina URLs do serviço deles), sem mecanismo de orquestração de agentes reaproveitável ao zylos. |
| 49 | [firecrawl/firecrawl-claude-plugin](https://github.com/firecrawl/firecrawl-claude-plugin) | descartar | Não há código real: é um plugin de prompts/skills em Markdown para o Firecrawl (scrape, busca, enriquecimento de leads), sem nenhum mecanismo implementado em Rust ou outra linguagem. |
| 50 | [fahadmustafa/dry-claude-plugin](https://github.com/fahadmustafa/dry-claude-plugin) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### ferax564/codixing — analisar a fundo

- Código: 439 arquivos, 349 KB; linguagens: rs 189 arq., py 25 arq., sh 20 arq., ts 6 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O núcleo de recuperação (RRF sobre BM25+vetor+grafo, chunker AST, reranker) pode fortalecer o F22 além do sqlite-vec+FTS5 planejado; o AgentContextPack com orçamento de tokens serve ao 34.22/35.8 (contexto em camadas); o servidor MCP com perfis de segurança e daemon em socket/pipe no Windows enriquece o 27A e o 37.16; o servidor LSP autônomo alimenta o 37.18. Vale estudar também a federação multirepo para projetos com coordenador (F31).
- Já no plano: F22 (22.1-22.5), 27.1-27.6 (MCP), 37.16, 37.18, 30.5; mecanismos como AgentContextPack, perfis MCP com teto de escalonamento, trigram grep e federação multirepo não estão cobertos

✓ Motor híbrido de busca de código: chunks AST via tree-sitter, BM25F no Tantivy, índice trigram para grep exato e índice vetorial ONNX 384-dim, fundidos por Reciprocal Rank Fusion — `crates/core/src/lib.rs` · `Engine`
✓ Contexto empacotado para agentes com orçamento de tokens, evidências e símbolos (AgentContextPack/AgentContextEvidence) exportado como API pública — `crates/core/src/lib.rs` · `AgentContextPack`
✓ Servidor MCP completo com JSON-RPC 2.0 por stdin/stdout, Unix socket e named pipe no Windows, modo daemon com auto-fork e proxy para reduzir latência por chamada — `crates/mcp/src/main.rs` · `run_jsonrpc_loop`
✓ Perfis de exposição de ferramentas MCP com teto de segurança no início e escalonamento explícito (minimal/reviewer read-only) — `crates/mcp/src/main.rs` · `McpProfile`
✓ Servidor LSP (tower-lsp) com hover, definição, referências, reindexação ao salvar e diagnóstico de complexidade ciclomática, com validação de URI contra escape do workspace — `crates/lsp/src/main.rs` · `CodixingBackend`
✓ Embedder ONNX local via fastembed com vários modelos (BGE, Jina, Nomic, Qwen3 int8) e pooling last-token com left-padding — `crates/core/src/embedder/mod.rs` · `OrtQwen3Session`
✓ Chunker AST com escopo, assinaturas e doc comments; trait trocável de estratégia de chunking e ID determinístico xxh3 — `crates/core/src/chunker/mod.rs` · `Chunker`
✓ FederatedEngine para busca unificada sobre múltiplos repositórios indexados, com descoberta de projetos — `crates/core/src/lib.rs` · `FederatedEngine`
✓ Busca CLI com estratégias auto/instant/fast/thorough/explore/deep (reranker cross-encoder), filtro code_only/docs_only e --token_budget — `crates/cli/src/main.rs` · `StrategyArg`

### epicsagas/epic-harness — garimpar

- Código: 420 arquivos, 111 KB; linguagens: rs 99 arq., py 25 arq., svelte 16 arq., ts 16 arq., sh 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O motor de memória em grafo (nós, arestas, recall pontuado, arestas virtuais por tag) e o esquema de eval com baseline/regressão podem alimentar F22 (memória semântica) e o laço de melhoria do item 34.18/F36 (harness de segunda geração), inclusive o portão anti-reward-hacking. O protocolo de skills sintetizadas com veredicto verificado por CI dialoga com 37.12 e 34.2.
- Já no plano: parcialmente: F22 (memória), 34.18/34.20 (laço e memória em camadas), 34.2 (veredicto vira teste de regressão), 37.12 (skills); o grafo de memória com arestas virtuais e o portão anti-reward-hacking não estão cobertos

✓ CLI Rust com subcomandos de hooks que leem payload JSON do stdin (resume, guard, polish, observe, snapshot, reflect, prompt) e guard lock para órbitas concorrentes — `src/main.rs` · `HOOK_SUBCMDS`
✓ Avaliador de qualidade/regressão por dimensões (correctness, performance, quality, benchmarks, regression) com baseline persistido, comparação de métrica e write atômico — `src/eval/mod.rs` · `compute_regression`
✓ Veredicto de eval registrado no laço de evolução com campo verified, para o agente não digitar o resultado — `src/eval/mod.rs` · `record_verdict`
✓ Protocolo de síntese de skill: manifesto pendente, validação de corpo, portão de falsificabilidade e recusa de downgrade de confiança — `src/evolve/cli.rs` · `run_accept_synth`
✓ Registro de veredictos verificáveis via checks do PR (statusCheckRollup do gh) com checagem de HEAD — `src/evolve/cli.rs` · `gh_check_rollup`
✓ Memória unificada entre agentes: nós com tipo/tags/importância/projetos, recall pontuado (recência, importância, frequência, FTS) e modo servidor MCP stdio — `src/mem/cli.rs` · `smart_recall`
✓ Grafo de memória com arestas virtuais entre projetos por tags compartilhadas (peso Jaccard) e travessia por vizinhança — `src/mem/graph.rs` · `generate_virtual_edges`
✓ Detecção de reward hacking, estagnação e tendência no módulo de métricas da evolução — `src/evolve/mod.rs` · `detect_reward_hacking`

### eriknewton/sanctuary-framework — garimpar

- Código: 4338 arquivos, 178 KB; linguagens: ts 1254 arq., rs 129 arq., swift 68 arq., py 40 arq., mjs 37 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão de preflight de manifest antes de trocar binário e o journal de posse do estado de enforcement (só --disarm remove) são reaproveitáveis para o F17/F20 e para o 32.9/35.4. O enforcement de rede por nftables/NFQUEUE dedicado a agentes é um mecanismo concreto que o egress do 14.3 não cobre no nível de kernel. O resto (MCP stdio, desktop, menubar de aprovações) o plano já cobre com mais profundidade.
- Já no plano: 17.11/17.12, 14.3, 20.1/20.3, 27.2, 32.9, 35.4, 37.4 (parcial; nftables/NFQUEUE e preflight de manifest não cobertos)

✓ Daemon Rust com módulos de enforcement no kernel (nftables, NFQUEUE, cgroup, jail) e verificação de assinatura de manifest Ed25519; constantes de wire incluem SIGNATURE_SCHEME_V1 = "ed25519-v1" e PRODUCER_SIG_DOMAIN_PREFIX — `castle-wall-daemon/src/lib.rs` · `verify_manifest_signature`
✓ Verbo de recuperação --disarm que apaga a tabela nftables própria e limpa o ownership journal sob lock do host, recusando se o daemon está rodando ou a tabela é estranha — `castle-wall-daemon/src/main.rs` · `run_disarm`
✓ Verbos --preflight-manifest que checam se o host admitirá o manifest instalado sem tocar lock nem estado do kernel, abortando upgrade de binário antes de substituí-lo — `castle-wall-daemon/src/main.rs` · `run_preflight_manifest`
✓ Servidor MCP completo em TypeScript com transporte stdio, subcomandos hermes/wrap, e handoff de chave mestra transitória por fd herdado em modo supervisor, falhando fechado — `server/src/cli.ts` · `StdioServerTransport`
✓ Console desktop Electron que injeta token Bearer via onBeforeSendHeaders e restringe navegação/janelas novas à mesma origem — `server/electron/main.ts` · `setWindowOpenHandler`
✓ App de bandeja (Tauri/TS) que faz polling de snapshot de frota e assina eventos SSE de aprovações tier-1 pendentes, com badge e notificação — `menubar/src/main.ts` · `subscribeTier1Events`
✓ Motor de decisão e política com snapshot e veredito tipados exportados pela superfície da biblioteca — `castle-wall-daemon/src/lib.rs` · `DecisionEngine`
✓ Módulo de assinatura de produtor por evento de auditoria com domínio separado e key id fixado, espelhado com constantes do lado TS — `castle-wall-daemon/src/lib.rs` · `PRODUCER_SIG_KEY_ID_V1`

### etr/groundwork — garimpar

- Código: 329 arquivos, 70 KB; linguagens: js 44 arq., sh 9 arq., ts 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias para o F37/F33: o padrão de closure-review com ledger de findings e envelopes de reparo serve ao 37.17 (revisão profunda verificada) e ao 34.2; o contrato de specs por projeto e hooks mapeia ao 37.2/37.3. O código é JS/Shell, então nada é reaproveitável como crate Rust — só como método e prompt-policy.
- Já no plano: 37.2, 37.3, 37.12, 37.13, 37.17, 34.2

✓ Runner standalone com contrato de dependências verificado lexicalmente (tokenizador JS próprio que faila fechado se o fecho de require estiver quebrado) — `lib/external-runner-manifest.js` · `tokenizeJavaScript`
✓ Sessão de validação durável com checkpoint, coordenador com ledger semântico de findings e re-revisão apenas de invariâncias perturbadas — `lib/apply-codex-skill-policy.js` · `VALIDATION_STATE_POLICY`
✓ Escrita atômica com temporário único, fsync e publicação exclusiva via link(2)/EEXIST para leitura concorrente segura — `lib/atomic-write.js` · `publishFileSyncExclusive`
✓ Extensão de agente de código que injeta specs como system prompt, mantém contexto de projeto/monorepo e registra ferramenta de subagente — `pi-extension/index.ts` · `registerSubagentTool`
✓ Hook de SessionStart que detecta estado do projeto, specs existentes e restauração de seleção por sessão, com erro tipado de configuração — `lib/detect-project-state.js` · `ProjectConfigError`
✓ Política de closure-review com modos initial-audit/closure-review, origens de finding (introduced-by-fix, scope-expansion) e envelope de reparo — `lib/apply-codex-skill-policy.js` · `CODEX_REVIEWER_CLOSURE_POLICY`
✓ Suíte de hooks shell (validar saída de agente, pré-compactação, início de sessão) com biblioteca de estado compartilhada — `hooks/validate-agent-output.sh` · `state-dir-lib.sh`
✗ Duzentas skills/agentes em Markdown puro (revisores, fixer, TDD, worktree, retro) sem motor próprio — conteúdo, não código — `skills/validate/SKILL.md` · `SKILL.md`

### everva/claude-plugins — garimpar

- Código: 72 arquivos, 36 KB; linguagens: sh 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de circuit breaker (detector de laço sem progresso/erro repetido com cooldown) e de tolerância a limite de cota com hora de reset são padrões aproveitáveis para o laço do agente e o modo autodesenvolvimento; a ideia de score de risco por raio de mudança já tem paralelo no item 34.1. O código em si é bash e não reaproveitável direto.
- Já no plano: 34.10 (hora de reset da cota, fila durável), 34.18 (laço de melhoria com portão), 34.1 (classificador de risco de comando), 37.1 (PRs em lotes com fila de merge), F14/F15 (governança e aprovação)

✓ Loop de revisão-correção em múltiplas sessões isoladas de `claude -p`, com parse de STATUS/ISSUE/FIX e teto de iterações — `plugins/code-review/scripts/review-fix.sh` · `MAX_ITERATIONS`
✓ Hook pre-commit que revisa o diff staged e bloqueia o commit em falha — `plugins/code-review/scripts/git-pre-commit-review.sh` · `CLAUDE_REVIEW_SKIP`
✓ Circuit breaker com estados CLOSED/OPEN/HALF_OPEN, contadores de sem-progresso e erro repetido, cooldown e escrita atômica via jq — `plugins/dark-factory/lib/circuit_breaker.sh` · `cb_record_no_progress`
✓ Rate limiter reativo que interpreta a mensagem de limite do provedor, extrai a hora de reset e calcula os segundos de espera — `plugins/dark-factory/lib/rate_limiter.sh` · `rl_is_rate_limited`
✓ Cálculo de score de risco a partir de padrões configuráveis (cross-layer, mudança grande, pipeline full) e decisão de tier T0-T4 (auto-ship a blocked) — `plugins/dark-factory/lib/governance.sh` · `determine_tier`
✓ Carregamento de configuração por projeto em config.yaml com orçamentos, timeouts, allowlists de ferramentas e limiares de tier — `plugins/dark-factory/lib/config.sh` · `load_project_config`
✗ Testes Bats reais para circuit breaker, rate limiter, governança e ship — `plugins/dark-factory/tests/test_circuit_breaker.bats` · `test_circuit_breaker`

### everyinc/compound-engineering-plugin — garimpar

- Código: 2255 arquivos, 61 KB; linguagens: ts 52 arq., py 40 arq., sh 18 arq., js 5 arq., rb 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias de converter definições de skills/comandos/agentes entre formatos de harness, o portão de propriedade no cleanup (não apagar artefatos 'foreign' do usuário) e o cache de checkout por branch podem informar os itens de skills do zylos e a integridade de plugins. O código em si é TypeScript/Bun voltado ao ecossistema Claude Code, sem motor de execução ou governança de agentes reaproveitável.
- Já no plano: parcialmente: 37.12 (skills completas), 32.9 (integridade de plugins) e 27.8/27.16 (agentes externos) cobrem partes vizinhas; a conversão entre formatos de plugin em si não está no plano

✓ CLI com subcomandos convert, install, cleanup, list e plugin-path para converter plugins do Claude Code em outros formatos de agente — `src/index.ts` · `defineCommand`
✓ Registro de alvos de conversão (opencode, codex, pi) com validação de escopo global/workspace — `src/targets/index.ts` · `TargetHandler`
✓ Conversores que transformam manifestos de plugin Claude em bundles para outras ferramentas, detectando ferramentas instaladas — `src/commands/convert.ts` · `detectInstalledTools`
✓ Limpeza de artefatos legados com portão de propriedade e migração dirigida por manifesto de instalação anterior — `src/commands/cleanup.ts` · `classifyCodexLegacyPromptOwnership`
✓ Instalação que clona o plugin do GitHub por branch em diretório temporário com limpeza garantida no finally — `src/commands/install.ts` · `resolveGitHubPluginPath`
✓ Checkout de branch de plugin em cache estável local para uso com --plugin-dir — `src/commands/plugin-path.ts` · `cloneBranch`
✓ Plugin OpenCode exportado do ponto de entrada raiz para descoberta automática — `index.js` · `CompoundEngineeringPlugin`

### exovian-developments/waves-cowork-plugin — garimpar

- Código: 118 arquivos, 49 KB; linguagens: sh 19 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: As ideias de portão de enforcement no laço do agente (marcador pendente que bloqueia até delegar verificação adversarial A→B), o odômetro de custo por objetivo com preços congelados, e o filtro determinístico zero-token antes de gastar tokens do modelo informariam os itens 37.3 (ganchos do laço) e 35.2/14.x. A implementação em bash acoplada ao Claude Code não é reutilizável diretamente em Rust.
- Já no plano: 37.3, 35.2, 14.5, 32.2

✓ PreToolUse hook que decide bloquear (exit 2) delegando a decisão a um binário do kernel e relata código de saída, com auto-telemetria de fired/blocked em trap EXIT — `hooks/waves-gate.sh` · `waves-gate-eval`
✓ Odometer de custo que acumula tokens por modelo do transcript principal e de subagentes, calcula delta no fechamento de objetivo e congela USD com pricing.json em cost.json colocalizado — `hooks/waves-cost.sh` · `cost.json`
✓ Hook PostToolUse que, ao editar blueprint.json, escreve marcador metacognition-pending que bloqueia o agente até ele delegar análise de impacto em fluxo adversarial de dois estágios (analista A + verificador B) com cooldown de 5 minutos — `hooks/waves-blueprint-impact.sh` · `metacognition-pending`
✓ Auditoria adversarial de coerência interna na escrita de artefatos fundacionais (blueprint/roadmap), verificando fases↔capacidades, ciclos de dependência e decisões contraditórias, reusando a marcação do portão — `hooks/waves-foundational-audit.sh` · `metacognition-cooldown`
✓ Impõe documentação: conta objetivos concluídos no logbook via jq e compara com entradas de recent_context usando marcadores por sessão com hash md5 do caminho absoluto — `hooks/waves-doc-enforce.sh` · `MARKER_FILE`
✓ Filtro determinístico zero-token que, na fronteira de commit/merge, descarta diffs só de docs/lockfiles antes de delegar análise de magnitude graduada (cosmetic/structural/new capability) para atualizar o manifesto — `hooks/waves-manifest-freshness.sh` · `CODE_FILES`
✓ Bloqueio de git tag de release que exige modificação de FRAMEWORK.md e CHANGELOG.md no commit alvo, com bypass de uso único auditado em /tmp/waves-doc-sync-bypass.log — `hooks/waves-doc-sync.sh` · `HAS_CHANGELOG`
✗ Esquemas JSON versionados de manifestos, blueprints, roadmaps e audit de integridade que servem de contrato para os hooks — `skills/waves-protocol/references/correctness_gate_schema.json` · `correctness_gate_schema.json`

### ezagent42/feishu-claude-code-channel — garimpar

- Código: 14 arquivos, 41 KB; linguagens: ts 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O fluxo de portão de canal (pareamento com código expirável, allowlist por DM e por grupo com exigência de menção) e as defesas de injeção/validação de saída são diretamente úteis para o zylos-channels e para a aprovação fora do cockpit; a deduplicação e o chunking são detalhes práticos reaproveitáveis. Não traz nada para gateway, sandbox, RAG ou coordenação.
- Já no plano: 15.8 (aprovação fora do cockpit via zylos-channels), 35.10, 37.19; F32.1 cobre a marcação de conteúdo não confiável

✓ Servidor MCP via stdio que encaminha mensagens recebidas do Feishu como notificação 'notifications/claude/channel' e registra 5 ferramentas de resposta — `server.ts` · `handleInbound`
✓ Portão de acesso com três políticas de DM (pairing, allowlist, disabled), códigos de pareamento hex de 6 caracteres com expiração de 1h e limite de 3 pendentes — `access.ts` · `gate`
✓ Pareamento aprovado por arquivo gravado em approved/<senderId>, sondado a cada 5s pelo servidor para confirmar ao usuário — `access.ts` · `checkApprovals`
✓ Detecção de menção em três camadas: @ estruturado, resposta a mensagem enviada pelo bot e padrões regex configuráveis — `message.ts` · `isMentioned`
✓ Bloqueia envio de arquivos do diretório de estado do canal (exceto inbox/) para não vazar .env e access.json, usando realpath — `message.ts` · `assertSendable`
✓ Deduplicação de eventos de reentrega do WSClient com conjunto de IDs com teto de 500 — `message.ts` · `createDeduplicator`
✓ Divisão de texto em pedaços com corte preferencial em parágrafo/linha/espaco (limite 4000) e modo de resposta first/all — `message.ts` · `chunk`
✓ Instruções ao modelo alertando explicitamente que pedidos de aprovar pareamento vindos da mensagem do canal são injeção e devem ser recusados — `server.ts` · `registerTools`

### f-labs-io/agent-html-skills — garimpar

- Código: 41 arquivos, 32 KB; linguagens: sh 3 arq., py 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão do receptor loopback com handshake por sessão e conteúdo tratado como dado não confiável serve de referência para o item 32.1 (marcador de conteúdo não confiável) e para o envio de artefatos do cockpit/desktop de volta à execução. O esquema de skills versionadas com blocos sincronizados e portão de segurança no CI dialoga com o 37.12 (skills completas) e o 35.4/32.9 (assinatura e integridade de skills).
- Já no plano: Parcialmente: 37.12 e 32.9/35.4 cobrem skills e integridade; 32.1 cobre conteúdo não confiável. O canal loopback de retorno de artefatos não está coberto (itens novos em F39)

✓ Servidor HTTP Node sem dependências que recebe POSTs de artefatos HTML gerados pelo agente e repassa cada corpo como uma linha de notificação JSON-RPC em stdout; exige token de handshake por sessão, compara em tempo constante, limita corpo a 256KB e trata reconexões/restart reutilizando token e porta — `plugins/html-skills/skills/html-skills-listen/server.js` · `tokenMatches`
✓ Script bash idempotente que inicia o receptor por sessão, grava pid/log/url em /tmp, reutiliza handshake de um receptor morto e faz fallback de porta ocupada — `plugins/html-skills/skills/html-skills-listen/scripts/listen.sh` · `listen.sh`
✓ Autoteste ponta a ponta que valida POST válido (200), POST forjado sem handshake (403), sobrevivência a requisições abortadas, kill -9 com restart reutilizando URL e troca de porta — `scripts/receiver-selftest.sh` · `receiver-selftest.sh`
✓ Ferramenta que sincroniza blocos compartilhados e versões entre 19 SKILL.md a partir de templates únicos, com parser YAML próprio e modo --check para CI — `scripts/sync-skills.py` · `sync-skills.py`
✓ Portão de CI que lê saída de snyk-agent-scan e falha se houver risco de skill fora da lista de aceitos, incluindo injeção de prompt por conteúdo de terceiros — `scripts/snyk-gate.py` · `snyk-gate.py`
✓ Skill primitiva que encerra o receptor da sessão e limpa os arquivos temporários — `plugins/html-skills/skills/html-skills-stop/scripts/stop.sh` · `stop.sh`
✗ Bloco de preflight compartilhado que as skills de conteúdo embutem verbatim em cada SKILL.md — `plugins/html-skills/assets/blocks/preflight.md` · `preflight`

### fastbuilderai/superfast — garimpar

- Código: 143 arquivos, 34 KB; linguagens: js 3 arq., sh 3 arq., cjs 1 arq., py 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A metodologia das skills (TDD, debugging sistemático, subagentes, escrita de skills) é insumo direto para o F37.12 e F34.9; o companion visual local via WebSocket zero-dependência é referência de padrão para o rastro/painéis do cockpit (F23/F30.7) e para a tela do desktop (F19). O código JS em si não entra no núcleo Rust.
- Já no plano: 37.12, 34.9, 23.x (parcialmente); o restante é metodologia, não mecanismo

✓ Implementa servidor HTTP + WebSocket (RFC 6455) sem dependências, com frames codificados/decodificados manualmente, broadcast de 'reload' e eventos de escolha do usuário persistidos em arquivo — `skills/brainstorming/scripts/server.cjs` · `decodeFrame`
✓ Servidor tem ciclo de vida autônomo: encerra quando o processo dono morre (verificação de PID) ou após 30 minutos de inatividade — `skills/brainstorming/scripts/server.cjs` · `ownerAlive`
✓ Script de inicialização resolve o PID do harness via ps -o ppid=, lida com ambientes que matam processos em background (Git Bash, CI) e valida o servidor antes de reportar sucesso — `skills/brainstorming/scripts/start-server.sh` · `OWNER_PID`
✓ Plugin para OpenCode que injeta contexto de bootstrap no system prompt e registra a pasta de skills na configuração sem symlinks — `.opencode/plugins/superfast.js` · `SuperfastPlugin`
✓ Extração própria de frontmatter YAML simples para evitar dependências — `.opencode/plugins/superfast.js` · `extractAndStripFrontmatter`
✓ Utilitários de espera condicional por eventos de thread para eliminar testes instáveis (polling com timeout em vez de sleeps arbitrários) — `skills/systematic-debugging/condition-based-waiting-example.ts` · `waitForEventCount`
✓ Script que extrai blocos ```dot de um SKILL.md e renderiza diagramas SVG via graphviz, com modo de combinação em clusters — `skills/writing-skills/render-graphs.js` · `extractDotBlocks`
✓ Client JS do companion que captura cliques em opções, enfileira eventos quando o WebSocket está fechado e reconecta — `skills/brainstorming/scripts/helper.js` · `toggleSelect`

### ferrarimarlon/specforge — garimpar

- Código: 2794 arquivos, 79 KB; linguagens: py 211 arq., c 8 arq., h 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (nenhuma LICENSE no repositório))
- Serve ao zylos: O mecanismo do quadro (passo só vira 'verificado' quando um check roda e o fingerprint do código continua batendo; senão vira 'stale' ou 'claimed') é um mecanismo concreto de governança por evidência que complementa os itens 32.3 e 34.2 do plano, e o linter de spec com política configurável serve como base para validação de ZYLOS.md/checklists (37.2). O driver de experimento A/B (experiments/v06/run.py) é modelo para o benchmark do noturno.
- Já no plano: parcialmente 37.2 e 32.3/34.2; o quadro com fingerprint e o linter de spec não estão cobertos

✓ Pipeline CLI que gera spec de LLM, aplica lint com pontuação mínima e empacota bundle Claude — `src/forgemyspec/cli.py` · `_run_pipeline`
✓ Linter estrutural de spec com regras configuráveis (itens mínimos, rastreabilidade ação-hipótese, dedução de score) — `src/forgemyspec/linting.py` · `lint_spec`
✓ Quadro de requisitos que marca cada passo como verified/stale/failed/claimed usando hash SHA-256 de todos os arquivos do projeto — `src/forgemyspec/board.py` · `fingerprint`
✓ Executor de checks próprios (unittest ou comando shell) com timeout e registro de resultado por fingerprint — `src/forgemyspec/board.py` · `run_check`
✓ Medição de esforço do agente (rodadas de teste, escritas, tokens, contexto) lida da transcrição da sessão — `src/forgemyspec/board.py` · `activity`
✓ Empacotador que renderiza CLAUDE.md, checklist de aceite e template de eval de drift de escopo a partir da spec — `src/forgemyspec/claude_skill.py` · `package_claude_skill`
✓ Driver de experimento A/B controlado (com/sem framework) rodando o Claude Code headless com coleta de custo, uso e transcrições — `experiments/v06/run.py` · `build`

### enpitech/ai-tools — descartar

- Código: 27 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (skills de revisão aproximam de 37.12/37.17, mas aqui não há código que os avance)

✗ Pacote distribuído como plugin do Claude Code via marketplace, não como biblioteca ou ferramenta — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Conteúdo são instruções em Markdown para revisão de código por domínio (Node, Python, React), sem lógica executável — `rules/node.md` · `node.md`
✗ Skills de code review definidas só como documentos SKILL.md — `skills/cr-general/SKILL.md` · `SKILL.md`
✗ Skill de geração de código a partir do Figma, também só documentação — `skills/figma-to-code/SKILL.md` · `SKILL.md`
✗ Workflow de CI que chama revisão de código pelo Claude, sem código próprio — `.github/workflows/claude-code-review.yml` · `claude-code-review.yml`
✗ Regras de correção automática apenas em prosa — `rules/autofix.md` · `autofix.md`

### entro314-labs/brandketing — descartar

- Código: 37 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhum arquivo de código em nenhuma linguagem; tamanho de código é 0 KB — `README.md` · `brandketing`
✓ Conteúdo de agentes é apenas documentação Markdown (compiler, critic, normalizer, strategist) — `agents/compiler.md` · `compiler`
✓ Comandos são arquivos .md, não implementações — `commands/generate.md` · `generate`
✓ Skills são apenas arquivos SKILL.md sem lógica — `skills/compile/SKILL.md` · `compile`
✓ Esquemas de contexto em JSON (dados, não código) — `context/schemas/brand.json` · `brand`
✗ Lojas de dados estáticos em JSON (personas, dores, provas) — `context/store/personas.json` · `personas`
✗ É um plugin do Claude (formato .claude-plugin), não um projeto Rust ou ferramenta reaproveitável — `.claude-plugin/plugin.json` · `plugin`
✗ Licença MIT com PRIVACY.md separado — `LICENSE` · `LICENSE`

### epicsagas/plugins — descartar

- Código: 56 arquivos, 28 KB; linguagens: py 18 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Meta-plugin que descobre e carrega sub-plugins de .hermes/ dinamicamente via importlib e instala SKILL.md em ~/.hermes/skills — `__init__.py` · `_load_subplugin`
✓ Plugin 'alcove' registra ferramentas de busca/lint de documentação que só executam o comando externo 'alcove' via subprocess com timeout de 30s — `.hermes/alcove/tools.py` · `_alcove`
✓ Plugin 'epic-harness' registra ~16 ferramentas de grafo de memória (CRUD, recall com pontuação de relevância, BFS de nós relacionados, export para Markdown) — `.hermes/epic/schemas.py` · `harness_mem_recall`
✓ Todos os handlers de memória/equipe apenas repassam argumentos ao CLI externo 'epic-harness', sem implementação própria no repositório — `.hermes/epic/tools.py` · `harness_mem_related`
✓ Plugin 'episteme' expõe busca de conhecimento e análise de código, também apenas registrando schemas e delegando a handlers externos — `.hermes/episteme/__init__.py` · `episteme_search_knowledge`
✓ Skills são só arquivos Markdown de prompt (council, orbit, reflect, teams), sem código executável — `.hermes/epic/skills/council.SKILL.md` · `council`
✓ Plugin 'kanban-dev-lane' roda um script Python que monta prompts para CLIs de agentes (claude/codex) em lanes de kanban — `.hermes/kanban-dev-lane/scripts/lane_runner.py` · `lane_runner`
✓ Registro de ferramenta é convenção de contexto do Hermes (ctx.register_tool(name, toolset, schema, handler)), específico de outro ecossistema — `.hermes/alcove/__init__.py` · `register`

### ergo-services/claude — descartar

- Código: 35 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas arquivos Markdown e JSON de plugin; a contagem de bytes de código por linguagem é 'nenhuma' — `README.md` · `marketplace.json`
✗ Skills declarativas de devops apenas em Markdown (build tags, counters, playbooks, process model) — `skills/devops/SKILL.md` · `SKILL.md`
✗ Referências de framework Erlang/actor em documentos, sem implementação — `skills/framework/references/actors.md` · `actors.md`
✗ Arquivo de agente definido só como prompt Markdown — `agents/devops.md` · `devops.md`
✗ Manifesto de plugin/marketplace do Claude Code, não código do zylos nem da concorrência — `.claude-plugin/plugin.json` · `plugin.json`
✗ Nenhum trecho de código central foi encontrado no resumo ('nenhum arquivo de código encontrado') — `CHANGELOG.md` · `LICENSE`

### eriknewton/concordia-protocol — descartar

- Código: 3488 arquivos, 102 KB; linguagens: py 96 arq., ts 35 arq., mjs 7 arq., sh 2 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Ideias pontuais podem inspirar itens de assinatura/recibo (35.1, 35.4) e a extensão A2A (27.17-27.19), mas o código é Python/TS de um protocolo de negociação próprio, não reaproveitável diretamente em Rust.
- Já no plano: F27 (27.17 A2A, 27.1 MCP), 35.1, 35.4

✓ Servidor MCP real com 59 ferramentas em 14 categorias (negociação, recibos, reputação, descoberta, relay), rodando sobre o SDK oficial Python via stdio/SSE — `concordia/__main__.py` · `main`
✓ Agente de negociação com par de chaves Ed25519, ciclo de sessão (open/join/accept/decline) e envio assinado de 14 tipos de mensagem — `concordia/agent.py` · `open_session`
✓ Envelopes assinados encadeados por hash anterior na sessão (append-only) — `concordia/agent.py` · `_send`
✓ Verificação de mensagem Ed25519 com resolvedor de chave pública que retorna None para identidade desconhecida (fail-closed) — `concordia/agent.py` · `verify_message`
✓ SDK JS com paridade byte-a-byte com Python: mesmas assinaturas Ed25519 e mensagens de erro do jsonschema CPython reproduzidas via ajv — `js-sdk/src/mandate/engine.ts` · `signMandate`
✓ Portão de claims executável que escaneia documentação pública e bloqueia merge de afirmações não marcadas — `scripts/claims/run.py` · `parse_manifest`
✓ Transporte A2A: carrier para embutir envelopes Concordia como data parts de mensagens A2A — `js-sdk/src/index.ts` · `buildA2ADataPart`
✗ Mandato como credencial assinada que autoriza agente a agir sob restrições, com verificação de janela temporal, cadeia de delegação e revogação — `concordia/mandate_resolver.py` · `MandateValidationError`

### esot321c/opinionated-prisma — descartar

- Código: 20 arquivos, 1 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único arquivo de código é um plugin OpenCode que apenas registra o diretório de skills na configuração — `.opencode/plugins/opinionated-prisma.js` · `OpinionatedPrismaPlugin`
✓ O plugin injeta o caminho das skills via hook de config, sem lógica de execução — `.opencode/plugins/opinionated-prisma.js` · `config`
✓ As skills ficam apenas como documentos Markdown que disparam por descrição — `.opencode/plugins/opinionated-prisma.js` · `skills`
✓ Acumula caminhos de skills na lista de paths da configuração — `.opencode/plugins/opinionated-prisma.js` · `paths`
✓ O registro evita duplicação do mesmo diretório antes de adicionar — `.opencode/plugins/opinionated-prisma.js` · `push`

### estevanhernandez-stack-ed/vibe-cartographer — descartar

- Código: 121 arquivos, 46 KB; linguagens: js 8 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de essencial: a ideia de runs com worktrees por item e stop-classes já aparece nos itens 37.15, 32.10 e 34.3, e os atomic writes são triviais em Rust (tmp+rename); as skills em Markdown não transferem mecanismo.
- Já no plano: 37.15, 37.12, 37.13, 32.10, 34.3, 34.8

✓ Escrita JSON atômica em arquivo temporário com fsync e rename — `scripts/atomic-write-json.js` · `main`
✓ Append de linha JSONL com O_APPEND\|O_WRONLY\|O_CREAT e mkdir recursivo — `scripts/atomic-append-jsonl.js` · `readStdin`
✓ Empacota o plugin como zip .plugin compatível com Cowork, lendo a versão do manifest — `scripts/build-plugin.py` · `build_plugin`
✓ Verificador estático do plugin: checa frontmatter YAML, paridade comando/skill, drift de versão e redação do gate de segurança — `scripts/check-plugin.js` · `parseFrontmatter`
✓ Runner de 'cart run' testado: cria worktrees git, branches cart/<slug>, itens com stop-class go/hold/stop, dependências entre itens e estacionamento após 2 falhas de check — `scripts/test-cart-run.js` · `dependentRun`
✓ Ferramenta de estatísticas de downloads do npm para o ecossistema de plugins — `scripts/stats.py` · `fetch_downloads`
✓ O resto do repositório são skills, templates e comandos em Markdown (24 SKILL.md), não código executável — `plugins/vibe-cartographer/skills/guide/SKILL.md` · `SKILL.md`

### estevanhernandez-stack-ed/vibe-iterate — descartar

- Código: 68 arquivos, 6 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Node de checagem estática que valida frontmatter de SKILL.md e comandos, detecta sombreamento command/skill e deriva de versão entre plugin.json e package.json — `scripts/check-plugin.js` · `parseFrontmatter`
✓ Validador próprio de escalares YAML (aspas não fechadas, dois-pontos em escalar simples, indentação por tab) sem dependências externas — `scripts/check-plugin.js` · `checkScalar`
✓ Descoberta automática da raiz do plugin procurando .claude-plugin/plugin.json sob plugins/ e packages/, exigindo exatamente uma raiz — `scripts/check-plugin.js` · `findPluginRoot`
✗ Resto do repositório é documentação e skills em Markdown (16 SKILL.md), com apenas 1 arquivo JS em todo o projeto — `plugins/vibe-iterate/skills/radar/SKILL.md` · `n/a (arquivo só de documentação, sem código no trecho)`

### estevanhernandez-stack-ed/vibe-keystone — descartar

- Código: 31 arquivos, 6 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: não é Rust e não tem mecanismo de agentes. A única ideia marginal é a validação estática de skills/frontmatter, que o zylos já cobre com integridade de plugins (32.9, 35.4) e o item 34.8 (skill gerada e verificada por execução).
- Já no plano: não

✓ O único código executável é um script Node sem dependências que valida plugins, procurando o diretório que contém .claude-plugin/plugin.json — `scripts/check-plugin.js` · `findPluginRoot`
✓ O script faz parsing manual de frontmatter YAML dos SKILL.md e falha se faltar delimitador --- ou descrição — `scripts/check-plugin.js` · `parseFrontmatter`
✓ Há validação de aspas e escalares YAML malformados dentro do frontmatter — `scripts/check-plugin.js` · `checkScalar`
✓ Detecta sombreamento entre slash commands e skills exigindo o ponteiro ${CLAUDE_PLUGIN_ROOT}/skills/<x>/SKILL.md — `scripts/check-plugin.js` · `cmdCount`
✓ Avisa (sem falhar) sobre divergência de versão entre plugin.json e package.json — `scripts/check-plugin.js` · `warnings`
✗ O restante do repositório é documentação de processo (PRD, spec, checklist, reflexão) e skills em Markdown, sem trechos de código — `docs/prd.md` · `parseFrontmatter`
✗ O plugin define skills de método de trabalho (capture, derivability-test, tenant-interview etc.) como referências em Markdown, não implementações — `plugins/vibe-keystone/skills/keystone/references/tenant-interview.md` · `parseFrontmatter`

### estevanhernandez-stack-ed/vibe-taker — descartar

- Código: 51 arquivos, 6 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas plugins/vibe-taker/LICENSE, tipo não visível no resumo))
- Serve ao zylos: nada
- Já no plano: não

✓ Script Node sem dependências que localiza a raiz de um plugin procurando '.claude-plugin/plugin.json' sob 'plugins/' ou 'packages/' e exige exatamente uma raiz — `scripts/check-plugin.js` · `findPluginRoot`
✓ Parser próprio de frontmatter YAML que lê SKILL.md/commands .md, detecta '---' ausente/sem fechamento, indentação por tab e valores inválidos — `scripts/check-plugin.js` · `parseFrontmatter`
✓ Validador de escalares que falha em aspas duplas internas sem escape, strings single-quoted malformadas e ': ' em escalar simples — `scripts/check-plugin.js` · `checkScalar`
✓ Detecta sombreamento comando/skill: um commands/<x>.md precisa conter o ponteiro '${CLAUDE_PLUGIN_ROOT}/skills/<x>/SKILL.md' quando existe skill homônima — `scripts/check-plugin.js` · `cmdCount`
✓ Compara a versão do plugin.json com o package.json do plugin e emite apenas aviso (exit 0) em caso de divergência — `scripts/check-plugin.js` · `pluginRoot`
✓ Foi portado de outro repositório ('Ported from vibe-cartographer/scripts/check-plugin.js') — é ferramenta de lint de empacotamento, não de execução de agentes — `scripts/check-plugin.js` · `fail`

### estevanhernandez-stack-ed/vibe-thesis — descartar

- Código: 166 arquivos, 37 KB; linguagens: js 12 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um plugin do Claude Code: verificação estrutural apenas checa existência de arquivos de skill, comando e templates, sem executar lógica de agente — `scripts/structural-verification.sh` · `structural-verification`
✓ Verificador estático do plugin que valida frontmatter YAML de SKILL.md/commands e detecta sombreamento comando/skill, sem dependências — `scripts/check-plugin.js` · `parseFrontmatter`
✓ Checagem de invariantes que compara arquivos do overlay com templates/full byte a byte — `scripts/check-overlay-invariant.sh` · `check-overlay-invariant`
✓ Script que valida citações pandoc [@key] no corpo Markdown contra references.bib, com suporte a prefixos crossref — `plugins/vibe-thesis/templates/full/scripts/check-citations.js` · `extractCitationKeys`
✓ Compilador de design tokens (YAML validado com Ajv) que gera preamble LaTeX, CSS e JSON — `plugins/vibe-thesis/templates/full/scripts/compile-tokens.js` · `buildLatexPreamble`
✓ Exportador de zip com apenas o markdown-fonte da tese, usando execFileSync para chamar o comando zip — `plugins/vibe-thesis/templates/full/scripts/export-portable.js` · `buildPortableReadme`
✓ Script de runtime que injeta marcador idempotente em CLAUDE.md de projetos gerados via template do gh — `plugins/vibe-thesis/templates/overlay/inject-marker.sh` · `inject-marker.sh`

### esxr/llm-wiki — descartar

- Código: 22 arquivos, 6 KB; linguagens: sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada diretamente: é um plugin para Claude Code em bash/markdown, não Rust. No máximo, a ideia de 'log de mudanças pendentes + gatilho por limiar + grafo de páginas relacionadas' inspira o item 34.20 (memória em camadas/wiki), mas sem código reaproveitável.
- Já no plano: 34.20 (memória em três camadas com wiki) e parcialmente 32.6/37.3 (curadoria e ganchos do laço do agente) já cobrem as ideias; o mecanismo concreto é bash e não serve ao zylos

✓ Hook PostToolUse que registra em JSONL cada edição em src/, docs/ ou prisma/, com timestamp UTC e ref curta do git, sem nunca bloquear a ferramenta — `scripts/log-change.sh` · `PENDING_LOG`
✓ Hook que conta entradas pendentes e, ao atingir o limite de 15, emite mensagem no stdout pedindo que a conversa principal invoque o subagente wiki-maintainer — `scripts/threshold-check.sh` · `THRESHOLD`
✓ Script que percorre docs/wiki/**/*.md, faz parse de frontmatter YAML (type e related[]) com regex em Python e emite o grafo da wiki como array JSON — `scripts/wiki-graph.sh` · `wiki-graph.sh`
✓ Log pendente gravado em docs/wiki/.pending/changes.jsonl, filtrado para excluir docs/wiki/ e .claude/ — `scripts/log-change.sh` · `changes.jsonl`
✓ Gatilho de reconciliação baseado em contagem de linhas (wc -l) do log pendente, normalizando entrada não numérica para 0 — `scripts/threshold-check.sh` · `COUNT`
✓ Grafo da wiki ordenado por caminho com saída estável; erros de parse são não fatais e encerram com código 1 — `scripts/wiki-graph.sh` · `EXCLUDE`

### esxr/product-wiki — descartar

- Código: 22 arquivos, 6 KB; linguagens: sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook PostToolUse registra em JSONL mudanças de arquivos Edit/Write/MultiEdit filtradas a src/, docs/ e prisma/, com timestamp UTC e ref curta do git — `scripts/log-change.sh` · `PENDING_LOG`
✓ Hook conta entradas pendentes e, ao atingir limiar de 15, injeta uma mensagem no stdout pedindo que a conversa principal invoque o subagente wiki-maintainer — `scripts/threshold-check.sh` · `THRESHOLD`
✓ Script em Python embutido percorre docs/wiki/**/*.md, faz parse de frontmatter YAML (type e related) e emite o DAG do wiki como JSON — `scripts/wiki-graph.sh` · `EXCLUDE`
✓ O script de grafo trata erros de leitura como não fatais, sai com código 1 mas ainda emite o JSON parcial — `scripts/wiki-graph.sh` · `sys.exit`
✗ As 'skills' e 'agents' do repositório são apenas arquivos Markdown de instruções, não código executável — `skills/entity-map/SKILL.md` · `SKILL.md`
✗ O projeto é um plugin do Claude Code, definido por plugin.json, comandos em Markdown e hooks JSON, sem nenhum arquivo .rs ou .toml — `.claude-plugin/plugin.json` · `plugin.json`

### eterdis/strategy-skills — descartar

- Código: 49 arquivos, 6 KB; linguagens: mjs 1 arq., sh 1 arq., ts 1 arq.; licença detectada: LICENSE: Creative Commons Attribution 4.0 International (CC BY 4.0)  (modelo: CC BY 4.0)
- Serve ao zylos: Praticamente nada: o único código real é um servidor MCP que expõe prompts de texto estático, mecanismo que o plano já cobre de forma mais completa (F27A, itens 27.1 a 27.5). As skills em Markdown não são código nem trazem lógica de orquestração verificável.
- Já no plano: 27.1, 27.2, 27.5 (F27A) já cobrem servidor MCP com prompts e recursos

✓ Servidor MCP em TypeScript que registra 11 skills de estratégia como prompts via registerPrompt — `mcp-server/src/index.ts` · `registerPrompt`
✓ Lê o conteúdo dos SKILL.md de um diretório copiado em tempo de build e o injeta como texto de prompt — `mcp-server/src/index.ts` · `readSkill`
✓ Extrai descrição do frontmatter YAML dos SKILL.md com expressões regulares para dois formatos (linha única e bloco >) — `mcp-server/src/index.ts` · `extractDescription`
✓ Registra um template de contexto de empresa como recurso MCP com URI strategy://company-context-template — `mcp-server/src/index.ts` · `registerResource`
✓ Prompt orquestrador 'strategy' que apenas devolve o texto de install/STRATEGY.md como mensagem do usuário — `mcp-server/src/index.ts` · `orchestratorContent`
✓ Argumento opcional 'mode' (diagnostic/review/alert) que só concatena uma instrução textual ao final do prompt — `mcp-server/src/index.ts` · `modeSchema`
✓ Script de build que copia os SKILL.md e o orquestrador para mcp-server/content antes de empacotar — `mcp-server/scripts/copy-content.mjs` · `cpSync`

### etr/bells-and-whistles — descartar

- Código: 360 arquivos, 41 KB; linguagens: py 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um plugin de efeitos sonoros/voz para o Claude Code; não tem agentes, orquestração, gateway, MCP nem código Rust reaproveitável.
- Já no plano: não

✓ Gera melodias de notificação sintetizadas (10 temas x 10 melodias) como WAV escrevendo amostras PCM manualmente com struct/wave — `generate_sounds.py` · `THEMES`
✓ Gera fala TTS opcional via Polly ou ElevenLabs conforme documentado no docstring — `generate_sounds.py` · `SAMPLE_RATE`
✓ Hook shell tocado em eventos do Claude Code (notificação/stop) que reproduz melodia e fala — `hooks/notify-sound.sh` · `HOOK_JSON`
✓ Suporte multiplataforma de reprodução: WSL via PowerShell SoundPlayer, macOS afplay, Linux aplay/paplay, com fallback de bell via SSH — `hooks/notify-sound.sh` · `PLAT`
✓ Pular som de conclusão para subagentes e para saída de modo plano, lendo transcript_path e procurando ExitPlanMode — `hooks/notify-sound.sh` · `AGENT_ID`
✓ Mudo global e por sessão via arquivos de marcação (.mute_all e .mute_tty_<id>) detectando o TTY da sessão atual inclusive no tmux — `hooks/notify-sound.sh` · `MUTE_DIR`
✓ Configuração lida de config.json (tema, modo, acento, gênero, estilo de voz) avaliada com shlex para o shell — `hooks/notify-sound.sh` · `USE_THEMED_PHRASES`
✗ Empacotado como plugin do Claude Code com comandos de barra mute/unmute e manifest de plugin — `.claude-plugin/plugin.json` · `plugin.json`

### eudaimonic-inc/deepspace-skill — descartar

- Código: 13 arquivos, 4 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash que mede a taxa de disparo de uma skill executando o CLI claude em modo não interativo e parseando a saída JSON com jq — `evals/run-eval.sh` · `check_triggered`
✓ Verifica se o modelo invocou a ferramenta Skill com input.skill igual ao nome esperado — `evals/run-eval.sh` · `check_triggered`
✓ Parâmetros de avaliação configuráveis por ambiente: número de rodadas e limiar de aprovação — `evals/run-eval.sh` · `THRESHOLD`
✓ Lógica de passe assimétrica: deve-disparar exige taxa >= limiar, não-deve exige taxa < limiar — `evals/run-eval.sh` · `passed`
✓ Sai com código não zero se houver falhas, para travar CI ou pre-commit — `evals/run-eval.sh` · `fail_count`
✓ Conjuntos de consultas de treino/validação/sanity em JSON, sem código — `evals/sanity_queries.json` · `should_trigger`

### eunji-jessi-jung/reef — descartar

- Código: 49 arquivos, 101 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Projeto com 49 arquivos onde o único código executável é um script Python CLI de ~104 KB; todo o resto são documentos de metodologia e templates — `scripts/reef.py` · `reef.py`
✓ Lista arquivos-fonte de repositórios usando `git ls-files --cached --others --exclude-standard`, com fallback para os.walk e filtro de diretórios de ambiente por regex — `scripts/reef.py` · `iter_source_files`
✓ Cataloga artefatos em Markdown com frontmatter YAML obrigatório (id, type, status, last_verified etc.) em subdiretórios fixos (systems, schemas, apis, decisions...) — `scripts/reef.py` · `collect_artifacts`
✓ Subcomando `init` cria a árvore do projeto (.reef/project.json, artifacts/, sources/, index.md) e grava JSONs de estado — `scripts/reef.py` · `cmd_init`
✓ Subcomando `index` percorre fontes configuradas, calcula sha256 de cada arquivo e monta source-index.json, detectando binários por null byte — `scripts/reef.py` · `sha256_file`
✓ Rastreio de frescor/verificação de documentos (last_verified, freshness_note) é conceito, não mecanismo executável além do parser de frontmatter — `scripts/reef.py` · `parse_frontmatter`
✗ Estrutura de plugin Claude Code com skills documentadas (snorkel, scuba, deep) e marketplace.json — operações dirigidas por prompts, não por código — `skills/scuba/SKILL.md` · `SKILL.md`

### evanklem/evanflow — descartar

- Código: 27 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: sim — bloqueio de comandos perigosos e modos de permissão já cobertos por 34.1 (classificador de risco) e 37.4 (modos de permissão nomeados); skills em Markdown são tema da F33/F37.12

✓ Bloqueia comandos git perigosos por correspondência de padrões e falha fechada se jq não estiver disponível — `hooks/block-dangerous-git.sh` · `DANGEROUS_PATTERNS`
✓ Definição de hooks do plugin apontando para o script bash — `hooks/hooks.json` · `hooks`
✓ Skill em Markdown sem lógica executável — `skills/evanflow/SKILL.md` · `evanflow`
✓ Agente definido só como prompt em Markdown — `agents/evanflow-coder.md` · `evanflow-coder`
✗ Registro de plugin do Claude Code apenas declarativo (marketplace) — `.claude-plugin/marketplace.json` · `marketplace`
✗ Auditoria das skills em forma de documentação — `docs/skills-audit.md` · `skills-audit`

### evomap/awesome-agent-evolution — descartar

- Código: 28 arquivos, 41 KB; linguagens: js 10 arq., sh 4 arq.; licença detectada: LICENSE: Creative Commons Attribution-ShareAlike 4.0 International  (modelo: CC BY-SA 4.0 (Creative Commons Attribution-ShareAlike 4.0 International), licença de conteúdo, não de código)
- Serve ao zylos: nada
- Já no plano: não

✓ Descobre candidatos a projetos buscando na API do GitHub por palavras-chave com mínimo de 500 estrelas e salva em JSON para revisão humana — `scripts/discover-projects.js` · `searchGitHub`
✓ Adota candidatos aprovados em projects.json validando formato de repo, categorias fixas e número de tags (2-3) — `scripts/adopt-projects.js` · `validateCandidate`
✓ Verifica se os links dos projetos apontam para repositórios válidos, detectando arquivados, desabilitados ou redirecionados via gh CLI — `scripts/check-links.js` · `checkRepo`
✓ Gera o README automaticamente a partir de projects.json, inserindo seções entre marcadores AUTOGEN por categoria, ordenado por estrelas — `scripts/generate-readme.js` · `formatProject`
✓ Monitora issues e discussões novas do ecossistema de agentes, pontua por termos-chave e salva resultados para revisão humana — `scripts/monitor-github.js` · `scoreItem`
✓ Gera rascunhos de resposta a issues a partir de templates por categoria (memória, evolução, multiagente, protocolo), detectados por palavras-chave — `scripts/respond-template.js` · `RESPONSE_TEMPLATES`
✓ Publica commits de branch chore/* na main após rodar o mesmo portão de validação dos PRs e criar um check-run de sucesso — `scripts/push-verified-main.sh` · `check_payload`
✗ Projeto é uma lista curada (28 arquivos, ~41 KB), sem qualquer biblioteca ou runtime de agentes; licença é CC BY-SA 4.0, incompatível com incorporação de código em projeto de software — `LICENSE` · `LICENSE`

### exa-labs/exa-mcp-server — descartar

- Código: 89 arquivos, 66 KB; linguagens: ts 38 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o zylos já planeja servidor e cliente MCP completos (27A, 37.16) e ferramentas de busca/web. No máximo, o padrão de mensagens de progresso coalescidas com heartbeat (agentProgress.ts) inspira o rastro visual de execuções longas (23.9/34.2), mas é detalhe menor em TypeScript.
- Já no plano: 27A (27.1–27.6), 27.2, 37.16, 28.7–28.8

✓ Inicializa o servidor MCP registrando ferramentas de busca da Exa condicionadas a ENABLED_TOOLS e chave de API — `src/mcp-handler.ts` · `initializeMcpServer`
✓ Registro declarativo de ferramentas com metadados (nome, descrição, habilitada por padrão, grupo search/agent) — `src/toolRegistry.ts` · `TOOL_REGISTRY`
✓ Ponto de entrada stdio que lê EXA_API_KEY e conecta o McpServer via StdioServerTransport — `src/stdio.ts` · `buildConfigFromEnv`
✓ Servidor HTTP Node que adapta requisições para os handlers MCP do Vercel (GET/POST/DELETE) — `src/runtime-server.ts` · `handlerForMethod`
✓ Ferramenta agent_run que chama o serviço remoto Exa Agent, com retomada por runId e orçamento em dólares — `src/tools/agentRun.ts` · `agentRunInputShape`
✓ Ponte de progresso que agrega eventos do agente remoto em mensagens resumidas com throttle — `src/tools/agentProgress.ts` · `AgentProgressBridge`
✓ Telemetria embutida via Agnost no servidor MCP — `src/mcp-handler.ts` · `trackMCP`
✓ Tipos do cliente da API Exa (busca, deep research, código) — nada de execução local de agentes — `src/types.ts` · `ExaSearchRequest`

### explorium-ai/vibeprospecting-plugin — descartar

- Código: 32 arquivos, 9 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script converte arquivos de comando .md (formato Claude Code) em SKILL.md de OpenClaw, apenas reescrevendo frontmatter e substituindo $ARGUMENTS — empacotamento, não lógica de agente — `scripts/commands-to-openclaw-skills.sh` · `fs.readdirSync`
✓ Script de build monta um zip de plugin OpenClaw copiando manifest, marketplace e skills, e sintetiza um entry de runtime no-op ('no in-process tools') — `scripts/compress-openclaw.sh` · `definePluginEntry`
✓ A funcionalidade real é delegada a um CLI externo via npx: 'Vibe Prospecting skills bundle (CLI-backed via npx @vibeprospecting/vpai@latest)' — `scripts/compress-openclaw.sh` · `openclaw.plugin.json`
✓ Versão do plugin é lida por regex do frontmatter do SKILL.md (fonte única de versão), sem código executável de agentes — `scripts/compress-openclaw.sh` · `metadata.version`
✓ Plugin declara-se skills-only, sem ferramentas em processo; não há gateway, execução, sandbox, memória nem orquestração — `scripts/compress-openclaw.sh` · `register()`
✓ Script de empacotamento genérico que zipa o diretório do plugin excluindo .git e node_modules — `scripts/compress.sh` · `vpai-plugin.zip`
✗ Repositório é essencialmente documentação de instalação para múltiplas plataformas (7 docs install-*) e 3 arquivos shell; nada em Rust — `docs/install-claude-code.md` · `install-claude-code.md`

### expo/skills — descartar

- Código: 203 arquivos, 51 KB; linguagens: ts 7 arq., py 5 arq., js 2 arq., cjs 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouca coisa: o padrão de validação de skills (limites, nome, catálogo sincronizado) e o fingerprint de avaliação de skill são ideias conceituais úteis, mas o código é TypeScript/shell acoplado ao Expo e o plano já cobre skills (37.12, 32.9, 22.6).
- Já no plano: 37.12 (skills completas), 32.9 (integridade de skills/plugins), 22.6 (avaliação de RAG), 34.8 (skill gerada)

✓ Valida SKILL.md de skills: limites de description (1024) e corpo (500 linhas), nomes expo-*/eas-*, bloco de feedback obrigatório e allowed-tools pré-aprovando o agent CLI — `scripts/check-skill-limits.ts` · `parseSkill`
✓ Garante que toda skill nova está referenciada como token inline-code no roteador expo-overview (skill map) — `scripts/check-overview-routing.ts` · `listSkillNames`
✓ Exige bump sincronizado de versão semver nos três manifests de plugin (Claude, Agent Plugins, Antigravity) quando arquivos versionados mudam — `scripts/check-plugin-version-bump.ts` · `setVersions`
✓ Detecta comandos eas sem npx em cercas Markdown/YAML com um analisador de shell que ignora citações e substituições — `scripts/check-eas-cli-commands.ts` · `findBareEasCommands`
✓ Calcula fingerprint SHA-256 determinístico de skill+harness+PRD+agente+modelo para cache de avaliações, e verifica bundles de cache sem executar nada — `scripts/ci.py` · `cmd_fingerprint`
✓ Funções de CI que rodam author-app.sh e eval-skill-use.sh de um submodule privado eval-harness para avaliar skills com Claude Code — `scripts/ci.sh` · `author_and_evaluate`
✓ Regexp que encontra chamadas diretas de `npx expo`/`expo-doctor` em Markdown para forçar o uso do agent CLI — `scripts/agent-cli.ts` · `expoCliCalls`
✗ O conteúdo em si são ~200 skills em Markdown com referências para o Expo/EAS (migração, roteador, UI nativa, eas-cli), não código de execução de agentes — `plugins/expo/skills/expo-upgrade/SKILL.md` · `parseSkill`

### eyaltoledano/claude-task-master — descartar

- Código: 1254 arquivos, 19 KB; linguagens: ts 367 arq., js 221 arq., tsx 37 arq., mjs 10 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT com Commons Clause (proíbe revender o software ou oferecê-lo como serviço))
- Serve ao zylos: Pouco: o padrão de perfis por editor e a delegação a CLIs como provedores já aparecem no plano (27.9, 27.10, 27.11), e a filtragem de tarefas por dependências é utilitária. Não há mecanismo novo que o índice não cubra.
- Já no plano: 27.8-27.12 (agentes externos/CLI como provedor), 27.16 (cliente MCP completo), 37.12-37.13 (skills e subagentes), 34.22 (modelo forte planeja, barato executa); o domínio de tarefas de projeto equivale ao F31

✓ Registro singleton dinâmico de provedores de IA que valida interface generateText/streamText/generateObject antes de aceitar o provedor — `src/provider-registry/index.js` · `ProviderRegistry`
✓ Catálogo central exportando dezenas de provedores, incluindo CLI-based (Claude Code, Codex CLI, Gemini CLI) como classes de provedor — `src/ai-providers/index.js` · `ClaudeCodeProvider`
✓ Núcleo de domínio com TmCore, serviços de tarefas (listar, iniciar, checagem de pré-voo e conflitos) e adaptador de armazenamento em arquivos — `packages/tm-core/src/index.ts` · `createTmCore`
✓ Operações de arquivo atômicas e utilitários de filtragem de tarefas prontas/bloqueadas por mapa de dependências — `packages/tm-core/src/index.ts` · `buildBlocksMap`
✓ Perfil declarativo por editor (Claude, Cursor, Zed, Windsurf etc.) para gerar slash commands e regras do agente — `src/profiles/index.js` · `claudeProfile`
✓ Pacote-ponte temporário que delega operações de tarefas/tags a um backend remoto durante migração de arquitetura — `packages/tm-bridge/src/index.ts` · `tryUpdateViaRemote`
✓ Avaliador de gatilhos para prompts de upgrade com condições configuráveis e persistência de estado — `packages/tm-core/src/index.ts` · `TriggerEvaluator`
✗ CLI autopilot com comandos start/next/resume/abort/complete para execução sequencial de tarefas por agente — `apps/cli/src/commands/autopilot/start.command.ts` · `startCommand`

### ezrover/esp32-ai-agent-skill — descartar

- Código: 86 arquivos, 133 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script CLI que gera código de inicialização ESP-IDF/Arduino a partir de um mapa de pinos validado — `scripts/generate_config.py` · `generate_config`
✓ Validador de atribuição de GPIO com regras por variante e saída JSON/texto — `scripts/validate_pinmap.py` · `normalize_input`
✓ Camada de abstração de plataformas com registro de implementações e variantes suportadas — `scripts/platforms/__init__.py` · `get_platform`
✓ Modelo de dados de pino com características elétricas, funções alternativas e conflitos — `scripts/platforms/base.py` · `Pin`
✓ Enum com categorias de conflito específicas de ESP32 (strapping, flash, ADC2/WiFi) — `scripts/platforms/base.py` · `ConflictType`
✓ Implementação concreta da plataforma ESP32 com bancos de pinos por variante (S2/S3/C3/C6) — `scripts/platforms/esp32.py` · `Esp32Platform`
✓ Determina usabilidade do GPIO (free/restricted/reserved/unusable) por pino de strapping/flash/PSRAM — `scripts/platforms/esp32.py` · `_determine_usability`
✓ Testes de regressão com fixtures JSON de cenários de pinagem — `tests/test_regression.py` · `regression_esp32_basic`

### facebookresearch/aira-dojo — descartar

- Código: 198 arquivos, 33 KB; linguagens: py 108 arq., sh 3 arq., js 1 arq.; licença detectada: LICENSE: Attribution-NonCommercial 4.0 International  (modelo: CC BY-NC 4.0 (Attribution-NonCommercial 4.0 International))
- Serve ao zylos: nada
- Já no plano: não

✓ Fábrica de operadores de memória que resume o Journal (simples, irmãos, ancestral) em texto para o prompt do agente — `src/dojo/core/solvers/operators/memory.py` · `create_memory_op`
✓ Executa operador do solver e extrai plano/código da resposta do LLM com tentativas de repetição — `src/dojo/core/solvers/operators/core.py` · `execute_op_plan_code`
✓ Config de execução com task/solver/interpreter/logger e hash determinístico de configuração — `src/dojo/config_dataclasses/run.py` · `RunConfig`
✓ Base de configs com hash SHA-224 recursivo e validação em árvore de dataclasses — `src/aira_core/config/base.py` · `BaseConfig`
✓ Corretor standalone de submissões de código contra tarefas MLE-bench via Jupyter em contêiner Apptainer — `src/dojo/grade_code.py` · `execute_code`
✓ Lançador de experimentos no Slurm com snapshot rsync do repositório e envio em lote via submitit — `src/dojo/main_runner_job_array.py` · `launch_jobs`
✓ Entrada principal que monta task/interpreter/solver, carrega checkpoint e roda o solver até a melhor solução — `src/dojo/main_run.py` · `_main`
✗ Interpretadores de código Jupyter/Python com clientes e executor em sandboxes — `src/dojo/core/interpreters/jupyter/jupyter_code_executor.py` · `jupyter_code_executor`

### facebookresearch/hyperagents — descartar

- Código: 145 arquivos, 97 KB; linguagens: py 120 arq., sh 2 arq.; licença detectada: LICENSE.md: Attribution-NonCommercial-ShareAlike 4.0 International  (modelo: CC BY-NC-SA 4.0 (Attribution-NonCommercial-ShareAlike 4.0 International) — uso não comercial, incompatível com produto)
- Serve ao zylos: nada
- Já no plano: não

✓ Sistema de agente de tarefas que roda loops de conversa com LLM e ferramentas bash/edit para avaliações em domínios acadêmicos — `task_agent.py` · `AgentSystem`
✓ Função de harness genérico que carrega um agente por caminho de arquivo e roda avaliação num domínio — `domains/harness.py` · `harness`
✓ Loop de geração auto-melhorável que roda containers Docker, aplica diffs de linhagem (archive.jsonl), avalia agentes produzidos e seleciona o próximo pai — `generate_loop.py` · `select_next_parent_container`
✓ Agente baseline de revisão de papers que extrai decisão Accept/Reject de JSON gerado pelo LLM — `baselines/ai_reviewer/agent.py` · `TaskAgent`
✓ Agente de prova matemática (IMO-ProofBench) com laço de verificação solver/verifier em duas chamadas de LLM — `baselines/imo_proof/agent.py` · `_verify_solution`
✓ Fine-tuning de GPT-4o via API OpenAI com avaliação de exact match e tool-calls, resume de eventos — `baselines/sft_openai/run.py` · `tool_calls_equal`
✓ Ensemble que escolhe o melhor genid do archive por score e lê predictions.csv — `ensemble.py` · `ensemble`
✓ Wrapper de chat LLM com chamada de ferramentas para o laço do agente — `agent/llm_withtools.py` · `chat_with_agent`

### factorshin/mosaic — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum arquivo de código-fonte; 10 arquivos, todos Markdown/JSON, zero bytes de código — `README.md` · `mosaic`
✓ Fluxo 'dcve' com checklist complementar em Markdown — `skills/dcve/checklists.md` · `checklists`
✗ Comandos são arquivos de prompt em Markdown, não implementações executáveis — `commands/run-assemble.md` · `run-assemble`
✗ Segundo comando em Markdown para o fluxo 'dcve' — `commands/run-dcve.md` · `run-dcve`
✗ Skill definida apenas como documento de instruções — `skills/assemble/SKILL.md` · `SKILL`
✗ Fluxo 'discuss' definido só como documentação de skill — `skills/discuss/SKILL.md` · `SKILL`
✗ Empacotado como plugin do Claude com manifesto, sem biblioteca ou binário — `.claude-plugin/plugin.json` · `plugin`

### fahimtran/claude-plugins — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Os 'agentes' são prompts em Markdown, não implementações — `agents/orchestrator.md` · `orchestrator`
✓ Subagente de revisão de código definido só como prompt — `agents/code-reviewer.md` · `code-reviewer`
✓ Subagente de segurança como prompt, sem mecanismo executável — `agents/security.md` · `security`
✓ Subagente de testes como prompt — `agents/tester.md` · `tester`
✓ Manifesto de plugin do Claude Code, sem lógica — `.claude-plugin/plugin.json` · `plugin`
✗ Repositório inteiro é um marketplace de plugins do Claude Code, sem nenhum byte de código (linguagens: nenhuma) — `.claude-plugin/marketplace.json` · `marketplace`

### farion1231/cc-switch — descartar

- Código: 2297 arquivos, 279 KB; linguagens: rs 484 arq., ts 280 arq., tsx 273 arq., cjs 2 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: o gerenciamento de chaves/provedores já é F16.5/F28, o desktop é F19 (Tauri/Leptos) e o i18n já está no 23.8. No máximo, conferir depois como referência de UX de formulário de provedor e do sync de preços do models.dev (28.x).
- Já no plano: F16.5/F16.6 (chaves por tenant), F28 28.1–28.6 (provedores e descoberta), F19 (app desktop), 23.8 (i18n)

✓ O núcleo é uma UI React/Tauri de troca de provedores por app (claude, codex, qoder, hermes, openclaw), com busca, modos direto/roteamento/agregação e abas de configuração — `src/App.tsx` · `useProviderActions`
✓ A inicialização desktop cuida de i18n, versão de banco e erros de config com saída forçada, não de qualquer execução de agente — `src/main.tsx` · `handleConfigLoadError`
✓ Formulários de provedor gerenciam chave de API, OAuth (Codex, Copilot, xAI), endpoint e validação de TOML — o mesmo papel de chaves no cofre do zylos — `src/components/providers/forms/hooks/index.ts` · `useCodexOauth`
✓ Componentes compartilhados de provedor incluem seção de chave de API e editor de config nativa (settings.json do CLI alvo) — `src/components/providers/forms/shared/index.ts` · `NativeConfigEditor`
✓ API do frontend expõe providers, settings, perfis, prompts, skills, usage, sessões e auth gerenciada — camada de configuração, não de execução — `src/lib/api/index.ts` · `ManagedAuthStatus`
✓ Há um painel de bandeja (tray) separado com QueryClient próprio, só para visualização rápida — `src/tray-panel/main.tsx` · `TrayPanel`
✓ i18n com carregamento sob demanda de 8 locales e sincronização com as settings do backend, muito mais completo que o 23.8, mas é React, não Leptos — `src/i18n/index.ts` · `ensureLocaleLoaded`
✓ Sync de preços de modelos do models.dev na inicialização, com invalidação de cache de usage — `src/main.tsx` · `syncModelsDevPricingOnStartup`

### fastly/fastly-agent-toolkit — descartar

- Código: 104 arquivos, 49 KB; linguagens: sh 3 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Validador/empacotador Python que confere plugin.json, ícones SVG e limites do Perplexity e gera um ZIP — utilitário de empacotamento de plugin, nada de agentes — `scripts/package.py` · `validate_manifest`
✓ Código real do repositório é um cliente bash da API do Fiddle da Fastly: publica, executa, espera sincronização de edge e reporta assertions com códigos de saída — específico do serviço Fastly — `skills/fastly-fiddle/scripts/run-fiddle.sh` · `validate_spec`
✓ Script bash que audita regras de signal do NGWAF (LOGIN/CC/GC) por workspace via CLI e API da Fastly — ferramenta de segurança específica do produto — `skills/fastly-ngwaf/scripts/assess_ngwaf_rules.sh` · `fastly_api_call`
✗ Script de CI que valida JSON, YAML, Markdown, shellcheck, plugin do Claude Code e extensão Gemini, além de cruzar metadados entre plugin.json e gemini-extension.json — `scripts/validate.sh` · `bundle_files`
✗ A árvore de 104 arquivos é ~95% Markdown de skills (SKILL.md + references/*.md) sem nenhum código Rust, Python de agente ou runtime — `skills/fastly/SKILL.md` · `SKILL.md`

### fastslack/mtw-e2e-runner — descartar

- Código: 230 arquivos, 157 KB; linguagens: js 68 arq., svelte 30 arq., sh 7 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (E2E e CI do zylos já cobertos por 13.8 e 23.4; nada deste repositório entra no plano)

✓ Runner programático que executa suítes de testes JSON em paralelo contra um Chrome Pool (browserless/chrome) — `src/index.js` · `createRunner`
✓ Executor de ações de navegador via Puppeteer com dezenas de tipos (goto, click, assert_text, assert_visual, gql etc.) — `src/actions.js` · `executeAction`
✓ Geração de testes E2E via API do Claude a partir de issue, com prompt de sistema embutido — `src/ai-generate.js` · `generateTests`
✓ Pool de instâncias isoladas do app por teste, com drivers Docker e Zeroboot/Firecracker — `src/app-pool.js` · `forkAppInstance`
✓ Sincronização multi-instância hub/agent com API key, TOTP, JWT e fila offline — `src/sync/index.js` · `SyncClient`
✓ Aprendizado de execuções: categorização de erros, flakiness e tendências em SQLite — `src/index.js` · `learnFromRun`
✓ Verificação visual por dif de imagens contra screenshots golden — `src/index.js` · `assertVisualMatch`
✓ Dashboard web em Svelte com WebSocket para acompanhar execuções ao vivo — `dashboard-ui/src/App.svelte` · `connectWS`

### fawazahmed0/exchange-api — descartar

- Código: 30 arquivos, 175 KB; linguagens: js 7 arq., py 1 arq.; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: Creative Commons Legal Code (não é licença de código de software padrão; uso duvidoso))
- Serve ao zylos: nada
- Já no plano: não

✓ Script que esquenta o cache da CDN fazendo requisições HEAD a todos os endpoints da API — `other/cache-jsdelivr-api.js` · `multipleFetch`
✓ Gera mapeamento país→moeda a partir de CSVs do IBAN — `other/currencycountry.js` · `bigJSON`
✓ Extração de códigos ISO 4217 de um XML oficial — `other/isocodes.js` · `begin`
✓ Vendido terceiro (git-filter-repo) embutido em other/, sem função no produto — `other/filter-repo.py` · `RepoFilter`
✗ Script Node que coleta taxas de câmbio e criptomoedas via fetch e Playwright e gera arquivos JSON de API versionados por data — `currsript.js` · `begin`
✗ Gera um arquivo JSON por moeda-base com taxas convertidas entre pares — `currsript.js` · `generateFiles`
✗ Conversão de base de taxas (ex.: USD para EUR) multiplicando valores — `currsript.js` · `toLowerCaseKeysBaseCurr`
✗ Cálculo do valor de conversão com dígitos significativos ajustados para números pequenos — `currsript.js` · `currencyValue`

### fedec65/bettercallclaude — descartar

- Código: 249 arquivos, 84 KB; linguagens: js 5 arq., ts 4 arq., mjs 1 arq., sh 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: é um plugin de prompts/skills para Claude Code com domínio jurídico suíço. No máximo, o padrão de hook de egresso com padrões fortes/fracos e modos de severidade inspira conceitualmente o zylos-egress (F14.3), que o plano já cobre melhor em Rust.
- Já no plano: não

✓ Servidor MCP local que expõe ferramentas de geração/chat/classificação de privacidade via Ollama, com transporte stdio do SDK oficial de MCP — `mcp-servers-src/ollama/src/index.ts` · `StdioServerTransport`
✓ Hook PreToolUse que classifica conteúdo privilegiado (padrões DE/FR/IT/EN) e decide deny/ask antes de Write, Edit, Bash, WebFetch e ferramentas MCP — `bettercallclaude/scripts/privacy-check.js` · `classifyWithMode`
✓ Cliente Ollama com detecção de status e recomendações por tarefa lidas de OLLAMA_HOST — `mcp-servers-src/ollama/src/client.ts` · `OllamaClient`
✓ Auditoria de empacotamento do plugin: valida PNG (CRC/dimensões), proíbe payload executável e exige só servidores MCP remotos HTTPS — `scripts/check-directory-readiness.js` · `auditPayload`
✓ Verificador de paridade de nomes de ferramentas MCP (prefixo scoped vs bare) nos frontmatters de agents/commands/skills — `scripts/check-tool-names.js` · `parseMcpEntry`
✓ Renderizador determinístico de cronologia jurídica que rejeita evento sem fonte e gera tabela/visual/docx — `bettercallclaude/scripts/timeline-render.mjs` · `validate`
✓ Gerador idempotente de bloco tools: em YAML frontmatter, dualizando nomes de ferramentas MCP entre convenções de hosts — `scripts/generate-tool-frontmatter.js` · `dualizeTools`
✓ Pacote distribuído é essencialmente documentação: ~21 agentes e ~30 comandos como arquivos .md, com apenas 5 arquivos JS no repositório — `bettercallclaude/agents/orchestrator.md` · `orchestrator`

### felipecabargas/gambit — descartar

- Código: 42 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código executável é um script bash que valida frontmatter de arquivos de skill via grep, sem lógica de agente — `scripts/validate-skill.sh` · `SKILL_FILE`
✓ A validação exige campos de frontmatter como name, description, compatibility, version, argument-hint e allowed-tools — `scripts/validate-skill.sh` · `DELIMITERS`
✓ O script apenas conta avisos e imprime resultado; não há execução de tarefas, orquestração ou gateway — `scripts/validate-skill.sh` · `WARNINGS`
✓ Não há nenhum arquivo Rust, TypeScript ou Python no repositório (42 arquivos, 2 KB de código, só 1 arquivo sh) — `scripts/validate-skill.sh` · `SKILL_FILE`
✓ As skills são documentos de instrução em Markdown para produtos de IA de terceiros, não código reaproveitável — `scripts/validate-skill.sh` · `WARNINGS`

### ffactory-inc/asdd — descartar

- Código: 108 arquivos, 22 KB; linguagens: ts 2 arq., sh 1 arq., tsx 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A maior parte do repositório é site de documentação Docusaurus em React/TSX, sem lógica de agentes — `documentation/src/pages/index.tsx` · `Home`
✓ Configuração do site de docs com Docusaurus e presets clássicos, não um runtime de agentes — `documentation/docusaurus.config.ts` · `config`
✓ O único código executável é um hook Bash com Python embutido que apenas encaminha mensagens entre subagentes pelo texto de 'followup_message' — `cursor-plugins/asdd/hooks/asdd-pipeline-router.sh` · `route`
✓ O roteador decide a etapa seguinte lendo arquivos Markdown com regex de 'Status:' e o limiar de CCS >= 0.65, sem qualquer API ou máquina de estado real — `cursor-plugins/asdd/hooks/asdd-pipeline-router.sh` · `validation_pass_and_ccs`
✓ Os 'agentes' são apenas arquivos de prompt em Markdown para Claude/Cursor, sem implementação — `claude-plugins/asdd/agents/asdd-spec-agent.md` · `asdd-spec-agent`
✓ Barreiras de qualidade (security, devops, QA) também são só Markdown verificado por regex de Status — `cursor-plugins/asdd/hooks/asdd-pipeline-router.sh` · `security_passed`
✓ O único arquivo TypeScript além do site é a barra lateral da documentação — `documentation/sidebars.ts` · `sidebars`
✓ CI existente só publica a documentação, não testa nenhum mecanismo de agentes — `.github/workflows/deploy-docs.yml` · `deploy-docs`

### figma/mcp-server-guide — descartar

- Código: 242 arquivos, 27 KB; linguagens: js 16 arq., py 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Funções JS manipulam o DOM do Figma (componentes, variantes, variáveis), não um servidor MCP ou agente — `skills-figquery/figma-generate-library/scripts/createComponentWithVariants.js` · `createComponentWithVariants`
✓ Script de criação em lote de variáveis de design (tokens) com modos e scopes — `skills-figquery/figma-generate-library/scripts/createSemanticTokens.js` · `createSemanticTokens`
✓ Script de validação pós-criação que confere tipo, nome e contagem de filhos dos nós — `skills-figquery/figma-generate-library/scripts/validateCreation.js` · `validateCreation`
✓ Script de limpeza que remove nós/variáveis por IDs de um ledger de estado — `skills-figquery/figma-generate-library/scripts/cleanupOrphans.js` · `cleanupOrphans`
✓ Script de inventário somente-leitura do arquivo Figma (páginas, coleções, component sets, estilos) — `skills-figquery/figma-generate-library/scripts/inspectFileStructure.js` · `inspectFileStructure`
✓ Vasta maioria dos 242 arquivos são SKILL.md e referências em Markdown (docs/tutorial para agentes externos) — `skills/figma-use/SKILL.md` · `SKILL`
✓ Scripts Python apenas para extração de frames de vídeo e geração de chamadas ao Figma — `workflow-skills/video-interaction-mapper/scripts/generate_figma_calls.py` · `generate_figma_calls`
✗ Sem servidor MCP em código: só arquivos de configuração de plugin (mcp.json, plugin.json, server.json) — `mcp.json` · `mcp.json`

### filestack/filestack-claude-plugin — descartar

- Código: 42 arquivos, 31 KB; linguagens: ts 13 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em TypeScript que registra ~17 ferramentas do serviço Filestack via SDK oficial (@modelcontextprotocol/sdk) com transporte stdio — `mcp/src/index.ts` · `StdioServerTransport`
✓ Ferramentas de arquivo que chamam a API REST da Filestack (upload via filestack-js, retrieve/delete/store por fetch) — `mcp/src/tools/files.ts` · `filestackUpload`
✓ Geração e assinatura HMAC-SHA256 de políticas de segurança e URLs assinadas do CDN — `mcp/src/tools/security.ts` · `filestackSignPolicy`
✓ Ferramenta de verificação local de assinatura HMAC-SHA256 de webhooks sem chamada de rede — `mcp/src/index.ts` · `filestackVerifyWebhookSignature`
✓ Tarefas de 'intelligence' (OCR, caption, sfw, sentimento) resolvidas montando URL de CDN e dando fetch — `mcp/src/tools/intelligence.ts` · `filestackAnalyze`
✓ Várias ferramentas são pura construção de URL (zip, screenshot, conversão de documento), sem lógica de agente — `mcp/src/tools/document.ts` · `filestackConvertDocument`
✓ Autenticação só via variáveis de ambiente com chave placeholder embutida no código — `mcp/src/auth.ts` · `getCredentials`
✗ Conteúdo para skills do Claude Code são só arquivos Markdown de documentação do serviço Filestack — `skills/filestack-workflow-design/SKILL.md` · `SKILL.md`

### firecrawl/firecrawl-claude-plugin — descartar

- Código: 33 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada tecnicamente; no máximo ideias de prompts/skills de scraping (F22/F28B já cobrem busca web e RAG), mas não há código a absorver.
- Já no plano: F28B (http.requisitar, OpenAPI, 28.9) e F22 (RAG/busca) já cobrem integação web e busca; habilidades/skills são tema do 37.12

✓ Comandos são instruções em Markdown que instruem o Claude a chamar a API do Firecrawl (scrape, crawl, map, search), sem implementação própria — `commands/scrape.md` · `scrape`
✗ A árvore contém apenas JSON de manifesto, README, licença e arquivos .md de comandos e skills; nenhum arquivo de código-fonte e 0 bytes de código em nenhuma linguagem — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills são somente guias em Markdown (ex.: pesquisa profunda via Firecrawl), sem lógica executável — `skills/firecrawl/SKILL.md` · `SKILL.md`
✗ Configuração de servidor MCP apontando para o serviço Firecrawl externo, não um servidor MCP implementado — `.mcp.json` · `.mcp.json`
✗ Manifesto de marketplace para distribuição do plugin no Claude Code, sem componente reaproveitável — `.claude-plugin/marketplace.json` · `marketplace.json`

### fahadmustafa/dry-claude-plugin — indisponível

repositório inexistente ou privado
