# Catálogo — lote 039

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 10 · descartar 39 · indisponível 1 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [spiceai/skills](https://github.com/spiceai/skills) | garimpar | É um plugin de skills em Markdown para o ecossistema Spice (docs, não código de agente), mas traz um harness de avaliação com/sem skill e pipeline de empacotamento/validação que podem informar o F37.12 e o 26.7 do zylos. |
| 2 | [spotify/confidence-ai-plugins](https://github.com/spotify/confidence-ai-plugins) | garimpar | Não é agente/orquestração: é um pacote de plugins Claude Code para migração de feature flags, mas tem código real e um mecanismo reaproveitável de avaliação de skills (servidores fake determinísticos + evals multi-turno) que o plano só cobre parcialmente. |
| 3 | [sravan27/context-os](https://github.com/sravan27/context-os) | garimpar | Código Rust real e testado de redução de contexto por tipo de payload, linter de prompt e memória de sessão estruturada — mecanismos concretos que servem à eficiência de tokens e compactação do zylos, embora parcialmente cobertos pelo plano. |
| 4 | [stackhawk/agent-skills](https://github.com/stackhawk/agent-skills) | garimpar | Código Python/sh real e sólido, mas é um ecossistema de skills/plugins para a plataforma StackHawk (segurança de apps) com harness de avaliação multiplataforma; só o harness de evals e os scripts de validação de plugin/skill são reaproveitáveis, nada do núcleo de agentes do zylos. |
| 5 | [stackhawk/claude-skills](https://github.com/stackhawk/claude-skills) | garimpar | Repositório de skills (Markdown) com harness real de avaliação em Python multi-plataforma (claude-code, codex, cursor, copilot); nada em Rust, mas o desenho do harness de evals e do empacotamento de skills é reaproveitável para os itens 37.12 e os evals das fases 22.6/30.10. |
| 6 | [strands-agents/harness-sdk](https://github.com/strands-agents/harness-sdk) | garimpar | Harness de agente real em Rust/TS/Py com factory única, intervenções de aprovação e memória read-only para subagentes, mas quase tudo já é coberto pelo plano (F36, itens 37.x) |
| 7 | [strvmarv/total-recall](https://github.com/strvmarv/total-recall) | garimpar | Código real e testado de memória/sessões com camadas, MCP shim com proxy e reinício resiliente, e arquivamento de transcritos — maior parte coberta pelo F22/F27, mas o shim e o arquivamento de sessões trazem mecanismos concretos que o plano não cobre explicitamente |
| 8 | [sunnypatneedi/claude-code-contextstellar](https://github.com/sunnypatneedi/claude-code-contextstellar) | garimpar | Código real, mas minúsculo (hooks bash + um scorer em JS para o Claude Code): só vale garimpar a heurística de cache-friendliness; não é Rust e o resto é telemetria para SaaS externo. |
| 9 | [surajsfdc/agentic-swe](https://github.com/surajsfdc/agentic-swe) | garimpar | Código JavaScript/CJS real e testável (gateway de modelos com capability fallback, PDP de políticas por chamada de ferramenta, journal idempotente, gates de auto-melhoria em draft-PR), mas não é Rust e a maioria das ideias já está coberta pelo plano do zylos. |
| 10 | [surt/cleo](https://github.com/surt/cleo) | garimpar | Gerenciador de dependências em Python para artefatos do Claude Code (skills/agents/rules) com resolver semver, lockfile e portões de segurança reais; não é Rust nem agente, mas mecanismos isolados são reaproveitáveis como referência. |
| 11 | [sortlist/overloop-cli](https://github.com/sortlist/overloop-cli) | descartar | É só um CLI de API REST em TypeScript para a plataforma de vendas Overloop (prospects, campanhas, enrollments), sem agente, orquestração, gateway ou qualquer mecanismo de IA reutilizável pelo zylos. |
| 12 | [sortlist/signals-cli](https://github.com/sortlist/signals-cli) | descartar | CLI TypeScript de vendas/leads do produto Max da Sortlist: é cliente HTTP de SaaS proprietário com OAuth device flow, sem motor de agentes, orquestração ou mecanismo reaproveitável para o zylos. |
| 13 | [soulz-io/plugin](https://github.com/soulz-io/plugin) | descartar | Não há código algum: apenas plugin.json, .mcp.json e README, sem licença e sem bytes de código. |
| 14 | [soumatheusgomes/vibe-coding-toolkit](https://github.com/soumatheusgomes/vibe-coding-toolkit) | descartar | Toolkit de templates/prompts/docs para projetos Next.js em JavaScript, sem nada de agentes de IA em Rust que o zylos não já cubra de forma mais profunda. |
| 15 | [sourceverify-ai/sourceverify-skill](https://github.com/sourceverify-ai/sourceverify-skill) | descartar | Não há código real: só Markdown/JSON de plugin Claude (SKILL.md, api-reference.md, evals.json), sem linguagem de programação detectada. |
| 16 | [souzavinny/backend-security-skills](https://github.com/souzavinny/backend-security-skills) | descartar | Sem nenhum código real: 82 arquivos, zero bytes de código — é só coleção de skills em Markdown (SKILL.md/references) para plugins do Claude, não um mecanismo implementado. |
| 17 | [spinov001-art/awesome-ai-agents](https://github.com/spinov001-art/awesome-ai-agents) | descartar | Repositório sem nenhum código: apenas um README.md, sem licença e sem arquivos de implementação, é uma lista curatorial e não um mecanismo reaproveitável. |
| 18 | [spoki-app/spoki-claude-plugin](https://github.com/spoki-app/spoki-claude-plugin) | descartar | Não há código próprio: o repositório é um empacotador (plugin Claude) com Markdown, scripts shell que apenas baixam/executam um binário Go fechado (spoki-mcp) e binários pré-compilados; nada reaproveitável para o zylos. |
| 19 | [spotify/ads-claude-plugin](https://github.com/spotify/ads-claude-plugin) | descartar | Plugin de skills/hooks em shell para a API de anúncios do Spotify, específico de domínio (Claude/Codex/Antigravity), sem mecanismo geral reaproveitável ao projeto Rust do zylos. |
| 20 | [spotify/save-to-spotify](https://github.com/spotify/save-to-spotify) | descartar | CLI Go do Spotify para upload de episódios de podcast com OAuth PKCE/DPoP e TTS — código real e bem feito, mas sem relação com agentes de IA, orquestração ou qualquer mecânica do zylos. |
| 21 | [srbentostk/smart-content-plugin](https://github.com/srbentostk/smart-content-plugin) | descartar | Pacote de prompts/skills em Markdown e scripts shell de instalação/extração para Claude Code, sem Rust e sem mecanismo reaproveitável pelo zylos |
| 22 | [srclight/claude-code-plugin](https://github.com/srclight/claude-code-plugin) | descartar | Não há código real: o repositório é um plugin de skills/prompts em Markdown com um único script shell de hook; nada de mecanismo implementado em Rust ou outra linguagem que o zylos não já cubra. |
| 23 | [stanfordnlp/dspy](https://github.com/stanfordnlp/dspy) | descartar | Framework Python de otimização de prompts/programas de LM; os mecanismos concretos (roteador de provedores, OAuth, metadata de modelos) já são cobertos pelo plano do zylos e não são reaproveitáveis em Rust. |
| 24 | [statsclaw/statsclaw](https://github.com/statsclaw/statsclaw) | descartar | Não é código: é um framework de Markdown para orquestrar o Claude Code (agentes .md, skills .md, templates), sem nenhuma lógica em Rust ou runtime próprio; o único código real é um validador de estrutura em shell. |
| 25 | [steve228uk/metro-mcp](https://github.com/steve228uk/metro-mcp) | descartar | Servidor MCP em TypeScript/Node para depurar apps React Native via Metro/CDP; código real e bem feito, mas domínio (iOS/Android/RN) não serve ao zylos. |
| 26 | [stifler7/claude-plugins](https://github.com/stifler7/claude-plugins) | descartar | Não há código real: são só manifestos de plugin, Markdown de skills/prompts e JSONs de métricas do GitHub; bytes de código = nenhum |
| 27 | [strale-io/agent-skills](https://github.com/strale-io/agent-skills) | descartar | Não há nenhum arquivo de código (0 bytes de código, 'nenhum arquivo de código encontrado'): é só Markdown (README, SKILL.md) e JSON de configuração de plugin/marketplace, sem mecanismo executável. |
| 28 | [strands-agents/sdk-python](https://github.com/strands-agents/sdk-python) | descartar | SDK de agentes multiprovador com harness próprio, mas tudo que tem de mecanismo concreto já está coberto pelas fases do plano e é Python/TS/Bedrock, não aproveitável como código Rust no zylos. |
| 29 | [stratalab/strata-agent-skills](https://github.com/stratalab/strata-agent-skills) | descartar | É só um instalador npm de configuração de MCP/skills para editores (VS Code, Cursor, Claude), sem motor de agentes, orquestração ou mecanismo reaproveitável ao plano. |
| 30 | [streamsapps/nuberea-mcp](https://github.com/streamsapps/nuberea-mcp) | descartar | Não há nenhum código real: 0 bytes de código, só manifestos de plugin, skills em Markdown e CI de publicação — um pacote de registro, não um servidor MCP. |
| 31 | [streetstripe/delegate-claude-to-copilot](https://github.com/streetstripe/delegate-claude-to-copilot) | descartar | Ponte MCP minúscula (1 arquivo JS) que delega tarefas ao Copilot CLI; mecanismo de delegação a agente externo já é coberto pelo plano do zylos. |
| 32 | [stripe/ai](https://github.com/stripe/ai) | descartar | Não é um motor de agentes em código: é um repositório de conteúdo — skills em Markdown do Stripe sincronizadas do docs.stripe.com e distribuídas como plugins para Claude/Cursor/Gemini/Grok, com scripts JS pequenos de hooks/telemetria; nada mecanicamente reaproveitável para o zylos. |
| 33 | [stunt-double/stuntdouble-mcp](https://github.com/stunt-double/stuntdouble-mcp) | descartar | Plugin de skills/prompts para Claude Code/Cursor com dois hooks em Node; quase tudo é SKILL.md e manifesto, sem motor próprio nem código Rust, e os ganchos/skills já estão cobertos pelo plano. |
| 34 | [sudarshanchaudhari/droidforge](https://github.com/sudarshanchaudhari/droidforge) | descartar | Conjunto de prompts/markdown e dois scripts (bash/python) para Android/Gradle via Claude Code; sem Rust e sem mecanismo reaproveitável ao zylos. |
| 35 | [sudarshanchaudhari/playcraft](https://github.com/sudarshanchaudhari/playcraft) | descartar | Repositório de skills/comandos em Markdown para publicação na Play Store (Claude plugin), com apenas um script Python de validação de listagem — nada de agentes/orquestração em código real. |
| 36 | [sudhan30/freshprobe](https://github.com/sudhan30/freshprobe) | descartar | Ferramenta CLI/serviço em Go para sondar frescor e vivacidade de endpoints HTTP (liveness, TLS, DNS, cache); sem agentes, orquestração ou mecanismo reaproveitável para o zylos. |
| 37 | [sujithkrishnan-dev/prodmaster-ai](https://github.com/sujithkrishnan-dev/prodmaster-ai) | descartar | Plugin de skills/hooks para Claude Code em Python/Markdown, sem código Rust; os poucos mecanismos reais (ganchos de segurança, gate de parada) já são cobertos pelo plano do zylos. |
| 38 | [summerengine/summer](https://github.com/summerengine/summer) | descartar | É um kit de ferramentas TypeScript para o Godot (motor de jogos) via MCP/CLI; código real e bem feito, mas sem mecanismo aplicável ao núcleo Rust de agentes do zylos. |
| 39 | [sumup/sumup-skills](https://github.com/sumup/sumup-skills) | descartar | Repositório de documentação/skills de domínio da SumUp (pagamentos) com só 3 scripts de empacotamento/validação; nenhum mecanismo de agentes reaproveitável além do formato de skills, que o plano já cobre (37.12). |
| 40 | [sunnydevendranadh/html.md](https://github.com/sunnydevendranadh/html.md) | descartar | Validador TypeScript de templates HTML do plugin Bloom (Claude Code) para relatórios visuais; nada de agentes, orquestração, gateway ou MCP aplicável ao zylos. |
| 41 | [sunrisesillneversee/moses-governance](https://github.com/sunrisesillneversee/moses-governance) | descartar | Plugin/MCP em Python para Claude Code com governança por prompts e hash chains — grande parte é doc/markdown, mecanismos (modos/posturas como texto no prompt, ledger JSONL) já cobertos pelas fases F14/F15/F37 e não há código Rust reaproveitável. |
| 42 | [sunrisesillneversee/moses-governance-cowork](https://github.com/sunrisesillneversee/moses-governance-cowork) | descartar | Sem nenhum código: só arquivos Markdown de comandos/skills para o Claude, nenhum mecanismo executável em Rust. |
| 43 | [sunzey/seagent](https://github.com/sunzey/seagent) | descartar | Fork de estudo acadêmico que empacota o benchmark OSWorld (Python) com scripts de destilação/treino GRPO de modelos visuais; nada em Rust, sem licença na raiz, e nenhum mecanismo orquestração/gateway/sandbox aproveitável pelo zylos. |
| 44 | [supabase-community/supabase-plugin](https://github.com/supabase-community/supabase-plugin) | descartar | Repositório sem nenhum código real: é só um pacote de skills em Markdown e manifests JSON de plugins para agentes externos, sem licença e sem mecanismo reaproveitável. |
| 45 | [supabase/agent-skills](https://github.com/supabase/agent-skills) | descartar | Não é código de agentes: é um catálogo de skills em Markdown (2 arquivos TS no total, o único código é um script de empacotamento de release), sem mecanismo de orquestração/execução aproveitável. |
| 46 | [superdesigndev/superdesign-skill](https://github.com/superdesigndev/superdesign-skill) | descartar | É um pacote de skill em Markdown/JS para harnesses (DeepSeek dsh/Claude/Codex/Cursor) de design de UI, sem código Rust nem mecanismo de agente/orquestração reaproveitável pelo zylos. |
| 47 | [superglue-ai/cli](https://github.com/superglue-ai/cli) | descartar | CLI TypeScript cliente de um SaaS de integrações (superglue): chama API remota para construir/rodar ferramentas e servidores MCP, sem motor de agentes ou mecanismo reaproveitável além de padrões de CLI/OAuth que o plano já cobre |
| 48 | [superpositionhq/anson-v2](https://github.com/superpositionhq/anson-v2) | descartar | Coleção de skills/templates em Markdown e scripts Python de verificação de OAuth para um assistente pessoal (Gmail, Slack, Notion); não é engine de agentes nem tem mecanismo reutilizável para o zylos. |
| 49 | [surajhk/claude-skills](https://github.com/surajhk/claude-skills) | descartar | Não há código: só 6 arquivos, todos Markdown/JSON de marketplace, com zero bytes de código e sem licença. |
| 50 | [sujinhwang27/agent-os-lab](https://github.com/sujinhwang27/agent-os-lab) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### spiceai/skills — garimpar

- Código: 78 arquivos, 45 KB; linguagens: py 6 arq., sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A metodologia de benchmark com/sem skill (run_evals.py, grade_eval.py, build_benchmark.py) serve de referência para o 26.7 e para validar o carregamento progressivo de skills do 37.12. O contrato de validação/empacotamento determinístico (validate_plugin.py, package_plugin.sh) é paralelo útil ao 32.9 e 35.4 (integridade e assinatura de skills). As skills em si não servem.
- Já no plano: 37.12, 26.7, 32.9, 35.4

✓ Roda evals de cada skill via CLI do Claude em dois modos (com e sem a skill carregada), salva resposta e tempo por execução — `scripts/run_evals.py` · `run_single_eval`
✓ Corrige saídas dos evals contra asserções 'contains' e 'regex' declaradas em eval_metadata.json, gerando grading.json com evidências — `grade_eval.py` · `grade`
✓ Consolida pass_rate, tempo e tokens com/sem skill em benchmark.json com média/desvio e notas (ex.: asserção que passa sem a skill) — `build_benchmark.py` · `build_benchmark`
✓ Valida o contrato de publicação do plugin offline: versões alinhadas entre manifests (claude/codex/cursor/grok), frontmatter das skills, teto de 500 linhas e bloqueio de instaladores remotos e symlinks — `scripts/validate_plugin.py` · `validate_source`
✓ Empacota ZIP e tar.gz determinísticos (timestamps fixos, permissões normalizadas) excluindo arquivos privados, evals e configs locais — `scripts/package_plugin.sh` · `normalize`
✓ Verifica que toda skill declara compatibilidade de versão com o runtime Spice e que nenhum doc aponta para trunk — `scripts/check_versions.sh` · `versions_in`
✓ Prepara release verificada com checksums SHA-256, catálogos por marketplace e guia de submissão gerado — `scripts/prepare_release.py` · `prepare`
✗ As skills em si são documentação de uso do Spice (SQL, datasets, setup, terraform etc.), não mecanismo de agente executável — `skills/sql/SKILL.md` · `SKILL.md`

### spotify/confidence-ai-plugins — garimpar

- Código: 249 arquivos, 115 KB; linguagens: ts 43 arq., py 12 arq., tsx 5 arq., js 2 arq., go 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão reaproveitável é o harness de avaliação de skills: fixtures determinísticas (servidor fake por provedor) + casos YAML + scorers/juiz LLM + driver multi-turno com rastro. Isso serve de referência para os evals do F22.6 e para verificar skills geradas (34.8, 37.12). As skills de migração de feature flags em si não servem ao zylos.
- Já no plano: Parcialmente: 22.6 (conjunto de avaliação), 34.8 (skill verificada por execução), 37.12 (skills completas); o harness multi-turno com juiz LLM e fixtures por provedor não está coberto

✓ Servidor fake da API REST do Eppo em Python que serve fixtures curadas de feature flags (environments, allocations, targeting_rules) derivadas do OpenAPI público, para testar a skill de migração ponta a ponta — `skills/migrate-eppo/test-fixtures/server.py` · `ENVIRONMENTS`
✓ Helper que gera o par estável de variações booleanas {Enabled, Disabled} com IDs determinísticos usados nas fixtures de flags — `skills/migrate-eppo/test-fixtures/server.py` · `_bool_variations`
✓ Servidor fake da API do Optimizely que combina dois base paths (/flags/v1 e /v2) numa porta só e codifica audiências como string JSON da linguagem de condições (and/or/exact/semver_ge/substring), marcando casos não migráveis como BLOCKED — `skills/migrate-optimizely/test-fixtures/server.py` · `_rule`
✓ Servidor fake do Statsig Console com gates/configs/experiments cujas fixtures exercitam cada ramo da tabela de mapeamento de operadores, incluindo passes_gate e passes_segment marcados como BLOCKED — `skills/migrate-statsig/test-fixtures/server.py` · `GATES`
✓ Fixture de servidor Go com OpenFeature que implementa relay de assignment (BOOLEAN/STRING/NUMERIC/INTEGER/JSON) contra o provider do Confidence, usado como alvo pós-migração — `skills/migrate-eppo/test-fixtures/phase2-examples/go-server/main.go` · `handleAssignment`
✓ Fixture Python/Flask equivalente do relay de assignment usando o SDK Confidence com provider OpenFeature — `skills/migrate-eppo/test-fixtures/phase2-examples/python-server/src/server.py` · `initialize_client`
✓ Código legado real de exemplo (Optimizely SDK com datafile polling e decide/track_event) que serve de entrada para a migração — `skills/migrate-optimizely/test-fixtures/phase2-examples/python-server/app.py` · `optimizely_client`
✗ Suite de evals em TypeScript para as skills: casos YAML por plataforma (eppo, optimizely, posthog, statsig, onboard), scorers dedicados e juiz LLM, com driver multi-turno e rastro (trace) na árvore — `evals/multi-turn/trace.ts` · `trace.ts`

### sravan27/context-os — garimpar

- Código: 245 arquivos, 105 KB; linguagens: py 47 arq., rs 35 arq., ts 13 arq., sh 2 arq., rb 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os reducers tipados com proteções e fail-open servem ao item 25.2 (eficiência de tokens) e à compactação do 37.6/35.8 como camada determinística antes do LLM. O StructuredSessionMemory (constraints, arquivos modificados, abordagens falhadas) alimenta a memória em três camadas do 34.20 e o linter de prompt pode virar habilidade de higiene de prompt do CLI. O estimate_text é reutilizável para o teto de tokens e o livro de evidências (F14).
- Já no plano: parcial: 25.2, 35.8, 37.6, 34.20; os reducers determinísticos por tipo de payload e o linter de prompt não estão cobertos explicitamente

✓ Motor de reducers tipados (stack trace, log de teste, build, lint, JSON, config) com detecção por confiança, modos safe/balanced/aggressive e fail-open — `crates/reducer-engine/src/lib.rs` · `ReducerRegistry`
✓ Proteções que preservam blocos de código, comandos, caminhos, versões e literais protegidos, reapensando o que faltou após a redução — `crates/reducer-engine/src/lib.rs` · `append_missing_protected_context`
✓ Pipeline de proxy que classifica o payload, aplica reducer, mede tokens antes/depois e registra proveniência de cada transformação — `crates/proxy-core/src/lib.rs` · `intercept_request`
✓ Linter de prompt que detecta redundância, escopo largo, objetivo ambíguo e ausência de critérios de aceite, com estimativa de tokens desperdiçados e reescrita estruturada — `crates/prompt-linter/src/lib.rs` · `analyze_prompt`
✓ Memória de sessão estruturada persistida em arquivo com objetivo, constraints rígidos, arquivos modificados, abordagens falhadas e próximas ações, com diff entre estados — `crates/session-memory/src/lib.rs` · `StructuredSessionMemory`
✓ Memória de repositório que varre o repo, detecta framework e gera artefatos JSON/Markdown de rotas, módulos, componentes, configs e mapa de dependências — `crates/repo-memory/src/lib.rs` · `build_repo_memory`
✓ Configuração em camadas global+projeto com merge, validação e políticas por tipo de reducer — `crates/config/src/lib.rs` · `ContextOsConfig`
✓ Estimador de tokens por família de modelo usado como métrica antes/depois em todo o pipeline — `crates/token-estimator/src/lib.rs` · `estimate_text`

### stackhawk/agent-skills — garimpar

- Código: 355 arquivos, 104 KB; linguagens: py 37 arq., sh 11 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O harness de evals (adapters por plataforma, grading determinístico + rubric, replay/regrade, matriz de células e digest) é um modelo concreto para os evals do zylos (F22.6, F31.9, noturno) e para testar skills/plugins do 37.12/32.9. O probe de hooks e o validador de duplicação de regras/hooks servem de referência para a integridade de plugins/skills (32.9, 35.4). O resto (skills de scan StackHawk, marketplace) não serve.
- Já no plano: parcialmente: evals aparecem em 22.6, 31.9 e 26.7; integridade de plugins/skills em 32.9 e 35.4; não há item cobrindo harness de eval multiplataforma com replay/regrade

✓ CLI unificada de evals que roda prompts contra adapters de várias plataformas (claude-code, codex, cursor, copilot, agy), grada por checks/rubric e grava traces e summary.json — `evals/cli.py` · `compare_skill`
✓ Adapters de harness por plataforma para executar o mesmo eval em agentes de código diferentes, com adapter e run-evals separados por plataforma — `evals/harnesses/claude-code/adapter.py` · `adapter`
✓ Lib de grading com grade e grade_discovery que combina checks determinísticos e julgamento por rubric/modelo — `evals/lib/grading.py` · `grade_discovery`
✓ Replay/regrade que regrada um trace gravado sem rodar o agente de novo — `evals/lib/replay.py` · `regrade`
✓ Probe que roda hooks de plugin como o Cursor os executaria (payloads, env, variantes com CLAUDECODE herdado) e detecta se o hook 'age' — `scripts/cursor-hook-probe.py` · `probe`
✓ Validador de layout de marketplace que conta regras router/stop hooks duplicados em instalações Claude/Cursor e falha o release — `scripts/check-marketplace-layout.py` · `Layout`
✓ Export determinístico do marketplace por commit (git archive, sha256, recusa commit com arquivos gerados divergentes) com modo --verify — `scripts/export-marketplace.py` · `ExportError`
✓ Rubric qualitativa grade_rubric só rodada em modo --full-auto quando o skill disparou corretamente — `evals/lib/rubric.py` · `grade_rubric`

### stackhawk/claude-skills — garimpar

- Código: 355 arquivos, 104 KB; linguagens: py 37 arq., sh 11 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O harness de evals (prompts.yaml, process-checks, rubric, traces regraváveis, baselines e lift por plataforma) é o modelo mais concreto para os evals de skills e de code mode do plano; o desenho de SKILL.md com referências e o smoke test de carregamento ajudam o item 37.12. O validador de layout anti-duplicação de regras/hooks é útil se o zylos distribuir skills/plugins. O resto (hawkscan, StackHawk) é domínio de segurança de apps e não serve.
- Já no plano: 37.12 (skills completas), 34.8 (skill gerada e verificada por execução), 22.6 (conjunto de avaliação), 30.10 (benchmark code mode), 32.9 (integridade de plugins/skills)

✓ CLI unificada de evals que lança adaptadores por plataforma (claude-code, codex, cursor, copilot, agy), avalia gatilho de skill, grava result.json e trace por prompt, e falha CI só em falha de plumbing — `evals/cli.py` · `get_adapter`
✓ Avaliação qualitativa por rubrica (julgador via ANTHROPIC_API_KEY) separada da avaliação de gatilho, rodando apenas em modo full_auto quando a skill disparou corretamente — `evals/cli.py` · `grade_rubric`
✓ Células de avaliação persistidas em CellReport (plataforma, skill, modelo, commit) e agregadas em um digest pivotado com baseline e lift — `evals/cli.py` · `CellReport`
✓ Sonda que roda um hook de plugin exatamente como o Cursor o executaria (variáveis de ambiente, payloads, working dir) e decide se o hook age, com variantes herdando CLAUDECODE e payloads do Claude Code — `scripts/cursor-hook-probe.py` · `probe`
✓ Validador de layout de marketplace que conta regras router e stop hooks duplicados ao instalar plugins do Claude Code importados pelo Cursor, e se recusa a pastas listadas pelo Claude carregando regras/hooks do Cursor — `scripts/check-marketplace-layout.py` · `Layout`
✓ Exportador determinístico de marketplace por commit: usa git archive com LF, recusa commit cujo código gerado difere das fontes, valida symlinks e confere o payload com hash sha256 por arquivo — `scripts/export-marketplace.py` · `ExportError`
✓ Script de stamp de versão que aplica X.Y.Z em manifestos json e frontmatter yaml listados em .version-b.json, com arquivos stamp_only que não podem carregar versão na árvore — `scripts/bump-version.sh` · `update_yaml_frontmatter`
✓ Smoke test ao vivo do plugin no Cursor CLI: agente em modo ask lista skills com e sem o plugin (grupo de controle) para provar carregamento — `scripts/cursor-plugin-smoke.sh` · `stop_unless_ok`

### strands-agents/harness-sdk — garimpar

- Código: 4805 arquivos, 117 KB; linguagens: ts 647 arq., py 579 arq., rs 378 arq., tsx 36 arq., mjs 13 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: 
- Já no plano: F36 (harness2, sem texto), F30 (30.1-30.4), 37.3/37.4/37.12/37.13, F14, F22, 35.8

✓ Factory única create_harness que monta um agente pré-configurado (modelo, ferramentas embutidas, MCP, sessão, skills, memória, caching) num só chamada — `harness-rs/strands-harness/src/agent.rs` · `create_harness`
✓ Camada de intervenção para gate de chamadas de ferramenta: preset 'ask' aprova tudo, 'smart' usa classificador LLM de risco, política Cedar em .cedar-wasm, e o subagente herda a política para não burlar — `harness-rs/strands-harness/src/agent.rs` · `InterventionsOption`
✓ Memória de longo prazo em arquivos markdown com extração em segundo plano e view read-only para subagente (não promove subtarefa descartável ao store) — `harness-rs/strands-harness/src/memory.rs` · `resolve_memory`
✓ Ferramenta subagent sempre roda em background e reconstrói o filho com a configuração do pai, com guard de profundidade de delegação — `harness-py/src/strands_harness/agent.py` · `build_default_subagent`
✓ Programmatic tool caller como ferramenta embutida com worker isolado e testes de isolamento (executar programa em vez de chamar ferramenta por ferramenta) — `harness-rs/strands-harness/src/tools/programmatic_tool_caller.rs` · `programmatic_tool_caller`
✓ Sandbox embutido com ferramentas vendidas (ex. sandbox_bash) e as ferramentas built-in roteadas através dele — `harness-rs/strands-harness/src/sandbox.rs` · `Sandbox`
✓ Detecção de colisão de nomes de ferramentas entre fontes (built-in, tools, plugins) que falha na construção nomeando a fonte perdedora — `harness-py/src/strands_harness/agent.py` · `_check_name_collisions`
✓ Context manager que descarrega resultados grandes de ferramenta fora do contexto (preview + referência) com ferramenta retrieve_context para reler — `harness-ts/src/agent.ts` · `contextManager`

### strvmarv/total-recall — garimpar

- Código: 1412 arquivos, 21 KB; linguagens: cs 402 arq., js 53 arq., tsx 40 arq., ts 17 arq., sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O shim MCP (jsonrpc-stdio + proxy + máquina de estados de provisionamento/reinício) seria um referência concreta para o 27.1/37.16, e o arquivamento de transcritos de sessão com breadcrumb pós-compactação complementa o 34.20 e 37.5/37.6. Os hooks por host e a UI de memória são menos relevantes, pois o zylos já tem cockpit e memória/RAG próprios (F22, F23).
- Já no plano: parcialmente: 27.1, 27.2, 37.16 (MCP servidor/cliente) e 34.20/37.5/37.6 (memória em camadas, checkpoints, compactação) cobrem a maior parte; o shim resiliente de MCP e o breadcrumb pós-compactação não aparecem no índice

✓ Estado de prontidão do MCP em máquina de estados com provisionamento com retentativas (5/10/20/40/60s) e reinício do motor com backoff exponencial e orçamento de reinícios — `bin/shim/orchestrator.js` · `runShim`
✓ Servidor MCP sintetiza respostas not_ready para ids pendentes quando o motor morre e envia notifications/tools/list_changed ao reconectar — `bin/shim/orchestrator.js` · `onEngineExit`
✓ CLI do plugin remove variáveis de ambiente que definem a store para garantir que a CLI e o servidor MCP usem o mesmo banco — `cursor/cli.js` · `strippedEnv`
✓ Marcador de sessão viva grava qual sessão o processo host está rodando, com sentinel live/enabled e desativação no Windows — `hooks/live-marker/run.sh` · `write-marker.js`
✓ Hook de início de sessão injeta conteúdo de skill com escaping JSON e formatos distintos por host (Cursor, Claude Code, Copilot CLI) — `hooks/session-start/run.sh` · `escape_for_json`
✓ Interface web React consulta a memória por ferramentas MCP memory_search/memory_list com filtros por tier e tipo de conteúdo — `src/TotalRecall.Web/ClientApp/src/pages/Memory.tsx` · `Memory`
✓ Roteador da UI web com páginas de Dashboard, Memory, KnowledgeBase, Usage, Insights, Eval e Config — `src/TotalRecall.Web/ClientApp/src/App.tsx` · `AppShell`
✗ Hook de compactação injeta breadcrumb JSON informando que o transcorrido completo está arquivado e pesquisável via transcript_search/transcript_get — `hooks/compaction-breadcrumb/run.sh` · `escape_for_json`

### sunnypatneedi/claude-code-contextstellar — garimpar

- Código: 11 arquivos, 14 KB; linguagens: sh 3 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: A única ideia aproveitável é o detector de padrões hostis ao cache de prompt (datas/UUIDs/session IDs no início do contexto) e o inventário de desperdício de tokens, que caberiam como heurística local no item de eficiência de tokens (25.2/37.7). Os hooks de telemetria e o fluxo para SaaS externo não servem — o zylos já tem livro de evidências e rastro próprios (F14).
- Já no plano: 25.2 (eficiência de tokens) e 37.7 (cache de prompt) cobrem o tema em geral; a heurística específica de cache-hostile patterns não está listada

✓ Gancho PreToolUse que, sem chave de API, pontua localmente o prompt via Node e injeta feedback como additionalContext na resposta do hook — `scripts/pre-tool-use.sh` · `scorer.js`
✓ Scorador local autônomo que mede densidade, clareza estrutural, especificidade e padrões hostis ao cache de prompt (datas, UUIDs, session IDs) com pesos fixos — `scripts/scorer.js` · `scoreCacheFriendliness`
✓ Estimador de tokens por regex que penaliza 'palavras de desperdício' (cortesias, redundâncias) listadas em WASTE_PATTERNS — `scripts/scorer.js` · `scoreTokenUtilization`
✓ Extração do texto do prompt a partir de campos do tool_input (command, content, new_string, prompt) com fallback ao campo de string mais longa — `scripts/scorer.js` · `extractPromptText`
✓ Gancho PostToolUse que envia resultado de ferramenta (sucesso/falha, stderr truncado, exit code) por curl fire-and-forget para o serviço contextstellar.com — `scripts/post-tool-use.sh` · `PAYLOAD`
✓ Gancho Stop que reporta métricas de fim de sessão (tokens totais, custo em USD, stop_reason) ao mesmo endpoint externo — `scripts/session-stop.sh` · `TOTAL_COST`
✓ Modo nuvem que aceita decision e additionalContext vindos da API remota para bloquear/anotar o uso de ferramenta — `scripts/pre-tool-use.sh` · `DECISION`

### surajsfdc/agentic-swe — garimpar

- Código: 1532 arquivos, 61 KB; linguagens: cjs 370 arq., sh 12 arq., js 11 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de design para três coisas já planejadas mas com detalhes aproveitáveis: validação de capacidades por modelo com fallback (F28.3/F25.2), o registro de uso/custo por chamada com idempotência (F16.7/F35.2) e os portões de auto-melhoria em draft-PR sem permissão de merge (34.14/F37.1). Os testes de conformidade de adapter (runConformanceSuite) também inspiram o contrato de provedores do F28.
- Já no plano: F16.7, F25.2, F28.3, 34.14, F37.1, F35.2

✓ Gateway de modelos com seleção por tier (fast/balanced/heavy), verificação de capacidades (tools, json_schema, vision, context_tokens) e fallback para modelos alternativos — `scripts/lib/model-gateway/gateway.cjs` · `createModelGateway`
✓ Validação de saída estruturada contra response_schema com tentativa de reparo antes de falhar (STRUCTURED_OUTPUT_INVALID) — `scripts/lib/model-gateway/gateway.cjs` · `validateAgainstSchema`
✓ Avaliador de política por chamada de ferramenta (banned_tools, banned_commands, protected_paths, phase_tool_allowlist) que extrai comandos de shell e caminhos-alvo de edições — `scripts/lib/policy/runtime.cjs` · `evaluateToolCall`
✓ Runtime de máquina de estados por trilhas lean/standard/rigorous com artefatos obrigatórios por fase, eventos de journal com idempotency_key e escalonamento em falha crítica de política — `scripts/lib/hosted-runtime/index.cjs` · `createRuntime`
✓ Registro de uso/custo por chamada (input/output tokens, cache_read, usd, latência, status) gravado em journal com máscara de segredos — `scripts/lib/model-gateway/gateway.cjs` · `recordUsage`
✓ Módulo de auto-melhoria governada: proposta/avaliação como eventos de journal, portões de promoção com revisão independente e proibição explícita de merge/deploy sem autoridade humana — `scripts/lib/improvement/index.cjs` · `evaluatePromotionGates`
✓ Adapter de provedores locais (Ollama e llama.cpp) com exigência de base_url em loopback e negação padrão sem avaliador de política — `scripts/lib/model-gateway/index.cjs` · `createOllamaAdapter`
✓ Suite de benchmark com validação de tarefas (task.json, scoring.json com pesos somando 1.0, patterns.json esperados) e scoring de worklog com limiar de 0.6 — `scripts/bench/run.cjs` · `validateTask`

### surt/cleo — garimpar

- Código: 48 arquivos, 123 KB; linguagens: py 10 arq.; licença detectada: GPL (modelo: GPL-3.0-or-later)
- Serve ao zylos: Serve como referência de design para um catálogo/mercado de skills e plugins do zylos: resolver semver com lockfile, portões de segurança na instalação (contenção de caminho, symlink, tamanho) e dry-install antes de publicar. Os detectores de vazamento e a adoção de skills não rastreadas também são aproveitáveis. Como é Python/GPL, o valor é conceitual, não de código copiável.
- Já no plano: parcialmente: 37.12 (skills completas), 32.9 e 35.4 (integridade/assinatura de plugins e skills), F33 trilha B (34.4); não cobre o gerenciador de dependências de skills com lockfile

✓ Resolver de dependências transitivas com toposort de Kahn, detecção de ciclo e conflito de constraints de versão — `tools/lib/resolver.py` · `resolve_all`
✓ Portões de segurança puros na instalação de pacotes: contenção de caminho no cache, rejeição de symlink em manifest e limite de tamanho de hook — `tools/lib/security.py` · `validate_item_source`
✓ Parser semver próprio (sem dependências) com resolução de versão por tags git via ls-remote — `tools/lib/semver.py` · `resolve_version`
✓ Lockfile com itens tipados (tipo, nome, caminho, sha) e modo de instalação copy/symlink — `tools/cleo.py` · `LockPackage`
✓ Descoberta de skills não rastreadas no filesystem para adoção, com detecção de proveniência git — `tools/lib/adopt.py` · `scan_untracked`
✓ Validação de frontmatter de skills/agents e detector de vazamento de dados sensíveis (emails, caminhos home) em artefatos de pacote — `tools/lib/checks.py` · `find_leaks`
✓ Validação de publicação com dry-install em projeto temporário antes de liberar o pacote — `tools/lib/publish.py` · `validate_publish`
✓ Hash determinístico de árvore de arquivos para integridade de artefatos — `tools/cleo.py` · `sha256_tree`

### sortlist/overloop-cli — descartar

- Código: 33 arquivos, 44 KB; linguagens: ts 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um cliente CRUD para uma API SaaS de vendas outbound; o zylos não tem integração Overloop no plano e os padrões (yargs, fetch REST) já são triviais e cobertos pelas próprias ferramentas HTTP/OpenAPI do F28.
- Já no plano: não

✓ Cliente HTTP único com chave de API em Authorization e base https://api.overloop.ai, cobrindo endpoints REST de prospects, organizações, listas, campanhas, sourcings e conversas — `src/api.ts` · `OverloopAPI`
✓ Registro de ~60 subcomandos yargs agrupados por domínio (prospects, campaigns, steps, enrollments), sem lógica de agente ou planejamento — `src/index.ts` · `paginationOptions`
✓ CLI CRUD para etapas de campanha com encadeamento por previous-step-id e posição de ramo — é fluxo de e-mail marketing, não orquestração de agentes — `src/index.ts` · `campaignOption`
✓ Configuração salva em ~/.overloop/config.json com permissão 0600 e chave via variável de ambiente OVERLOOP_API_KEY — `src/config.ts` · `saveConfig`
✓ Bulk de inscrições aceita lista separada por vírgula e converte em prospect_ids; nada além de chamadas REST — `src/commands/enrollments.ts` · `bulkCreateEnrollments`
✓ Tratamento do 422 ao substituir steps com prospects inscritos (confirm_disenroll), único detalhe de lógica de negócio do repo — `src/commands/campaigns.ts` · `updateCampaign`
✗ Empacotado como plugin do Claude (plugin.json, SKILL.md, hooks), mas os hooks/skills são documentos Markdown, não código — `.claude-plugin/plugin.json` · `plugin.json`

### sortlist/signals-cli — descartar

- Código: 25 arquivos, 34 KB; linguagens: ts 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em yargs que só expõe comandos CRUD do SaaS Max (signals, businesses, subscriptions, leads, integrations, webhooks), sem lógica de agente — `src/index.ts` · `enrollLeads`
✓ Cliente HTTP com bearer token, refresh proativo com skew de 60s e retry único em 401 — `src/api.ts` · `ApiClient`
✓ Autenticação por OAuth device flow (RFC 8628) com polling e tratamento de slow_down — `src/oauth.ts` · `pollForToken`
✓ Credenciais salvas em ~/.max/config.json com permissões 0o600 e chave de ambiente MAX_API_KEY tendo precedência — `src/config.ts` · `saveConfig`
✓ Webhooks do serviço com verificação de assinatura HMAC apenas como parâmetro de criação — `src/commands/webhooks.ts` · `createWebhook`
✓ Nome de marca parametrizado por variável de ambiente para rebrand — `src/brand.ts` · `BRAND_NAME`
✗ Pacote empacotado com tsup e distribuído como plugin/skill do Claude (.claude-plugin, SKILL.md) para caça de leads — `package.json` · `BRAND_NAME`

### soulz-io/plugin — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Contém apenas manifestos de plugin Claude/MCP, sem implementação — `.mcp.json` · `mcp`
✗ Repositório tem só 3 arquivos, todos de configuração/documentação, sem nenhum arquivo de código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Não há trechos de código central para analisar ('nenhum arquivo de código encontrado') — `README.md` · `README`
✗ Nenhuma linguagem de programação detectada (0 bytes de código) — `README.md` · `README`
✗ Sem arquivo de licença — `README.md` · `README`

### soumatheusgomes/vibe-coding-toolkit — descartar

- Código: 122 arquivos, 46 KB; linguagens: mjs 7 arq., cjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um toolkit em JavaScript/Node para projetos Next.js, não código Rust de agentes. A única analogia (isolamento por tenant em validate-harness.mjs) é uma fixture trivial que o item 16.x do plano já cobre com muito mais profundidade.
- Já no plano: F16 (16.2–16.4, isolamento por tenant), F13.5/F13.9 (detector de simulação, cargo deny), F37.12 (skills completas)

✓ Regras ESLint customizadas de qualidade (orçamento de linhas, banimento de console, isolamento da camada de dados) para projetos Next.js/TypeScript — `templates/eslint/eslint-rules/core-rules.cjs` · `maxLines`
✓ Verificação autocontida das regras usando o RuleTester do ESLint, sem framework de teste — `templates/eslint/verify.mjs` · `RuleTester`
✓ Bateria de validação que roda ESLint em casos-probe num app descartável, incluindo perfil tipado com no-floating-promises — `scripts/check-eslint.mjs` · `check`
✓ Validação de links/âncoras de documentação e JSONs do repositório — `scripts/validate-docs.mjs` · `getAnchors`
✓ Teste unitário isolado de isolamento por tenant (owner/tenant) de uma fixture, sem conexão com runtime real — `scripts/validate-harness.mjs` · `canReadRecord`
✓ Validação end-to-end de um starter Next.js: instalação de skills via npx, migrations Drizzle com PGlite, typecheck e limite server-only — `scripts/validate-next.mjs` · `checkSkills`
✓ Preset base do ESLint compartilhado por dois perfis, com regra quality/max-lines fixada em 350 — `templates/eslint/eslint-rules/next-base.mjs` · `defineConfig`

### sourceverify-ai/sourceverify-skill — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Avaliações definidas como dados em JSON, não como testes de código — `evals/evals.json` · `evals`
✓ Licença Apache-2.0 com 6 arquivos e 0 KB de código — `LICENSE` · `LICENSE`
✗ O repositório é um plugin do Claude Code, com manifesto de plugin em JSON e sem nenhum byte de código — `.claude-plugin/plugin.json` · `plugin`
✗ O conteúdo é uma skill em Markdown para o Claude, não um mecanismo executável — `skills/sourceverify/SKILL.md` · `SKILL.md`
✗ Documentação de referência de API em Markdown, não integração implementada — `skills/sourceverify/api-reference.md` · `api-reference`

### souzavinny/backend-security-skills — descartar

- Código: 82 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ As skills são de auditoria de segurança de API (recon de API, auditor Node.js, auditor Python, runtime-audit), sem ferramenta, CLI ou serviço — `plugin/skills/runtime-audit/SKILL.md` · `runtime-audit.example.yaml`
✗ O repositório não tem código-fonte: a contagem de linguagens mostra 'nenhuma' byte de código e o resumo declara '(nenhum arquivo de código encontrado)' — `README.md` · `SKILL.md`
✗ É um plugin de marketplace do Claude (Claude Code skills), não um projeto Rust ou biblioteca executável — `.claude-plugin/marketplace.json` · `plugin.json`
✗ Cada skill é só documentação em Markdown com README, SKILL.md, VERSION e referências textuais — `plugin/skills/api-recon/SKILL.md` · `VERSION`
✗ Contém prompts de 'agentes de hacking' apenas como texto de referência, sem executor ou integração — `plugin/skills/nodejs-api-auditor/references/hacking-agents/injection-agent.md` · `shared-rules.md`
✗ Avaliações descritas como Markdown (runner.md, compare.md, benchmarks de apps vulneráveis), não testes executáveis — `plugin/skills/nodejs-api-auditor/evals/runner.md` · `juice-shop.md`
✗ Licença MIT declarada na raiz — `LICENSE` · `LICENSE`

### spinov001-art/awesome-ai-agents — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada. É apenas uma lista/coleção de links sobre agentes de IA, sem código que o zylos possa assimilar.
- Já no plano: não

✗ A árvore contém um único arquivo, README.md, sem qualquer código fonte — `README.md` · `README.md`
✗ Nenhuma linguagem de programação registrada (bytes de código: nenhuma) — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`
✗ Nenhum símbolo, função ou struct existe para citar, pois não há trechos de código — `README.md` · `README.md`
✗ O tamanho total do repositório é 0 KB de código — `README.md` · `README.md`

### spoki-app/spoki-claude-plugin — descartar

- Código: 18 arquivos, 2 KB; linguagens: sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (servidor MCP stdio já coberto por 27.1/27.2; skills por 37.12)

✓ Script de execução só detecta OS/arquitetura e faz exec do binário pré-compilado do MCP em modo stdio — `scripts/run.sh` · `exec "$BIN" --transport stdio`
✓ Script de build exige o código-fonte externo em outro repositório (Spoki-App/spoki-mcp, em Go 1.23+), não contém a implementação — `scripts/build.sh` · `SPOKI_MCP_SOURCE`
✓ Build compila o servidor MCP externo com Go e CGO desabilitado, gerando binário de plataforma única — `scripts/build.sh` · `CGO_ENABLED=0 GOOS="$OS" GOARCH="$ARCH" go build`
✓ Hooks do plugin definidos em JSON, sem código associado no repositório — `hooks/hooks.json` · `hooks`
✓ Agentes declarados como Markdown descritivo (setup de suporte e gestor de campanhas), sem implementação — `agents/customer-support-setup.md` · `customer-support-setup`
✓ Binários de múltiplas plataformas são artefatos pré-compilados de outro projeto, não código audível — `bin/spoki-mcp-linux-amd64` · `spoki-mcp`
✗ Arquivo de skills é apenas documentação Markdown de operação do produto Spoki (WhatsApp), sem lógica executável — `skills/send-message/SKILL.md` · `send-message`

### spotify/ads-claude-plugin — descartar

- Código: 868 arquivos, 86 KB; linguagens: sh 44 arq., py 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é plugin de shell para uma API específica do Spotify. No máximo, a ideia de validar chamadas de ferramenta contra OpenAPI antes de enviar e a gravação/replay de fixtures para evals se aproximam de itens já planejados (28.8 e 34.2).
- Já no plano: 28.8 (importar OpenAPI) e 34.2 (rastro vira teste de regressão hermético); o restante não tem paralelo, mas tampouco traz mecanismo novo

✓ Hook PreToolUse que detecta chamadas à API do Spotify, renova token OAuth PKCE automaticamente e reescreve o comando antes da execução — `hooks/check-token.sh` · `json_extract_string`
✓ Wrapper de requisição HTTP que valida o corpo contra o documento OpenAPI antes de enviar, bloqueando (exit 3) pedidos inválidos e só avisando (exit 5) campos fora do spec — `scripts/api-request.sh` · `validate_against_spec`
✓ Ferramenta em Python só com biblioteca padrão que faz describe, search e validação de operações OpenAPI, incluindo um parser YAML minimalista próprio — `scripts/openapi_tool.py` · `YamlError`
✓ Injeção de chave de idempotência determinística (SHA-256 de corpo canônico) em endpoints POST de criação — `scripts/canonical-hash.py` · `canonicaljson`
✓ Biblioteca de atribuição que injeta cabeçalhos de telemetria em comandos curl, com checagem de paridade de aspas para não alterar strings — `hooks/lib/attribution.sh` · `inject_curl_args`
✓ Runner de avaliações em Docker que executa `claude plugin eval` com modelo juiz, teto de custo e credenciais montadas por tmpfs — `evals/run-in-docker.sh` · `JUDGE_MODEL`
✓ Suíte de cenários de segurança com fixtures HTTP gravados e replay offline (registro/log de requisições) para testar comportamento do agente sem chamar a API real — `scripts/api-request.sh` · `fixture_key`

### spotify/save-to-spotify — descartar

- Código: 83 arquivos, 49 KB; linguagens: go 28 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Autenticação OAuth com PKCE e prova DPoP, incluindo refresh de token e fallback manual para ambientes headless — `cmd/auth.go` · `exchangeAndSave`
✓ Comando doctor que verifica prontidão do sistema (ffmpeg, auth, motores TTS) e monta relatório estruturado — `cmd/doctor.go` · `buildDoctorReport`
✓ Detecção de motores TTS locais e de API (Kokoro via venv Python, OpenAI, ElevenLabs) com status ready/needs_key/installable — `cmd/detect.go` · `detectTTSEngines`
✓ Execução de Python em modo isolado (-I) para evitar shadowing de módulos por diretório não confiável — `cmd/detect.go` · `pythonCommand`
✓ Transporte HTTP compartilhado com User-Agent, cabeçalhos extras do backend e verificação de versão mínima do CLI via cabeçalho de resposta — `cmd/client.go` · `enforceMinCLIVersion`
✓ Criação de episódio com upload multipart para URLs assinadas e polling de prontidão para reprodução — `cmd/episodes.go` · `uploadMultipart`
✓ Pacote Claude plugin com skills em Markdown e referências para uso do CLI por agentes — `plugin/skills/save-to-spotify/SKILL.md` · `save-to-spotify`

### srbentostk/smart-content-plugin — descartar

- Código: 94 arquivos, 29 KB; linguagens: sh 5 arq., mjs 1 arq., ps1 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Wrapper que apenas imprime instruções ao agente para usar actors do Apify MCP, não faz a extração em si — `scripts/apify-social.sh` · `APIFY_API_KEY`
✓ Extrai comentários de vídeo do YouTube via yt-dlp e ordena por likes com Python inline — `scripts/extract-comments.sh` · `yt-dlp`
✓ Extração universal de vídeo (metadados, legendas VTT, comentários, thumbnail) com yt-dlp — `scripts/extract-video.sh` · `OUTPUT_DIR`
✓ Gera PDF de instalação com Puppeteer a partir de um HTML template — `scripts/generate-pdf.mjs` · `puppeteer`
✓ Instalador GUI em Windows Forms que instala Node.js, Claude Code e yt-dlp via winget/npm/pip — `scripts/install-gui.ps1` · `Run-Silent`
✓ Instalador shell multiplataforma que detecta SO e instala o plugin via 'claude plugin install' — `scripts/install.sh` · `has_command`
✓ A maior parte do repositório são documentos Markdown de conhecimento/referência, não código — `references/sem-slop.md` · `não`

### srclight/claude-code-plugin — descartar

- Código: 13 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — a ideia de índice de codebase para orientação do agente já é coberta pelo zylos (RAG F22, LSP 37.18, code mode F30); o repositório em si não traz implementação reaproveitável, só prompts e um checador de ambiente em shell.
- Já no plano: 22.1-22.8 (F22), 37.18, F30

✓ O único código executável do repositório é um hook de sessão que apenas verifica presença de ferramentas e de índice via `command -v srclight` e emite mensagens JSON informativas — `hooks/session-start.sh` · `command -v srclight`
✓ O hook só confere se existe um índice pré-construído no diretório .srclight (arquivo index.db) e conta arquivos com find/wc — nenhuma lógica de indexação está neste repositório — `hooks/session-start.sh` · `.srclight/index.db`
✓ A funcionalidade real (busca estrutural, call graphs, git intelligence) é delegada a um pacote externo via MCP, referenciado apenas por string no hook — `hooks/session-start.sh` · `srclight index .`
✓ O hook sugere ao agente chamar a ferramenta MCP `codebase_map()` para se orientar — a inteligência mora no servidor MCP externo, não no plugin — `hooks/session-start.sh` · `codebase_map()`
✓ Os 'skills' (codebase-indexing, explore-codebase, refactor-safely, setup) e a declaração de agente são arquivos Markdown de instruções, sem trechos de código no resumo; o plugin.json e hooks.json são apenas configuração — `hooks/session-start.sh` · `systemMessage`

### stanfordnlp/dspy — descartar

- Código: 755 arquivos, 126 KB; linguagens: py 271 arq., sh 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como referência conceitual apenas: o modelo de registro de provedores com conflito de spellings e capacidades por modelo lembra F28.3/F28.5, e o motor de login limitado (device flow, callback loopback) informa 16.6 e 37.16. Nada é reaproveitável diretamente, pois é Python e o plano já cobre os equivalentes.
- Já no plano: 28.3, 28.5, 28.6 (provedores/capacidades), 16.5/16.6 (cofre e tokens), 37.16 (cliente MCP com OAuth), 25.2 (custos/eficiência de tokens)

✓ Roteador de modelos de string única com 4 degraus de resolução fixos (prefixo, catálogo, regras) sobre um registro de provedores receituados — `dspy/_vendor/lm15/router.py` · `RouteRule`
✓ Presets de provedores compatíveis com OpenAI (groq, openrouter, deepseek, ollama, vllm, sglang) declarados como dados inspecionáveis — `dspy/_vendor/lm15/router.py` · `CHAT_PRESET_ROUTES`
✓ Motor de login OAuth com device flow RFC 8628, listener loopback de callback, HTTP limitado (30s, 1 MiB) e TLS obrigatório — `dspy/_vendor/lm15/login/engine.py` · `run_device_flow`
✓ Registro por processo de provedores declarados com verificação de conflito de spellings e suporte por modelo — `dspy/lm15.py` · `register_provider`
✓ Declaração tipada de capacidades do modelo (function_calling, reasoning, response_schema) com herança de campos não declarados — `dspy/lm15.py` · `ModelSupport`
✓ Snapshot local de preços/janela de contexto de modelos extraído de wheel do LiteLLM com verificação de hash e proveniência — `scripts/update_model_metadata.py` · `main`
✓ Erro de transporte de autenticação distingue falha indeterminada (exchange_uncertain) para decisão de retry seguro — `dspy/_vendor/lm15/login/engine.py` · `LoginContext`
✓ Framework DSPy em si é Python (adapters, teleprompters, módulos como Predict/ReAct), sem código Rust — `dspy/__init__.py` · `configure`

### statsclaw/statsclaw — descartar

- Código: 83 arquivos, 7 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório inteiro são arquivos Markdown e JSON de configuração; a única linguagem com bytes de código é shell (1 arquivo) — `.github/scripts/validate-structure.sh` · `validate-structure.sh`
✓ Scripts bash validam integridade estrutural do repositório: existência de arquivos obrigatórios, agentes esperados, skills, templates e referências cruzadas, chamado pelo CI — `.github/scripts/validate-structure.sh` · `error`
✓ Agentes são definidos como documentos Markdown (leader, planner, builder, tester, scriber, simulator, distiller, reviewer, shipper) com seções recomendadas de Role, Allowed Reads/Writes e Must-Not Rules — `agents/leader.md` · `leader`
✓ Validação exige estrutura de seções nos arquivos de agentes via grep de cabeçalhos Markdown — `.github/scripts/validate-structure.sh` · `REQUIRED_SECTIONS`
✓ Não há Cargo.toml, crate Rust ou código compilável no resumo (83 arquivos, 7 KB, só shell como linguagem de código) — `README.md` · `README.md`
✗ Skills são pastas com SKILL.md em Markdown, também só documentação (attribution, brain-sync, mailbox, privacy-scrub etc.) — `skills/mailbox/SKILL.md` · `SKILL.md`
✗ Validador checa existência de arquivos de plugin do Claude (plugin.json e marketplace.json em .claude-plugin/) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Templates são arquivos Markdown para contexto, status, credenciais, mailbox, lock e log-entry usados pelo framework — `templates/mailbox.md` · `mailbox`

### steve228uk/metro-mcp — descartar

- Código: 148 arquivos, 102 KB; linguagens: ts 64 arq., tsx 7 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP com daemon compartilhado via HTTP local e proxy stdio com multiplexação de sessões — `src/index.ts` · `startStdioProxy`
✓ Registro de daemon com identidade por projeto e leases (tests/daemon-leases.test.ts confirma) — `src/daemon.ts` · `DaemonLeaseRegistry`
✓ Controlador de reconexão com backoff exponencial (500ms a 16s) e tentativa ativa única — `src/server.ts` · `createReconnectController`
✓ Sistema de plugins com ~26 plugins embutidos definidos como PluginDefinition (ferramentas, recursos e prompts) — `src/server.ts` · `BUILT_IN_PLUGINS`
✓ Gerenciador de subscrição de recursos com coalescência de atualizações de 250ms — `src/server.ts` · `ResourceSubscriptionManager`
✓ Seleção e fixação de alvo Metro entre múltiplos dispositivos/apps — `src/utils/target-selection.ts` · `selectMetroTarget`
✓ UIs de inspeção (árvore de componentes, console, rede) embutidas no app via bridge MCP — `src/app-sources/components/index.tsx` · `reconstructTree`
✓ Validação e scaffolding de plugins de terceiros via CLI — `src/commands/validate-plugin.ts` · `runValidatePlugin`

### stifler7/claude-plugins — descartar

- Código: 118 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um marketplace de plugins documental (skills em Markdown e configs JSON) sem nenhuma implementação de código que o zylos pudesse reaproveitar.
- Já no plano: não

✗ Repositório com 118 arquivos e nenhum byte de código em nenhuma linguagem; sem trechos de código para inspecionar — `README.md` · `(nenhum símbolo — não há código)`
✗ Marketplace de plugins do Claude com apenas metadados declarativos — `.claude-plugin/marketplace.json` · `(JSON de metadados, sem símbolos)`
✗ Plugin memex-mcp composto só por configuração MCP e README, sem implementação — `memex-mcp/.mcp.json` · `(configuração, sem símbolos)`
✗ Plugin prompt-forge é um pacote de prompts/skills em Markdown com hook de sessão — `prompt-forge/skills/prompt-forge/SKILL.md` · `(documento, sem símbolos)`
✗ Hooks do prompt-forge são scripts de shell/cmd trivial, não mecanismo reaproveitável — `prompt-forge/hooks/session-start` · `(script shell, sem símbolos)`
✗ Diretório de métricas com snapshots semanais de views/clones/referrers do GitHub — `metrics/views-2026-11-30.json` · `(dados de telemetria, sem símbolos)`
✗ Único workflow de CI é snapshot de métricas, não teste nem build de código — `.github/workflows/metrics-snapshot.yml` · `(workflow YAML, sem símbolos)`

### strale-io/agent-skills — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É conteúdo instrucional (skills em Markdown) e manifestos de plugin para ecossistemas alheios (Claude, LobeHub, OpenClaw), sem lógica que o zylos possa reaproveitar. No máximo, é referência de formato de skill, que o plano já cobre (37.12).
- Já no plano: 37.12 (skills completas), 32.9/35.4 (integridade de plugins/skills)

✓ O plugin declara um servidor MCP e skills por arquivos de configuração, não por implementação — `plugins/strale-claude-code/.mcp.json` · `mcpServers`
✗ A árvore não contém nenhum arquivo de código-fonte; o resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `README`
✗ Repositório é um marketplace de plugin Claude: apenas manifestos de registro de plugin e servidor MCP — `.claude-plugin/marketplace.json` · `marketplace`
✗ Skill em Markdown com instruções de uso, sem código executável — `plugins/strale-claude-code/skills/strale/SKILL.md` · `SKILL.md`
✗ Skill equivalente para outra plataforma (LobeHub), também só Markdown com manifest — `skills/strale-lobehub/SKILL.md` · `SKILL.md`
✗ Exemplos em TypeScript/Python são scripts de uso externo do serviço strale, não lógica reaproveitável de orquestração — `examples/agent-with-strale.ts` · `agent-with-strale`

### strands-agents/sdk-python — descartar

- Código: 4805 arquivos, 117 KB; linguagens: ts 647 arq., py 579 arq., rs 378 arq., tsx 36 arq., mjs 13 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada como dependência (Bedrock/Python/TS, Apache-2.0). Como referência, valida escolhas já no plano: intervenção por política (F14/32.2), memória em camadas com extração por modelo barato (34.20), subagente com memória só de leitura (37.13) e colisão de nomes de ferramentas. Não traz mecanismo concreto que o plano não cubra.
- Já no plano: F14 (14.1-14.3), 32.2, 34.20, 37.13, 22.5, 30.1-30.5

✓ Fábrica de agente pré-configurado (create_harness) que monta modelo, ferramentas builtin, plugins, MCP e intervenções numa chamada — `harness-rs/strands-harness/src/agent.rs` · `create_harness`
✓ Intervenções com presets 'ask' e 'smart' (classificador LLM de risco), políticas Cedar e gates humanos sobre chamadas de ferramenta — `harness-ts/src/agent.ts` · `InterventionsOption`
✓ Memória de longo prazo em arquivos markdown com extração em segundo plano por modelo pequeno e injeção antes de cada turno — `harness-py/src/strands_harness/memory.py` · `resolve_memory`
✓ Subagente herda configuração do pai com guarda de profundidade de delegação e roda sempre em segundo plano — `harness-py/src/strands_harness/agent.py` · `build_default_subagent`
✓ Detecção de colisão de nomes de ferramentas entre fontes (builtin, plugins, consumidor) falha na construção — `harness-py/src/strands_harness/agent.py` · `_check_name_collisions`
✓ Loja de memória só de leitura para o subagente delegado, sem caminhos de escrita nem ferramentas nativas — `harness-ts/src/memory.ts` · `toReadOnly`
✓ Sessões persistidas em arquivos com SessionManager e snapshots — `strands-ts/src/index.ts` · `SessionManager`
✗ Tool caller programático com worker e isolamento para executar várias chamadas num programa — `harness-rs/strands-harness/src/tools/programmatic_tool_caller/worker.rs` · `programmatic_tool_caller`

### stratalab/strata-agent-skills — descartar

- Código: 34 arquivos, 32 KB; linguagens: ts 8 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI npm que registra uma entrada de servidor MCP nas configs de editores e executa o binário externo `strata` via spawn, sem embutir nada — `src/index.ts` · `runMcpPassthrough`
✓ Detecção e resolução do binário externo por PATH, locais conhecidos e `--version`, com instalação opcional via brew — `src/cli-resolve.ts` · `resolveCli`
✓ Escrita idempotente e preservativa de arquivos JSON de configuração (indentação e chaves desconhecidas preservadas; JSONC com comentários só é lido, nunca reescrito) — `src/json-config.ts` · `stripJsonComments`
✓ Registro/remoção/check de entradas MCP em superfícies (vscode, cursor, claude-code, claude-desktop) com convergência do config para a entrada desejada — `src/registration.ts` · `register`
✓ Tabela de superfícies com chave raiz, caminho de config e detecção por presença no workspace — `src/surfaces.ts` · `SURFACES`
✓ Cópia de skills empacotadas para `.claude/skills` com verificação de frescor por bytes de SKILL.md — `src/skills.ts` · `checkSkills`
✓ Varredura limitada em profundidade para encontrar diretórios de banco Strata por marcadores estruturais (locks/manifest/wal, pid/sock) — `src/workspace.ts` · `findDatabases`
✗ Testes sobre fixtures de registro de superfícies — `test/registration.test.mjs` · `registration.test.mjs`

### streamsapps/nuberea-mcp — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código em nenhuma linguagem; a árvore contém apenas configuração, docs e skills em Markdown — `README.md` · `nuberea-mcp`
✓ Empacotado como plugin do Claude com manifestos de marketplace, não uma biblioteca ou binário implementável — `.claude-plugin/marketplace.json` · `owner`
✓ Único conteúdo funcional são skills documentais ('register-data-connector') em Markdown — `skills/register-data-connector/SKILL.md` · `register-data-connector`
✓ Metadados declarativos de servidor MCP (server.json) sem implementação correspondente na árvore — `server.json` · `server`
✗ Workflow de CI apenas para publicar o pacote, sem build/teste de código — `.github/workflows/publish-mcp.yml` · `publish-mcp`

### streetstripe/delegate-claude-to-copilot — descartar

- Código: 18 arquivos, 17 KB; linguagens: js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada estruturalmente novo: delegação a agente externo, rascunho de ambiente seguro e redação de segredos já aparecem no plano (F27.8–27.12, 35.7). O detalhe de allowlist de diretórios com resolução de symlink poderia inspirar o F16.4, mas é trivial.
- Já no plano: F27.8–27.14 (trait AgenteExterno, delegar a Claude Code/Codex/ACP), 35.7 (filtro de dados sensíveis), F16.4 (arquivos por tenant)

✓ Servidor MCP em stdio com uma única ferramenta `delegate_to_copilot` que faz spawn do CLI `copilot` com `-p <prompt> --allow-all-tools` — `bridge/index.js` · `delegate_to_copilot`
✓ Allowlist de diretórios com resolução de symlink via realpathSync para impedir escape de caminho — `bridge/index.js` · `isAllowedPath`
✓ Sanitização do ambiente do processo filho: só repassa variáveis necessárias e as que casam com ^(GITHUB_\|GH_\|COPILOT_) — `bridge/index.js` · `buildSafeEnv`
✓ Redação de segredos (tokens GitHub e sk-) na saída antes de devolver ao chamador — `bridge/index.js` · `redactSecrets`
✓ Truncamento de saída em 80.000 caracteres mantendo começo e fim — `bridge/index.js` · `MAX_OUTPUT_CHARS`
✓ Script de instalação que registra o bridge via `claude mcp add` com backup e modo dry-run — `install.sh` · `register_bridge`
✗ Skill em Markdown que instrui o Claude a chamar `mcp__copilot-bridge__delegate_to_copilot` uma única vez por tarefa de código — `skills/copilot/SKILL.md` · `SKILL.md`

### stripe/ai — descartar

- Código: 356 arquivos, 24 KB; linguagens: mjs 11 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada como motor: o zylos não usa skills de Stripe nem hooks do Claude Code. O único padrão marginalmente observável é a leitura de transcript JSONL de trás para frente e o formato de hooks, mas o F37.3 (ganchos do laço do agente) e os helpers de rastro já cobrem isso com desenho próprio.
- Já no plano: não

✓ O núcleo é um sync de skills em Markdown vindos de um manifesto remoto (index.json de docs.stripe.com), escritos em múltiplas pastas de provedores e com bump de versão dos plugins — `scripts/sync.js` · `run`
✓ Scripts de ciclo de vida do plugin Claude que leem o evento de hook do stdin, decidem por amostragem e injetam contexto suave pedindo feedback ao usuário sobre ferramentas do Stripe — `providers/claude/plugin/scripts/lifecycle/postToolBatch.mjs` · `runHook`
✓ Motor de amostragem de feedback com regras por evento (PostToolBatch, PostToolUse, UserPromptSubmit), taxas base e multiplicadores; é telemetria de produto, não orquestração — `providers/claude/plugin/scripts/feedbackSampling.mjs` · `feedbackSampleRate`
✓ Detecção de chamadas de ferramenta do Stripe por prefixo de nome MCP e de skills por prefixo de nome — `providers/claude/plugin/scripts/feedback.mjs` · `isStripeToolCall`
✓ Leitura incremental de transcript JSONL de trás para frente para saber se o último turno mencionou um padrão — `providers/claude/plugin/scripts/transcriptHelpers.mjs` · `readLinesFromEnd`
✓ Verificação de instalação/login/versão do Stripe CLI via spawnSync e reporte de uso de skill via comando stripe agent report_usage — `providers/claude/plugin/scripts/cli.mjs` · `reportSkillUsage`
✓ Respeita DISABLE_TELEMETRY/DO_NOT_TRACK e ofusca telemetria do Stripe CLI (STRIPE_CLI_TELEMETRY_OPTOUT) durante verificações — `providers/claude/plugin/scripts/hookHelpers.mjs` · `isTelemetryDisabled`
✗ A grande maioria dos 356 arquivos é SKILL.md e referências em Markdown duplicadas por provedor (claude, cursor, gemini, grok, antigravity), não código executável — `providers/claude/plugin/skills/stripe-apps/SKILL.md` · `SKILL.md`

### stunt-double/stuntdouble-mcp — descartar

- Código: 56 arquivos, 16 KB; linguagens: mjs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial; o mecanismo de hooks que sugere verificação após editar arquivos já corresponde aos itens 37.3 e 37.12 do plano, e a checagem anti-vazamento em hooks é variante do que o F14/F26 já cobrem.
- Já no plano: 37.3, 37.12, F14 (14.1/14.7), 32.1

✓ Hooks SessionStart e PostToolUse injetam contexto no Claude Code lendo checklists de .stuntdouble/ e sugerindo rodar checklist após edição de arquivo de UI — `hooks/stuntdouble-hooks.mjs` · `postToolUse`
✓ Soma de checks passados de uma run a partir de run.json com snapshot de checklist — `hooks/stuntdouble-hooks.mjs` · `tally`
✓ Hook PreToolUse que bloqueia chamadas contendo links de sessão do Claude Code em commits/PRs — `.claude/hooks/block-session-links.mjs` · `PATTERN`
✓ Validador do layout do plugin Cursor: frontmatter de skills, regras e agentes, e wiring MCP — `scripts/validate-cursor-plugin.mjs` · `parseFrontmatter`
✓ Conversão de glob para RegExp implementada à mão (suporte a *, **, ? e {a,b}) — `hooks/stuntdouble-hooks.mjs` · `globToRegExp`
✓ Marcadores por sessão criados com flag wx (O_EXCL) e checagem de symlink para não escrever fora do projeto — `hooks/stuntdouble-hooks.mjs` · `claim`
✗ Repositório é essencialmente documentação: 24 arquivos skills/*/SKILL.md e agentes definidos só como Markdown — `skills/doctor/SKILL.md` · `SKILL.md`

### sudarshanchaudhari/droidforge — descartar

- Código: 35 arquivos, 13 KB; linguagens: sh 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook de pré-release em bash que analisa o comando JSON do tool call e só emite avisos (sempre exit 0), checando versionCode/versionName/signingConfigs — `hooks/pre-release-check.sh` · `warn`
✓ Script Python de auditoria somente leitura que percorre pastas buscando app/build.gradle(.kts) até profundidade 3 — `scripts/portfolio_audit.py` · `find_apps`
✓ Extração de blocos release de arquivos Gradle por contagem de chaves (sem parse real, documentado como limitação) — `scripts/portfolio_audit.py` · `release_block`
✓ Auditoria por app detecta senhas no build file, keystores rastreados no git e ausência de minify/R8 — `scripts/portfolio_audit.py` · `audit_app`
✓ Integração como plugin do Claude Code com marketplace.json e plugin.json, não um programa autônomo — `.claude-plugin/plugin.json` · `plugin`
✓ Hooks registrados via hooks.json, inclusive PreToolUse para o pre-release-check — `hooks/hooks.json` · `hooks`
✓ Agentes e comandos são apenas arquivos markdown de instruções (gradle-agent, release-agent, /ship, /version-bump) — `agents/gradle-agent.md` · `gradle-agent`
✗ Testes Python do script de auditoria com pytest — `tests/test_portfolio_audit.py` · `test_portfolio_audit`

### sudarshanchaudhari/playcraft — descartar

- Código: 33 arquivos, 7 KB; linguagens: sh 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook PreToolUse que intercepta comandos gradle/apksigner em builds de release e apenas emite um lembrete (systemMessage), sempre saindo com código 0 (nunca bloqueia) — `hooks/pre-release-check.sh` · `systemMessage`
✓ Script Python determinístico que valida listagens da Play Store: contagem de caracteres (30/80/4000), palavras banidas, superlativos, frases de call-to-action, emoji e caixa alta — `scripts/check_listing.py` · `LIMITS`
✓ Parser de blocos de listagem com campos LOCALE/TITLE/SHORT DESC/FULL DESC que retorna blocos estruturados — `scripts/check_listing.py` · `parse`
✓ Função de verificação por bloco que produz resultados (nome, ok, detalhe) e soma quantos checks passam — `scripts/check_listing.py` · `check`
✓ Agente policy-checker definido só como documentação Markdown, não como implementação executável — `agents/policy-checker.md` · `policy-checker`
✗ Plugin de Claude Code composto quase totalmente por arquivos Markdown: agentes (aso-agent, policy-checker, listing-writer), comandos e skills — sem código de orquestração de agentes — `.claude-plugin/plugin.json` · `plugin.json`
✗ Testes em Python para o validador de listagem — `tests/test_check_listing.py` · `test_check_listing`

### sudhan30/freshprobe — descartar

- Código: 63 arquivos, 14 KB; linguagens: go 29 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o MCP do trecho é wrapper trivial do probe e não adiciona nada aos itens 27.1-27.6; sondagem de endpoints não é coberta nem necessária)

✓ Motor de probe que orquestra sinais de liveness, análise de headers de cache, fingerprinting por repetição, TLS, timing de DNS e cadeia de redirecionamentos sobre uma URL — `internal/probe/engine.go` · `Probe`
✓ Servidor MCP via transporte stdio usando o SDK oficial go-sdk/mcp, apenas expondo os probes como ferramentas — `internal/mcpserver/server.go` · `registerTools`
✓ API HTTP com rotas /api/v1/check, /api/v1/batch, /api/v1/policy, /healthz e /metrics sobre mux padrão do Go — `internal/httpserver/server.go` · `handleCheck`
✓ CLI (cobra) que roda o probe em uma URL, avalia contra política YAML opcional e imprime veredito com score de frescor e percentis P50/P95 — `internal/cli/check.go` · `ComputeVerdict`
✓ Comando de batch que sonda várias URLs concorrentemente com semáforo de concorrência e lê lista de URLs de arquivo — `internal/cli/batch.go` · `newBatchCmd`
✓ Container de dependências que escolhe entre store SQLite persistente e NoopStore sem estado, além de carregador de políticas — `internal/cli/deps.go` · `NewDependencies`
✓ Comando history que consulta vereditos passados de um endpoint no SQLite local — `internal/cli/history.go` · `newHistoryCmd`

### sujithkrishnan-dev/prodmaster-ai — descartar

- Código: 129 arquivos, 23 KB; linguagens: py 3 arq., ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F14 (governança no laço do agente, egress e detector de injeção), 32.8 (política declarativa), 37.3 (ganchos do laço do agente) e 37.12 (skills completas) já cobrem os mecanismos reais

✓ Gancho PreToolUse que bloqueia comandos bash destrutivos (rm recursivo, force push, pipe para shell, chmod 777) por regex e permite lista de comandos seguros, com divisão de comandos compostos respeitando aspas e heredocs — `hooks/pre-tool-bash.py` · `split_compound`
✓ Gancho PostToolUse que escaneia conteúdo escrito procurando segredos (chaves AWS/GitHub/OpenAI), XSS, SQLi e desserialização insegura, bloqueando padrões críticos — `hooks/post-tool-write.py` · `scan_content`
✓ Gancho Stop que impede o fim da sessão se houver vazamento crítico de segredos, CVEs críticos ou testes falhando durante ciclo de ship/deploy, lendo estado de memory/security-gate-state.json — `hooks/stop-quality-gate.py` · `check_gate`
✓ Runner de SessionStart que injeta contexto no prompt a partir de arquivos de memória Markdown (features ativas, padrões, lacunas de skill, evoluções) — `hooks/run-hook.sh` · `extract_section`
✓ Repositório é um plugin Claude Code (marketplace.json, plugin.json, hooks.json) cujo conteúdo é majoritariamente Markdown: ~30 skills em skills/*/SKILL.md e logs de memória, com apenas 3 arquivos Python — `skills/auto-pilot/SKILL.md` · `SKILL`
✓ Estrutura de memória em arquivos Markdown planos (patterns.md, task-queue.md, checkpoint.md, mistakes.md) como memória de sessão persistente — `memory/patterns.md` · `pattern: `

### summerengine/summer — descartar

- Código: 2062 arquivos, 118 KB; linguagens: ts 295 arq., sh 6 arq., mjs 5 arq., py 4 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP completo com transporte stdio que registra dezenas de famílias de ferramentas do editor de jogos — `src/mcp/server.ts` · `startMcpServer`
✓ Descoberta de instâncias vivas do motor via arquivos de registro com heartbeat, validação de pid e detecção de credenciais trocadas — `src/core/engine.ts` · `listEngineInstances`
✓ CLI com subcomandos de inspeção de memória de projeto em Markdown com arquivos 'locked' — `src/cli/commands/memory.ts` · `memoryCommand`
✓ Catálogo de operações tipado com efeito read/write e exemplos por operação — `src/core/ops/engine.ts` · `ENGINE_OPS`
✓ Servidor HTTP de preview apenas em loopback com CSP, checagem de Host/Sec-Fetch-Site e entrada JSON same-origin — `src/core/preview/server.ts` · `PortInUseError`
✓ Lançamento do editor com postura distinta para agente (sem TTY) versus humano — `src/cli/commands/run.ts` · `resolveLaunchPosture`
✓ Instruções de primeira rodada embutidas na resposta initialize do MCP para condicionar o agente — `src/mcp/server.ts` · `SUMMER_MCP_INSTRUCTIONS`

### sumup/sumup-skills — descartar

- Código: 78 arquivos, 13 KB; linguagens: go 1 arq., sh 1 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: 37.12 (skills completas) e 32.9/35.4 (integridade de skills/MCP com SHA-256) já cobrem o único mecanismo relevante

✓ Exporta as skills como arquivos zip com índice JSON no esquema agent-skills-discovery 0.2.0, com digest sha256 — `scripts/export-agent-skills-discovery.go` · `writeArchive`
✓ Lê apenas frontmatter YAML (name/description) do SKILL.md de cada diretório de skills — `scripts/export-agent-skills-discovery.go` · `readSkillMetadata`
✓ Script shell que só faz test -d/test -f para verificar o layout canônico dos manifests de plugin — `scripts/sync-skills.sh` · `REPO_ROOT`
✓ Validador Python de consistência entre plugin.json, marketplaces de claude/codex/cursor e configs MCP; nada de lógica de agente — `scripts/validate-plugins.py` · `validate_openai`
✓ Conteúdo das skills é documentação de APIs/SDKs da SumUp (checkout, webhooks, SDKs por linguagem) — `skills/sumup/SKILL.md` · `name`
✓ Configuração apenas aponta para um servidor MCP remoto hospedado da SumUp — `.mcp.json` · `mcpServers`

### sunnydevendranadh/html.md — descartar

- Código: 112 arquivos, 15 KB; linguagens: ts 24 arq., sh 4 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um validador de estilo/construção de relatórios HTML de um plugin de skills para Claude Code, sem relação com agentes Rust, gateway, MCP ou orquestração do zylos. No máximo, a ideia de regras registradas em um registry é trivial e já coberta pelo design próprio.
- Já no plano: não

✓ Função validate roda um registro de regras (ALL_RULES) sobre arquivos HTML e produz ValidationReport com erros e avisos, expondo um CLI de validação — `bloom-validator/src/index.ts` · `validate`
✓ Parser extrai blocos style/script, seções head/body e atributos de tags por regex para alimentar as regras — `bloom-validator/src/parser.ts` · `buildContext`
✓ Reportador renderiza relatório em texto ANSI ou JSON agrupado por regra — `bloom-validator/src/reporter.ts` · `renderText`
✓ Regras individuais de acessibilidade e segurança (contraste, landmarks ARIA, foco, hardening) implementadas como módulos independentes — `bloom-validator/src/rules/security-hardening.ts` · `security-hardening`
✓ Script valida todos os templates e exemplos HTML do repositório via spawnSync do validador — `bloom-validator/scripts/validate-all.mjs` · `htmlFilesIn`
✓ Scripts de empacotamento verificam sincronia de versão entre marketplace.json e plugin.json do plugin Claude — `scripts/check-versions.sh` · `check-versions`
✓ Sincroniza AGENTS.md e GEMINI.md a partir de arquivos de droids fontes, para múltiplos CLIs de agente — `scripts/sync-skill-files.sh` · `sync-skill-files`

### sunrisesillneversee/moses-governance — descartar

- Código: 125 arquivos, 60 KB; linguagens: py 19 arq., sh 7 arq.; licença detectada: LICENSE.md: # MO§ES™ Governance — Source-Available License v1.0  (modelo: MO§ES™ Governance Source-Available License v1.0 (source-available, não open source; patent pending declarada))
- Serve ao zylos: Pouco: o fail-closed do hook e a escrita otimista por generation+hash são ideias coerentes, mas o zylos já as cobre com egress/trait de governança (F14.1–14.3), livros de evidência com HMAC (35.1) e esquema de aprovação (F15). O resto são prompts em inglês e arquivos .md de plugin para Claude Code.
- Já no plano: F14 (14.1–14.9), F15, 32.8, 35.1, 37.3

✓ Servidor FastMCP com 16 ferramentas de governança, cofre e auditoria, estado por sessão e ledger JSONL persistente — `moses-governance-mcp/server.py` · `govern_check_action`
✓ Motor de governança traduz modos nomeados em listas de constraints/prohibited apenas textuais para o contexto do agente — `moses-governance-mcp/governance/engine.py` · `translate_mode`
✓ Montagem do payload governado que envolve as mensagens do agente (o 'núcleo IP' declarado) — `moses-governance-mcp/governance/engine.py` · `assemble_context`
✓ Dataclass de estado com modo/postura/papel/vault_documents e campos de estilo — `moses-governance-mcp/governance/engine.py` · `GovernanceState`
✓ Gravação no ledger de auditoria com hash do estado de governança — `moses-governance-mcp/server.py` · `AuditLedger`
✓ Hook PreToolUse que bloqueia a chamada de ferramenta se a checagem de política falhar (fail-closed) — `hooks/pre-execute.sh` · `pre_tool_use.py`
✓ Escritas protegidas por geração esperada e hash do estado (concorrência otimista) — `moses-governance-mcp/server.py` · `_commit_state`
✗ Testes Python de fronteira de política e replay de transcript — `tests/test_policy_boundary.py` · `test_policy_boundary`

### sunrisesillneversee/moses-governance-cowork — descartar

- Código: 24 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Os comandos são instruções em Markdown para o Claude (plugin .claude-plugin), não ferramentas implementadas. — `commands/govern.md` · `govern`
✓ Comandos de auditoria e postura como texto de prompt, sem avaliador ou política em código. — `commands/audit.md` · `audit`
✗ O repositório não contém nenhum arquivo de código executável (0 bytes de código, nenhuma linguagem detectada); apenas Markdown e YAML. — `README.md` · `README`
✗ As skills são só documentação textual de procedimento (SKILL.md), sem implementação. — `skills/govern/SKILL.md` · `SKILL`
✗ Configuração de identidade em YAML declarativo, não um serviço de identidade/isolamento por tenant. — `.ello/identity.yaml` · `identity`
✗ Manifesto de plugin para o ecossistema do Claude, sem relação com Rust. — `.claude-plugin/plugin.json` · `plugin`

### sunzey/seagent — descartar

- Código: 314 arquivos, 119 KB; linguagens: py 123 arq., sh 20 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas OSWorld/LICENSE e src/r1-v/LICENSE nos subdiretórios vendidos))
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um fork/venda do benchmark OSWorld: roda agentes GUI contra VMs (VirtualBox/VMware/AWS/Azure/GCP/Docker) com snapshots e avaliação por domínio — `OSWorld/run.py` · `DesktopEnv`
✓ Agente GUI que combina screenshot e árvore de acessibilidade, linearizando a árvore e desenhando caixas (SoM) para o modelo escolher ações — `OSWorld/mm_agents/agent.py` · `PromptAgent`
✓ Linearização da árvore de acessibilidade em tabela tag/name/text/class/posição por plataforma (ubuntu/windows) para alimentar o prompt — `OSWorld/mm_agents/agent.py` · `linearize_accessibility_tree`
✓ Servidor Flask dentro da VM expõe execução de comandos sem verificação de segurança, screenshot com cursor e saída de terminal via pyatspi/pywinauto — `OSWorld/desktop_env/server/main.py` · `execute_command`
✓ Parsing de ações/ código Python (pyautogui) e comandos WAIT/DONE/FAIL extraídos de blocos ``` da resposta do modelo — `OSWorld/mm_agents/agent.py` · `parse_code_from_string`
✓ Pipeline de destilação R1: consulta a DeepSeek-R1 em paralelo para pares QA visuais e grava resultados em JSONL — `src/distill_r1/query_r1.py` · `query_r1`
✓ Filtro de pares QA válidos por regex que extrai a resposta final da saída de raciocínio do R1 e compara com o gabarito — `src/distill_r1/filter_r1.py` · `extract_answer_from_query`
✓ Geração de dataset HuggingFace (metadata.jsonl + push_to_hub) com trilhas <think>/<answer> para treino SFT/GRPO — `src/distill_r1/create_hf_dataset.py` · `create_r1_train_dataset`

### supabase-community/supabase-plugin — descartar

- Código: 69 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada como código. Os manifests por agente (plugin.json/.mcp.json) são só JSON de configuração para agentes externos, e as skills são documentos de melhores práticas do Supabase — o zylos já tem servidor MCP e skills próprios nas fases F27 e 37.12.
- Já no plano: não (servidor MCP próprio já coberto por 27.1-27.5 e skills por 37.12; nada deste repo é necessário)

✗ Não há arquivos de código-fonte em nenhuma linguagem; o resumo lista 'Linguagens (bytes de código): nenhuma' e nenhum trecho de arquivo central — `.` · `n/a`
✗ O conteúdo é composto por documentação de skills em Markdown sobre melhores práticas de Postgres/Supabase (RLS, índices, locks, connection pooling) — `skills/supabase-postgres-best-practices/references/security-rls-basics.md` · `n/a`
✗ A integração com agentes é feita apenas por arquivos de configuração MCP em JSON, um por agente externo — `agents/claude/.mcp.json` · `n/a`
✗ Empacotamento como plugin via manifests JSON para vários agentes (Claude, Codex, Cursor, Grok, Kimi, Antigravity) — `.claude-plugin/plugin.json` · `n/a`
✗ CI limitada a validação de manifests e sincronização de skills, não há testes de código — `.github/workflows/validate-plugin-manifests.yml` · `n/a`
✗ Configuração de MCP na raiz para o servidor Supabase — `mcp_config.json` · `n/a`
✗ Sem arquivo de licença em todo o repositório — `README.md` · `n/a`

### supabase/agent-skills — descartar

- Código: 61 arquivos, 3 KB; linguagens: ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada em código. O formato de índice de skills com digest SHA-256 é conceito superficial já coberto de forma mais forte pelo plano (integridade de plugins/skills no 32.9 e assinatura Ed25519 no 35.4). O conteúdo das skills é documentação de boas práticas do Supabase, não mecanismo.
- Já no plano: 32.9, 35.4 (integridade/distribuição de skills); conteúdo é domínio Supabase, fora do escopo

✓ Empacota cada diretório de skill em um tar.gz com mtime fixado em época (build reprodutível) — `scripts/build-release.ts` · `createTar`
✓ Calcula o digest SHA-256 de cada artefato de skill para o índice — `scripts/build-release.ts` · `sha256File`
✓ Gera um dist/index.json no esquema de descoberta agentskills.io 0.2.0 com nome, descrição, URL e digest — `scripts/build-release.ts` · `SCHEMA`
✓ Monta a URL de download de cada skill a partir das variáveis de ambiente do GitHub Release — `scripts/build-release.ts` · `skillUrl`
✓ Valida o frontmatter (name/description) de cada SKILL.md via gray-matter e falha se ausente — `scripts/build-release.ts` · `matter`
✓ Percorre recursivamente os arquivos de cada skill para incluir no pacote — `scripts/build-release.ts` · `listFiles`

### superdesigndev/superdesign-skill — descartar

- Código: 32 arquivos, 4 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (skills aparecem em 34.8/34.9/37.12, mas como skills próprias do zylos, não conteúdo de design de UI de terceiros)

✓ Plugin registra um único provedor de skills que publica a árvore skills/superdesign/ empacotada, via ctx.skills.registerProvider — `dsh/index.js` · `apply`
✓ Provedor implementa o contrato estável list/get retornando nome, descrição, invocation e resourceBase da skill — `dsh/index.js` · `provider`
✓ Descrição da skill é lida do frontmatter YAML de SKILL.md por regex simples, sem parser YAML completo — `dsh/index.js` · `readDescription`
✓ Skill é carregada lendo SKILL.md do disco com readFile e AbortSignal opcional — `dsh/index.js` · `loadSkill`
✓ Repositório é essencialmente documentação de skill: arquivos como skills/superdesign/SKILL.md e references/WEBSITE.md dominam a árvore de 32 arquivos — `skills/superdesign/SKILL.md` · `description`
✓ Distribuição como plugin empacotado via .claude-plugin/plugin.json, .codex-plugin/plugin.json e .cursor-plugin/marketplace.json (só manifestos JSON) — `.claude-plugin/plugin.json` · `plugin`
✓ Único arquivo JS do projeto é ESM sem build, declarado de propósito para instalação via dsh plugin add sem allowlist de build — `dsh/index.js` · `BUNDLED_SKILL_RANK`

### superglue-ai/cli — descartar

- Código: 139 arquivos, 3226 KB; linguagens: ts 46 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência menor de UX de CLI para agentes (help com instruções 'leia o skill antes', presets que bloqueiam comandos, saída JSON por padrão) — mas o zylos já tem CLI e presets de permissão no plano (37.4, 27.2). Nada de motor ou mecanismo novo.
- Já no plano: 37.11, 37.4, 27.2, 34.21 (parcialmente)

✓ CLI em Commander que registra subcomandos (tool, system, mcp, schedule, run, skill) e cria um cliente para a API do superglue — `src/cli.ts` · `registerMcpCommands`
✓ Comando `tool run` executa ferramenta salva, draft ou config inline, com SSE de logs, state fixture e download de artefatos — tudo via chamada HTTP ao serviço remoto — `src/commands/tool/run.ts` · `runToolConfig`
✓ Sistema de presets (runner/builder/admin) que bloqueia comandos por perfil via registro condicional e erro de preset — `src/commands/system/index.ts` · `gatedRegister`
✓ Autenticação OAuth com refresh de token deduplicado por endpoint e persistência em auth.json com permissão 0600 — `src/auth.ts` · `refreshAuthOnce`
✓ Subcomando MCP apenas lista/cria/edita servidores MCP nomeados no serviço remoto; não implementa transporte MCP nem host local — `src/commands/mcp/index.ts` · `registerMcpCommands`
✓ Subcomandos de agendamento criam/editam cron schedules de ferramentas no servidor, sem execução local — `src/commands/schedule/index.ts` · `registerScheduleCommands`
✓ Diretório `_shared` com 90+ arquivos `.d.ts` apenas de declarações de tipos do SDK compartilhado, sem lógica executável própria — `_shared/index.d.ts` · `SuperglueClient`
✓ Skill em Markdown para agentes lerem antes de usar a CLI, cobrindo sistemas, OAuth, credenciais e seletores de dados — `skills/superglue/SKILL.md` · `sg`

### superpositionhq/anson-v2 — descartar

- Código: 74 arquivos, 13 KB; linguagens: py 19 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Ponto de entrada de uma ponte Slack que roda como daemon simples com shutdown por sinal, não um orquestrador de agentes — `skills/anson/scaffolds/slack-bridge/src/slack_bridge/__main__.py` · `main`
✓ Script que apenas valida credenciais do Google Calendar chamando o CLI externo 'gog' — `skills/anson/scripts/verify_gcal.py` · `list_today`
✓ Script que lê o cache de tokens do app Granola e chama a API REST só para verificar autenticação — `skills/anson/scripts/verify_granola.py` · `load_token`
✓ Script shell que testa leitura do chat.db do iMessage, específico de macOS — `skills/anson/scripts/verify_imessage.sh` · `verify_imessage`
✓ Script que valida chave de API do Notion e faz probe de uma linha de database — `skills/anson/scripts/verify_notion.py` · `probe_db`
✓ Script que valida tokens de sessão do Slack (XOXC/XOXD) via auth.test — `skills/anson/scripts/verify_slack.py` · `load_env`
✗ Instalação de serviço launchd via script shell com substituição de placeholders em plist — `skills/anson/scaffolds/slack-bridge/launchd/install.sh` · `install.sh`

### surajhk/claude-skills — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Manifesto de plugin do Claude Code, apenas metadados de marketplace — `.claude-plugin/marketplace.json` · `marketplace`
✓ Skill em Markdown puro (instruções de prompt), sem lógica — `skills/investment-agent/SKILL.md` · `investment-agent`
✓ Skill em Markdown puro, sem lógica — `skills/prd-copilot/SKILL.md` · `prd-copilot`
✗ Repositório com apenas 6 arquivos, nenhum de código executável — `README.md` · `README`
✗ Definição de plugin sem implementação — `.claude-plugin/plugin.json` · `plugin`
✗ Sem arquivo de licença e sem bytes de código em nenhuma linguagem — `.gitignore` · `gitignore`

### sujinhwang27/agent-os-lab — indisponível

repositório inexistente ou privado
