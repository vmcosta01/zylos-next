# Catálogo — lote 049

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 7 · descartar 39 · indisponível 4 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [kindledflamestudios/ember-memory](https://github.com/kindledflamestudios/ember-memory) | garimpar | Código Python real e testado de memória semântica (MCP + hooks + busca híbrida) com mecanismos de pontuação (calor/decay) e namespaces por CLI que o F22 do plano não detalha; não é Rust, então só vale como referência de design. |
| 2 | [mailfnguides-del/claude-paste](https://github.com/mailfnguides-del/claude-paste) | garimpar | Código real e pequeno em JS que resolve um problema concreto (colar imagem da área de transferência no agente) via MCP + hook de prompt; mecânica reaproveitável, mas escopo menor que o plano atual. |
| 3 | [mariourquia/obsidian-connector](https://github.com/mariourquia/obsidian-connector) | garimpar | Código real e maduro de busca híbrida sobre vault, grafo de notas e ingestão de código com tree-sitter (chunks semânticos com hash para patch incremental), mas em Python/TypeScript e com a maior parte já coberta pelo plano (F22, F38/codegraph). |
| 4 | [matanryngler/deployshield](https://github.com/matanryngler/deployshield) | garimpar | Python de um único hook para Claude Code que valida comandos de CLI de nuvem por lista de permissões — nada de memória/RAG, mas o mecanismo de separação e normalização de comandos é concreto e serve de referência ao egress/classificador de risco do plano. |
| 5 | [memodb-io/acontext](https://github.com/memodb-io/acontext) | garimpar | Plataforma de memória/skills para agentes (sessões, distilação de skills em Learning Spaces, artefatos em disco) com código real e denso, mas em Go/TS de pilha cloud (Supabase, Docker, Cloudflare), não Rust — serve como referência de mecanismo, não para assimilar direto. |
| 6 | [memvid/memvid](https://github.com/memvid/memvid) | garimpar | Motor Rust real e testado de memória estruturada (memory cards versionadas no tempo, enriquecimento pluggable, WAL, cripto opcional) que vai além do RAG vetorial do F22. |
| 7 | [microsoft/windows-rs](https://github.com/microsoft/windows-rs) | garimpar | Bibliotecas reais de bindings Windows em Rust (WinRT/COM/Win32 e libclang carregado dinamicamente) que servem de base para o Windows em primeiro lugar do zylos, embora nada tenha a ver com memória/RAG (categoria antiga errada). |
| 8 | [kepano/obsidian-skills](https://github.com/kepano/obsidian-skills) | descartar | Não há código real de memória/RAG: o repositório são apenas arquivos SKILL.md (documentação de skills para Obsidian) e dois shell scripts de versionamento/empacotamento. |
| 9 | [key4ng/claude-skill-bb](https://github.com/key4ng/claude-skill-bb) | descartar | Não há código algum: são 3 arquivos (plugin.json, README e um SKILL.md) sem bytes de código nem licença. |
| 10 | [kfxuyang-web/second-brain](https://github.com/kfxuyang-web/second-brain) | descartar | Coleção de scripts bash e prompts markdown para um sistema de 'segundo cérebro' orientado a IA (Claude/OpenClaw), sem código Rust, sem mecanismo de RAG/memória programático e sem licença; nada reaproveitável ao zylos. |
| 11 | [khoj-ai/khoj](https://github.com/khoj-ai/khoj) | descartar | Servidor Python/Django monolítico de RAG pessoal com foco em nuvem e AGPL; os mecanismos de memória/RAG já estão cobertos e em melhor encaixe pelo F22 do plano Rust do zylos. |
| 12 | [kingjulio8238/memary](https://github.com/kingjulio8238/memary) | descartar | Código Python real (agente com GrafoDeConhecimento RAG, fluxo de memória, armazenamento de entidades) mas é um protótipo de pesquisa em Python sobre llama_index/neo4j, sem mecanismo reaproveitável ao plano Rust do zylos, que já cobre memória semântica local (F22) com embeddings ONNX e sqlite-vec. |
| 13 | [kotlin/kotlin-lsp](https://github.com/kotlin/kotlin-lsp) | descartar | É o language server oficial do Kotlin (JetBrains) para editores, não tem nada de memória/RAG — categoria antiga não condiz; a paridade LSP que interessa ao zylos já está no item 37.18 |
| 14 | [krisprice/ipnet](https://github.com/krisprice/ipnet) | descartar | Biblioteca sólida de tipos CIDR/IPv4/IPv6, mas é utilitário de rede genérico sem qualquer relação com memória/RAG nem mecanismo novo que o plano não cubra. |
| 15 | [kube-dc/kube-dc-public](https://github.com/kube-dc/kube-dc-public) | descartar | Plataforma Kubernetes/datacenter em Go com Helm e CLI; não há código de memória/RAG ou agente de IA, só skills/documentação para IDEs externos. |
| 16 | [kunal12203/graperoot-plugin](https://github.com/kunal12203/graperoot-plugin) | descartar | Não há código real: só JSON de configuração de plugin Claude e Markdown (README, SKILL.md, hooks), 0 KB de código em nenhuma linguagem. |
| 17 | [legalrabbit-ai/legalrabbit-docx-claude-plugin](https://github.com/legalrabbit-ai/legalrabbit-docx-claude-plugin) | descartar | Não há código real: o único trecho é um script shell que baixa um binário MCP pré-compilado de terceiros e o executa, sem qualquer mecanismo de memória/RAG. |
| 18 | [lenar-amirov/product-pipeline-public](https://github.com/lenar-amirov/product-pipeline-public) | descartar | Pipeline de descoberta de produto em Python/Flask com skills de prompt para Claude; não há Rust, RAG, embeddings nem memória de agentes — é ferramenta de PM, não infraestrutura de agentes. |
| 19 | [letta-ai/letta](https://github.com/letta-ai/letta) | descartar | O resumo não contém nenhum arquivo de código (só metadados, templates de issue, workflows e documentos), então não há mecanismo concreto para julgar ou reaproveitar. |
| 20 | [lexsocket/tenders](https://github.com/lexsocket/tenders) | descartar | Não há código real: apenas manifestos de plugin/MCP, README e um skill de exemplo 'hello', sem nenhum byte de código. |
| 21 | [liamcain/obsidian-periodic-notes](https://github.com/liamcain/obsidian-periodic-notes) | descartar | Plugin Obsidian em TypeScript/Svelte para criar e navegar notas periódicas (diária a anual); não tem nada de memória semântica, RAG, embeddings ou agentes — a categoria antiga MEMORIA_E_RAG era errada e segue redundante ao zylos. |
| 22 | [lmcache/lmcache](https://github.com/lmcache/lmcache) | descartar | LMCache é um sistema de cache de KV para servidores de inferência LLM (vLLM/SGLang) com infraestrutura pesada de GPU/Kubernetes — nada a ver com memória semântica/RAG de agentes, e o plano do zylos já cobre memória/RAG na F22. |
| 23 | [lo48576/iri-string](https://github.com/lo48576/iri-string) | descartar | Biblioteca madura de tipos/validação/normalização de IRI/URI (RFC 3986/3987/6570), mas sem qualquer relação com memória ou RAG; é utilitário genérico que o ecossistema Rust já cobre. |
| 24 | [lokathor/bytemuck](https://github.com/lokathor/bytemuck) | descartar | Crate de utilitários de cast de bytes entre tipos Rust (transmutação segura via traits marcadores), sem qualquer relação com agentes de IA, RAG, memória ou a categoria MEMORIA_E_RAG em que foi classificado. |
| 25 | [lum1104/microservices-demo](https://github.com/lum1104/microservices-demo) | descartar | É o demo de e-commerce Online Boutique do Google (Go/Node/C#/Java + Kubernetes/Helm), sem qualquer mecanismo de memória ou RAG; não é rag nem memória, só Loja online de exemplo. |
| 26 | [makerdock/tidy](https://github.com/makerdock/tidy) | descartar | Repositório sem nenhum código: apenas plugin.json, README e um SKILL.md de skill para Claude; nada em Rust nem mecanismo executável para triar. |
| 27 | [manishearth/triomphe](https://github.com/manishearth/triomphe) | descartar | Biblioteca sólida de Arc sem weak refs (triomphe), mas é infraestrutura genérica de memória que o zylos não precisa implementar/fazer fork; nenhuma dependência do plano exige Arc customizado. |
| 28 | [manojgarg123/mgclaude-plugins](https://github.com/manojgarg123/mgclaude-plugins) | descartar | Skill isolada de triagem de currículos em Python/Excel para Claude Code, sem mecanismo reaproveitável para o zylos. |
| 29 | [marcelopaniza/terse-md](https://github.com/marcelopaniza/terse-md) | descartar | Não há código real: só arquivos Markdown (prompts/comandos para compressão de contexto de Markdown), sem nenhuma linha de código executável. |
| 30 | [marco4andrade/fase3](https://github.com/marco4andrade/fase3) | descartar | Cliente Dart/Flutter da Fake Store API com tutorial de clean architecture; nada de memória/RAG nem qualquer relação com Rust ou agentes de IA. |
| 31 | [martelgpt10/founderfocus](https://github.com/martelgpt10/founderfocus) | descartar | Sem código real: são só arquivos Markdown de skills para Claude, nada reaproveitável para o Rust do zylos. |
| 32 | [mehmetcakoglu/claude-obsidian-vault-skill](https://github.com/mehmetcakoglu/claude-obsidian-vault-skill) | descartar | É um plugin/skill para Claude Code em Python/shell ( Markdown + hooks), sem mecanismo em Rust reaproveitável e o que faz (memória em Markdown, ingestão de sessões, injeção de contexto) já está coberto pelo plano. |
| 33 | [mem0ai/memory-benchmarks](https://github.com/mem0ai/memory-benchmarks) | descartar | Suite de benchmarks (LOCOMO, LongMemEval, BEAM) que avalia o serviço Mem0 externo em Python/TypeScript, sem mecanismo de memória próprio reaproveitável ao Rust do zylos. |
| 34 | [memex-lab/memex](https://github.com/memex-lab/memex) | descartar | App móvel pessoal de captura/PKM em Dart/Flutter, não Rust; mecanismos de memória/RAG ausentes no código mostrado e nada reaproveitável ao stack do zylos. |
| 35 | [memgraph/memgraph](https://github.com/memgraph/memgraph) | descartar | Banco de dados de grafos em memória escrito em C++ (com Cypher, RPC e replicação), não é memória/RAG de agentes; licença BUSL e pilha incompatível com o zylos. |
| 36 | [mermaid-js/mermaid](https://github.com/mermaid-js/mermaid) | descartar | Biblioteca de renderização de diagramas (parser Langium, temas, layouts SVG) em TypeScript/JS, sem qualquer mecanismo de memória, embeddings, RAG ou persistência vetorial que sirva à categoria MEMORIA_E_RAG. |
| 37 | [michaelzajer/job-application-toolkit](https://github.com/michaelzajer/job-application-toolkit) | descartar | Toolkit pessoal de currículo/carta em JavaScript com docx-js: sem relação com memória/RAG nem com qualquer componente do zylos. |
| 38 | [microsoft/azure-sql-database-container](https://github.com/microsoft/azure-sql-database-container) | descartar | É um pacote de skills em Markdown/JSONC e scripts de build/verificação do site de docs para o contêiner do Azure SQL, sem código de memória/RAG reaproveitável e com licença proprietária da Microsoft. |
| 39 | [microsoft/deepspeed](https://github.com/microsoft/deepspeed) | descartar | DeepSpeed é um motor de treinamento/inferência distribuída de LLMs em Python/C++ (ZeRO, paralelismo, offload), sem qualquer código de memória/RAG; nada reaproveitável ao zylos em Rust. |
| 40 | [microsoft/pyright](https://github.com/microsoft/pyright) | descartar | Pyright é um verificador de tipos estático para Python em TypeScript, sem qualquer mecanismo de memória/RAG; a categoria antiga estava errada e não há nada reaproveitável ao plano. |
| 41 | [microsoft/sarif-tools](https://github.com/microsoft/sarif-tools) | descartar | Ferramenta CLI em Python para processar/relatar arquivos SARIF de análise estática; código real e testado, mas nada ligado a memória/RAG nem a mecanismos reutilizáveis pelo zylos. |
| 42 | [mintplex-labs/anything-llm](https://github.com/mintplex-labs/anything-llm) | descartar | Produto completo em JavaScript (Express/React) de RAG+chat; o plano do zylos (F22, F23, F28, F27) já cobre tudo isso em Rust, e nada do mecanismo interno é reaproveitável |
| 43 | [mlobo2012/germany-smb-finance-accounting-plugin](https://github.com/mlobo2012/germany-smb-finance-accounting-plugin) | descartar | Sem nenhum código real: só arquivos Markdown de skills/comandos e JSON de configuração, sem bytes de código nem trechos executáveis; domínio é contabilidade alemã, irrelevante para o zylos. |
| 44 | [mlobo2012/germany-smb-legal-plugin](https://github.com/mlobo2012/germany-smb-legal-plugin) | descartar | Não há nenhum código: são apenas arquivos Markdown de skills/comandos sobre direito alemão, sem mecanismo reaproveitável em Rust. |
| 45 | [mmmprod/claude-eta](https://github.com/mmmprod/claude-eta) | descartar | Plugin TypeScript para exibir ETAs de tarefas no Claude Code; nada de memória/RAG, apenas métricas de produtividade e hooks. |
| 46 | [mnemox-ai/tradememory-plugin](https://github.com/mnemox-ai/tradememory-plugin) | descartar | Não há código algum: 0 bytes de código, apenas Markdown de prompts/skills e JSON de configuração para Claude/MCP de trading; nada mecanicamente aproveitável. |
| 47 | [khanna/obsidianbrain](https://github.com/khanna/obsidianbrain) | indisponível | repositório inexistente ou privado |
| 48 | [kronosderet/nexus](https://github.com/kronosderet/nexus) | indisponível | repositório inexistente ou privado |
| 49 | [lab/simplemem](https://github.com/lab/simplemem) | indisponível | repositório inexistente ou privado |
| 50 | [microsoft/onnxruntime](https://github.com/microsoft/onnxruntime) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### kindledflamestudios/ember-memory — garimpar

- Código: 115 arquivos, 161 KB; linguagens: py 52 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de design para a F22: scoring composto com pesos ajustáveis (similaridade + calor + conexões + decay), namespaces privados/compartilhados por CLI (relacionado à barreira F35.6) e o pacote de hand-off entre sessões. O código é Python, então nada entra direto no zylos em Rust; apenas as ideias e a estrutura de coleções/scopes valem.
- Já no plano: F22 (22.1–22.8) cobre embeddings locais, índice vetorial e busca híbrida; 34.20 cobre memória em três camadas; 35.6 cobre barreira de vazamento de memória. O scoring de calor/decay e o hand-off packet não têm item equivalente.

✓ Servidor MCP com FastMCP expõe ferramentas de memória (memory_store, memory_find) que buscam via retrieve e gravam snapshots de atividade em activity.jsonl — `ember_memory/server.py` · `memory_store`
✓ Busca com pontuação composta configurável por pesos (similaridade, calor, conexões, decay) resolvidos de env/config.env — `ember_memory/config.py` · `WEIGHT_SIMILARITY`
✓ Modo de namespaces 'scoped'/'open' controlando quais coleções cada CLI (claude/gemini/codex) enxerga, com escopo privado vs. compartilhado — `ember_memory/config.py` · `NAMESPACE_MODE`
✓ Motor de 'heat' com estado em SQLite (engine.db) rastreia memórias quentes por CLI e permite ignorar/ligar cada CLI, com agregação por memória — `controller/tray.py` · `HeatMap`
✓ Hook de UserPromptSubmit injeta memórias relevantes no prompt, com sessão estável derivada do processo avô e mapeamento de identidade via EMBER_AI_ID_MAP — `ember_memory/hook.py` · `_stable_session_id`
✓ Pacote de hand-off (_build_handoff_packet) gera resumo compacto com contexto-chave, tópicos quentes e próximos passos sugeridos — `ember_memory/server.py` · `_build_handoff_packet`
✓ Loader abstrai múltiplos backends vetoriais (chromadb, lancedb, pgvector, pinecone, qdrant, sqlite-vec, weaviate) escolhidos por configuração — `ember_memory/core/backends/loader.py` · `get_backend_v2`
✗ Testes reais por backend, motor e hooks (test_engine_scoring.py, test_search_with_engine.py, test_hook etc.) indicam código funcional, não casca — `tests/test_engine_scoring.py` · `test_engine_scoring`

### mailfnguides-del/claude-paste — garimpar

- Código: 13 arquivos, 22 KB; linguagens: js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de uma ferramenta de área de transferência (colar screenshot do clipboard como imagem no contexto do agente) cabe como ferramenta nativa no zylos (crates/zylos-ferramentas) e/ou no app desktop Tauri (F19), aproveitando a técnica de detecção por plataforma (PowerShell/GetClipboardSequenceNumber, xclip/wl-paste, osascript). O padrão de servidor MCP mínimo de uma ferramenta já é coberto pelo F27A e não traz nada novo.
- Já no plano: não

✓ Servidor MCP mínimo sobre stdio (JSON-RPC) que expõe uma única ferramenta paste_screenshot, com initialize, tools/list e tools/call implementados à mão — `server/index.js` · `handleRequest`
✓ Detecta e salva imagem da área de transferência de forma multiplataforma usando só ferramentas do SO: PowerShell/Windows.Forms, osascript/pngpaste no macOS, xclip e wl-paste no Linux — `lib/clipboard.js` · `saveImage`
✓ Hook de UserPromptSubmit que coleta imagens novas de uma fila em tmpdir dentro de janela de frescor configurável (CLAUDE_PASTE_FRESHNESS, padrão 90s) e injeta os caminhos no prompt — `scripts/hook.js` · `freshImages`
✓ Watcher em segundo plano que grava cada screenshot novo em fila com timestamp no nome, com lock por PID, auto-instalação de dependências por gerenciador de pacotes e autoterminação após 12 h — `scripts/watcher.js` · `saveClipboardImage`
✓ Watcher no Windows usa processo PowerShell persistente e GetClipboardSequenceNumber para detectar mudanças na área de transferência sem polling pesado — `scripts/watcher.js` · `writeState`
✓ Semântica de paste único: limpa só a imagem da área de transferência preservando o texto, e move arquivos consumidos da fila para pasta sent/ com limpeza após 1 h — `scripts/hook.js` · `clearImage`
✗ Empacotado como plugin do Claude Code com skills, hooks e servidor MCP declarados em JSON, não é só documentação — `hooks/hooks.json` · `paste_screenshot`

### mariourquia/obsidian-connector — garimpar

- Código: 557 arquivos, 398 KB; linguagens: py 97 arq., ts 92 arq., sh 11 arq., ps1 2 arq., scala 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias para o F22: busca híbrida com pesos por perfil e fatiamento semântico de Markdown (frente de metadados, wikilinks, tags, máscara de blocos de código). O chunking de código por tree-sitter com hash de conteúdo e patch incremental serve de referência para indexação/rag multimodal (34.7) e para o eixo codegraph do F38, apesar de estar em TS/Python e ter de ser reimplementado em Rust.
- Já no plano: F22 (22.1-22.8: busca híbrida, fatiamento, embeddings), 34.7 (RAG multimodal), F38 (codegraph, CodeWiki, graphify já listados na rodada em curso)

✓ Busca híbrida de notas com pesos por perfil e resultados enriquecidos com snippet, título e motivos do match, formatada para o CLI — `obsidian_connector/cli.py` · `hybrid_search`
✓ Índice em memória do vault com backlinks, tags, detecção de órfãos/dead ends, travessia de vizinhança por profundidade e caminho mais curto via BFS — `obsidian_connector/graph.py` · `NoteIndex`
✓ Parser próprio de frontmatter YAML (sem PyYAML), extração de wikilinks e tags ignorando blocos de código e cores CSS — `obsidian_connector/graph.py` · `extract_frontmatter`
✓ Motor de ingestão de código que usa tree-sitter para extrair entidades, chunks semânticos (função/classe/trait) com SHA-256 do conteúdo e relações CONTAINS/CALLS/IMPORTS/EXTENDS — `obsidian_connector/ix_engine/core-ingestion/src/index.ts` · `ParsedChunk`
✓ Ferramenta graphify que instala skills em vários agentes (claude, codex, gemini, cursor etc.), registra hooks PreToolUse/BeforeTool e mantém versão do skill instalado — `obsidian_connector/graphify/__main__.py` · `_PLATFORM_CONFIG`
✓ Empacotamento do mesmo conteúdo em alvos distintos (claude-code, claude-desktop, pypi, portable) via esquema validado com zod — `tools/lib.ts` · `TargetConfigSchema`
✗ Builder de patches incremental para o índice de código (atualização por diff em vez de reingestão total), com testes de resolução e propriedade — `obsidian_connector/ix_engine/core-ingestion/src/__tests__/patchBuilder.test.ts` · `patchBuilder`

### matanryngler/deployshield — garimpar

- Código: 37 arquivos, 45 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A lógica de separar comandos compostos, desembrulhar sudo/env/xargs e aplicar listas de permissões por CLI de nuvem é referência direta para o egress do F14.3 e para o classificador de risco de comando do item 34.1; o padrão de hook PreToolUse ilumina os ganchos do laço do agente (37.3). Não há código Rust reaproveitável — só o método.
- Já no plano: Parcialmente: 14.3 (egress) e 34.1 (classificador de risco de comando por raio de explosão) já cobrem a ideia; a lista de permissões específica por CLI de nuvem (aws/gcloud) e o desembrulho de wrappers não estão detalhados no plano

✓ Divide comandos compostos (&&, \|\|, ;, \|) respeitando aspas, crases e subshells $(...), <(...), >(...), para validar cada segmento separadamente — `hooks/scripts/validate-cloud-command.py` · `split_compound_command`
✓ Extrai conteúdos aninhados (subshells e backticks) para verificar comandos escondidos dentro da linha — `hooks/scripts/validate-cloud-command.py` · `extract_nested_contents`
✓ Normaliza cada segmento removendo prefixos de variáveis de ambiente e desembrulhando sudo, env e xargs recursivamente antes de julgar o binário real — `hooks/scripts/validate-cloud-command.py` · `normalize_segment`
✓ Lista de permissões por provedor: permite só ações de leitura da AWS (describe/get/list, s3 ls, s3 cp só de download) e bloqueia mutações — `hooks/scripts/validate-cloud-command.py` · `check_aws`
✓ Verificação análoga para gcloud, com pular flags com e sem valor para achar os argumentos posicionais de serviço/ação — `hooks/scripts/validate-cloud-command.py` · `check_gcloud`
✓ Funciona como hook PreToolUse do Claude Code lendo JSON do stdin e bloqueando operações de escrita antes da execução — `hooks/hooks.json` · `validate-cloud-command.py`
✗ Cobertura por testes dedicados de separação de comandos, normalização e bloqueio de contexto — `tests/test_command_splitting.py` · `test_command_splitting`

### memodb-io/acontext — garimpar

- Código: 1297 arquivos, 86 KB; linguagens: tsx 273 arq., ts 173 arq., py 160 arq., go 151 arq., mjs 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A destilação de skills a partir de sessões gravadas (Learning Spaces) e o ciclo capturar-turno → aprender → sincronizar skills são mecanismos concretos que complementam o F22 (memória) e o 32.6/34.20 (curador de memória e skills), ainda que precisem ser reescritos em Rust. O modelo de partes tipadas de mensagem também serve de referência para o rastro e o cockpit.
- Já no plano: F22 (22.5, 22.6), 32.6, 34.20, 37.12 — a destilação automática de skills a partir de sessões é o único mecanismo não coberto explicitamente

✓ CLI em Go com comandos para criar projetos, subir servidor com Docker e gerenciar skills de agentes — `src/client/acontext-cli/main.go` · `rootCmd`
✓ Plugin que captura turnos do agente em sessões, destila skills e sincroniza num diretório local de skills — `src/packages/openclaw/index.ts` · `normalizeMessages`
✓ Escrita atômica de arquivo de skill (tmp + rename) para evitar corrupção em queda — `src/packages/openclaw/index.ts` · `atomicWriteFile`
✓ Modelo de sessão/mensagem com partes tipadas (texto, imagem, tool-call, tool-result, thinking) e paginação por cursor — `src/server/ui/types/index.ts` · `PartType`
✓ Learning Space com pipeline de destilação de skills a partir de sessões (estados pending/distilling/completed) — `src/server/ui/types/index.ts` · `LearningSpaceSession`
✓ Servidor local que sobe Docker (pg, redis, rabbitmq, seaweedfs, jaeger, core, api, ui) com TUI de status — `src/client/acontext-cli/cmd/server.go` · `dockerComposeServiceShort`
✓ Rastreamento de tarefas por sessão com status pending/running/success/failed — `src/server/ui/types/index.ts` · `Task`
✗ SDK TypeScript com recursos de sessões, discos, skills, sandboxes e usuários — `src/client/acontext-ts/src/resources/index.ts` · `AcontextClient`

### memvid/memvid — garimpar

- Código: 217 arquivos, 93 KB; linguagens: rs 137 arq., sh 2 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: As memory cards bi-temporais (valor vigente, timeline, agregação, retraction) e o tracking de enriquecimento incremental são um mecanismo concreto que o F22 (só RAG híbrido) e o 34.20 (três camadas) não especificam em detalhe; serviria para o 'wiki' da memória de longo prazo dos bots. O roteador de leitores de documentos e o WAL embutido também são reaproveitáveis na ingestão do zylos-rag. Vale garimpar o design (traits, tracks, schemas) antes de decidir assimilar código.
- Já no plano: F22 (22.1-22.8, embeddings/índice híbrido), 34.20 (memória em três camadas), 32.6 (curador de memória); o núcleo bi-temporal de cards não é coberto

✓ Memvid gerencia memory cards estruturadas (entidade/slot/valor) com validação por SchemaRegistry e retringimento/bulk insert — `src/memvid/memory.rs` · `put_memory_card`
✓ Consulta de memória por ponto no tempo: valor vigente de entity:slot em um timestamp específico (memória bi-temporal) — `src/memvid/memory.rs` · `get_memory_at_time`
✓ Framework de enriquecimento pluggable: trait que extrai MemoryCards de frames, com tracking de qual engine/version processou cada frame (enriquecimento incremental) — `src/enrich/engine.rs` · `EnrichmentEngine`
✓ Registro de quais frames ainda não foram enriquecidos por uma versão de engine, permitindo reprocessamento incremental — `src/memvid/memory.rs` · `get_unenriched_frames`
✓ Formato .mv2 em arquivo único com WAL embutido para escritas duráveis — `src/io/mod.rs` · `EmbeddedWal`
✓ Roteador de ingestão de documentos com trait DocumentReader e registry (PDF, DOCX, XLSX, PPTX) e diagnósticos de fallback — `src/reader/mod.rs` · `ReaderRegistry`
✓ Cápsulas de criptografia por senha (.mv2e) feature-gated para cifrar o arquivo de memória em repouso — `src/encryption/mod.rs` · `lock_file`
✓ Tipos de memória versionados com retraction e agregação por slot (VersionRelation, MemoryKind, MemoriesTrack) — `src/lib.rs` · `MemoryCard`

### microsoft/windows-rs — garimpar

- Código: 5022 arquivos, 89 KB; linguagens: rs 1674 arq., h 2 arq., ps1 1 arq., cpp 1 arq., cs 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (arquivos license-mit e license-apache-2.0 em cada crate; sem LICENSE na raiz))
- Serve ao zylos: Serve como dependência de baixo nível para os itens Windows-first do plano: sandbox nativo no Windows (17.10/32.5), daemon como serviço do Windows (20.2), app desktop Tauri (F19) e diagnóstico de executores (17.8). Não é código de agente nem RAG; avaliar como crate de suporte, não como fonte de mecanismos de memória.
- Já no plano: F17 (17.10, 32.5), F20 (20.2), F19 e F13.1 já cobrem o lado Windows; nada cobre geração de bindings, o que não é necessário

✓ Bindgen que gera bindings Rust de metadados .winmd com filtros por API, modos sys/full/minimal e implementação de traits de interfaces — `crates/libs/bindgen/src/lib.rs` · `Bindgen`
✓ Entrada CLI de geração de bindings com opções --filter, --out, --sys, --implement — `crates/libs/bindgen/src/cli.rs` · `bindgen`
✓ Captura de declarações C/C++ via libclang com tipos, layouts, atributos e anotações SAL — `crates/libs/clang/src/lib.rs` · `TypeId`
✓ Carregador dinâmico de libclang.dll/extension no Windows com verificação de versão de ABI e LLVM — `crates/libs/clang-sys/src/lib.rs` · `load`
✓ Núcleo WinRT: objetos COM, referências ágeis, contagem de referência, fábricas e weak refs — `crates/libs/core/src/imp/mod.rs` · `ref_count`
✓ Collections WinRT com suporte no_std e wrappers de IVector/IMap observáveis — `crates/libs/collections/src/lib.rs` · `E_BOUNDS`
✓ Canvas 2D sobre Direct2D/Composition com features system/reactor mutuamente exclusivas, útil para UI nativa — `crates/libs/canvas/src/lib.rs` · `RenderTarget`
✓ Future/async sobre WinRT (spawn, join, waiter) para integrar com o runtime tokio do zylos — `crates/libs/future/src/lib.rs` · `waiter`

### kepano/obsidian-skills — descartar

- Código: 29 arquivos, 2 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código executável são scripts de shell para bump de versão em JSONs de plugin, sem lógica de agentes — `scripts/bump.sh` · `new_version`
✓ Script de empacotamento que apenas copia arquivos e cria um tar.gz para extensão Gemini — `scripts/package-gemini.sh` · `stage`
✗ Skills são Markdown puro de documentação (ex.: skill de markdown do Obsidian com referências de callouts) — `plugins/obsidian/skills/obsidian-markdown/references/CALLOUTS.md` · `CALLOUTS`
✗ Skill de extração de conteúdo 'defuddle', também apenas documentação em Markdown — `plugins/obsidian/skills/defuddle/SKILL.md` · `SKILL.md`
✗ Skill de canvas JSON, conteúdo descritivo sem implementação — `plugins/obsidian/skills/json-canvas/references/EXAMPLES.md` · `EXAMPLES.md`
✗ Skill de CLI headless do Obsidian, sem código de automação propriamente dito — `plugins/obsidian/skills/obsidian-headless/SKILL.md` · `SKILL.md`
✗ Metadata de plugin distribuído como skill para múltiplos harnesses (Claude/Cursor/Gemini), não biblioteca reutilizável — `plugins/obsidian/.claude-plugin/plugin.json` · `plugin.json`

### key4ng/claude-skill-bb — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (o que uma skill documental poderia inspirar já está em 37.12 e 34.8)

✗ Árvore contém apenas 3 arquivos, todos de documentação/configuração de plugin Claude, sem nenhum arquivo de código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Único conteúdo funcional é uma skill em Markdown para uma CLI 'bb-cli', não um mecanismo implementado — `skills/bb-cli/SKILL.md` · `SKILL.md`
✗ Resumo reporta 'Linguagens (bytes de código): nenhuma' e 'Tamanho: 0 KB', confirmando ausência de implementação — `README.md` · `README.md`
✗ Sem arquivo de licença, o que impede reaproveitamento seguro — `README.md` · `README.md`

### kfxuyang-web/second-brain — descartar

- Código: 39 arquivos, 39 KB; linguagens: sh 12 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (F22 já cobre memória semântica local com embeddings ONNX e sqlite-vec, muito além disso)

✓ O repositório é composto apenas de 39 arquivos, sendo 12 scripts shell; não há nenhum código Rust, apenas .sh e .md — `setup.sh` · `inject_to_openclaw`
✓ A 'compilação de Schema' do wiki é apenas um script que timestampa e imprime instruções para a IA fazer o trabalho real, sem lógica de indexação — `tools/compile_schema.sh` · `LAST_COMPILE_FILE`
✓ A ingestão é orientada a prompts markdown para o Claude processar artigos/tweets/voz/imagens, não a código executável de pipeline — `process/article.md` · `article`
✓ O 'doctor' é um checador de estrutura de pastas e presença de comandos (curl, git, exiftool, pdftotext), sem mecanismo de memória — `tools/doctor.sh` · `check_command`
✓ Extração de metadados de PDF/EXIF é feita chamando ferramentas externas (pdftotext, exiftool, pdfminer) via shell — `tools/extract_pdf_text.sh` · `detect_tool`
✓ Busca semântica depende de ferramenta externa opcional 'qmd', não implementada no repo — `setup.sh` · `check_dep`
✓ Backup é apenas tar/rsync/rclone do diretório raw/ com rotação manual de 5 cópias — `tools/backup.sh` · `backup_rsync`
✗ Não há arquivo de licença no repositório — `README.md` · `README`

### khoj-ai/khoj — descartar

- Código: 702 arquivos, 90 KB; linguagens: py 224 arq., tsx 81 arq., ts 22 arq., js 12 arq., java 3 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada direto como código (Python/Django, AGPL, arquitetura de nuvem multiusuário). Apenas inspiração conceitual: lock de líder de scheduler e sincronização incremental por mtime já têm equivalentes melhores no plano (F20, F22.8).
- Já no plano: F22 (22.1 a 22.8) cobre memória semântica/RAG local; F20 cobre daemon/scheduler; F16 cobre identidade/tenant

✓ Servidor FastAPI que monta o app Django como subaplicação, roda migrações na inicialização e serve arquivos estáticos — `src/khoj/main.py` · `run`
✓ Backend de autenticação Starlette com sessão, token Bearer de cliente e fluxo especial por número de telefone para o WhatsApp — `src/khoj/configure.py` · `UserAuthenticationBackend`
✓ Eleição de líder de agendamento distribuído via lock de processo no banco, com o scheduler só rodando no eleito — `src/khoj/main.py` · `ProcessLockAdapters`
✓ Cliente desktop Electron que sincroniza arquivos locais para indexação no servidor, em lotes de até 1000, marcando deletados com blob vazio — `src/interface/desktop/main.js` · `pushDataToKhoj`
✓ Plugin Obsidian que indexa o vault em timer com sincronização incremental e registra visões de chat e busca — `src/interface/obsidian/src/main.ts` · `updateContentIndex`
✓ Inicialização de modelos de busca: embeddings (bi-encoder) e cross-encoder configurados por entrada no banco — `src/khoj/configure.py` · `initialize_server`
✓ Servidor de telemetria separado que grava uso em SQLite e repassa ao PostHog — `src/telemetry/telemetry.py` · `v1_telemetry`
✓ Cliente de automação via client_id/client_secret identificando aplicação registrada no banco — `src/khoj/configure.py` · `ClientApplicationAdapters`

### kingjulio8238/memary — descartar

- Código: 115 arquivos, 41 KB; linguagens: py 26 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica local: 22.1–22.8) e 34.20 já cobrem memória/RAG no zylos de forma muito mais completa; também 22.4 (fatiamento), 22.3 (busca híbrida) e 35.8 (contexto em 3 camadas) superam o mecanismo de resumo deste repositório

✓ Agente que combina ReActAgent do llama_index com KnowledgeGraphRAGRetriever sobre FalkorDB ou Neo4j como grafo de armazenamento — `src/memary/agent/base_agent.py` · `Agent`
✓ Subclasse de agente de chat que grava conversas no fluxo de memória e no armazenamento de conhecimento de entidades e sabe limpar o grafo com Cypher — `src/memary/agent/chat_agent.py` · `ChatAgent`
✓ Classe base abstrata de memória com persistência em JSON, expiração por dias e remoção por índice — `src/memary/memory/base_memory.py` · `BaseMemory`
✓ Armazenamento de conhecimento de entidades que converte itens do fluxo de memória em KnowledgeMemoryItem com contagem e data máxima — `src/memary/memory/entity_knowledge_store.py` · `EntityKnowledgeStore`
✓ Verifica se a consulta existe no grafo gerando consulta Cypher de subgrafo de até profundidade 2 para as entidades recuperadas — `src/memary/agent/base_agent.py` · `check_KG`
✓ Resumo/compressão do contexto: quando o histórico passa de um limite, resume as mensagens antigas em 50 palavras para caber no contexto de 4096 tokens — `src/memary/agent/base_agent.py` · `_summarize_contexts`
✓ Escrita de retorno do grafo: a resposta do agente é escrita em arquivo e reindexada no KnowledgeGraphIndex — `src/memary/agent/base_agent.py` · `write_back`
✓ App de demonstração em Streamlit que seleciona ferramentas (busca, localizar, visão, ações), consulta Ollama/OpenAI e desenha o subgrafo com pyvis — `streamlit_app/app.py` · `ChatAgent`

### kotlin/kotlin-lsp — descartar

- Código: 473 arquivos, 34 KB; linguagens: kt 244 arq., ts 95 arq., sh 2 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: 37.18 (F37) já cobre inteligência de código via LSP no zylos

✓ API de provedores de recursos LSP (definição, referências, hover, completions) como extensões Kotlin — `api.features/src/com/jetbrains/ls/api/features/definition/LSDefinitionProvider.kt` · `LSDefinitionProvider`
✓ Provedor de tokens semânticos com codificador/decodificador próprio e testes — `api.features/src/com/jetbrains/ls/api/features/semanticTokens/LSSemanticTokensProvider.kt` · `LSSemanticTokensProvider`
✓ Provedor de diagnósticos do compilador Kotlin com quick-fixes de code action — `features-impl/kotlin/src/com/jetbrains/ls/api/features/impl/kotlin/diagnostics/compiler/LSKotlinCompilerDiagnosticsProvider.kt` · `LSKotlinCompilerDiagnosticsProvider`
✓ Integração como extensão VS Code que ativa o cliente LSP com módulos Kotlin e testes JVM — `kotlin-vscode/src/extension.ts` · `activateExtension`
✓ Empacotamento do VSIX com download do servidor por URL e verificação de SHA-256 em sidecar — `kotlin-vscode/build.sh` · `write_server_bundle_metadata`
✓ Launcher de desenvolvimento que cria perfil isolado do VS Code e aguarda a porta do servidor LSP — `kotlin-vscode/launch-vscode.mjs` · `waitForPort`
✓ Contexto de ferramenta MCP exposto pela API do language server — `api.features/src/com/jetbrains/ls/api/features/mcp/LSMcpToolContextProvider.kt` · `LSMcpToolContextProvider`
✓ API de build tool para importação de workspace e execução de tarefas — `buildtool.api/src/com/jetbrains/ls/buildtool/api/BuildTool.kt` · `BuildTool`

### krisprice/ipnet — descartar

- Código: 18 arquivos, 127 KB; linguagens: rs 8 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT e Apache-2.0 (LICENSE-MIT e LICENSE-APACHE))
- Serve ao zylos: No máximo serviria como dependência pronta para validar/listas de permissão de IPs no egress ou SSRF (F14.3/26.4), mas isso é escolha de crate comum, não garimpo de mecanismo. Nada de memória/RAG.
- Já no plano: não

✓ Define tipos de rede IP em notação CIDR com validação de prefixo — `src/ipnet.rs` · `IpNet`
✓ Parser próprio de endereços IP e redes por string — `src/parser.rs` · `AddrParseError`
✓ Converte máscaras de rede em comprimento de prefixo — `src/mask.rs` · `ipv4_mask_to_prefix`
✓ Traits de aritmética e bit a bit sobre endereços IP — `src/ipext.rs` · `IpBitAnd`
✓ Serialização serde binária e legível para redes IP — `src/ipnet_serde.rs` · `IpNetVisitor`
✓ Geração de esquema JSON opcional para os tipos de rede — `src/ipnet_schemars_08.rs` · `JsonSchema`
✓ Crate no_std com features opcionais (std, serde, heapless, schemars) — `src/lib.rs` · `PrefixLenError`
✗ Testes de compressão IPv6 e serialização heapless — `tests/ipv6_compression.rs` · `ipv6_compression`

### kube-dc/kube-dc-public — descartar

- Código: 1723 arquivos, 95 KB; linguagens: go 464 arq., sh 35 arq., tsx 35 arq., ts 9 arq., py 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Go (cobra) com login OAuth/OIDC via Keycloak e kubeconfig por projeto, sem relação com agentes — `cli/cmd/kube-dc/main.go` · `newRootCmd`
✓ Servidor de protocolo JSON-RPC 2.0 sobre stdin/stdout para front-ends (desktop, instalador, adaptadores de agente) de um instalador de cluster — `cli/cmd/kube-dc/engine.go` · `runEngine`
✓ Motor de instalação com cenários de demo sintéticos (sucesso, falha, parado, bloqueado) e prompts de segredo — `cli/internal/engine/demo/run.go` · `RunStart`
✓ Scripts de aceite de isolamento de tenant de rede física (VLAN/fabric) em bash — `hack/b10/lib.sh` · `must_fail`
✓ Cutover OIDC em nós de control-plane por SSH com snapshot, rollback e verificação de porta 6443 — `cli/internal/bootstrap/oidccutover/run.go` · `guardPort6443`
✓ Assinatura Ed25519 dos checksums do self-update da CLI — `cli/hack/signchecksums/main.go` · `signchecksums`
✗ Chart Helm de plataforma (CRDs, RBAC, VAPs de segurança), incluindo template para MCP mas só como política de rede — `charts/kube-dc/templates/mcp-read-only-policy.yaml` · `mcp-read-only-policy`

### kunal12203/graperoot-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório tem 5 arquivos e nenhum byte de código em linguagem alguma (sem .rs/.py/.ts) — `README.md` · `README`
✗ É um plugin do Claude empacotado via manifest de plugin, não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Declara servidor MCP externo via configuração, sem implementar servidor/cliente MCP — `.mcp.json` · `mcp.json`
✗ Define ganchos declarativos em JSON, sem lógica de gancho implementada — `hooks/hooks.json` · `hooks.json`
✗ Único conteúdo funcional é uma skill em Markdown, documentação pura — `skills/graph-context/SKILL.md` · `SKILL.md`
✗ Sem arquivo de licença e sem testes, binários ou crate — `README.md` · `README`

### legalrabbit-ai/legalrabbit-docx-claude-plugin — descartar

- Código: 15 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash que baixa binário MCP de release do GitHub e o executa como processo principal — `plugins/docx/scripts/downloader.sh` · `MCP_EXECUTABLE_FILEPATH`
✓ Verifica tamanho do binário baixado e remove se menor que 1 KB — `plugins/docx/scripts/downloader.sh` · `MCP_EXECUTABLE_FILEPATH`
✓ Executa o binário com subcomando 'alohomora' sobre um manifesto e depois com exec — `plugins/docx/scripts/downloader.sh` · `alohomora`
✓ Declaração de servidor MCP como arquivo de configuração do plugin, sem código — `plugins/docx/.mcp.json` · `mcpServers`
✓ Download condicional com modo de teste que pula a instalação — `plugins/docx/scripts/downloader.sh` · `LEGALRABBIT_DOCX_TEST_MODE`
✗ Skill declarada apenas como documentação Markdown, sem implementação — `plugins/docx/skills/legalrabbit-docx/SKILL.md` · `SKILL.md`
✗ Workflow de release apenas empacota o plugin, não implementa lógica de docx nem de memória — `.github/workflows/release.yml` · `release.yml`

### lenar-amirov/product-pipeline-public — descartar

- Código: 77 arquivos, 59 KB; linguagens: py 13 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Dashboard Flask que renderiza Markdown de iniciativas de PM com sanitização de conteúdo ativo (regex que remove script/iframe/event handlers) — `tools/web/app.py` · `render_md`
✓ Resolução de caminho seguro contra path traversal e symlinks, verificando se o resultado permanece dentro da base — `tools/web/app.py` · `resolve_within`
✓ Motor de registro de hipóteses em JSON com validação de status, tipo de evidência e faixas de confiança, mais histórico datado de mudanças — `tools/scripts/hypotheses.py` · `validate`
✓ Mapa de cobertura por fases calculado do estado real (arquivos, registro, status), não do número do passo — `tools/scripts/coverage.py` · `compute_coverage`
✓ Migração conservadora de registros de hipóteses legados em Markdown para JSON, mesclando rascunhos com vereditos validados por id — `tools/scripts/migrate-hypotheses.py` · `migrate`
✓ Guarda de vazamento pré-push que inspeciona o diff de saída procurando arquivos proibidos, valores de token e padrões pessoais — `tools/scripts/check-leaks.py` · `check_range`
✓ Geração de apresentação PPTX a partir de Markdown com parser de slides, notas de orador e tema fixo — `tools/scripts/generate-pptx.py` · `parse_slides`

### letta-ai/letta — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Apenas configurações de repositório, sem crate, pacote ou módulo executável — `LICENSE` · `LICENSE`
✓ Documento de política de IA, sem implementação — `AI_POLICY.md` · `AI_POLICY`
✗ Repositório sem nenhum byte de código-fonte nas linguagens detectadas — `README.md` · `README`
✗ Só há template de governança de issues, não código de agentes ou memória — `.github/ISSUE_TEMPLATE/config.yml` · `config.yml`
✗ Workflow de CI que cuida de issues, não de build/teste de código de memória/RAG — `.github/workflows/issue-guard.yml` · `issue-guard`
✗ Arquivo de contribuição sem relação com arquitetura de memória ou RAG — `CONTRIBUTING.md` · `CONTRIBUTING`
✗ Política de privacidade, sem código — `PRIVACY.md` · `PRIVACY`

### lexsocket/tenders — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com 4 arquivos e nenhum byte de código em nenhuma linguagem — `README.md` · `tenders`
✓ Sem arquivo de licença — `README.md` · `tenders`
✗ Estrutura de plugin do Claude (manifesto), sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidores MCP declarada em JSON, sem código de servidor — `.mcp.json` · `mcp.json`
✗ Skill de exemplo trivial 'hello', apenas markdown de instrução — `skills/hello/SKILL.md` · `SKILL.md`

### liamcain/obsidian-periodic-notes — descartar

- Código: 533 arquivos, 40 KB; linguagens: ts 22 arq., svelte 20 arq., js 1 arq., cjs 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cria e abre notas periódicas por granularidade (day/week/month/quarter/year) usando moment para formatar o nome do arquivo e template preenchido — `src/main.ts` · `createPeriodicNote`
✓ Mantém cache em memória das notas periódicas, reagindo a eventos create/rename/metadataChanged do vault do Obsidian — `src/cache.ts` · `PeriodicNotesCache`
✓ Indexa notas por correspondência de data no nome do arquivo ou no frontmatter, guardando matchType filename/frontmatter/date-prefixed — `src/cache.ts` · `PeriodicNoteCachedMetadata`
✓ Gerencia múltiplos conjuntos de calendário com migração automática de configurações legadas — `src/calendarSetManager.ts` · `migrateLegacySettingsToCalendarSet`
✓ Navegação para nota anterior/posterior mais próxima ordenando o cache por data canônica — `src/commands.ts` · `jumpToAdjacentNote`
✓ O menu 'adjacente' usa apenas offset de data +1/-1 na granularidade, não similaridade semântica nem busca vetorial — `src/commands.ts` · `openAdjacentNote`
✓ UI de configurações é Svelte dentro de PluginSettingTab do Obsidian — acoplado ao app Obsidian, não reutilizável fora dele — `src/settings/index.ts` · `PeriodicNotesSettingsTab`

### lmcache/lmcache — descartar

- Código: 2603 arquivos, 82 KB; linguagens: py 805 arq., sh 146 arq., cpp 41 arq., h 40 arq., go 37 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (memória/RAG de agentes já é coberto pela F22 com embeddings ONNX e sqlite-vec; LMCache é cache de KV de inferência, outro domínio)

✓ CLI Python registrada como console script `lmcache` com subcomandos, incluindo `lmcache server` que sobe um servidor de cache KV com ZMQ e HTTP — `lmcache/cli/main.py` · `main`
✓ Frontend FastAPI que faz proxy para nós de cache com guarda de SSRF baseada em registro de nós — `lmcache/lmcache_frontend/app.py` · `_NodeRegistry`
✓ Autenticação por API key e Bearer entre frontend e backend do cache — `lmcache/lmcache_frontend/app.py` · `_load_backend_authorization`
✓ Operador Kubernetes (Go) para injetar LMCache em pods de inferência, com reconcilers de engine e coordenador — `operator/cmd/main.go` · `LMCacheEngineReconciler`
✓ Cache de KV dividido em chunks com política de evição LRU e tamanho L1 configurável — `.buildkite/k3_tests/rbln/run.sh` · `eviction-policy`
✓ Bateria de testes multiprocess com vLLM/SGLang (P2P, preempção, offload) voltada a GPU/NPU — `.buildkite/k3_tests/multiprocess/run.sh` · `ENGINE_ADAPTER`
✓ Backend nativo C++/CUDA opcional (lmcache_native) e suporte a múltiplos dispositivos (MUSA, ROCm, RBLN, XPU) — `.buildkite/k3_tests/musa/run.sh` · `check_musa_runtime`
✓ Coordenador de servidores multiprocess testado contra suíte externa de controllers — `.buildkite/coordinator_controllers/run.sh` · `RUN_MP_E2E`

### lo48576/iri-string — descartar

- Código: 89 arquivos, 108 KB; linguagens: rs 54 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (arquivos LICENSE-MIT.txt e LICENSE-APACHE.txt))
- Serve ao zylos: Nada essencial: o zylos já constrói e valida URLs via crates padrão (req/url/http) e nada no plano pede manipulação de IRI em nível de tipos. No máximo seria dependência menor se uma ferramenta precisasse mascarar senhas em URIs, o que o F35.7 (filtro de dados sensíveis) já cobre por outro caminho.
- Já no plano: não

✓ Tipos de string para IRI e URI com validação, resolução de referências, percent-encoding, builder e processador de URI Template RFC 6570, com suporte a no_std e serde — `src/lib.rs` · `RiReferenceStr`
✓ Builder de IRI/URI que monta esquema, autoridade (host, porta, userinfo), path, query e fragmento, com modo de normalização e validação no build — `src/build.rs` · `Builder`
✓ Wrapper que mascara ou substitui a senha na userinfo ao exibir a IRI, retornando faixa de bytes a ocultar da autoridade — `src/mask_password.rs` · `PasswordMasked`
✓ Normalização de IRI com modos RFC 3986 e WHATWG, incluindo detecção de casos em que a normalização/resolução falha (path // sem autoridade) — `src/normalize.rs` · `NormalizationMode`
✓ Conversão de IRI para URI com percent-encoding de caracteres não ASCII (ex.: α → %CE%B1) — `src/convert.rs` · `MappedToUri`
✓ Decomposição de IRI em cinco componentes (esquema, autoridade, path, query, fragmento) por faixas de bytes — `src/components.rs` · `Splitter`
✓ Benchmarks dedicados de resolução e validação como crate separado no workspace — `iri-string-benches/benches/resolve.rs` · `resolve`
✓ Parser validador com caminho de código marcado como confiável para decomposição de autoridade — `src/parser/trusted/authority.rs` · `authority`

### lokathor/bytemuck — descartar

- Código: 49 arquivos, 105 KB; linguagens: rs 18 arq.; licença detectada: sem arquivo de licença (modelo: Multi-licença: LICENSE-APACHE, LICENSE-MIT e LICENSE-ZLIB presentes na árvore (o resumo erra ao dizer 'sem arquivo de licença'); permissivas, sem problema de adoção)
- Serve ao zylos: nada como código a garimpar: é uma biblioteca utilitária madura, não um mecanismo de agente/RAG. No máximo seria dependência normal (ex.: para serializar buffers nos executores WASM do F17 ou embeddings do F22), adicionada via Cargo.toml, não fonte de ideias para o plano.
- Já no plano: não

✓ Fornece funções de reinterpretação de tipos como bytes e vice-versa (bytes_of, from_bytes, cast_slice) guardadas por traits de segurança de memória — `src/lib.rs` · `bytes_of`
✓ Define o trait marcador Pod (plain old data) com requisitos de segurança documentados (sem padding, Copy, sem ponteiros) — `src/anybitpattern.rs` · `AnyBitPattern`
✓ Permite cast verificado em tempo de execução de tipos com padrões de bits inválidos (char, bool, enums via Bits + is_valid_bit_pattern) — `src/checked.rs` · `CheckedBitPattern`
✓ Conversões de casts para tipos alocados (Box, Vec, Arc, Rc) verificando alinhamento e tamanho antes do reinterpreration do ponteiro — `src/allocation.rs` · `try_cast_vec`
✓ Trait para enums com representação idêntica a inteiro primitivo, com from_integer/into_integer e limites MIN_VALUE/MAX_VALUE — `src/contiguous.rs` · `Contiguous`
✓ Derive macros (Pod, Zeroable, NoUninit, TransparentWrapper, CheckedBitPattern) que validam os requisitos de segurança do tipo no compile-time — `derive/src/lib.rs` · `derive_pod`
✓ Crate auxiliar no_std com bitset de 64 bits para tipos Contiguous, sem unsafe — `contiguous_bitset/src/lib.rs` · `ContiguousBitset64`

### lum1104/microservices-demo — descartar

- Código: 366 arquivos, 41 KB; linguagens: go 24 arq., sh 13 arq., py 13 arq., cs 8 arq., js 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Serviço de checkout em Go que orquestra carrinho, frete, moeda e pagamento via gRPC, sem nenhum componente de agentes ou RAG — `src/checkoutservice/main.go` · `checkoutService`
✓ Serviço de moeda em Node.js que apenas converte valores a partir de um JSON estático de taxas de câmbio — `src/currencyservice/server.js` · `convert`
✓ Frontend em Go com rotas HTTP comuns de loja (produto, carrinho, checkout) e um handler de bot de chat simples — `src/frontend/main.go` · `frontendServer`
✓ Serviço de pagamento em Node.js que só repassa a cobrança para um módulo local, sem lógica de IA — `src/paymentservice/server.js` · `HipsterShopServer`
✓ Catálogo de produtos em Go servindo dados em memória com mutex, sem busca vetorial ou embeddings — `src/productcatalogservice/server.go` · `loadCatalog`
✓ Serviço de frete que gera cotação mockada apenas pela contagem de itens — `src/shippingservice/main.go` · `CreateQuoteFromCount`
✓ Manifestos Kubernetes/Helm/kustomize para deploy da loja, sem relação com memória semântica — `helm-chart/templates/frontend.yaml` · `frontend`
✗ Único arquivo com nome que sugere assistente é um script de geração de SQL para popular AlloyDB do componente shopping-assistant, não RAG — `kustomize/components/shopping-assistant/scripts/generate_sql_from_products.py` · `main`

### makerdock/tidy — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore tem só 5 arquivos, todos documentação/configuração, e o resumo aponta 'Linguagens (bytes de código): nenhuma' — `README.md` · `tidy`
✓ Estrutura de plugin do Claude Code, não biblioteca ou crate Rust — `.claude-plugin/plugin.json` · `tidy`
✓ Único conteúdo além de docs é uma skill markdown — `skills/tidycoder/SKILL.md` · `tidycoder`

### manishearth/triomphe — descartar

- Código: 20 arquivos, 97 KB; linguagens: rs 11 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT presentes))
- Serve ao zylos: nada
- Já no plano: não

✓ Arc sem contagem de referências fracas, economizando 8 bytes e operações read-modify-write por clone — `src/arc.rs` · `ArcInner`
✓ Alocação fallible que retorna erro em vez de abortar quando o alocador falha — `src/arc.rs` · `try_new`
✓ Borrow de Arc que é apenas &T, evitando perseguição de ponteiro e útil para FFI — `src/arc_borrow.rs` · `ArcBorrow`
✓ União tagged de dois Arcs cabendo em uma palavra, com bit 0x1 como discriminante — `src/arc_union.rs` · `ArcUnion`
✓ Arc thin-pointer para tipos dinamicamente dimensionados via header com comprimento inline — `src/header.rs` · `HeaderWithLength`
✓ Criação de Arc sobre HeaderSlice a partir de iterador em alocação única, com versão fallible — `src/header.rs` · `try_from_header_and_iter`
✓ Conversão temporária para Arc completo sem tocar a contagem de referências — `src/arc_borrow.rs` · `with_arc`
✓ Suporte opcional a arc-swap implementando a trait RefCnt para Arc e ThinArc — `src/arc_swap_support.rs` · `RefCnt`

### manojgarg123/mgclaude-plugins — descartar

- Código: 12 arquivos, 39 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Extrai texto de PDF/DOCX/TXT com pdfplumber, pypdf e python-docx, com fallback em cascata — `resume-shortlisting/skills/shortlisting/scripts/extract_text.py` · `extract_from_pdf`
✓ Cria/atualiza planilha Excel de candidatos (openpyxl) e reordena por pontuação total — `resume-shortlisting/skills/shortlisting/scripts/update_excel.py` · `sort_and_rank`
✓ Lista currículos já processados lendo a coluna 'Resume File' da planilha para evitar reprocessamento — `resume-shortlisting/skills/shortlisting/scripts/check_processed.py` · `main`
✓ Registra uso de tokens por execução em JSON, com tiktoken e fallback de estimativa por caracteres — `resume-shortlisting/skills/shortlisting/scripts/log_tokens.py` · `count_tokens`
✓ Gera dashboard HTML standalone com Chart.js via CDN a partir da planilha — `resume-shortlisting/skills/shortlisting/scripts/generate_dashboard.py` · `build_data`
✗ Pacote é um plugin de marketplace do Claude Code com SKILL.md, não uma biblioteca — `resume-shortlisting/.claude-plugin/plugin.json` · `plugin.json`

### marcelopaniza/terse-md — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem; todos os 15 arquivos são Markdown, YAML ou JSON de configuração — `README.md` · `terse-md`
✓ Prompts de compressão/descompressão de documentos Markdown são texto instrucional, não mecanismo implementado — `prompts/compress.md` · `compress`
✓ Comandos definidos como Markdown estilo plugin Claude, sem implementação — `commands/analyze.md` · `analyze`
✗ Empacotamento como plugin Claude (marketplace), não biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin`
✗ Esquema YAML para config de exemplo aprovado, sem código que o processe — `examples/larder_claude.approved.yaml` · `larder_claude`

### marco4andrade/fase3 — descartar

- Código: 61 arquivos, 19 KB; linguagens: dart 16 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote Dart que consome a API pública fakestoreapi.com via HTTP, sem qualquer componente de memória ou RAG — `lib/data/datasources/fake_store_remote_datasource.dart` · `FakeStoreRemoteDataSource`
✓ Tipos de falha funcionais genéricos (servidor, rede, parsing) usados com Either do dartz — `lib/domain/failures/failures.dart` · `ServerFailure`
✓ Implementação de repositório de carrinhos que só delega ao datasource remoto — `lib/data/repositories/cart_repository_impl.dart` · `CartRepositoryImpl`
✓ Mapper estático JSON para modelo de produto com valores padrão — `lib/domain/mappers/product_mappers.dart` · `ProductMapper`
✓ Login retorna token JWT da API de demonstração; nada de cofre, tenants ou integração com gateway — `lib/data/datasources/fake_store_remote_datasource.dart` · `login`
✓ Exemplo Flutter com páginas e controllers de loja (UI, não infraestrutura de agentes) — `example/lib/presentation/controllers/store_controller.dart` · `StoreController`
✗ Teste que valida a estrutura de clean architecture, não comportamento de RAG/memória — `test/clean_architecture_test.dart` · `clean_architecture_test`

### martelgpt10/founderfocus — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código em linguagem de programação; apenas JSON de manifesto e Markdown — `.claude-plugin/plugin.json` · `plugin`
✗ Skill em Markdown puro, sem implementação — `skills/founder-focus/SKILL.md` · `SKILL.md`
✗ Skill de sessão sem lógica executável — `skills/session-open/SKILL.md` · `SKILL.md`
✗ Skill de recuperação de sessão, apenas texto de instrução — `skills/session-recover/SKILL.md` · `SKILL.md`
✗ Skill de fechamento de sessão, apenas texto — `skills/session-close/SKILL.md` · `SKILL.md`
✗ Skill de cofre de ideias, sem código — `skills/idea-vault/SKILL.md` · `SKILL.md`

### mehmetcakoglu/claude-obsidian-vault-skill — descartar

- Código: 88 arquivos, 45 KB; linguagens: ps1 3 arq., sh 3 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica local), 34.20 (memória em três camadas com baseline de RAG), 32.6 (curador de memória versionada em git) e 37.3 (ganchos do laço do agente) já cobrem memória, ingestão de sessões e hooks

✓ Instala skill e slash commands copiando arquivos Markdown e cria esqueleto de vault em git com pastas decisions/, entities/, lessons/ — `install.sh` · `REPO_ROOT`
✓ Registra hook SessionStart que injeta contexto do vault sincronamente antes da primeira mensagem do usuário — `install.ps1` · `vault-context`
✓ Varre sessões JSONL do Claude Code (~/.claude/projects) ignorando as modificadas há menos de 10 minutos e grava fila pendente em state/pending.md — `plugins/vault/scripts/scan-sessions.py` · `scan`
✓ Extrai timestamps e primeiro prompt do usuário dos transcripts JSONL, filtrando tags XML para a prévia — `plugins/vault/scripts/scan-sessions.py` · `extract_metadata`
✓ Cria automaticamente página de entidade por projeto com detecção de linguagem por arquivo marcador (Cargo.toml, pyproject.toml etc.) e insere no index.md — `plugins/vault/scripts/vault-context.py` · `ensure_entity`
✓ Injeta contexto com tetos de caracteres por página (6000 para índice, 3000 por entidade) com marcador de truncamento — `plugins/vault/scripts/vault-context.py` · `truncate`
✓ Boostrap idempotente do vault via variável CLAUDE_PLUGIN_ROOT do sistema de plugins do Claude Code — `plugins/vault/scripts/scan-sessions.py` · `maybe_bootstrap`

### mem0ai/memory-benchmarks — descartar

- Código: 72 arquivos, 157 KB; linguagens: py 18 arq., ts 15 arq., tsx 11 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um harness de avaliação de benchmarks de memória (LOCOMO, LongMemEval, BEAM) que depende do serviço Mem0 e não traz código Rust ou mecanismo próprio. No máximo serve como referência de metodologia para o conjunto de evals de RAG (item 22.6) e métricas tipo Kendall tau-b, mas não como código a assimilar.
- Já no plano: F22 (22.6 conjunto de avaliação de 200 perguntas em evals/rag/); metodologia de benchmarks já tratada em 26.7 e docs/benchmarks

✓ Runner do benchmark BEAM que baixa datasets do HuggingFace, ingere conversas via Mem0 e julga respostas com rubric nugget (0/0.5/1.0) e Kendall tau-b — `benchmarks/beam/run.py` · `download_dataset`
✓ Runner LOCOMO-10 que baixa dataset do GitHub, fatia sessões em chunks e ingere via cliente Mem0 com checkpoint por chunk — `benchmarks/locomo/run.py` · `IngestionCheckpoint`
✓ Runner LongMemEval com modo de julgamento só de recuperação (judge do suficientemente das memórias via prompt JSON) — `benchmarks/longmemeval/run.py` · `get_retrieval_judge_prompt`
✓ Servidor Mem0 OSS em FastAPI com Qdrant, REST para adicionar/buscar/histórico de memórias — `docker/mem0/main.py` · `SearchRequest`
✓ Dashboard Next.js para gerenciar corridas de benchmark com polling e progresso — `src/app/page.tsx` · `RunsPage`
✓ Cliente compartilhado de LLM/juiz usado pelos três runners — `benchmarks/common/llm_client.py` · `LLMClient`
✓ Configuração do Mem0 via YAML com expansão de variáveis de ambiente — `docker/mem0/main.py` · `_expand_env_vars`

### memex-lab/memex — descartar

- Código: 1089 arquivos, 145 KB; linguagens: dart 488 arq., kt 13 arq., swift 13 arq., py 10 arq., h 4 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada — é um app Dart/Flutter de diário pessoal com agente embutido; sem RAG, embeddings ou índice vetorial reutilizável, e em linguagem incompatível com o stack Rust do zylos.
- Já no plano: não (a memória/RAG que poderia lembrar está coberta por F22 — 22.1 a 22.8 — e 34.20/35.8, com implementação própria em Rust)

✓ Aplicativo Flutter com rotas de UI móvel (memória, persona, calendário, chat), sem motor de embeddings ou RAG — `lib/routing/router.dart` · `createAppRouter`
✓ Coletor de eventos do agente que apenas registra atividades de LLM e ferramentas em serviço de UI — `lib/agent/agent_controller.util.dart` · `addAgentActivityCollector`
✓ Runtime JavaScript embutido (QuickJS/JavaScriptCore via flutter_js) para rodar skills em JS no app — `lib/agent/flutter_js_runtime.dart` · `FlutterJavaScriptRuntime`
✓ Hook que sobrescreve/substitui prompt de sistema e parâmetros de ferramentas a partir de arquivo .conf por agente — `lib/agent/agent_system_prompt_helper.dart` · `applyPromptConfig`
✓ Ferramenta que reserva fact_id para cartões de linha do tempo, específica do domínio de diário pessoal — `lib/agent/common_tools.dart` · `mintRecordFactIdTool`
✓ Inicialização de serviços de fundo móvel (Workmanager, ponte nativa, servidor local) — `lib/app_startup.dart` · `initializeStartupServices`
✓ Organização de conhecimento pessoal no método P.A.R.A. com prompts longos, não indexação vetorial — `lib/agent/prompts.dart` · `pkmSkillSystemPrompt`

### memgraph/memgraph — descartar

- Código: 6995 arquivos, 68 KB; linguagens: hpp 748 arq., cpp 493 arq., py 186 arq., sh 108 arq., rs 28 arq.; licença detectada: BUSL (modelo: BUSL (Business Source License, migra para Apache 2.0 após Change Date))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor de comunicação genérico que aceita conexões TCP com pool de workers, shutdown seguro em signal handler — `src/communication/server.hpp` · `Server`
✓ Servidor RPC com registro de callbacks por tipo de mensagem sobre transporte slk — `src/rpc/server.hpp` · `RpcCallback`
✓ Implementação própria de memory resources C++17 (MonotonicBufferResource thread-safe com blocos por thread) — `src/utils/memory.cpp` · `ThreadSafeMonotonicBufferResource`
✓ Modelo de grafo com acessores de vértices/arestas e projeção de subgrafos para queries — `src/query/graph.cpp` · `Graph::Expand`
✓ Banco C++ inclui apenas 28 arquivos Rust; nada de embeddings, índice vetorial ou memória de agente no resumo — `CMakeLists.txt` · `memgraph`
✓ Servidor HTTP assíncrono em boost::asio para handlers de requisição — `src/communication/http/server.hpp` · `Listener`
✗ ADR de busca textual com tantivy e índice vetorial usearch como dependências C++ de grafos — `ADRs/001_tantivy.md` · `ADRs`

### mermaid-js/mermaid — descartar

- Código: 4926 arquivos, 27 KB; linguagens: ts 642 arq., js 63 arq., mjs 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Parser de gramáticas de diagramas (packet, pie, architecture, gitGraph, radar, treemap, wardley etc.) gerado com Langium, exportando nós de AST e módulos de gramática — `packages/parser/src/language/index.ts` · `MermaidAstType`
✓ Ponto de entrada do pacote parser apenas reexporta AST e função de parse; nada de memória ou busca — `packages/parser/src/index.ts` · `RecursiveAstOmit`
✓ Pacote de layout tidy-tree bidirecional para diagramas em árvore (mindmap/org chart), posicionando nós e arestas em SVG — `packages/mermaid-layout-tidy-tree/src/index.ts` · `render`
✓ Catálogo de temas de diagramas via funções de variáveis de tema, sem relação com RAG — `packages/mermaid/src/themes/index.js` · `getThemeVariables`
✓ Servidor de desenvolvimento em Express com SSE para hot reload e um 'Dev Explorer' de diagramas; ferramenta de build, não produto de memória — `.esbuild/server.ts` · `createServer`
✓ Segundo dev server baseado em Vite em modo middleware servindo dist e demos; também infra de build — `.vite/server.ts` · `createServer`

### michaelzajer/job-application-toolkit — descartar

- Código: 8624 arquivos, 15 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Templates apenas formatam documentos .docx via biblioteca docx, com conteúdo todo placeholder — `skills/job-application/references/template-resume.js` · `Document`
✓ Geração de carta de apresentação usando Packer para escrever buffer em arquivo — `skills/job-application/references/template-cover.js` · `Packer.toBuffer`
✓ Funções auxiliares de formatação de parágrafos (heading, employer, competency), sem lógica de dados — `skills/job-application/references/template-resume.js` · `heading`
✗ Projeto é um plugin de Claude com skill em Markdown, não uma biblioteca ou serviço — `skills/job-application/SKILL.md` · `SKILL.md`
✗ Estrutura de skill com referências em Markdown (instruções, estratégia de palavras-chave, guia de setup) — `skills/job-application/references/keyword-strategy.md` · `keyword-strategy.md`
✗ Páginas HTML estáticas (index, privacy) e package.json, sem backend nem motor de busca — `index.html` · `index.html`

### microsoft/azure-sql-database-container — descartar

- Código: 140 arquivos, 8 KB; linguagens: sh 2 arq., mjs 1 arq.; licença detectada: LICENSE:   MICROSOFT SOFTWARE LICENSE TERMS (modelo: Microsoft Software License Terms (proprietária; não é licença de software livre))
- Serve ao zylos: Quase nada: a única ideia aproveitável é o padrão do verify.sh (provar por execução que o serviço subiu é o motor esperado, com teardown limpo), que reforça o detector de simulados do F13.5 e o 13.2; os skills em Markdown são conteúdo específico de Azure SQL, não mecanismo de memória/RAG.
- Já no plano: F13.5 (detector de simulados) e 13.2 já cobrem a ideia de verificação real por execução; o resto, não

✓ Script de build do site de documentação que roda Jekyll via bundle/ruby com um shim de compatibilidade Ruby — `scripts/build-site.mjs` · `rubyCompatibility`
✓ Flag --telemetry do build do site apenas muda JEKYLL_ENV para production, não há código de telemetria de agentes — `scripts/build-site.mjs` · `telemetryPreview`
✓ Verificador de segurança que reprova exemplos publicando a porta 1433 fora de 127.0.0.1 — `scripts/check-secure-container-examples.sh` · `unsafe_ports`
✓ Verificador que reprova arquivos que geram MSSQL_SA_PASSWORD mas embutem a senha de exemplo pública em strings de conexão — `scripts/check-secure-container-examples.sh` · `password_generating_files`
✓ Harness que escolhe porta livre a partir de 1433 com lsof antes de subir o contêiner — `skills/azuresql-db-container/scripts/verify.sh` · `HOST_PORT`
✓ Harness que prova a identidade do motor falando fechado: falha se a imagem for a do SQL Server e exige EngineEdition=5 e Edition='SQL Azure' via sqlcmd — `skills/azuresql-db-container/scripts/verify.sh` · `ENGINE_EDITION`
✓ Teardown do contêiner com docker rm -f via trap EXIT, com opção --keep — `skills/azuresql-db-container/scripts/verify.sh` · `cleanup`

### microsoft/deepspeed — descartar

- Código: 2085 arquivos, 442 KB; linguagens: py 806 arq., h 125 arq., cpp 71 arq., sh 6 arq., hpp 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de inferência que injeta kernels e paralelismo tensorial em modelos HuggingFace — `deepspeed/inference/engine.py` · `InferenceEngine`
✓ Engine central de treinamento com ZeRO, offload e checkpoints — `deepspeed/runtime/engine.py` · `DeepSpeedZeroOptimizer`
✓ Pipeline paralelismo com agendamento por estágios e comunicação p2p — `deepspeed/runtime/pipe/engine.py` · `PipelineEngine`
✓ Agendamento seletivo de atualização de otimizador (ZenFlow) — `deepspeed/runtime/zenflow/engine.py` · `zenflow_step`
✓ Otimizador CPU-Adam do Reflow com remapeamento de otimizadores do cliente — `deepspeed/runtime/reflow/engine.py` · `ReflowCPUAdam`
✓ Build de extensões C++/CUDA por operação no setup — `setup.py` · `op_enabled`
✗ Camada de abstração de acelerador (CUDA, CPU, XPU, NPU etc.) — `accelerator/abstract_accelerator.py` · `abstract_accelerator`

### microsoft/pyright — descartar

- Código: 7980 arquivos, 65 KB; linguagens: ts 286 arq., js 9 arq., py 3 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um type checker de Python em Node/TypeScript, sem relação com memória, RAG ou agentes; no máximo referência conceitual de cache e análise incremental já coberta pelas fases do plano.
- Já no plano: não

✓ Servidor de linguagem (LSP) que monta FileSystem, CacheManager e análise em segundo plano para checagem de tipos Python — `packages/pyright-internal/src/server.ts` · `PyrightServer`
✓ Implementa o Type Server Protocol respondendo consultas de tipo de documentos abertos — `packages/pyright-internal/src/typeServer/server.ts` · `TypeServer`
✓ Motor de análise com solver de restrições, avaliador de tipos e resolução de sobrecargas — `packages/pyright-internal/src/analyzer/constraintSolver.ts` · `constraintSolver`
✓ CLI de rastros de avaliação (capturar, consultar, visualizar artefatos NDJSON) para desenvolvedores — `packages/pyright-internal/src/trace/cli.ts` · `TraceReader`
✓ Utilidades genéricas de runtime (comparação, checagens de tipo, cópia de strings para evitar retenção de SlicedString) — `packages/pyright-internal/src/common/core.ts` · `cloneStr`
✓ Empacota o binário Node do servidor de tipos com rspack/webpack — `packages/pyright-typeserver/rspack.config.js` · `tsconfigResolveAliases`
✓ Configuração de testes com ts-jest, incluindo modo transpile-only acionado por variável de ambiente — `packages/pyright-internal/jest.config.js` · `useTranspileOnly`

### microsoft/sarif-tools — descartar

- Código: 70 arquivos, 76 KB; linguagens: py 26 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com subcomandos que carregam SARIF e geram saídas CSV, HTML, Word, Emacs, Codeclimate, além de diff e trend — `sarif/cmdline/main.py` · `_create_arg_parser`
✓ Carrega arquivos SARIF de arquivos ou diretórios (com glob recursivo) em um conjunto tipado — `sarif/loader.py` · `load_sarif_files`
✓ Modela runs SARIF, converte resultados em registros simples e aplica filtragem com estatísticas — `sarif/sarif_file.py` · `SarifRun`
✓ Relatório hierárquico agrupando problemas por severidade e por código+descrição — `sarif/issues_report.py` · `IssuesReport`
✓ Filtro geral declarativo em YAML com JSONPath, inclusão/exclusão e conversão de glob para regex — `sarif/filter/general_filter.py` · `GeneralFilter`
✓ Estatísticas de filtro serializadas em property bags do SARIF e restauradas de arquivos gravados — `sarif/filter/filter_stats.py` · `FilterStats`
✓ Gera gráfico de pizza de severidades com matplotlib — `sarif/charts.py` · `generate_severity_pie_chart`

### mintplex-labs/anything-llm — descartar

- Código: 1624 arquivos, 43 KB; linguagens: js 695 arq., jsx 489 arq., mjs 9 arq., sh 3 arq., cjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 22.1-22.8 (F22 memória/RAG), 23.x (F23 cockpit), 28.1-28.9 (F28 provedores e integrações), 27.x (MCP), 34.6 (operações de leitura em sites)

✓ Servidor Express com dezenas de endpoints REST, incluindo MCP, memória, Telegram e jobs agendados, tudo em JavaScript — `server/index.js` · `memoryEndpoints`
✓ Serviço 'collector' que processa arquivos (PDF, DOCX, EPUB, XLSX) e links para gerar documentos para embedding, com proteção de path traversal — `collector/processSingleFile/index.js` · `processSingleFile`
✓ Cada rota do collector valida integridade do payload via middleware antes de processar — `collector/index.js` · `verifyPayloadIntegrity`
✓ Processamento de texto cru com normalização de metadados (slug unicode, estimação de tokens) — `collector/processRawText/index.js` · `processRawText`
✓ Carregadores de fontes externas: Confluence, Obsidian, Paperless-ngx, GitHub/GitLab/Gitea, transcrição de YouTube e raspagem por profundidade de site — `collector/extensions/index.js` · `loadObsidianVault`
✓ Conversão de áudio para WAV via ffmpeg com checagem de que o caminho está dentro do hotdir — `collector/convertAudioToWav/index.js` · `convertAudioToWav`
✓ Script de tradução de locales via modelo local Ollama, preservando placeholders e tags — `extras/translator/index.mjs` · `Translator`
✓ Raspagem de links com opção de capturar como html/texto/json, sem salvar como documento, para uso em fluxos agentivos — `collector/processLink/index.js` · `getLinkText`

### mlobo2012/germany-smb-finance-accounting-plugin — descartar

- Código: 29 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo de plano de contas alemão (kontenrahmen) como dado estático, não como motor contábil — `config/kontenrahmen.json` · `kontenrahmen`
✓ Comandos como prompts em Markdown, sem automação executável — `commands/ust-voranmeldung.md` · `ust-voranmeldung`
✗ Repositório sem nenhum byte de código detectado entre 29 arquivos; nenhum trecho de código central disponível — `README.md` · `README`
✗ Estrutura de plugin para Claude com manifesto JSON de plugin, não um crate ou biblioteca Rust — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de conectores MCP declarada em JSON, sem implementação de servidor MCP — `.mcp.json` · `.mcp.json`
✗ Tabela de alíquotas de 2026 como dado estático, sem lógica de cálculo em código — `config/rates-2026.json` · `rates-2026`
✗ Skills definidas apenas como Markdown (SKILL.md), sem funções, structs ou testes — `skills/buchungssatz/SKILL.md` · `SKILL.md`
✗ Documentação de conectores apenas textual, sem integração implementada — `CONNECTORS.md` · `CONNECTORS.md`

### mlobo2012/germany-smb-legal-plugin — descartar

- Código: 24 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente; no máximo serviria como conteúdo de conhecimento jurídico alemão para RAG, o que não é objetivo do projeto e o plano já cobre ingestão de documentos (F22) e skills (37.12) de forma genérica.
- Já no plano: F22 (22.1–22.8), F37.12; nada específico de domínio jurídico

✓ Configuração de servidor MCP por referência externa, sem implementação — `.mcp.json` · `mcpServers`
✓ Comandos são prompts em Markdown para calcular taxas e prazos alemães — `commands/calculate-fees.md` · `calculate-fees`
✗ Árvore só contém arquivos .md e .json; nenhuma linguagem de código reportada (0 bytes) — `README.md` · `germany-smb-legal-plugin`
✗ Manifesto de plugin do Claude, não do zylos — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills são documentos de domínio jurídico (direito contratual alemão), sem lógica executável — `skills/contract-law/SKILL.md` · `SKILL.md`
✗ Documentação de conectores, não código — `CONNECTORS.md` · `CONNECTORS.md`

### mmmprod/claude-eta — descartar

- Código: 380 arquivos, 31 KB; linguagens: ts 56 arq., mjs 5 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: 
- Já no plano: não

✓ Classifica prompts de usuário por tipo de tarefa (bugfix, test, refactor etc.) com regexes multilíngues, para estatísticas de duração — `src/classify.ts` · `classifyPrompt`
✓ Decide injetar uma linha de ETA estimada no início da resposta do modelo, com portões de confiança, volatilidade e acurácia histórica — `src/auto-eta.ts` · `evaluateAutoEta`
✓ Busca baselines comunitários de duração de tarefas do Supabase, cacheia em arquivo local com TTL de 6 horas e converte em priors de estimativa — `src/baselines-cache.ts` · `baselinesToPriors`
✓ Anonimiza contribuições comuns com hashes SHA-256 de sal local, sem enviar PII — `src/anonymize.ts` · `projectHash`
✓ Roda ganchos em eventos do ciclo do agente (on-prompt, on-stop, on-tool-use, on-session-start/end) para coletar métricas de turnos — `hooks/hooks.json` · `on-prompt`
✓ Computa nove análises de insights sobre tarefas concluídas (correlação erro/duração, fadiga de sessão, tendências semanais) — `src/insights/index.ts` · `computeAllInsights`
✓ Compara uma tarefa contra baselines comunitários por hierarquia tipo+loc+modelo, com fallback para global — `src/baseline-match.ts` · `selectBestBaseline`

### mnemox-ai/tradememory-plugin — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém 12 arquivos sem nenhum byte de código reconhecido (linguagens: nenhuma) — `README.md` · `tradememory`
✓ Configuração de servidores MCP, não implementação de servidor — `.mcp.json` · `mcpServers`
✓ Prompt em Markdown para registrar trade, sem lógica — `commands/record-trade.md` · `record-trade`
✓ Prompt em Markdown para revisão diária, sem lógica — `commands/daily-review.md` · `daily-review`
✓ Skill em Markdown de motor de evolução, só documento — `skills/evolution-engine/SKILL.md` · `evolution-engine`
✓ Skill em Markdown de gerenciamento de risco, só documento — `skills/risk-management/SKILL.md` · `risk-management`
✓ Skill em Markdown de memória de trading, só documento — `skills/trading-memory/SKILL.md` · `trading-memory`
✗ Configuração de plugin do Claude sem lógica — `.claude-plugin/plugin.json` · `plugin`

### khanna/obsidianbrain — indisponível

repositório inexistente ou privado

### kronosderet/nexus — indisponível

repositório inexistente ou privado

### lab/simplemem — indisponível

repositório inexistente ou privado

### microsoft/onnxruntime — indisponível

repositório inexistente ou privado
