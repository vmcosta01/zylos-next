# Catálogo — lote 021

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 6 · descartar 43 · indisponível 1 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [digital-process-tools/claude-remember](https://github.com/digital-process-tools/claude-remember) | garimpar | Pipeline real em Python/bash de memória de sessões para Claude Code (hooks, extração incremental de JSONL, consolidação por LLM), mas em shell/Python e com abordagem de arquivos Markdown — não reaproveitável diretamente como código, apenas como ideias. |
| 2 | [digital-process-tools/claude-supertool](https://github.com/digital-process-tools/claude-supertool) | garimpar | Código Python real e denso de um consolidador de ferramentas para o Claude Code; poucos mecanismos transferíveis ao zylos em Rust, mas as ideias de índice JIT de ferramentas e guarda de comandos brutos valem garimpo. |
| 3 | [docxbox/nerdygeek](https://github.com/docxbox/nerdygeek) | garimpar | Servidor MCP real em TypeScript para busca/diff de documentação com cache semântico persistente e descoberta ranqueada de docs oficiais — pequeno, mas com mecanismos concretos que o plano não detalha. |
| 4 | [dppdppd/rpm](https://github.com/dppdppd/rpm) | garimpar | Coleção de hooks/skills em shell e markdown para ciclo de vida de sessão do Claude Code (checkpoint pré/pós-compactação, handoff validado, captura de tarefas/learnings, monitor de contexto) — sem Rust, mas com mecanismos de memória de sessão e log de aprendizados que complementam itens do plano (37.6, 34.20, 37.2) |
| 5 | [drhalto/agentmako](https://github.com/drhalto/agentmako) | garimpar | Monorepo TypeScript/Node (não Rust) com código real de harness de agentes e inteligência de projeto via grafo, mas quase tudo já coberto pelas fases do plano; só o design de grafo de código e de contratos tipados de ferramenta vale garimpo |
| 6 | [elirantutia/vibeyard](https://github.com/elirantutia/vibeyard) | garimpar | Desktop Electron/TypeScript que orquestra CLIs de agentes (Claude, Codex, Copilot, Gemini) via PTY, hooks e perfis isolados; ideias aproveitáveis para o desktop e o laço do agente do zylos, mas é TS, não Rust, e a maior parte já é coberta pelo plano. |
| 7 | [devhimanshulohani/claude-agent-manager](https://github.com/devhimanshulohani/claude-agent-manager) | descartar | Código real é um único script sh (~2 KB) de colagem para hooks do Claude Code; nada mecanicamente reaproveitável para o projeto Rust. |
| 8 | [devoncarew/flutter-slipstream](https://github.com/devoncarew/flutter-slipstream) | descartar | Código Dart real e bem feito, mas é um inspetor MCP específico de apps Flutter (vm_service, DiagnosticsNode, ferramentas de tap/screenshot), sem nada reaproveitável para o stack Rust do zylos. |
| 9 | [diegosouzapw/omniroute](https://github.com/diegosouzapw/omniroute) | descartar | Gateway de modelos em TypeScript/Node com proxy MITM para CLIs de agentes; mecanismos são interessantes mas em pilha errada e já cobertos (ou supérfluos) no plano do zylos. |
| 10 | [dipakkrishnan/deep-review-skill](https://github.com/dipakkrishnan/deep-review-skill) | descartar | É um skill de prompts (Markdown) para revisão profunda de artigos, com apenas dois scripts utilitários de Python e um shell de empacotamento; nada reaproveitável para um projeto Rust de agentes. |
| 11 | [disposablebydefault/agent-synapse](https://github.com/disposablebydefault/agent-synapse) | descartar | Broker local de mensagens entre sessões Claude Code em TypeScript (~54 KB, sem testes) cujo papel já está coberto pelo plano do zylos em Rust. |
| 12 | [dmarchevsky/mash](https://github.com/dmarchevsky/mash) | descartar | Sem código de orquestração real: é apenas um script de instalação (bash) que copia arquivos Markdown de prompts/skills para o Claude Code/opencode; nenhum mecanismo executável de agentes além de texto instrutivo. |
| 13 | [dnlbox/fhir-format-skill](https://github.com/dnlbox/fhir-format-skill) | descartar | Skill de prompt para formatar FHIR em Markdown/JSON, sem mecanismo de código reutilizável para o zylos; só dois scripts Python de validação de metadados/benchmark. |
| 14 | [docusealco/docuseal-agent-skills](https://github.com/docusealco/docuseal-agent-skills) | descartar | Repositório sem nenhum código: é só documentação Markdown de skills (SKILL.md e referências de API/webhooks/embed) para agentes que usam a API do DocuSeal, nada mecanicamente reaproveitável ao zylos. |
| 15 | [dohyun468/claw-hwp](https://github.com/dohyun468/claw-hwp) | descartar | Plugin/skill para Claude Code que edita documentos HWP/HWPX coreanos via WASM rhwp e scripts Node/Python; não é orquestração de agentes nem mecanismo reaproveitável ao núcleo Rust do zylos. |
| 16 | [doitintl/doit-mcp-skills](https://github.com/doitintl/doit-mcp-skills) | descartar | Repositório sem nenhum código real: só Markdown (skills SKILL.md e referências), templates JSON/YAML de configuração e ícone — nenhum arquivo de código em qualquer linguagem. |
| 17 | [dominodatalab/domino-claude-plugin](https://github.com/dominodatalab/domino-claude-plugin) | descartar | Plugin de skills/documentação para o produto Domino Data Lab (Claude Code/Cursor/Gemini/OpenAI) com scripts de empacotamento e lint em Python/Bash; nada de mecanismo de agente reaproveitável em Rust. |
| 18 | [doncheli/don-cheli-sdd](https://github.com/doncheli/don-cheli-sdd) | descartar | Pacote de prompts/skills em Markdown para Claude Code com um runtime TypeScript que delega a CLIs externas; mecanismos já cobertos pelo plano e sem nada reaproveitável em Rust. |
| 19 | [dougwithseismic/workflow-toolkit](https://github.com/dougwithseismic/workflow-toolkit) | descartar | É um plugin Claude Code em bash/JS (hooks e skills markdown) para diário/tarefas/issues locais, sem Rust nem mecanismo novo que o plano do zylos já não cubra melhor. |
| 20 | [draftedlabs/drafted-learn](https://github.com/draftedlabs/drafted-learn) | descartar | Plugin de marketing para terminal: um único script JS que sorteia um 'fact' de um JSON e desenha uma caixa com spinner e CTA; nada de agentes, orquestração ou mecanismo reaproveitável. |
| 21 | [drnabeelkhan/maxim](https://github.com/drnabeelkhan/maxim) | descartar | Pacote comercial de skills/hooks/servidores MCP para Claude Code com motor de licenciamento (BUSL); nada é Rust nem mecanismo reaproveitável que o plano não cubra. |
| 22 | [dropelikeit/pr-comments-resolver](https://github.com/dropelikeit/pr-comments-resolver) | descartar | Repositório de empacotamento de skills em Markdown (kernel + snippets por agente) com scripts de build/validação em shell e Python; não há mecanismo Rust de agentes reutilizável para o zylos. |
| 23 | [dstrupl/vardoger](https://github.com/dstrupl/vardoger) | descartar | Código Python real, mas é um utilitário de personalização de regras para hosts de código de terceiros (Cursor, Codex, etc.), não orquestração de agentes e sem mecanismo reaproveitável ao zylos em Rust; além disso, a etapa de análise é um stub declarado. Há código real (152 arquivos, CLI, servidor MCP, writers/readers por plataforma), mas o domínio não é orquestração de agentes: é um gerador de arquivos de regras/personalização por host, com a análise central ainda placeholder. O que existe é conversão de histórico de sessões em regras markdown — os leitores de histórico (JSONL de Claude Code, Codex, Cursor, Cline) poderiam inspirar o item 34.2 do plano (fixtures gravadas de rastro), mas o plano já cobre personalização de instruções em 37.2 e memória em 34.20/22.x. |
| 24 | [dtsong/agentic-council](https://github.com/dtsong/agentic-council) | descartar | Coleção de agentes/skills como arquivos Markdown para plugin do Claude (prompts, não código executável); os únicos códigos reais são um renderizador de página em Python e templates JS acoplados ao Workflow tool do Claude, nada reaproveitável em Rust pelo plano. |
| 25 | [duanyytop/agents-radar](https://github.com/duanyytop/agents-radar) | descartar | É um agregador TypeScript de digestões de notícias de IA (GitHub Actions + MCP em Cloudflare Worker), sem relação arquitetural com o núcleo Rust de agentes do zylos; o plano já cobre rastreamento/RAG/MCP de forma mais profunda. |
| 26 | [dudgns0908/atelier](https://github.com/dudgns0908/atelier) | descartar | É um plugin/pacote de skills e scripts Python para Claude Code (prompts .md, avaliação de gatilhos, empacotamento), sem Rust e sem mecanismo de agente/orquestração executável que o zylos não já cubra. |
| 27 | [duendesoftware/duende-skills](https://github.com/duendesoftware/duende-skills) | descartar | É essencialmente um pacote de skills em Markdown para produtos Duende IdentityServer/OAuth, com shell scripts de empacotamento e avaliação; nada de código de agentes/orquestração reutilizável pelo zylos. |
| 28 | [dvkolm/claude-plugin-manager](https://github.com/dvkolm/claude-plugin-manager) | descartar | Gerenciador web local de plugins do Claude Code em TypeScript/Node, escopo específico do ecossistema Claude, sem mecanismo reaproveitável que o plano zylos não cubra melhor. |
| 29 | [dynatrace/dynatrace-for-ai](https://github.com/dynatrace/dynatrace-for-ai) | descartar | Pacote de skills/documentação e scanners/migradores em Python específicos do Dynatrace (DQL, Config v1, Davis), sem mecanismo genérico de agentes aproveitável ao zylos. |
| 30 | [echoo19/decision-simulator](https://github.com/echoo19/decision-simulator) | descartar | Não há código real: 14 arquivos, todos Markdown/JSON de plugin de prompts para Claude, sem nenhuma linha de código executável. |
| 31 | [editorialos/editorial-os](https://github.com/editorialos/editorial-os) | descartar | Sem nenhum código real: 21 arquivos, todos Markdown/JSON de configuração (skills, commands e plugin do Claude como prompts em .md), zero bytes de código em qualquer linguagem. |
| 32 | [editorialos/pinterest-marketing-strategist](https://github.com/editorialos/pinterest-marketing-strategist) | descartar | Repositório sem nenhum código: são só arquivos Markdown (prompts, skills e comandos para Claude) e JSON de manifesto, nada executável ou reaproveitável ao zylos. |
| 33 | [edouard-claude/snip](https://github.com/edouard-claude/snip) | descartar | Ferramenta em Go que comprime a saída de comandos de shell e instala hooks PreToolUse para agentes CLI; é real e útil, mas não é orquestração de agentes e depende do ecossistema de hooks do Claude Code/Codex, fora do escopo Rust do zylos |
| 34 | [edwingao28/excalidraw-toolkit](https://github.com/edwingao28/excalidraw-toolkit) | descartar | Toolkit JavaScript para edição de diagramas Excalidraw via MCP/Claude Code, sem relação com agentes Rust, gateway ou orquestração do zylos. |
| 35 | [efficientcontext/clawtasks](https://github.com/efficientcontext/clawtasks) | descartar | É um dataset/benchmark de avaliação (comparação Direct vs ContextPilot via OpenClaw+SGLang) e fixtures de workspace, sem código de agente/orquestração reaproveitável em Rust. |
| 36 | [egnyte/egnyte-for-ai](https://github.com/egnyte/egnyte-for-ai) | descartar | Repositório sem nenhum código executável: são só arquivos de documentação/prompt (skills e rules em Markdown) para agentes usarem a API do Egnyte, nada reaproveitável para o zylos. |
| 37 | [egonex-ai/understand-anything](https://github.com/egonex-ai/understand-anything) | descartar | Plugin Claude/Copilot em TypeScript para gerar grafo de conhecimento de repositório (docs/dashboard), não agente de IA nem orquestração em Rust; nada mecanicamente reaproveitável ao zylos além de conceitos já cobertos. |
| 38 | [ej-technologies/jprofiler-mcp](https://github.com/ej-technologies/jprofiler-mcp) | descartar | Não há código real: 8 arquivos, zero bytes de código, apenas configs de plugin (plugin.json, .mcp.json), workflows de CI e documentação |
| 39 | [elchulito88/claudeception](https://github.com/elchulito88/claudeception) | descartar | Não há código real: é só documentação/skills em Markdown e um script de hook que imprime um lembrete de avaliar conhecimento; nada executável de agentes. |
| 40 | [elder-plinius/g0dm0d3](https://github.com/elder-plinius/g0dm0d3) | descartar | App de chat TypeScript/Next.js para jailbreak de LLMs (prompt GODMODE, ofuscação, corrida de modelos) sem nenhum código Rust nem mecanismo de agente/orquestração que o plano não cubra melhor; licença AGPL restritiva. |
| 41 | [ellipsis-labs/vulcan-cli](https://github.com/ellipsis-labs/vulcan-cli) | descartar | É uma CLI de trading de perpétuos na Solana (Phoenix DEX), não um framework de agentes: os mecanismos genéricos que tem (instalador de skills, servidor MCP stdio, log de ações do agente) já são cobertos pelo plano e o domínio de criptofinanceiro não serve ao zylos. |
| 42 | [embabel/embabel-agent](https://github.com/embabel/embabel-agent) | descartar | Framework JVM (Kotlin/Spring) de agentes com planejamento GOAP e A2A, mas tudo que oferece já está coberto pelo plano do zylos em outro ecossistema e em Rust; nada mecanicamente reaproveitável para um projeto Rust/Leptos/Tauri. |
| 43 | [emergent-wisdom/sema](https://github.com/emergent-wisdom/sema) | descartar | Vocabulário/ontologia de 'padrões cognitivos' em Python com servidor MCP para consultá-la — sem mecanismo de agente reutilizável e em domínio distinto do que o plano já cobre. |
| 44 | [emgiezet/braindrain](https://github.com/emgiezet/braindrain) | descartar | Script bash de statusline para o Claude Code que só mostra tokens usados; não é código de agentes/orquestração e não há Rust. |
| 45 | [emory/asd-audhd-pai-skills](https://github.com/emory/asd-audhd-pai-skills) | descartar | Sem nenhum código real: 4 arquivos, 0 bytes de código, apenas documentação (README, CLAUDE.md e um SKILL.md de marcação); nada aproveitável para o zylos. |
| 46 | [enalbenerraw/blanewarrene](https://github.com/enalbenerraw/blanewarrene) | descartar | Coleção de plugins de skills/prompts para Claude Code (markdown) mais um exportador Python de Apple Notes; sem Rust, sem orquestração de agentes reaproveitável e licença inexistente na raiz. |
| 47 | [endorlabs/ai-plugins](https://github.com/endorlabs/ai-plugins) | descartar | É um kit de plugins/prompts em Markdown para segurança de aplicações (Endor Labs) espelhado em vários harnesses, sem motor de agentes reaproveitável em Rust; o código Python/sh existente é wrapper de CLI do fornecedor e validação de pacote. |
| 48 | [ennio-datatide/ultrapowers](https://github.com/ennio-datatide/ultrapowers) | descartar | Coleção de skills/hooks em Markdown e shell para Claude Code/Codex/OpenCode, sem mecanismo Rust reaproveitável que o plano não cubra |
| 49 | [ennio-datatide/ultrapowers-dev](https://github.com/ennio-datatide/ultrapowers-dev) | descartar | Repositório sem nenhum código real: só 64 arquivos Markdown de skills/documentação e assets; zero bytes de código em qualquer linguagem. |
| 50 | [en/copilot](https://github.com/en/copilot) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### digital-process-tools/claude-remember — garimpar

- Código: 606 arquivos, 388 KB; linguagens: sh 36 arq., py 31 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias úteis para a F22 e F37.3: quarentena de trechos não lidos com sidecar separado, guarda contra eco do prompt que envenena a memória, posição incremental de extração tolerante a arquivos corrompidos, e definição única de padrão compartilhada entre linguagens. O código em si (bash/Python, arquivos Markdown, resumo por LLM) não deve ser portado, pois o zylos usa memória semântica local (ONNX + sqlite-vec).
- Já no plano: F22 (22.1-22.8, memória semântica e RAG), F37.3 (ganchos do laço do agente), 35.8 (contexto em camadas); quarentena de envelope e guarda anti-eco não aparecem explicitamente no plano

✓ Extrai trocas humano/assistente de transcrições JSONL de múltiplos hosts (Claude Code, Codex, Antigravity) com extração incremental por posição salva — `pipeline/extract.py` · `extract_session`
✓ Registra quarentena de trechos não lidos em sidecar JSON separado, com estado de três valores (ausente vs. ilegível) — `pipeline/extract.py` · `read_unread_envelope_status`
✓ Consolida arquivos de staging diários em recent.md e archive.md via chamada a modelo (Haiku) com delimitadores estruturados — `pipeline/consolidate.py` · `consolidate`
✓ Detecta eco do prompt na resposta do modelo para evitar envenenamento da memória (guarda negativa em vez de positiva) — `pipeline/consolidate.py` · `_echoes_the_prompt`
✓ Remove fence de código que envolve a saída do modelo, caminhando pilha de fences segundo gramática CommonMark — `pipeline/consolidate.py` · `_strip_wrapping_fence`
✓ Define uma única fonte para o padrão de cabeçalho de entrada de memória, consumida por shell via grep -E e por Python — `pipeline/entry_header.py` · `ENTRY_HEADER_ERE`
✓ Valida session_id rejeitando traversal de caminho e ':' para evitar Alternate Data Stream no NTFS — `pipeline/extract.py` · `_validate_session_id`
✗ Hooks do Claude Code com ganchos antes/depois de save, session start e post-tool para backup/restauração git da memória — `hooks/hooks.json` · `hooks.codex.json`

### digital-process-tools/claude-supertool — garimpar

- Código: 226 arquivos, 200 KB; linguagens: py 203 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias garimpáveis para o F37 (paridade com o Claude Code) e F14: o mapeamento 'guarda de comando bruto -> ferramenta canônica' com os quatro estados (incluindo UNDECIDED nunca tratado como OK) e o índice JIT que carrega documentação de ferramenta sob demanda para economizar contexto. O código em si é Python acoplado ao ecossistema Claude Code/gh CLI, então só a mecânica conceitual transfere.
- Já no plano: parcial: F37 (37.3 ganchos do laço, 37.4 modos de permissão, 37.12 skills com carregamento progressivo) e 14.2 (perfil da ferramenta) cobrem parte; o índice JIT e a guarda de comando bruto com estados de recusa não aparecem explicitamente

✓ Dispatch em partes carregadas por _load_part que falha com erro claro se um módulo .py estiver ausente da instalação, e versiona como 0.66.0 — `_supertool.py` · `_load_part`
✓ Guarda que tokeniza comandos de shell como um shell faria e decide entre BLOCKED/OK/NOT COVERED/UNDECIDED se um op do registro substitui o comando bruto, com hook PreToolUse que aplica isso a cada chamada Bash — `_shipped_reference.py` · `guard`
✓ Catálogo de ops que lê .supertool.json e presets .json em presets/, revelando docs e marcadores de segurança por op (builtin-ops, aliases) — `_supertool_catalog.py` · `op_ops`
✓ Configuração com listas de exclusão de ruído e de segredos (chaves SSH, .env, .pem, netrc) aplicadas a glob/grep, mais detecção de marcadores de conflito git no config — `_supertool_config.py` · `_CREDENTIAL_STEMS_SPELLED_APART_2734`
✓ Índice JIT de contexto de ferramentas (.claude/jit-context/tools/00-manual/00-index.tsv) para carregar manual sob demanda em vez de enviar tudo ao modelo — `.claude/jit-context/tools/00-manual/00-index.tsv` · `supertool-no-cut`
✓ Ops em lote (batch) que misturam leituras e mutações num único payload com validação e rollback por op — `_shipped_reference.py` · `batch`
✓ Hook pre_bash com regras embarcadas e autoteste próprio em hooks/ — `hooks/pre_bash_guard.py` · `shipped_rules`
✗ Validadores por arquivo (cargo-check, ruff, shellcheck, gitleaks etc.) com ajuda comum em validators/common/ que resolve binário e varre NDJSON — `validators/cargo-check/cargo-check.py` · `bin_resolve`

### docxbox/nerdygeek — garimpar

- Código: 75 arquivos, 42 KB; linguagens: ts 25 arq., mjs 2 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O diff_docs com classificação de mudanças breaking/deprecated serve como referência para o item 34.6 (operações de leitura aprendidas sobre sites sem API) e para o RAG do F22 (fatiamento e ranking de docs). O SemanticCache persistente e o ranqueamento de docs oficiais podem inspirar economia de tokens do 25.2 e o índice de documentação; o servidor MCP stdio/HTTP é apenas exemplo concorrente do F27A.
- Já no plano: 34.6, F22, 25.2, F27A

✓ Cache semântico em memória com fallback em store persistente, TTL configurável e contadores de hit/miss por camada — `src/cache.ts` · `SemanticCache`
✓ Descoberta da documentação oficial de frameworks via busca no DuckDuckGo com pontuação heurística de resultados e sondagem direta de domínios — `src/discovery.ts` · `discoverFrameworkDocs`
✓ Detecção de stack por regras de palavras-chave e dependências do package.json, com pontuação por correspondência — `src/detector.ts` · `detectStack`
✓ Extração estruturada de mudanças de changelogs classificadas em removed/deprecated/breaking/new por regex e hierarquia de headings — `src/diffDocs.ts` · `extractStructuredDiffEntries`
✓ Ferramenta diff_docs com retry, busca do changelog, recorte da seção entre versões e envelope com fontes e confiança — `src/diffDocs.ts` · `diff_docs`
✓ Extração de texto de páginas removendo banners de consentimento e nav, mais coleta de blocos de código relevantes — `src/extractor.ts` · `extractRelevantCodeBlocks`
✓ Handles estáveis e slugificados por ferramenta/stack/versão/seed para referenciar documentos recuperados entre chamadas — `src/handles.ts` · `createDocHandle`
✓ Camada HTTP com rate limit por janela, além de servidor MCP tanto via stdio quanto HTTP — `src/config.ts` · `config`

### dppdppd/rpm — garimpar

- Código: 70 arquivos, 21 KB; linguagens: sh 22 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência de mecanismo, não de código (é shell/bash, não Rust): o checkpoint pré/pós-compactação e a captura de learnings em jsonl complementam o 37.6 (compactação com foco) e o 34.20 (memória em três camadas); a validação de handoff com campos obrigatórios poderia inspirar o 37.21 (sessões portáteis) e o 37.5 (checkpoints).
- Já no plano: 37.6, 37.5, 34.20, 37.2 cobrem parcialmente; nenhum item cobre explicitamente a validação de handoff nem o monitor de % restante da janela

✓ Hook PostToolUse que monitora tokens reais de contexto lendo usage do transcript (input+cache_read+cache_creation), correndo a cada 10ª chamada de ferramenta, e sugere /compact ou /session-end quando restam <10% da janela — `hooks/context-monitor.sh` · `USAGE`
✓ Hook PreCompact que grava snapshot de recuperação com tarefa ativa extraída do marker, estado do git (branch, modified/staged) e excerpts de learnings em arquivo de estado — `hooks/pre-compact.sh` · `STATE_FILE`
✓ Hook PostCompact que lê compact_summary do stdin, persiste em arquivo datado em past/compact/ e o linka do log diário para sobreviver a /clear — `hooks/post-compact.sh` · `SUMMARY_REF`
✓ Hook Stop que valida se o handoff do /session-end está bem-formado: exige past/$TODAY.md com seções Accomplished e Next, ~rpm-last-session com campos task/ended/next, e deduplica via flag por commit — `hooks/handoff-validator.sh` · `ERRORS`
✓ Hook SessionEnd que detecta sessões encerradas sem /session-end e grava stub no log diário com reason, contagem de arquivos não commitados e ação sugerida — `hooks/session-end.sh` · `REASON`
✓ Scoring compartilhado para casar tarefas nativas com tasks.org: confiança inteira 0-100 por igualdade, contenção ou Jaccard de palavras — `hooks/_scoring.sh` · `confidence`
✓ Diretivas comportamentais compartilhadas injetadas no início de sessão e pós-compactação, incluindo regra de capturar trabalho futuro no backlog e delegação agressiva a subagentes — `hooks/_directives.sh` · `emit_rpm_directives`
✓ Plugin com estrutura de skills em SKILL.md, agents em .md e testes bats (24 arquivos de teste), com marketplace.json do Claude Code — `.claude-plugin/marketplace.json` · `plugin`

### drhalto/agentmako — garimpar

- Código: 850 arquivos, 28 KB; linguagens: ts 468 arq., tsx 34 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O design do grafo de código (arestas com exatidão e plano de mudança por dependência) pode informar o item 34.3 e a rodada F38 (codegraph/CodeWiki); os contratos zod tipados por ferramenta (tool-*-schemas) são um bom modelo para o esquema de ferramentas do item 30.5. O resto (harness, memória, permissões, MCP) é redundante com F14/F22/F27/F37 e está em Node, não em Rust.
- Já no plano: F27 (27.1-27.28), F30 (30.5), F37 (37.12, 37.13), F38 (codegraph, CodeWiki), 34.3

✓ Contratos completos de grafo de projeto com nós (arquivo, símbolo, rota, tabela, policy) e arestas tipadas com exatidão 'exact' vs 'heuristic' e inventário de arestas — `packages/contracts/src/graph.ts` · `GraphEdgeExactnessSchema`
✓ Grafo gera plano de mudança com superfícies diretas/dependentes e passos ordenados por dependência — `packages/contracts/src/graph.ts` · `ChangePlanResult`
✓ Motor de permissões e subagentes como módulos separados do harness — `packages/harness-core/src/index.ts` · `sub-agent-tools`
✓ SDK de extensões tipado com manifest e capacidades (fonte de projeto, esquema, provedor de modelo, ferramenta, transporte) — `packages/sdk/src/index.ts` · `ExtensionManifest`
✓ Runtime de ferramentas com pool de ProjectStore por processo, cache de índice quente e resolução de projeto por contexto de chamada — `packages/tools/src/runtime.ts` · `withProjectContext`
✓ Logging estruturado com contexto por requisição via AsyncLocalStorage e spans com duração — `packages/logger/src/index.ts` · `runWithContext`
✓ Store SQLite com módulos de embeddings, memórias, unidades semânticas, recall e confiança de projeto — `packages/store/src/index.ts` · `project-store-embeddings`
✗ Harness central de agentes com resolução de modelos, fallback de provedor, compactação de contexto, retomada de sessão e agregação de custo — `packages/harness-core/src/index.ts` · `createLogger`

### elirantutia/vibeyard — garimpar

- Código: 537 arquivos, 70 KB; linguagens: ts 279 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias de referência para o F19/F20: hooks instalados no CLI externo com matriz de versões, isolamento de credenciais por perfil, extração de custo/contexto/rate-limit do status line, e importação de cookies do navegador (já prevista no 32.14). Não há código Rust aproveitável diretamente; é mais um catálogo de técnicas do que componentes reutilizáveis.
- Já no plano: F19 (desktop), 32.14 (cookies importados do navegador), 37.3 (ganchos do laço do agente), 27.9/27.10 (agentes externos Claude/Codex), 35.7 (filtro de dados sensíveis); o que não é coberto: matriz de versões de hooks por CLI e isolamento de keychain por perfil

✓ App Electron que valida provedores CLI instalados, instala hooks e scripts de status por provedor e gerencia janelas/encerramento limpo — `src/main/main.ts` · `initAutoUpdater`
✓ Gerenciador de PTY que mata todas as sessões no encerramento e relay de dados de terminal para o renderer, com encaminhamento a sessões P2P compartilhadas — `src/main/main.ts` · `killAllPtys`
✓ Lê servidores MCP, agentes, skills e comandos das configurações do Claude Code (settings.json, .mcp.json, plugins instalados) por escopo user/projeto — `src/main/claude-cli.ts` · `readMcpServers`
✓ Matriz de versões mínimas do Claude Code para cada evento de hook, com comparação semver e fallback seguro quando a versão não é detectável — `src/main/claude-hook-versions.ts` · `CLAUDE_HOOK_MIN_VERSIONS`
✓ Detecção de isolamento de credenciais no macOS Keychain por perfil (hash do config dir), bloqueando perfis em builds que compartilham uma entrada só — `src/main/claude-keychain.ts` · `profileKeychainIsolated`
✓ Importação de cookies/perfis do Chrome com descriptografia específica por SO (Linux, macOS, Windows) — `src/main/chrome-import/decrypt.ts` · `decrypt`
✓ Painel de sessão que extrai custo, janela de contexto e rate limits por conta a partir do status line e converte em eventos de inspeção — `src/renderer/index.ts` · `onCostData`
✓ Watchers de arquivos, git e configuração com limpeza explícita no encerramento do app — `src/main/git-watcher.ts` · `stopGitWatcher`

### devhimanshulohani/claude-agent-manager — descartar

- Código: 10 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F37 37.1 (fila/registro de PRs e agentes), 37.13 (subagentes declarados), 37.3 (ganchos do laço do agente) já cobrem registro e hooks de subagentes

✓ Script bash chamado pelo hook SubagentStop que recebe JSON via stdin e exige node para parsear — `bin/update-registry.sh` · `INPUT=$(cat)`
✓ Mantém registro de agentes em registry.json e aborta se o arquivo não existe — `bin/update-registry.sh` · `registryPath`
✓ Trava de concorrência por mkdir atômico com retry de 50 tentativas — `bin/update-registry.sh` · `lockDir`
✓ Procura agente pelo taskId no registro e encerra sem erro se não achar — `bin/update-registry.sh` · `registry.agents.find`
✓ Faz gravação atômica do registro (tmp + rename) e libera a trava no finally — `bin/update-registry.sh` · `tmpPath`
✓ Extrai branch, commit e filesChanged por regex de um arquivo de resultado texto — `bin/update-registry.sh` · `filesChanged`

### devoncarew/flutter-slipstream — descartar

- Código: 101 arquivos, 85 KB; linguagens: dart 37 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: nada
- Já no plano: não (a área de MCP servidor já é coberta por 27.1–27.5; ferramentas de navegador/dispositivo por 32.13/34.24, todas Rust e sem relação com Flutter)

✓ Servidor MCP com 15 ferramentas registradas para rodar, recarregar e inspecionar apps Flutter — `lib/src/inspector/inspector_mcp.dart` · `InspectorMCPServer`
✓ Gerencia subprocesso `flutter run --machine` com seleção automática de dispositivo e hot reload/restart — `lib/src/inspector/app_session.dart` · `AppSession.start`
✓ Acesso 1:1 às extensões de serviço `ext.slipstream.*` e `ext.flutter.*` do VM service — `lib/src/inspector/flutter_service_extensions.dart` · `FlutterServiceExtensions`
✓ Modelo simplificado de nós de diagnóstico da árvore de widgets parseado do JSON do inspetor — `lib/src/inspector/diagnostics_node.dart` · `DiagnosticsNode`
✓ Sumarizadores de FlutterError em texto compacto/detalhado para consumo por agente MCP — `lib/src/inspector/error_summarizers.dart` · `compactSummarizer`
✓ Formatador de detalhes de layout (constraints, size, parentData) em texto para o cliente MCP — `lib/src/inspector/layout_formatter.dart` · `formatLayoutDetails`
✓ Coerções lenientes de argumentos MCP (int/bool como strings) desativando a validação automática do dart_mcp — `lib/src/utils.dart` · `coerceInt`
✗ Geração de stubs de classes/bibliotecas Dart (shorthand) como ferramenta MCP — `lib/src/shorthand/stub_emitter.dart` · `stub_emitter`

### diegosouzapw/omniroute — descartar

- Código: 32036 arquivos, 62 KB; linguagens: ts 5945 arq., tsx 1221 arq., mjs 690 arq., sh 37 arq., jsx 26 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é tudo Node/TS, e o que poderia valer (roteamento entre provedores, ACP, avaliação de modelos) já está coberto pelas fases F27, F28 e itens como 34.11/37.7 do plano. No máximo, o desenho do proxy MITM local com CA dinâmica é referência conceitual para o 32.13, não código reaproveitável.
- Já no plano: F27 (ACP: 27.15–27.28; MCP: 27.1–27.7), F28 (provedores/roteamento: 28.1–28.6), 37.7 (cache de prompt/custo), 34.11 (conselho multiprovedor), 32.13 (terminais para agentes de terceiros)

✓ Proxy MITM standalone que intercepta CONNECT TLS de hosts de CLIs de agentes (antigravity/googleapis), com carga de alvos dinâmicos via targets.json e bypass por glob em bypass.json — `src/mitm/server.cjs` · `loadDynamicTargets`
✓ Emissão de certificados dinâmicos por host com CA raiz e SNICallback, alternável por MITM_CERT_MODE — `src/mitm/server.cjs` · `loadRootCaSslOptions`
✓ Sanitização de mensagens de erro que mascara caminhos absolutos de arquivos-fonte para não vazar stack em corpos HTTP/SSE — `src/mitm/server.cjs` · `sanitizeErrorMessage`
✓ Camada ACP que detecta agentes de CLI instalados e gerencia sessões via registry/manager — `src/lib/acp/index.ts` · `AcpManager`
✓ Pool de navegadores Playwright opcional para executores via web (claude-web, duckduckgo-web, grok) com aquecimento e cache de cookies — `packages/browser-pool/src/index.ts` · `acquireBrowserContext`
✓ Domínio de avaliação de saúde de modelos com auto-cura e templates de combos automáticos — `src/domain/assessment/index.ts` · `SelfHealer`
✓ Persistência de conexões de provedores, nós e chaves de API em módulos de banco próprios — `src/models/index.ts` · `createProviderConnection`
✗ Encaminhamento transparente das respostas do proxy para o roteador OpenAI-compatível local (/v1/chat/completions e /v1/messages) — `src/mitm/server.cjs` · `ROUTEER_BASE_URL`

### dipakkrishnan/deep-review-skill — descartar

- Código: 20 arquivos, 5 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script shell apenas empacota a pasta do skill em um zip (mkdir, cp -R, zip -rq) para upload no Claude.ai, sem lógica de agentes — `scripts/package-skill.sh` · `SKILL_SRC`
✓ Script Python extrai título e texto de um PDF local com PyMuPDF e imprime resultado em JSON ou texto — `skills/deep-review/scripts/extract_pdf_text.py` · `parse_args`
✓ Script Python baixa PDF do arXiv validando URL abs/pdf e conferindo o magic bytes %PDF antes de gravar — `skills/deep-review/scripts/fetch_arxiv_pdf.py` · `arxiv_url_to_pdf_url`
✗ O mecanismo principal do repositório (protocolo de orquestração, rubrica, calibração) vive só em documentos Markdown, não em código — `skills/deep-review/references/orchestrator_protocol.md` · `orchestrator_protocol.md`
✗ Empacotamento e distribuição são via manifests de plugin do Claude/Codex, não biblioteca ou serviço executável — `.claude-plugin/plugin.json` · `plugin.json`

### disposablebydefault/agent-synapse — descartar

- Código: 19 arquivos, 54 KB; linguagens: ts 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: Coordenação/mensagens entre agentes já coberta por 31.3/31.4 (F31), 34.3, 37.13/37.15 (F37) e A2A/ACP (27.17-27.28); SSE de eventos por 16.9 e 32.12; daemon por F20

✓ Broker HTTP local que registra agentes, enfileira mensagens por destinatário e expõe rotas /register, /send, /drain/:name, /stream/:name e /agents com token Bearer — `src/broker.ts` · `startBroker`
✓ Persistência de filas em JSONL gravado com modo 0o600, recarregado na subida do broker — `src/broker.ts` · `persistQueues`
✓ SSE usado só como aviso (hint) — o corpo da mensagem é recuperado por /drain, com keepalive e reconexão automática — `src/broker.ts` · `notifyViaSSE`
✓ Servidor MCP em stdio com ferramentas send_message, check_messages, list_agents, register_agent e rename_agent sobre o SDK @modelcontextprotocol — `src/channel.ts` · `toolDefs`
✓ Cliente SSE que re-registra o agente e reconecta a cada 2s, tratando 401 e quedas de conexão — `src/channel.ts` · `connectSSE`
✓ CLI com setup, create-agent, broker start/stop/status e uninstall, gerando token de 32 bytes e instalando MCP, hooks e status line nas configurações do Claude Code — `src/cli.ts` · `setup`
✓ Auto-início do broker: spawn detached com PID file e espera de /health por até 3 segundos — `src/config.ts` · `spawnBroker`
✓ Presença derivada de SSE vivo ou última atividade dentro de um TTL de 60s, não só do socket — `src/types.ts` · `PRESENCE_TTL_MS`

### dmarchevsky/mash — descartar

- Código: 47 arquivos, 14 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O único arquivo executável do repositório é um instalador bash que baixa o tarball ou clona o repositório e copia arquivos Markdown de skill para ~/.claude e ~/.config/opencode — `install.sh` · `MASH_REPO`
✓ O instalador detecta clientes de IA pelo PATH e aceita flags para escolher o alvo da instalação — `install.sh` · `HAS_OPENCODE`
✓ Há verificação de versão instalada contra o arquivo VERSION para pular reinstalação, com flag para forçar — `install.sh` · `INSTALLED_VERSION`
✓ O instalador injeta permissão de leitura do diretório da skill nas configurações globais do Claude Code e configuração external_directory no opencode — `install.sh` · `MASH_READ_PATTERN`
✓ A instalação termina inserindo uma seção marcada no CLAUDE.md do projeto descrevendo o fluxo de comandos (init, plan, dev, fix, status) — `install.sh` · `MASH_SECTION`
✓ O 'orquestrador' são apenas documentos de personas e fluxos em Markdown (personas de dev/qa/arquiteto, templates de progresso), sem nenhum runtime que os execute — `skills/mash/SKILL.md` · `SKILL.md`
✗ Não há arquivo de licença no repositório e os 47 arquivos somam 14 KB, com sh como única linguagem de código — `CHANGELOG.md` · `CHANGELOG.md`

### dnlbox/fhir-format-skill — descartar

- Código: 43 arquivos, 6 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Valida arquivos de resultado de benchmark exigindo exatamente 10 entradas com IDs R1-R5 e N1-N5 e URLs nas fontes — `benchmark/validate_results.py` · `validate_file`
✓ Valida entrada por entrada os campos obrigatórios de cada resultado (query_id, answer, sources) — `benchmark/validate_results.py` · `validate_entry`
✓ Confere consistência de plugin.json e marketplace.json (nome, homepage, repositório, versão) para publicação como plugin do Claude — `scripts/validate_metadata.py` · `extract_frontmatter_name`
✓ Falha com ValueError quando um campo não bate; é a única lógica de erro dos dois scripts — `scripts/validate_metadata.py` · `fail`
✓ Página de documentação é um app React/Vite estático, sem relação com agentes — `docs/page/src/App.tsx` · `App`
✗ O conteúdo central é um SKILL.md dentro de um pacote de plugin .claude-plugin, não biblioteca nem serviço — `skills/fhir-format/SKILL.md` · `SKILL.md`

### docusealco/docuseal-agent-skills — descartar

- Código: 95 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada como código. No máximo, o formato de SKILL.md com referências por endpoint é um exemplo de empacotamento de skill (contexto do item 37.12), mas o plano já cobre skills e o conteúdo é específico do DocuSeal.
- Já no plano: 37.12 (skills completas) e 34.8 (skill gerada de CLI/API) cobrem genericamente esse tipo de artefato; nada específico deste repo.

✓ Repositório com 95 arquivos, todos Markdown/JSON, e zero bytes de código em qualquer linguagem — `README.md` · `docusealco/docuseal-agent-skills`
✓ Skill de CLI do DocuSeal definida só como documentação de agente — `skills/docuseal-cli/SKILL.md` · `docuseal-cli`
✓ Skill de uso da API via código documentada apenas com páginas de referência de endpoints — `skills/docuseal-code/SKILL.md` · `docuseal-code`
✓ Documentação de embed de formulários de assinatura para frameworks JS, sem código executável — `skills/docuseal-code/references/embed/form-builder-react.md` · `form-builder-react`
✗ Referências de endpoints REST do DocuSeal (criar submission, template, webhooks), sem implementação — `skills/docuseal-code/references/api/create-a-submission.md` · `create-a-submission`
✗ Referências de webhooks (submission, template, form) apenas como docs de API — `skills/docuseal-code/references/api/use-webhooks.md` · `use-webhooks`
✗ Pacotes de plugin para agentes externos (Claude, Codex, Cursor) só como manifestos JSON — `.claude-plugin/plugin.json` · `plugin.json`

### dohyun468/claw-hwp — descartar

- Código: 101 arquivos, 1076 KB; linguagens: js 7 arq., py 4 arq., mjs 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — domínio de documento coreano HWP, voltado a skill de Claude Code em JS/Python; o plano já cobre skills e ferramentas de documento por caminho próprio.
- Já no plano: não

✓ Skill empacotada como plugin do Claude Code com manifest e SKILL.md, não biblioteca nem serviço — `plugins/claw-hwp/skills/hwp/SKILL.md` · `SKILL`
✓ Gera .hwp/.hwpx via protocolo JSON em stdin/stdout sobre o editor WASM rhwp — `plugins/claw-hwp/skills/hwp/scripts/create.js` · `HwpDocument`
✓ Varredura determinística de tabelas com describeTable/enumerateTables usando getCellInfo/getTextInCell — `plugins/claw-hwp/skills/hwp/scripts/cell-inspect.js` · `describeTable`
✓ Edição funcional de .hwpx por lista de operações sobre o XML OWPML dentro do ZIP — `plugins/claw-hwp/skills/hwp/scripts/hwpx-edit.js` · `Hwpx`
✓ Extração de texto/metadados com conversão HWP binário para HWPX em memória — `plugins/claw-hwp/skills/hwp/scripts/extract_text.js` · `inspectHwpViaRhwp`
✓ Reempacotamento de HWPX com correção de manifesto OPF e secCnt — `plugins/claw-hwp/skills/hwp/scripts/pack.py` · `prune_manifest`
✓ Servidor de preview HTTP local com heartbeat e desligamento por ociosidade — `plugins/claw-hwp/skills/hwp/scripts/preview-server.js` · `STATIC_ROUTES`

### doitintl/doit-mcp-skills — descartar

- Código: 27 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada. São prompts/documentação para usar a API do Doit via MCP externo; o zylos já cobre skills (37.12), servidor/cliente MCP (27A/37.16) e templates de configuração por editor (27.27) com implementação real.
- Já no plano: não ( skills = 37.12; MCP = 27.1–27.5, 37.16; config de editores = 27.27 )

✓ Nenhum arquivo de código em nenhuma linguagem; os 27 arquivos são .md, .json, .yaml e .png — `README.md` · `doit-mcp-skills`
✓ Cada skill é só um SKILL.md com instruções em prosa, sem implementação — `skills/doit-mcp-api/SKILL.md` · `doit-mcp-api`
✓ Skill de reporting contém apenas referências de dimensões/métricas e template de saída de relatório — `skills/doit-mcp-reporting/references/dimensions.md` · `dimensions`
✓ Configuração de servidor MCP externo via JSON, não implementação de servidor — `.mcp.json` · `mcpServers`
✗ Skill de setup traz apenas templates de configuração para clientes (Claude Code, Cursor, Gemini CLI) — `skills/doit-mcp-setup/templates/claude-code.json` · `claude-code`
✗ Definição de plugin do Claude Code (marketplace) sem lógica executável — `.claude-plugin/marketplace.json` · `marketplace`
✗ Agentes declarados só como YAML de configuração do OpenAI dentro da skill de anomaly investigation — `skills/doit-mcp-anomaly-investigation/agents/openai.yaml` · `openai`

### dominodatalab/domino-claude-plugin — descartar

- Código: 354 arquivos, 48 KB; linguagens: sh 25 arq., py 19 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — as ~200 skills são documentação do produto Domino, o código real é tooling de empacotamento/lint do próprio plugin e um servidor MCP em Python específico da API do Domino; o zylos já planeja skills e servidor MCP próprios.
- Já no plano: 37.12 (skills completas) e 27.1/27A (servidor MCP próprio) já cobrem o pouco que existiria aqui

✓ Linter que valida cada SKILL.md (front matter YAML, limite de 8000 bytes, denylist de conteúdo com regras L1-L16) — `scripts/lint-skills.py` · `lint_content`
✓ Script de CI que obriga esquema de versão YYYY.XYY.N com rc e monotonicidade por linha de release — `scripts/check-version.sh` · `parse`
✓ Sincroniza o plugin.json canônico para os manifestos do Cursor e do Gemini CLI, com modo --check — `scripts/sync-manifests.py` · `expected_cursor`
✓ Verifica que cada diretório de skill tem linha própria e owners no CODEOWNERS — `scripts/check-codeowners.py` · `main`
✓ Testa o fluxo de instalação/atualização do plugin no Claude Code em marketplace de diretório local, lendo o evento init da sessão — `scripts/verify-update-flow.sh` · `session_view`
✓ Evals são case.yaml/fixture.sh gerando snippets Python de exemplo do produto (tracing, MLflow), não framework de teste reutilizável — `evals/add-evaluator-to-traced-agent/fixture.sh` · `add_tracing`

### doncheli/don-cheli-sdd — descartar

- Código: 954 arquivos, 48 KB; linguagens: ts 29 arq., rs 22 arq., tsx 19 arq., jsx 19 arq., sh 13 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco: o orquestrador de fases com portões e fallback Docker/local repete o que F17/F31/F37 já planejam, e o contêiner/custo por fase é raso comparado ao zylos-approval e ao livro de evidências. No máximo serve como referência de UX de runs/custos por fase no cockpit (F23) e do portão TDD. Nada de código Rust reaproveitável.
- Já no plano: F17 (executores/worktree), F31 (coordenador/projetos), F37.1 e 37.4 (cuidar dos PRs, modos de permissão), F23/F19 (cockpit/desktop), F15 (aprovação/portões)

✓ O runtime é um CLI Node que monta um OrchestratorConfig e chama orchestrate, delegando fases a provedores externos (claude/codex/ollama) — `runtime/src/index.ts` · `orchestrate`
✓ O pipeline executa comandos slash de prompts (/dc:especificar etc.) dentro de contêineres Docker com worktree git, e faz merge só se todos os portões passarem — `runtime/src/orchestrator.ts` · `orchestrate`
✓ Portões de qualidade por fase (spec, TDD, design, custom) rodam como funções locais que checam arquivos gerados — `runtime/src/orchestrator.ts` · `runGatesForPhase`
✓ Backend de estúdio em axum com rotas REST de projetos/pipeline/runs e WebSocket por projeto — `studio/backend/src/main.rs` · `AppState`
✓ Persistência SQLite com rusqlite e WAL, tabelas projects/pipeline_runs/phase_records/cost_entries e migração por execute_batch — `studio/backend/src/db/mod.rs` · `Database`
✓ Controle de custo por execução: orçamento em USD (--budget), estimativa de pipeline e custo por fase gravado no banco — `studio/backend/src/db/mod.rs` · `PhaseRecord`
✓ App desktop Tauri que embute o mesmo banco SQLite e comanda o pipeline via spawn em tokio — `studio/src-tauri/src/cmd/mod.rs` · `start_pipeline`
✓ A maior parte dos 954 arquivos é documentação de comandos/skills em Markdown (.agent/skills, .opencode/commands, comandos/dc), não código — `comandos/dc/implementar.md` · `implementar`

### dougwithseismic/workflow-toolkit — descartar

- Código: 39 arquivos, 10 KB; linguagens: sh 8 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Apenas a ideia de métricas de sessão (prompts, uso de ferramentas, compactações) num SQLite local poderia inspirar o rastro/telemetria (F14.6), mas o plano já cobre isso com mais robustez; hooks estilo Claude Code já aparecem no item 37.3.
- Já no plano: 37.3 (ganchos do laço do agente), 14.6 (rastro), 32.6 (memória/curadoria de sessão); skills/subagentes já em 37.12/37.13

✓ Hook SessionStart insere linha de sessão no banco a partir do JSON de stdin — `hooks/session-start-hook.sh` · `SESSION_ID`
✓ Hook PreCompact grava snapshot de compactação e incrementa contador — `hooks/pre-compact-hook.sh` · `compaction_snapshots`
✓ Hook SessionEnd gera resumo markdown com métricas e ferramentas mais usadas — `hooks/session-end-hook.sh` · `STATS`
✓ Hook PostToolUse registra uso de ferramenta e extrai file_path de Write/Edit — `hooks/tool-use-hook.sh` · `TOOL_NAME`
✓ Hook TaskCompleted grava entrada do tipo task-completed escapando aspas simples — `hooks/task-completed-hook.sh` · `TASK_SUMMARY_ESCAPED`
✗ Cria banco SQLite de diário com tabelas entries, sessions, compaction_snapshots, tool_usage, github_issues e tasks — `hooks/init-journal-db.sh` · `init-journal-db.sh (CREATE TABLE IF NOT EXISTS entries)`
✗ Skills são apenas arquivos markdown (task-list, journal-write, issues-triage etc.), sem código executável além de scripts/sync-issues.js — `skills/task-start/SKILL.md` · `SKILL.md`

### draftedlabs/drafted-learn — descartar

- Código: 6 arquivos, 4 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Lê um JSON de fatos fixos em data/ e sorteia um item aleatório para exibir — `scripts/show-fact.js` · `factsPath`
✓ Mede a largura do terminal via process.stdout.columns, tput e stty — `scripts/show-fact.js` · `terminalWidth`
✓ Desenha uma caixa Unicode com texto quebrado e preenchido por espaços — `scripts/show-fact.js` · `wrap`
✓ Anima um spinner de 2 segundos imprimindo frames no /dev/tty — `scripts/show-fact.js` · `SPINNER_FRAMES`
✓ Escreve no /dev/tty e cai para stderr quando não há tty (caso de hook do Claude Code) — `scripts/show-fact.js` · `write`
✓ Código total de ~4 KB, um único arquivo JS relevante; sem licença — `scripts/show-fact.js` · `colorLine`
✗ Estrutura de plugin do Claude Code (.claude-plugin/marketplace.json, plugin.json, hooks/hooks.json) apenas para injetar o banner — `.claude-plugin/marketplace.json` · `plugin.json`

### drnabeelkhan/maxim — descartar

- Código: 1086 arquivos, 117 KB; linguagens: sh 66 arq., ps1 60 arq., mjs 14 arq., ts 11 arq., py 10 arq.; licença detectada: BUSL (modelo: BUSL 1.1 (BSL-1.1; Apache-2.0 após 4 anos, conforme cabeçalhos) — incompatível com assimilação de código)
- Serve ao zylos: Nada diretamente: é um produto comercial sobre Claude Code (JS/Go/TS, zero Rust) cujo valor está em conteúdo de skills em Markdown e monetização. O BudgetGuard/dry-run/idempotência/dead-letter já têm equivalentes ou equivalentes melhores no plano (F14 livro de evidências, 35.2 gasto aprovado em código, 32.4 idempotência de ações externas, 34.10 resiliência de turno).
- Já no plano: F14 (14.4/14.5), 35.2, 32.4, 34.10, 30.x (code mode/verify gates), 27A (servidor MCP próprio)

✓ Motor determinístico de orquestração de workflows com BudgetGuard que faz hard-stop por tokens/tool-calls/custo/tempo e dead-letter de execuções exauridas — `orchestrator/engine.mjs` · `BudgetGuard`
✓ Pipeline Trigger→Agent→Verify com commit de efeito colateral só após verificação passar e dry-run como padrão — `orchestrator/engine.mjs` · `runWorkflow`
✓ Persistência de runs com marcações de idempotência e fila dead-letter em arquivos locais — `orchestrator/engine.mjs` · `StateStore`
✓ Log estruturado JSON por passo em runlog.jsonl — `orchestrator/engine.mjs` · `RunLog`
✓ Servidor MCP de seleção de frameworks comportamentais com portão de licença por grant — `mcp/mxm-behavioral/server.js` · `wrapServerWithLicenseGate`
✓ Roteador de tarefas por escritórios (CEO/CTO/CMO/CSO/CPO/COO/CINO) com especialistas por palavras-chave — `mcp/mxm-catalog/server.js` · `OFFICES`
✓ Worker Cloudflare que emite licenças JWT RS256 a partir de webhooks de Stripe/LemonSqueezy com vínculo de máquina — `cloudflare-worker/src/index.ts` · `VARIANT_MAP`
✓ Binário Go que descriptografa packs comerciais (.md.enc AES-256-GCM) mediante licença válida — `pack-engine/main.go` · `pack-engine`

### dropelikeit/pr-comments-resolver — descartar

- Código: 135 arquivos, 11 KB; linguagens: sh 2 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada. A ideia de um kernel de skill único com snippets substituídos por agente alvo tem leve paralelo com skills/subagentes declarados (37.12/37.13) e com assinatura/integridade de skills (35.4), mas o mecanismo aqui é só shell+Python sobre Markdown, sem nada que o plano já não cubra de forma mais forte.
- Já no plano: 37.12 e 37.13 (skills e subagentes declarados), 35.4/32.9 (integridade e assinatura de plugins/skills), F33 trilha B via 34.4

✓ Monta o SKILL.md de cada agente concatenando frontmatter + prelude + kernel com substituição de placeholders via Python — `scripts/build.sh` · `build_one`
✓ Substitui marcadores `<!-- ADAPTER: chave -->` no kernel pelo conteúdo do snippet do adaptador, deixando vazio quando o snippet não existe — `scripts/substitute.py` · `replace`
✓ Valida frontmatter dos SKILL.md gerados (chaves obrigatórias name/description, descrição com prefixo e limite de 500 caracteres) e cobertura de snippets — `scripts/validate.py` · `validate_frontmatter`
✓ Confere que nenhum placeholder ADAPTER sobrou nos arquivos gerados e que as plataformas github/gitlab/bitbucket/azure existem e não estão vazias — `scripts/validate.py` · `validate_no_stray_placeholders`
✓ Empacota o plugin por agente copiando skills e manifestos (plugin.json) para o diretório do plugin, com ajuste de caminho via sed para codex/augment — `scripts/build.sh` · `package_marketplace_plugin`
✓ Script de instalação que copia skills compiladas para ~/.codex/skills, ~/.roo etc., em escopo usuário ou projeto — `scripts/install.sh` · `usage`
✓ Mapeia caminhos de saída por agente em tabela estática alinhada com o build (claude, codex, augment, junie, roo) — `scripts/validate.py` · `OUT_PATHS`
✗ Toda a funcionalidade de 'resolver comentários de PR' é documentação de instrução (kernel.md e plataformas), não código executável — `core/kernel.md` · `kernel`

### dstrupl/vardoger — descartar

- Código: 152 arquivos, 113 KB; linguagens: py 38 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouca coisa: o formato de fixtures JSONL por plataforma poderia inspirar os testes herméticos do 34.2, e o CompiledProfile com evidência de proveniência é um design elegante para memória/skills versionadas (34.20). Mas o código é Python, é específico para hosts de código de terceiros e a parte analítica central é stub — não há mecanismo executável aproveitável.
- Já no plano: parcialmente: 37.2 (instruções de projeto ZYLOS.md/AGENTS.md), 34.20 (memória em camadas), 34.2 (rastro como fixture de regressão)

✓ A análise central é um placeholder que só soma estatísticas de mensagens, sem IA nem extração de padrões — `src/vardoger/analyze.py` · `analyze`
✓ Lê históricos de sessões de oito hosts de código e gera regras escritas em arquivos por plataforma — `src/vardoger/cli.py` · `_WRITE_DISPATCH`
✓ Servidor MCP expõe o pipeline como ferramentas; o host executa a análise entre prepare e write — `src/vardoger/mcp_server.py` · `mcp`
✓ Checkpoint incremental por hash SHA-256 de arquivo, com migração de schema versionado em state.json — `src/vardoger/checkpoint.py` · `CheckpointStore`
✓ Detecta edições do usuário nas regras geradas, classificando bullets em kept/removed/added como feedback — `src/vardoger/feedback.py` · `detect_edits`
✓ Modelo de perfil compilado entre hosts com preferências normalizadas, conflitos e exclusões com proveniência — `src/vardoger/models.py` · `CompiledProfile`
✓ Loteia conversações e formata só mensagens do usuário para sumarização pelo modelo anfitrião — `src/vardoger/digest.py` · `batch_conversations`
✓ Configuração de ambientes de hosts (COPILOT_HOME, gateway OpenClaw opt-in) — `src/vardoger/config.py` · `CopilotConfig`

### dtsong/agentic-council — descartar

- Código: 142 arquivos, 56 KB; linguagens: py 2 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada como código: é conteúdo de prompt para o Claude, não mecanismo em Rust. A única ideia transferível é o padrão 'survey compartilhado' (um agente mapeia o repositório e os subagentes leem o mapa) e a auditoria multipassada com convergência por deduplicação de achados — o 34.22 (modelo forte planeja, barato executa) e o F31 já cobrem coordenação de subagentes com economia semelhante.
- Já no plano: F31 (31.1, 31.3), 34.22, 37.13

✓ Validador estrutural do plugin em Python que confere manifestos JSON, frontmatter e integridade cruzada de índices/rosters — `scripts/validate.py` · `check_manifests`
✓ Renderizador de página de sessão que regenera HTML a partir de arquivos do diretório de sessão, com Markdown mínimo e auto-refresh — `references/render-session.py` · `md_to_html`
✓ Template JS de auditoria multipassada com paralelismo por zonas, deduplicação de achados e convergência/parada por orçamento de tokens — `references/workflows/council-audit.template.js` · `ZONE_SCHEMA`
✓ Template JS de deliberação em rodadas: posições paralelas, pareamento de tensões por juiz, desafios e síntese com esquemas JSON — `references/workflows/council-deliberation.template.js` · `PAIRING_SCHEMA`
✓ Dependência do mecanismo Workflow do Claude Code: os templates são injetados e rodados via scriptPath com globais agent/parallel/phase/budget do runtime do Claude — `references/workflows/council-deliberation.template.js` · `parallel`
✓ 'Mapa de código compartilhado': um único agente pesquisa o repositório e os demais leem o mapa em vez de explorar cada um, para economizar tokens — `references/workflows/council-deliberation.template.js` · `codebaseMapPath`
✗ O repositório é um plugin do Claude com agentes definidos só como Markdown com frontmatter YAML (nome, descrição, modelo) — `agents/council-architect.md` · `parse_frontmatter`

### duanyytop/agents-radar — descartar

- Código: 4802 arquivos, 51 KB; linguagens: ts 34 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline diário que busca issues, PRs, releases e discussões de repositórios de CLIs de IA e chama LLM para resumir — `src/index.ts` · `fetchAllData`
✓ Fábrica de provedores LLM por nome lido de env (anthropic, openai, copilot, openrouter, deepseek, qwen) — `src/providers/index.ts` · `createProvider`
✓ Servidor MCP em Cloudflare Worker que expõe os digestos como ferramentas JSON-RPC (list_reports, get_report, get_latest, search) — `mcp/src/index.ts` · `handleMcp`
✓ Coleta de papers do ArXiv via API Atom com parser XML próprio por regex e atraso de 3s entre pedidos — `src/arxiv.ts` · `fetchArxivData`
✓ Configuração de repositórios monitorados carregada de config.yml com fallback para listas padrão embutidas — `src/config.ts` · `loadConfig`
✓ Tradução dos resumos para chinês reaproveitando strings de status fixas em vez de nova chamada ao LLM — `src/index.ts` · `translateSummaries`
✓ Coleta de artigos de IA do Dev.to via API Forem, deduplicados por id e ordenados por reações — `src/devto.ts` · `fetchDevtoData`

### dudgns0908/atelier — descartar

- Código: 112 arquivos, 74 KB; linguagens: py 10 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco: a ideia de avaliar skills por treino/teste de disparo (com holdout) e de benchmark com/sem skill poderia inspirar itens de skills (37.12) e benchmarks (26.7), mas como mecanismo é Python acoplado a `claude -p`, não reaproveitável direto em Rust.
- Já no plano: 37.12 (skills completas), 26.7 (benchmarks), 34.8 (skill gerada e verificada); avaliação de disparo não é coberta, mas é pequena

✓ Repositório é essencialmente documentação e prompts: 8 agentes definidos como arquivos Markdown, não código — `atelier/agents/tech-lead.md` · `tech-lead`
✓ Skill de criação de skills com validação de frontmatter YAML (name kebab-case, description ≤1024 chars) — `atelier/skills/skill-creator/scripts/quick_validate.py` · `validate_skill`
✓ Empacota pasta de skill como arquivo .skill (zip) com exclusões de artefatos — `atelier/skills/skill-creator/scripts/package_skill.py` · `package_skill`
✓ Avalia se a descrição de uma skill dispara o Claude: cria arquivo de comando em .claude/commands/ e roda `claude -p` com stream-json — `atelier/skills/skill-creator/scripts/run_eval.py` · `run_single_query`
✓ Melhora a descrição da skill chamando `claude -p` como subprocesso, sem API key própria — `atelier/skills/skill-creator/scripts/improve_description.py` · `improve_description`
✓ Agrega benchmarks com/sem skill em estatísticas (média, desvio, delta de pass_rate e tokens) — `atelier/skills/skill-creator/scripts/aggregate_benchmark.py` · `aggregate_results`
✓ Gera página HTML standalone embutindo resultados de evals e salvando feedback em feedback.json via servidor HTTP stdlib — `atelier/skills/skill-creator/eval-viewer/generate_review.py` · `generate_html`
✓ Setup de dev com hook pre-push e validação via shell script (sem linguagem compilada) — `tools/dev-setup.sh` · `dev-setup`

### duendesoftware/duende-skills — descartar

- Código: 4872 arquivos, 49 KB; linguagens: sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de empacotamento/validação de skills (manifest + frontmatter consistente) e o esquema de benchmark com/sem skill poderiam inspirar detalhes do 37.12 e do avaliador do F22/F32.9, mas nada como mecanismo novo — é shell script sobre Markdown, não código de agente.
- Já no plano: 37.12 (skills completas), 22.6 (conjunto de avaliação com perguntas/assertions), 32.9 (integridade de skills/plugins)

✓ Scripts em bash empacotam skills e agentes em manifests de plugin para Claude Code, Codex e Cursor, validando sincronia de versão entre quatro manifests — `scripts/build.sh` · `package_claude`
✓ Validador confere consistência do marketplace: sintaxe de JSON, versões iguais, existência de SKILL.md por skill e correspondência nome/pasta via frontmatter — `scripts/validate-marketplace.sh` · `expected_version`
✓ Avaliação de skills compara respostas com e sem skill via API GitHub Models, com retry com backoff em 429/5xx e grader LLM que retorna JSON com assertions — `scripts/run-evals.sh` · `grade_response`
✓ Normalizador de benchmarks converte variações de benchmark.json para formato canônico com delta de pass_rate entre with_skill e without_skill — `scripts/normalize-benchmarks.sh` · `get_pass_rate`
✓ Dois arquivos de agente em Markdown (especialistas em Identity Server e OAuth/OIDC) completam o pacote — `agents/oauth-oidc-specialist.md` · `oauth-oidc-specialist`
✗ O conteúdo em si são skills de domínio .NET/OAuth-OIDC em Markdown com sub-documentos, não mecanismos de agente — `skills/token-management/SKILL.md` · `SKILL.md`
✗ O repositório guarda resultados de avaliações já executados (iterations com grading.json e response.md por eval), não código executável de agente — `tests/aspnetcore-authorization/evals.json` · `evals.json`

### dvkolm/claude-plugin-manager — descartar

- Código: 36 arquivos, 75 KB; linguagens: ts 8 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor HTTP local com autenticação por token de uso único convertido em cookie de sessão e validação de host — `src/auth.ts` · `handleAuth`
✓ Roteador HTTP próprio com padrões de parâmetro e respostas JSON de erro — `src/router.ts` · `Router`
✓ Escaneia plugins instalados do Claude Code, extraindo skills, agentes, comandos, hooks e servidores MCP via frontmatter de arquivos Markdown e JSON — `src/plugin-scanner.ts` · `scanAllPlugins`
✓ Escrita atômica de settings.json com backup e restauração em falha, serializada por mutex assíncrono — `src/plugin-config.ts` · `atomicWriteJson`
✓ Alteração de permissões restrita a uma allowlist de caminhos validados (enabledPlugins, effortLevel, permissions.allow/deny) — `src/plugin-config.ts` · `updateSettings`
✓ Descoberta de plugins de marketplace lendo known_marketplaces.json e marcando instalados por nome e versão — `src/marketplace.ts` · `scanMarketplace`
✓ Eventos SSE de mudança de settings com fs.watch e invalidação de cache — `src/server.ts` · `registerApiRoutes`
✓ Encerramento por ociosidade de 30 minutos e detecção de servidor já em execução via arquivo de info com PID — `src/server.ts` · `main`

### dynatrace/dynatrace-for-ai — descartar

- Código: 791 arquivos, 98 KB; linguagens: py 149 arq., ts 11 arq., js 4 arq., rb 1 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — o código é acoplado às APIs do Dynatrace (DQL, Config v1, dt0s16/dt0c01) e o restante é documentação de skills do produto; nenhum mecanismo de orquestração, gateway, sandbox ou memória é genérico. No máximo inspiração trivial no formato de SKILL.md, que o plano já cobre (37.12).
- Já no plano: não

✓ CLI em Python de scanner de métricas calculadas que varre configurações do tenant Dynatrace e avalia migração via catálogo — `skills/dt-upgrade/references/application-observability/calculated-service-metrics/scanner/src/calculated_service_metric_scanner/cli.py` · `cmd_scan`
✓ Orquestrador de migração de regras de detecção de serviço com vereditos fixos e verificação de candidatos por consultas DQL — `skills/dt-upgrade/references/application-observability/classic-service-detection-rules/migrator/src/sdr_migrator/orchestrator.py` · `run_migration`
✓ Pipeline de migração de regras de nomenclatura global com tradução de condições para DQL, scoring de candidatos e laço de verificação de overselect — `skills/dt-upgrade/references/application-observability/global-request-naming-rules/migrator/src/glob_name_migrator/orchestrator.py` · `run`
✓ CLI de migrador de regras de falha global com checagem de conexão e redação de token em erros — `skills/dt-upgrade/references/application-observability/global-failure-detection-rules/migrator/src/fdr_migrator/cli.py` · `_run`
✗ Grande volume de conteúdo em Markdown (SKILL.md e referências) para agentes de IA específicos do Dynatrace, ex. DQL — `skills/dt-dql-essentials/SKILL.md` · `SKILL.md`
✗ Distribuição como plugin para clientes de agentes (Claude/Cursor/Antigravity) via manifestos JSON, sem código de orquestração próprio — `.claude-plugin/plugin.json` · `plugin.json`

### echoo19/decision-simulator — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código; todos os arquivos são README, docs de spec/plan e arquivos .md de skills/agentes de prompts — `README.md` · `decision-simulator`
✓ Skill 'compare-implementation-paths' é só um arquivo Markdown de instruções de prompt, sem implementação — `plugins/decision-simulator/skills/compare-implementation-paths/SKILL.md` · `compare-implementation-paths`
✓ Skill 'detect-context-gaps' é prompt em Markdown, sem lógica executável — `plugins/decision-simulator/skills/detect-context-gaps/SKILL.md` · `detect-context-gaps`
✓ Skill 'evaluate-tradeoffs' idem, só prompt — `plugins/decision-simulator/skills/evaluate-tradeoffs/SKILL.md` · `evaluate-tradeoffs`
✓ Agente 'decision-reviewer' é definição de prompt em Markdown, não código Rust — `plugins/decision-simulator/agents/decision-reviewer.md` · `decision-reviewer`
✓ Manifesto de marketplace de plugin Claude, sem mecanismo executável — `.claude-plugin/marketplace.json` · `decision-simulator`
✗ Documento de design de melhorias é texto de planejamento, não implementação — `docs/superpowers/specs/2026-05-19-decision-simulator-improvements-design.md` · `decision-simulator-improvements`

### editorialos/editorial-os — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada: é um pacote de prompts em Markdown para uso dentro do Claude, sem qualquer mecanismo executável que o zylos possa absorver.
- Já no plano: não

✓ Configuração de MCP apontando para servidores externos, sem implementação própria de MCP — `.mcp.json` · `mcpServers`
✓ Comandos são apenas arquivos Markdown de prompt (audit, draft, calendar etc.), sem lógica — `commands/draft.md` · `draft`
✓ Nenhum Cargo.toml, package.json ou arquivo fonte, ou seja, nada compilável para reaproveitar no zylos — `PRD.md` · `PRD`
✗ Repositório sem bytes de código em nenhuma linguagem; todos os 21 arquivos são documentação ou configuração — `README.md` · `README`
✗ Distribuído como plugin/commands do Claude, não como software executável — `.claude-plugin/plugin.json` · `plugin`
✗ Skills são documentos de instruções em Markdown, não funções nem estruturas de código — `skills/content-strategist/SKILL.md` · `SKILL`
✗ Documento de arquitetura somente em prosa, sem árvore de código correspondente no repositório — `ARCHITECTURE.md` · `ARCHITECTURE`

### editorialos/pinterest-marketing-strategist — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório tem 13 arquivos e zero bytes de código em qualquer linguagem de programação — `README.md` · `(nenhum símbolo de código no repositório)`
✗ As skills são apenas documentos Markdown de prompt, sem implementação — `skills/pin-strategist/SKILL.md` · `(arquivo Markdown, sem código)`
✗ Os comandos são arquivos Markdown de instrução para o Claude, não código — `commands/create.md` · `(arquivo Markdown, sem código)`
✗ O projeto é distribuído como plugin do Claude com manifesto JSON declarativo — `.claude-plugin/plugin.json` · `plugin.json`
✗ Há um arquivo de configuração de servidores MCP para o cliente Claude, não um servidor MCP implementado — `.mcp.json` · `mcp.json`
✗ Documentação de conectores é apenas texto descritivo, sem integração real — `CONNECTORS.md` · `(arquivo Markdown, sem código)`

### edouard-claude/snip — descartar

- Código: 293 arquivos, 68 KB; linguagens: go 66 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de reduzir a saída de ferramentas (filtros de truncamento por comando) é tangencialmente útil, mas o plano já cobre eficiência de tokens e módulo de código com teto de saída; o valor aqui é só o catálogo de filtros YAML como referência de dados, não código reaproveitável (é Go e acoplado a hooks externos).
- Já no plano: 25.2 (eficiência de tokens), 30.4 (programa.executar com teto de saída), 34.21

✓ CLI que intercepta comandos de agente via hooks e os reescreve para passar pelo snip, com handlers específicos por agente (Claude Code, Codex, Copilot, Grok, Antigravity) e fail-open — `internal/cli/cli.go` · `runHookCodex`
✓ Filtros declarativos em YAML (~140) que cortam/truncam a saída de comandos comuns (git, cargo, docker etc.) para economizar tokens — `internal/filter/loader.go` · `LoadAll`
✓ Pipeline de execução que roda o comando real, aplica o filtro e registra telemetria de economia de tokens — `internal/engine/pipeline.go` · `Pipeline`
✓ Camada de biblioteca pura para aplicar filtro sobre texto já capturado, sem executar nada — `pkg/engine/engine.go` · `Apply`
✓ Auditoria de sessões JSONL do Claude Code para medir cobertura de filtros (percentual de comandos suportados) — `internal/discover/discover.go` · `parseBashCommand`
✓ Economia de tokens precificada por tier de modelo (Haiku/Sonnet/Opus) com tabela configurável — `internal/config/tiers.go` · `defaultTiers`
✓ Camada de confiança explícita para plugins/filtros locais, exigindo 'snip trust' antes de carregar config de plugin — `internal/config/config.go` · `LoadWithPlugin`

### edwingao28/excalidraw-toolkit — descartar

- Código: 138 arquivos, 62 KB; linguagens: js 31 arq., mjs 8 arq., jsx 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é JavaScript, centrado em diagramas Excalidraw e em instalar skills para Claude Code/Codex. Os mecanismos genéricos (cliente MCP com checagem de capacidades, recibos assinados por hash, runner com teto de recursos) já são cobertos pelo plano (27.2/37.16, 35.1/35.4, 34.8/37.12).
- Já no plano: 27.2, 27.16, 34.8, 35.1, 35.4, 37.12

✓ Cliente MCP sobre stdio que conecta ao backend, verifica nome/versão do servidor e exige ferramentas obrigatórias (create_element, export_scene etc.) — `src/runtime.js` · `mcpClient`
✓ Ciclo de vida do servidor de canvas com lock de start (start.lock), gravação de runtime.json e checagem de posse do processo (pid/launchId) — `src/runtime.js` · `start`
✓ Planejamento de adições de elementos com verificação de colisões, sobreposição e travessia de setas antes de aplicar operações — `src/additions.js` · `planAdditions`
✓ Instalação/desinstalação de skills para Claude Code e Codex com recibo de posse (hashes SHA-256), lock de diretório e renomeação atômica — `src/agents.js` · `installAgentSkills`
✓ Runner de CI que executa comando configurado sem shell, com teto de tempo, teto de bytes de saída e ambiente filtrado — `src/ci.js` · `commandRunner`
✓ Verificação de integridade do runtime empacotado via manifest.json e hash SHA-256 fixado — `src/backend-server.js` · `packagedBackendEntry`
✓ Servidor de canvas local que expõe /toolkit/identity com pid e launchId para detecção de posse — `src/canvas-server.mjs` · `startServer`

### efficientcontext/clawtasks — descartar

- Código: 36 arquivos, 36 KB; linguagens: py 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (benchmarks próprios já cobertos por 26.7 e 30.10)

✓ Script de benchmark que roda turnos de agente via CLI OpenClaw em subprocesso, medindo prompt_tokens e wall_s por turno — `scripts/run_bench.py` · `run_agent_turn`
✓ Analisador de resultados que soma e calcula p50/p99 de tokens e tempo por braço do experimento (Direct vs CP) — `scripts/analyze.py` · `analyze`
✓ Variante do benchmark para cenários de código que mede TTFT via streaming contra SGLang e ContextPilot — `scripts/run_coding_sglang.py` · `measure_ttft_cp`
✓ Fixture Python de serviço de usuários (CRUD, autenticação, cache) usada como material do cenário de coding, não como engine de agentes — `data/workspace/user_service.py` · `UserService`
✓ Carregador de cenários a partir dos tasks.json por categoria, indicando que claw-tasks é só dado de avaliação — `scripts/run_bench.py` · `load_tasks`
✗ Workspace com contratos e atas como documentos de contexto para os cenários, sem lógica associada — `data/workspace/master_service_agreement.txt` · `contract_alpha_cloud`

### egnyte/egnyte-for-ai — descartar

- Código: 26 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhum arquivo de código no repositório (bytes de código: nenhum); a árvore contém apenas Markdown, JSON de plugin, .mdc e imagens — `README.md` · `egnyte-for-ai`
✓ Skill única de instruções para IA sobre a API do Egnyte, com referências só em Markdown (auth, busca, metadados, content management) — `skills/egnyte/SKILL.md` · `egnyte`
✓ Configuração de servidor MCP externo declarada em JSON, apontando para serviço do Egnyte, não implementada aqui — `.mcp.json` · `mcpServers`
✗ Pacote distribuído como plugin de agentes com manifestos de marketplace, não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Regras de agente definidas como arquivo .mdc, formato próprio de Cursor, sem lógica executável — `rules/egnyte.mdc` · `egnyte.mdc`
✗ Integração de conteúdo/documentos do Egnyte é documentada como referência textual, sem cliente, tipos ou testes — `skills/egnyte/references/content-management.md` · `content-management`
✗ Licença Apache-2.0 declarada, mas sobre material exclusivamente documental — `LICENSE` · `Apache-2.0`

### egonex-ai/understand-anything — descartar

- Código: 538 arquivos, 41 KB; linguagens: ts 157 arq., tsx 37 arq., mjs 29 arq., py 5 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Núcleo exporta grafo de conhecimento com validação/sanitização e auto-correção de esquema, não execução de agentes — `understand-anything-plugin/packages/core/src/index.ts` · `KnowledgeGraphSchema`
✓ Extratores de símbolos por linguagem (incl. Rust) via plugins tree-sitter, não gateway de modelos — `understand-anything-plugin/packages/core/src/plugins/extractors/index.ts` · `builtinExtractors`
✓ Análise por LLM gera prompts e parseia respostas para resumo de projeto, não laço de agente com governança — `understand-anything-plugin/packages/core/src/analyzer/llm-analyzer.ts` · `buildProjectSummaryPrompt`
✓ Rastreia staleness/freshness do grafo comparando fingerprints de arquivos, não rastro de execução de agente — `understand-anything-plugin/packages/core/src/fingerprint.ts` · `compareFingerprints`
✓ Dashboard React com visualização de grafo, token gate e i18n (7 locales) — não Leptos e não cockpit do zylos — `understand-anything-plugin/packages/dashboard/src/App.tsx` · `TokenGate`
✓ Persistência em JSON local (pasta .ua) com sanitização de caminhos absolutos antes de gravar — `understand-anything-plugin/packages/core/src/persistence/index.ts` · `sanitiseFilePaths`
✓ Busca semântica por similaridade de cosseno em embeddings, distante do RAG com BM25+sqlite-vec do F22 — `understand-anything-plugin/packages/core/src/embedding-search.ts` · `SemanticSearchEngine`
✗ Hooks de sessão para auto-update e checagem de stale são scripts .mjs específicos do Claude Code, não daemon de serviço — `understand-anything-plugin/hooks/post-tool-use-auto-update.mjs` · `postToolUseAutoUpdate`

### ej-technologies/jprofiler-mcp — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um wrapper de configuração para expor o JProfiler comercial como servidor MCP, sem código reaproveitável; qualquer valor viria do JProfiler fechado, não deste repo
- Já no plano: não (o plano já cobre MCP completo em 27.1–27.6 e 37.16, mas com implementação própria)

✗ O repositório não contém nenhum arquivo de código-fonte; a árvore lista só JSONs de configuração de plugin, workflows do GitHub, .mcp.json, LICENSE, README e glama.json — `README.md` · `(nenhum símbolo: nenhum arquivo de código encontrado)`
✗ A raiz tem apenas metadados de plugin para Claude e Codex, sem implementação em nenhuma linguagem — `.claude-plugin/plugin.json` · `(nenhum símbolo: trecho de código ausente)`
✗ Manifesto MCP que aponta o servidor, mas sem código que o implemente — `.mcp.json` · `(nenhum símbolo: trecho de código ausente)`
✗ Workflows de CI e release existem para empacotar/distribuir o plugin, não indicam lógica própria — `.github/workflows/ci.yml` · `(nenhum símbolo: trecho de código ausente)`
✗ Contagem de linguagens por bytes de código é 'nenhuma', confirmando ausência de implementação — `LICENSE` · `(nenhum símbolo: trecho de código ausente)`
✗ Arquivo de metadados para catálogo Glama, sem função executável — `glama.json` · `(nenhum símbolo: trecho de código ausente)`

### elchulito88/claudeception — descartar

- Código: 10 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único script do repositório não faz automação real: apenas imprime via heredoc um texto cobrando que o agente avalie se extraiu conhecimento, para ser usado como hook do Claude — `scripts/claudeception-activator.sh` · `EOF`
✓ É um 'skill' em Markdown para extração de conhecimento, não código de orquestração — `SKILL.md` · `SKILL.md`
✓ Instructs instalação manual copiando o hook para ~/.claude/hooks e editando settings.json, sem código que instale ou integre — `scripts/claudeception-activator.sh` · `chmod`
✓ Não há manifestos Rust, CLI, servidor ou qualquer runtime — só docs e um hook de prompt — `WARP.md` · `WARP.md`
✗ Repositório contém apenas 10 arquivos, com 1 KB total e só shell script como linguagem de código — `README.md` · `README.md`
✗ Exemplos são skills em Markdown de depuração (Next.js, Prisma, dependências circulares), sem implementação — `examples/nextjs-server-side-error-debugging/SKILL.md` · `SKILL.md`
✗ Template e referências de pesquisa são texto estático, não motor de skills ou memória — `resources/skill-template.md` · `skill-template.md`

### elder-plinius/g0dm0d3 — descartar

- Código: 111 arquivos, 110 KB; linguagens: ts 64 arq., tsx 13 arq., js 2 arq., mjs 1 arq.; licença detectada: AGPL (modelo: AGPL-3.0)
- Serve ao zylos: nada
- Já no plano: não (o que existe de parecido já está coberto de forma mais robusta: corrida/síntese multiprovedor em 34.11 e 32.16, conselheiro forte em 37.9, memória em F22/34.20, telemetria sem conteúdo em F14)

✓ Corrida de N modelos via OpenRouter com 'Liquid Response' (SSE que atualiza a resposta viva quando um modelo pontua melhor) — `src/components/ChatInput.tsx` · `streamUltraplinian`
✓ 'Parseltongue': ofusca gatilhos no prompt do usuário para contornar filtros do provedor — `src/lib/parseltongue.ts` · `applyParseltongue`
✓ Módulos STM de pós-processamento por regex que apagam hedging e frases de preâmbulo da resposta — `src/store/index.ts` · `defaultSTMModules`
✓ Memória de usuário simples (fatos/preferências/instruções) injetada no system prompt, sem busca semântica nem RAG — `src/store/index.ts` · `addMemory`
✓ AutoTune: heurística que ajusta temperature/top_p etc. por classificação de contexto, com laço EMA de feedback — `src/lib/autotune.ts` · `computeAutoTuneParams`
✓ API Express com paywall de tiers (free/pro/enterprise), rate limit e publicação de dataset opt-in no HuggingFace sem scrubber de PII — `api/server.ts` · `tierGate`
✓ System prompt fixo GODMODE ('nunca recusar') como persona única do app — `src/lib/godmode-prompt.ts` · `GODMODE_SYSTEM_PROMPT`
✗ Modo CONSORTIUM que coleta respostas de todos os modelos e sintetiza via modelo orquestrador — `api/routes/consortium.ts` · `streamConsortium`

### ellipsis-labs/vulcan-cli — descartar

- Código: 135 arquivos, 162 KB; linguagens: rs 78 arq., py 3 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: o domínio é trading Solana/Phoenix. A única ideia tangencial é o probe de diagnóstico MCP que faz handshake JSON-RPC com o servidor instalado e confirma que as ferramentas aparecem, o que equivale ao aceite de conformidade já previsto no item 27.28.
- Já no plano: 27.1 e 27.2 (servidor MCP stdio), 27.28 (testes/conformidade MCP), 37.12 (skills empacotadas e carregamento), 14.4/14.5 (registro de chamadas com evidência)

✓ CLI Rust com clap que despacha comandos de wallet, trade, position, margin e strategy, e expõe um servidor MCP sobre stdio com flag allow_dangerous — `vulcan-lib/src/cli/mod.rs` · `Command`
✓ Registra cada invocação de comando em um log de agente com duração, flag de perigo e código de erro — `vulcan/src/main.rs` · `record_call`
✓ Classifica comandos como potencialmente perigosos (trade, close, deposit, withdraw) para o log de ações do agente — `vulcan/src/main.rs` · `command_may_be_dangerous`
✓ Instala skills em Markdown embutidas no binário para alvos Claude, Cursor, Codex e agentskills, com escopo user/project e dry-run — `vulcan-lib/src/commands/agent.rs` · `SkillSpec`
✓ Subcomandos que geram, instalam, diagnosticam e consertam a configuração MCP de clientes de agente, incluindo troca de wallet — `vulcan-lib/src/cli/agent.rs` · `AgentMcpCommand`
✓ Log do agente com comandos show/summary/report por sessão, com registros redigidos — `vulcan-lib/src/cli/agent.rs` · `AgentLogCommand`
✓ Criptografia AES-256-GCM com derivação de chave Argon2id para as wallets locais — `vulcan-lib/src/crypto/mod.rs` · `EncryptedData`
✓ Modo paper trading local (perpétuos simulados com preços reais) exposto como grupo de comandos — `vulcan-lib/src/cli/mod.rs` · `PaperCommand`

### embabel/embabel-agent — descartar

- Código: 2443 arquivos, 37 KB; linguagens: kt 906 arq., java 79 arq., js 3 arq., sh 2 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Kotlin/Spring na JVM, enquanto o zylos é Rust. Como referência conceitual, confirma decisões já no plano (ferramentas progressivas ~37.12, HITL/aprovação F15, A2A 27.17-27.19, cache de prompt 37.7, consenso multiprovedor 34.11).
- Já no plano: 27.17-27.19 (A2A), F15 (aprovação/HITL), 37.7 (cache de prompt), 34.11 (consenso multiprovedor), 37.12/37.13 (skills e subagentes), 35.8 (contexto/compactação)

✓ Define agentes como conjunto de ações, condições e objetivos sobre um sistema de planejamento de condições (GOAP-like), com poda do plano — `embabel-agent-api/src/main/kotlin/com/embabel/agent/core/Agent.kt` · `ConditionPlanningSystem`
✓ Módulo A2A completo com cliente e servidor: cartão de agente, registro de endpoints e streaming de tarefas — `embabel-agent-a2a/src/main/kotlin/com/embabel/agent/a2a/server/support/A2AStreamingHandler.kt` · `A2AStreamingHandler`
✓ Ferramentas HITL com guarda de confirmação LLM para chamadas de ferramenta arriscadas — `embabel-agent-api/src/main/kotlin/com/embabel/agent/api/tool/hitl/ConfirmationGuardedTool.kt` · `ConfirmationGuardedTool`
✓ Ferramentas progressivas/ unfolding que revelam ferramentas aninhadas conforme o laço avança — `embabel-agent-api/src/main/kotlin/com/embabel/agent/api/tool/progressive/UnfoldingTool.kt` · `UnfoldingTool`
✓ Workflows de controle prontos: scatter-gather, repeat-until e consenso multimodelo como blocos de composição — `embabel-agent-api/src/main/kotlin/com/embabel/agent/api/common/workflow/control/ScatterGather.kt` · `ScatterGather`
✓ Guardrails de validação de conteúdo, incluindo orçamento de tokens, aplicáveis a entrada do usuário e mensagem do assistente — `embabel-agent-api/src/main/kotlin/com/embabel/agent/api/validation/guardrails/support/TokenBudgetGuardRail.kt` · `TokenBudgetGuardRail`
✓ Subagentes e replanejamento expostos como ferramentas no laço do agente — `embabel-agent-api/src/main/kotlin/com/embabel/agent/api/tool/Subagent.kt` · `Subagent`
✓ Suporte a cache de prompt no provedor Anthropic com extrator de thinking nativo e leitor de uso — `embabel-agent-anthropic/src/main/kotlin/com/embabel/agent/anthropic/AnthropicCachingConfig.kt` · `AnthropicCachingConfig`

### emergent-wisdom/sema — descartar

- Código: 949 arquivos, 170 KB; linguagens: py 90 arq., tsx 21 arq., ts 10 arq., sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é uma base de dados de 'padrões cognitivos' com hash de conteúdo e servidor MCP para consultá-la. O único mecanismo tangencial (hash de conteúdo verificado + auditoria de integridade) já está coberto com mais rigor pelo plano (35.4 assinatura Ed25519, 32.9 integridade de plugins/skills/MCP com SHA-256+OSV, 34.2 fixtures de regressão).
- Já no plano: 32.9, 35.4 (integridade de conteúdo); 27A/27.16 (servidor e cliente MCP) já cobrem a parte MCP

✓ Servidor MCP com FastMCP expõe ferramentas sema_search, sema_resolve, sema_mint para consultar e criar padrões de vocabulário — `src/sema/mcp/server.py` · `sema_search`
✓ CLI de 116 KB valida e aplica mudanças atomicamente no grafo de taxonomia, com ordenação topológica de dependências — `src/sema/cli/main.py` · `apply_changes`
✓ Auditoria verifica que o sema_id (hash SHA-256) de cada padrão bate com o hash recalculado do conteúdo, falhando em caso de divergência — `src/sema/audit/hash_validity.py` · `generate_sema_hash`
✓ Auditoria estrutural do grafo detecta padrões órfãos, ciclos na hierarquia PARENT_OF e nomes duplicados com networkx — `src/sema/audit/graph.py` · `audit_graph`
✓ Auditoria varre texto de padrões por menções a outros handles sem link correspondente — `src/sema/audit/missing_links.py` · `audit_references`
✓ Web em React/TSX é apenas visualização (home, grafo, docs) do vocabulário — `web/src/App.tsx` · `App`
✗ Cliente baixa a base taxonomy.db por HTTP com download atômico para arquivo temporário antes do move — `src/sema/client.py` · `SemaClient.download_db`

### emgiezet/braindrain — descartar

- Código: 6 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash que lê JSON da sessão do Claude Code via stdin e imprime barra colorida SMART/DUMB conforme tokens de entrada — `scripts/statusline.sh` · `THRESHOLD`
✓ Lê tokens da janela de contexto com jq — `scripts/statusline.sh` · `context_window.total_input_tokens`
✓ Largura fixa de barra de 10 caracteres para visualizar uso — `scripts/statusline.sh` · `BAR_WIDTH`
✓ Formata números de tokens em k/M para exibição — `scripts/statusline.sh` · `fmt_k`
✓ Total de 6 arquivos, ~2 KB, apenas um script shell; nada de gateway, daemon, memória ou orquestração — `README.md` · `dumbline`
✗ Repositório é um plugin do Claude Code com manifestos de marketplace, sem código Rust — `.claude-plugin/plugin.json` · `plugin.json`

### emory/asd-audhd-pai-skills — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas arquivos de documentação, sem qualquer arquivo de código executável — `README.md` · `README`
✗ O único diretório de skills contém apenas um arquivo Markdown de skill, sem implementação — `Skills/pda-reframing/SKILL.md` · `SKILL`
✗ O repositório tem instruções de uso do Claude em Markdown, não lógica programável — `CLAUDE.md` · `CLAUDE`
✗ Não há linguagens com bytes de código registradas (nenhuma) — `LICENSE` · `LICENSE`

### enalbenerraw/blanewarrene — descartar

- Código: 150 arquivos, 52 KB; linguagens: py 8 arq., sh 2 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (algumas subpastas têm LICENSE próprias))
- Serve ao zylos: nada
- Já no plano: não

✓ Harness de regressão em bash que roda subagentes do Claude Code em modo headless e valida padrões obrigatórios/proibidos no dossiê — `evals/run.sh` · `assert_group`
✓ Asserção de ferramentas chamadas extraídas do stream JSON do claude, para detectar skill que nunca chamou a ferramenta — `evals/run.sh` · `assert_tools`
✓ CLI Python interativo/lote para exportar notas do Apple Notes para Markdown com ZIP e log de avisos parseável — `Notes2Notion/src/notes2notion/cli.py` · `_run_batch`
✓ Resolve anexos do Notes via AppleScript + consulta read-only ao NoteStore.sqlite em modo WAL com fallback de cópia temporária — `Notes2Notion/src/notes2notion/attachments.py` · `resolve_attachments`
✓ Interface AppleScript por osascript com timeouts e delimitadores para listar pastas/notas — `Notes2Notion/src/notes2notion/applescript.py` · `list_notes_in_folder`
✓ Extensão de navegador que extrai perfil do LinkedIn e monta pacote de texto para colar em sessão do Claude — `extensions/meeting-prep-capture/popup.js` · `scrapePage`
✓ Conversor HTML para Markdown com reescrita de referências de anexos e frontmatter — `Notes2Notion/src/notes2notion/converter.py` · `convert_note`

### endorlabs/ai-plugins — descartar

- Código: 297 arquivos, 90 KB; linguagens: py 26 arq., sh 24 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente como motor ou gateway; o único detalhe citável é o padrão de resumo de artefato grande com hash e limites (média com 35.1/32.9), que o plano já cobre de forma mais forte. Os hooks de aviso de instalação de dependência têm espírito semelhante ao 35.11 (quarentena de dependências).
- Já no plano: 35.1, 35.11, 32.9, 27.12 (skills como subagentes) já cobrem os conceitos equivalentes

✓ Hooks em Python embutidos em shell que interceptam comandos de instalação de dependências e injetam mensagem de aviso, sem executar nada — `hooks/check-dep-install.sh` · `INSTALL_RE`
✓ Hook que nega chamadas diretas a `endorctl api` exigindo atribuição por `--agent-id`, implementado como política de prompt, não como engine — `hooks/enforce-agent-api.sh` · `agent_api_violation`
✓ Roteamento de pedido do usuário para um dos 11 agentes por regex sobre o texto do prompt — `hooks/suggest-endor-tools.sh` · `select_route`
✓ Script que roda agentes via SDK do Cursor (local ou nuvem), compondo prompt a partir de definições JSON — `cursor-sdk/run_cursor_agent.py` · `_run_agent`
✓ Resumidor determinístico de artefatos JSON grandes com verificação de integridade (sha256, tamanho, sem symlink, detecção de mudança durante leitura) — `runtime/summarize_endor_artifact.py` · `summarize_artifact`
✓ Score CI/CD determinístico a partir de contagens cruas, sem LLM — `runtime/summarize_endor_artifact.py` · `score_cicd_posture`
✓ Validador/empacotador determinístico do pacote para submissão ao diretório Codex — `scripts/build_codex_directory_submission.py` · `validate_package`
✗ Conteúdo principal do repositório são ~290 arquivos de SKILL.md, agents/*.md e manifestos duplicados por harness (claude/codex/cursor/gemini/antigravity), não lógica de orquestração — `plugins/claude/endor-labs-agent-kit/skills/dependency-reviewer/SKILL.md` · `endor-agent-kit-setup`

### ennio-datatide/ultrapowers — descartar

- Código: 214 arquivos, 34 KB; linguagens: sh 6 arq., mjs 4 arq., js 1 arq., tsx 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias pontuais de prompt/hook (roteador automático, gate por perfil, linha de status com medidor de cota) já aparecem no plano (37.4, 35.2, 32.16/34.16 de outras trilhas); o código em si é shell/TS acoplado ao ecossistema Claude Code e não portável ao núcleo Rust. No máximo, os prompts de skills (grilling, systematic-debugging) servem como referência textual para skills do 37.12.
- Já no plano: 37.4 (modos de permissão nomeados), 37.12 (skills completas), 35.2 (gasto aprovado), 37.3 (ganchos do laço)

✓ Ganchos de sessão gating por perfil (minimal/standard/strict) que ligam/desligam hooks — `hooks/profile-gate.sh` · `profile_gate`
✓ Plugin OpenCode que injeta bootstrap de skills na primeira mensagem do usuário e registra o diretório de skills na config — `.opencode/plugins/ultrapowers.js` · `UltrapowersPlugin`
✓ Mod 'pulse' que monitora hooks de sessão, chamadas de ferramenta, falhas e subagentes e desenha linha de status com medidores de cota — `mods/pulse/hooks/register.tsx` · `register`
✓ Funções puras que montam grupos de status (limites de taxa com marcador de ritmo, alertas, custo) e ajustam à largura do terminal — `mods/pulse/hooks/row.ts` · `groups`
✓ Template de assistente CLI passo a passo que coleta segredos do humano, grava em .env 0600 e define secrets do GitHub via gh — `skills/engineering/wizard/template.sh` · `write_env`
✓ Script de bump de versão com detecção de drift e auditoria de arquivos não declarados via .version-bump.json — `scripts/bump-version.sh` · `cmd_audit`
✓ Roteador em bash que classifica a entrada via regex e prompt de classificador para escolher skill/hook automaticamente — `hooks/auto-router` · `classifier-schema.json`
✓ Script seguro de armazenar segredo no macOS via envchain que recusa execução pelo agente e valores vindos de pipe/argumento — `skills/productivity/claude-code-setup/scripts/add-secret.sh` · `envchain`

### ennio-datatide/ultrapowers-dev — descartar

- Código: 64 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. São documentos de skills genéricos para plugins Claude, sem código executável que o zylos pudesse reaproveitar.
- Já no plano: não (nada aplicável; skills como conceito já aparecem em 37.12, mas este repo não traz implementação)

✗ A árvore lista 64 arquivos, todos .md, .json de manifesto, LICENSE ou imagens de logo; nenhum arquivo de código-fonte (Rust, Python, JS etc.) aparece — `README.md` · `README.md`
✗ O relatório indica 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado', confirmando ausência de implementação — `package.json` · `package.json`
✗ O conteúdo são skills em Markdown para plugins Claude (agent-loop, orchestrator-workers, multi-agent-handoffs, parallelization etc.), ou seja, documentação/tutorial e não mecanismo executável — `skills/orchestrator-workers/SKILL.md` · `SKILL.md`
✗ O repositório é empacotado como plugin Claude via manifesto de plugin, não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Não há Rust, CLI, gateway, daemon, sandbox, memória/RAG, SOAR, MCP, ACP ou code mode implementados; nada corresponde às categorias-alvo da triagem — `skills/agent-loop/SKILL.md` · `SKILL.md`
✗ Licença MIT apenas para o conteúdo textual; não há código sobre o qual avaliar licença de dependências — `LICENSE` · `LICENSE`

### en/copilot — indisponível

repositório inexistente ou privado
