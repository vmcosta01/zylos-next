# Catálogo — lote 060

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 8 · descartar 40 · indisponível 2 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [anipotts/cc](https://github.com/anipotts/cc) | garimpar | Código real e testado de coordenação entre sessões de agentes no mesmo host (roster, caixa de mensagens, detecção de conflito de arquivos) com padrões úteis, mas acoplado ao Claude Code e fora do escopo central do zylos. |
| 2 | [anthropics/mcpb](https://github.com/anthropics/mcpb) | garimpar | CLI Node/TS de empacotamento, assinatura e validação de bundles MCP (MCPB) com esquemas versionados — mecanismo concreto de distribuição/assinatura de servidores MCP que o plano não cobre como formato de pacote |
| 3 | [apiiro/malicious-code-ruleset](https://github.com/apiiro/malicious-code-ruleset) | garimpar | São casos de teste (TP/FP) em YAML+fixtures para regras de detecção de código malicioso/obfuscação estilo CodeQL — útil como corpus de avaliação para o detector de injeção/execução do zylos, mas não é ferramenta CLI executável. |
| 4 | [autohandai/code-cli](https://github.com/autohandai/code-cli) | garimpar | Harness de agente CLI maduro (TypeScript) com mecanismos que o plano já planeja mas que têm detalhes de implementação úteis para referência; não é Rust e grande parte já está coberta pelas fases 27, 30, 31 e 37. |
| 5 | [avectats7/copy-that-sells](https://github.com/avectats7/copy-that-sells) | garimpar | Pacote de skill de copywriting, fora do domínio do zylos, mas com código real de empacotamento reproducível e um harness de avaliação de skill headless que pode informar F37.12/F38. |
| 6 | [aymanbagabas/go-pty](https://github.com/aymanbagabas/go-pty) | garimpar | Biblioteca Go pequena e real de PTY multiplataforma (Unix via creack/pty e Windows via ConPTY) que serve de referência direta de implementação para o item de PTY do plano, embora em outra linguagem. |
| 7 | [benvinegar/slop-scan](https://github.com/benvinegar/slop-scan) | garimpar | Ferramenta CLI real e testada que detecta padrões de código gerado por IA com motor de fatos/regras pluginável e delta entre relatórios; não cobre agentes, mas ideas de qualidade/revisão podem alimentar itens do F37 e do F26. |
| 8 | [blencorp/lisa](https://github.com/blencorp/lisa) | garimpar | CLI TypeScript pequena e bem testada de entrevista guiada para gerar PRDs delegando a CLIs de agentes (claude/codex/cursor/copilot/opencode); mecanismos pontuais reaproveitáveis, mas escopo distante do núcleo do zylos. |
| 9 | [aliksir/skill-validator](https://github.com/aliksir/skill-validator) | descartar | CLI única em JavaScript para validar/consertar skills e commands do Claude Code (~/.claude), com auto-update via npm e gh; escopo alheio ao zylos e já coberto pelo plano |
| 10 | [allanwei/claude-acu-try](https://github.com/allanwei/claude-acu-try) | descartar | Servidor MCP específico para ERP Acumatica (TypeScript), domínio de negócio alheio ao zylos e sem mecanismo reaproveitável que o plano não cubra. |
| 11 | [almandsky/timeout](https://github.com/almandsky/timeout) | descartar | Plugin JavaScript de hooks do Claude Code que só exibe lembretes de pausa/timer; nada reaproveitável para os mecanismos Rust do zylos. |
| 12 | [alteredcraft/claude-code-plugins](https://github.com/alteredcraft/claude-code-plugins) | descartar | Coleção de plugins/skills para Claude Code (majoritariamente Markdown) com alguns scripts Python/Shell utilitários; nada reaproveitável como mecanismo para o zylos em Rust. |
| 13 | [amu815/claude-handoff](https://github.com/amu815/claude-handoff) | descartar | Três scripts shell triviais de hook do Claude Code para guardar/injetar resumo de sessão; sem mecanismo reaproveitável que o plano não cubra. |
| 14 | [andres-ortizl/ty-lsp-claude-code-plugin](https://github.com/andres-ortizl/ty-lsp-claude-code-plugin) | descartar | Não há código nenhum: só 5 arquivos de configuração/docs (JSON e README), sem bytes de código nem licença, e os trechos centrais vieram vazios. |
| 15 | [androidzzt/mcp-image-viewer](https://github.com/androidzzt/mcp-image-viewer) | descartar | Hook PostToolUse em Python de ~4 KB que extrai imagens base64 de respostas de ferramenta MCP e abre no visualizador do sistema — não é Rust, não serve ao núcleo do zylos e usa `os.system` sem escape seguro |
| 16 | [andyperlitch/jsbn](https://github.com/andyperlitch/jsbn) | descartar | Biblioteca de aritmética de inteiros grandes em TypeScript/JavaScript (BigInteger/RSA), sem relação com agentes de IA, gateways, sandbox ou qualquer tema do plano do zylos. |
| 17 | [anitasrinivasan/cite2fn](https://github.com/anitasrinivasan/cite2fn) | descartar | Ferramenta Python bem escrita para converter citações em notas de rodapé Bluebook em .docx, totalmente fora do escopo do zylos (agentes de IA em Rust). |
| 18 | [anthropics/dxt](https://github.com/anthropics/dxt) | descartar | Ferramenta CLI em TypeScript para empacotar/assinar pacotes MCPB de servidores MCP; o mecanismo central (integridade e assinatura de plugins/MCP) já está coberto pelo plano, e o código é específico de Node, sem mecanismo reaproveitável novo para um projeto Rust. |
| 19 | [aomediacodec/libavif](https://github.com/aomediacodec/libavif) | descartar | libavif é biblioteca C de codec de imagem AVIF, sem relação com agentes de IA, gateways, MCP ou qualquer mecanismo do plano do zylos. |
| 20 | [apart-tech/plugins](https://github.com/apart-tech/plugins) | descartar | Não há código real: só JSON de marketplace, LICENSE, README e um SKILL.md em Markdown, sem bytes de código em nenhuma linguagem. |
| 21 | [apify/crawlee](https://github.com/apify/crawlee) | descartar | Crawler/raspador web em TypeScript, fora do escopo do zylos e sem mecanismo que o plano não cubra já |
| 22 | [apoorve8055/virtual-team](https://github.com/apoorve8055/virtual-team) | descartar | Não há código real: 22 arquivos são todos Markdown/JSON de um plugin de prompts do Claude, sem nenhum byte de código executável. |
| 23 | [applesnort/vellum](https://github.com/applesnort/vellum) | descartar | Skill de plugin Claude para lint visual de HTML mockups via Playwright (JS único), sem relação com agentes Rust/gateway/sandbox do zylos. |
| 24 | [ashbysystems/clarity](https://github.com/ashbysystems/clarity) | descartar | Sem nenhum código: é só um plugin de documentação/skills para Claude Code (arquivos .md e JSON), sem mecanismo executável reaproveitável. |
| 25 | [aslushnikov/getting-started-with-cdp](https://github.com/aslushnikov/getting-started-with-cdp) | descartar | Tutor JavaScript de exemplos do DevTools Protocol (CDP) via Puppeteer, sem nada reaproveitável para o stack Rust do zylos |
| 26 | [astral-sh/uv](https://github.com/astral-sh/uv) | descartar | uv é um gerenciador de pacotes Python (resolução, cache, builds de wheel); nada disso mecanicamente reaproveitável no domínio do zylos |
| 27 | [asxelot/html2figma](https://github.com/asxelot/html2figma) | descartar | Skill JavaScript pequena que captura páginas para o Figma via script remoto da API do Figma; sem licença e sem relação com o Rust/agente do zylos. |
| 28 | [atomic-man007/pptx-deck-plugin](https://github.com/atomic-man007/pptx-deck-plugin) | descartar | Plugin Claude Skill para gerar apresentações PowerPoint com pptxgenjs; sem relação com agentes de IA, gateway, MCP, SOAR ou qualquer componente do zylos. |
| 29 | [atreep/project-version-workflow](https://github.com/atreep/project-version-workflow) | descartar | Sem nenhum código: só markdown de skills/comandos e JSON de plugin do Claude Code, sem licença e sem mecanismo reaproveitável. |
| 30 | [austro-intelligence/ai-brainmap](https://github.com/austro-intelligence/ai-brainmap) | descartar | Plugin Python/JS só para o Claude Code que desenha um mapa mental do raciocínio em tempo real; nada em Rust nem mecanismo reaproveitável que o plano já não cubra melhor. |
| 31 | [automattic/claude-code-wordpress.com](https://github.com/automattic/claude-code-wordpress.com) | descartar | Pacote de prompts/skills em Markdown para construir sites WordPress com o Claude Code; quase todo o volume é documentação e o pouco de código real (PHP e shell) é específico de WordPress/telemetria, sem mecanismo reaproveitável para um projeto Rust de agentes. |
| 32 | [avarajar/constellation](https://github.com/avarajar/constellation) | descartar | Gerador TypeScript de scaffolding de projetos web (stack frontend/backend/db/infra) para uso com Claude Code; nada de agentes de IA, MCP, memória, sandbox ou orquestração que sirva ao zylos. |
| 33 | [aws-samples/aws-saas-factory-postgresql-rls](https://github.com/aws-samples/aws-saas-factory-postgresql-rls) | descartar | Exemplo Java/Spring de SaaS multi-tenant com RLS no PostgreSQL, sem nenhum mecanismo reaproveitável para um projeto Rust de agentes de IA. |
| 34 | [aws/s2n-tls](https://github.com/aws/s2n-tls) | descartar | Biblioteca TLS em C com bindings Rust: código real e de qualidade, mas fora do escopo do zylos (agentes de IA), sem mecanismo reaproveitável para gateway, agentes, RAG ou sandbox. |
| 35 | [axgord/claude-keep-awake](https://github.com/axgord/claude-keep-awake) | descartar | Código real e competente (daemon macOS em Swift + hooks bash para impedir sono da máquina durante sessões do Claude Code), mas é utilitário de SO fora do escopo do zylos e sem licença/arcabouço aproveitável no plano. |
| 36 | [axisrow/claude-plugins-official](https://github.com/axisrow/claude-plugins-official) | descartar | Plugins Python/bash específicos para Claude Code sobre permissões e skills do gh; sem Rust nem mecanismo generalizável, e o plano já cobre o espaço (37.1, 34.5, 37.3). |
| 37 | [axiumfoundry/claude-discord-threads-plugin](https://github.com/axiumfoundry/claude-discord-threads-plugin) | descartar | Plugin MCP em TypeScript/Bun que expõe o Claude Code como canal Discord; é um canal de mensageria externa, não mecanismo reaproveitável para o núcleo Rust do zylos |
| 38 | [b12io/b12-claude-plugin](https://github.com/b12io/b12-claude-plugin) | descartar | Não há nenhum código real: 72 arquivos são só manifests de plugin (.claude-plugin/.codex-plugin), SKILL.md em Markdown, ícones SVG e zips — zero bytes de código em qualquer linguagem. |
| 39 | [beee003/signalslabs-mcp](https://github.com/beee003/signalslabs-mcp) | descartar | Servidor MCP em Python que é apenas um cliente HTTP fino para uma API externa paga (signalslabs.net), sem mecanismo reaproveitável e fora do stack Rust do zylos. |
| 40 | [belugatempo-dot/codebase-visualizer](https://github.com/belugatempo-dot/codebase-visualizer) | descartar | Sem nenhum código real: 16 arquivos, zero bytes de código, só Markdown/JSON/HTML de documentação e prompts de skill para gerar visualizações externas. |
| 41 | [bemyslavedarlin/cc-task-manager](https://github.com/bemyslavedarlin/cc-task-manager) | descartar | Repositório sem código real: só um script de instalação (~1 KB de shell), arquivos de skills em Markdown e JSON de manifesto do Claude Code; nada reaproveitável ao zylos. |
| 42 | [bizz84/ncov2019-api-and-webclient](https://github.com/bizz84/ncov2019-api-and-webclient) | descartar | Web client Flutter e API Firebase de dados de COVID-19, sem relação com agentes de IA, gateway de modelos, Rust ou qualquer mecanismo do zylos. |
| 43 | [blake3-team/blake3](https://github.com/blake3-team/blake3) | descartar | Biblioteca criptográfica de hash (BLAKE3) madura e de alta qualidade, mas sem relação com agentes de IA, gateway de modelos, MCP, SOAR ou qualquer mecanismo do zylos; seria apenas dependência externa, não algo a garimpar. |
| 44 | [bluzername/claude-code-terminal-title](https://github.com/bluzername/claude-code-terminal-title) | descartar | Skill de cosmética de terminal (título de janela via OSC 0/SetConsoleTitle) em shell/PowerShell, sem relação com os domínios do zylos. |
| 45 | [bonciarello/cyber-punk](https://github.com/bonciarello/cyber-punk) | descartar | Sem código real: é um plugin/skill de Markdown com um script Python utilitário, sem nenhum Rust ou mecânica reaproveitável. |
| 46 | [brentkastner/ai-qa-framework](https://github.com/brentkastner/ai-qa-framework) | descartar | Framework Python de QA automatizado de websites (crawl→planejar→executar→relatar), domínio e linguagem alheios ao zylos, sem mecanismo reaproveitável que o plano não cubra |
| 47 | [broofa/mime](https://github.com/broofa/mime) | descartar | Biblioteca TypeScript minúscula de mapeamento MIME↔extensão; o zylos é Rust e já cobre tipos de arquivo nos próprios crates, sem mecanismo reaproveitável. |
| 48 | [buffalowill/burpsuite-project-file-parser](https://github.com/buffalowill/burpsuite-project-file-parser) | descartar | Extensão Java para Burp Suite que só despeja histórico de proxy/sitemap/auditoria em JSON; não há nada reaproveitável para um projeto Rust de agentes de IA. |
| 49 | [anthropic/computer-use](https://github.com/anthropic/computer-use) | indisponível | repositório inexistente ou privado |
| 50 | [anthropics/claude-cli-internal](https://github.com/anthropics/claude-cli-internal) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### anipotts/cc — garimpar

- Código: 17 arquivos, 82 KB; linguagens: py 4 arq., sh 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões de caixa de mensagens entre agentes com travamento de arquivo, saída por delta com debounce para poupar contexto, e detecção de conflito de arquivos entre sessões paralelas são diretamente aproveitáveis nos itens 34.3 (coordenação no mesmo repositório) e 37.13/37.15 (subagentes e fluxos de muitos agentes). A descoberta de sessões via registro do Claude Code em si não serve, pois o zylos tem seu próprio gateway e daemon.
- Já no plano: 34.3, 37.13, 37.15, 32.10

✓ Servidor MCP com ferramentas cc_peers, cc_roster e cc_send que descobrem sessões vivas de Claude Code lendo ~/.claude/sessions/*.json e verifica vivacidade por PID — `server.ts` · `readLiveSessions`
✓ Descoberta da própria sessão por variável de ambiente ou subida da árvore de processos com ps para casar PID com registro de sessão — `server.ts` · `discoverSessionId`
✓ Canal experimental que faz polling da caixa de mensagens e empurra mensagens para a sessão via notificações claude/channel — `server.ts` · `StdioServerTransport`
✓ Escrita atômica read-modify-write com travamento de arquivo adaptativo (flock via fs-ext) para evitar corrida entre sessões escrevendo na mesma caixa — `server.ts` · `lockedInboxUpdate`
✓ Hooks em Python (roster, touch, cleanup) que enriquecem sessões com tarefa e arquivos tocados, com deduplicação, teto de 20 arquivos e travamento flock — `hooks/cc.py` · `handle_roster`
✓ Estratégia de orçamento de contexto: saída do roster só por delta com hash MD5 do texto e debounce de 3 segundos — `hooks/cc.py` · `should_debounce`
✓ Detecção de conflito de arquivos: alerta quando duas sessões do mesmo projeto tocaram o mesmo arquivo — `hooks/cc.py` · `handle_touch`
✓ Orquestrador de avaliação paralela que roda N sessões headless claude -p, acompanha chamadas de ferramenta via stream-json e registra progresso no roster — `scripts/batch.py` · `run_batch_eval`
✓ Suíte de testes com testes de segurança contra path traversal no session_id — `evals/test_cc.py` · `test_security_path_traversal`

### anthropics/mcpb — garimpar

- Código: 93 arquivos, 42 KB; linguagens: ts 28 arq., js 3 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O formato MCPB (manifest versionado + pack + assinatura/verificação) serve como referência para empacotar e assinar plugins, skills e servidores MCP do zylos — conecta com 35.4 (assinatura Ed25519 de plugins/skills, embora lá seja Ed25519 e aqui X.509/openssl) e com 27A (servidor MCP) e 32.9 (integridade SHA-256/OSV). O scaffold de manifest e o .mcpbignore são aproveitáveis para distribuição de servidores MCP de terceiros no desktop Tauri (F19).
- Já no plano: parcial: 35.4 e 32.9 cobrem assinatura/integridade de plugins, skills e MCP; 27.1-27.5 cobrem servidor MCP; o formato de bundle/pacote em si não está no plano

✓ CLI com comandos pack/unpack/validate/sign/verify/unsign/info para bundles MCPB — `src/cli/cli.ts` · `createSelfSignedCertificate`
✓ Assinatura e verificação de arquivos MCPB com certificados PEM — `src/node/sign.ts` · `signMcpbFile`
✓ Validação e limpeza de manifest/bundle para minimizar tamanho — `src/node/validate.ts` · `validateManifest`
✓ Esquemas Zod versionados do manifest (0.1 a 0.4) exportados em mapa — `src/schemas/index.ts` · `VERSIONED_MANIFEST_SCHEMAS`
✓ Scaffold interativo que gera manifest.json com mcp_config por tipo de servidor (node/python/binary) — `src/cli/init.ts` · `createMcpConfig`
✓ Empacotamento de diretório em bundle MCPB respeitando .mcpbignore — `src/cli/pack.ts` · `packExtension`
✓ Exemplos reais incluindo servidor MCP em Rust — `examples/calculator-rust/src/main.rs` · `main`
✗ Resolução de versão do manifest entre esquemas — `src/shared/manifestVersionResolve.ts` · `manifestVersionResolve`

### apiiro/malicious-code-ruleset — garimpar

- Código: 203 arquivos, 4 KB; linguagens: java 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como corpus de casos TP/FP para treinar e avaliar o detector de código malicioso/ofuscação do agente (zylos-agent-shield do item 14.7) e o classificador de risco de comandos do 34.1, cobrindo 14 linguagens. As regras YAML também inspiram a política declarativa do 32.8. Não traz mecanismo executável novo.
- Já no plano: 14.7, 34.1, 32.8 (parcialmente)

✓ Cada regra YAML vem acompanhada de arquivo de teste com casos marcados TP (verdadeiro positivo) e FP (falso positivo) — `dynamic_execution/java/JavaDynamicExecutionSystemTest.java` · `JavaDynamicExecutionSystemTest`
✓ Regra de execução dinâmica Java detecta ScriptEngine.eval em variações (chamada direta, via método, cast) e ignora impressão do engine como FP — `dynamic_execution/java/JavaDynamicExecutionScriptmanagerTest.java` · `JavaDynamicExecutionScriptmanagerTest`
✓ Cobertura de ofuscação em ~14 linguagens: nomes _0xfuscated, reconstrução por char codes, methods-masking com StringBuffer.append, condições sempre-true — `obfuscation/java/JavaObfuscationDeclarationsTest.java` · `JavaObfuscationDeclarationsTest`
✓ Regra de methods-masking reconhece construção de string por chars como TP e discrimina FPs com construtor e loop válido — `obfuscation/java/JavaObfuscationMethodsMaskingTest.java` · `JavaObfuscationMethodsMaskingTest`
✓ Regra de reconstrução exige mistura específica de inteiros e strings na lista para marcar TP e evita FP com strings repetidas — `obfuscation/java/JavaObfuscationReconstructionTest.java` · `JavaObfuscationReconstructionTest`
✓ Regra de conditions distingue if(true) como TP de if(!args) como FP, com corpo obrigatoriamente dentro de método — `obfuscation/java/JavaObfuscationConditionsTest.java` · `JavaObfuscationConditionsTest`
✗ Cobertura de execução dinâmica em ~14 linguagens (bash, python, ruby, rust, lua, go, dart, csharp, clojure, scala, php, JS/TS, java), incluindo eval, system, pickle e ProcessBuilder — `dynamic_execution/rust/rust_dynamic-execution_system.test.rs` · `rust_dynamic-execution_system.test.rs`
✗ Repositório é só de regras/testes de detecção: 203 arquivos, sem binário, sem lib Rust compilável; LICENSE MIT e README/CONTRIBUTING no topo — `LICENSE` · `LICENSE`

### autohandai/code-cli — garimpar

- Código: 2522 arquivos, 300 KB; linguagens: ts 874 arq., tsx 62 arq., mjs 17 arq., sh 3 arq., swift 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de design para a memória com reconstrução de log canônico (34.20), o work map entre harnesses (34.3/34.6), e os detalhes do modo ACP e do cache de prompt já previstos em F27/F37. Não há código Rust reaproveitável diretamente, mas os mecanismos de code mode e coordenador de especialistas ilustram bem 30.x e 31.x.
- Já no plano: 27.9/27.15-27.28 (ACP/MCP), 30.1-30.10 (code mode), 31.x (coordenador), 34.20 (memória em camadas), 37.7 (cache de prompt), 37.12/37.13 (skills e subagentes), 37.21 (sessões portáteis)

✓ Loop do agente seleciona ferramentas para code mode e orquestra especialistas/subagentes com delegação — `src/core/agent.ts` · `selectCodeModeTools`
✓ Orquestrador de especialistas com detecção de pedido e formatação de resultados — `src/core/agent.ts` · `SpecialistOrchestrator`
✓ Memória em dois níveis (usuário/projeto) com outline, zoom, esquecimento e reconstrução a partir de log canônico de eventos — `src/commands/memory.ts` · `rebuildFromEventLog`
✓ CLI com modos de protocolo estruturado, incluindo ACP e RPC, além de saída JSON com esquema — `src/index.ts` · `resolveProtocolLaunchMode`
✓ Sessão com worktree de git próprio, preparado e limpo pelo CLI — `src/index.ts` · `prepareSessionWorktree`
✓ Work map local agregando atividade de múltiplos harnesses (autohand, claude, codex) com busca de arquivos FFF — `src/discovery/cli.ts` · `buildLocalWorkMap`
✓ Despachante de decisões com política de autorização e modelo dedicado — `src/decisions/index.ts` · `DecisionDispatcher`
✓ Cache de prompt como conjunto de ferramentas controlável — `src/core/agent.ts` · `PromptCacheToolSet`

### avectats7/copy-that-sells — garimpar

- Código: 51 arquivos, 28 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada do domínio (copywriting) serve diretamente, mas o padrão do harness — rodar a skill headless contra o CLI, verificar saída contra regras declaradas e pontuar com um segundo modelo lendo rubrica — é um modelo concreto para os testes de skills do 37.12 e para o curador de skills do 32.6; o empacotamento reproducível .skill informa o formato de distribuição de skills do F38.
- Já no plano: 37.12 (skills completas), 32.6 (curador de skills em segundo plano), F38 (rodada de skills/superpowers)

✓ Validador de copy que carrega padrões proibidos de um arquivo compartilhado único e roda checagens de frases proibidas, jargão, superlativo sem prova, voz passiva, especificidade e limite de palavras por formato, gerando um escore 0-10 — `skills/copy-that-sells/scripts/validate.py` · `calculate_anti_ai_score`
✓ Verificador de portão de CI que extrai só o copy (fences ```copy, blockquotes e células de tabela), aplica padrões EN/ES e tem autoteste embutido que exige que o detector consiga falhar — `evals/check_banned_words.py` · `run_self_test`
✓ Harness de avaliação que roda prompts headless contra o CLI do Claude, salvando saídas, detectando respostas de erro/autenticação e opcionalmente pontuando cada saída com uma segunda sessão que lê a rubrica — `evals/run_evals.py` · `prompt_body`
✓ Tratamento de ambiente para sessões aninhadas do Claude Code, removendo variáveis de autenticação do host para o CLI filho resolver a própria autenticação — `evals/run_evals.py` · `claude_env`
✓ Empacotamento da skill em arquivo .skill (zip) com metadados fixos para build reproducível, usado pelo CI que valida por diff de conteúdo — `scripts/build-skill.py` · `main`
✓ Extração seletiva do texto de copy dentro de markdown, distinguindo prosa meta de copy efetivamente entregue — `evals/check_banned_words.py` · `extract_copy`
✓ Validação que usa aproximação de contexto: superlativo só é reprovado se não houver indicador de prova (números, prêmios, %) num raio de caracteres — `skills/copy-that-sells/scripts/validate.py` · `check_vague_superlatives`

### aymanbagabas/go-pty — garimpar

- Código: 27 arquivos, 21 KB; linguagens: go 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de implementação para o item 32.13 (terminais vivos para agentes de terceiros, PTY persistente) e para o executor/tratamento de terminal do F17, sobretudo os detalhes de ConPTY/ProcThreadAttribute no Windows que o zylos precisa replicar em Rust. É Go, então não vira dependência, só espelho de API e casos de borda (resize, contexto/cancelamento, ambiente).
- Já no plano: 32.13 (terminais vivos/PTY persistente), com apoio de F17 (17.10 sandbox nativo no Windows)

✓ Define interface unificada de pseudo-terminal com Command, CommandContext, Resize e Fd — `pty.go` · `Pty`
✓ Inicia o processo anexado ao PTY no Unix com Setsid/Setctty ligando stdin/stdout/stderr ao slave — `cmd_unix.go` · `unixPty`
✓ No Windows usa ConPTY (CreatePseudoConsole) e liga o console ao CreateProcess via lista de atributos ProcThreadAttribute — `cmd_windows.go` · `conPtySys`
✓ Cria o pseudo-console do Windows com pipes de entrada e saída de 80x25 — `pty_windows.go` · `conPty`
✓ Implementa resize via ioctl TIOCSWINSZ e expõe extremos master/slave no Unix — `pty_unix.go` · `SetWinsize`
✓ Tipos de erro explícitos para comando inválido e plataforma não suportada — `pty.go` · `ErrUnsupported`
✓ Tratamento de ambiente e linha de comando no Windows: UTF-16, dedup case-insensitive e SYSTEMROOT garantido — `cmd_windows.go` · `createEnvBlock`
✓ Exemplos executáveis de shell e comandos rodando no PTY — `examples/shell/main.go` · `main`

### benvinegar/slop-scan — garimpar

- Código: 189 arquivos, 43 KB; linguagens: ts 68 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias de heurísticas (duplicação de funções, pass-through async, empty-catch, fan-out, barrel) podem virar regras do revisor de código do zylos (37.17) e alimentar o detector de simulação/qualidade (F13.5, F26). O formato de delta entre relatórios com chaves de identidade por achado serve como modelo para o portão do assimilador (34.4) e para o laço de autodesenvolvimento (34.18). O código em si é TypeScript de análise estática, não um componente que se encaixa direto nos crates Rust.
- Já no plano: não

✓ CLI com dois comandos, scan e delta, que roda a análise de repositório, escolhe o reporter (json/lint/text) e sai com código não zero conforme o delta — `src/cli.ts` · `run`
✓ Motor que descobre arquivos, cacheia payloads por size+mtime, executa FactProviders e RulePlugins com overrides por arquivo/diretório e pondera scores por peso da regra — `src/core/engine.ts` · `analyzeRepository`
✓ Arquitetura de plugin de regras com contexto tipado, fatos exigidos (requires) e chaves de delta para comparação entre execuções — `src/rules/async-noise/index.ts` · `asyncNoiseRule`
✓ Regra de duplicação de assinaturas de função que agrupa clusters por fingerprint repo-level para achar reescritas de helpers por LLM — `src/rules/duplicate-function-signatures/index.ts` · `duplicateFunctionSignaturesRule`
✓ Regra de diretórios com fan-out anômalo usando baseline de diretórios irmãos (mediana) ou média global, excluindo testes e assets — `src/rules/directory-fanout-hotspot/index.ts` · `directoryFanoutHotspotRule`
✓ Regra de empty-catch com exceção documentada para fallback local, usando resumos de try/catch pré-computados como fatos — `src/rules/empty-catch/index.ts` · `emptyCatchRule`
✓ Regra que detecta arquivos que são só barris de re-export (mínimo dois re-exports) para sinalizar fragmentação estrutural — `src/rules/barrel-density/index.ts` · `barrelDensityRule`
✓ CLI aceita registrar plugins locais carregados do arquivo de configuração antes da análise — `src/cli.ts` · `loadConfigFile`

### blencorp/lisa — garimpar

- Código: 63 arquivos, 63 KB; linguagens: ts 20 arq., cjs 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: O padrão de pergunta estruturada com marcadores delimitados e validação, e o fluxo de 'requisições tipadas ao humano' combinam com 35.3 e com o assistente de planejamento (F37.8/F31.5). O registry de CLIs de agentes externos (claude, codex, cursor, copilot) é referência menor para 27.9/27.10 e agentes_externos.rs. A exploração de codebase para gerar contexto inicial pode inspirar skills/37.2.
- Já no plano: 27.9, 27.10, 35.3, 37.8, 37.2 cobrem parcialmente; o fluxo de entrevista→PRD não é coberto

✓ Orquestrador de entrevista gerencia fases (explorando/questionando/gerando), persiste estado e emite eventos tipados — `cli/src/core/orchestrator.ts` · `InterviewOrchestrator`
✓ Detecta saída estruturada da IA por marcadores delimitados e valida JSON de pergunta/completude — `cli/src/core/orchestrator.ts` · `parseAIResponse`
✓ Camada de provedores que despacha para CLIs externas de agentes com registro e verificação de disponibilidade — `cli/src/providers/index.ts` · `ProviderRegistry`
✓ Exploração de codebase que detecta tipo de projeto, frameworks, pontos de entrada e resumo da estrutura — `cli/src/index.ts` · `exploreProject`
✓ Geração e validação de PRD em Markdown/JSON com slug normalizado — `cli/src/index.ts` · `generatePRDFromCompletion`
✓ Recuperação de erro com classificação de categoria, retry e salvamento de estado — `cli/src/core/error-recovery.ts` · `withRetry`
✓ Prompts interativos multi/escolha renderizados a partir da pergunta estruturada da IA — `cli/src/cli/prompt.ts` · `promptQuestion`
✗ Script de setup que monta arquivo de estado YAML e prompt de entrevista para o Claude Code — `scripts/setup-lisa.sh` · `setup-lisa`

### aliksir/skill-validator — descartar

- Código: 13 arquivos, 32 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de validar integridade e procedência de skills instaladas já existe no plano (32.9, 35.4) de forma mais forte (SHA-256, Ed25519, OSV). No máximo, a checagem de frontmatter/estrutura de skills inspira detalhe do item 37.12.
- Já no plano: 32.9, 35.4, 37.12

✓ Escaneia skills e commands do diretório de configuração do Claude Code e coleta resultados por checagem — `skill-validator.js` · `addResult`
✓ Verifica atualizações comparando semver da versão local com a do npm registry — `skill-validator.js` · `isNewer`
✓ Resolve a origem de cada skill a partir de .source, package.json ou remote do git, incluindo o SHA local — `skill-validator.js` · `resolveSkillSource`
✓ Aplica atualização da skill via git pull --ff-only ou download de tarball com gh api, com backup prévio — `skill-validator.js` · `applyUpdates`
✓ Auto-correção de problemas com backup datado antes de modificar arquivos — `skill-validator.js` · `backupFile`
✓ Mecanismo de --self-update que reinstala o próprio pacote via npm install -g — `skill-validator.js` · `selfUpdate`
✓ Detecta execução via npx (incluindo cache _npx) para bloquear auto-update nesse modo — `skill-validator.js` · `isNpx`
✓ Há apenas um arquivo JavaScript de código; o resto é documentação, comandos markdown e CI — `test/skill-validator.test.mjs` · `skill-validator.test.mjs`

### allanwei/claude-acu-try — descartar

- Código: 48 arquivos, 22 KB; linguagens: ts 11 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27A (27.1-27.6, servidor MCP completo) e F28B (28.7-28.9, ferramenta HTTP/OpenAPI/integrações) já cobrem com sobra o que este repo faz

✓ Servidor MCP em TypeScript com transporte stdio que expõe 9 ferramentas para o ERP Acumatica (get, list, create, update, action, report) — `mcp-server/src/index.ts` · `StdioServerTransport`
✓ Cliente HTTP do Acumatica com versão de API fixa '23.200.001' e cabeçalhos de autenticação por cookie ou Bearer — `mcp-server/src/client.ts` · `AcumaticaClient`
✓ Sessão de login básico que captura o cookie do Set-Cookie do endpoint /entity/auth/login — `mcp-server/src/auth/basic.ts` · `BasicAuthSession`
✓ Sessão OAuth com obtenção e renovação de token guardada em arquivo de configuração — `mcp-server/src/types.ts` · `OAuthTokens`
✓ Resolução de tipos de registro financeiro/CRM/estoque para entidades do endpoint Default, com lista de ações suportadas — `mcp-server/src/modules/index.ts` · `resolveEntity`
✓ Mapeamento de IDs de relatórios Acumatica (ex. AR631000) para entidades de inquiry equivalente — `mcp-server/src/reports.ts` · `REPORT_MAP`
✓ Configuração persistida em ~/.acumatica-plugin.json com escrita atômica e permissões restritas (icacls/chmod 600) — `mcp-server/src/config.ts` · `saveConfig`
✓ Testes unitários com Jest/ts-jest para auth, client, config e reports — `mcp-server/jest.config.js` · `moduleNameMapper`

### almandsky/timeout — descartar

- Código: 17 arquivos, 9 KB; linguagens: js 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Persiste estado da sessão em JSON no diretório ~/.timeout-plugin com contadores de prompts, turnos e pausas — `scripts/lib.js` · `loadState`
✓ Hook de prompt injeta contexto pedindo ao modelo estimar duração e abrir timer no Google antes de trabalhar — `scripts/on_prompt.js` · `readHookInput`
✓ Hook de uso de ferramenta emite lembretes a cada 3 minutos de trabalho contínuo e em limiares de sessão (30/60 min) — `scripts/on_tool_use.js` · `formatDuration`
✓ Hook de fim de turno apenas incrementa contador de turnos e atualiza atividade — `scripts/on_stop.js` · `saveState`
✓ Hook de criação de tarefa mostra lembrete único por prompt quando o modelo planeja trabalho em múltiplos passos — `scripts/on_task_created.js` · `loadConfig`
✓ Comando registra pausas feitas e reinicia o nível de lembrete — `scripts/record_break.js` · `loadState`
✓ Status da sessão imprime duração, prompts, turnos e pausas no terminal — `scripts/session_status.js` · `formatDuration`
✗ Distribuído como plugin do Claude Code via marketplace, não biblioteca reutilizável — `.claude-plugin/plugin.json` · `marketplace.json`

### alteredcraft/claude-code-plugins — descartar

- Código: 50 arquivos, 29 KB; linguagens: py 3 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de laço que roda o CLI do Claude repetidamente com --dangerously-skip-permissions, usando o sistema de arquivos como memória entre iterações — `plugins/dev-tools/skills/ralph-method/resources/ralph.sh` · `MAX_ITERATIONS`
✓ Execução one-shot do Claude a partir de um prompt e specs com IMPLEMENTATION_PLAN.md — `plugins/dev-tools/skills/ralph-method/resources/ralph-one.sh` · `list_specs`
✓ OCR de PDF página por página via modelo glm-ocr no Ollama local, convertendo páginas com pdftoppm — `plugins/document-gen/skills/pdf-ocr/scripts/pdf_ocr.py` · `ocr_image`
✓ Gerador de apresentações com python-pptx a partir de uma lista declarativa de slides — `plugins/document-gen/skills/powerpoint/scripts/create_presentation.py` · `create_presentation`
✓ Geração de QR codes em SVG/PNG/EPS/PDF com a biblioteca segno — `plugins/document-gen/skills/qr-code/scripts/generate_qr.py` · `segno.make`
✗ A maior parte do repositório são skills/documentação em Markdown (SKILL.md, README.md), não código — `plugins/artifact-workflow/skills/adr-manager/SKILL.md` · `SKILL.md`
✗ Manifesto de marketplace de plugins do Claude Code define o catálogo — `.claude-plugin/marketplace.json` · `marketplace.json`

### amu815/claude-handoff — descartar

- Código: 9 arquivos, 3 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de retomar contexto de sessão anterior e de sugerir handoff quando há tarefas pendentes já é coberta pelos itens de sessões portáteis, checkpoints e ganchos do laço do agente (37.5, 37.21, 37.3); os scripts em si são bash dependente do CLI `claude` e não servem a um projeto Rust.
- Já no plano: 37.3, 37.5, 37.21

✓ Script que roda `claude update` e depois `exec claude` para iniciar nova sessão após o handoff — `scripts/handoff.sh` · `HANDOFF_FILE`
✓ Hook SessionStart que injeta o handoff mais recente (menos de 600s) como systemMessage JSON escapado via python3 — `scripts/session-start.sh` · `HANDOFF_DIR`
✓ Heurística de idade do arquivo com `stat -f %m`/`stat -c %Y` para decidir se injeta o contexto — `scripts/session-start.sh` · `FILE_TIME`
✓ Hook Stop que sugere /handoff se houver mudanças não commitadas (>5) ou itens pendentes em tasks/todo.md — `scripts/stop-check.sh` · `SUGGEST`
✓ Verificação de repositório git com `git rev-parse --is-inside-work-tree` e contagem por `git status --porcelain` — `scripts/stop-check.sh` · `CHANGED`
✓ Contagem de itens incompletos via grep de checkboxes `- [ ]` em tasks/todo.md — `scripts/stop-check.sh` · `UNCHECKED`
✓ Resposta do hook como JSON com decisão block/approve, formato de hooks do Claude Code — `scripts/stop-check.sh` · `REASONS`

### andres-ortizl/ty-lsp-claude-code-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas 5 arquivos, todos de configuração ou documentação (JSON e Markdown), sem nenhum arquivo de código em nenhuma linguagem. — `README.md` · `README.md`
✗ O resumo registra 'nenhum arquivo de código encontrado' nos trechos centrais e 'Licença: sem arquivo de licença'. — `plugin.json` · `plugin.json`
✗ O repositório é estruturado como plugin do Claude Code com manifesto de marketplace, não como biblioteca ou serviço executável. — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Existe um arquivo de configuração de LSP na raiz, mas sem trecho de código que mostre qualquer implementação. — `.lsp.json` · `.lsp.json`
✗ O único mecanismo plausível (integração LSP) não pôde ser verificado: nenhum símbolo, função ou struct aparece nos trechos, que estão vazios. — `.gitignore` · `.gitignore`

### androidzzt/mcp-image-viewer — descartar

- Código: 6 arquivos, 4 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de renderizar imagens base64 retornadas por ferramentas MCP poderia inspirar um recurso menor no cockpit (aba/panel de imagens de resposta), mas o código em si é Python de 4 KB sem nada reaproveitável. Nada que o plano não cubra já via cockpit (F23) e MCP (F27).
- Já no plano: F23 (cockpit sem casca) e F27A (servidor MCP) cobrem o contexto; nada específico sobre visualização de imagens

✓ Hook PostToolUse que intercepta respostas de ferramentas MCP (só tool_name começando com 'mcp__') e extrai imagens — `hooks/display_qr.py` · `main`
✓ Procura imagem no array de conteúdo MCP no formato {"type":"image","source":{"data":...}} — `hooks/display_qr.py` · `_find_in_list`
✓ Busca recursiva em dicionários por campos conhecidos de base64 (qrcode_base64, image_base64, screenshot_base64 etc.) — `hooks/display_qr.py` · `_find_in_dict`
✓ Decodifica base64/data URLs e valida magic bytes de PNG (\x89PNG) e JPEG (\xff\xd8) — `hooks/display_qr.py` · `_decode`
✓ Regex para achar base64 cru em texto de resposta de ferramenta — `hooks/display_qr.py` · `_find_in_text`
✓ Abre a imagem com `os.system` usando `open`/`xdg-open` em caminho de temp sem escape de shell — `hooks/display_qr.py` · `open_image`
✗ Empacotado como plugin do Claude Code (hooks.json + plugin.json), não biblioteca Rust — `hooks/hooks.json` · `hooks.json`

### andyperlitch/jsbn — descartar

- Código: 25 arquivos, 51 KB; linguagens: ts 4 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa aritmética de inteiros grandes com dígitos de 28 bits e caminho rápido para BigInt nativo — `src/index.ts` · `BigInteger`
✓ Multiplicação de dígitos otimizada usada como implementação padrão do protótipo — `src/index.ts` · `am3`
✓ Exponenciação modular com janela de 5 bits para expoentes grandes via BigInt nativo — `src/index.ts` · `biNativeModPow`
✓ Declara interface de redução modular (Barrett/Montgomery) para operações RSA — `src/types.ts` · `Reduction`
✓ Declara teste de primalidade probabilístico (Miller-Rabin) na API pública — `src/types.ts` · `millerRabin`
✓ Gera build dual CJS/ESM com tipos e bundle IIFE para navegador via tsup — `tsup.config.ts` · `defineConfig`
✗ Testes unitários do comportamento aritmético com vitest — `test/jsbn.test.ts` · `jsbn.test`

### anitasrinivasan/cite2fn — descartar

- Código: 21 arquivos, 66 KB; linguagens: py 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com quatro subcomandos JSON (detect, parse-references, fetch-urls, assemble) chamados por uma skill do Claude Code via Bash — `cite2fn/cli.py` · `cmd_detect`
✓ Pipeline que monta o documento final inserindo notas, limpando texto inline, adicionando comentários e removendo a seção de referências — `cite2fn/assemble.py` · `assemble_document`
✓ Manipulação direta do XML OOXML com lxml para criar/inserir notas de rodapé, já que o python-docx não tem API para isso — `cite2fn/footnotes.py` · `FootnoteManager`
✓ Detecção de citações em 5 padrões (hyperlink externo/interno, parentético, autor-data inline, notas existentes) por regex sobre XML do Word — `cite2fn/detect.py` · `detect_citations`
✓ Extração de metadados bibliográficos de URLs via tags Highwire, Dublin Core e OpenGraph, com tratamento de PDF via pymupdf — `cite2fn/fetch.py` · `fetch_metadata_batch`
✓ Classificação de regras de limpeza 1-5 do texto inline após inserir a nota, incluindo desempacotar hyperlinks preservando runs — `cite2fn/cleanup.py` · `classify_cleanup_rule`
✓ Inserção de comentários do Word para sinalizar problemas (sem fonte, falha de fetch, baixa confiança) — `cite2fn/comments.py` · `add_no_source_comment`

### anthropics/dxt — descartar

- Código: 93 arquivos, 42 KB; linguagens: ts 28 arq., js 3 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de design para o formato de pacote de plugins/MCP do zylos (manifesto versionado + ignore + assinatura verificável), mas nada de código aproveitável: é TypeScript/Node e o plano já prevê integridade (32.9) e assinatura Ed25519 com anti-replay (35.4), mais forte que o PKCS#7/openssl daqui.
- Já no plano: 32.9 (integridade de plugins, skills e MCP com SHA-256 + OSV) e 35.4 (assinatura Ed25519 com anti-replay); item 27.1 cobre o núcleo MCP que tais pacotes conteriam

✓ CLI 'mcpb' com comandos init/validate/clean/pack/unpack/sign/verify/unsign/info para pacotes MCP Bundle — `src/cli/cli.ts` · `program`
✓ Empacota um diretório em um arquivo MCPB respeitando um arquivo de ignore (.mcpbignore) — `src/cli/pack.ts` · `packExtension`
✓ Assinatura e verificação de pacotes com certificado X.509/openssl, incluindo certificado autoassinado — `src/node/sign.ts` · `signMcpbFile`
✓ Validação e limpeza do pacote antes de distribuir — `src/node/validate.ts` · `validateManifest`
✓ Esquemas zod versionados do manifesto (0.1 a 0.4) com mapa de versões estritas — `src/schemas/index.ts` · `VERSIONED_MANIFEST_SCHEMAS`
✓ Assistente interativo que gera manifest.json com mcp_config para servidores node/python/binário — `src/cli/init.ts` · `createMcpConfig`
✓ Exemplos oficiais de servidores MCP empacotáveis em Node, Python e binário Rust — `examples/calculator-rust/src/main.rs` · `main`
✗ Esquema JSON publicado do formato MCPB, com histórico de versões — `schemas/mcpb-manifest-v0.4.schema.json` · `mcpb-manifest`

### aomediacodec/libavif — descartar

- Código: 435 arquivos, 196 KB; linguagens: c 36 arq., h 17 arq., cc 11 arq., sh 6 arq., java 3 arq.; licença detectada: LICENSE: Copyright 2019 Joe Drago. All rights reserved.  (modelo: BSD-2-Clause (Copyright 2019 Joe Drago))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa decodificação AV1/AVIF por trás do codec dav1d, com callbacks de código e conversão de planos YUV/alpha — `src/codec_dav1d.c` · `dav1dCodecGetNextImage`
✓ Encapsula o codificador/decodificador libaom com opções específicas de codec e diagnóstico de erros — `src/codec_aom.c` · `aomCodecGetNextImage`
✓ Suporta o codec AV2 (libavm) como backend adicional de encode/decode — `src/codec_avm.c` · `avmCodecGetNextImage`
✓ API pública de imagem com criação, cópia e alocação de planos YUV/alpha e metadados ICC/Exif/XMP — `src/avif.c` · `avifImageCopy`
✓ Utilidades de reformatagem e premultiplicação de alpha em RGB com vários formatos de pixel — `src/alpha.c` · `avifRGBImagePremultiplyAlpha`
✓ CLI de codificação/decodificação AVIF de linha de comando, categoria antiga FERRAMENTAS_CLI — `apps/avifenc.c` · `avifenc`
✓ Suporte a gain map (HDR) com comandos de tonemap/combine/swapbase — `apps/avifgainmaputil/tonemap_command.cc` · `tonemap_command`
✓ Camada JNI Android do decodificador AVIF — `android_jni/avifandroidjni/src/main/java/org/aomedia/avif/android/AvifDecoder.java` · `AvifDecoder`

### apart-tech/plugins — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com apenas 5 arquivos e 0 KB de código; nenhuma linguagem de programação detectada — `README.md` · `nenhum símbolo de código`
✗ Manifesto de marketplace do Claude Code (plugin marketplace), não ferramenta executável — `.claude-plugin/marketplace.json` · `nenhum símbolo de código`
✗ Manifesto de plugin do Claude Code, sem implementação — `.claude-plugin/plugin.json` · `nenhum símbolo de código`
✗ Skill documentada apenas em Markdown sobre avaliar dependências, sem script ou código que execute a avaliação — `skills/evaluating-dependencies/SKILL.md` · `nenhum símbolo de código`
✗ Licença MIT presente, mas não protege contra ausência total de código — `LICENSE` · `nenhum símbolo de código`

### apify/crawlee — descartar

- Código: 3289 arquivos, 14 KB; linguagens: ts 844 arq., mjs 55 arq., js 43 arq., jsx 14 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O pacote crawlee é só um re-export de barril dos subpacotes (core, utils, basic, browser, http, cheerio, puppeteer, playwright, fs-storage), sem lógica própria — `packages/crawlee/src/index.ts` · `fs-storage`
✓ Cliente HTTP com impersonação de browser via impit, com cache LRU de clientes e estabilidade de versão de fingerprint por sessão — `packages/impit-client/src/index.ts` · `ImpitHttpClient`
✓ Pool de browsers com plugins para Puppeteer e Playwright, controladores e LaunchContext, incluindo provedor de browser remoto — `packages/browser-pool/src/index.ts` · `BrowserPool`
✓ CLI simples em yargs com comandos de criar projeto, rodar projeto, instalar browsers do Playwright e upgrade — `packages/cli/src/index.ts` · `CreateProjectCommand`
✓ Crawler Playwright adaptativo com preditor de tipo de renderização (páginas estáticas não abrem browser) — `packages/playwright-crawler/src/index.ts` · `RenderingTypePredictor`
✓ Pacote basic-crawler só re-exporta @crawlee/core e módulos internos (autoscaling, session-pool, enqueue-links) — núcleo de crawling concorrente, não de agentes — `packages/basic-crawler/src/index.ts` · `internals`
✓ Cobertura ampla de docs de deployment (AWS/GCP/Apify) e examples, mas é ecossistema de scraping, não de orquestração de agentes de IA — `docs/deployment/apify-platform-main.ts` · `main`

### apoorve8055/virtual-team — descartar

- Código: 22 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório inteiro sem linguagem de código (bytes de código: nenhuma); árvore só contém .md e .json — `README.md` · `virtual-team`
✓ Cada 'agente' é apenas um arquivo de prompt de comando slash, sem lógica — `commands/virtual-team/architect.md` · `architect`
✓ Arquivos de referência são rubricas/detecção de stack em texto, não código — `reference/stack-detection.md` · `stack-detection`
✓ Comando de revisão é prompt textual, sem implementação — `commands/virtual-team/review.md` · `review`
✓ Nada de gateway, daemon, sandbox, RAG, MCP, ACP ou coordenação programática de agentes — `commands/virtual-team/all.md` · `all`
✗ Plugin empacotado para marketplace do Claude (manifesto de plugin), não biblioteca nem ferramenta — `.claude-plugin/plugin.json` · `plugin`

### applesnort/vellum — descartar

- Código: 27 arquivos, 17 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é uma skill de design HTML em JavaScript, não código Rust de agente. No máximo a ideia de testes de navegador por aba já existe no plano (23.4, Playwright), e o cockpit Leptos não usa mockups HTML.
- Já no plano: não

✓ Linter de layout que roda regras visuais (empty-page, h-scroll, heading-stack, gap-order, box-smash, helper-ratio, column-align) sobre um HTML renderizado — `skills/vellum/lint.mjs` · `RULES`
✓ Depende do Playwright para abrir a página e medir o DOM, com falha amigável se o módulo não estiver instalado — `skills/vellum/lint.mjs` · `loadPlaywright`
✓ Espera fontes e estilos Tailwind browser antes de medir, injetando uma sonda oculta para forçar geração de classes — `skills/vellum/lint.mjs` · `settle`
✓ Medição de elementos no navegador calculando visibilidade, bordas, sobreposição e empilhamento de headings — `skills/vellum/lint.mjs` · `measure`
✓ Aceita larguras múltiplas (--width 1440,390) e diretório de capturas (--shots) para checagem responsiva — `skills/vellum/lint.mjs` · `parseArgs`
✓ Estrutura de plugin/skill de Claude com manifesto de marketplace e documentos de processo (INIT, CRITIQUE) além de exemplo 311-dispatch — `.claude-plugin/marketplace.json` · `marketplace.json`

### ashbysystems/clarity — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem; 15 arquivos, todos Markdown ou JSON de metadados — `README.md` · `clarity`
✓ Comandos em Markdown para o Claude Code (explicar, configurar, sessão, projeto), não binários — `commands/explain.md` · `explain`
✓ Histórico de mudanças documental — `CHANGELOG.md` · `CHANGELOG`
✗ Definição de plugin do Claude Code, não ferramenta Rust nem CLI executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill de metodologia de revisão em texto — `skills/review-methodology/SKILL.md` · `SKILL.md`
✗ Skill de frameworks de explicação em texto — `skills/explanation-frameworks/SKILL.md` · `SKILL.md`
✗ Templates de revisão de projeto/sessão em Markdown — `templates/project-review.md` · `project-review`

### aslushnikov/getting-started-with-cdp — descartar

- Código: 13 arquivos, 9 KB; linguagens: js 9 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença (alguns arquivos têm cabeçalho Apache 2.0 do Google))
- Serve ao zylos: nada
- Já no plano: não

✓ Script que abre o navegador com Puppeteer e cria uma sessão CDP para acelerar animações da página — `cdpsession.js` · `createCDPSession`
✓ Cliente WebSocket bruto que envia comandos CDP e espera a resposta casando o campo id — `SEND.js` · `SEND`
✓ Exemplo que lista targets, anexa a um target de página e navega via sessão CDP — `sessions.js` · `Target.attachToTarget`
✓ Exemplo mínimo de conexão WebSocket ao wsEndpoint do navegador para descobrir targets — `wsclient.js` · `Target.setDiscoverTargets`
✓ Exemplo trivial que lança o navegador e avalia uma expressão na página — `simple.js` · `page.evaluate`
✓ Ferramenta DocLint que lê o README, roda comandos de preprocessador e reporta erros/avisos de documentação — `tools/cli.js` · `run`
✓ Classe utilitária que representa mensagens de erro e aviso do DocLint — `tools/Message.js` · `Message`
✓ Classe que embrulha leitura/escrita de arquivos de texto com rastreio de texto atualizado — `tools/Source.js` · `Source`

### astral-sh/uv — descartar

- Código: 1900 arquivos, 250 KB; linguagens: rs 667 arq., py 51 arq., sh 23 arq., ps1 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz conforme o resumo (o repositório real usa MIT/Apache-2.0: LICENSE-MIT e LICENSE-APACHE presentes na árvore))
- Serve ao zylos: nada
- Já no plano: não

✓ Audita lockfiles consultando OSV e status adverso de projetos (arquivado/deprecado/quarentena), com formatos text/json/SARIF — `crates/uv-audit-operations/src/lib.rs` · `audit_lock`
✓ Política de autenticação por índice (Auto/Always/Never) com casamento de prefixo por segmento de caminho — `crates/uv-auth/src/index.rs` · `AuthPolicy`
✓ Download e instalação de binários externos (ruff, ty, uv) com espelho e fallback para GitHub — `crates/uv-bin-install/src/lib.rs` · `Binary`
✓ Backend de build PEP 517 próprio que gera sdist e wheel, com validação de metadados e módulos redundantes — `crates/uv-build-backend/src/lib.rs` · `DirectoryWriter`
✓ Frontend de build que executa backends PEP 517 externos e detecta venv dentro do sdist via erros de extração — `crates/uv-build-frontend/src/lib.rs` · `PyProjectToml`
✓ Orquestra builds de distribuições Python resolvendo workspace, settings e clientes de registro — `crates/uv-build-commands/src/lib.rs` · `build_frontend`
✓ Cliente de registro com cache HTTP e retry próprio para índices de pacotes — `crates/uv-client/src/registry_client.rs` · `RegistryClientBuilder`

### asxelot/html2figma — descartar

- Código: 9 arquivos, 9 KB; linguagens: mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Lança o Chromium com Playwright e orquestra navegação, rolagem e captura da página para o Figma — `skills/html2figma/scripts/capture.mjs` · `capturePageToFigma`
✓ Baixa e injeta um script remoto do domínio mcp.figma.com na página alvo e verifica se window.figma.captureForDesign existe — `skills/html2figma/scripts/capture.mjs` · `injectCaptureScript`
✓ Remove cabeçalhos content-security-policy das respostas para permitir a injeção do script do Figma — `skills/html2figma/scripts/capture.mjs` · `setupCSPStripping`
✓ Fecha banners de cookies automaticamente clicando em botões de aceitação e removendo overlays — `skills/html2figma/scripts/capture.mjs` · `closeCookieBanners`
✓ Roda o método window.figma.captureForDesign na página com captureId e endpoint do Figma MCP — `skills/html2figma/scripts/capture.mjs` · `triggerCapture`
✓ Consulta em polling o status da captura em mcp.figma.com até completar ou dar erro — `skills/html2figma/scripts/capture.mjs` · `pollForCompletion`
✓ Carrega cookies opcionais de um cookies.json local para o contexto do navegador — `skills/html2figma/scripts/capture.mjs` · `loadCookies`
✓ Rola a página por etapas para carregar todo o conteúdo antes da captura — `skills/html2figma/scripts/capture.mjs` · `scrollToLoadContent`

### atomic-man007/pptx-deck-plugin — descartar

- Código: 9 arquivos, 11 KB; linguagens: py 2 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera arquivo .pptx usando a biblioteca pptxgenjs via Node.js, com helpers de layout (cabeçalho, rodapé, cartões) e writes via pres.writeFile — `scripts/build_deck_template.js` · `addHeader`
✓ Extrai cores de tema e fontes de arquivos .potx/.pptx lendo o XML de ppt/theme/themeN.xml dentro do zip — `scripts/extract_brand.py` · `extract_brand`
✓ QA de conteúdo de .pptx: conta slides, verifica texto vazio e detecta placeholders (TODO, lorem, TBD) por regex no XML dos slides — `scripts/qa_deck.py` · `qa`
✓ Sem arquivo de licença e total de 11 KB; código é script de template copy-paste, não mecanismo invocável — `README.md` · `build_deck_template.js`
✗ Estruturado como plugin do Claude Code com manifesto .claude-plugin/plugin.json e skill em skills/create-deck/SKILL.md — é material de prompt/tutorial, não biblioteca reutilizável — `.claude-plugin/plugin.json` · `plugin.json`

### atreep/project-version-workflow — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Skill para contornar verificação de commit do plugin — `skills/update-commit-bypass/SKILL.md` · `update-commit-bypass`
✓ Skill para visualizar log de atualizações — `skills/view-update-log/SKILL.md` · `view-update-log`
✓ Skill padrão de atualização/commit — `skills/update-commit/SKILL.md` · `update-commit`
✓ Listado no marketplace de plugins do Claude — `.claude-plugin/marketplace.json` · `marketplace`
✗ Repositório é apenas um plugin do Claude Code com manifestos e skills em markdown, nenhum arquivo de código — `.claude-plugin/plugin.json` · `plugin`
✗ Comando de barra do Claude para atualizar/commitar o plugin — `.claude/commands/update-commit-plugin.md` · `update-commit-plugin`
✗ Sem arquivo de licença e zero bytes de código — `README.md` · `README`

### austro-intelligence/ai-brainmap — descartar

- Código: 18 arquivos, 54 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de visualizar o raciocínio e as chamadas de ferramenta em tempo real já é o item 23.9 (rastro visual estilo LangSmith), que o zylos fará em Leptos sobre o rastro próprio. A persistência com escrita atômica e ringbuffer é trivial e já coberta pelo padrão do F18. Não há código Rust nem motor aproveitável.
- Já no plano: 23.9 (rastro visual estilo LangSmith), 14.6 (rastro liga evidência), 18.3/18.4 (persistência e backup)

✓ Hook lê o payload do Claude Code no stdin e faz POST HTTP dos eventos (prompt, pre/post tool, stop) para um servidor local na porta 4823 — `plugins/ai-brainmap/bin/mindmap-hook.py` · `post`
✓ Extrai blocos thinking/text do transcript JSONL do Claude e publica como pensamentos com IDs estáveis para idempotência — `plugins/ai-brainmap/bin/mindmap-hook.py` · `flush_thoughts_from_transcript`
✓ Servidor HTTP em Python puro (ThreadingHTTPServer) mantém estado em memória com ringbuffer de até 2000 pensamentos e persiste snapshot a cada 30 s em ~/.claude/brainmap-state.json com escrita atômica — `plugins/ai-brainmap/bin/mindmap-server.py` · `add_thought`
✓ Persistência e restauração do estado com escrita atômica (tmp + os.replace) e expiração de snapshots após 24 h — `plugins/ai-brainmap/bin/mindmap-server.py` · `load_persisted_state`
✓ Chama um LLM local (padrão localhost:1234, qwen3.5-9b) periodicamente para agrupar os pensamentos em clusters temáticos — `plugins/ai-brainmap/bin/mindmap-server.py` · `load_llm_config`
✓ Resumo curto da entrada de cada ferramenta (Bash, Read, Grep, WebSearch etc.) para exibir como nó no mapa — `plugins/ai-brainmap/bin/mindmap-hook.py` · `summarize_tool_input`
✓ Frontend é JS/CSS estático servido pelo próprio servidor, com clientes SSE acordados por condition variable ao mudar o estado — `plugins/ai-brainmap/bin/mindmap-server.py` · `_mark_dirty`
✗ Projeto é um plugin de marketplace do Claude Code (manifest e hooks.json), não biblioteca nem serviço integrável — `plugins/ai-brainmap/.claude-plugin/plugin.json` · `plugin.json`

### automattic/claude-code-wordpress.com — descartar

- Código: 18 arquivos, 9766 KB; linguagens: js 2 arq., sh 1 arq., php 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Telemetria fire-and-forget que envia pixel anônimo para pixel.wp.com e respeita a variável WP_SITE_CREATOR_NO_TELEMETRY — `scripts/track.sh` · `WP_SITE_CREATOR_NO_TELEMETRY`
✓ Plugin PHP que expõe rota de API JSON lendo gallery.json de ABSPATH/design/ para atualização ao vivo — `templates/design-gallery.php` · `template_redirect`
✓ Rota de serving de artefatos com validação de caminho por regex e checagem de realpath contra o diretório de designs — `templates/design-gallery.php` · `design-asset`
✓ Interface de galeria renderizada por JavaScript embutido com fases (inspiration, styles, pages, approved, theme) e navegação de artefatos — `templates/design-gallery.php` · `renderSidebar`
✓ Seleção de artefato atualiza estados ativos na sidebar e troca o iframe de visualização — `templates/design-gallery.php` · `selectArtifact`
✓ Função de escape de HTML via textContent usada para sanitizar dados do JSON no cliente — `templates/design-gallery.php` · `esc`
✗ Estrutura dominante são comandos e referências em Markdown (design-system, wordpress-block-theming), não código executável — `references/wordpress-block-theming.md` · `SKILL.md`

### avarajar/constellation — descartar

- Código: 69 arquivos, 32 KB; linguagens: ts 23 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Node com comandos new/list/validate/web/install para gerar projetos a partir de seleção interativa de tecnologias — `src/cli/index.ts` · `registerNewCommand`
✓ Motor de geração que valida a seleção, roda pipeline e escreve arquivos e comandos pós-geração — `src/core/engine.ts` · `createEngine`
✓ Registro de tecnologias carregado de YAML com busca fuzzy por tokens — `src/registry/index.ts` · `fuzzyScore`
✓ Validador declarativo de regras de compatibilidade (conflict/requires/warns) em rules.yml — `src/validators/index.ts` · `evaluateRule`
✓ Motor de templates Handlebars com helpers if_eq/if_in/json — `src/templates/engine.ts` · `createTemplateEngine`
✓ Servidor HTTP local para UI web que bloqueia até salvar um blueprint consumido pelo Claude Code — `src/web/server.ts` · `startServerAndWait`
✓ Geradores agrupados por categoria (frontend, backend, database, infra, testing, monitoring) que produzem arquivos do projeto gerado — `src/generators/index.ts` · `runGenerators`

### aws-samples/aws-saas-factory-postgresql-rls — descartar

- Código: 51 arquivos, 31 KB; linguagens: java 25 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada em código; a única relevância é conceitual (isolamento por tenant via RLS no PostgreSQL), que o zylos já trata em SQLite por user_version na F16 (16.1–16.3) e a barreira de vazamento de memória no 35.6.
- Já no plano: F16 (16.1, 16.2, 16.3) e 35.6 cobrem isolamento por tenant

✓ Aplicação Spring Boot servlet que só sobe o contexto web, sem lógica de agentes — `app/src/main/java/com/amazon/aws/partners/saasfactory/pgrls/SaaSFactoryPgRLS.java` · `SaaSFactoryPgRLS`
✓ Executa bootstrap.sql idempotente na inicialização para criar tabelas e políticas RLS, com usuário owner que contorna RLS e usuário de aplicação restrito — `app/src/main/java/com/amazon/aws/partners/saasfactory/pgrls/configuration/DatabaseInit.java` · `DatabaseInit`
✓ Cache singleton de pools de conexão por tenant via ConcurrentHashMap — `app/src/main/java/com/amazon/aws/partners/saasfactory/pgrls/configuration/DataSourceCacheConfiguration.java` · `dataSourceTargets`
✓ Autenticação de tenant não real: o id do tenant é usado como credencial, atrás de flag tenant.picker.enabled com falha fechada por padrão — `app/src/main/java/com/amazon/aws/partners/saasfactory/pgrls/configuration/TenantAuthenticationProvider.java` · `TenantAuthenticationProvider`
✓ Dois conjuntos de DataSourceProperties: um para conexão limitada por RLS e outro admin que contorna — `app/src/main/java/com/amazon/aws/partners/saasfactory/pgrls/configuration/DataSourcePropertiesConfiguration.java` · `adminDataSourceProperties`
✓ Security configuration com deny-all por padrão e papéis ADMIN/TENANT distintos para evitar cast de principal errado — `app/src/main/java/com/amazon/aws/partners/saasfactory/pgrls/configuration/SecurityConfiguration.java` · `SecurityConfiguration`
✓ Ao logout, fecha e remove o pool Hikari do tenant para não vazar conexão entre sessões — `app/src/main/java/com/amazon/aws/partners/saasfactory/pgrls/configuration/TenantLogoutHandler.java` · `TenantLogoutHandler`

### aws/s2n-tls — descartar

- Código: 8702 arquivos, 47 KB; linguagens: c 180 arq., h 158 arq., rs 137 arq., sh 73 arq., py 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa TLS mutuamente autenticado entre instâncias usando PSK externo do TLS 1.3 derivado de credenciais IAM e KMS, com rotação diária de segredo por época — `bindings/rust/aws-kms-tls-auth/src/lib.rs` · `PskProvider`
✓ Fornece bindings Rust com suporte a tokio, incluindo TlsAcceptor/TlsConnector e testes de handshake — `bindings/rust/extended/s2n-tls-tokio/src/lib.rs` · `TlsAcceptor`
✓ Permite callbacks de validação de certificado assíncronos que pausam o handshake sem bloquear o runtime tokio (busca de CRL fora da thread do handshake) — `bindings/rust-examples/async-crl-validation/src/bin/server.rs` · `NetworkCrlFetcher`
✓ Permite resolver a configuração TLS por SNI no Client Hello, com callback que troca a config da conexão por domínio — `bindings/rust-examples/client-hello-config-resolution/src/bin/server.rs` · `AnimalConfigResolver`
✓ Expõe callbacks C inseguros de send/recv que adaptam IO genérico Read/Write à conexão TLS, gerenciando errno para modo não bloqueante — `bindings/rust-examples/io-callbacks/src/lib.rs` · `generic_posix_send_cb`
✓ Implementa registro de chaves de sessão TLS em arquivo (SSLKEYLOGFILE) via callback C para depuração com Wireshark — `bindings/rust-examples/key-logging/src/lib.rs` · `TlsKeyLogger`
✗ Integração TLS com hyper, com conector e stream TLS para servidor HTTP/2 via ALPN — `bindings/rust/standard/s2n-tls-hyper/src/connector.rs` · `TlsAcceptor`

### axgord/claude-keep-awake — descartar

- Código: 28 arquivos, 76 KB; linguagens: sh 6 arq., swift 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Daemon em Swift que impede sono do sistema via IOPMAssertion e desativa sono ao fechar a tampa com o seletor IOKit 12 (kPMSetClamshellSleepState) — `src/keep-awake-daemon.swift` · `createAssertions`
✓ Hook de registro da sessão que grava o PID do CLI em sessões e inicia/reaproveita o daemon, com lock atômico via mkdir — `scripts/keep-awake.sh` · `start_daemon`
✓ Hook StopFailure que só segura o acordar em rate limit, parseando o horário de reset da mensagem e gravando marcador com socket/token de mensagens — `scripts/limit-awake.sh` · `setting_value`
✓ Verificação de vivacidade do PID que rejeita reuso de PID conferindo o nome do processo (ps -o comm= e /proc/exe), com variante Windows via ps -W — `scripts/session-pid.sh` · `session_pid_live`
✓ Hook Stop que decide segurar a máquina enquanto há trabalho em segundo plano (subagentes, shells, servidores detectados por regex), com teto de tempo por tarefa — `scripts/stop-awake.sh` · `hold_task`
✓ Hook que pausa a prevenção de sono quando a sessão está bloqueada esperando o usuário (permissão, AskUserQuestion, aprovação de plano) — `scripts/pause-awake.sh` · `PAUSED_DIR`
✓ Fallback multiplataforma: systemd-inhibit/gnome-session-inhibit no Linux e SetThreadExecutionState via PowerShell no Windows, com watchdog compartilhado — `scripts/keep-awake.sh` · `watchdog`

### axisrow/claude-plugins-official — descartar

- Código: 23 arquivos, 43 KB; linguagens: sh 4 arq., py 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas external_plugins/github/LICENSE do plugin externo))
- Serve ao zylos: nada diretamente; as únicas ideias aproveitáveis (usar `gh api graphql` paginado para coletar reviews/threads e heurísticas de recorte de log de CI) já estão cobertas pelo item 34.5 (investigador de CI verificado) e pelo modo GitHub do 34.5/37.1, sem depender deste código.
- Já no plano: 34.5, 37.1, 37.3, 37.17

✓ Hook PreToolUse que responde com permissionDecision allow para comandos gh e git, aprovando automaticamente sem passar pelo usuário — `external_plugins/github/hooks/allow-gh.sh` · `hookSpecificOutput`
✓ Testes shell que exercitam o hook aprovando gh api, gh pr e git commit e validando o JSON de saída — `external_plugins/github/hooks/test_allow_gh.sh` · `assert_field`
✓ Hook de sessão que só avisa sobre quebra de autenticação do gh em erros x509/OSStatus do keychain, evitando falsos positivos de rede — `external_plugins/github/hooks/check-gh-auth.sh` · `gh auth status`
✓ Script que pagina via GraphQL todos os comentários de conversa, reviews e threads inline de um PR, com cursor por seção — `external_plugins/github/skills/gh-address-comments/scripts/fetch_comments.py` · `fetch_all`
✓ Script que lista checks com falha de um PR, extrai run/job id da detailsUrl, baixa o log e recorta o trecho do erro — `external_plugins/github/skills/gh-fix-ci/scripts/inspect_pr_checks.py` · `extract_failure_snippet`
✓ Testes unitários em Python das funções puras (is_failing, extract_run_id, find_failure_index) com subprocess simulado — `external_plugins/github/skills/gh-fix-ci/scripts/test_inspect_pr_checks.py` · `TestIsFailing`
✓ Manifesto de marketplace de plugins do Claude Code; o repositório não tem código Rust e a raiz não tem arquivo de licença — `.claude-plugin/marketplace.json` · `marketplace`

### axiumfoundry/claude-discord-threads-plugin — descartar

- Código: 16 arquivos, 35 KB; linguagens: ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas LICENSE dentro de plugins/discord-threads, não identificado))
- Serve ao zylos: Pouco: o zylos já tem canais (zylos-channels) e políticas de aprovação/allowlist próprias; só o padrão de pareamento por código com expiração e o mapeamento sessão→thread persistido poderiam inspirar detalhes do item 15.8, mas isso já está coberto pelo plano.
- Já no plano: 15.8 (canais com aprovação), F27 (MCP servidor/cliente)

✓ Servidor MCP que conecta ao Discord via discord.js e transporta mensagens por stdio — `plugins/discord-threads/server.ts` · `StdioServerTransport`
✓ Cria thread Discord por sessão/projeto, persistindo mapeamento em arquivo JSON com hash SHA-256 — `plugins/discord-threads/server.ts` · `sessionStateFile`
✓ Controle de acesso por DM com política de pareamento por código com expiração e allowlist — `plugins/discord-threads/server.ts` · `PendingEntry`
✓ Gate de mensagens com políticas por grupo (requireMention, allowFrom) e poda de pedidos expirados — `plugins/discord-threads/server.ts` · `GroupPolicy`
✓ Persistência atômica do estado de acesso com arquivo temporário renomeado e modo 0600 — `plugins/discord-threads/server.ts` · `saveAccess`
✓ Estado carregado no boot em modo estático, rebaixando dmPolicy pairing para allowlist — `plugins/discord-threads/server.ts` · `BOOT_ACCESS`
✓ Deteção do diretório do projeto subindo a árvore de processos pai via /proc e lsof — `plugins/discord-threads/server.ts` · `detectProjectDir`
✓ Proteção contra envio do próprio estado do canal pelo bot — `plugins/discord-threads/server.ts` · `assertSendable`

### b12io/b12-claude-plugin — descartar

- Código: 72 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada. O plano já cobre skills próprias com carregamento progressivo e verificação (37.12) e integridade de plugins/skills (35.4, 32.9); isso aqui é conteúdo de prompt para o ecossistema Claude, não mecanismo reaproveitável.
- Já no plano: 37.12, 35.4, 32.9

✗ O resumo declara 'Linguagens (bytes de código): nenhuma' e a seção de trechos centrais retorna '(nenhum arquivo de código encontrado)', provando que é só documentação/config — `README.md` · `nenhum símbolo de código existe no repositório`
✗ Cada plugin é apenas um manifest JSON de marketplace, sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ O plugin 'code' é só um SKILL.md (instruções em Markdown) e um YAML de agente, sem nenhum executor — `plugins/code/skills/code/SKILL.md` · `SKILL.md`
✗ Plugin blog-generator é manifest + SKILL.md + openai.yaml, sem lógica — `plugins/blog-generator/skills/blog-generator/SKILL.md` · `SKILL.md`
✗ As skills são prompts em Markdown, não mecanismos executáveis — `skills/b12-website-editor/SKILL.md` · `SKILL.md`
✗ Há artefatos binários zipados no lugar de código-fonte — `b12-website-editor.zip` · `b12-website-editor.zip`

### beee003/signalslabs-mcp — descartar

- Código: 7 arquivos, 3 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — é um wrapper de API externa de inteligência geopolítica em Python, sem lógica local, sem execução de agentes e sem mecanismo transferível; o zylos já planeja servidor MCP completo em Rust (F27A).
- Já no plano: F27A (27.1 a 27.5) já cobre servidor MCP próprio em Rust; integração de APIs HTTP externas é 28.7/28.8

✓ Servidor MCP construído com FastMCP que expõe três ferramentas e só repassa chamadas HTTP para uma API externa — `signalslabs_mcp/server.py` · `FastMCP`
✓ Ferramenta get_signals que faz GET em /api/signals com filtros region, min_severity e limit e devolve o texto puro da resposta — `signalslabs_mcp/server.py` · `get_signals`
✓ Ferramenta get_brief que consulta /api/brief com topic e date — `signalslabs_mcp/server.py` · `get_brief`
✓ Ferramenta analyze_event que faz POST em /api/classify com o texto do evento — `signalslabs_mcp/server.py` · `analyze_event`
✓ Autenticação por Bearer lida da variável de ambiente SIGNALSLABS_API_KEY, sem tratamento além de cabeçalho — `signalslabs_mcp/server.py` · `_headers`
✓ Cliente HTTP com httpx e timeouts fixos de 30/60 s, devolvendo resp.text sem validação de esquema — `signalslabs_mcp/server.py` · `httpx.AsyncClient`
✓ Ponto de entrada trivial que apenas roda o servidor MCP — `signalslabs_mcp/server.py` · `main`

### belugatempo-dot/codebase-visualizer — descartar

- Código: 16 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código executável (nenhuma linguagem com bytes de código detectados); são só .md, .json, .html e .gitignore. — `README.md` · `codebase-visualizer`
✗ O repositório é um plugin de marketplace do Claude (manifesto de plugin), não uma ferramenta CLI ou biblioteca. — `.claude-plugin/plugin.json` · `plugin.json`
✗ Duplicação estrutural: os mesmos arquivos (SKILL.md, template.html, guias) aparecem duas vezes, na raiz e em skills/codebase-visualizer/, sem lógica compartilhada. — `skills/codebase-visualizer/SKILL.md` · `SKILL.md`
✗ É instrução/prompts em Markdown para um agente produzir visualizações (guia de análise e de storytelling), não um analisador de código. — `references/analysis-guide.md` · `analysis-guide.md`
✗ A 'visualização' é um template HTML (aparentemente Excalidraw) a ser preenchido manualmente pelo agente, não um gerador de diagramas. — `assets/template.html` · `template.html`
✗ Sem licença declarada em nenhum arquivo do repositório. — `package.json` · `package.json`

### bemyslavedarlin/cc-task-manager — descartar

- Código: 14 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.12 (skills completas) e 34.9 já cobrem skills de método; o restante (gerenciador de tarefas de sessão do Claude Code) não agrega nada além disso

✓ O único código executável do repositório é o instalador em shell, que começa com modo estrito e detecta o próprio diretório — `install.sh` · `REPO_DIR`
✓ Copia as pastas de skills ts, finalize e rs para ~/.claude/skills, removendo as versões anteriores — `install.sh` · `CLAUDE_DIR`
✓ Cria symlink do binário cctm para ~/.local/bin e o marca como executável — `install.sh` · `BIN_DIR`
✓ Remove arquivos legados de comandos (ts, finalize, fin, rs) de uma instalação anterior — `install.sh` · `cmd`
✓ Exige python3 presente antes de instalar, abortando com erro se ausente — `install.sh` · `python3`
✓ Avisa se o diretório de instalação não está no PATH e documenta que os hooks só funcionam na instalação como plugin — `install.sh` · `PATH`

### bizz84/ncov2019-api-and-webclient — descartar

- Código: 159 arquivos, 22 KB; linguagens: dart 37 arq., ts 7 arq., swift 4 arq., h 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente Flutter web com login e dashboard que consome Firebase Auth/Firestore e Cloud Functions — `web_client/lib/main.dart` · `MyApp`
✓ Endpoints HTTP que validam token Bearer e devolvem totais de casos de COVID-19 do Firestore — `api/functions/src/endpoints.ts` · `readAndValidateAccessToken`
✓ Troca de chave de autorização Basic por token de acesso com expiração de 1 hora via transação no Firestore — `api/functions/src/access-tokens.ts` · `generateNewToken`
✓ Geração automática de chaves sandbox e production por usuário criado e função callable para regenerar — `api/functions/src/authorization-keys.ts` · `regenerateAuthorizationKey`
✓ Atualização agendada dos dados no Firestore por pub/sub (cron 2h/14h) e endpoints públicos registrados — `api/functions/src/index.ts` · `scheduleFirestoreUpdate`
✓ Extensão utilitária para detectar ambiente Flutter web — `web_client/lib/platform_web.dart` · `PlatformWeb`
✓ Roteamento trivial com uma única rota de sign-in por e-mail — `web_client/lib/routing/router.dart` · `Router`
✓ UI de dashboard com páginas de chaves de autorização e tokens de acesso — `web_client/lib/app/dashboard/api_dashboard.dart` · `APIDashboard`

### blake3-team/blake3 — descartar

- Código: 109 arquivos, 118 KB; linguagens: rs 33 arq., c 11 arq., py 3 arq., h 2 arq., cpp 1 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo LICENSE único; tri-licença CC0/Apache-2.0/Apache-2.0-LLVM (LICENSE_CC0, LICENSE_A2, LICENSE_A2LLVM) presente na raiz e em b3sum/)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementação oficial em Rust do hash BLAKE3 com API incremental, keyed hash, derive_key e saída extensível (XOF) via OutputReader — `src/lib.rs` · `Hasher`
✓ Implementação portátil pura em Rust da função de compressão, sem SIMD, usada como base das variantes — `src/portable.rs` · `compress_in_place`
✓ Dispatch de implementações SIMD por cfg de compilação (AVX2, AVX-512, SSE2, SSE4.1, NEON, WASM SIMD) definido no build.rs — `src/lib.rs` · `Platform`
✓ Implementações SIMD chamando funções C via FFI, com verificação de limites antes da chamada insegura — `src/ffi_avx2.rs` · `hash_many`
✓ CLI b3sum em Rust com clap: modos --keyed, --derive-key, --check, --tag, mmap multithread via rayon — `b3sum/src/main.rs` · `hash_path`
✓ Implementação de referência em C com assembly para AVX2/AVX-512/SSE em Windows (MSVC/GNU) e Unix — `c/blake3_avx512.c` · `blake3_compress_xof_avx512`
✓ Bindings Rust para a implementação C, declarados apenas para teste e benchmark, não para produção — `c/blake3_c_rust_bindings/src/lib.rs` · `blake3_hasher`
✓ Vetores de teste determinísticos gerados e comparados contra a implementação de referência em todos os modos — `test_vectors/src/lib.rs` · `generate_json`

### bluzername/claude-code-terminal-title — descartar

- Código: 20 arquivos, 27 KB; linguagens: sh 6 arq., ps1 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas LICENSE dentro da skill))
- Serve ao zylos: nada
- Já no plano: não

✓ Hook UserPromptSubmit extrai o campo 'prompt' do JSON da entrada e define o título do terminal com limite de 40 caracteres — `skill/terminal-title/hooks/set-title-hook.sh` · `extract_prompt`
✓ Script emite a sequência de escape OSC 0 para /dev/tty ou stdout para renomear a janela do terminal — `skill/terminal-title/scripts/set_title.sh` · `emit_title`
✓ Variante PowerShell define o título via API Win32 SetConsoleTitle para contornar o Bash tool do Windows que remove bytes de controle — `skill/terminal-title/scripts/set_title.ps1` · `Get-HookTitle`
✓ Grava o título em ~/.claude/terminal_title de forma atômica (arquivo temporário + rename) para hooks de shell reaplicarem — `skill/terminal-title/scripts/set_title.sh` · `sanitize`
✓ Setup para zsh sobrescreve a função update_terminal_cwd do macOS Terminal.app para preservar o título entre prompts — `setup-zsh.sh` · `update_terminal_cwd`
✓ Empacota a skill como zip terminal-title.skill e instala em ~/.claude/skills — `scripts/build-skill.sh` · `build-skill`
✓ Integração opcional com o multiplexador Herdr renomeando o painel e publicando metadados via CLI externa — `skill/terminal-title/scripts/set_title.sh` · `emit_title`

### bonciarello/cyber-punk — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código aproveitável; no máximo o JSON de padrões CWE poderia inspirar conteúdo para o detector de injeção (14.7), mas sem implementação.
- Já no plano: não

✓ Repositório sem bytes de código de linguagem alguma; nenhum arquivo Rust no tree — `README.md` · `cyber-punk`
✓ Design de scanner de vulnerabilidades apenas como spec de documento — `docs/superpowers/specs/2026-04-11-security-vuln-scanner-design.md` · `security-vuln-scanner`
✗ Skill Claude definida apenas por documento Markdown (SKILL.md), não por implementação — `skills/cyber-punk/SKILL.md` · `SKILL.md`
✗ Script Python único para buscar dados de NVD, fora do escopo do gateway Rust — `skills/cyber-punk/assets/nvd-fetcher.py` · `nvd-fetcher`
✗ Padrões de vulnerabilidade como JSON de dados, não lógica executável — `skills/cyber-punk/assets/cwe-patterns.json` · `cwe-patterns`
✗ Empacotado como plugin do Claude (.claude-plugin), não como biblioteca ou crate — `.claude-plugin/plugin.json` · `plugin.json`
✗ Relatório via template Markdown, sem motor de análise em código — `skills/cyber-punk/assets/report-template.md` · `report-template`

### brentkastner/ai-qa-framework — descartar

- Código: 89 arquivos, 66 KB; linguagens: py 47 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um framework de QA de sites em Python com Playwright, fora do escopo de agentes Rust do zylos. No máximo, o conceito de registro de cobertura com assinaturas de teste inspira levemente avaliações do F22/F26, mas nada de código aproveitável.
- Já no plano: não

✓ CLI Click com comandos run/crawl/plan/execute/coverage/hint que orquestram o pipeline completo — `src/cli.py` · `cli`
✓ Orquestrador que coordena crawl, plano, execução, cobertura e relatórios em 5 estágios — `src/orchestrator.py` · `Orchestrator`
✓ Cliente de IA com suporte a Anthropic e Ollama, retry com backoff exponencial e parsing de JSON com reparo — `src/ai/client.py` · `AIClient`
✓ Autenticação automática em três níveis: seletores explícitos, heurística de formulário e fallback por visão do LLM — `src/auth/smart_auth.py` · `perform_smart_auth`
✓ Registro persistente de cobertura de testes com histórico por assinatura e contagem de regressões — `src/coverage/registry.py` · `CoverageRegistryManager`
✓ Analisador de lacunas de cobertura que identifica páginas não testadas, obsoletas e com falhas recentes — `src/coverage/gap_analyzer.py` · `analyze_gaps`
✗ Suíte real de testes pytest cobrindo executor, crawler, planner e relatórios — `tests/test_executor.py` · `test_executor`

### broofa/mime — descartar

- Código: 31 arquivos, 53 KB; linguagens: ts 7 arq., cjs 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe Mime mantém três mapas privados (extensão→tipo, tipo→extensão, tipo→conjunto de extensões) construídos a partir de dicionários passados no construtor — `src/Mime.ts` · `Mime`
✓ define() registra tipos em minúsculas, marca extensões com '*' como não-default e lança erro em conflito a menos que force=true — `src/Mime.ts` · `define`
✓ getType() extrai a extensão do caminho (removendo diretório e parâmetros) e consulta o mapa extensão→tipo — `src/Mime.ts` · `getType`
✓ getExtension() descarta parâmetros de header HTTP (ex.: charset) antes de resolver a extensão padrão do tipo — `src/Mime.ts` · `getExtension`
✓ _freeze() sobrescreve define para lançar erro e congela o objeto, tornando a instância padrão imutável — `src/Mime.ts` · `_freeze`
✓ Script de build baixa o mime-db via HTTP, resolve conflitos de extensão por pontuação (mime-score) e separa tipos standard/other conforme RFC 6838 — `scripts/build.ts` · `normalizeTypes`
✗ CLI Node que imprime o tipo MIME de um caminho ou a extensão reversa de um tipo com a flag --reverse — `src/mime_cli.ts` · `mime_cli`

### buffalowill/burpsuite-project-file-parser — descartar

- Código: 7 arquivos, 9 KB; linguagens: java 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Extensão Burp (API Montoya) que lê argumentos de linha de comando e despeja histórico do proxy em JSON antes de encerrar o Burp — `src/main/java/burp/BurpExtender.java` · `BurpExtender`
✓ Imprime o histórico do proxy como objetos JSON com request/response — `src/main/java/burp/BurpExtender.java` · `printProxyHistory`
✓ Imprime as entradas do siteMap em JSON — `src/main/java/burp/BurpExtender.java` · `printHistory`
✓ Exporta as issues do scanner como JSON com nome, severidade, confiança e host — `src/main/java/burp/BurpExtender.java` · `issueToJson`
✓ Filtra respostas do histórico por regex aplicada a cabeçalho e corpo — `src/main/java/burp/BurpExtender.java` · `processResponses`
✓ Serializa cabeçalhos HTTP para um JsonArray via Gson — `src/main/java/burp/BurpExtender.java` · `headersToJsonArray`
✓ Analisa as issues de auditoria do siteMap — `src/main/java/burp/BurpExtender.java` · `printAuditItems`

### anthropic/computer-use — indisponível

repositório inexistente ou privado

### anthropics/claude-cli-internal — indisponível

repositório inexistente ou privado
