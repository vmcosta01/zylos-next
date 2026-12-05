# Catálogo — lote 080

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 5 · descartar 39 · indisponível 5 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [barnett-studios/cxpak](https://github.com/barnett-studios/cxpak) | analisar a fundo | Indexador de código em Rust real e maduro (tree-sitter, 181 arquivos .rs) com pipeline de empacotamento de contexto sob orçamento de tokens, busca por relevância multissinal e MCP/LSP/HTTP — mecanismo concreto e reaproveitável que complementa o RAG de documentos do plano (F22), que é voltado a corpora e não a empacotamento de contexto de código para o agente. |
| 2 | [bytecodealliance/wit-bindgen](https://github.com/bytecodealliance/wit-bindgen) | garimpar | Gerador de bindings WIT para componentes WASM (não é inferência; categoria antiga errada), mecanismo real que poderia definir a ABI de plugins/executores WASM do zylos, mas o plano não tem fase WIT |
| 3 | [carson-sweet/sweetclaude](https://github.com/carson-sweet/sweetclaude) | garimpar | Framework em Python/bash de orquestração de agentes para Claude Code (ganchos, portões de fase, orquestrador de workflows em YAML) — não é o que a categoria antiga sugere (inferência/modelos), mas tem mecanismos reais de coordenação e gates reaproveitáveis. |
| 4 | [cobusgreyling/loop-engineering](https://github.com/cobusgreyling/loop-engineering) | garimpar | Kit de CLIs TypeScript concretas para governar laços de agente (circuit breaker, poda de ledger, gate de política, drill de guardrails, custo) — mecanismos reais e portáveis, embora o plano já cubra parte. |
| 5 | [confident-ai/deepeval](https://github.com/confident-ai/deepeval) | garimpar | Framework Python de avaliação/red team de LLM com código real, mas como biblioteca de teste não faz parte do núcleo Rust do zylos; serve só como referência conceitual e de método. |
| 6 | [cssmith615/chuck](https://github.com/cssmith615/chuck) | garimpar | CLI TypeScript real e funcional para regras de contexto sob orçamento de tokens, Decision Ledger e MCP próprio, mas é específico do Claude Code e sem licença. |
| 7 | [anthropics/anthropic-sdk-python](https://github.com/anthropics/anthropic-sdk-python) | descartar | SDK cliente oficial da API Anthropic em Python; é código real e bem feito, mas é apenas um binding de API de provedor em outra linguagem, sem mecanismo que o plano do zylos (Rust, com provedores já cobertos) não cubra. |
| 8 | [anthropics/anthropic-sdk-ruby](https://github.com/anthropics/anthropic-sdk-ruby) | descartar | SDK oficial em Ruby para chamar a API da Anthropic; código real e bem feito, mas nada disso é reutilizável num projeto Rust com gateway próprio. |
| 9 | [anthropics/anthropic-sdk-typescript](https://github.com/anthropics/anthropic-sdk-typescript) | descartar | É um SDK cliente TypeScript da API da Anthropic (tipos, middlewares, exemplos), sem mecanismo reaproveitável em Rust que o plano do zylos já não cubra pelo próprio gateway. |
| 10 | [anthropics/claude-code-monitoring-guide](https://github.com/anthropics/claude-code-monitoring-guide) | descartar | Não há código real: o repositório é só documentação, configs de observabilidade (Grafana/Prometheus/OTel) e capturas de tela; os trechos retornaram vazios e nenhuma linguagem de programação tem bytes de código. |
| 11 | [apple/coremltools](https://github.com/apple/coremltools) | descartar | Conversor Python/C++/Swift para o formato Core ML da Apple, voltado a hardware Apple; nada mecanicamente reaproveitável para o gateway Rust/agentes do zylos. |
| 12 | [apple/ml-stable-diffusion](https://github.com/apple/ml-stable-diffusion) | descartar | Pipeline de Stable Diffusion em Core ML (Swift/Python): geração de imagens no ecossistema Apple, sem relação com agentes de IA, gateway, ferramentas ou qualquer fase do plano do zylos. |
| 13 | [arize-ai/openinference](https://github.com/arize-ai/openinference) | descartar | Monorepo de convenções semânticas e instrumentadores de tracing (Python/TS/Java/Go) para observabilidade de LLM — código real, mas alheio ao Rust e ao domínio do zylos, e os trechos de código fornecidos são mínimos (só o wrapper JS de conversão de atributos). |
| 14 | [asaferdman23/founder-toolkit](https://github.com/asaferdman23/founder-toolkit) | descartar | Não há nenhum código: 33 arquivos, zero bytes de código, é só um pacote de prompts/skills em Markdown para Claude (marketing, pitch, redução de custo), nada reaproveitável para o zylos. |
| 15 | [aspi6246/claude-code-skills-for-academics](https://github.com/aspi6246/claude-code-skills-for-academics) | descartar | Coleção de skills em Markdown para academia com um único script Python de checagem de slides Beamer; nada reaproveitável para os componentes Rust do zylos. |
| 16 | [astravueorg/astravue-mcp-server](https://github.com/astravueorg/astravue-mcp-server) | descartar | Repositório sem nenhum código real: só markdown de skills/prompts, metadados de plugin (Claude/Cursor/Gemini) e documentação; nada de Rust ou mecanismo executável. |
| 17 | [astro-han/claude-lens](https://github.com/astro-han/claude-lens) | descartar | Statusline em Bash/JS para Claude Code (exibição de modelo, contexto, custo e cotas); sem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 18 | [avectats7/clever-comebacks](https://github.com/avectats7/clever-comebacks) | descartar | Não há código algum: é só um plugin de marketplace do Claude com uma skill em Markdown de respostas espirituosas, sem Rust nem mecanismo executável. |
| 19 | [aws-solutions-library-samples/guidance-for-claude-code-with-amazon-bedrock](https://github.com/aws-solutions-library-samples/guidance-for-claude-code-with-amazon-bedrock) | descartar | É uma solução AWS em Python/Go para rodar o Claude Code via Bedrock (OIDC, quotas, CloudWatch/OTEL, CloudFormation) — infraestrutura de provedor AWS, não mecanismo reaproveitável em Rust para o zylos. |
| 20 | [azmaldev/free-claude-code](https://github.com/azmaldev/free-claude-code) | descartar | Não há código algum: só LICENSE, README.md e um SVG; nada reaproveitável ao zylos. |
| 21 | [beee003/vynn-mcp](https://github.com/beee003/vynn-mcp) | descartar | Cliente MCP fino em Python (FastMCP) que só repassa chamadas HTTP para APIs remotas do Vynn/Astrai; sem motor próprio de inferência nem mecanismo reaproveitável em Rust para o zylos. |
| 22 | [benedixx/claude-rfc](https://github.com/benedixx/claude-rfc) | descartar | É um plugin de slash-commands e hooks em bash/markdown para o Claude Code (modo RFC de escrita de documento); não há Rust nem mecanismo reaproveitável ao zylos. |
| 23 | [benjaroy/riff](https://github.com/benjaroy/riff) | descartar | Não há código real: é só um pacote de skills/prompts em Markdown para o Claude, sem nenhum mecanismo executável. |
| 24 | [berriai/litellm](https://github.com/berriai/litellm) | descartar | Gateway de modelos em Python (com núcleo Rust de roteamento) voltado a proxy multi-tenant de LLMs; mecanismo já coberto pelo plano do zylos e em escala/stack incompatível. |
| 25 | [branded-mayhem-collective-llc/humanize-kit](https://github.com/branded-mayhem-collective-llc/humanize-kit) | descartar | Kit Python/JS para disfarçar texto de IA como escrita humana (perfil de voz, anti-em-dash) — nada de Rust, nem gateway, nem agentes; mecanismo de estilização irrelevante para o zylos. |
| 26 | [browser-act/claude-code-browser-act](https://github.com/browser-act/claude-code-browser-act) | descartar | Sem nenhum código: é só um pacote de skills em Markdown (prompts) para Claude Code, sem arquivos executáveis, então nada concreto para julgar ou reaproveitar. |
| 27 | [cabelo/multicortex-exo](https://github.com/cabelo/multicortex-exo) | descartar | É um fork de templates do openSUSE KIWI que empacota uma imagem de SO (leap 15.6) com Ollama e uma UI de chat; não há código de inferência ou agente em Rust, só scripts de build de imagem sem licença. |
| 28 | [carsxe/carsxe-claude-plugin](https://github.com/carsxe/carsxe-claude-plugin) | descartar | Não há código real: são só arquivos Markdown de comandos/skills para um plugin Claude de API automotiva (CarsXE), sem qualquer implementação executável. |
| 29 | [cheriftj/c4-model-skill](https://github.com/cheriftj/c4-model-skill) | descartar | Não há código real: é só Markdown de skill/prompts para Claude Code gerar diagramas C4 (Mermaid), nada de Rust ou mecanismo executável. |
| 30 | [chflame163/comfyui_layerstyle](https://github.com/chflame163/comfyui_layerstyle) | descartar | Pacote de nós de ComfyUI para estilo/camadas de imagem em Python; nenhum mecanismo relevante a agentes, gateway ou orquestração do zylos. |
| 31 | [chrisohalloran/elixir-expert-lsp](https://github.com/chrisohalloran/elixir-expert-lsp) | descartar | Não há nenhum código real: 6 arquivos, zero bytes de código, só manifesto de plugin Claude, SKILL.md de setup e documentação. |
| 32 | [cloudai-x/threejs-skills](https://github.com/cloudai-x/threejs-skills) | descartar | Repositório sem nenhum código real: só SKILL.md em Markdown para Three.js, sem relação com Rust, agentes ou qualquer mecanismo do zylos. |
| 33 | [codefather-labs/claude-telegram-voice-control](https://github.com/codefather-labs/claude-telegram-voice-control) | descartar | Canal Telegram para Claude Code em TypeScript/grammy com controle de acesso por pareamento e permissão por código de resposta — mecanismo interessante, mas o plano já cobre canais/aprovação pelo Telegram (15.8) e o código é TS (TypeScript), não reaproveitável direto como Rust; sem mecanismo novo que o plano não cubra |
| 34 | [codestoryai/aide](https://github.com/codestoryai/aide) | descartar | É um fork do VS Code (Electron/TypeScript, 8402 arquivos) sem relação com inferência/modelos; não há mecanismo de IA reaproveitável para o zylos e a licença AGPL dificulta incorporação. |
| 35 | [colinhacks/zod](https://github.com/colinhacks/zod) | descartar | Biblioteca TypeScript de validação de esquemas (parse/JSON Schema), sem qualquer relação com agentes de IA, gateway, Rust ou os mecanismos do plano do zylos. |
| 36 | [comfyanonymous/comfyui](https://github.com/comfyanonymous/comfyui) | descartar | Motor de inferência de difusão em Python com grafo de nós de imagem/vídeo; código real e maduro, mas domínio, linguagem e licença (GPL) incompatíveis com o zylos, que não cobre inferência de modelos |
| 37 | [comment-io/claude-code-plugin](https://github.com/comment-io/claude-code-plugin) | descartar | Código shell real, mas é plugin de acoplamento a um serviço externo (comment.io) para Claude Code/Codex, sem relação com os componentes Rust do zylos e sem licença. |
| 38 | [compvis/latent-diffusion](https://github.com/compvis/latent-diffusion) | descartar | Código real de treino/amostragem de modelos de difusão em PyTorch, sem relação com agentes de IA, gateway, MCP, RAG ou qualquer componente do plano do zylos. |
| 39 | [containers/ramalama](https://github.com/containers/ramalama) | descartar | Projeto Python/Shell de servir modelos locais em contêineres OCI (Podman/Docker); não é Rust e não traz mecanismo reaproveitável que o plano do zylos ainda não cubra. |
| 40 | [continual-intelligence/seal](https://github.com/continual-intelligence/seal) | descartar | Pesquisa em Python de fine-tuning LoRA/test-time training para ARC e absorção de conhecimento (SFT/deepspeed) — nada reaproveitável para o gateway Rust de agentes do zylos. |
| 41 | [corememapp/claude-plugin](https://github.com/corememapp/claude-plugin) | descartar | Sem nenhum código real: são só arquivos de manifesto/JSON e SKILL.md em Markdown de um plugin de memória para o Claude Code, sem implementação reaproveitável. |
| 42 | [cortexlabs/cortex](https://github.com/cortexlabs/cortex) | descartar | Plataforma de serving de modelos em Go sobre Kubernetes/EKS (activator, autoscaler, SQS, Istio), sem sobreposição real com o Rust do zylos. |
| 43 | [cqh4046/prisma-traice](https://github.com/cqh4046/prisma-traice) | descartar | Repositório sem nenhum código: 6 arquivos, 0 bytes de código, só imagens, LICENSE e README. |
| 44 | [dagovalsusa/claude-flutter-skills](https://github.com/dagovalsusa/claude-flutter-skills) | descartar | Não há código real: só Markdown de skills para o Claude/flutter, sem nenhum byte de código, nada reaproveitável ao zylos em Rust. |
| 45 | [danveloper/flash-moe](https://github.com/danveloper/flash-moe) | descartar | Motor de inferência MoE em Objective-C/Metal para macOS (mmap, quantização 2-bit) com utilitários Python; código real mas fora do escopo Rust do zylos e sem licença. |
| 46 | [bartowski/kwaipilot_kat-coder-v2.5-dev-gguf](https://github.com/bartowski/kwaipilot_kat-coder-v2.5-dev-gguf) | indisponível | repositório inexistente ou privado |
| 47 | [cheahjs/free-llm-api-resources](https://github.com/cheahjs/free-llm-api-resources) | indisponível | repositório inexistente ou privado |
| 48 | [cnfcnf/linkedin-poster](https://github.com/cnfcnf/linkedin-poster) | indisponível | repositório inexistente ou privado |
| 49 | [ctrlz-ai/hermes](https://github.com/ctrlz-ai/hermes) | indisponível | repositório inexistente ou privado |
| 50 | [danielrosehill/claude-code-feedback](https://github.com/danielrosehill/claude-code-feedback) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### barnett-studios/cxpak — analisar a fundo

- Código: 660 arquivos, 154 KB; linguagens: rs 181 arq., sh 5 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes, sem licença única declarada))
- Serve ao zylos: Serviria como referência/implementação de empacotamento de contexto de código sob orçamento de tokens para os bots do zylos (ranking multissinal com PageRank, degradação progressiva, cache portável por fingerprint de conteúdo), complementando o RAG de documentos do F22 e o code mode do F30. O catálogo de capacidades único projetado em MCP/LSP/CLI/HTTP também dialoga com 37.16/27.1, e o stat-index incremental seria útil para o indexador de memória/código local.
- Já no plano: Parcialmente: 22.2/22.3 (índice vetorial e busca híbrida com RRF), 34.20/35.8 (contexto em camadas), 37.18 (inteligência via LSP) e 34.21 (índice de ferramentas) cobrem partes adjacentes; o empacotamento de contexto de código sob orçamento de tokens com índice estrutural do repositório não está coberto

✓ Pipeline auto_context empacota contexto de repositório sob orçamento de tokens: expansão de consulta, pontuação multissinal, seleção de sementes com grafo, filtro de ruído e alocação fill-then-overflow — `src/auto_context/mod.rs` · `auto_context`
✓ Orçamento de tokens dividido por seções (árvore, mapa de módulos, grafo de dependências, assinaturas, contexto git) com proporções fixas — `src/budget/mod.rs` · `BudgetAllocation`
✓ Cache derivado do índice persistido por fingerprint de conteúdo SHA-256 (portável entre clones) com stat-index local e save atômico com lock — `src/cache/mod.rs` · `fingerprint_from_hashes`
✓ Catálogo de capacidades como fonte única projetada em cinco superfícies (MCP, LSP, CLI, HTTP, visual), com gate de no máximo 8 ferramentas MCP agrupadas por intent — `src/capability/mod.rs` · `Capability`
✓ Servidor MCP sobre stdio e HTTP servido pelo mesmo binário, com feature flags daemon/lsp/embeddings/visual — `src/main.rs` · `run_mcp`
✓ Índice de busca iterativa (search/references/expand) e comandos de grafo de dependências, trace e diff com blast radius — `src/cli/mod.rs` · `Commands`
✓ Infraestrutura de benchmark de recall com corpus de PRs reais e gate de CI — `src/bench/mod.rs` · `load_corpus`
✓ Embeddings locais (Minilm) e relatório de eficiência de tokens com estimativa de custo opcional — `src/lib.rs` · `embeddings`

### bytecodealliance/wit-bindgen — garimpar

- Código: 997 arquivos, 610 KB; linguagens: rs 59 arq., sh 5 arq., cs 3 arq., c 3 arq., h 2 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 COM LLVM-exception OU MIT (LICENSE-APACHE e LICENSE-MIT na raiz))
- Serve ao zylos: Poderia definir a ABI de plugins e de executores WASM (F17.3/17.4) como mundos WIT gerando bindings tipados host/guest, em vez de protocolo manual no code mode (F30.1); também serviria à integridade tipada de plugins (32.9/35.4). Não serve para inferência/modelos.
- Já no plano: não (F17 cobre executores WASM mas não define interfaces via WIT; nenhum item de component model)

✓ Gera bindings C a partir de mundos WIT, com opções de encoding de string, rename de interfaces e geração de objeto de tipo do componente — `crates/c/src/lib.rs` · `Opts`
✓ Núcleo compartilhado define trait de geração para mundos WIT (import/export de interfaces, funções e tipos) reutilizável por qualquer linguagem-alvo — `crates/core/src/lib.rs` · `WorldGenerator`
✓ Trait de geração de tipos cobre record, resource, flags, variant, future, stream e map — base para descrever ferramentas de agente como interfaces tipadas — `crates/core/src/lib.rs` · `InterfaceGenerator`
✓ Gera bindings C++ com suporte a recursos (tabelas de handle), construtores fallibles e estilos de API simétrico/assimétrico — `crates/cpp/src/lib.rs` · `APIStyle`
✓ Runtime de guest Rust com suporte a async WASI p3 (waitables, streams, futures, spawn) usado para hosts/componentes assíncronos — `crates/guest-rust/src/rt/async_support/waitable.rs` · `waitable`
✓ Gera bindings Go com stubs, resources e futures/streams dedup, chamando gofmt no resultado — `crates/go/src/lib.rs` · `Go`
✓ Gera bindings C# com escolha de runtime (NativeAOT/Mono) e tratamento de colisão de nomes de variantes e recursos — `crates/csharp/src/lib.rs` · `CSharpRuntime`
✗ CLI única que orquestra a geração para todas as linguagens-alvo — `src/bin/wit-bindgen.rs` · `wit-bindgen`

### carson-sweet/sweetclaude — garimpar

- Código: 712 arquivos, 44 KB; linguagens: py 66 arq., sh 35 arq.; licença detectada: AGPL (modelo: AGPL-3.0-or-later)
- Serve ao zylos: O orquestrador de workflows com roteamento por sinal e exit checks reforça o F31 (coordenador de projetos) e os ganchos do laço do agente (37.3); os hooks de gate/tdd-commit e o checkpoint git dão padrões concretos para itens 34.2, 37.1 e 37.4; o registro de melhorias com decaimento ponderado é referência para 32.6/34.20.
- Já no plano: F31 (31.1-31.9), 37.3, 37.4, 37.12, 34.2, 34.20, 32.6

✓ Orquestrador de workflows em múltiplos passos com estado persistido em YAML, roteamento por sinal de saída do passo (continue/hard_stop) e verificação de artefatos de saída — `scripts/orchestrator.py` · `resolve_next_step_id`
✓ Checagens de saída por passo com registro de passagem de portão no estado do workflow — `scripts/orchestrator.py` · `record_gate_passage`
✓ Envelope de contexto que resolve e valida artefatos de entrada do passo contra fuga do diretório do projeto — `scripts/orchestrator.py` · `assemble_context_envelope`
✓ Gancho que avisa em git commit sem artefatos exigidos pela fase (implement/design/define) via additionalContext — `hooks/artifact-guardian.sh` · `sc_load_context`
✓ Gancho que roda testes automaticamente após edição de arquivo-fonte durante a fase de implementação, com comando de teste e timeout do projeto — `hooks/auto-test-runner.sh` · `run-tests`
✓ Gatilho de reindexação incremental de RAG quando arquivo indexado muda, delegando a mcp-local-rag — `hooks/auto-reindex.sh` · `hook_field`
✓ Checkpoint git que comete só o estado do framework e artefatos de estratégia em transições de fase — `hooks/git-checkpoint.sh` · `git-checkpoint.sh`
✓ Verificação de drift de artefatos na abertura de sessão, escrevendo marcador pendente atômico e bloqueando até decisão do usuário — `hooks/drift-gate.sh` · `_emit_drift_ctx`

### cobusgreyling/loop-engineering — garimpar

- Código: 730 arquivos, 90 KB; linguagens: ts 49 arq., mjs 12 arq., sh 6 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O circuit breaker e a poda de ledger do loop-context são um modelo concreto para os itens 35.8 (contexto em camadas) e 34.18 (laço com teto), e os drills do loop-drill inspiram testes que provam que as guardrails do F14 disparam de verdade; o estimador de custo alimenta 16.7 (cotas por tenant). É TypeScript, então seria referência de design, não dependência.
- Já no plano: F14 (governança no laço), 34.10/34.18 (resiliência e laço com portão), 35.8 (contexto em camadas), 16.7 (cotas) cobrem a maior parte; o mecanismo de drills com prova registrada não tem item equivalente

✓ Circuit breaker de laço com limites de iteração, estagnação, repetição do mesmo erro, orçamento de tokens e diário, retornando CONTINUE/ESCALATE com código de saída 0/2 — `tools/loop-context/src/cli.ts` · `checkCircuitBreaker`
✓ Poda do ledger de execução com janela de tentativas, corte de linhas de stack trace e limiar de similaridade para agrupar erros — `tools/loop-context/src/cli.ts` · `pruneLedger`
✓ Gate de política estática que avalia ação (commit\|merge\|auto-merge) e caminhos alterados contra denylist e allowlist de gate.yaml — `tools/loop-gate/src/cli.ts` · `checkGate`
✓ Fire drills que injetam falha conhecida (mutantes, canário de injeção) e registram em loop-drill.json a prova de que a guardrail dispara — `tools/loop-drill/src/cli.ts` · `runInjectionCanary`
✓ Estimador de custo diário de tokens por padrão de laço, com cenários, cadência, orquestração maker-checker/parallel e caching — `tools/loop-cost/src/cli.ts` · `estimateCost`
✓ Scaffold de GOAL.md, budget, run-log e skills por ferramenta (claude/codex/opencode/grok), com auditoria pontuada antes de finalizar objetivo — `tools/goal-init/src/cli.ts` · `copyTemplateSkill`
✓ Verificação de que flags com typo falham em vez de silenciosamente usar padrão (fail-closed nos parsers de argumento) — `tools/loop-context/src/cli.ts` · `parseFractionFlag`
✓ Ledger JSON tipado {goal, attempts[]} com tokensUsed por tentativa como contrato entre as ferramentas — `tools/loop-context/src/cli.ts` · `readLedger`

### confident-ai/deepeval — garimpar

- Código: 4509 arquivos, 51 KB; linguagens: py 1435 arq., ts 344 arq., js 4 arq., mjs 3 arq., tsx 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência de método para o conjunto de avaliação do RAG (F22.6) e para o benchmark do code mode (F30.10): taxonomia de vulnerabilidades do red team (prompt injection, excessive agency) pode informar o zylos-agent-shield e o modelo de ameaças do F26.1, e a TUI de spans é paralela ao rastro visual do F23.9. O código Python em si não entra no zylos (Rust).
- Já no plano: parcialmente: F22.6 (conjunto de avaliação), F30.10 (benchmark), F23.9 (rastro visual), F26.1 (modelo de ameaças), F14.7 (detector de injeção)

✓ CLI Typer que gerencia provedores e chaves com segredos nunca gravados no store JSON, apenas em dotenv opcional — `deepeval/cli/main.py` · `set_confident_region_command`
✓ Visualizador TUI de traces de execução com árvore de spans, busca por nome e cópia do JSON do span — `deepeval/inspect/app.py` · `InspectApp`
✓ Red teaming configurável por YAML com catálogo de vulnerabilidades (SSRF, SQLInjection, ExcessiveAgency, GoalTheft) e ataques (CrescendoJailbreaking, PromptInjection) — `deepeval/cli/red_team/run.py` · `RedTeamer`
✓ Classificadores prontos de risco de agente, incluindo injeção de prompt e vazamento de dados — `deepeval/classifiers/prompt_injection.py` · `base_classifier`
✓ Benchmarks reimplementados (GSM8K, HumanEval, MMLU) com tarefa e template separados — `deepeval/benchmarks/gsm8k/gsm8k.py` · `task`
✓ Detecção de runtime (CI, container, notebook, REPL) feita uma vez com cache — `deepeval/telemetry/runtime.py` · `detect_runtime`
✓ Cliente de integração que subclasifica o Agent do openai-agents para injetar métricas de avaliação — `deepeval/openai_agents/agent.py` · `DeepEvalAgent`
✓ Store local de test runs em JSON ou SQLite escolhível via CLI — `deepeval/cli/main.py` · `set_local_store_command`

### cssmith615/chuck — garimpar

- Código: 36 arquivos, 70 KB; linguagens: ts 17 arq., js 2 arq., py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: As ideias de auditoria de regras/skills (regras mortas, sobreposição, orçamento de tokens) e o Decision Ledger com avaliador de acerto conversam com F37.12 (skills), 34.20 (memória em camadas) e 35.8 (contexto em camadas), e o modelo de compact brief com 37.6. O código em si é TypeScript atado ao Claude Code, então só vale colher mecanismos, não reaproveitar direto.
- Já no plano: 37.6, 37.12, 34.20, 35.8 (parcial)

✓ CLI com comandos init, list, add, audit, stats, suggest, sync, eval, improve e compact para gerenciar regras de contexto por domínio — `src/cli/index.ts` · `compactCommand`
✓ Servidor MCP próprio com transporte stdio e 4 ferramentas (list_domains, get_rule_pack, get_decisions, surface_decisions) — `src/mcp/server.ts` · `registerTool`
✓ Busca semântica simples de decisões por tokenização e pontuação de palavras-chave com correspondência difusa de prefixo — `src/mcp/server.ts` · `scoreDecision`
✓ Auditoria de regras mortas, inchadas (acima do orçamento de tokens), sem gatilho ou com sobreposição de palavras-chave — `src/cli/audit.ts` · `auditCommand`
✓ Brief de transferência de sessão que agrega estatísticas de sessões, decisões disparadas e histórico do git — `src/cli/compact.ts` · `aggregateSessions`
✓ Registro de decisões arquiteturais com rejeitadas, motivo, restrições, tags, status ativo/superado e relatório de saúde com taxa de aderência — `src/cli/decide.ts` · `supersedeDecision`
✓ Avaliador de casos de teste que verifica acerto de domínios e decisões esperados para um prompt, com seed automática — `src/cli/eval.ts` · `runEval`
✓ Pacotes de regras embutidos (expo, supabase, git, react, typescript, claude-api) com gatilhos por palavra-chave — `src/cli/add.ts` · `BUILTIN_PACKS`

### anthropics/anthropic-sdk-python — descartar

- Código: 3791 arquivos, 208 KB; linguagens: py 3361 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Python e cobre o papel de provedor que o zylos já resolve em Rust (crates/zylos-pensar/src/provedores.rs, F28). Como muito, serviria só de referência de design para retry/streaming/credenciais, que o plano já cobre (28.1–28.3, 37.7).
- Já no plano: F28 (28.1, 28.3) e 37.7 cobrem provedores, capacidades e cache de prompt; streaming e rastro são do núcleo (14.6).

✓ Cliente HTTP sincrónico e assíncrono da API Anthropic com middleware e retry configurável — `src/anthropic/_client.py` · `Anthropic`
✓ Base de cliente HTTP com decodificador SSE para streaming, paginação e política de retry — `src/anthropic/_base_client.py` · `SSEDecoder`
✓ Hierarquia tipada de erros de API com extração de error_code e detalhes do corpo — `src/anthropic/_exceptions.py` · `APIStatusError`
✓ Camada de credenciais com cache de token, descoberta por ambiente, perfil e federação de identidade de workload — `src/anthropic/lib/credentials/_chain.py` · `CredentialsError`
✓ Toolset beta de memória com implementação de ferramenta de memória em sistema de arquivos local — `src/anthropic/tools/memory.py` · `BetaLocalFilesystemMemoryTool`
✓ Rastreamento OpenTelemetry opcional das chamadas de API do cliente — `src/anthropic/_tracing.py` · `start_api_call_span`
✗ Registry/toolsets de ferramentas com ganchos de segurança e sanitização — `src/anthropic/lib/tools/_toolsets/_security.py` · `BasePage`

### anthropics/anthropic-sdk-ruby — descartar

- Código: 9486 arquivos, 292 KB; linguagens: rb 3080 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com trecho sob MIT, LICENSE-MIT))
- Serve ao zylos: nada
- Já no plano: não — o gateway de modelos do zylos (F18/F28) já cobre acesso a provedores; o SDK é cliente Ruby de um provedor, sem mecanismo novo para o plano

✓ Cliente HTTP com retry exponencial com jitter e timeout calculado por contagem de tokens — `lib/anthropic/client.rb` · `calculate_nonstreaming_timeout`
✓ Cadeia de resolução de credenciais em passos (env var, perfil, federação de identidade de workload, perfil em disco) — `lib/anthropic/credentials.rb` · `default_credentials`
✓ Cache de token thread-safe com renovação proativa 120s antes da expiração — `lib/anthropic/client.rb` · `token_cache`
✓ Despacho de erros da API por par (status HTTP, error_code) para classes específicas — `lib/anthropic/error_classes.rb` · `ERROR_CLASSES`
✓ Construtor de erros que extrai error_code e details do corpo da resposta — `lib/anthropic/errors.rb` · `APIStatusError`
✓ Helpers de streaming de mensagens (acúmulo de eventos, tool use em stream) — `lib/anthropic/helpers/streaming/message_stream.rb` · `MessageStream`
✓ Client helper para Bedrock com evento de stream dedicado — `lib/anthropic/helpers/bedrock/client.rb` · `Client`
✓ Helper de tools com runner de loop de agente e ferramenta MCP integrada — `lib/anthropic/helpers/tools/runner.rb` · `Runner`

### anthropics/anthropic-sdk-typescript — descartar

- Código: 1125 arquivos, 88 KB; linguagens: ts 480 arq., mjs 14 arq., cjs 12 arq., js 2 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o zylos é Rust e o acesso a provedores já é coberto por F28/28.1-28.6 em provedores.rs; categorizado como INFERENCIA_E_MODELOS)

✓ Cliente principal exportado como Anthropic com tipos de erro de API e middleware — `src/index.ts` · `BaseAnthropic`
✓ Helper de ferramenta de memória que despacha comandos (view/create/str_replace etc.) a handlers locais — `src/helpers/beta/memory.ts` · `betaMemoryTool`
✓ Recursos beta de agentes gerenciados com toolsets, políticas de aprovação e coordenador multiproxo — `src/resources/beta/index.ts` · `Agents`
✓ Ambiente de execução de ferramentas com poller e worker de sessão — `src/lib/environments/index.ts` · `EnvironmentWorker`
✓ Paginação genérica de respostas em fluxo via PagePromise — `src/index.ts` · `PagePromise`
✓ SDK adicional para AWS Bedrock com autenticação própria — `packages/aws-sdk/src/client.ts` · `client`
✓ Testes de ecossistema em múltiplos bundlers/runtimes, não lógica de produto — `ecosystem-tests/shared/cases.ts` · `cases`
✗ Recursos de mensagens expostos como tipos de blocos de conteúdo, ferramentas e stream — `src/resources/messages/index.ts` · `MessageStreamParams`

### anthropics/claude-code-monitoring-guide — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém apenas 13 arquivos, todos YAML/JSON/Markdown/imagens; nenhuma linguagem de programação com bytes de código — `README.md` · `README.md`
✗ Dashboard do Grafana pronto para custo por modelo/tokens/usuário, mas sem trecho legível para confirmar símbolos internos — `grafana/dashboards/working-dashboard.json` · `working-dashboard.json`
✗ Configuração do OpenTelemetry Collector para coletar métricas do Claude Code — `otel-collector-config.yaml` · `otel-collector-config.yaml`
✗ Configuração do Prometheus para raspar as métricas — `prometheus.yml` · `prometheus.yml`
✗ Stack de observabilidade subida via Docker Compose — `docker-compose.yml` · `docker-compose.yml`
✗ Prompt para geração de relatório de ROI e um relatório de exemplo em Markdown — `report-generation-prompt.md` · `report-generation-prompt.md`
✗ Sem arquivo de licença no repositório — `README.md` · `README.md`

### apple/coremltools — descartar

- Código: 4010 arquivos, 28 KB; linguagens: py 489 arq., h 358 arq., cc 257 arq., cs 190 arq., java 149 arq.; licença detectada: LICENSE.txt: Copyright © 2020-2023, Apple Inc. All rights reserved.  (modelo: BSD-3-Clause (Apple Inc.), com deps vendorizadas sob licenças próprias (MIT no kmeans1d, BSD no protobuf))
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote Python que converte modelos de TensorFlow/PyTorch para o formato Core ML (.mlmodel), declarado no setup com dependências numpy/protobuf — `setup.py` · `setup`
✓ Camada de binding pybind11 para inferência via framework Core ML do macOS, com classes State, Model e ComputePlan — `coremlpython/CoreMLPython.h` · `Model`
✓ Backend do compilador MIL que registra e carrega operações para gerar modelos Core ML — `coremltools/converters/mil/backend/mil/load.py` · `load`
✓ Frontend que converte grafos TorchScript para o IR MIL do coremltools — `coremltools/converters/mil/frontend/torch/load.py` · `load`
✓ Passes de otimização/fusão de operações no grafo MIL (conv+batchnorm, eliminação de código morto) — `coremltools/converters/mil/mil/passes/defs/cleanup/dead_code_elimination.py` · `dead_code_elimination`
✓ Serviço de runtime em Swift (actor Server) que coordena serviços de modelo sobre socket, específico para deviceCtl da Apple — `coremltools/modelrunner/ModelRunner/Server.swift` · `Server`
✓ Dependências vendorizadas (protobuf, pybind11, kmeans1d) embutidas no repositório, inflando a árvore — `deps/protobuf/src/google/protobuf/compiler/main.cc` · `ProtobufMain`

### apple/ml-stable-diffusion — descartar

- Código: 86 arquivos, 72 KB; linguagens: swift 34 arq., py 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Swift gera imagens a partir de prompt, com seed, guidance scale, scheduler e compute units do Core ML — `swift/StableDiffusionCLI/main.swift` · `StableDiffusionSample`
✓ Pipeline Swift carrega modelos Core ML compilados e gera imagens com callback de progresso — `swift/StableDiffusion/pipeline/StableDiffusionPipeline.swift` · `StableDiffusionPipelineProtocol`
✓ Wrapper Python executa modelos Core ML via coremltools validando shape e dtype das entradas — `python_coreml_stable_diffusion/coreml_model.py` · `CoreMLModel`
✓ Conversão PyTorch para Core ML com quantização W8A8 pós-treino usando dados de calibração — `python_coreml_stable_diffusion/activation_quantization.py` · `LinearQuantizer`
✓ Divisão de modelo Core ML grande em dois chunks pelo tamanho dos pesos — `python_coreml_stable_diffusion/chunk_mlprogram.py` · `_get_op_idx_split_location`
✓ Implementações de atenção split-einsum otimizadas para Neural Engine — `python_coreml_stable_diffusion/attention.py` · `split_einsum_v2`
✓ Modelo ControlNet em PyTorch com embedding de condicionamento e blocos down/mid — `python_coreml_stable_diffusion/controlnet.py` · `ControlNetModel`
✓ Verificador de segurança de imagens geradas no pipeline Swift — `swift/StableDiffusion/pipeline/SafetyChecker.swift` · `SafetyChecker`

### arize-ai/openinference — descartar

- Código: 2503 arquivos, 1 KB; linguagens: py 287 arq., ts 171 arq., java 47 arq., go 13 arq., mjs 9 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o zylos já tem rastro próprio (item 14.6) e rastro visual estilo LangSmith (23.9). No máximo, as convenções semânticas de nomes de atributos de span poderiam inspirar o esquema do 14.6, mas isso é especificação, não código reaproveitável.
- Já no plano: 14.6, 23.9 (rastro e visualização já cobrem o que esta biblioteca entregaria ao zylos)

✓ Exporta função que converte atributos de span GenAI para atributos OpenInference, envolvida em um wrapper de segurança que captura erros e só loga no console — `js/packages/openinference-genai/src/index.ts` · `convertGenAISpanAttributesToOpenInferenceSpanAttributes`
✓ O wrapper de segurança é construído pela função withSafety, que recebe a função insegura e um onError que registra 'Unable to convert GenAI span attributes' — `js/packages/openinference-genai/src/index.ts` · `withSafety`
✗ Existem instrumentadores Go para OpenAI e Anthropic com suporte a SSE e à API de Responses, com testes unitários próprios — `go/openinference-instrumentation-openai-go/responses.go` · `responses_test.go`
✗ Há pacote Go de convenções semânticas com atributos, enums e indexadores — `go/openinference-semantic-conventions/attributes.go` · `indexers.go`
✗ Instrumentação Java por anotações (@LLM, @Tool, @Chain) com mapeamento de spans — `java/instrumentation/openinference-instrumentation-annotation/src/main/java/com/arize/instrumentation/annotation/SpanMapping.java` · `SpanHelper`
✗ Infraestrutura de CI pesada com workflows de triagem e revisão por agentes Claude/Factory (docs/agentes, não código de produto) — `.github/workflows/claude-issue-triage.yml` · `factory-triage.yml`

### asaferdman23/founder-toolkit — descartar

- Código: 33 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código executável (0 bytes de código em qualquer linguagem); são apenas arquivos Markdown e JSON de configuração — `README.md` · `nenhum trecho de código fornecido (resumo informa 'nenhum arquivo de código encontrado')`
✗ É um plugin/marketplace do Claude (pasta .claude-plugin com plugin.json e marketplace.json), não uma biblioteca ou ferramenta Rust — `.claude-plugin/plugin.json` · `plugin.json (apenas nome do arquivo; nenhum trecho de conteúdo disponível)`
✗ Os 'comandos' são prompts em Markdown para cofundador de negócio: GTM, mercado, pitch e ROI — `commands/cofounder.md` · `nenhum símbolo de código (Markdown)`
✗ As skills são guias de conteúdo em Markdown, ex. estratégia de conteúdo e playbooks de plataforma para marketing — `skills/social-marketing/platform-playbooks.md` · `nenhum símbolo de código (Markdown)`
✗ Há uma página web estática (index.html) e arquivo CNAME, indicando site de divulgação, não biblioteca — `index.html` · `nenhum símbolo de código disponível`

### aspi6246/claude-code-skills-for-academics — descartar

- Código: 36 arquivos, 10 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: 
- Já no plano: não

✓ Único código real do repositório é um script Python que compila .tex com pdflatex duas vezes e extrai erros e avisos do log por regex — `beamer-check/scripts/beamer_check.py` · `compile_tex`
✓ Extrai diagnósticos de layout (overfull/underfull hbox e vbox) do log LaTeX com expressões regulares — `beamer-check/scripts/beamer_check.py` · `compile_tex`
✓ Renderiza páginas do PDF em PNG usando pdftoppm com fallback para ImageMagick convert — `beamer-check/scripts/beamer_check.py` · `render_slides`
✓ Conta páginas do PDF via pdfinfo com fallback para pdftk — `beamer-check/scripts/beamer_check.py` · `count_pdf_pages`
✓ Gera resumo estruturado de diagnósticos de compilação em JSON — `beamer-check/scripts/beamer_check.py` · `main`
✗ Demais 35 arquivos são SKILL.md, referências em Markdown, preâmbulo .tex e um PDF de apresentação, sem código executável — `paper-editor/SKILL.md` · `SKILL.md`

### astravueorg/astravue-mcp-server — descartar

- Código: 26 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada. Não há código reaproveitável; no máximo as skills em Markdown poderiam inspirar textos, mas o plano já cobre skills (37.12) e servidor MCP (27A/37.16).
- Já no plano: não (servidor MCP e skills já cobertos por 27A, 37.12 e 37.16; nada aqui adiciona)

✗ Não há nenhum arquivo de código fonte na árvore; os 26 arquivos são .md, .json, .yml e imagens, com 0 bytes de código em qualquer linguagem — `server.json` · `server.json (metadados, sem código)`
✗ É um pacote de plugin distribuído via marketplaces (Claude, Cursor, Gemini), não um servidor implementado — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills são apenas instruções em Markdown (planejamento de sprint, relatório de status, triagem), sem lógica executável — `skills/sprint-planning/SKILL.md` · `SKILL.md`
✗ O servidor MCP provavelmente é executado via configuração externa declarada em .mcp.json, sem implementação neste repositório — `.mcp.json` · `.mcp.json`
✗ README/docs e CHANGELOG dominam o repositório; não há src/, nem Cargo.toml, nem testes — `README.md` · `README.md`
✗ Único workflow de CI/CD é de release de empacotamento do plugin, não de build/teste de código — `.github/workflows/release.yml` · `release.yml`

### astro-han/claude-lens — descartar

- Código: 17 arquivos, 46 KB; linguagens: sh 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um plugin de barra de status terminal específico do Claude Code, sem gateway, execução ou integração que o zylos possa reutilizar; no máximo inspiração cosmética para uma barra de status (37.22), já coberta.
- Já no plano: não (e nada a acrescentar; barra de status já citada em 37.22)

✓ Script de statusline que formata duas linhas com modelo, janela de contexto, esforço, branch, custo e uso de cota 5h/7d lido do stdin via jq — `claude-pace.sh` · `_collect_git_info`
✓ Cache descartável de metadados do git em diretório XDG seguro, com validação de posse, antissymlink e TTL de 5s — `claude-pace.sh` · `_cache_dir_ok`
✓ Cálculo de delta de ritmo (overspend/underspend) comparando uso contra janela e tempo restante até o reset — `claude-pace.sh` · `_usage`
✓ Recalcula percentual de contexto contra janela de auto-compactação (env CLAUDE_CODE_AUTO_COMPACT_WINDOW ou settings) e clamp em 100% — `claude-pace.sh` · `ACW`
✓ Instalador Node de um passo que copia o script para ~/.claude e faz merge atômico (tmp+rename) do statusLine no settings.json; bloqueado no Windows — `npm/cli.js` · `statusLine`
✓ Suíte de regressão em Bash com asserções de alinhamento de linha e testes de injeção via cache de branch/aritmética — `test.sh` · `assert_line_match`
✗ Decisão documentada de remover cache de cota (caiu para leitura em tempo real do stdin), indicando projeto puramente de exibição — `docs/decisions/2026-05-20-quota-cache-removal.md` · `quota-cache-removal`

### avectats7/clever-comebacks — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código, apenas 13 arquivos de documentação e configuração — `README.md` · `SKILL.md`
✗ Estrutura de plugin do Claude Code com manifestos JSON de marketplace, não um crate Rust — `.claude-plugin/marketplace.json` · `plugin.json`
✗ Único conteúdo funcional é uma skill em Markdown para gerar 'comebacks' (respostas humorísticas) — `skills/clever-comebacks/SKILL.md` · `SKILL.md`
✗ Arquivo llms.txt para consumo por LLMs, não lógica de inferência ou modelos — `llms.txt` · `llms.txt`
✗ Configurações de segurança de repo (gitleaks, pre-commit, workflow de segurança) sem relação com agentes — `.github/workflows/security.yml` · `security.yml`

### aws-solutions-library-samples/guidance-for-claude-code-with-amazon-bedrock — descartar

- Código: 652 arquivos, 239 KB; linguagens: py 49 arq., go 39 arq., sh 4 arq., ps1 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de referências conceituais: a ideia de cotas de tokens/custo por usuário (análoga ao 16.7) e cabeçalhos de identidade para rastro OTEL. O código em si é Python + CloudFormation acoplado à AWS, sem valor direto em Rust.
- Já no plano: não

✓ CLI de credenciais que faz login OIDC multi-provedor (Okta, Auth0, Azure, Cognito, Google, genérico) com callback OAuth em porta local e travamento por porta entre processos — `source/credential_provider/__main__.py` · `MultiProviderAuth`
✓ Helper OTEL que extrai atributos de usuário de JWT/ARN da AWS e injeta cabeçalhos para atribuição de custo no collector — `source/otel_helper/__main__.py` · `extract_user_info`
✓ Servidor de bootstrap device-code (RFC 8628) em Lambda, com troca de token e consumo atômico para evitar emissão dupla — `deployment/infrastructure/lambda-functions/bootstrap_device_code/index.py` · `handle_oauth_token`
✓ Lambda que valida Bearer JWT contra JWKS do IdP e devolve configuração por usuário para o cliente — `deployment/infrastructure/lambda-functions/bootstrap_server/index.py` · `_validate_token`
✓ Verificação de quota em tempo real (limites diários/mensais de tokens e de custo em USD) antes de emitir credenciais, com modos block/alert e falha fechada — `deployment/infrastructure/lambda-functions/quota_check/index.py` · `lambda_handler`
✓ Coleta de uso via PromQL com assinatura SigV4 e cálculo de custo por tipo de token (cache_read/cache_write) — `deployment/infrastructure/lambda-functions/quota_monitor/index.py` · `fetch_usage_from_promql`
✗ Grande parte do repositório é scaffolding de plugins/skills em Markdown para o Claude Code (agentes, comandos, hooks), não código executável do zylos — `assets/claude-code-plugins/plugins/security/hooks/fail_closed_gates.json` · `fail_closed_gates`

### azmaldev/free-claude-code — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O resumo indica 'nenhum arquivo de código encontrado' nos trechos centrais, ou seja, só documentação/diagrama — `assets/architecture.svg` · `svg`
✓ Licença do projeto é MIT, mas protege apenas documentação, não código executável — `LICENSE` · `MIT`
✗ A árvore do repositório contém apenas três arquivos: LICENSE, README.md e assets/architecture.svg, sem nenhum arquivo de código — `README.md` · `free-claude-code`
✗ A contagem de linguagens em bytes de código é 'nenhuma', confirmando ausência de implementação — `README.md` · `free-claude-code`

### beee003/vynn-mcp — descartar

- Código: 18 arquivos, 22 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (só uma LICENSE dentro de submissions/, não na raiz))
- Serve ao zylos: nada
- Já no plano: sim: servidor/ferramentas MCP (27.1-27.6), agendamento (32.7, 34.12) e workflows/fluxos (21.4, F31) já cobrem tudo isso no zylos

✓ Servidor MCP construído com FastMCP que registra ferramentas como wrappers de endpoints HTTP remotos — `vynn_mcp/server.py` · `FastMCP`
✓ Funções genéricas de requisição HTTP (GET/POST/PUT/DELETE) com httpx e Bearer token de API externa — `vynn_mcp/server.py` · `_post`
✓ Ferramenta que executa workflow remoto enviando input e formatando resultados de passos — `vynn_mcp/server.py` · `run_workflow`
✓ Ferramenta de otimização de prompt que delega a análise a um endpoint /optimize-prompt do serviço externo — `vynn_mcp/server.py` · `optimize_prompt`
✓ Agendamento de workflow via cron enviado ao serviço remoto (não executa localmente) — `vynn_mcp/server.py` · `set_schedule`
✓ Leitura de chave de API de variáveis de ambiente ou de ~/.vynn/config.json — `vynn_mcp/server.py` · `_vynn_key`
✗ Grande parte do repositório é material de submissão a diretórios/markets, não código — `submissions/claude-market/vynn/mcp-servers/vynn.json` · `vynn.json`

### benedixx/claude-rfc — descartar

- Código: 19 arquivos, 12 KB; linguagens: sh 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada de código: é um prompt-pack de RFC para o Claude Code. No máximo a ideia de 'modo de rascunho exploratório' já é coberta pelo laço de governança/aprovação do zylos.
- Já no plano: não

✓ Hook que injeta um bloco de regras de 'modo RFC' no contexto do agente quando um arquivo de estado ativo existe — `hooks/rfc-enforcer.sh` · `RFC_ACTIVE`
✓ Script que aprova automaticamente comandos Bash apenas se corresponderem a scripts do próprio plugin — `scripts/approve-rfc-bash.sh` · `permissionDecision`
✓ Script de aprovação PreToolUse que só permite escrita em arquivos rfc-*.md — `scripts/approve-rfc-write.sh` · `file_path`
✓ Cria arquivo de estado (.rfc-state) e um markdown de sessão com template de RFC de 8 seções — `scripts/start-rfc-session.sh` · `ALL_SECTIONS`
✓ Gera rascunho limpando placeholders e conta opções/perguntas abertas só para avisar, nunca bloquear — `scripts/generate-rfc-draft.sh` · `WARN_FEW_OPTIONS`
✓ Encerra sessão removendo o arquivo de estado e ecoando variáveis — `scripts/end-rfc-session.sh` · `ENDED`
✓ Slash commands são apenas arquivos markdown de instrução, não código — `commands/start.md` · `rfc`

### benjaroy/riff — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore não contém nenhum arquivo de código (bytes de código: nenhuma); só JSON de manifesto de plugin e arquivos SKILL.md/base.md em Markdown — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ O conteúdo do repositório são instruções/texto de prompts de skills de escrita e edição, não há trecho de código central resumido — `README.md` · `README.md`
✗ Cada skill é definida apenas por um SKILL.md, o que confirma ausência de implementação — `riff/skills/riff/SKILL.md` · `SKILL.md`
✗ A estrutura segue o formato de plugin do Claude Code (.claude-plugin/plugin.json), não de biblioteca Rust — `riff/.claude-plugin/plugin.json` · `plugin.json`
✗ Não há src/, Cargo.toml, binários ou testes na árvore de 15 arquivos — `riff/base.md` · `base.md`

### berriai/litellm — descartar

- Código: 17446 arquivos, 592 KB; linguagens: py 3768 arq., rs 1429 arq., tsx 1136 arq., ts 718 arq., go 57 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de referência de design: o zylos já tem gateway próprio (F18) e A2A/ACP planejados (F27.17-27.19). A ideia de race entre provedores e cache semântico pode inspirar itens de F25.2 e F22, mas o código é Python e server-first, não reutilizável direto.
- Já no plano: 18.5, 27.17, 27.18, 27.19, F28A, F22

✓ Router com balanceamento, retries, fallbacks e cooldown entre deployments, com núcleo em Rust delegado via RouterCore — `litellm/router.py` · `Router`
✓ Implementação cliente do protocolo A2A com resolver de agent card e streaming — `litellm/a2a_protocol/main.py` · `_send_message`
✓ Ponte de A2A para providers como Langflow e Bedrock AgentCore via completion bridge — `litellm/a2a_protocol/litellm_completion_bridge/handler.py` · `A2ACompletionBridgeHandler`
✓ Camada de caching múltipla (Redis, semântica Qdrant, S3, in-memory) para respostas de LLM — `litellm/caching/caching_handler.py` · `caching_handler`
✓ API de Assistants compatível com OpenAI e Azure com resolução de timeout por provider — `litellm/assistants/main.py` · `get_assistants`
✓ Batch completion paralelo com ThreadPoolExecutor e race de modelos (primeira resposta vence) — `litellm/batch_completion/main.py` · `batch_completion_models`
✓ CLI que serve o proxy como cliente HTTP fino com workers uvicorn — `litellm/cli/main.py` · `proxy_worker_app`
✓ Suporte a Batches API de vários providers (OpenAI, Azure, Bedrock, Vertex, xAI) — `litellm/batches/main.py` · `create_batch`

### branded-mayhem-collective-llc/humanize-kit — descartar

- Código: 25 arquivos, 42 KB; linguagens: py 6 arq., sh 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Analisador de voz que conta pontuação (em dash, parênteses, reticências) e sugere teto de em dashes no perfil — `engine/analyzer.py` · `analyze_punctuation`
✓ Compõe um perfil de voz a partir de amostras de texto do usuário (ritmo, vocabulário, aberturas/fechamentos) — `engine/analyzer.py` · `build_profile`
✓ Renderizador que preenche placeholders {{...}} em templates Markdown de skill com os dados do perfil — `engine/renderer.py` · `render_skill`
✓ Pós-processador que substitui em dashes por outros dispositivos de pontuação, com contexto classificado (pivot/elaboration) — `skills/voice-profiler/scripts/de_emdash.py` · `de_emdash`
✓ Raspador opcional de URL para coletar amostras de escrita, com degradação graciosa se requests/bs4 ausentes — `engine/scraper.py` · `scrape_url`
✓ Assistente de instalação CLI interativo que coleta amostras, analisa e instala skills no Claude Code/Desktop — `install.py` · `generate_and_install`
✓ Function Supabase (Deno) que registra e-mails de inscrição — captura de leads, não funcionalidade de agente — `supabase/functions/humanize-signup/index.ts` · `serve`
✗ Hook de sessão que apenas avisa quando ~/.claude/voice-profile.md não existe — `scripts/check-voice-profile.sh` · `check-voice-profile.sh`

### browser-act/claude-code-browser-act — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. O zylos já tem plano próprio de skills (34.8, 34.9, 37.12) e de automação de navegador (34.6, 35.9) com código real; aqui só há prompts em Markdown que poderiam, no máximo, inspirar redação de skills, o que o plano não precisa deste repositório para fazer.
- Já no plano: 34.6, 34.8, 34.9, 35.9, 37.12 já cobrem skills, navegação e rotina por demonstração

✓ Há uma segunda skill ('forge') também só em Markdown, com referências de exploração/extração como texto — `plugins/browser-act/skills/browser-act-skill-forge/SKILL.md` · `exploration_extraction.md`
✗ O repositório contém apenas 10 arquivos, com zero bytes de código em qualquer linguagem de programação — `README.md` · `SKILL.md`
✗ O conteúdo é um plugin para o marketplace do Claude Code, definido só por JSON de metadados, não por código — `.claude-plugin/marketplace.json` · `plugin.json`
✗ Há uma skill de navegador em formato de documento de instruções (SKILL.md), sem implementação — `plugins/browser-act/skills/browser-act/SKILL.md` · `SKILL.md`
✗ As referências são templates de saída em Markdown, não mecanismos reutilizáveis — `plugins/browser-act/skills/browser-act-skill-forge/references/output_template.md` · `output_template.md`
✗ Não há código real: o resumo indica 'nenhum arquivo de código encontrado' e tamanho de 0 KB de código — `LICENSE` · `LICENSE`

### cabelo/multicortex-exo — descartar

- Código: 2434 arquivos, 317 KB; linguagens: sh 68 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (conteúdo herda cabeçalhos de copyright da SUSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts de configuração de imagem KIWI do openSUSE que ativam os serviços sshd, ollama e multicortex-chat-ui no boot — `suse/x86_64/suse-leap-15.6-JeOS/config.sh` · `suseInsertService`
✓ Permissão do diretório de dados do Ollama na imagem, confirmando que o único componente de inferência é o binário empacotado do Ollama — `suse/x86_64/suse-leap-15.6-JeOS/config.sh` · `chown`
✓ Funções genéricas de boot do linuxrc/preinit do KIWI (montagem, partição, splash, tratamento de exceção), herdadas do openSUSE Build-Service — `custom_boot/functions.sh` · `systemException`
✓ Script de firstboot que só ajusta temas e favoritos do GNOME na imagem — `suse/x86_64/suse-leap-15.6-JeOS/firstboot_scripts/config.sh` · `gsettings`
✓ Templates oemboot para SLES/leap reutilizados verbatim do projeto KIWI (config.sh e images.sh idênticos entre versões) — `custom_boot/arch/arm/oemboot/suse-SLES15/images.sh` · `suseStripKernel`
✗ Dezenas de arquivos de tradução kiwi.mo copiados do template SUSE, sem código próprio — `custom_boot/arch/arm/oemboot/suse-SLES12/root/usr/share/locale/pt_BR/LC_MESSAGES/kiwi.mo` · `baseStripTranslations`

### carsxe/carsxe-claude-plugin — descartar

- Código: 38 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com 38 arquivos, todos .md/.json, sem bytes de código em nenhuma linguagem de programação — `README.md` · `CarsXE`
✓ Estrutura de plugin Claude Code: manifest de plugin em JSON sem lógica — `carsxe/.claude-plugin/plugin.json` · `plugin`
✓ Comandos em Markdown apenas com instruções de prompt para chamar endpoints da API CarsXE — `carsxe/commands/plateocr.md` · `plateocr`
✓ Skills em Markdown com instruções de decodificação de VIN/placa via API externa, sem implementação — `carsxe/skills/plate-decoder/SKILL.md` · `plate-decoder`
✓ Domínio inteiro restrito a dados veiculares (histórico, recalls, valor de mercado, OBD), fora do escopo do zylos — `carsxe/commands/recalls.md` · `recalls`
✗ Arquivo de marketplace do Claude Code listando plugins — `.claude-plugin/marketplace.json` · `marketplace`
✗ Não há crates Rust, funções, structs ou qualquer mecanismo executável em nenhum trecho — `CLAUDE.md` · `CLAUDE`

### cheriftj/c4-model-skill — descartar

- Código: 37 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A skill central é um documento de instruções em Markdown, não código — `skills/c4-model/SKILL.md` · `c4-model`
✓ Comandos são prompts em Markdown para o Claude Code — `commands/design.md` · `design.md`
✗ Repositório sem bytes de código em nenhuma linguagem; todos os 37 arquivos são Markdown, JSON de marketplace ou shell de teste — `README.md` · `SKILL.md`
✗ Modos da skill são arquivos de prompt (design, review, prose, code) — `skills/c4-model/mode-design.md` · `mode-design`
✗ Testes são scripts bash que rodam prompts contra fixtures de texto, sem lógica reaproveitável — `tests/claude-code/test-c4-model.sh` · `run-skill-tests.sh`
✗ Sintaxe de diagramas C4 é documentação de Mermaid, não renderizador — `skills/c4-model/mermaid-c4-syntax.md` · `mermaid-c4-syntax`
✗ CI apenas lint/build de docs, sem código compilável — `.github/workflows/ci.yml` · `ci.yml`

### chflame163/comfyui_layerstyle — descartar

- Código: 517 arquivos, 57 KB; linguagens: py 141 arq., js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Carrega dinamicamente todos os .py da pasta py e funde seus NODE_CLASS_MAPPINGS para registrar nós do ComfyUI — `__init__.py` · `NODE_CLASS_MAPPINGS`
✓ Nó que adiciona granulado a imagens via tensor/PIL, retornando IMAGE — `py/add_grain.py` · `AddGrain`
✓ Nó pass-through de tipo Any que apenas repassa a entrada — `py/any_rerouter.py` · `LS_AnyRerouter`
✓ Nó que seleciona imagens/máscaras de um lote por índices extraídos de string — `py/batch_selector.py` · `BatchSelector`
✓ Widgets customizados de canvas (BBOX, COLOR) desenhados com LiteGraph para o editor do ComfyUI — `js/dz_mtb_widgets.js` · `DZWidgets`
✓ Parser de cores CSS (hex, rgb, hsl, nomes) usado pelos widgets de cor — `js/dz_parse-css.js` · `parseCSSColor`
✓ Extensão de front-end que só colore nós por prefixo de classe (LayerStyle:, LayerColor:, etc.) — `js/dz_node_palette.js` · `nodeCreated`
✓ Utilitários compartilhados de widgets do editor (ocultar/convertar widget, conexão dinâmica) — `js/dz_comfy_shared.js` · `hideWidget`

### chrisohalloran/elixir-expert-lsp — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum código executável (bytes de código: nenhuma) — `README.md` · `nenhum`
✗ Manifesto de plugin do Claude (não é biblioteca nem servidor LSP) — `.claude-plugin/plugin.json` · `nenhum`
✗ Configuração de LSP genérica em JSON, não implementação — `.lsp.json` · `nenhum`
✗ Único conteúdo funcional é um skill de setup em Markdown — `skills/setup/SKILL.md` · `nenhum`
✗ Licença MIT definida em LICENSE — `LICENSE` · `nenhum`

### cloudai-x/threejs-skills — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore tem 15 arquivos, todos LICENSE, README.md e SKILL.md em pastas de skills temáticas de Three.js — `README.md` · `threejs-skills`
✓ Nenhum byte de código em nenhuma linguagem (Linguagens: nenhuma) — `README.md` · `threejs-skills`
✓ Skills cobrem fundamentos, geometria, materiais, luzes, shaders, performance, loaders, animação, pós-processamento, R3F, pipeline de assets, interação e texturas — `skills/threejs-fundamentals/SKILL.md` · `threejs-fundamentals`
✓ Não há trechos de código central: o relatório indica '(nenhum arquivo de código encontrado)' — `README.md` · `threejs-skills`
✓ Licença MIT presente — `LICENSE` · `MIT`
✓ É material didático/referência para Three.js, não biblioteca nem mecanismo executável — `skills/threejs-performance/SKILL.md` · `threejs-performance`

### codefather-labs/claude-telegram-voice-control — descartar

- Código: 11 arquivos, 49 KB; linguagens: ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Apenas referência de design para o 15.8 (aprovacão pelo Telegram): pareamento com código expirável, portão de saída simétrico ao de entrada e permissão por código na resposta. Nada aproveitável em código (é TypeScript/Bun + grammy, arquitetura muito diferente do zylos).
- Já no plano: 15.8 (Aprovação fora do cockpit — Telegram), F15, F16 (identidade)

✓ Servidor MCP autocontido que expõe ferramentas de canal Telegram via transporte stdio do SDK oficial de MCP — `server.ts` · `StdioServerTransport`
✓ Controle de acesso por pareamento: mensagem de remetente desconhecido gera código de 6 hex com expiração de 1h e limite de 3 pendentes — `server.ts` · `gate`
✓ Permissão por resposta com código de 5 letras (padrão do channelPermissions do Claude Code), validada por regex — `server.ts` · `PERMISSION_REPLY_RE`
✓ Persistência de estado de acesso em access.json com gravação atômica (tmp + rename) e permissão 0o600 — `server.ts` · `saveAccess`
✓ Proteção contra exfiltração: impede envio de arquivos do próprio estado do canal, exceto a inbox — `server.ts` · `assertSendable`
✓ Portão de saída simétrico: respostas e reações só podem ir a chats que o portão de entrada permitiria — `server.ts` · `assertAllowedChat`
✓ Política de grupos com exigência de menção, padrões extras de menção e menção implícita por resposta — `server.ts` · `isMentioned`
✓ Gerenciamento de sessão único por token: detecta e mata poller órfão via PID file antes de iniciar o polling — `server.ts` · `PID_FILE`
✓ Modo estático que congela o acesso na inicialização e degrada pareamento para allowlist com aviso — `server.ts` · `BOOT_ACCESS`

### codestoryai/aide — descartar

- Código: 8402 arquivos, 140 KB; linguagens: ts 4402 arq., js 95 arq., rs 68 arq., sh 41 arq., ps1 5 arq.; licença detectada: AGPL (modelo: AGPL (com trechos herdados sob licença MIT da Microsoft))
- Serve ao zylos: Nada diretamente: é um editor completo em TypeScript/Electron, não componentes de inferência, gateway, MCP ou agentes. No máximo referência arquitetural para o app desktop Tauri (F19), que o plano já cobre.
- Já no plano: não (o tema 'INFERENCIA_E_MODELOS' já está coberto por F28A/27.13, e o desktop por F19)

✓ O projeto é o aplicativo VS Code: entrypoint Electron que configura sandbox, NLS e carrega o processo principal — `src/main.ts` · `onReady`
✓ Processo principal do Electron monta serviços (arquivos, storage, perfis, IPC) e instância única com lockfile — `src/vs/code/electron-main/main.ts` · `CodeMain`
✓ Classe da aplicação principal registra IPC, janelas, atualizações e telemetria por plataforma — `src/vs/code/electron-main/app.ts` · `CodeApplication`
✓ CLI do editor gerencia extensões, escrita de arquivos e spawn do binário de tunnel em Rust — `src/vs/code/node/cli.ts` · `main`
✓ CLI bootstrap que apenas resolve NLS e importa o servidor Node do editor — `src/cli.ts` · `configurePortable`
✓ Estrutura interna de observáveis do editor (reactividade da UI, não de agentes/modelos) — `src/vs/base/common/observableInternal/index.ts` · `autorun`
✓ Grafo genérico utilitário usado para diagnóstico de dependências internas — `src/vs/platform/instantiation/common/graph.ts` · `Graph`

### colinhacks/zod — descartar

- Código: 746 arquivos, 15 KB; linguagens: ts 260 arq., mjs 4 arq., js 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de validação de esquemas em TypeScript com parse síncrono e assíncrono e exportação de `z` como default — `packages/zod/src/index.ts` · `z`
✓ Núcleo do motor de esquemas usa fábrica `$constructor` com instalação de traits em protótipos e `NEVER` como sentinela — `packages/zod/src/v4/core/core.ts` · `$constructor`
✓ Configuração global via `globalThis` com opções como `localeError` e modo `jitless` para ambientes sem eval — `packages/zod/src/v4/core/core.ts` · `$ZodConfig`
✓ Erros tipados próprios como `$ZodAsyncError` e `$ZodEncodeError` para parse assíncrono e encode unidirecional — `packages/zod/src/v4/core/core.ts` · `$ZodAsyncError`
✓ Suite extensa de benchmarks de validação (datetime, union, string, object, realworld) rodada com `Benchmark.Suite` — `packages/zod/src/v3/benchmarks/index.ts` · `suites`
✓ Teste de resolução de subpath imports (zod/v3, v4, mini, locales) validando `safeParse` com mensagens localizadas — `packages/resolution/src/index.ts` · `safeParse`
✗ Benchmarks de memória dedicados (leaks, footprint, throughput) apenas medem desempenho do próprio Zod — `packages/bench/memory/leaks.ts` · `snapshot`

### comfyanonymous/comfyui — descartar

- Código: 1378 arquivos, 160 KB; linguagens: py 923 arq., sh 1 arq.; licença detectada: GPL (modelo: GPL-3.0 (incompatível com uso proprietário do zylos))
- Serve ao zylos: Nada diretamente: é inferência de difusão em Python, não agentes Rust. No máximo inspiração conceptual no contrato de host de agente (agent_host.py) e no grafo de execução com cache, mas o plano (F27, F30, F31) já cobre esses mecanismos em outra arquitetura.
- Já no plano: não

✓ Servidor aiohttp com fila de jobs de execução, middleware de CORS/origin-only e WebSocket para eventos — `server.py` · `PromptServer`
✓ Execução de grafo DAG com ordenação topológica, cache de nós e blocos externos — `comfy_execution/graph.py` · `ExecutionList`
✓ Host de agente opcional carregado via entry point 'comfyui.agent' v1, montando rotas no app do servidor — `app/agent_host.py` · `load`
✓ Governança de módulos customizados com recusa de pacotes no prestartup — `main.py` · `governance`
✓ Exportação de assets por job em zip com chave de idempotência e estratégias de nomeação — `app/asset_export.py` · `ExportRequest`
✓ Configurações por usuário persistidas em JSON via rotas HTTP — `app/app_settings.py` · `AppSettings`
✓ Gestão de assets com scanner, hashing e banco via alembic — `app/assets/manager.py` · `AssetManager`

### comment-io/claude-code-plugin — descartar

- Código: 15 arquivos, 86 KB; linguagens: sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Runtime em shell que exige um host específico e aborta se não for claude-code ou codex — `runtime/lib.sh` · `cio_die`
✓ Estado local criado com permissões rigorosas (dir 700, arquivo 600, checagem de dono, links e ACL) em XDG_STATE_HOME ou Application Support — `runtime/lib.sh` · `cio_state_root`
✓ Escrita atômica de arquivos de estado com O_EXCL, chmod 600 e revalidação após mover — `runtime/lib.sh` · `cio_atomic_write`
✓ Lock de diretório com dono PID, quebra de lock de processo morto e limite de tentativas — `runtime/lib.sh` · `cio_lock`
✓ Cliente HTTP via curl com configuração forçada a https, sem redireciono, token bearer de credencial local — `runtime/lib.sh` · `cio_curl`
✓ Recebe e liquida itens de trabalho do serviço remoto com lotes, acks parciais e liberação de IDs — `runtime/listener.sh` · `receive_work`
✓ Confirma itens de trabalho contra /agents/me/work/complete em pedaços de até 50 IDs — `runtime/listener.sh` · `complete_work`
✓ Integração como hook do Claude Code repassando para o listener — `runtime/host.sh` · `cio_host_hook`

### compvis/latent-diffusion — descartar

- Código: 116 arquivos, 54 KB; linguagens: py 38 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Treino com PyTorch Lightning: parser de CLI, DataModule e callbacks de checkpoint/logging de imagens — `main.py` · `DataModuleFromConfig`
✓ Instanciação genérica de classes a partir de config YAML (target/params) por importlib — `ldm/util.py` · `instantiate_from_config`
✓ Agendadores de taxa de aprendizado warm-up + cosseno/linear por ciclos — `ldm/lr_scheduler.py` · `LambdaWarmUpCosineScheduler2`
✓ Amostragem DDIM para inpainting com máscara, decodificando o estágio latente — `scripts/inpaint.py` · `DDIMSampler`
✓ Pipeline convolucional de amostragem com split de entrada em patches (super-resolução) — `notebook_helpers.py` · `make_convolutional_sample`
✓ Modelos de difusão e autoencoders implementados em módulos PyTorch dedicados — `ldm/models/diffusion/ddpm.py` · `DDPM`
✓ Scripts de shell apenas baixam checkpoints zipados de servidor externo — `scripts/download_models.sh` · `wget`
✗ Recuperação aumentada por busca de vizinhos para geração de imagens (kNN sobre embeddings) — `scripts/knn2img.py` · `knn2img`

### containers/ramalama — descartar

- Código: 572 arquivos, 94 KB; linguagens: py 116 arq., sh 24 arq., ts 2 arq., tsx 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F28A (28.1-28.6 provedores locais: Ollama, vLLM, llama.cpp), F22 (RAG local com ONNX/sqlite-vec), F17 (execução em sandbox) e 34.17b (detecção de hardware) já cobrem o espaço de inferência local e RAG; o diferencial do ramalama (empacotar modelos como imagens OCI) contradiz a direção do zylos de executar sem Docker

✓ CLI Python completa que gerencia modelos via argumentos e delega a execução a engines de contêiner (Podman/Docker) — `ramalama/cli.py` · `parse_args_from_cmd`
✓ Engine de contêiner em Python que monta argumentos de 'podman run'/'docker run', incluindo opções de GPU (CUDA, ROCm, MUSA) e drop de capacidades — `ramalama/engine.py` · `BaseEngine`
✓ RAG via contêineres: converte documentos em banco vetorial Qdrant empacotado como imagem OCI, com chunking e modelo de caption de imagens — `ramalama/plugins/runtimes/inference/rag/cli.py` · `register_rag_subcommand`
✓ Servidor Flask que espelha a API do Hugging Face localmente para servir arquivos de modelo (GGUF) à CI, com indexação por SHA-256 — `container-images/hfmirror/server.py` · `load_or_build_index`
✓ Plugin de runtimes de inferência carregados dinamicamente (get_all_runtimes/get_runtime) sincronizando configuração entre CLI e runtime — `ramalama/cli.py` · `get_runtime`
✓ Grande parte do repositório é CI/Tekton/Containers/docs, não lógica de produto; só 2 arquivos TS/TSX e são o site Docusaurus — `docsite/src/pages/index.tsx` · `Home`

### continual-intelligence/seal — descartar

- Código: 266 arquivos, 78 KB; linguagens: py 47 arq., sh 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de inferência local com vLLM que monta SamplingParams e LoRARequest e itera engine.step() para processar lotes de prompts — `few-shot/inference/engine.py` · `initialize_engine`
✓ Fine-tuning LoRA via HuggingFace Trainer sobre casos corretos, com merge_and_unload e salvamento do modelo — `few-shot/BC-self-edit.py` · `create_dataset`
✓ Pipeline de avaliação de self-edits que representa tarefas ARC em texto (formatadores GPTTextMessageRepresenterV2 etc.), roda vLLM e faz votação das saídas — `few-shot/eval-self-edits.py` · `process_requests`
✓ Geração de submissões ARC lendo tarefas de JSON, aplicando aumentadores (Flip, Rotate, Transpose) e voto por moda — `few-shot/self-edit.py` · `read_tasks_from_single_file`
✓ Self-QA/geração de dados sintéticos para SFT de conhecimento (EM_SFT) com prompts alternativos (cot, rewrite, entigraph) — `general-knowledge/src/data_generation/make_squad_data_entigraph.py` · `make_squad_data_entigraph`
✓ Treino SFT com DeepSpeed stage 3 (config JSON de treinamento de modelo) — `general-knowledge/src/EM/train_SFT.py` · `train_SFT`
✓ Servidores internos de test-time training/generative adapter chamados por scripts shell de experimento — `general-knowledge/src/inner/GA_server.py` · `GA_server`
✓ Queries/ranking de adapter generativo avaliadas em JSONs de treino/validação (resultados de experimento, não biblioteca) — `general-knowledge/src/query/CPT_GA.py` · `CPT_GA`

### corememapp/claude-plugin — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém 10 arquivos e nenhuma linguagem de código (bytes de código: nenhuma); os trechos centrais retornam 'nenhum arquivo de código encontrado' — `README.md` · `plugin`
✓ Skills são arquivos Markdown instrucionais, não código — `plugin/skills/create/SKILL.md` · `create`
✓ Skill de recall/lista em Markdown, sem funções — `plugin/skills/recall/SKILL.md` · `recall`
✗ Há manifesto de plugin de marketplace, arquivo de configuração, não lógica — `.claude-plugin/marketplace.json` · `.claude-plugin`
✗ Configuração de servidor MCP do plugin é só declaração, sem implementação — `plugin/.mcp.json` · `plugin`
✗ Licença MIT no repositório — `LICENSE` · `LICENSE`

### cortexlabs/cortex — descartar

- Código: 702 arquivos, 40 KB; linguagens: go 328 arq., py 22 arq., sh 15 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor proxy reverso com circuit breaker de concorrência e fila limitada para tráfego em tempo real — `cmd/proxy/main.go` · `NewBreaker`
✓ Autoscaler que reage a informers de Istio/Kubernetes e consulta Prometheus para escalar APIs realtime e async — `cmd/autoscaler/main.go` · `NewRealtimeScaler`
✓ Consumidor de filas SQS com handlers distintos para APIs batch e async — `cmd/dequeuer/main.go` · `NewSQSDequeuer`
✓ Gateway HTTP async que grava cargas de trabalho em S3 e expõe POST/GET por id — `cmd/async-gateway/main.go` · `NewService`
✓ Operador com rotas autenticadas de deploy/refresh/delete/logs sobre deployments Kubernetes — `cmd/operator/main.go` · `AWSAuthMiddleware`
✓ CLI em Go com cobra para deploy/describe/logs de clusters Cortex — `cli/cmd/root.go` · `Execute`
✗ Controlador Kubernetes de BatchJob via CRDs e controller-runtime — `pkg/crds/controllers/batch/batchjob_controller.go` · `batchjob_controller`

### cqh4046/prisma-traice — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas imagens, LICENSE e README, sem nenhum arquivo de código — `README.md` · `PRISMA-trAIce`
✗ Nenhum arquivo de código-fonte encontrado no resumo — `PRISMA-trAIce_flow_diagram.png` · `PRISMA-trAIce_flow_diagram`
✗ Tamanho total do repositório é 0 KB e bytes de código: nenhuma — `PRISMA-trAIce.webp` · `PRISMA-trAIce`

### dagovalsusa/claude-flutter-skills — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas .claude-plugin/plugin.json, LICENSE, README.md e diretórios skills/ com arquivos SKILL.md e docs Markdown; nenhum arquivo .rs, .py, .ts ou de build — `README.md` · `README`
✗ Relatório de linguagens indica 'nenhuma' linguagem com bytes de código e tamanho total 0 KB, confirmando ausência de código executável — `LICENSE` · `LICENSE`
✗ As skills são específicas de Flutter/Dart (flutter-dev, flutter-feature, flutter-game, flutter-model, flutter-provider, flutter-screen, flutter-test), domínio alheio ao stack Rust do zylos — `skills/flutter-game/SKILL.md` · `SKILL.md`
✗ Pacote é um plugin do Claude (formato .claude-plugin), não uma biblioteca ou serviço integrável — `.claude-plugin/plugin.json` · `plugin.json`

### danveloper/flash-moe — descartar

- Código: 32 arquivos, 122 KB; linguagens: py 6 arq., c 3 arq., h 2 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas linenoise embutido com licença BSD de terceiros))
- Serve ao zylos: nada
- Já no plano: não

✓ Empacota pesos de especialistas de safetensors em arquivos binários contíguos por camada (512 especialistas x 7.077.888 bytes), com plano de leitura ordenado por offset e verificação pontual — `repack_experts.py` · `repack_layer`
✓ Requantiza especialistas de 4-bit para 2-bit por grupo de 64 valores (dequantiza, recalcula escala/bias por min-max e reempacota 16 valores por uint32), medindo RMSE — `metal_infer/repack_experts_2bit.py` · `requantize_projection`
✓ Extrai pesos não-especialistas do modelo para um binário mmap-ável com manifesto JSON de offsets/shape/dtype e config (num_experts 512, layer_types alternando atenção completa/linear) — `metal_infer/extract_weights.py` · `parse_safetensors_header`
✓ Exporta tokenizer.json HuggingFace para formato binário compacto (magic BPET) consumido por código C — `metal_infer/export_tokenizer.py` · `main`
✓ Compacta os blobs de especialistas com LZ4 e índice de entradas de offset/tamanho, usando a API de compressão do Apple — `metal_infer/repack_experts_lz4.c` · `LZ4IndexEntry`
✓ Biblioteca de edição de linha em C vendida de terceiros (linenoise) para o REPL do inferidor — `metal_infer/linenoise.c` · `linenoiseEditStart`
✓ Scripts de visualização de experimentos em pandas/matplotlib lendo results.tsv — `progress.py` · `get_quant`

### bartowski/kwaipilot_kat-coder-v2.5-dev-gguf — indisponível

repositório inexistente ou privado

### cheahjs/free-llm-api-resources — indisponível

repositório inexistente ou privado

### cnfcnf/linkedin-poster — indisponível

repositório inexistente ou privado

### ctrlz-ai/hermes — indisponível

repositório inexistente ou privado

### danielrosehill/claude-code-feedback — indisponível

repositório inexistente ou privado
