# Catálogo — lote 001

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 27 · descartar 21 · indisponível 1 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [andrewyng/openworker](https://github.com/andrewyng/openworker) | analisar a fundo | Código real e denso de loop de agente com governança, sandbox multi-SO e roteador de provedores em Python que supera o que o plano cobre em detalhes de implementação, embora os temas já estejam no índice |
| 2 | [addyosmani/agent-skills](https://github.com/addyosmani/agent-skills) | garimpar | A maior parte é documentação em Markdown (skills, comandos, prompts) para Claude Code/Codex CLI, mas há código shell/JS real e testado (hooks de cache HTTP com SSRF guard, filtro de blocos protegidos, linters e suite de evals) que serve de referência para skills e evals do zylos. |
| 3 | [agentskills/agentskills](https://github.com/agentskills/agentskills) | garimpar | Biblioteca de referência pequena em Python que valida/analisa skills e gera o bloco XML de skills para prompts, útil como especificação concreta para as skills do zylos, mas é código Python de referência, não Rust e não mecanismo novo. |
| 4 | [akitaonrails/ai-memory](https://github.com/akitaonrails/ai-memory) | garimpar | Código Rust real e maduro de memória de agentes (hooks de captura, wiki consolidada por LLM, sanitização tipada, MCP) com mecanismos que superam o que o F22 planeja, mas muito do escopo já está no plano. |
| 5 | [algorithmicsuperintelligence/openevolve](https://github.com/algorithmicsuperintelligence/openevolve) | garimpar | Código real e robusto, mas é um framework Python de otimização evolutiva de código (AlphaEvolve), não orquestração de agentes; só ideias isoladas servem ao zylos |
| 6 | [alishahryar1/free-claude-code](https://github.com/alishahryar1/free-claude-code) | garimpar | Código Python real e bem estruturado de gateway multi-provedor estilo Claude Code, mas AGPL e em Python, servindo mais como referência de mecanismos do que reaproveitamento direto |
| 7 | [amap-ml/skillclaw](https://github.com/amap-ml/skillclaw) | garimpar | Código Python real e testado de pipeline de evolução de skills com verificação e publicação validada, mas é ecossistema próprio (proxy/injeção em OpenClaw) e não mecanismo diretamente plugável no zylos em Rust. |
| 8 | [atomicbot-ai/atomic-agent](https://github.com/atomicbot-ai/atomic-agent) | garimpar | Código TypeScript real e denso com mecanismos concretos (laço do agente com veto de loop, portão de aprovação por regras/níveis, ACP, MCP server, avaliação GAIA) mas em outra linguagem e cobrindo terreno que o plano já mapeia — vale garimpar mecanismos, não assimilar. |
| 9 | [badlogic/pi-mono](https://github.com/badlogic/pi-mono) | garimpar | Monorepo TS/Node sem código Rust, mas com implementações concretas de codemode sobre QuickJS-WASM, laço de agente com ganchos e harness durável de conversas que servem de referência de design para o F30/F37, não para copiar código. |
| 10 | [bloopai/vibe-kanban](https://github.com/bloopai/vibe-kanban) | garimpar | Código real e maduro de orquestração de agentes de código em Rust (worktrees, executores via ACP, aprovações, PRs) útil como referência, mas quase todo já coberto pelo plano. |
| 11 | [builderio/agent-native](https://github.com/builderio/agent-native) | garimpar | Código TypeScript real e maduro de framework de ações (definição tipada, aprovação de escrita reversível, MCP embutido, cobrança de uso) que serve de referência de design, mas não é Rust nem mecanismo ausente do plano |
| 12 | [camel-ai/camel](https://github.com/camel-ai/camel) | garimpar | Framework Python massivo e real (2.243 arquivos) de agentes, mas quase tudo que interessa ao zylos já está coberto pelo plano; vale só garimpar ideias pontuais, não adotar código. |
| 13 | [cobusgreyling/goal-engineering](https://github.com/cobusgreyling/goal-engineering) | garimpar | Tooling TS/CLI real mas pequeno, centrado em convenções Grok/Claude (GOAL.md, skills, budget) — só a ideia de portão de prontidão de objetivo e estimativa de custo de turno vale garimpo; o plano já cobre o essencial |
| 14 | [cocoindex-io/cocoindex](https://github.com/cocoindex-io/cocoindex) | garimpar | É um motor de ETL/indexação incremental em Rust com memoização e reconciliação de estados-alvo — não é orquestração de agentes, mas tem mecanismos concretos úteis para o RAG/memória (F22) e reindexação incremental (22.8). |
| 15 | [codestoryai/sidecar](https://github.com/codestoryai/sidecar) | garimpar | Código Rust real de orquestração de LLM com orçamento de tokens por modelo, mas os trechos verificáveis são de configuração/clientes; licença AGPL impede assimilação direta, serve só como referência de ideias. |
| 16 | [coleam00/archon](https://github.com/coleam00/archon) | garimpar | Código real em TypeScript de fábrica de SDLC multiagente (worktree, merge queue, revisão em rodadas) com mecanismos que o plano cobre só em parte (37.15, 32.10). |
| 17 | [context-labs/halo](https://github.com/context-labs/halo) | garimpar | Código real e substancial, mas é um monitor de telemetria de traces (Electrobun/TS + engine Python com SDK da OpenAI), não um orquestrador de agentes em Rust; sem licença, serve só como referência de design de visualização de rastros |
| 18 | [deadwavewave/opencove](https://github.com/deadwavewave/opencove) | garimpar | Base de código Electron/TypeScript madura (desktop+worker HTTP+CLI) que orquestra agentes externos (Claude Code, Codex, pi) via hooks; útil como referência de produto, mas empacotamento Electron e hooks não cobrem diretamente a arquitetura Rust do zylos. |
| 19 | [decolua/9router](https://github.com/decolua/9router) | garimpar | Gateway JS local-first com MITM de TLS/HTTP2 para provedores e tunnels Cloudflare/Tailscale; mecanismos concretos, mas em JavaScript e parcialmente já cobertos pelo plano. |
| 20 | [dennishavermans/agentfile](https://github.com/dennishavermans/agentfile) | garimpar | Toolchain TypeScript madura e bem testada que descobre configurações de agentes (AGENTS.md, CLAUDE.md, skills, comandos, MCP) em repositório, compila entre alvos e audita segurança — mecanismos concretos que complementam itens do plano sem duplicá-los. |
| 21 | [exoharness/exo](https://github.com/exoharness/exo) | garimpar | Código Rust real e maduro de harness de agentes com sandbox multicata-backed (Docker/E2B/Daytona/Firecracker), egress policy, vault e MCP; vale garimpar mecanismos pontuais, pois a maioria das funções já está coberta pelo plano. |
| 22 | [firecrawl/anydoc](https://github.com/firecrawl/anydoc) | garimpar | Biblioteca Rust real e testada de conversão de documentos (docx/odt/pptx/xlsx/epub/rtf/pdf) para Markdown, útil como ingestão para RAG, mas não é agente/orquestração. |
| 23 | [getagentseal/codeburn](https://github.com/getagentseal/codeburn) | garimpar | Código real e maduro, mas é um painel de custo/uso de CLI de agentes em TypeScript/Electron (só 22 arquivos Rust); nada é plugável no zylos — vale garimpar apenas as ideias de cotas, orçamento e journal de ações com undo. |
| 24 | [ggml-org/llama.vscode](https://github.com/ggml-org/llama.vscode) | garimpar | Código real e testado de agente em extensão VS Code (TypeScript) com RAG híbrido, permissões, scheduler de comandos e bot Telegram, mas é código de host VS Code, não aproveitável diretamente em Rust exceto como referência de mecanismos. |
| 25 | [google/sam](https://github.com/google/sam) | garimpar | Agentmesh real e bem testado, mas é malha P2P em Go para descoberta/egress de serviços MCP e A2A; nada é plug-and-play em Rust, porém política de egress, enrolamento OIDC/bootstrap e metodologia de bench guardam lições que o plano não cobre por inteiro. |
| 26 | [hexo-ai/sia](https://github.com/hexo-ai/sia) | garimpar | Código Python real e testado de evolução de agentes (loop meta/feedback gerando target_agent por geração) com sandbox Docker, avaliação por tarefa e dashboard web — mecanismo concreto de laço de auto-melhoria que o plano só esboça em 34.18/F36. |
| 27 | [hkuds/openharness](https://github.com/hkuds/openharness) | garimpar | Harness de agentes em Python maduro e real (482 arquivos), mas quase tudo já está coberto pelo plano; vale garimpar detalhes pontuais (esquema de memória com assinatura/dedupe, worker headless por stdin, canais) |
| 28 | [houseofmvps/codesight](https://github.com/houseofmvps/codesight) | garimpar | Scanner TS de código-fonte que gera contexto/wiki para agentes de IA, com grafo de dependências, plugins WASM e servidor MCP — mecanismos concretos que podem inspirar o code mode e a inteligência de código do zylos, mas é TypeScript e não traz nada em Rust reaproveitável direto |
| 29 | [abhigyanpatwari/gitnexus](https://github.com/abhigyanpatwari/gitnexus) | descartar | É um produto maduro de inteligência de código (grafo, MCP, web) em TypeScript, mas a licença PolyForm Noncommercial 1.0.0 proíbe uso comercial e nada do escopo central falta ao plano do zylos. |
| 30 | [agent-infra/sandbox](https://github.com/agent-infra/sandbox) | descartar | SDK TypeScript gerado (Fern) e exemplos Python para um serviço de sandbox em contêiner na nuvem; nada de implementação de sandbox em Rust e o plano já cobre execução de código de outra forma. |
| 31 | [agent-rl/recall](https://github.com/agent-rl/recall) | descartar | É um projeto de pesquisa em Python (treinamento RL com verl + pipelines FlashRAG para o agente ReCall), sem código Rust ou mecanismo reaproveitável ao zylos; ainda há cabeçalhos Apache 2.0 herdados do verl conflitando com a licença MIT declarada. |
| 32 | [agenticnotetaking/arscontexta](https://github.com/agenticnotetaking/arscontexta) | descartar | É uma metodologia PKM em Markdown + scripts bash para Claude Code/vault Obsidian, sem nenhum código Rust nem orquestração de agentes; os mecanismos concretos (hooks de sessão, validação de schema, memória em arquivos) já são cobertos e superados pelo plano. |
| 33 | [agentr1/agent-r1](https://github.com/agentr1/agent-r1) | descartar | Framework de RL (PPO/GRPO sobre verl/vLLM) para treinar modelos de agente em Python — sem código Rust e sem mecanismo aplicável ao gateway/agentes do zylos. |
| 34 | [ai-boost/awesome-harness-engineering](https://github.com/ai-boost/awesome-harness-engineering) | descartar | Não há código de produto: é um repositório de documentação/templates de harness com um único script Python para validar URLs do README, nada reaproveitável ao Rust do zylos. |
| 35 | [alexgreensh/token-optimizer](https://github.com/alexgreensh/token-optimizer) | descartar | Plugin Python/TypeScript para economizar tokens em hosts de agentes (Claude Code/OpenCode/OpenClaw), sem nada em Rust nem mecanismo reaproveitável que o plano do zylos já não cubra com mais profundidade. |
| 36 | [anthropics/claude-cookbooks](https://github.com/anthropics/claude-cookbooks) | descartar | É majoritariamente notebooks tutoriais e exemplos Python do ecossistema Claude/Anthropic; mecanismos reais úteis (motor de regras determinístico, gateway k8s com tenant/lease) já têm equivalentes mais avançados no plano do zylos e não são Rust. |
| 37 | [arvid-pku/godel_agent](https://github.com/arvid-pku/godel_agent) | descartar | Agente Python de pesquisa acadêmica (auto-evolução de solver em benchmarks) com exec de código sem sandbox, sem relação arquitetural útil com o zylos em Rust |
| 38 | [bladed3d/voicecoach](https://github.com/bladed3d/voicecoach) | descartar | É um app desktop Tauri de transcrição de voz e coaching de vendas com React no front e captura de áudio/Vosk no Rust; a parte de 'agentes' são só prompts Markdown em .claude/agents/ e nenhum mecanismo de orquestração em código. |
| 39 | [bytedance/deer-flow](https://github.com/bytedance/deer-flow) | descartar | Base Python/TypeScript de plataforma corporativa completa demais e em pilha errada para o zylos; os mecanismos de valor (sandbox, memória, aprovação, MCP) já estão cobertos por fases do plano. |
| 40 | [christopherkahler/paul](https://github.com/christopherkahler/paul) | descartar | Coleção de arquivos Markdown (prompts, templates e workflows para o Claude Code) com um único script JS de instalação; nenhum código de execução de agentes que o zylos possa reaproveitar. |
| 41 | [dataelement/clawith](https://github.com/dataelement/clawith) | descartar | SaaS multi-inquilino completo em Python/FastAPI + React (não Rust), com mecanismos que o plano do zylos já cobre em suas próprias fases; nada do código é diretamente reaproveitável. |
| 42 | [dickwu/apple-design-skill](https://github.com/dickwu/apple-design-skill) | descartar | Praticamente todo o repositório é documentação Markdown (guia de design da Apple); o único código é um scraper Node que baixa as diretrizes, sem mecanismo reaproveitável para os agentes Rust do zylos. |
| 43 | [florianbruniaux/claude-code-ultimate-guide](https://github.com/florianbruniaux/claude-code-ultimate-guide) | descartar | É um guia de estudo sobre Claude Code (docs, skills Markdown, quiz), com código real apenas de um servidor MCP que serve o próprio conteúdo do guia — nada de orquestração de agentes executável para o zylos. |
| 44 | [foundationagents/metagpt](https://github.com/foundationagents/metagpt) | descartar | Framework Python massivo de multiagentes genérico (roles/actions/memória) que sobrepõe quase inteiramente o que o plano do zylos já cobre em Rust, sem mecanismo reaproveitável novo. |
| 45 | [gepa-ai/gepa](https://github.com/gepa-ai/gepa) | descartar | Otimizador evolutivo de prompts/agentes em Python (GEPA) — mecanismo de pesquisa Pareto/otimização por reflexão, não orquestração de agentes; não se encaixa nas fases Rust do plano. |
| 46 | [google/agents-cli](https://github.com/google/agents-cli) | descartar | É um CLI Python de scaffolding/deploy para o ecossistema Google (ADK, Cloud Run, GKE) com templates cookiecutter; não há mecanismo Rust reaproveitável que o plano do zylos ainda não cubra. |
| 47 | [haih-net/agent](https://github.com/haih-net/agent) | descartar | Aplicação web Next.js/React com n8n embutida; os trechos de código fornecidos cobrem só componentes de UI (tema, upload, popup) e não revelam nenhum mecanismo de orquestração reaproveitável para um projeto Rust. |
| 48 | [hkuds/openopc](https://github.com/hkuds/openopc) | descartar | Mecanismos de orquestração multiagente (delegação, aprovações, hooks) já cobertos pelas fases F27, F31, F37 do plano; restante é massa de prompts de persona sem valor de código. |
| 49 | [holaboss-ai/holaos](https://github.com/holaboss-ai/holaos) | descartar | SDK/app de produto SaaS em TypeScript/Electron (app-builder com recursos, ações reversíveis e MCP próprio), sem Rust e sem mecanismo que o plano do zylos ainda não cubra. |
| 50 | [agents/shepherd](https://github.com/agents/shepherd) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### andrewyng/openworker — analisar a fundo

- Código: 2779 arquivos, 474 KB; linguagens: rs 308 arq., py 303 arq., tsx 116 arq., mjs 115 arq., ts 86 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência concreta para as fases F14/F15 (governança e aprovação única: modos de permissão, outcomes duráveis, revisor com pausa), F17 (escada de sandbox com Seatbelt/Windows/netproxy) e F28/F30 (roteador por prefixo de modelo, prompt cache estável com bloco efêmero separado). É Python, então serve como desenho a portar para Rust, não como dependência.
- Já no plano: Temas cobertos por F14/F15 (14.1, 15.x), F17 (17.1-17.12, 32.5), F22 (22.x), F25.2/F37.7 (cache de prompt) e F37.4 (modos nomeados); mecanismos concretos como netproxy do sandbox, turn summary de ações sem aprovação e nudge de truncamento não estão detalhados no índice

✓ Loop de turno (TurnEngine) com chamadas de ferramenta concorrentes para leitura e ordenadas para escrita, aprovação fora de banda via approver assíncrono e resumo de ações executadas sem pedir — `coworker/engine.py` · `_summarizes_turn`
✓ Motor de permissões com modos nomeados (plan, interactive, auto, bypass-approvals) e resultados de aprovação duráveis incluindo sempre-site e sessão-somente-leitura — `coworker/engine.py` · `ApprovalOutcome`
✓ Sandbox com múltiplos provedores reais: Seatbelt no macOS, provedor para Windows e proxy de rede com perfis — `coworker/sandbox/providers/seatbelt.py` · `seatbelt`
✓ Gateway de conectores de mensagem com allowlist por plataforma, estacionamento de remetentes não autorizados e aprovação por botões interativos — `coworker/connectors/gateway.py` · `Gateway`
✓ Roteador de provedores que despacha por prefixo do modelo (ollama:, anthropic:, openai:) com cache de clientes e invalidação por mudança de config — `coworker/providers/router.py` · `ProviderRouter`
✓ Servidor FastAPI OpenAI-compatível com WebSocket de sessões, token de sidecar e porta de origem para webviews Tauri — `coworker/server/app.py` · `create_app`
✓ Memória persistente em SQLite com diretriz de quando lembrar, modo desligado que só para de aprender e deduplicação por memory_update — `coworker/agent.py` · `_MEMORY_GUIDANCE`
✗ Runner de sandbox com protocolo próprio, daemon e ferramentas de git/grep/leitura executadas dentro do sandbox — `coworker/sandbox/runner/protocol.py` · `protocol`

### addyosmani/agent-skills — garimpar

- Código: 290 arquivos, 84 KB; linguagens: js 21 arq., sh 9 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência para o formato de skills com carregamento progressivo e suites de eval com fixtures/graders (itens 37.12 e o avaliador do noturno), e o padrão de hooks do laço do agente (37.3). O mecanismo de blocos de código protegidos contra edição do agente é uma ideia possível para o F37, mas o código é bash acoplado ao Claude Code — só vale como inspiração, não para portar direto.
- Já no plano: 37.12 (skills completas), 37.3 (ganchos do laço do agente), 37.17 (revisão de código), 22.6 (conjunto de avaliação)

✓ Hook PreToolUse para WebFetch que serve cache HTTP revalidado via ETag/Last-Modified (304) e bloqueia a busca quando o conteúdo não mudou — `hooks/sdd-cache-pre.sh` · `url_is_public_https`
✓ Hook PostToolUse que grava o corpo da resposta WebFetch em cache JSON chaveado por sha256 da URL, com captura de validadores via HEAD — `hooks/sdd-cache-post.sh` · `hash_key`
✓ Suite de testes determinística para os hooks, com stub de curl no PATH e teste de SSRF contra localhost/metadata/IPv4 ofuscado — `hooks/sdd-cache-test.sh` · `seed_entry`
✓ Hook que protege blocos marcados com simplify-ignore-start/end, substituindo-os por placeholders BLOCK_<hash> durante a sessão do agente e restaurando no Stop — `hooks/simplify-ignore.sh` · `filter_file`
✓ Teste de contrato que extrai um bloco js de uma referência Markdown e o executa contra repositórios git de fixture, verificando que afrouxar restrições (cobertura, bundle) falha — `scripts/floor-guard-reference-test.js` · `makeRepo`
✓ Hook SessionStart que injeta a meta-skill using-agent-skills como additionalContext no envelope hookSpecificOutput — `hooks/session-start.sh` · `META_SKILL`
✗ Suite de evals por caso (TDD, segurança, code review etc.) com fixtures reais e graders em Markdown que checam se a skill disparou ou ficou quieta — `evals/plugin/tdd-fires-on-pasted-bug/prompt.md` · `skill-fired`

### agentskills/agentskills — garimpar

- Código: 142 arquivos, 15 KB; linguagens: py 7 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como referência canônica da spec de Agent Skills ao implementar o item 37.12 (skills completas: carregamento progressivo, rodar como subagente): as regras de validação do frontmatter e o formato <available_skills> podem ser reimplementados em Rust para zylos. O restante é documentação e logo de clientes, sem código aproveitável.
- Já no plano: 37.12 (skills completas) e 34.9 (skills de método) cobrem o uso de skills no zylos; a spec/formato de validação do frontmatter não está explicitada no plano.

✓ Parser de SKILL.md com YAML frontmatter usando strictyaml, extraindo corpo e metadados — `skills-ref/src/skills_ref/parser.py` · `parse_frontmatter`
✓ Validação de skills com limites (nome 64, descrição 1024) e checagem de nome/diretório — `skills-ref/src/skills_ref/validator.py` · `validate_metadata`
✓ Modelo de dados das propriedades de skill (name, description, license, compatibility, allowed-tools, metadata) — `skills-ref/src/skills_ref/models.py` · `SkillProperties`
✓ Geração do bloco XML <available_skills> para inclusão no prompt de sistema do agente — `skills-ref/src/skills_ref/prompt.py` · `to_prompt`
✓ CLI de referência com comandos validate, read-properties e to-prompt — `skills-ref/src/skills_ref/cli.py` · `validate_cmd`
✓ Campo experimental allowed-tools e metadata de cliente no frontmatter, definido na spec e no validador — `skills-ref/src/skills_ref/validator.py` · `ALLOWED_FIELDS`
✗ Especificação oficial do formato Agent Skills em docs, com guias de criação e avaliação de skills — `docs/skill-creation/best-practices.mdx` · `Agent Skills`

### akitaonrails/ai-memory — garimpar

- Código: 1527 arquivos, 1624 KB; linguagens: rs 406 arq., sh 114 arq., ps1 100 arq., swift 15 arq., ts 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de spool-then-drain dos hooks, a fronteira tipada Sanitized<T> e o schema de consolidação em versões encadeadas (não destrutiva) melhorariam o F22 (22.5/22.8) e o 34.20/35.6, que hoje só planejam RAG local e barreiras entre projetos sem esse desenho de captura/curadoria. O reclaim de versões de ledger e o spool com exit 0 são detalhes de robustez difíceis de acertar de primeira e vale参考 para 37.3. O resto (provedores LLM, desktop, relay, wikisync) duplica o que o zylos já tem ou planeja.
- Já no plano: F22 (22.1-22.8), 34.20, 35.6, 35.8, 37.3; parcialmente 32.6 e 27A (MCP)

✓ Hooks do agente (Claude Code, Codex, OpenCode) spoolam eventos localmente e drenam em lote para POST /hook/batch, saindo com código 0 para nunca bloquear o agente; a ingestão passa por Sanitizer como fronteira tipada antes de gravar observações — `crates/ai-memory-hooks/src/lib.rs` · `hook_router`
✓ Pipeline de consolidação estilo LLM Wiki: reescreve páginas de sessão via LLM como versões encadeadas (não sobrescrita destrutiva), com curadoria, lint de contradição, dedup por embedding (dbscan/cosine) e varredura de retenção — `crates/ai-memory-consolidate/src/lib.rs` · `run_sweep`
✓ Client-side scrub de privacidade puro-compute (sem IO) no companheiro de clientes, além do Sanitizer do núcleo com limites de bytes por observação — `companions/ai-memory-client/src/scrub.rs` · `scrub`
✓ Abstração de provedores LLM com clientes tipados por provedor (Anthropic, OpenAI/Codex OAuth, Gemini/Vertex, Copilot, Ollama/vLLM), schema estrito via serde que rejeita campos desconhecidos, fallback com circuit breaker e agendador de concorrência por projeto — `crates/ai-memory-llm/src/lib.rs` · `FallbackLlmProvider`
✓ Embeddings locais e rerank local opcionais (BGE small, E5 multilingual, HS rerank) atrás da feature local-embeddings, com download/cachê de modelo versionado — `crates/ai-memory-llm/src/lib.rs` · `LocalEmbedder`
✓ Servidor MCP com superfície de ferramentas deliberadamente estreita, perfis de ferramenta, versão do protocolo fixada, auth dupla (humano + máquina) e métricas — `crates/ai-memory-mcp/src/lib.rs` · `AiMemoryServer`
✓ Comandos de manutenção de store com raciocínio de integridade: compact (VACUUM + rebuild de FTS5), reclaim de versões de ledger supersedidas por prefixo de bytes, backfill com conserto de timestamps — `crates/ai-memory-cli/src/cli.rs` · `ReclaimLedgerVersionsArgs`
✗ Sincronização bidirecional wiki-arquivo com escrita atômica e guarda de filesystem, mais relay com fila, ack, identidade e fsguard — `companions/ai-memory-wikisync/src/bidi.rs` · `bidi`

### algorithmicsuperintelligence/openevolve — garimpar

- Código: 621 arquivos, 219 KB; linguagens: py 52 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: As ideias aproveitáveis são conceituais, não o código (Python, domínio diferente): checkpoints atômicos com verificação de identidade ao retomar (casa com 37.5), isolamento de logs por execução (F14.6), e o padrão de banco de programas com ancestralidade/generation que poderia inspirar o rastro e o modo autodesenvolvimento (34.14). O motor evolutivo em si não é arquitetura de agente e não tem análogo no plano.
- Já no plano: parcial: 34.14 (modo autodesenvolvimento), 37.5 (checkpoints), F14.6 (rastro); o núcleo evolutivo (MAP-Elites, ilhas, co-evolução) não é coberto nem encaixa nas fases

✓ Controlador que orquestra prompt sampler, ensemble de LLMs, avaliador e banco de programas, com rastro de evolução configurável (formato, incluir código/prompts/falhas) — `openevolve/controller.py` · `OpenEvolve`
✓ Banco de programas com dataclass Program (id, code, parent_id, generation, iteration_found) e métricas somadas com proteção contra NaN — `openevolve/database.py` · `ProgramDatabase`
✓ API de biblioteca que aceita programa como caminho, string ou lista; wrapa código sem marcadores em EVOLVE-BLOCK-START/END e serializa avaliador callable via cloudpickle para subprocessos — `openevolve/api.py` · `run_evolution`
✓ Co-evolução alternada entre duas populações contra coortes de campeões congelados, com checkpoint atômico (grava em temp e replace) e verificação de identidade ao retomar — `openevolve/coevolution.py` · `run_coevolution`
✓ Config com ensemble de modelos com pesos, propagação de provider (openai, claude_code, copilot_cli), orçamento por chamada e resolução de ${VAR} para chaves — `openevolve/config.py` · `LLMModelConfig`
✓ CLI que sobrepõe config por flags, retoma de diretório de checkpoint e imprime métricas do melhor programa ao final — `openevolve/cli.py` · `parse_args`
✓ Erro dedicado quando todas as iterações falham sem candidato (endpoint inalcançável), tratado pela CLI sem traceback — `openevolve/controller.py` · `EvolutionFailedError`
✓ Logging isolado por execução com run_id, filtro de isolamento entre execuções concorrentes e prefixo de logger opcional — `openevolve/controller.py` · `RunIsolationFilter`

### alishahryar1/free-claude-code — garimpar

- Código: 1215 arquivos, 72 KB; linguagens: py 566 arq., js 6 arq., ps1 5 arq., sh 3 arq., cjs 1 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (incompatível com incorporação direta; só referência de conceitos))
- Serve ao zylos: Referência de design para o gateway (28A): cache de clientes de provedor por chave com dedup de criação, probe/diagnóstico de provedores locais e fallback de modelo. O gate de loopback + no-store do admin serve de inspiração para o cockpit/gateway (18.5, 18.6). A árvore de mensagens com claim exclusivo dialoga com 31.4 e 35.10, mas já é coberto pelo plano em termos próprios.
- Já no plano: Parcial: 28.1-28.6 (provedores locais e diagnóstico), 18.5/18.6 (cockpit servido e cabeçalhos de segurança), 34.22 (modelo forte planeja, barato executa), 35.10 (preempção de geração)

✓ Gateway FastAPI que expõe formatos Anthropic, OpenAI chat/responses e Gemini na mesma app, com handlers de erro por protocolo de fio — `src/free_claude_code/api/app.py` · `create_app`
✓ Runtime de provedores com cache por (provider_id, api_key_number), criação lazy com deduplicação de tasks asyncio e cleanup que cancela construções em andamento — `src/free_claude_code/providers/runtime/runtime.py` · `ProviderRuntime`
✓ Árvore de conversação de mensageria com grafo de nós pai/filho, snapshot serializável, validação de referências duplicadas e filas de execução com claim exclusivo e checkpoint/rollback — `src/free_claude_code/messaging/trees/runtime.py` · `MessageTree`
✓ Admissão atômica de mensagens: rejeita duplicado, enfileira ou reivindica exclusivamente o nó, sob asyncio.Lock — `src/free_claude_code/messaging/trees/runtime.py` · `enqueue_or_claim`
✓ Interface de administração local com gate de segurança que só admite host, authority e origin de loopback, bloqueando DNS rebinding trivial — `src/free_claude_code/api/admin_security.py` · `require_loopback_admin`
✓ Middleware que força Cache-Control: no-store em toda a superfície /admin, inclusive nas respostas de erro geradas fora do middleware — `src/free_claude_code/api/admin_cache.py` · `AdminNoStoreMiddleware`
✓ Catálogo de dezenas de provedores (locais e pagos) com diagnóstico de provedor local por probe HTTP e contas conectadas com modos de login — `src/free_claude_code/api/admin_routes.py` · `PROVIDER_CATALOG`
✗ Módulo de fallback de modelo com decisão, runner e traces dedicados no application layer — `src/free_claude_code/application/model_fallback/decision.py` · `model_fallback`

### amap-ml/skillclaw — garimpar

- Código: 117 arquivos, 169 KB; linguagens: py 59 arq., sh 3 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia reaproveitável é o laço de evolução de skills a partir de trajetórias de sessões com portão de publicação validada (métricas mínimas, aprovações, rejeições), que dialoga com F32.6 e 35.9 como referência de desenho. A infraestrutura (proxy Python, Nacos, OpenClaw) não serve ao zylos em Rust; no máximo o formato de bundle versionado de skill inspira o 37.12.
- Já no plano: parcialmente: F32.6 (aprendizado em segundo plano e curador de memória/skills), 34.20 (memória em três camadas) e 37.12 (skills completas) cobrem as ideias; o pipeline de evolução com validação por clientes não tem item próprio

✓ Servidor de evolução que drena sessões de storage compartilhado, agrega por skill e deixa o LLM decidir entre melhorar/otimizar/pular cada skill — `evolve_server/__init__.py` · `EvolveServer`
✓ Motor de evolução dirigido por agente: prepara workspace, roda o agente OpenClaw e coleta mudanças de skills do workspace em cada ciclo — `evolve_server/engines/agent.py` · `AgentEvolveServer`
✓ Publicação de skills versionada com bundle de arquivos, SHA-256 de conteúdo e tree_sha256, e registro de IDs persistente — `evolve_server/engines/agent.py` · `SkillIDRegistry`
✓ Modo de publicação 'validated' que só publica skill candidata após número mínimo de resultados de validação e aprovações de clientes, com limite de rejeições — `evolve_server/__main__.py` · `_build_config_from_args`
✓ Pré-processamento de sessões em camada dupla: trajetória programática sem perda de informação mais análise causal feita por LLM — `evolve_server/pipeline/summarizer.py` · `summarize_sessions_parallel`
✓ Resumo paralelo de sessões com cliente LLM Anthropic Messages próprio e backoff exponencial — `evolve_server/engines/agent.py` · `_AnthropicMessagesLLMClient`
✓ Hub de skills no Nacos com ciclo de vida draft/review/publish (upload, submit, pull) demonstrado com MockTransport — `skillclaw/nacos_skill_hub.py` · `NacosSkillHub`
✓ CLI com daemon, PID file, healthz, status e diagnóstico de integração, com cuidado para Windows (DETACHED_PROCESS) e POSIX (start_new_session) — `skillclaw/cli.py` · `_spawn_daemon_process`
✗ Verificador opcional de skill com pontuação mínima exigida antes do upload — `evolve_server/pipeline/skill_verifier.py` · `skill_verifier`

### atomicbot-ai/atomic-agent — garimpar

- Código: 6914 arquivos, 29 KB; linguagens: ts 3273 arq., tsx 164 arq., mjs 85 arq., sh 10 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de veto de loop por fingerprint, cobertura de leitura e recuperação de turno falho podem informar os itens 32.3, 34.10 e o laço do F14; a compactação de resultados de ferramenta dialoga com 35.8; o harness GAIA com adaptadores é referência para evals. Como é TypeScript, tudo serve como inspiração de desenho, não como código reaproveitável.
- Já no plano: Em partes: F14 (laço/governança), 35.8 (contexto em camadas), 34.10 (resiliência de turno), 27A/27C (MCP/ACP), 22.6 (conjunto de avaliação); o harness GAIA com adaptadores múltiplos e o AtomicMail não têm equivalente no índice.

✓ Laço do agente com detecção e veto de loop por fingerprint de chamada/ferramenta, mais detecção de cobertura de leitura repetida e recuperação de falhas de parse/conclusão vazia — `src/agent/index.ts` · `ToolLoopTracker`
✓ Perfis de agente em arquivo com lista de permissão de ferramentas compilada (PROFILE_ALWAYS_ALLOWED) — `src/agent-profiles/index.ts` · `compileToolAllowlist`
✓ Portão de aprovação com níveis, categorias, regras persistidas em arquivo e escopo de sessão — `src/approval/index.ts` · `ApprovalGate`
✓ CLI extensa com comandos concretos: serve HTTP com tokens por papel, pair por QR, mcp-server stdio, acp para editores, overnight com teto de dinheiro/tempo, task durável, usage de custo — `src/cli/index.ts` · `acpCommand`
✓ Compressão de resultado de ferramenta e resumo de log para economia de contexto — `src/compressor/index.ts` · `compressToolResult`
✓ E-mail do agente com registro por proof-of-work e gatilho por inbox com teto de tarefas por poll — `src/atomic-mail/index.ts` · `AtomicMailTrigger`
✓ Integração Composio montada através do cliente MCP existente com sessões e contas multi-app — `src/composio/index.ts` · `buildComposioServerConfig`
✗ Avaliação GAIA-L1 com adaptadores para múltiplos agentes, lock de ambiente e preservação de rastros — `eval-agents/harness/index.ts` · `environment-lock.ts`

### badlogic/pi-mono — garimpar

- Código: 6542 arquivos, 87 KB; linguagens: ts 2300 arq., tsx 277 arq., cs 56 arq., swift 51 arq., mjs 47 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referências de design para o F30 (ponte JSON-RPC no executor WASM, declarações tipadas geradas dos esquemas, limites de saída e orçamento de interrupção no codemode), para os ganchos do laço do agente do 37.3 (eventos before/after com possibilidade de alterar a chamada) e para o 37.5 (conversas rewindáveis com checkpoint no harness durável). Nada é aproveitável como código, pois é tudo TypeScript/Node.
- Já no plano: F30 (30.1-30.5), F37 (37.3, 37.5, 37.6)

✓ Loop de agente com filas de steering/follow-up separadas, modo de drenagem configurável e abort sinalizado — `packages/agent/src/agent.ts` · `PendingMessageQueue`
✓ Ganchos before/after de chamada de ferramenta e preparação de próximo turno no construtor do agente — `packages/agent/src/agent.ts` · `AgentOptions`
✓ Sandbox de codemode executando JS via QuickJS compilado em WASM, com limites de saída e orçamento de interrupção — `packages/codemode/src/index.ts` · `loadQuickJSWasm`
✓ Sandbox de codemode embutido e remoto (protocolo de troca host/arena) como caminhos alternativos de execução — `packages/codemode/src/index.ts` · `RemoteCodemodeSandbox`
✓ Geração de declarações TypeScript a partir de esquemas de ferramentas para o programa chamar APIs tipadas — `packages/codemode/src/index.ts` · `renderDeclarations`
✓ CLI de agente de código com modos interativo, print e RPC/JSON para uso programático — `packages/coding-agent/src/index.ts` · `runRpcMode`
✓ Sistema de extensões com eventos tipados de cada ferramenta (Bash, Edit, Read, Write etc.) e resultado que pode bloquear/alterar a chamada — `packages/coding-agent/src/index.ts` · `ToolCallEventResult`
✓ Harness durável com conversas rewindáveis, tasks com checkpoint e submissões persistidas em store documental — `packages/durable/src/index.ts` · `RewindableConversationDocFamilyToken`
✓ Compaction com cálculo de tokens, ponto de corte e resumo de ramificação — `packages/coding-agent/src/index.ts` · `findCutPoint`

### bloopai/vibe-kanban — garimpar

- Código: 2243 arquivos, 16 KB; linguagens: rs 449 arq., tsx 404 arq., ts 292 arq., js 10 arq., sh 9 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria de referência concreta para os itens de coordenação com worktrees paralelos e para o zylos cuidar dos próprios PRs (normalização de provedores de git host, rastreio de PR, ciclo executor/sessão/aprovação). O cliente e a descoberta ACP já têm equivalente no F27, então o valor é de comparação de desenho, não de cópia direta.
- Já no plano: em parte: F27 (27.15-27.28, ACP), 37.1, 37.13, 37.15, 32.10 (worktrees e PRs); o aglomerado kanban/sessões de executor pode informar F31

✓ Trait central de deployment que agrega serviços de container, git, eventos SSE, approvals e autenticação num único contexto — `crates/deployment/src/lib.rs` · `Deployment`
✓ Serviço de banco SQLite com pool sqlx, migrações versionadas e correção automática de checksum em Windows — `crates/db/src/lib.rs` · `DBService`
✓ Trait unificada de provedores de git host (GitHub e Azure DevOps) com enum_dispatch para criar/ler PRs e comentários — `crates/git-host/src/lib.rs` · `GitHostProvider`
✓ Servidor SSH embutido sobre WebSocket com autenticação por chave Ed25519 contra sessões de assinatura de relay — `crates/embedded-ssh/src/lib.rs` · `run_ssh_session`
✓ Crate de executores com descoberta de agentes, clientes ACP, perfis, aprovações e configuração MCP — `crates/executors/src/lib.rs` · `executor_discovery`
✓ Modelo de dados com histórico de 80+ migrações cobrindo workspaces, sessões de executor, worktrees e rastreio de PRs — `crates/db/src/models/workspace.rs` · `WorkspaceError`
✓ Fluxo de eventos via SSE com histórico e stream incremental do repositório de mensagens — `crates/deployment/src/lib.rs` · `stream_events`

### builderio/agent-native — garimpar

- Código: 35897 arquivos, 46 KB; linguagens: ts 10374 arq., tsx 3235 arq., mjs 78 arq., rs 64 arq., swift 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como referência de design para o contrato de ferramentas do zylos: aprovação de escrita reversível (aprimora F15), contratos de erro/saída tipados por ferramenta, e o runtime de automação com retry/callback (dialoga com F21). Nada portável como código, pois tudo é TypeScript/React.
- Já no plano: Aprovação de escrita está em F15 (15.1-15.9), cobrança/gasto em 35.2 e 16.7, MCP em F27A, automações/SOAR em F21, controle de navegador em 32.14/34.24; os mecanismos de referência (middleware, contrato de erros por ação) não têm item dedicado

✓ Framework de ações tipadas com exportação de ferramentas para AI SDK, Anthropic e OpenAI, código gerado e servidor MCP stdio/HTTP — `packages/actions/src/index.ts` · `runStdioMcpServer`
✓ Política de aprovação para escritas reversíveis em linha, com verificador de aprovação e predicado de necessidade — `packages/core/src/index.ts` · `createReversibleWriteApprovalPolicy`
✓ Ações têm contrato de erros e contratos de saída verificáveis (falha tipada e validação de esquema) — `packages/actions/src/index.ts` · `defineActionErrors`
✓ Registro de ações com middleware, contexto e chamador que distingue chamada de agente de chamada externa — `packages/actions/src/cli.ts` · `createActions`
✓ Catálogo de integrações de canal com capacidades e maturidade declaradas — `packages/core/src/index.ts` · `listIntegrationCatalog`
✓ Runtime de automações com definição inbound/outbound, política de retry e callback autenticado — `packages/core/src/index.ts` · `createAutomationRuntime`
✓ Faturamento de uso com custo calculado por execução, alertas de gasto e buckets diários — `packages/core/src/index.ts` · `calculateCost`
✓ Extensão de controle de navegador com política de origem permitida e validação de protocolo nativo — `packages/browser-control-extension-core/src/index.ts` · `assertUrlAllowed`

### camel-ai/camel — garimpar

- Código: 2243 arquivos, 60 KB; linguagens: py 517 arq., ts 8 arq., js 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Como referência de ideias, não de código: o padrão de snapshot de árvore de acessibilidade com refs curtas para o agente operar navegador (34.24), o parsing tolerante de JSON do LLM (35.10/37.10) e o ambiente mock de compras com verificação de conclusão para benchmarks de agente web (26.7). Tudo em Python, então só inspiração de desenho.
- Já no plano: mcp_agent cobre o que 27A/37.16 já planejam; interpreters e sandbox equivalentes em F17; memória em blocos vetoriais em F22 e 34.20; roteador de modelos em 32.16 e F28; navegador com refs em 34.24

✓ Agente de navegador dirigido por LLM que usa snapshot de árvore de acessibilidade e ações JSON com refs (@e1), histórico de ações e passo 'finish' com resumo — `camel/toolkits/hybrid_browser_toolkit_py/agent.py` · `PlaywrightLLMAgent`
✓ Parsing tolerante de JSON de resposta de LLM com três tentativas em cascata (direto, regex de bloco, linha a linha) e estrutura de fallback — `camel/toolkits/hybrid_browser_toolkit_py/agent.py` · `_safe_parse_json`
✓ Memória de agente em blocos (histórico de chat e banco vetorial) com criadores de contexto que selecionam registros por pontuação — `camel/memories/context_creators/score_based.py` · `ScoreBasedContextCreator`
✓ Fábrica e gerenciador de modelos que abstrai dezenas de provedores (OpenAI, Ollama, vLLM, LiteLLM etc.) atrás de um backend comum — `camel/models/model_manager.py` · `ModelManager`
✓ Memórias de agente com blocos separados de histórico e de banco vetorial para contexto a longo prazo — `camel/memories/agent_memories.py` · `VectorDBBlock`
✓ Site de compras simulado com checagem de conclusão de tarefa contra carrinho 'ground truth', útil como ambiente de benchmark de agente web — `camel/benchmarks/mock_website/shopping_mall/app.py` · `check_task_completion`
✓ Agente MCP que envolve ferramentas de servidor MCP como capacidades do agente — `camel/agents/mcp_agent.py` · `MCPAgent`
✗ Interpretadores de código em múltiplos backends (Docker, subprocess, e2b, microsandbox, IPython, Python interno) por trás de uma base comum — `camel/interpreters/base.py` · `InternalPythonInterpreter`

### cobusgreyling/goal-engineering — garimpar

- Código: 153 arquivos, 35 KB; linguagens: ts 7 arq., mjs 3 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de um portão de prontidão de objetivo (pontuação G0–G3 exigida em CI/pre-commit) e de um orçamento de turnos/custo por tipo de tarefa dialoga com os itens 34.18 e 37.8 do plano; a implementação TS em si não entra no códigobase Rust, serve só como referência de heurísticas (detecção de testes/CI, checklist de condições de término, log de execuções).
- Já no plano: 37.2 (ZYLOS.md), 37.8 (/objetivo com condição verificada), 34.18 (laço de melhoria com portão), 37.14 (trabalho em segundo plano); parcialmente 37.7 (custo/token)

✓ CLI de auditoria pontua a prontidão de objetivo de um projeto (G0–G3) checando presença de GOAL.md, skills verificadoras, AGENTS.md, testes, CI, budget e log recente, com saída --json/--md e código de saída 2 como portão de CI — `tools/goal-audit/src/cli.ts` · `parseMinLevel`
✓ A auditoria detecta harness de testes e CI por heurística de arquivos e limita o nível a G2 se não houver testes, com pontuação máxima 100 — `tools/goal-audit/src/auditor.ts` · `auditProject`
✓ Andaime que cria GOAL.md, goal-budget.md com teto de turnos por padrão (fix-bug: 25, migrate-module: 40) e skills goal-verifier/goal-scoper/goal-completion-check para grok/claude/codex — `tools/goal-init/src/cli.ts` · `buildBudgetMd`
✓ Estimador de custo/turnos por padrão lê um registro YAML de padrões e devolve estimativa humana ou JSON — `tools/goal-cost/src/cli.ts` · `estimateCost`
✓ Validador do registro de padrões checa campos obrigatórios (id, maturity, verifier, starter, cost) e alinhamento entre registry.yaml, arquivos de padrão e starters — `scripts/validate-registry.mjs` · `validatePattern`
✓ CLI unificada que despacha subcomandos doctor/init/estimate resolvendo os bins dos pacotes npm irmãos — `tools/goal/src/cli.ts` · `resolveBin`
✓ Pré-commit que roda goal-audit exigindo nível mínimo G1 como portão de qualidade — `scripts/pre-commit-goal-audit.sh` · `pre-commit-goal-audit`
✓ Skills e templates são arquivos Markdown de instrução (padrões fix-bug/tests-green etc.), não código executável de orquestração — `skills/goal-verifier/SKILL.md` · `goal-verifier`

### cocoindex-io/cocoindex — garimpar

- Código: 1645 arquivos, 100 KB; linguagens: rs 227 arq., py 125 arq., sh 16 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O núcleo de memoização incremental e reconciliação de estados-alvo serviria como referência para o 22.8 (reindexação incremental: só fatias alteradas) e para o motor de fluxos/estado persistente (F18/F21). O rust/code_ast + rust/code_match podem inspirar o fatiamento por estrutura do 22.4 e a inteligência de código via LSP do 37.18.
- Já no plano: F22 (22.4, 22.8), F18 (18.3), 37.18 — cobrem as intenções, mas não os mecanismos concretos de memoização/reconciliação

✓ Motor incremental que rastreia estados-alvo por componente com ciclo pre_commit/commit e reconciliação de estado desejado — `benchmarks/state_store/python/main.py` · `TargetReconcileOutput`
✓ Memoização por função que curto-circuita recomputação em execuções quentes, com reprocessamento total opcional — `benchmarks/state_store/python/main.py` · `noop_component`
✓ Handle de atualização com estatísticas versionadas, observação assíncrona de progresso e contagem de falhas não tratadas — `python/cocoindex/_internal/app.py` · `UpdateHandle`
✓ API de App com seleção de componentes por caminho estável, modo live, preview de ações sem aplicá-las e limite de componentes em voo — `python/cocoindex/_internal/app.py` · `App`
✓ CLI Rust que compila o crate do usuário e roda como filho via protocolo __coco, com comando update e seleção de caminhos — `rust/cli/src/main.rs` · `Command::Update`
✓ Base compartilhada de tree-sitter com registro de linguagens e AST memoizado por fonte, para chunking estrutural de código — `rust/code_ast/src/lib.rs` · `CodeSource`
✓ Casamento estrutural por-exemplo de padrões contra ASTs de tree-sitter em 14 linguagens, com pré-filtro indexado — `rust/code_match/src/lib.rs` · `Pattern`
✓ Interrupção graciosa via token de cancelamento global no núcleo Rust, com segundo Ctrl+C matando o processo — `python/cocoindex/cli.py` · `_run_async_cmd`

### codestoryai/sidecar — garimpar

- Código: 485 arquivos, 11 KB; linguagens: rs 408 arq., sh 4 arq., py 2 arq., php 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: O orçamento de tokens por modelo (resposta/prompt/histórico/total com fallback padrão) é uma referência útil para os itens de eficiência de tokens e contexto em camadas (35.8, 37.6/37.7), e o padrão de stop words por família serve ao modo sem ferramentas nativas (28.4). Por ser AGPL, nada pode ser copiado literalmente — só ler e reimplementar.
- Já no plano: Parcialmente: 28.3/28.4 (capacidades por modelo), 35.8 e 37.6/37.7 (contexto e tokens) cobrem o mecanismo central; não há item que exija código deste repo

✓ Define structs de configuração de modelo com limites separados de tokens de resposta, prompt, histórico e total, com constantes por modelo (GPT_4, CLAUDE_SONNET, MIXTRAL etc.) — `llm_prompts/src/answer_model/mod.rs` · `AnswerModel`
✓ Broker que indexa os modelos por LLMType e devolve o modelo de resposta ou um padrão de 128k tokens quando não encontrado — `llm_prompts/src/answer_model/mod.rs` · `LLMAnswerModelBroker`
✓ Método que consulta o broker pelo tipo de LLM e retorna o número opcional de tokens de completions inline — `llm_prompts/src/answer_model/mod.rs` · `inline_completion_tokens`
✓ Stop words específicas por família de modelo (CodeLlama <PRE>/<SUF>/<MID>/<EOT> e DeepSeek com tokens de fim de sentença) para completions inline — `llm_prompts/src/answer_model/mod.rs` · `get_stop_words_inline_completion`
✓ Importa LLMType do crate de clientes, mostrando que o tipo de modelo é a chave de roteamento entre clients e prompts — `llm_prompts/src/answer_model/mod.rs` · `LLMType`
✓ O crate expõe módulos de agente em linha, MCTS, reranking, repomap e webserver, indicando arquitetura de editor acoplado a servidor web — `sidecar/src/lib.rs` · `mcts`
✓ Catálogo de clientes para Anthropic, Gemini, Groq, Ollama, OpenRouter, OpenAI compatível, TogetherAI, Fireworks, LM Studio e outros — `llm_client/src/clients/mod.rs` · `anthropic`

### coleam00/archon — garimpar

- Código: 4411 arquivos, 21 KB; linguagens: ts 2395 arq., tsx 160 arq., sh 15 arq., js 4 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de fila de merge e revisão em rodadas (revisão multi-lente) podem refinar os itens 37.1 e 37.17 do zylos; a escada de esforço e a deduplicação de webhooks são utilidades pequenas e diretas. O isolamento por worktree já é coberto pelo plano (31.8, 37.15, 32.10), então vale só como referência de detalhes (adoção de worktree, verificação de ownership).
- Já no plano: 37.1, 37.13, 37.15, 37.17, 31.8, 32.10 (parcial); a escada de esforço e deduplicação de webhook não têm item correspondente

✓ CLI de workflows com saneamento de ambiente, console seguro para pipes e drenagem de stdout antes de sair — `packages/cli/src/cli.ts` · `withDrainedExit`
✓ Orquestrador central que despacha mensagens de conversa para agentes (Claude, Codex) com construção de prompt — `packages/core/src/index.ts` · `handleMessage`
✓ Isolamento de execução por worktree/provider com backends in-place e container e roteamento de backend — `packages/isolation/src/index.ts` · `WorktreeProvider`
✓ Camada git com operações de worktree, comparação de patches e sincronização de workspace — `packages/git/src/index.ts` · `isPatchEquivalent`
✓ Lock de conversa para serializar execuções na mesma thread — `packages/core/src/index.ts` · `ConversationLockManager`
✓ Deduplicação de entrega de webhooks — `packages/core/src/index.ts` · `DeliveryDeduplicator`
✓ Escada de esforço compartilhada para dimensionar chamadas de modelo — `packages/core/src/index.ts` · `clampEffort`
✓ Contrato de chat plugável por plataforma (Slack, Telegram, Discord) com função serve que roda plugins — `packages/chat-slack/src/main.ts` · `serveChat`

### context-labs/halo — garimpar

- Código: 1032 arquivos, 87 KB; linguagens: py 221 arq., tsx 135 arq., ts 77 arq., sh 2 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (não utilizável como código))
- Serve ao zylos: A referência mais útil é o desenho do monitor de rastros (ingestão OTLP local, facetas, árvore de spans e cascata) para guiar o item 23.9 do cockpit e a API de eventos de execução; o motor de agentes em Python não serve diretamente ao núcleo Rust. Sem licença, nada pode ser copiado literalmente — só ideias e formato de dados (spans OTLP) são reaproveitáveis.
- Já no plano: 23.9 (rastro visual estilo LangSmith), 14.6 (rastro com evidência), 18.5/18.8 (gateway servindo o cockpit e saúde)

✓ Ingere telemetria OTLP/JSON em três rotas, com limite de corpo, descompressão gzip e streaming de upload de até 2 GB para disco — `app/src/server/app.ts` · `ingestOtlpJson`
✓ Consulta de spans/traces/sessões sobre SQLite com facetas (provedor LLM, modelo, custo, tokens), ordenação e busca — `app/src/server/router.ts` · `getSpanFacets`
✓ Engine Python que roda um agente raiz com subagentes via OpenAI Agents SDK, transmitindo eventos por um barramento de saída assíncrono — `engine/main.py` · `stream_engine_async`
✓ Constrói índice lateral por arquivo de trace JSONL, paralelizado por ProcessPoolExecutor em chunks por CPU — `engine/main.py` · `TraceIndexBuilder`
✓ Instala e verifica o engine via git/uv/python, com teste de provedor por GET /models e instalações deduplicadas em voo — `app/src/server/halo/engine.ts` · `installOrUpdateHaloEngine`
✓ Visualização de rastro com árvore de spans, cascata temporal e rolagem ao vivo do último evento — `app/src/mainview/tracing/detail/WaterfallCanvas.tsx` · `WaterfallCanvas`
✓ Importadores de Langfuse e Phoenix com conexões persistidas, pré-visualização e fila de importação — `app/src/server/langfuse/importQueue.ts` · `LangfuseImportService`
✓ Desktop em Electrobun (não Tauri) com RPC tipado, atualização automática e detecção de ferramentas de código instaladas — `app/src/bun/index.ts` · `detectCodingTools`

### deadwavewave/opencove — garimpar

- Código: 5749 arquivos, 66 KB; linguagens: ts 2078 arq., tsx 295 arq., mjs 158 arq., sh 4 arq., ps1 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de semântica de orquestração de agentes externos (turno exato, recusa em incerteza, códigos de saída) que conversa com 27.8–27.12 e 34.3; o harness de regras de arquitetura com ratchet inspira o F26; a lógica de sessão única/contention do worker informa o F20 e o 32.13. Nada aproveitável como código (é TypeScript/Electron, não Rust).
- Já no plano: 27.8–27.14 (agentes externos), 27.15–27.28 (ACP), 32.13 (terminais vivos), F20 (daemon), F26 (qualidade); o mecanismo de hooks de turno e o harness de ratchet de arquitetura não estão cobertos explicitamente

✓ Worker headless que sobe servidor HTTP de control surface com lock de instância única, token, approved-workspaces e descoberta de sessões do Codex — `src/app/worker/index.ts` · `acquireWorkerSingleInstanceLock`
✓ Canais de hook que interceptam a atividade dos agentes externos claude-code e codex durante os turnos — `src/app/worker/index.ts` · `createClaudeHookChannel`
✓ Registro de provedores de agente com contribuições embutidas, raiz de artefatos de lançamento e descoberta de sessão — `src/app/worker/index.ts` · `AgentProviderRegistry`
✓ CLI que envia prompt a janelas de agente com confirmação de entrega, espera do turno exato, leitura da resposta e códigos de saída detalhados (124 timeout, 130 interrompido) — `src/app/cli/commands/agent.ts` · `agentPromptCommand`
✓ Resolver de runtime do CLI que distingue source, packaged e standalone, exigindo Node embutido verificado por realpath — `src/app/cli/runtime.mjs` · `resolveWorkerRuntimeForStart`
✓ Runtime gerenciado que valida build identity, endpointId, token e porta antes de preparar deploy SSH gerenciado — `src/app/managedRuntime/index.ts` · `verifyNativeRuntime`
✓ Preload com API ampla de filesystem, worktree git, persistência e replay de eventos de terminal para o renderer — `src/app/preload/index.ts` · `TerminalEventReplayCache`
✗ Harness de arquitetura com regras testadas de limites de contexto, transações SQLite, bridges do renderer e ratchet de baseline — `harness/architecture/rules.json` · `architectureRules`

### decolua/9router — garimpar

- Código: 2024 arquivos, 35 KB; linguagens: js 1123 arq., mjs 11 arq., ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco em código direto (é JS, não Rust): valeria como referência de design para o passthrough HTTP/2 com ALPN e para o watchdog de tunnel com provedores alternativos (item 32.12 usa iroh, mas o watchdog de reconexão/healthcheck é uma boa referência). O export/import transacional do banco local também serve de inspiração para o backup do item 18.4.
- Já no plano: F18.5 (gateway serve cockpit), 18.4 (backup/restauração), 32.12 (acesso remoto), 23.8 (i18n); MITM de provedores de assinatura não está coberto

✓ Servidor MITM com CA local, SNI dinâmico por domínio, negociação ALPN (h2 vs http/1.1) e passthrough HTTP/2 nativo com fallback HTTP/1.1 — `src/mitm/server.js` · `passthroughHttp2`
✓ Cache de negociação ALPN por host com TTL para reuso de protocolo nos upstreams — `src/mitm/server.js` · `negotiateAlpn`
✓ Reescrita de host para endpoint upstream (prod limitado → endpoint dev) e mapeamento de modelo por sinônimos/padrões — `src/mitm/server.js` · `getMappedModel`
✓ Barra anti-loop: requisições internas do próprio router são repassadas sem interceptação — `src/mitm/server.js` · `passthrough`
✓ Export/import transacional de todo o banco local (conexões de provedores, combos, aliases, pricing, chaves) com validação de acesso por chave — `src/lib/db/index.js` · `importDb`
✓ Camada de tunnel com watchdog: Cloudflare (cloudflared gerenciado) e Tailscale (funnel, daemon, healthcheck) — `src/lib/tunnel/index.js` · `killCloudflared`
✓ Extração de código de erro (401/429/503) da última mensagem de erro para uso em UI — `src/shared/utils/index.js` · `getErrorCode`
✓ i18n em runtime via MutationObserver que também observa characterData, tornando a tradução idempotente sob re-render do React — `src/i18n/runtime.js` · `initRuntimeI18n`

### dennishavermans/agentfile — garimpar

- Código: 241 arquivos, 26 KB; linguagens: ts 128 arq., tsx 6 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os módulos de discovery e análise servem de referência para o 37.2 (ZYLOS.md lendo AGENTS.md/CLAUDE.md) e para o 37.12 (skills com validação e carregamento progressivo). A auditoria estática de permissões/hooks/MCP e o detector de injeção informam o 32.9 e o 14.7. O compilador entre formatos de agente é opcional para portabilidade de skills.
- Já no plano: parcial: 37.2, 37.12, 32.9, 14.7

✓ Descobre instruções, skills, comandos, subagentes e servidores MCP de um repositório (AGENTS.md, CLAUDE.md, Cursor rules, Copilot instructions) — `packages/core/src/discovery/index.ts` · `discoverSkills`
✓ Representação intermediária versionada de configuração de agentes com diretivas, permissões, hooks, skills e servidores MCP, com fusão de configurações — `packages/core/src/ir/index.ts` · `mergeConfigurations`
✓ Compila configuração entre alvos (agents.md, Claude, Copilot, Cursor) com plano e detecção de drift — `packages/core/src/compilers/index.ts` · `planCompilation`
✓ Análise de segurança estática: auditoria de hooks, permissões, servidores MCP, segredos e indicadores de injeção — `packages/core/src/security/index.ts` · `auditHooks`
✓ Diagnóstico de contexto: estimativa de tokens, instruções sobrepostas, near-duplicates por similaridade de Jaccard e problemas de roteamento de skills — `packages/core/src/analysis/index.ts` · `findNearDuplicateInstructions`
✓ Validação de qualidade e portabilidade de skills (nome, referências, recursos, profundidade) — `packages/core/src/skills/index.ts` · `validateSkills`
✓ Avaliação comportamental de agentes com sandbox de diretório temporário e fingerprint do estado do git — `packages/core/src/evals/index.ts` · `temporaryDirectorySandbox`
✓ Manifesto com backup/rollback e detecção de drift de arquivos gerados — `packages/core/src/index.ts` · `detectDrift`

### exoharness/exo — garimpar

- Código: 587 arquivos, 152 KB; linguagens: rs 238 arq., ts 42 arq., py 9 arq., sh 8 arq., mjs 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A política de egress com testes de redirect/credenciais e o `TurnCoordinator` persistido podem refinhar os itens F14.3 (egress de verdade) e 34.10/37.5 (resiliência de turno e checkpoints). A definição de agente em frontmatter versionada como artifact é um bom modelo para o 37.13 (subagentes declarados em arquivo). O multicatálogo de sandbox providers não serve diretamente, pois o F17 já aposta em executores nativos/WASM sem Docker.
- Já no plano: Parcialmente: egress (F14.3, F26.4), sandbox/executor (F17, 32.5), MCP (F27A, 37.16), subagentes em arquivo (37.13), resiliência de turno (34.10) e checkpoints (37.5) já cobrem a maior parte; o mecanismo de egress com redirect-tests e o turn coordinator persistido são refinamentos que o plano não detalha.

✓ Trait `ExoHarness` com servidor de mensagens que expõe vaults, agentes, conversas, sandboxes e snapshots por escopo (Global, Agent, Thread) — `crates/exoharness/src/server.rs` · `ExoHarnessServer`
✓ Política de egress com testes de redirect, git e sandbox, controlando conexões de saída por política declarativa — `crates/exoharness/src/egress/mod.rs` · `EgressPolicy`
✓ Definição de agente em arquivo Markdown com YAML frontmatter (harness, modelo, permission_policy, mcp_servers) validada e versionada como artifact — `crates/managed-agents/src/lib.rs` · `AgentDefinition`
✓ Protocolo de guest Firecracker com frames de tamanho limitado, exec de processo, terminal e sincronização de clock — `crates/firecracker-protocol/src/lib.rs` · `GuestRequest`
✓ Cliente MCP nativo com detecção de desafio de autenticação (probe_auth_challenge) e conectores — `crates/mcp/src/lib.rs` · `NativeMcpConnector`
✓ Adaptadores de agentes gerenciados para Slack/Access com progresso e store, além de presets de harness TypeScript — `crates/executor/src/managed_agents/adapters/mod.rs` · `AdapterDefinition`
✗ Executores de sandbox plugáveis incluindo Firecracker (jailer, snapshot budget, egress CIDR) e providers E2B/Daytona/Vercel/Sprites — `crates/exoharness/src/sandbox_provider/mod.rs` · `SandboxProvider`
✗ Fila de turnos e coordenação de turnos persistida (turn_coordinator com store e testes de contrato) — `crates/exoharness/src/turn_coordinator/stored.rs` · `TurnOptions`

### firecrawl/anydoc — garimpar

- Código: 332 arquivos, 46 KB; linguagens: rs 92 arq., py 6 arq., js 4 arq., mjs 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como dependência de ingestão de documentos para o F22 (memória/RAG): converter docx, odt, xlsx, pptx, epub e pdf locais em Markdown para fatiamento, embeddings e citações com fontes. Também serviria à ingestão de conhecimento de projetos (F31). Não contribui para agentes, gateway, MCP, ACP nem coordenação.
- Já no plano: F22 cobre ingestão e fatiamento (22.1-22.4) mas não cita conversão de formatos Office/EPUB; seria insumo novo para os itens de fatiamento e reindexação (22.4, 22.8)

✓ API principal converte arquivos para Markdown GFM com detecção de formato por assinatura de bytes e extensão — `src/lib.rs` · `to_markdown_bytes`
✓ Enum de formatos cobre doc, docx, odt, pdf, ppt, pptx, rtf, epub, Excel, ods, odp e csv — `src/lib.rs` · `Format`
✓ Cada formato tem um frontend que parseia bytes para um modelo de documento intermediário — `src/formats/mod.rs` · `parse`
✓ Modelo de documento preserva conteúdo: blocos, notas de rodapé e assets embutidos com bytes — `src/model/mod.rs` · `Document`
✓ Parser DOCX resolve estilos, numeração, notas e relacionamentos OPC do pacote — `src/formats/docx/mod.rs` · `typed_part_path`
✓ Parser EPUB concatena capítulos em ordem de spine com âncoras por capítulo e cache de CSS — `src/formats/epub/mod.rs` · `chapter_stylesheet`
✓ Parser ODF detecta criptografia pelo manifest e trata texto, planilha e apresentação — `src/formats/odf/mod.rs` · `is_encrypted`
✓ Camada de pacote ZIP limita recursos (profundidade de XML, expansão de bytes) contra zip bombs e ampliação — `src/package/mod.rs` · `Package`

### getagentseal/codeburn — garimpar

- Código: 1695 arquivos, 323 KB; linguagens: ts 326 arq., tsx 124 arq., swift 104 arq., mjs 22 arq., rs 22 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada plugável diretamente (stack TS/Electron, domínio é analytics de custo de CLIs de terceiros). Serviria só como referência de ideias já parcialmente no plano: caps de gasto por tenant, telemetria de eficiência de tokens, e journal de ações com undo/drift-check para checkpoints de execução.
- Já no plano: 35.2 (gasto aprovado), 16.7 (cotas por tenant), 25.2 (eficiência de tokens), 37.7 (cache de prompt/custo), 37.5 (checkpoints/voltar atrás)

✓ Journal de ações aplicadas com desfazer por id/última, detectando drift dos arquivos antes do undo (DriftError) e relatando economia realizada — `src/act/cli.ts` · `registerActCommands`
✓ Guard de gasto com caps soft/hard/checkpoint em USD e limites de loop/retry, instalado como hooks/settings e flags por projeto — `src/guard/cli.ts` · `doInstall`
✓ Leitura de quota/uso de plano por provedor (claude, codex, copilot, gemini, kimi, grokbot etc.) com resumo por provedor — `app/electron/quota/index.ts` · `getQuota`
✓ Scheduler de spawns de CLI com prioridade interativa/background, teto de concorrência de 2 e kill da árvore no Windows via taskkill /T /F com caminho resolvido de System32 — `app/electron/cli.ts` · `killWindowsTree`
✓ Agregador de uso com cache diário, snapshot de status com chave semântica de versão e descoberta segura de sessões de vários provedores — `src/main.ts` · `parseAllSessions`
✓ Status de orçamento por dia/semana/mês com projeção de fim de mês e dias até o reset — `src/main.ts` · `computeBudgetStatus`
✓ Desktop usa precedence de leitura sem bloqueio entre pedidos (flight por geração, leituras antigas não reutilizadas após mutação) — `app/electron/cli.ts` · `acquireSlot`
✗ Rotação de credenciais/grants de token drenada até em saída por EPIPE antes de encerrar o processo — `app/electron/quota/security.ts` · `awaitCredentialWrites`

### ggml-org/llama.vscode — garimpar

- Código: 128 arquivos, 102 KB; linguagens: ts 68 arq., tsx 17 arq., mjs 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco direto: é TypeScript para VS Code, mas serve como referência de mecanismos que o plano já prevê — RAG híbrido BM25+vetor (22.3), modos de permissão nomeados (37.4), lembretes de plano/todo no laço do agente (37.3/34.20) e gatilhos agendados (34.12). O scheduler de comandos periódicos e o sistema de lembretes por iteração são os padrões mais reaproveitáveis como design.
- Já no plano: 22.3, 34.12, 37.3, 37.4, 34.20 (mecanismos equivalentes já cobertos; só como referência de implementação)

✓ RAG híbrido: extração de palavras-chave por LLM, filtro BM25 e depois reordenação por embeddings com similaridade de cosseno, com caminho BM25-only quando não há servidor de embeddings — `src/chat-context.ts` · `getRagContextChunks`
✓ Lembretes periódicos ao agente por iteração (todo e edição de arquivo) com frequência configurável e todo em memória ou em arquivo por sessão — `src/agent-reminder.ts` · `getRemindersWithSession`
✓ Índice de arquivos do workspace com cache de propriedades por hash e reindexação em salvar/excluir, usando cache de ignore-file — `src/chat-context.ts` · `addDocument`
✓ Modos de permissão nomeados (ask, allow_all etc.) sincronizados da extensão para a webview como fonte da verdade — `ui/src/App.tsx` · `updatePermissionsMode`
✓ Scheduler de comandos de agente executados periodicamente pelo usuário, iniciado na extensão e reagendado quando a configuração muda — `src/architect.ts` · `agentCommandScheduler`
✓ Busca de código no workspace sem RAG: regex/texto com varredura limitada e cache próprio de ignore-file — `src/application.ts` · `workspaceTextSearch`
✓ Bot Telegram integrado à extensão com testes de permissões dedicados — `src/telegram-bot.ts` · `TelegramBot`
✓ Fatiamento de arquivos em blocos de linhas configuráveis com limite de caracteres por chunk para o índice — `src/chat-context.ts` · `rankTexts`

### google/sam — garimpar

- Código: 1133 arquivos, 106 KB; linguagens: go 161 arq., ts 39 arq., py 29 arq., sh 20 arq., dart 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como referência para o A2A (27.17/27.18) e para o acesso remoto P2P fora da rede local (32.12): a malha mostra como fazer descoberta de serviços de agentes com política, egress e enrolamento de dispositivos por token/QR. A metodologia do bench (observação única com métricas antes/depois) enriquece os benchmarks do F26.7/F30.10. Nada em Go é copiável direto; são padrões e o design de policy/egress.
- Já no plano: parcial: 27.17/27.18 (A2A), 32.12 (P2P remoto), 14.3 (egress); a malha descentralizada com controle plane, roters e biscuits de capacidade não tem fase equivalente

✓ Mede latência de um agente atravessando a fronteira do sandbox via socket HTTP CONNECT, gravando observação JSON com métricas antes/depois — `cmd/agentmesh-bench/main.go` · `observation`
✓ Inicia uma frota de nós a partir de um token de bootstrap e cronometra a jornada de cada membro até a primeira chamada autenticada, com hold e amostragem de readiness — `cmd/agentmesh-bench/main.go` · `newJoinCmd`
✓ Tabela de decisão pura e testável para o fluxo de --join do nó, sem efeitos colaterais — `cmd/agentmesh-node/main.go` · `decideJoinAction`
✓ Resolve segredos por arquivo/env em vez de flag, avisando quando o segredo vaza no cmdline — `cmd/agentmesh-node/main.go` · `resolveSecretFlag`
✓ Control plane publica eventos da malha (bans, rotação de chaves, política) para os roters em tempo real, com pull como fallback — `cmd/agentmesh-control-plane/main.go` · `NewMeshPublisher`
✓ Console web embutido no binário com assets estáticos embutidos, OIDC e cookie Secure ancorado em --external-url — `cmd/agentmesh-console/main.go` · `NewServer`
✓ Router libp2p com limites de relay por conexão, por bytes e por reservações, além de trimming por marca d'água de conexões — `cmd/agentmesh-router/main.go` · `NewRouter`

### hexo-ai/sia — garimpar

- Código: 139 arquivos, 59 KB; linguagens: py 33 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de laço de auto-melhoria com feedback estruturado (golden de meta_prompt/feedback, run_evaluation por tarefa, multi-trajectory) serve de referência para o item 34.18 e para a F36 (harness2); o carregamento de trajetórias multi-arquivo com limite de tamanho e o padrão de perfis JSON só valem como inspiração, pois o zylos é Rust.
- Já no plano: 34.18 (laço de melhoria do próprio harness), F36 (harness2); partes de benchmark/eval tangem 25.2 e 26.7, mas o núcleo de evolução de agentes não é coberto

✓ Orquestrador de auto-melhoria que roda gerações: meta-agent gera o target agent e um feedback-agent o reescreve a cada geração, gravando runs/gen_X no disco — `sia/orchestrator.py` · `run_generation`
✓ Executa evaluate.py do diretório público da tarefa como subprocesso com timeout e grava results.json e log de avaliação — `sia/orchestrator.py` · `run_evaluation`
✓ Executa o agente alvo dentro de container Docker com dataset montado read-only e rede desabilitada — `sia/orchestrator.py` · `_run_target_agent_sandboxed`
✓ Carrega logs de execução em dois formatos (arquivo único agent_execution.json ou pasta multi-trajectory com um JSON por questão), com limite de tamanho e recuperação parcial de erro de parse — `sia/orchestrator.py` · `load_agent_execution`
✓ Referência do agente alvo com seed melhorável separado das dependências: requirements.txt dentro da referência é instalado por geração e pode evoluir entre gerações — `sia/agent_reference.py` · `resolve_agent_reference`
✓ Servidor FastAPI de dashboard ao vivo (runs, gerações, trajetórias, artefatos e sessões OpenHands) iniciado em thread daemon durante o run — `sia/web/server.py` · `serve_in_background`
✓ Perfis JSON que agregam agent_impl + modelo + provedor, resolvidos como nome (bundled ou diretório do usuário) ou caminho — `sia/config_files.py` · `read_config_text`
✓ Modo weights com RL: treino via Modal ou SandboxFusion, com pacotes extras (vllm, tinker) além do venv base — `sia/cli.py` · `build_parser`

### hkuds/openharness — garimpar

- Código: 482 arquivos, 183 KB; linguagens: py 260 arq., tsx 23 arq., ts 6 arq., sh 3 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: 
- Já no plano: Grande parte: 37.4 (modos de permissão), 37.14/37.20 (headless/SDK), 37.13 (subagentes), F22/34.20 (memória), 15.8 (canais), F27 (MCP), 32.10 (worktree)

✓ Runtime de sessão montado como bundle dataclass que junta cliente de API, registry de ferramentas, motor de query, gerenciador MCP e hooks — `src/openharness/ui/runtime.py` · `RuntimeBundle`
✓ Modo sem tela que recebe prompt, transmite eventos (AssistantTextDelta, ToolExecutionStarted/Completed) e imprime stream-json linha a linha — `src/openharness/ui/app.py` · `run_print_mode`
✓ Worker headless dirigido por stdin para tarefas de agente em segundo plano, decodificando payload JSON de mensagens de colegas de equipe — `src/openharness/ui/app.py` · `run_task_worker`
✓ Checker de permissões importado do pacote permissions e injetado no runtime da sessão — `src/openharness/ui/runtime.py` · `PermissionChecker`
✓ Memória por agente com escopos user/project/local, sanitização do tipo de agente e snapshot inicializado do diretório do projeto — `src/openharness/memory/agent.py` · `get_agent_memory_dir`
✓ Memória pessoal em Markdown com metadados versionados, assinatura para dedupe, lock exclusivo de arquivo e soft-delete com TTL — `ohmo/memory.py` · `add_memory_entry`
✓ Gateway de agentes pessoais com serviço de processo filho, canais Telegram/Slack/Discord/Feishu com allowlist e políticas de grupo — `ohmo/cli.py` · `OhmoGatewayService`
✓ Módulos de swarm com caixa de mensagens, worktree e sincronização de permissões entre subprocessos presentes na árvore — `src/openharness/swarm/worktree.py` · `worktree`

### houseofmvps/codesight — garimpar

- Código: 438 arquivos, 66 KB; linguagens: ts 72 arq., rs 2 arq., go 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideias, não ao código: o padrão de detectores paralelos, o grafo de imports com hot files, o índice global por pacote de monorepo e a wiki regenerada por watch são referências para a inteligência de código (F37.18) e o code mode (F30); o MCP server embutido confirma o desenho do 27.1. Como tudo é TypeScript, nada compila dentro dos crates Rust do zylos.
- Já no plano: 27.1, 30.x, 37.18; parcialmente 34.21 e F38 (CodeWiki)

✓ Pipeline de scan em TypeScript que roda detectores em paralelo (rotas, schemas, componentes, libs, config, middleware, grafo, graphql, grpc, websocket, eventos, OpenAPI) e mede economia de tokens do contexto gerado — `src/core.ts` · `scan`
✓ Extrai grafo de dependências por linguagem (TS, Python, Go, Ruby, Elixir, Java/Kotlin, Rust) resolvendo imports locais a arquivos do projeto e computando hot files mais importados — `src/detectors/graph.ts` · `detectDependencyGraph`
✓ Servidor MCP embutido para expor o contexto do repositório a clientes como Claude Code e Cursor — `src/mcp-server.ts` · `scan`
✓ Carregador de plugins AST nativos em WASM por linguagem, com merge de rotas e schemas nativos sobre os built-ins e sink de diagnósticos — `src/ast/native-loader.ts` · `resolveNativeAst`
✓ Orquestrador de monorepo que reescaneia um pacote específico e escreve índice global CODESIGHT.md apontando o contexto por pacote — `src/monorepo/orchestrator.ts` · `runMonorepoScan`
✓ Geração de wiki de conhecimento em markdown a partir do scan, além de configs de IA (CLAUDE.md, AGENTS.md) e relatório HTML — `src/index.ts` · `generateWiki`
✓ Sistema de plugins built-in auto-carregados que detectam CI/CD, git hooks e skills de .claude/commands e .claude/skills, auto-gating quando nada existe — `src/plugins/index.ts` · `createBuiltinPlugins`
✓ Modo watch com debounce que rescan e regenera a wiki quando arquivos relevantes mudam — `src/index.ts` · `watchMode`

### abhigyanpatwari/gitnexus — descartar

- Código: 11063 arquivos, 92 KB; linguagens: ts 1474 arq., mjs 154 arq., py 73 arq., cjs 57 arq., tsx 35 arq.; licença detectada: LICENSE: PolyForm Noncommercial License 1.0.0  (modelo: PolyForm Noncommercial License 1.0.0)
- Serve ao zylos: Nada diretamente: o zylos é Rust e a licença impede uso comercial; as capacidades de grafo/LSP já estão cobertas pelo item 37.18 e o MCP pelo F27. No máximo serve como referência conceitual de índice de código para agentes.
- Já no plano: 37.18 (LSP/inteligência de código), F27 (MCP completo), 30.x (code mode)

✓ Resolução de escopo/identidade de símbolos com índices de definição, método e macro, lookup em 7 passos com pesos de evidência e desempate — `gitnexus-shared/src/index.ts` · `buildDefIndex`
✓ Renomeação semântica com dry_run que valida cada edição contra o snapshot do arquivo antes de aplicar — `gitnexus/bench/tool-accuracy/run.ts` · `rename`
✓ Análise de fluxo de dados interprocedural (explain de taint com hops e sink) sobre o grafo — `gitnexus/bench/tool-accuracy/run.ts` · `ExplainFinding`
✓ Backend MCP local que expõe consultas ao grafo como ferramentas — `gitnexus/bench/tool-accuracy/run.ts` · `LocalBackend`
✓ Pipeline de ingestão por repo com worker pool e extração de escopo por árvore de sintaxe — `gitnexus/bench/tool-accuracy/run.ts` · `runPipelineFromRepo`
✓ Bancos de memória medindo heap retido de extração de métodos e reconciliação de escrita incremental com fingerprint SHA-256 — `gitnexus/bench/incremental-write-integrity/memory.mjs` · `reconcileGraphNodeIdentities`
✓ Web React que conecta ao servidor, baixa o grafo e roda agente de chat sobre o código — `gitnexus-web/src/App.tsx` · `handleServerConnect`
✓ Retry com circuit breaker para integrações de rede — `gitnexus-shared/src/index.ts` · `CircuitBreaker`

### agent-infra/sandbox — descartar

- Código: 1471 arquivos, 41 KB; linguagens: ts 579 arq., py 310 arq., tsx 5 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: F17 (17.1-17.12 executores Docker/Podman/WASM/WSL/nativos), 32.5 e 34.23 já cobrem sandbox; 27.16/37.16 cobrem cliente MCP

✓ Cliente raiz exporta SandboxClient como wrapper REST sobre BaseClient — `sdk/js/src/index.ts` · `SandboxClient`
✓ Recurso de bash expõe exec, createSession, kill e output, ou seja, API de sessões remotas — `sdk/js/src/api/resources/bash/client/exec.ts` · `exec`
✓ Framework de avaliação conecta a um servidor MCP via Streamable HTTP para pontuar respostas por regex — `evaluation/main.py` · `init_global_mcp_session`
✓ A avaliação roda laços de agente Azure/OpenAI sobre MCP, não sobre o sandbox diretamente — `evaluation/main.py` · `evaluate_single_task`
✓ Tipos incluem ações de navegador, Jupyter, Node.js e observação de processos, todos como payload REST — `sdk/js/src/api/types/index.ts` · `ObservationProcessSnapshot`
✓ Integrações são exemplos Python de terceiros (langgraph, browser-use, playwright), não código de sandbox — `examples/langgraph-deepagents-integration/sandbox_backend.py` · `sandbox_backend`
✗ SDK JS do sandbox é cliente HTTP gerado com recursos de bash, browser, file, jupyter, mcp e nodejs, não implementa sandbox — `sdk/js/src/api/resources/index.ts` · `resources`

### agent-rl/recall — descartar

- Código: 300 arquivos, 63 KB; linguagens: py 221 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT declarada, mas vários arquivos do verl carregam cabeçalhos Apache 2.0 (Bytedance) — licença dupla inconsistente)
- Serve ao zylos: nada
- Já no plano: não (F22 cobre RAG local com embeddings ONNX, índice vetorial e busca híbrida — nada disso depende deste stack de treino RL)

✓ Estrutura de buffer de memória de GPU para treino Megatron com PyTorch (zero e views por índice), código do verl com cabeçalho Apache/Bytedance — `src/verl/utils/megatron/memory.py` · `MemoryBuffer`
✓ Protocolo de troca de dados entre módulos de treino RL: batch como TensorDict, serialização pickle, concat/slice/pad de lotes — `src/verl/protocol.py` · `DataProto`
✓ Carregador de configuração YAML em camadas (arquivo, interna, variáveis) com chaves de reranker e mesclagem multi-retriever (concat/rrf/rerank) — `src/flashrag/config/config.py` · `Config`
✓ Contêiner de amostra de dataset com pergunta, golden_answers e output mutável durante inferência — `src/flashrag/dataset/dataset.py` · `Item`
✓ Utilitários de dataset do FlashRAG: filtragem por função, split/merge por símbolo e batching para avaliação — `src/flashrag/dataset/utils.py` · `filter_dataset`
✓ Implementação vendida de BLEU/smooth-BLEU copiada do sacrebleu para o avaliador — `src/flashrag/evaluator/_bleu.py` · `compute_bleu`
✓ Tokenizador de pós-processamento estilo WMT mteval-13a usado nas métricas — `src/flashrag/evaluator/_bleu.py` · `Tokenizer13a`

### agenticnotetaking/arscontexta — descartar

- Código: 411 arquivos, 30 KB; linguagens: sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos do laço do agente), 37.12/34.20 (skills e memória em camadas), 22.x (busca semântica local) já cobrem tudo que este repo faz

✓ Hook de início de sessão que injeta árvore do workspace, estado da sessão anterior, goals e sinais de manutenção no contexto do agente — `hooks/scripts/session-orient.sh` · `SESSION_ID`
✓ Hook de auto-commit que faz git add -A e commit após eventos PostToolUse de escrita, com mensagem derivada dos arquivos alterados — `hooks/scripts/auto-commit.sh` · `CHANGED_FILES`
✓ Hook de validação de schema que confere campos description/topics/frontmatter YAML em notas escritas e devolve additionalContext com avisos — `hooks/scripts/write-validate.sh` · `WARNS`
✓ Validador do 'kernel' de 15 primitivas: frontmatter, wiki links com detecção de dangling links, hierarquia de MOCs, busca semântica via qmd — `reference/validate-kernel.sh` · `VAULT`
✓ Script de sincronização de grafos de anotações do vault para o projeto, com diff adicionados/removidos/alterados e gravação do hash git — `scripts/sync-thinking.sh` · `VAULT_PATH`
✓ Leitor de configuração YAML simples do arquivo .arscontexta com valor padrão true — `hooks/scripts/read_config.sh` · `CONFIG_FILE`
✗ Hooks bash que só rodam se um arquivo-marcador .arscontexta existir no diretório, com migração automática para YAML de configuração — `hooks/scripts/vaultguard.sh` · `vaultguard`

### agentr1/agent-r1 — descartar

- Código: 178 arquivos, 102 KB; linguagens: py 90 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Laço agente-ambiente que gera turnos com LLM e aplica recompensa por passo para treinar com RL — `agent_r1/agent_flow/agent_env_loop.py` · `AgentEnvLoop`
✓ Camada de abstração de fluxo de agente com registro por nome e passos tokenizados (AgentFlowStep) — `agent_r1/agent_flow/agent_flow.py` · `AgentFlowBase`
✓ Runtime de busca de papers com pool de resultados, penalidade por busca repetida e recompensa por relevância via serviço seletor — `recipes/paper_search/runtime.py` · `PaperSearchRuntime`
✓ Agente de inferência offline que extrai tool calls do texto gerado pelo vLLM e executa até max_parallel_calls chamadas — `recipes/paper_search/inference/agent.py` · `PaperSearchInferenceAgent`
✓ Motor de ambiente WebShop com renderização de observações em texto e função de recompensa parcial por atributos/opções/preço — `recipes/webshop/env/engine.py` · `compute_full_reward`
✓ Servidor FastAPI do ambiente com rotas /reset e /step e health check — `recipes/webshop/env/server.py` · `step`
✓ Treinador PPO distribuído com Ray, actor e critic em FSDP — `agent_r1/trainer/ppo/ray_trainer.py` · `RayPPOTrainer`
✓ Definição de ferramentas/esquemas para o ambiente de agente — `agent_r1/tool/schema.py` · `schema`

### ai-boost/awesome-harness-engineering — descartar

- Código: 13 arquivos, 10 KB; linguagens: py 1 arq.; licença detectada: LICENSE: CC0 1.0 Universal  (modelo: CC0 1.0 Universal (LICENSE))
- Serve ao zylos: Nada. O único script é um checador de links de README em Python; os templates são documentos de método, não código. No máximo serviria de inspiração trivial para o F13.5 (detector de simulados), mas o plano já cobre verificação de conteúdo.
- Já no plano: não

✓ O único código do repositório é um verificador de URLs do README, sem relação com agentes ou orquestração — `verify_urls.py` · `URLValidator`
✓ Extrai links de Markdown por regex de colchetes/parênteses — `verify_urls.py` · `extract_urls`
✓ Faz checagem concorrente HTTP com limite e retentativa com backoff — `verify_urls.py` · `check_one`
✓ Mantém cache de resultados em JSON e revalida apenas erros e timeouts — `verify_urls.py` · `load_cache`
✓ Produz resumo por status e relatório de URLs problemáticas — `verify_urls.py` · `print_summary`
✓ Exporta os resultados em JSON para integração com CI — `verify_urls.py` · `save_json`
✓ Modelo de resultado tipado com dataclass para cada verificação de URL — `verify_urls.py` · `URLResult`
✗ O restante do repositório são só templates de documentos (planos, checklists, gates) e guias, sem código executável de agentes — `templates/VERIFICATION_GATES.md` · `VERIFICATION_GATES`

### alexgreensh/token-optimizer — descartar

- Código: 2673 arquivos, 216 KB; linguagens: py 1008 arq., ts 98 arq., sh 10 arq., js 4 arq., mjs 3 arq.; licença detectada: LICENSE: Copyright (C) 2026 Alex Greenshpun  (modelo: Proprietária: copyright (C) 2026 com LICENSE e LICENSE-SMALL-BUSINESS separadas, não é licença open source permissiva)
- Serve ao zylos: Ideias conceituais (auditoria de desperdício de tokens, nudges de compactação, checkpoint de continuidade) já aparecem no plano em 25.2, 37.6/37.7 e 35.8 com arquitetura mais sólida; o código em si é plugin acoplado a hosts de terceiros e não se porta para o gateway/daemon Rust do zylos.
- Já no plano: 25.2, 35.8, 37.6, 37.7 (cache de prompt e compactação)

✓ Hook dispatcher multiplataforma que localiza Python 3.9+, roda o script alvo e mata o filho com timeout de 120s, reap de processo diferente no Windows (proc.kill sem taskkill /T para não matar o worker destacado) e no POSIX (killpg do grupo) — `hooks/run.py` · `_reap`
✓ Gateway de plugin para OpenClaw que registra serviço, injeta contexto por turno via enqueueNextTurnInjection e mantém coleções de sessões com teto e evicção oldest-first — `openclaw/src/index.ts` · `boundedSetAdd`
✓ CLI que escaneia sessões de agentes, faz auditoria de desperdício com economia mensal estimada e liga/desliga recursos de compressão v5 — `openclaw/src/cli.ts` · `cmdV5Status`
✓ Plugin para OpenCode com estado por sessão isolado em Map, agregação de uso por mensagem em trends.db SQLite e flush idempotente dos dados da sessão — `opencode/src/index.ts` · `flushSession`
✓ Pipeline de auditoria que escaneia sessões JSONL, classifica runs de cron e roda detectores de desperdício para gerar relatório com custo total e economia mensal — `openclaw/src/index.ts` · `audit`
✓ Calibrador de qualidade de contexto com throttle de recompute, coerção de monotonicidade do score e cache de qualidade persistido por sessão — `opencode/src/index.ts` · `maybeComputeQuality`
✓ Filtro que remove o diretório home dos caminhos na saída JSON para não vazar nome de usuário — `openclaw/src/cli.ts` · `redactPaths`

### anthropics/claude-cookbooks — descartar

- Código: 658 arquivos, 78 KB; linguagens: py 104 arq., sh 9 arq., c 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada como código: são exemplos Python/Jupyter do SDK da Anthropic. Como referência conceitual, o motor de regras com lógica trivalente (32.2/32.8) e o padrão de gateway com tenant e lease (16.x/26.5) confirmam decisões já tomadas; a rotina de destilação noturna de sessões em memória dialoga com 32.6 e 34.20.
- Já no plano: Sim: 16.2/16.3 (tenant), 26.5 (lease/réplicas), 32.2/32.8 (revisão e política declarativa), 32.6/34.20 (curadoria de memória), 37.13 (subagentes declarados em arquivo)

✓ Motor de regras determinístico para políticas compiladas, com lógica trivalente (Kleene) e veredito needs_review quando indefinido — `capabilities/content_moderation/engine.py` · `evaluate_rule`
✓ Validação estática do documento compilado de regras antes de rodar, realimentando erros ao compilador LLM — `capabilities/content_moderation/engine.py` · `validate_document`
✓ Servidor FastAPI que expõe o agente por HTTP/SSE com mapa persistido de session_id externo para interno — `claude_agent_sdk/hosting/server.py` · `_stream_turn`
✓ Gateway k8s com autenticação por tenant via mapa de bearer tokens, ownership check em todo lookup e lock SET NX para provisionar pod de sessão — `claude_agent_sdk/hosting/kubernetes/gateway/main.py` · `_ensure_session_pod`
✓ Agente de observabilidade que força uso de servidores MCP restringindo Bash/Task via disallowed_tools — `claude_agent_sdk/observability_agent/agent.py` · `get_github_mcp_server`
✓ Rotina noturna que exporta sessões do agente e destila em memória versionada do agente — `managed_agents/dreaming_nightly.py` · `main`
✓ Análise estatística de sweep de latência com percentis p50/p90, comparativos pareados e custo em dólares por chamada — `latency_optimization/latency_stats.py` · `Sweep`
✓ Agente de comandos com subagentes declarados em .claude/agents e hooks de rastreio de uso — `claude_agent_sdk/chief_of_staff_agent/agent.py` · `send_query`

### arvid-pku/godel_agent — descartar

- Código: 71 arquivos, 110 KB; linguagens: py 43 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente auto-evolutivo que lê e reescreve a própria lógica de solver via tool calling com OpenAI — `src/agent_module.py` · `action_adjust_logic`
✓ Lê o código-fonte de funções/métodos via inspect e importlib para realimentar o modelo — `src/agent_module.py` · `action_read_logic`
✓ Executa Python e bash com subprocess e exec sem qualquer sandbox — `src/agent_module.py` · `action_run_code`
✓ Execução Python em processo com exec/globals compartilhados, sem isolamento — `src/agent_module.py` · `AgentBase`
✓ O mesmo Agent.py é copiado quatro vezes, uma por benchmark (DROP, GPQA, MGSM, MMLU) — `results/drop/agent_module/Agent.py` · `Agent`
✓ Loop principal roda reinit e evolve do agente auto-evolutivo — `src/main.py` · `self_evolving_agent`
✓ Solver por tarefa chama LLM com resposta JSON estruturada — `src/agent_module.py` · `solver`

### bladed3d/voicecoach — descartar

- Código: 1740 arquivos, 279 KB; linguagens: rs 32 arq., tsx 26 arq., ts 19 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Backend Tauri com comandos de transcrição Vosk, Deepgram e RAG de base de conhecimento, sem loop de agentes — `voicecoach-app/src-tauri/src/main.rs` · `initialize_app`
✓ Ingestão e busca em base de conhecimento local como comandos Tauri (RAG simples, não memória de agente) — `voicecoach-app/src-tauri/src/main.rs` · `retrieve_coaching_knowledge`
✓ Integração com Ollama e Claude apenas para gerar sugestões de coaching, sem orquestração de múltiplos agentes — `voicecoach-app/src-tauri/src/main.rs` · `generate_ai_coaching`
✓ Pipeline de conversão de áudio CPAL 48kHz estéreo f32 para 16kHz mono i16 com ring buffer e anti-aliasing — `voicecoach-app/src-tauri/src/audio_format_converter.rs` · `AudioFormatConverter`
✓ Cliente WebSocket de transcrição em tempo real via AssemblyAI com captura cpal e eventos para o front — `voicecoach-app/src-tauri/src/assemblyai_transcription.rs` · `start_assemblyai_transcription`
✓ Sistema de breadcrumbs 'LED' para debug espalhado pelo front e pelo Rust, não é rastro de execução de agente — `voicecoach-app/src-tauri/src/audio_format_converter.rs` · `BreadcrumbTrail`
✓ Componente de timeline de atividades com física de arrasto e partículas, domínio de produtividade pessoal, nada de agentes — `.claude/quality-first-process/timeline-interface/timeline-interface.tsx` · `TimelineInterface`
✓ Front React que apenas expõe painéis (settings, base de conhecimento, beta testing) sobre os comandos Tauri — `voicecoach-app/src/App.tsx` · `App`

### bytedance/deer-flow — descartar

- Código: 4871 arquivos, 207 KB; linguagens: py 1163 arq., ts 351 arq., tsx 296 arq., sh 33 arq., js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: sandbox (F17, 32.5), memória/RAG (F22, 34.20), aprovação/HITL (F15, 35.3), MCP (27A), canais e agendamento (F20, 32.7), benchmarks (26.7)

✓ Provisionador de sandboxes cria Pods Kubernetes por sandbox_id, com Pod + Service e health check — `docker/provisioner/app.py` · `DEER_FLOW_HOST_BASE_DIR`
✓ Gateway FastAPI com dezenas de routers (threads, runs, MCP, channels, skills, memory) — `backend/app/gateway/app.py` · `_ensure_admin_user`
✓ Migração de threads órfãs do LangGraph store para o admin (path no-auth → com-auth) — `backend/app/gateway/app.py` · `_migrate_orphaned_threads`
✓ Router de memória com fatos versionados, escopo por agente e validação contra nomes reservados do Windows — `backend/app/gateway/routers/memory.py` · `_management_agent_name_or_501`
✓ Mascaramento de segredos importado do módulo gateway/secret_masking para o router de memória — `backend/app/gateway/routers/memory.py` · `mask_secret_values`
✓ Benchmarks reproduzíveis de memória (eviction, scope isolation) com validação de manifestos por SHA-256 — `backend/scripts/benchmark/deermem_eviction/cli.py` · `run_policy`
✓ Benchmark offline comparando DeerMem e contexto de projeto via gateway — `backend/scripts/benchmark/context_memory_comparison/cli.py` · `run_offline`
✓ Executor real do provisioner valida quantidades de recursos Kubernetes com regex própria e Decimal — `docker/provisioner/app.py` · `_read_resource_quantity`

### christopherkahler/paul — descartar

- Código: 108 arquivos, 6 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F37.2 (ZYLOS.md), F37.12 (skills completas) e F37.13 (subagentes declarados) já cobrem a ideia de metodologia em arquivos de instrução; o projeto não traz código além disso

✓ O único código executável é um instalador Node que copia arquivos .md para o diretório ~/.claude, substituindo caminhos por expressão regular — `bin/install.js` · `copyWithPathReplacement`
✓ Sem lógica de orquestração: os 'comandos' são definições de slash commands em Markdown para o Claude Code — `src/commands/plan.md` · `plan`
✓ Templates de documentos de projeto (PLAN, STATE, HANDOFF, ROADMAP) para o agente preencher — `src/templates/PLAN.md` · `PLAN`
✓ Regras de estilo/estilo de prompt para o Claude Code em Markdown, não regras aplicadas por código — `src/rules/workflows.md` · `workflows`
✗ Os 'workflows' são documentos de processo em Markdown, não código que roda — `src/workflows/apply-phase.md` · `apply-phase`
✗ Referências de metodologia em texto (TDD, quality gates, checkpoints), sem implementação — `src/references/quality-principles.md` · `quality-principles`
✗ Mecanismo de estado do projeto é um arquivo TOML/Markdown de ledger, sem motor de execução — `src/templates/paul-toml.md` · `paul-toml`

### dataelement/clawith — descartar

- Código: 1081 arquivos, 81 KB; linguagens: py 471 arq., tsx 110 arq., ts 49 arq., sh 10 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — código em Python/React, arquitetura de SaaS web de terceiros; o zylos já trata os mesmos temas (cotas F16.7, aprovacão F15, proatividade F35.5, multi-inquilino F16) em Rust próprio.
- Já no plano: F15, F16 (16.1–16.9), F31, F35.5, F21

✓ Gateway de agentes autenticado por chave de API com hash SHA-256, polling de mensagens e confirmação idempotente de resultado (409 em divergência) — `backend/app/api/gateway.py` · `report_result`
✓ Modelo de agente com política de autonomia por nível L1/L2/L3 por tipo de ação — `backend/app/models/agent.py` · `autonomy_policy`
✓ Controle de cota de tokens diária/mensal e limite de chamadas LLM por dia no modelo do agente — `backend/app/models/agent.py` · `max_tokens_per_day`
✓ Multi-inquilino por escopo no modelo com índice parcial por tenant e middleware de contexto de tenant — `backend/app/models/agent.py` · `__tenant_scoped__`
✓ Ciclo de vida do agente com heartbeat pró-ativo configurável e janela de horário ativo — `backend/app/models/agent.py` · `heartbeat_active_hours`
✓ 55+ migrações Alembic versionadas cobrindo tenants, canais (Feishu, WhatsApp, WeChat), OKR e credenciais de agente — `backend/alembic/versions/001_initial_schema.py` · `upgrade`
✓ Frontend React SPA com rotas de recrutamento, OKR e estúdio de funcionário digital — `frontend/src/App.tsx` · `ProtectedRoute`

### dickwu/apple-design-skill — descartar

- Código: 137 arquivos, 33 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único arquivo de código é um script Node sem dependências que rastreia as seções do Human Interface Guidelines da Apple e grava um Markdown por página — `scripts/pull-hig.mjs` · `crawlSection`
✓ Filtra páginas por plataforma, mantendo iOS/iPadOS/macOS e descartando tvOS/visionOS/watchOS — `scripts/pull-hig.mjs` · `KEPT_PLATFORMS`
✓ Busca o JSON de renderização de cada página de diretriz em developer.apple.com com cache local opcional e concorrência configurável — `scripts/pull-hig.mjs` · `fetchPageJson`
✓ Limita paralelismo do crawling com um pool de workers de tamanho fixo — `scripts/pull-hig.mjs` · `mapWithConcurrency`
✓ Gera uma tabela de consulta das diretrizes baixadas — `scripts/pull-hig.mjs` · `hig-lookup`
✓ Páginas Apple-specific são omitidas com justificativa registrada — `scripts/pull-hig.mjs` · `OMITTED_PAGES`
✗ O restante dos 137 arquivos é conteúdo de referência estático (HIG, guias curated) e configs de agente como SKILL.md e AGENTS.md, sem lógica executável — `SKILL.md` · `SKILL.md`

### florianbruniaux/claude-code-ultimate-guide — descartar

- Código: 1427 arquivos, 36 KB; linguagens: py 49 arq., ts 28 arq., sh 26 arq., mjs 9 arq., js 9 arq.; licença detectada: LICENSE: Attribution-ShareAlike 4.0 International  (modelo: CC-BY-SA-4.0 (Attribution-ShareAlike 4.0 International) — copyleft forte que contaminaria conteúdo derivado)
- Serve ao zylos: nada
- Já no plano: F27A (servidor MCP completo, itens 27.1-27.6) já cobre e supera o único código real do repositório; F37.12/F37.3 já cobrem skills e ganchos de laço

✓ Servidor MCP em TypeScript que expõe 13 ferramentas de busca/leitura do conteúdo do guia (search_guide, read_section, releases, threats etc.) via SDK oficial de MCP — `mcp-server/src/server.ts` · `createServer`
✓ Entrada do binário MCP que conecta o servidor por transporte stdio — `mcp-server/src/index.ts` · `StdioServerTransport`
✓ Prompt MCP 'claude-code-expert' que monta um prompt de sistema instruído a usar search_guide/read_section/get_example como fluxo de resposta — `mcp-server/src/prompts/index.ts` · `registerPrompts`
✓ Recursos MCP que expõem YAML/JSON do catálogo de harnesses de agentes e padrões de design como datasets estáticos — `mcp-server/src/resources/index.ts` · `registerResources`
✓ Script Python que valida checksum SHA-256 do catálogo e sobrepõe sidecar de dados do GitHub (estrelas, archived) de forma determinística — `scripts/build-agent-harness-page.py` · `apply_github_sidecar`
✓ Script Python de build/validação do dataset machine-readable de harnesses de agentes — `scripts/build-agent-harnesses.py` · `build_catalog`
✓ CLI de quiz em JavaScript com perfis (junior/senior/power/pm) e reaproveitamento de perguntas erradas — `quiz/src/index.js` · `selectQuestions`
✓ Hooks em shell para o Claude Code, incluindo bloqueio de ações perigosas e log de atividade — arquivos de shell, não mecanismo integrável — `.claude/hooks/dangerous-actions-blocker.sh` · `dangerous-actions-blocker.sh`

### foundationagents/metagpt — descartar

- Código: 1255 arquivos, 38 KB; linguagens: py 509 arq., js 11 arq., sh 9 arq., ts 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: como referência conceitual de memória indexada por tipo de ação e de otimização de prompt por rodadas (SPO), mas nada que o índice não cubra já ou não faça melhor em Rust. Código Python monolítico com dependências pesadas (llama-index, streamlit, tensorflow) inviabiliza cherry-pick direto.
- Já no plano: F17 (17.1-17.9 executores), F22 (memória/RAG, 22.1-22.8), F31 (projetos com coordenador), F37 37.13 (subagentes), 34.11 (conselho multiprovedor), 30.x (code mode)

✓ Memória em RAM com indexação por tipo de ação (cause_by), sem persistência nem busca vetorial — `metagpt/memory/memory.py` · `Memory`
✓ Fábrica de índices RAG que só empacota llama-index sobre FAISS/Chroma/Elasticsearch/BM25, dependência pesada de terceiros — `metagpt/rag/factories/index.py` · `RAGIndexFactory`
✓ Otimização de prompt auto-supervisionada via Streamlit, utilitária mas fora do escopo do zylos — `metagpt/ext/spo/app.py` · `PromptOptimizer`
✓ Núcleo de multiagentes baseado em papéis (roles) que executam Actions em ambiente compartilhado — equivalente às fases F31/F37 do zylos — `metagpt/actions/action.py` · `Action`
✓ Integração com Minecraft via servidor Express/mineflayer em JavaScript, caso de uso de nicho sem relação com o produto — `metagpt/environment/minecraft/mineflayer/index.js` · `plugin`
✓ Execução de código gerado no notebook (DI) como ação do agente, já coberto pela escada de executores do F17 — `metagpt/actions/di/execute_nb_code.py` · `ExecuteNbCode`
✓ Debate entre agentes como exemplo, mapeando para subagentes/conselho (37.13, 34.11) já planejados — `examples/debate.py` · `Debate`
✓ Compatibilidade de event loop só no Windows/CPython — não é sandbox nem executor, apenas workaround de asyncio — `metagpt/_compat.py` · `pacth_del`

### gepa-ai/gepa — descartar

- Código: 621 arquivos, 188 KB; linguagens: py 104 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente — é uma biblioteca Python de otimização evolutiva de prompts; no máximo serve como referência conceitual para avaliar/melhorar skills e prompts (F33/F32.6), mas o plano já cobre curadoria de memória/skills e benchmark sem este mecanismo.
- Já no plano: F32.6/F33 (curadoria de memória e skills), 30.10 (benchmark de code mode); nada sobre otimização evolutiva de prompts

✓ Motor de otimização que orquestra propostas de candidatos com aceitação, seleção e fronteira de Pareto — `src/gepa/core/engine.py` · `GEPAEngine`
✓ Loop de mutação reflexiva: LM reflete sobre trajetórias e propõe novos textos de componentes — `src/gepa/api.py` · `ReflectiveMutationProposer`
✓ Proposta por fusão de candidatos da fronteira de Pareto — `src/gepa/core/engine.py` · `MergeProposer`
✓ Pruning de programas dominados na fronteira por exemplo de validação — `src/gepa/gepa_utils.py` · `remove_dominated_programs`
✓ Seletores de candidato com epsilon-greedy e fronteira de Pareto — `src/gepa/api.py` · `ParetoCandidateSelector`
✓ Condições de parada compostas (custo, score, timeout, sinal) — `src/gepa/__init__.py` · `CompositeStopper`
✓ Adaptadores de integração incluindo MCP e DSPy para avaliar candidatos — `docs/docs/api/adapters/MCPAdapter.md` · `MCPAdapter`
✓ Wrapper de LM sobre LiteLLM com rastreio de custo e tokens por thread-safe lock — `src/gepa/lm.py` · `TrackingLM`
✓ Modo 'optimize anything': interface única de Engine que roda loop de otimização sobre EvalServer — `src/gepa/oa/engine.py` · `Engine`

### google/agents-cli — descartar

- Código: 698 arquivos, 45 KB; linguagens: py 211 arq., go 7 arq., java 4 arq., ts 4 arq., kt 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o código é CLI Python de templates e deploy GCP, sem mecanismo transferível. No máximo inspiração menor no override declarativo de comandos por extensão e na checagem de compatibilidade de versão, mas o F27/F37 do plano já tratam interoperabilidade e harness com mais profundidade.
- Já no plano: 27.x (MCP, ACP, A2A, agentes de código), 37.x (harness/CLI de agentes); scaffolding e deploy gerenciado não são escopo do plano

✓ CLI em Python com carregamento preguiçoso de comandos e sistema de extensões que sobrescreve subcomandos (group.sub) com verificação de faixa de compatibilidade — `src/google/agents/cli/main.py` · `_apply_extensions`
✓ Scaffold de agente Go/ADK via cookiecutter, com seleção de backend de sessão (in-memory, Agent Runtime, Cloud SQL) por variável de ambiente — `src/google/agents/cli/scaffold/agents/adk_go/main.go` · `sleepAndExit`
✓ Template de agente Claude que registra servidor MCP embutido com ferramenta customizada e restringe allowed_tools — `extensions/claude/template/app/agent.py` · `create_sdk_mcp_server`
✓ Runner que executa o agente em processo e imprime o turno no formato do CLI embutido, com bypass via AGENTS_CLI_DISABLE_OVERRIDES=1 para consultas remotas — `extensions/langchain/template/scripts/run.py` · `_render_turn`
✓ Extensões de comando duplicadas são espelhadas por alias derivado do registro, sem importações extras — `src/google/agents/cli/main.py` · `_mirror_onto_aliases`
✓ Runner Claude com sessão continuável (--session-id) e impressão de tool calls em JSON no stderr — `extensions/claude/template/scripts/run.py` · `run_turn`
✓ Agente LangChain de exemplo que só configura Vertex AI via google.auth quando não há GOOGLE_API_KEY/GEMINI_API_KEY — `extensions/langchain/template/app/agent.py` · `root_agent`

### haih-net/agent — descartar

- Código: 1104 arquivos, 21 KB; linguagens: ts 659 arq., tsx 242 arq., js 19 arq., sh 3 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27 (27A servidor MCP completo, 27B agentes de código), F31 (projetos com coordenador), F22 (memória/RAG) e 28B já cobrem o que o repositório propõe; o código visível é UI React sem valor para o zylos

✓ Contexto de aplicação com autenticação por token JWT gravado em localStorage e reset da store Apollo no login/logout — `src/components/AppContext/index.tsx` · `AppContextProvider`
✓ Componente de upload de imagem com validação de tipo/tamanho e geração de imagem via mutação GraphQL — `src/components/FileUploader/index.tsx` · `FileUploader`
✓ Gerador de imagens no cliente que chama provedor OPENROUTER via useLlmImageGenerationMutation e compara resultados de vários modelos — `src/components/ImageGenerator/index.tsx` · `ImageGenerator`
✓ Uploader múltiplo de arquivos com barra de progresso e estados uploading/success/error/cancelled — `src/components/FilesUploader/index.tsx` · `FilesUploader`
✓ Tema de UI apenas com paletas, breakpoints e tokens de estilo (sem lógica de agentes) — `src/theme/index.tsx` · `theme`
✓ Popup de imagem com portal no body, travamento de scroll e fechamento por Escape — `src/components/ImagePopup/index.tsx` · `ImagePopup`
✓ A árvore contém um servidor MCP como workflow n8n e nós customizados de orquestração (AgentOrchestrator, execTool), porém nenhum desses arquivos aparece nos trechos de código, então o conteúdo não pôde ser verificado — `server/n8n/workflows/mcp-server/index.ts` · `index`

### hkuds/openopc — descartar

- Código: 1261 arquivos, 1848 KB; linguagens: py 293 arq., tsx 54 arq., ts 51 arq., mjs 16 arq., cjs 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias pontuais (permissões nomeadas por agente externo em 37.4 e guardas de conta de sandbox) já estão cobertas ou superadas pelo plano; não há mecanismo reaproveitável que o plano não cubra.
- Já no plano: F27 (27.9-27.13, 27.15-27.26), F31, F37 (37.3, 37.4, 37.13), 32.2, 32.13

✓ CLI Python compartilhada que orquestra execução/resumo de agentes externos (claude-code, codex etc.) com run, resume, wait, send, approve/deny e delegação de aprovações — `src/autoswarm/cli.py` · `dispatch`
✓ Orquestração de chamadas com runners desanexados, lease de bookkeeping e estado em arquivos (task.json, handle.json, result.json), sem serviço central — `src/autoswarm/engine.py` · `start_call`
✓ Guarda de conta: recusa iniciar agente de dentro do sandbox nativo que roda em outra conta do SO — `src/autoswarm/engine.py` · `_same_account`
✓ Comandos desk: identidade estável do controlador, assistente privado, mudança de modo de permissão e cancelamento de turno — `src/autoswarm/desk/cli.py` · `register`
✓ App desktop Electron com bandeja, login item, atualização de skill por agente, e permissões nomeadas por provedor (plan, acceptEdits, bypassPermissions etc.) — `desktop/electron/main.cjs` · `setPreference`
✓ UI de rastro por conversa com chamadas em ordem temporal e decisões de permissão (allow/deny) por operação — `desktop/renderer/app.mjs` · `traceView`
✓ Runtime nativo em Python com loop LLM streaming, batches de ferramentas, hooks pré/pós-ferramenta, ApprovalEngine e gerenciador de subagentes — `autoswarm-v1.0.0/opc/layer3_agent/runtime_v2/runtime.py` · `NativeRuntimeV2`
✗ Centenas de arquivos de prompt de persona (sem lógica executável) dominando a árvore do repositório — `autoswarm-v1.0.0/.opc/prompts/talent/specialized-agents-orchestrator.md` · `specialized-agents-orchestrator`

### holaboss-ai/holaos — descartar

- Código: 2224 arquivos, 39 KB; linguagens: ts 731 arq., tsx 363 arq., py 77 arq., mjs 47 arq., sh 15 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é TypeScript/Electron voltado a um SaaS de apps de provedor (Google Calendar, GitHub) com modelo resource/action próprio. Ideias como ações reversíveis e sync agendado já têm equivalentes no plano (F15, F28B, F34.12) e a implementação não é Rust.
- Já no plano: 27A (servidor MCP), 28B (integrações HTTP/OpenAPI/Composio), 15.5-15.7 (regras e reversão em aprovações), 34.12 (gatilhos agendados)

✓ SDK define apps com recursos em máquina de estados (states, initialState, failedState) e ações validadas contra estados permitidos — `packages/app-builder-sdk/src/app.ts` · `createApp`
✓ Ações são reversíveis: há rota de desfazer que executa um run reverso e valida o status atual da linha — `packages/app-builder-sdk/src/app.ts` · `runRegisteredReverse`
✓ Gera ferramentas derivadas para o agente (listar/obter recursos, ações e ações reversas) a partir dos registros do app — `packages/app-builder-sdk/src/app.ts` · `derivedTools`
✓ Backend de estado persistente em SQLite com backend em memória como padrão — `packages/app-builder-sdk/src/index.ts` · `SqliteStateBackend`
✓ SDK sobe um servidor MCP próprio para produção e transportes de bridge (bearer, Composio, runtime broker) — `packages/app-builder-sdk/src/index.ts` · `startMcpServer`
✓ Bridge de host do desktop com detecção de versão e capacidades, ops de chat e funcionários — `packages/app-host/src/index.ts` · `HostUnavailableError`
✓ Cliente de runtime tipado com namespaces de apps, integrações, memória, sessões e workspaces sobre requestFn com retry/timeout — `packages/runtime-client/src/core.ts` · `createRuntimeClient`
✓ Sincronizações agendadas (cron) com fetch/upsert/normalize para espelhar dados de provedores externos — `packages/app-builder-sdk/reference/gcalendar-events/app.ts` · `app.sync`

### agents/shepherd — indisponível

repositório inexistente ou privado
