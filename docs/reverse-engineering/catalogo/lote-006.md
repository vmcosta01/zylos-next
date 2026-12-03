# Catálogo — lote 006

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 23 · descartar 23 · indisponível 4 · tempo do lote: 7 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [affaan-m/everything-claude-code](https://github.com/affaan-m/everything-claude-code) | garimpar | Coleção de configs, skills e scripts JS/TS para múltiplos harnesses de agente (Claude Code, Codex, Cursor, OpenCode, Pi) com código real, mas quase tudo não-Rust e voltado a harness externo; poucos mecanismos portáveis. |
| 2 | [asg017/sqlite-vec](https://github.com/asg017/sqlite-vec) | garimpar | Extensão SQLite vetorial real e madura (vec0, IVF, DiskANN, rescore, quantização int8/binária) que o plano já adota no F22, mas com mecanismos extras (quantização, oversample/rescore) que valem garimpo fino |
| 3 | [blackwell-systems/gcf](https://github.com/blackwell-systems/gcf) | garimpar | Código real e testado de avaliação de eficiência de tokens entre formatos de serialização (GCF vs JSON vs TOON) — não é infraestrutura de agentes, mas os harnesses de benchmark podem alimentar o item 25.2 (eficiência de tokens) do zylos. |
| 4 | [blak0p/git-courer](https://github.com/blak0p/git-courer) | garimpar | Servidor MCP de git em Go sólido (sessões, hooks, classificador de comandos, resolução de janela de contexto), mas quase tudo que interessa já está coberto pelo plano; sobra só mecanismo de instalação de hooks em clientes e resolução de contexto por modelo. |
| 5 | [cline/cline](https://github.com/cline/cline) | garimpar | CLI madura em TypeScript com ACP, hub web com aprovações via WebSocket, conectores de chat e mecanismos concretos, mas quase tudo já está coberto pelo plano em fases próprias (F27C, F15, F18, F20, F22). |
| 6 | [cloudflare/cloudflare-os](https://github.com/cloudflare/cloudflare-os) | garimpar | Código real e bem testado, mas é TypeScript/React (Workshop/Gatekeeper da Cloudflare), não Rust; só mecanismos pontuais são reaproveitáveis e o plano já cobre a maioria. |
| 7 | [docling-project/docling](https://github.com/docling-project/docling) | garimpar | Parser de documentos em Python real e robusto, útil como serviço externo de ingestão para o RAG do zylos, mas fora de escopo como código Rust direto. |
| 8 | [evokoa/pgcontext](https://github.com/evokoa/pgcontext) | garimpar | Código Rust real e bem testado de RAG vetorial, mas amarrado a PostgreSQL/pgrx, enquanto o zylos já planeja RAG local em SQLite (F22); só partes puras valem garimpo. |
| 9 | [feiskyer/claude-code-settings](https://github.com/feiskyer/claude-code-settings) | garimpar | Coleção de configurações e skills do Claude Code, sem código Rust, mas com um pipeline real de avaliação de skills e um servidor local autenticado que valem uma garimpada pontual |
| 10 | [fission-ai/openspec](https://github.com/fission-ai/openspec) | garimpar | CLI TypeScript maduro de desenvolvimento dirigido por especificações com contrato de agente JSON, grafo de dependência de artefatos e geração de comandos/instruções para dezenas de ferramentas de IA — útil como referência, não como código Rust reaproveitável direto |
| 11 | [gaurav-gosain/tuios](https://github.com/gaurav-gosain/tuios) | garimpar | Terminal/GUI em Go para agentes de código com cliente/servidor ACP reutilizável como referência de protocolo, mas é Go, categoria errada e o plano já cobre ACP, desktop e daemon |
| 12 | [glitterkill/sdl-mcp](https://github.com/glitterkill/sdl-mcp) | garimpar | Código real e denso (servidor MCP em TypeScript com núcleo Rust de indexação de grafo via tree-sitter/SCIP) com mecanismos úteis, mas licença 'FREE PERSONAL USE LICENSE' impede reaproveitar código diretamente — só servir como referência de design, e a maior parte já está coberta pelo plano. |
| 13 | [golf-mcp/golf-scanner](https://github.com/golf-mcp/golf-scanner) | garimpar | Código Go real e testado de auditoria de segurança de servidores MCP (descoberta em IDEs, ~20 checks, pontuação com hard caps) cuja lógica serve de referência para a integridade de MCP do zylos, embora o plano já cubra parte (32.9, 35.11). |
| 14 | [jlowin/fastmcp](https://github.com/jlowin/fastmcp) | garimpar | Código real e maduro de servidor/cliente MCP em Python; o plano já cobre MCP completo (F27A, 37.16), mas mecanismos como pipeline de transforms de ferramentas, proxy MCP e armazenamento de token OAuth são reaproveitáveis como referência de desenho. |
| 15 | [jo-inc/camofox-browser](https://github.com/jo-inc/camofox-browser) | garimpar | Serviço real e bem testado de navegador headless anti-detecção com snapshots ARIA anotados por refs [eN], MCP server, plugins e page lease — mecanismos concretos que o plano cobre só em parte (item 34.24 e 32.14). |
| 16 | [jqlang/jq](https://github.com/jqlang/jq) | garimpar | Código real e maduro de um compilador/interpretador de DSL para transformação de JSON, mas mecanismo completo (parser, bytecode, VM) é peso demais; só valeria como ferramenta opcional de consulta JSON, coisa que o plano não cobre. |
| 17 | [kittenml/kittentts](https://github.com/kittenml/kittentts) | garimpar | Pacote Python de TTS/ASR real e testado, com servidor FastAPI compatível com a API OpenAI de áudio; não é Rust e o plano do zylos não cobre voz, mas pode servir como provedor local de fala. |
| 18 | [lvcidpsyche/auto-browser](https://github.com/lvcidpsyche/auto-browser) | garimpar | Código Python real e robusto de automação de navegador com MCP, sandbox verificável e aprovações; mecanismos pontuais valem ideias para itens do plano (32.14, 35.1, 35.9), mas nada é portável direto para Rust. |
| 19 | [n8n-io/n8n](https://github.com/n8n-io/n8n) | garimpar | Código TypeScript real e denso de runtime de agentes (guardrails, memória episódica, subagentes, skills, MCP), mas quase tudo já tem item correspondente no plano; serve mais como referência de design do que código reaproveitável. |
| 20 | [security-phoenix-demo/security-skills-claude-code](https://github.com/security-phoenix-demo/security-skills-claude-code) | garimpar | Código real de hooks de segurança pré/pós-ferramenta para agente de código (quickscan de padrões por linguagem e guarda de instalação de pacotes com decisão allow/deny/ask), mecanismo concreto e reaproveitável que complementa as fases F14/F15/F35 do zylos; o resto (skills em Markdown, CTI, NotebookLM) é conteúdo, não mecanismo. |
| 21 | [sverweij/dependency-cruiser](https://github.com/sverweij/dependency-cruiser) | garimpar | Ferramenta madura de análise de grafo de dependências com motor de regras (forbidden/allowed/required) e cache incremental — útil como instrumento de qualidade do próprio zylos, mas é JS/TS, não reaproveitável como biblioteca Rust. |
| 22 | [unclecode/crawl4ai](https://github.com/unclecode/crawl4ai) | garimpar | Código Python real e denso de crawler assíncrono com estratégias de extração, filtragem BM25/pruning, egress com anti-SSRF e crawling adaptativo; o zylos não tem crawler próprio e o plano cobre ingestão de RAG e leitura de sites só superficialmente. |
| 23 | [yusufkaraaslan/skill_seekers](https://github.com/yusufkaraaslan/skill_seekers) | garimpar | Pipeline Python real e maduro que gera skills (SKILL.md) a partir de docs/GitHub/PDFs/código, com MCP server, HUD web e empacotamento — mecanismo reaproveitável como ideia/método, mas em Python e fora do escopo Rust do plano. |
| 24 | [agricidaniel/claude-canvas](https://github.com/agricidaniel/claude-canvas) | descartar | Scripts Python de layout/validação para arquivos .canvas do Obsidian — sem relação com agentes, gateway, sandbox ou qualquer subsistema do zylos |
| 25 | [cytoscape/cytoscape.js](https://github.com/cytoscape/cytoscape.js) | descartar | Biblioteca de visualização de grafos em JavaScript (núcleo, seletores, estilos, layouts), sem qualquer mecanismo aplicável a agentes de IA em Rust. |
| 26 | [davila7/claude-code-templates](https://github.com/davila7/claude-code-templates) | descartar | É um catálogo de componentes markdown (agents/skills/comandos) com um CLI instalador Rust/Node e workers Cloudflare de telemetria; não há mecanismo de agente, gateway, sandbox ou memória reaproveitável pelo plano. |
| 27 | [debpalash/omnivoice-studio](https://github.com/debpalash/omnivoice-studio) | descartar | Projeto de voz/áudio (TTS/ASR/dublagem) em Python/TypeScript/Electron, fora do escopo de agentes de IA do zylos; só a ponte MCP stdio↔HTTP tangencia o plano, que já cobre MCP completo. |
| 28 | [denizsafak/abogen](https://github.com/denizsafak/abogen) | descartar | TTS/audiolivro em Python (PyQt/Flask/Kokoro), domínio fora do escopo de agentes de IA do zylos e sem mecanismo reaproveitável que o plano não cubra |
| 29 | [dutradotdev/mcp-portal-transparencia](https://github.com/dutradotdev/mcp-portal-transparencia) | descartar | Servidor MCP em TypeScript específico do Portal da Transparência; o mecanismo geral (gerar ferramentas a partir de OpenAPI) já está coberto pelo item 28.8 do plano, que o faria em Rust nativo. |
| 30 | [dweve-ai/hedl](https://github.com/dweve-ai/hedl) | descartar | Código real e bem testado, mas é um ecossistema para um formato de dados próprio (HEDL) para economia de tokens; o plano já cobre eficiência de tokens e um formato novo agregaria dependência sem mecanismo que o plano não cubra. |
| 31 | [haris-musa/excel-mcp-server](https://github.com/haris-musa/excel-mcp-server) | descartar | Código Python real e robusto, mas é um servidor MCP autônomo de planilhas sem mecanismo reaproveitável em Rust que o plano não cubra — o zylos apenas o consumiria como servidor MCP externo. |
| 32 | [hoppscotch/hoppscotch](https://github.com/hoppscotch/hoppscotch) | descartar | Hoppscotch é um cliente de API (Postman-like) em TS/Vue; mesmo o agente Tauri novo é só shell de registro OTP com interceção HTTPS, nada aproveitável para gateway/agentes de IA do zylos. |
| 33 | [jamiepine/voicebox](https://github.com/jamiepine/voicebox) | descartar | Produto de TTS/voz (Python+React+Tauri), sem mecanismo de agente de IA reaproveitável ao Rust do zylos; a única sobreposição (servidor MCP FastMCP embutido) já é coberta pelo F27A. |
| 34 | [k2-fsa/omnivoice](https://github.com/k2-fsa/omnivoice) | descartar | TTS/clonagem de voz em Python, fora do escopo do zylos; nada do código dialoga com gateway, agentes, sandbox, MCP, ACP, code mode ou coordenação. |
| 35 | [llcoolblaze/claude-boris](https://github.com/llcoolblaze/claude-boris) | descartar | É um pacote de prompts/configs para Claude Code (arquivos .md e um script instalador), sem código executável além do shell de instalação; não há mecanismo implementado que o plano do zylos não cubra. |
| 36 | [m1k1o/neko](https://github.com/m1k1o/neko) | descartar | Código real e bem feito, mas é um navegador/desktop remoto compartilhado via WebRTC em Go e React, sem qualquer mecanismo aplicável a agentes de IA em Rust. |
| 37 | [mcp-fortress/mcp-fortress](https://github.com/mcp-fortress/mcp-fortress) | descartar | Sem nenhum código real: é só documentação/marketing de um plugin de segurança MCP, com 0 bytes de código em 17 arquivos. |
| 38 | [microsoft/omniparser](https://github.com/microsoft/omniparser) | descartar | Parser de tela GUI em Python/PyTorch (YOLO+OCR+caption) com agente de computer-use em VM Windows; não é Rust, não se encaixa em nenhuma fase do plano do zylos. |
| 39 | [microsoft/playwright-mcp](https://github.com/microsoft/playwright-mcp) | descartar | O repositório virou um casco de empacotamento: a implementação real do servidor MCP vive no playwright-core externo, e aqui restam só CLI de 1 KB, geração de README, scripts de Docker e testes e2e — nada reaproveitável como código. |
| 40 | [microsoft/vibevoice](https://github.com/microsoft/vibevoice) | descartar | TTS/ASR em Python/PyTorch pesado para GPU; mecanismo de áudio não tem ganchos concretos e reaproveitáveis no plano do zylos, que não cobre voz como categoria de fase. |
| 41 | [modaic-ai/gepa-viz](https://github.com/modaic-ai/gepa-viz) | descartar | É um dashboard Python/React para visualizar corridas de otimização de prompts (GEPA: candidatos, grafo de reflexão, frente de Pareto), domínio sem relação com o pipeline Rust do zylos; o único mecanismo (fan-out de snapshots JSON via SSE) é trivial e já coberto pelo rastro do cockpit. |
| 42 | [nazdridoy/kokoro-tts](https://github.com/nazdridoy/kokoro-tts) | descartar | TTS/audiolivro em Python via kokoro-onnx, sem mecanismo reaproveitável para os agentes Rust do zylos e sem cobertura no plano |
| 43 | [nexu-io/html-anything](https://github.com/nexu-io/html-anything) | descartar | Produto TypeScript/JavaScript de editor de vídeo agêntico com Electron, sem mecanismo novo que o plano do zylos não cubra; nada em Rust e os mecanismos locais (gate de confirmação, fila serial, verificação de assinatura, loopback) já têm equivalentes nas fases F15, F17, 32.9 e 35.4. |
| 44 | [opendcai/dataflow](https://github.com/opendcai/dataflow) | descartar | É um framework Python de pipelines de limpeza/geração de dados para fine-tuning (LLaMA-Factory/vLLM), sem mecanismo reaproveitável para o zylos (Rust, agentes de IA) e não coberto por lacuna do plano. |
| 45 | [petergyang/no-ai-slop](https://github.com/petergyang/no-ai-slop) | descartar | Não há código funcional além de um script Python de empacotamento; é um plugin/skill de prompt (docs e YAML) para Codex, sem mecanismo reaproveitável em Rust para o zylos. |
| 46 | [petermost/sourcetrail](https://github.com/petermost/sourcetrail) | descartar | Visualizador de código C++/Qt (indexador + grafo de símbolos) sem mecanismo aplicável ao zylos, com licença GPL incompatível. |
| 47 | [ai/skyvern](https://github.com/ai/skyvern) | indisponível | repositório inexistente ou privado |
| 48 | [iamzhihuix/skills-manage](https://github.com/iamzhihuix/skills-manage) | indisponível | repositório inexistente ou privado |
| 49 | [phoenix-demo/security-skills-claude-code](https://github.com/phoenix-demo/security-skills-claude-code) | indisponível | repositório inexistente ou privado |
| 50 | [project/docling](https://github.com/project/docling) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### affaan-m/everything-claude-code — garimpar

- Código: 4951 arquivos, 528 KB; linguagens: js 554 arq., py 122 arq., sh 33 arq., cjs 33 arq., ts 18 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O ecc2/src/comms (mensagens estruturadas entre agentes com prioridade e conflito de arquivo) pode informar itens de coordenador/subagentes (F31, 37.13, 37.15) e o sanitizador de terminal e o design do 'doctor' de memória servem ao CLI e à memória (F22, 34.20). O portão de aprovação (gateguard) com avaliação A/B por grader é um modelo para validar 32.2 e 37.3. O grosso (skills markdown, hooks de outros harnesses, configs por editor) não é código reaproveitável.
- Já no plano: Parcialmente: 37.3 (ganchos do laço), 37.13/37.15 (subagentes e fluxos), 32.2 (revisor de aprovações), 34.20 (memória em camadas); o CLI 'doctor' aproxima-se de 17.8/zylos-cli doutor

✓ CLI de memória local com escopos project/team/user, tipos (decision, handoff, lesson), busca, links entre memórias e comando doctor que valida IDs duplicados e links quebrados — `scripts/memory.js` · `searchMemories`
✓ Higienização de texto para terminal que remove sequências de escape ANSI/CSI/OSC e caracteres de controle bidi antes de imprimir — `scripts/memory.js` · `sanitizeTerminalText`
✓ Biblioteca de mensagens entre agentes em Rust com tipos TaskHandoff, Query, Response, Completed e Conflict, prioridades e detecção de conflito de edição de arquivo — `ecc2/src/comms/mod.rs` · `MessageType`
✓ Função para envio de atribuição nativa com proveniência distinta de handoff de usuário, rejeitando mensagens que não sejam TaskHandoff — `ecc2/src/comms/mod.rs` · `send_native_assignment`
✓ Adaptador de agente Pi que roda hooks do ECC via execFile sem shell, com timeout de 30s, isolamento de falha de hook e injeção de additionalContext no prompt de sistema — `.pi/extensions/index.ts` · `runEccHook`
✓ Framework de avaliação A/B de um portão de aprovação (gate): braços de comparação, cenários com grader oculto, recall de evidência e transcripts por tentativa — `docker/gateguard-effectiveness/lib.js` · `runTrial`
✓ Runner de ferramentas OpenCode exportando run-tests, security-audit, dependency-analyzer e outras ferramentas carregadas como fontes TS — `.opencode/tools/index.ts` · `securityAudit`
✓ Conjunto de hooks de ciclo de vida (pré/pós edição de arquivo, shell, MCP, subagente, compactação) para outro harness de agente — `.cursor/hooks.json` · `before-shell-execution.js`

### asg017/sqlite-vec — garimpar

- Código: 325 arquivos, 487 KB; linguagens: py 19 arq., rs 5 arq., c 5 arq., ts 3 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: MIT e Apache-2.0 (LICENSE-MIT e LICENSE-APACHE na raiz; escolha dupla))
- Serve ao zylos: É o motor vetorial citado no item 22.2 do plano: índice vetorial local do F22 (memória semântica e RAG). Do código vale garimpar a quantização int8/binária e o padrão rescore (varredura quantizada + recálculo float) para reduzir RAM do índice do F22/34.20, além do conjunto de testes/fuzz como referência de robustez.
- Já no plano: 22.2 (sqlite-vec como índice do zylos-rag) e parcialmente 22.3 (busca híbrida); quantização/rescore não estão cobertos

✓ Implementa vtab vec0 com distâncias L2/L1/cosino sobre float32, int8 e bit, com caminhos SIMD NEON e AVX — `sqlite-vec.c` · `distance_l2_sqr_float`
✓ Índice IVF opcional com quantização int8 e binária (sign-bit) dos vetores armazenados em células blob de tamanho fixo — `sqlite-vec-ivf.c` · `ivf_quantize_int8`
✓ Índice de rescore: varredura grossa sobre chunks quantizados e recálculo em float via sqlite3_blob_open por rowid — `sqlite-vec-rescore.c` · `rescore_knn`
✓ Índice DiskANN experimental em C puro com grafo de vizinhos, medoid persistido em shadow table e quantizadores binary/int8 — `sqlite-vec-diskann.c` · `diskann_quantize_vector`
✓ k-means próprio (k-means++ com xorshift32, Lloyd, tratamento de cluster vazio) sem dependência externa, para treinar centroids do IVF — `sqlite-vec-ivf-kmeans.c` · `ivf_kmeans`
✓ Binding Rust que carrega a extensão via sqlite3_auto_extension e testa vec_version() com rusqlite — `bindings/rust/src/lib.rs` · `sqlite3_vec_init`
✗ Suite de fuzzing extensiva em C para vec0, IVF, rescore e DiskANN, com corpus de entradas malformadas (dim mismatch, blobs inválidos) — `tests/fuzz/vec-mismatch.c` · `fuzz_vec_mismatch`

### blackwell-systems/gcf — garimpar

- Código: 9223 arquivos, 71 KB; linguagens: mjs 34 arq., py 22 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os harnesses de avaliação (braços de comparação, stubs de auto-teste, RNG semeado, rastros de auditoria por resposta) servem de modelo para o benchmark de eficiência de tokens do item 25.2 e para os benchmarks de code mode (30.10) do zylos. O formato GCF em si não é infraestrutura de agentes e não cobre nada das fases de gateway/sandbox/MCP.
- Já no plano: 25.2 (eficiência de tokens); parcialmente 30.10 (benchmark de code mode)

✓ Runner de avaliação que envolve grafos em quatro braços (none/totals/positional/labeled), faz perguntas de contagem e pontua respostas de modelos contra gabarito programático, com backends codex/claude/openrouter/openai — `eval/graph-trailer-counts/scripts/run.mjs` · `runArm`
✓ Runner tem auto-teste com stubs determinísticos (perfect/aidReader/wrong) que provam que as perguntas dependem do trailer, sem chamar API — `eval/graph-trailer-counts/scripts/run.mjs` · `aidReader`
✓ Varredura exaustiva do vocabulário de 43 tokenizadores para medir a superfície adversarial de delimitadores fundidos com texto alfabético — `eval/adversarial-vocab-dump.py` · `aggregate`
✓ Mede atenção por camada/cabeça comparando GCF vs JSON (entropia, share de atenção a tokens de gramática vs payload) com modelo local no CPU — `eval/attention-analysis.py` · `analyze_attention`
✓ Calcula taxa de fusão de 16 caracteres barreira através de 43 tokenizadores e cruza com transferência entre formatos — `eval/barrier-merge-rates.py` · `make_patterns`
✓ Benchmark de achatamento por caminho-de-ponto comparando JSON vs TOON vs GCF contra 10 formas reais de resposta de API (GitHub PRs, Stripe, K8s, Jira etc.) com RNG semeado para reprodutibilidade — `eval/cross-api-flat-benchmark.mjs` · `genK8sPods`
✓ Valida as economias de codificação delta publicadas na suite completa de 43 tokenizadores, reusando a lógica canônica do harness principal — `eval/delta-cross-tokenizer.py` · `compute_delta`
✗ Ranking de todos os 94 caracteres ASCII imprimíveis por taxa de fusão com conteúdo, para escolher delimitadores seguros em formatos estruturados — `eval/ascii-adversarial-surface.py` · `check_merge`

### blak0p/git-courer — garimpar

- Código: 413 arquivos, 49 KB; linguagens: go 171 arq., py 3 arq., h 2 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O instalador de hooks (mescla idempotente em settings.json do Claude Code/Codex/Antigravity com backup e status) é o mecanismo mais reaproveitável para os itens de hooks do F37 e para o 27.14 (diagnóstico). A cascata de resolução de janela de contexto por modelo (Ollama /api/show → config → default) complementa o 28.3 de capacidades de modelo. O resto (servidor MCP de git, commits assistidos por LLM) o plano já cobre com as próprias ferramentas.
- Já no plano: 37.3, 37.14, 27.14, 28.3, 34.1 (classificador de risco de comando); servidor MCP e transporte stdio já em 27.1/27.2/37.16

✓ Servidor MCP stdio com captura de clientInfo/capacidades (sampling, elicitation) no handshake initialize e sessão ativa por atomic.Value que redireciona git para o worktree da sessão — `internal/delivery/mcp/server.go` · `SetClientInfo`
✓ Hook `hook-check` classifica um comando de shell e emite JSON no stdout, pensado para ser instalado como PreToolUse em Claude Code/Codex/Antigravity — `cmd/main.go` · `runHookCheck`
✓ Instalador mescla hooks idempotentemente no settings.json do Claude Code preservando hooks de terceiros, com backup .bak e status installed/partial/not_installed — `internal/installer/hooks.go` · `mergeClaudeHooks`
✓ Resolução em cascata da janela de contexto do modelo: /api/show do Ollama, depois config, depois default 8192, injetada como num_ctx no adaptador LLM — `internal/installer/context_resolver.go` · `ResolveContextWindow`
✓ Injeção de regras de ouro como additionalContext nos eventos SessionStart/SubagentStart/PreInvocation de agentes externos — `internal/installer/hooks.go` · `GoldenRulesAdditionalContext`
✓ Config global única (XDG/APPDATA) com validação de campos obrigatórios e aviso de campos YAML desconhecidos para migração — `internal/config/config.go` · `GlobalConfigPath`
✓ Config por projeto comittável em .git/git-courer/config.json com load-merge-write que preserva campos desconhecidos (path_types, test_command, signing_key) — `internal/config/project.go` · `SaveProjectConfig`
✓ Comando doctor que emite diagnóstico dos clientes MCP em JSON, incluindo verificação do status dos hooks instalados — `cmd/main.go` · `runDoctor`

### cline/cline — garimpar

- Código: 4529 arquivos, 84 KB; linguagens: ts 1545 arq., tsx 455 arq., mjs 28 arq., js 9 arq., sh 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Mecanismos de referência úteis: autorização browser→desktop do hub (para o cockpit/aprovações do F15/F18), fila de turnos por thread de canal (F15.8/F20) e specs gRPC gravadas com campos não determinísticos (F34.2/F26). O modo ACP serve de comparação para o 27.15/27.16, mas o plano já cobre ACP completo.
- Já no plano: 27.15-27.28 (ACP), 15.8 (canais/aprovação), 18.5 (gateway serve cockpit), 20.1 (daemon), 34.2 (fixtures gravadas), F26.4

✓ CLI roda como agente ACP sobre stdio usando AgentSideConnection e ndJsonStream do SDK de ACP — `apps/cli/src/acp/index.ts` · `AcpModeOptions`
✓ Hub dashboard em Bun serve WebSocket com frames de aprovação de ferramenta e comandos de desktop do navegador — `apps/cline-hub/src/server.ts` · `handleToolApprovalResponse`
✓ Hub expõe rotas públicas e autoriza requisições browser→desktop com segredo de sala, recusando não autorizadas com 403 — `apps/cline-hub/src/server.ts` · `isAuthorizedBrowserToDesktopRequest`
✓ Entrada da CLI detecta papel de daemon (hub daemon) e de conector supervisionado por sentinelas antes de importar o entrypoint do hub — `apps/cli/src/index.ts` · `claimHubDaemonProcess`
✓ Gravação/playback de HTTP (VCR) inicializado antes de qualquer requisição para testes determinísticos — `apps/cli/src/index.ts` · `initVcr`
✓ Verificação de cobertura por PR com extração, comparação e comentário automatizado no GitHub — `.github/scripts/coverage_check/__main__.py` · `process_coverage_workflow`
✓ Plataforma de testes comparando respostas gRPC contra especificações JSON gravadas, com detecção de regressão e modo --fix — `apps/vscode/testing-platform/index.ts` · `compareResponse`
✗ CLI possui fila de turnos por thread de chat com testes dedicados para conectores — `apps/cli/src/connectors/thread-turn-queue.test.ts` · `thread-turn-queue`

### cloudflare/cloudflare-os — garimpar

- Código: 4059 arquivos, 135 KB; linguagens: ts 1398 arq., tsx 784 arq., js 24 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Como inspiração apenas: a CLI gerada de esquema com cadeias de capacidades pipelined e respostas a callbacks (dialoga com 34.21/30.x), e a normalização limitada de relatórios de erro de superfícies não confiáveis (dialoga com 32.1/F26). Não há código Rust nem mecanismo novo que o plano não cubra.
- Já no plano: não (parcialmente coberto por 34.21, 30.x, 32.1, F26.2/F26.3)

✓ CLI `cf-os api` caminha pelo argv sobre uma tabela de comandos gerada do esquema da API, emitindo cadeias de capacidades pipelined numa sessão Cap'n Web (RpcPromise de 'capnweb'), com --dry-run, --timeout e --answer para callbacks — `packages/api-cli/src/run.ts` · `Hop`
✓ O binário só expõe o comando `api` e recusa os demais (init, check, deploy, update) com mensagem apontando para outro repositório; cli() resolve em códigos de saída 0/1/2/130 — `packages/api-cli/src/main.ts` · `cli`
✓ Pacote de relatório de erros normaliza relatórios não confiáveis do frontend num objeto limitado e com allowlist, reduzindo pageLocation a origem+path para não vazar credenciais de URL — `packages/error-reporting/src/index.ts` · `normalizeFrontendErrorReport`
✓ Blueprints empacotados: build extrae arquivos de arquivos portáteis, valida caminhos e gera módulo bundle a partir de manifest com apresentação e provenance versionadas — `packages/bundled-blueprints/src/index.ts` · `generateBundledBlueprintsModule`
✓ UI de configurador roda em iframe sandboxado com contrato de módulo (initial, isReady, resourceUrl, render) e pré-preenchimento a partir de URLPattern do recurso que o agente pediu para conectar — `packages/configurator-ui/src/index.ts` · `ConfiguratorUISpec`
✓ Iframes de apps falam com o host por RPC Cap'n Web sobre MessageChannel com handshake postMessage de origem opaca e RpcTarget recebendo pushes de tema e path — `packages/gatekeeper-context/app/main.tsx` · `newMessagePortRpcSession`
✓ Worker da Context Library é usado só via RPC/Durable Objects (sem HTTP), expondo ContextCollectionDurableObject, UserLibraryDurableObject e gatekeepers de coleções por conta/domínio — `packages/gatekeeper-context/src/index.ts` · `ContextCollectionDurableObject`

### docling-project/docling — garimpar

- Código: 2045 arquivos, 190 KB; linguagens: py 364 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Não como dependência (é Python, o zylos é Rust), mas como serviço externo (docling-serve) para ingestão de PDF/DOCX/XLSX no F22, referência de design para o fatiamento por estrutura (22.4) e para os limites de zip no parser de arquivos. O chunking híbrido e o registry de backends são modelos diretos para o índice e fatiamento do zylos-rag.
- Já no plano: 22.2/22.3/22.4 (fatiamento e índice), 34.7 (RAG multimodal), F22 e F28B (integrações/ferramentas HTTP) cobrem parcialmente; a ingestão via docling-serve como provedor de parsing não está no índice

✓ CLI em Typer converte dezenas de formatos (DOCX, XLSX, PPTX, EPUB, LaTeX, XBRL, e-mail, iWork) com controle de falha por conversão (FailOn.NEVER/FAILURE/PARTIAL) — `docling/cli/main.py` · `FailOn`
✓ Conversor central com registry de FormatOption por formato, cache de pipeline por hash de opções com lock de thread — `docling/document_converter.py` · `DocumentConverter`
✓ Extrator independente reutilizando o builder de entrada, com templates de extração via pipeline VLM — `docling/document_extractor.py` · `DocumentExtractor`
✓ Backends pluggable por formato atrás de uma interface abstrata única — `docling/backend/abstract_backend.py` · `AbstractDocumentBackend`
✓ Chunking híbrido e hierárquico embutido, relevante para fatiamento do RAG — `docling/cli/main.py` · `ChunkerType`
✓ Erros tipados incluindo SecurityError e OCR com idioma não suportado sem substituição silenciosa — `docling/exceptions.py` · `OcrLanguageNotSupportedError`
✓ Limites de segurança para arquivos zip (tamanho expandido, número de membros) aplicados na entrada — `docling/datamodel/settings.py` · `DocumentLimits`
✓ Serviço docling-serve empacotado como Actor Apify que sobe a API e converte via HTTP /v1alpha/convert/source — `.actor/actor.sh` · `upload_to_kvs`

### evokoa/pgcontext — garimpar

- Código: 818 arquivos, 118 KB; linguagens: rs 376 arq., sh 55 arq., py 16 arq., rb 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O crate context-hybrid (RRF ponderado) e o fatiamento por tokens com checkpoint de context-build podem substituir/reinforçar os itens 22.3 e 22.4 do F22 sem depender de PostgreSQL. O núcleo puro de quantização (context-codec) serviria se o índice sqlite-vec do 22.2 precisar de compressão para memória/RAM. O restante (extensão pgrx, access methods, build workers) não serve: o zylos é local/embedded em SQLite, não servidor Postgres.
- Já no plano: 22.2, 22.3, 22.4 (F22) já cobrem índice vetorial, busca híbrida RRF e fatiamento; parte do garimpo reforçaria itens existentes, não abre fase nova

✓ Implementa fusão híbrida por RRF ponderada sobre candidatos de braços densos/esparso/textual, determinística por empate de point_id — `crates/context-hybrid/src/lib.rs` · `weighted_reciprocal_rank_fusion`
✓ HNSW puro em Rust com busca por cursor, máscara de candidatos e orçamento de comparações — `crates/context-index/src/lib.rs` · `HnswGraph`
✓ Índice IVF puro com janela de prova e scorer plugável — `crates/context-index/src/lib.rs` · `search_ivf_with_scorer`
✓ Quantização de vetores (binária, escalar e por produto) com rerank pelos vetores originais — `crates/context-codec/src/lib.rs` · `ProductQuantizer`
✓ Fatiamento de documentos por tokens com identidade e checkpoint, com limites de tamanho — `crates/context-build/src/lib.rs` · `chunk_document_tokens_with_identity_and_checkpoint`
✓ Parser tipado de filtros estilo Qdrant (must/should/must_not) que nunca aceita SQL cru — `crates/context-filter/src/lib.rs` · `FieldRegistry`
✓ Máquina de estados de jobs de build retomáveis com lease de relógio lógico e checkpoints — `crates/context-build/src/lib.rs` · `BuildJobStatus`
✓ Extensão PostgreSQL via pgrx com access methods HNSW e IVFFlat próprios e guardas de ACL/schema — `crates/context-pg/src/lib.rs` · `hnsw_am`

### feiskyer/claude-code-settings — garimpar

- Código: 96 arquivos, 58 KB; linguagens: py 17 arq., sh 6 arq., js 1 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: 
- Já no plano: 37.12, 34.8, 37.22, 25.3 parcialmente

✓ Servidor HTTP/WebSocket em Node com implementação manual do protocolo RFC 6455, autenticação por chave de sessão em tempo constante, cookie e cabeçalhos de segurança (CSP, X-Frame-Options) — `skills/brainstorming/scripts/server.cjs` · `isAuthorized`
✓ Script de inicialização do servidor companion que resolve PID do dono, porta persistente em arquivo e detecção de shell tipo Windows (MSYS/MINGW) — `skills/brainstorming/scripts/start-server.sh` · `is_windows_like_shell`
✓ Parada segura do servidor que se recusa a matar PID sem provar que é a instância correta (checa id de instância na cmdline antes de sinalizar) — `skills/brainstorming/scripts/stop-server.sh` · `is_brainstorm_server`
✓ Pipeline de avaliação de skills: execução de evals, agregação de benchmark e geração de relatórios, com suporte a múltiplas plataformas (claude_code, codex) — `skills/skill-creator/scripts/run_eval.py` · `run_eval`
✓ Empacotamento e validação rápida de skills (validação de estrutura antes de distribuir) — `skills/skill-creator/scripts/package_skill.py` · `package_skill`
✓ Cliente de geração/edição de imagens via OpenAI Images API com subcomandos generate/edit e salvamento base64 ou URL — `skills/gpt-image-skill/gpt_image.py` · `edit_image`
✓ Statusline que lê JSON do CLI (tokens de contexto, custo, duração) numa única passada de jq e desenha barra de progresso de contexto — `status-line.sh` · `build_progress_bar`

### fission-ai/openspec — garimpar

- Código: 1436 arquivos, 55 KB; linguagens: ts 244 arq., mjs 13 arq., tsx 8 arq., sh 5 arq., js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia do 'contrato de agente' (stdout JSON imutável mesmo em erro) serve de referência para a CLI e o gateway do zylos; o ArtifactGraph com ordem de construção determinística é um bom modelo para o coordenador de projetos (F31) e para skills com dependências (37.12/37.13); a geração de instruções/comandos por ferramenta (AGENTS.md e variantes) reforça o item 37.2. Nada é Rust, então é garimpo de design, não de código.
- Já no plano: 37.2 (instruções de projeto em arquivo), 37.13 e 37.12 (skills e subagentes declarados), 31 (coordenador) cobrem o espaço; os mecanismos específicos (contrato JSON, grafo de artefatos) não estão no plano

✓ Contrato de agente: em modo --json toda falha imprime exatamente um documento JSON no stdout com o formato nulo do comando mais um array de status, mantendo o stdout parseável para agentes — `src/cli/index.ts` · `failWithError`
✓ Detecta que o comando pediu saída JSON por três caminhos (opção na folha, no grupo pai via optsWithGlobals, ou argumento residual) para não poluir o stdout com avisos — `src/cli/index.ts` · `isJsonRun`
✓ Telemetria opt-out com precedência documentada (OPENSPEC_TELEMETRY, DO_NOT_TRACK, CI, config), eventos fire-and-forget com timeout e descarte do corpo da resposta — `src/telemetry/index.ts` · `isTelemetryEnabled`
✓ Grafo de dependência entre artefatos da especificação com ordenação topológica de Kahn, desempate determinístico pela ordem de declaração no schema, cálculo de artefatos prontos e bloqueados — `src/core/artifact-graph/graph.ts` · `ArtifactGraph`
✓ Sistema genérico de geração de comandos/slash-commands por ferramenta de IA com registro de adaptadores (claude, cursor, devin) — `src/core/command-generation/index.ts` · `CommandAdapterRegistry`
✓ Transformação de referências de comandos em referências de skills por ferramenta alvo, para reescrever instruções conforme o agente que vai ler — `src/utils/index.ts` · `transformCommandInvocations`
✓ Workflow orientado a artefatos com comandos de status, instructions, templates, schemas e new change, incluindo payload de falha em lote — `src/commands/workflow/index.ts` · `statusCommand`

### gaurav-gosain/tuios — garimpar

- Código: 8040 arquivos, 136 KB; linguagens: go 2887 arq., sh 46 arq., mjs 11 arq., py 3 arq., lua 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A implementação ACP (negociação de versão, permissões, golden tests) serve de referência concreta para o F27.15-27.28, e os padrões de notificação de 'agente esperando você' e fuzzer de propriedade da UI iluminam F19 e F26.2. O código em si é Go, então não é reaproveitável diretamente, só como espelho de design.
- Já no plano: 27.15-27.28 (ACP), 19.x (desktop), 20.x (daemon), 26.2 (fuzzing), 35.3 (pedidos ao humano)

✓ App desktop que monitora sessões de agentes e notifica quando o agente espera o humano (proto.Waiting/Failed/Idle) — `cmd/guios/app.go` · `showNotification`
✓ Estado do agente chega como proto.State com sessões, painéis e status, mesclado incrementalmente no cliente — `cmd/guios/app.go` · `setState`
✓ GUI roda como cliente de um daemon (kerod) que mantém as sessões vivas quando o app fecha, com CLI que controla as sessões — `cmd/guios/main.go` · `runApp`
✓ Fuzzer de propriedade da aplicação com sementes, replay de script salvo e modo sem display para CI — `cmd/tuios-fuzz/main.go` · `campaign`
✓ Servidor web de terminal com WebTransport/QUIC e fallback WebSocket, TLS automático, senha por navegador e modo somente leitura — `cmd/tuios-web/main.go` · `runWebServer`
✓ Motor de dock com componentes que rodam comandos em goroutines separadas, com coalescing de eventos e proteção contra UI vazando do cliente — `internal/dockengine/engine.go` · `Engine`
✓ Cliente SSH dedicado a agentes: guarda que recusa chamada de agente no cliente e servidor SSH com limites de handshake/sessão — `cmd/tuios/run.go` · `runSSHServer`
✗ Pacote ACP autônomo (go.mod próprio) com conexão, negociação de versão, sessões, turnos, cancelamento e permissões, testado por golden files — `acp/conn.go` · `golden_test.go não é símbolo; o trecho mostra acp/conn.go com conn_test.go e testdata/golden/v2-permission.txt`

### glitterkill/sdl-mcp — garimpar

- Código: 2241 arquivos, 170 KB; linguagens: ts 663 arq., rs 69 arq., mjs 53 arq., js 26 arq., ps1 3 arq.; licença detectada: LICENSE: FREE PERSONAL USE LICENSE  (modelo: FREE PERSONAL USE LICENSE (uso pessoal gratuito; não permite incorporar código ao zylos — só ler e reimplementar ideias))
- Serve ao zylos: Referência de design para o code mode (F30): catálogo de ações com teto de tokens e workflow de múltiplas chamadas já validado aqui. O motor de contexto com orçamento por degraus e beam search no grafo de código é o mecanismo mais original — vale comparar com o F22/F34.20 (contexto em camadas). Também serve de espelho para o benchmark de qualidade de contexto e o encerramento limpo (18.7).
- Já no plano: MCP servidor (F27A/27.1-27.6), code mode (F30, 30.1-30.5), economia de tokens/projeção de resposta (25.2, 35.8), memória/contexto em camadas (34.20), encerramento limpo (18.7), skills (37.12); grafos de código e beam search de slicing não estão no plano (candidato a F39)

✓ Extrator de símbolos e chamadas por linguagem implementado em Rust nativo (Node addon), com fingerprint de arquivo — `native/src/extract/calls/mod.rs` · `rust_lang`
✓ Servidor MCP real sobre @modelcontextprotocol/sdk com registro de ferramentas, projeção de respostas e limites de tokens no output — `src/server.ts` · `ToolResponseEnvelope`
✓ Modo código do lado do servidor: catálogo de ações, busca de ações com teto de tokens e workflow executor que agrupa chamadas — `src/code-mode/index.ts` · `handleActionSearch`
✓ Motor de contexto com orçamento de tokens por degraus (rungs), seleção de bundles e evidências omitidas justificadas — `src/context/engine.ts` · `allocateFocusPathSymbols`
✓ Busca em grafo por beam search para fatiar contexto relevante do código (graph slicing) — `src/context/engine.ts` · `beamSearchLadybug`
✓ Sistema de benchmark com avaliação de limiares, baseline e relatório de regressão para qualidade de contexto — `src/benchmark/index.ts` · `ThresholdEvaluator`
✓ Coordenador de índice ao vivo com overlay de arquivos em rascunho, checkpoint em ociosidade e recuperação de estado derivado — `src/main.ts` · `IdleMonitor`
✓ Encerramento limpo com pidfile singleton, registro de sinais e drenagem do banco antes de fechar — `src/main.ts` · `ShutdownManager`
✓ CLI com comandos doctor, health, export/import de artefatos de índice e benchmark:ci — `src/cli/index.ts` · `doctorCommand`

### golf-mcp/golf-scanner — garimpar

- Código: 102 arquivos, 36 KB; linguagens: go 51 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A lógica dos checks (credenciais em env, permissão de arquivo gravável por qualquer um, injeção de shell em args, volumes de docker privilegiados, typosquatting de pacotes) pode ser reescrita em Rust para o laço de integridade de servidores MCP do zylos (32.9/35.4), incluindo o modo offline para CI. A ideia de inventário único com identidade deduplicada entre configs também ajuda o gerenciador de MCP do cockpit (F27A/F23.2).
- Já no plano: 32.9 e 35.4 (integridade/assinatura de plugins, skills e MCP) e 35.11 (quarentena de dependências) cobrem parte; os checks de auditoria de configuração de servidores MCP em si não estão detalhados

✓ CLI com dois comandos: scan descobre servidores MCP em sete IDEs (Claude, Cursor, VS Code, Windsurf, Gemini, Antigravity, Kiro) via registry de scanners; audit roda os checks e sai 1 conforme severidade (--fail-on) — `cmd/golf-scanner/main.go` · `scannerRegistry`
✓ Motor de auditoria com interface Check (ID, RequiresOnline, Run) e execução em duas fases: detecção de tipo primeiro, depois checks offline/online, pulando os online com --offline e registrando pulados — `auditor/engine.go` · `RunAudit`
✓ Identidade estável de servidor MCP: prioridade URL > pacote npm/PyPI > container > comando, com extração de nome de pacote (npx/uvx/pipx) e de imagem docker/podman ignorando flags com valor — `auditor/identity.go` · `ComputeIdentity`
✓ Deduplicação de servidores repetidos em várias configs de IDE agrupando por chave de identidade, com instâncias canônica e por metadados de arquivo distintos para checagens de permissão — `auditor/group.go` · `GroupInventory`
✓ ~20 checks concretos: sanitização de comando, detecção de credenciais, permissões de script/binário, isolamento e volumes de container, typosquatting, vulnerabilidade via OSV/deps.dev/npm/PyPI, assinatura de imagem, OAuth, confiança no GitHub — `auditor/models.go` · `ServerInventory`
✓ Pontuação de risco 0-100 por média ponderada de severidade com portão de cobertura (mínimo de checks com dados) e hard caps para achados critical/high, marcando status graded/attention_required/unknown — `auditor/scoring.go` · `ComputeAuditScore`
✓ Conversão dos resultados do scanner em inventário de auditoria preservando modo e dono do arquivo do script e do binário (file_mode, file_owner_uid) para os checks de permissão — `auditor/convert.go` · `InventoryFromScanResults`
✗ Suíte de teste com fixtures determinísticas de cenários (shell-injection, sudo-command, npx-with-credentials, docker-privileged etc.) comparando saída esperada em JSON — `testdata/expected/shell-injection.json` · `Scanner`

### jlowin/fastmcp — garimpar

- Código: 2148 arquivos, 97 KB; linguagens: py 379 arq., sh 13 arq., js 5 arq., mjs 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O desenho de proxy MCP (fastmcp-remote: remote→stdio com OAuth local) e o pipeline de transforms sobre ferramentas servem de referência para 27A (servidor MCP completo) e 37.16 (cliente MCP com OAuth). A extensão de eventos com cursor e replay (SEP-3415) é mecanismo concreto que o plano não cobre explicitamente e poderia alimentar o rastro/SSE do gateway. O resto (triação agêntica do repo, grafos de contribuidor) é infraestrutura específica do projeto, não reaproveitável.
- Já no plano: 27.1-27.7 (núcleo MCP, stdio, recursos e prompts), 37.16 (cliente MCP completo com OAuth e elicitation), 27.16/27.24 (servidores MCP e transporte); extensão de eventos/replay não coberta

✓ Implementa uma aplicação MCP composta que liga ferramentas de entrada (decorador @app.ui) a ferramentas de backend (@app.tool) etiquetadas em meta e resolvidas por endereço com hash mesmo após transforms renomearem ferramentas — `fastmcp_slim/fastmcp/apps/app.py` · `FastMCPApp`
✓ Bridge que conecta um servidor MCP remoto (HTTP/SSE) a um processo stdio local, com OAuth, armazenamento de tokens em FileTreeStore e filtro de ferramentas por glob — `fastmcp_remote/fastmcp_remote/cli.py` · `build_proxy`
✓ Transform que oculta ferramentas por padrão glob em list_tools e get_tool encadeando call_next — `fastmcp_remote/fastmcp_remote/cli.py` · `IgnoreTools`
✓ CLI experimental que lista tipos de evento e assina eventos de um servidor MCP (extensão SEP-3415) com cursor de replay, entrega poll/push e saída JSON por linha — `fastmcp_events/fastmcp_events/cli.py` · `subscribe_events`
✓ Verifica a capacidade do servidor antes de assinar, rejeitando servidores sem a extensão de eventos — `fastmcp_events/fastmcp_events/cli.py` · `_require_events`
✓ Receptor de webhooks do GitHub com verificação HMAC de assinatura, retry único e escrita idempotente por delivery (rkey derivada do delivery) com guarda newer_only contra escrita fora de ordem — `scripts/floor_receiver/main.py` · `publish`
✓ Servidor web de grafo de contribuidores com sessões GitHub App, refresh de token e checagem de permissão de escrita pelo token do próprio usuário — `.github/agentic/contributor_graph/main.py` · `can_write`
✗ Pipa de infraestrutura agêntica própria: fluxos de triagem/avaliação de PR com planos versionados em JSON, cache de avaliação e testes extensivos — `.github/agentic/flows/agentic_triage.py` · `agentic_triage`

### jo-inc/camofox-browser — garimpar

- Código: 268 arquivos, 374 KB; linguagens: js 63 arq., mjs 10 arq., sh 9 arq., cjs 2 arq., ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de snapshot ARIA com refs [eN] e tratamento de stale_refs é referência direta para o item 34.24 (página como árvore de acessibilidade com refs) e para o navegador do desktop (F19.G/32.14, cookies importados). Os leases por página e a arquitetura de plugins com hooks de sessão (session:creating/destroying) servem de modelo para concorrência e extensões do zylos-rastreador. O padrão de contratos compartilhados REST/MCP evita drift entre superfícies — útil para o F27A.
- Já no plano: parcialmente: 34.24 (refs de acessibilidade), 32.14/F19.G (cookies importados), F27A/F27.16 (MCP); leases de página e plugins com hooks de sessão não estão cobertos

✓ Servidor Express que orquestra Camoufox (Firefox anti-fingerprint) via Playwright, com autenticação por chave, métricas Prometheus, logging estruturado e middlewares de replay no Fly.io — `server.js` · `accessKeyMiddleware`
✓ Anota o snapshot ARIA YAML com marcadores de ref [eN] em linhas interativas, com dedupe por papel/nome/ordem e padrões de skip (datepickers), lógica pura testável sem navegador — `lib/aria-annotate.js` · `annotateAriaSnapshotRefs`
✓ Servidor MCP stdio que expõe a API REST como ferramentas, importando TOOL_DEFS e runTool de um contrato compartilhado com o plugin OpenClaw para evitar drift — `mcp/server.mjs` · `runTool`
✓ Plugin de persistência que salva/restaura storageState (cookies + localStorage + IndexedDB opcional) por userId em subdiretório com hash SHA256, com checkpoints serializados por usuário via hooks de sessão — `plugins/persistence/index.js` · `checkpoint`
✓ Plugin VNC que substitui o Xvfb 1x1 por display 1920x1080 e expõe o navegador para humano resolver CAPTCHA/OAuth, com exportação de storage_state pela rota GET /sessions/:userId/storage_state — `plugins/vnc/index.js` · `VncVirtualDisplay`
✓ Controle de concorrência por página com leases: acquirePageLease/hasActivePageLeases/isPageLeased/releasePageLease usados pelas rotas de interação para serializar acesso a abas — `server.js` · `acquirePageLease`
✓ Extração determinística de dados da página com validação de esquema, separada do servidor e testável unitariamente — `lib/extract.js` · `extractDeterministic`
✓ Erro dedicado para refs de elemento obsoletas devolvido como 422 com código stale_refs, orientando o agente a refazer o snapshot — `server.js` · `StaleRefsError`

### jqlang/jq — garimpar

- Código: 435 arquivos, 152 KB; linguagens: h 22 arq., c 21 arq., sh 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco diretamente: é C, não Rust, e o zylos já decidiu WASM/JS para code mode (F30/F17). O que se pode garimpar são ideias de design — a pilha de blocos compacta do exec_stack, o esquema de opcodes descritos por flags, o limite de profundidade como defesa contra stack overflow e a DSL de transformação JSON como possível ferramenta `json.filtrar` leve (ex.: via jaq/jq-rs em vez de embedding).
- Já no plano: não

✓ CLI completo que aplica filtros jq a entradas JSON, com flags como --raw-output0, --stream, --seq e --exit-status, e código de saída baseado no último resultado — `src/main.c` · `process`
✓ Compilador que transforma filtros numa IR de instruções ligadas (struct inst) e resolve vínculos de variáveis/closures antes de gerar bytecode — `src/compile.c` · `block_bind_subblock_inner`
✓ Formato de bytecode com opcode descrito por flags (constante, variável, branch, cfunc, ufunc) e tabela de descrições para desmontagem — `src/bytecode.h` · `struct opcode_description`
✓ Interpretador usa uma pilha customizada de blocos de tamanho variável alocados de baixo para cima com ponteiros negativos relativos ao fim da memória — `src/exec_stack.h` · `stack_push_block`
✓ Builtin implementa a semântica dos operadores com tratamento de erro tipado e proteção contra igualdade/comparação muito profundas — `src/builtin.c` · `binop_plus`
✓ Funções libm são vinculadas por macro com variantes de fallback quando a função não existe no build, evitando dependência dura da libm — `src/builtin.c` · `LIBM_DDD_NO`
✓ Ligação de C nativo no bytecode: funções C viram opcodes CALL_BUILTIN com tabela de símbolos global — `src/compile.h` · `gen_cbinding`
✓ Endurecimento de segurança real: limite de profundidade do parser de regex do oniguruma reduzido por causa de advisory (GHSA-f946-j5j2-4w5m) e pledge no OpenBSD — `src/main.c` · `onig_set_parse_depth_limit`

### kittenml/kittentts — garimpar

- Código: 121 arquivos, 26 KB; linguagens: py 76 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O endpoint /v1/audio/speech compatível com OpenAI poderia ser plugar como provedor local de voz no gateway (F28A) para voz no cockpit/desktop (F19/F23) e o ASR enriquecido poderia virar ferramenta de transcrição de áudio. Não é Rust, então seria integração como serviço externo, não assimilação de código.
- Já no plano: não

✓ Servidor FastAPI compatível com OpenAI expõe POST /v1/audio/speech com streaming de arquivo, SSE e /health — `kittenml/kittentts2/docker/server.py` · `SpeechRequest`
✓ Clonagem de voz por áudio de referência enviado em multipart ou base64, com limites de 10 MiB e 2-30 s validados — `kittenml/kittentts2/docker/server.py` · `resolve_voice`
✓ Motor com backend selecionável (vllm/torch) rodando em ThreadPoolExecutor de um worker único para serializar chamadas ao modelo — `kittenml/kittentts2/docker/server.py` · `Engine`
✓ Gera cabeçalho WAV com tamanho desconhecido para transmitir PCM em pedaços até fechar a conexão — `kittenml/kittentts2/docker/server.py` · `streaming_wav_header`
✓ Remove o frame Xing/Info do MP3 encodado para que pedaços transmitidos se juntem num fluxo legível — `kittenml/kittentts2/docker/server.py` · `without_mp3_tag`
✓ API de pesos alternativos (packed/emb4/full) e decodificador student_w4 de 39 MB, com knobs de sampling e seed — `example_advanced.py` · `advanced_options`
✓ ASR com transcrição detalhada que reporta idioma, emoção, ênfase e marcação enriquecida serializável em JSON — `example_asr.py` · `transcribe_detailed`

### lvcidpsyche/auto-browser — garimpar

- Código: 868 arquivos, 146 KB; linguagens: py 218 arq., sh 20 arq., mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias concretas para o navegador do desktop (F19.G/32.14): verificação real do estado do sandbox do Chromium (perfil em /proc + seccomp) antes de usar a sessão; redação de texto sensível no resultado de ferramenta (reforço do 35.7) e scrub de credenciais em URLs de logs (reforço do egress/26.4); o harness de convergência inspira o 35.9/30.8 (rotina verificada que vira skill). Nada portável como código: tudo é Python/Playwright.
- Já no plano: Parcialmente: 32.14 (cookies importados), 35.9 (rotina por demonstração), 35.1 (recibos), 35.7 (filtro de dados sensíveis), 26.4 (SSRF/log sanitizado); a verificação de sandbox tem paralelo no F17/32.5 e não há item específico de verificação de sandbox do navegador

✓ Servidor Playwright lança Chromium com política de sandbox (auto/on/off) e verifica de verdade o sandbox abrindo uma página e inspecionando os renderers em /proc antes de publicar o endpoint — `browser-node/server.mjs` · `launchWithSandboxPolicy`
✓ Lança o servidor do Chromium com chromiumSandbox e flags curadas de recursos desativados, restaurando a partição de armazenamento de terceiros que o Playwright desativa por padrão — `browser-node/server.mjs` · `chromiumArgs`
✓ Gateway MCP de ~80 KB com registro de ferramentas em packs (dom, storage, session_ops, diagnostics), limites de resultado, paginação de texto e omissão de imagem com razões fechadas — `controller/app/tool_gateway/gateway.py` · `McpToolGateway`
✓ Orquestrador de agente passo a passo com observação da página, decisão por provedor, aprovação obrigatória (ApprovalRequiredError) e modo de aprovação autônoma pelo próprio agente com auditoria — `controller/app/orchestrator.py` · `BrowserOrchestrator`
✓ Redação de texto sensível digitado em decisões e saídas de passo, com reecho no campo reason substituído por marcador — `controller/app/orchestrator.py` · `_redacted_step_output`
✓ Endurecimento do processo na subida: temp privado, memória não-despejável e confinamento do ambiente do Tesseract antes do OCR — `controller/app/main.py` · `process_hardening`
✓ Anexo via CDP com saneamento da URL (userinfo/caminho nunca aparecem em logs ou erros) e recusa de attach sob sandbox on ou com mais de um operador — `controller/app/browser/services/runtime.py` · `scrubbed_cdp_url`
✓ Harness de convergência com contrato de tarefa JSON, tentativas e estágio de candidato (skill verificada por convergência) — `controller/app/harness/run.py` · `TaskContract`

### n8n-io/n8n — garimpar

- Código: 37582 arquivos, 57 KB; linguagens: ts 14611 arq., vue 1708 arq., mjs 318 arq., py 69 arq., js 38 arq.; licença detectada: LICENSE.md: # License  (modelo: LICENSE.md presente mas sem texto no resumo; n8n é comumente 'Sustainable Use License' — confirmar antes de any uso.)
- Serve ao zylos: Referência de design para itens já planejados: guardrails de gasto e redação (35.2, 35.7), dados não confiáveis com nonce (32.1), memória em camadas com reflexão (34.20), skills e subagentes (37.12, 37.13) e difs de workflow para checkpoints (37.5). Não há código Rust reaproveitável diretamente; vale extrair decisões de desenho e casos de borda (retomada de aprovação, retomada de observação, diff de conexões).
- Já no plano: 32.1, 34.20, 35.2, 35.7, 37.5, 37.12, 37.13, F27 (MCP), F31 (coordenador)

✓ SDK de agentes exporta guardrails de orçamento que cobram gasto do modelo por mês com ledger de spend — `packages/@n8n/agents/src/index.ts` · `createBudgetGuardrail`
✓ SDK tem doutrina de conteúdo não confiável com empacotamento de dados untrusted para o modelo — `packages/@n8n/agents/src/index.ts` · `wrapUntrustedData`
✓ Redação de PII em streaming com categorias suportadas e validação de Luhn — `packages/@n8n/agents/src/index.ts` · `StreamingRedactor`
✓ Memória observacional/episódica com lotes de observação, reflexão, bloqueio de tarefa e escopo — `packages/@n8n/agents/src/index.ts` · `ObservationLogEntry`
✓ Subagentes com delegação como ferramenta, caminho de tarefa hierárquico e retomada/cancelamento — `packages/@n8n/agents/src/index.ts` · `createDelegateSubAgentTool`
✓ Skills de runtime carregadas de diretório, com catálogo renderizado no prompt, hash do registro e ferramenta de carga — `packages/@n8n/agents/src/index.ts` · `loadRuntimeSkillsFromDirectory`
✓ Servidor Express com registro de estratégias de autenticação sequenciais e middleware de CSP resolvido de configuração — `packages/cli/src/server.ts` · `AuthStrategyRegistry`
✓ Motor de workflow exporta difs de workflow/conexões, validação estrutural e construção de lista de adjacência para extração de subgrafo — `packages/workflow/src/index.ts` · `buildAdjacencyList`

### security-phoenix-demo/security-skills-claude-code — garimpar

- Código: 176 arquivos, 63 KB; linguagens: py 16 arq., sh 10 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os hooks de segurança (quickscan pós-edição com padrões por linguagem, guarda de instalação de pacotes com decisão allow/deny/ask e contexto de segurança no início da sessão) são um mecanismo concreto para os ganchos do laço do agente (37.3) e para o portão de dependências/quarentena (35.11, F26): as listas de padrões por linguagem e as heurísticas de typosquat/novidade de pacote podem ser portadas para o zylos-ferramentas/governanca. O validador de marketplace também serve como inspiração para o item 32.9 de integridade de plugins/skills. O restante (skills de PRD, CTI, NotebookLM) é conteúdo específico do Claude Code, sem valor direto.
- Já no plano: parcial: 37.3 (ganchos do laço), 35.11 (quarentena de dependências), 32.9 (integridade de plugins/skills), F26.4 (revisão de segurança dirigida); a guarda de pacotes com allow/deny/ask e o quickscan por linguagem não estão cobertos como mecanismo

✓ Hook PostToolUse que roda ripgrep com padrões de vulnerabilidade por extensão de arquivo (Rust, Python, Go, JS etc.) e injeta achados no contexto do agente via additionalContext — `plugins/phoenix-security-review/hooks/post-edit-quickscan.sh` · `scan_file`
✓ Hook PreToolUse que intercepta comandos de gerenciadores de pacotes (npm, pip, cargo, go, gem...) e decide allow/deny/ask com base em blocklist, distância de typosquat (Levenshtein), idade de publicação no registry e scripts de instalação — `plugins/phoenix-security-review/hooks/pre-bash-package-guard.sh` · `clean_pkg`
✓ Guarda de pacotes emite contrato JSON estruturado de decisão de permissão (permissionDecision allow\|deny\|ask com reason) para o laço do agente — `plugins/phoenix-security-review/hooks/pre-bash-package-guard.sh` · `DENY_REASONS`
✓ Hook SessionStart que faz fingerprint dos manifests, checa sanidade de lockfiles por ecossistema e roda auditoria de dependências (osv-scanner, npm audit, cargo audit) com cache de 15 minutos, injetando contexto de segurança na sessão — `plugins/phoenix-security-review/hooks/session-start.sh` · `detect_ecosystems`
✓ Biblioteca comum dos hooks com helpers de parse de JSON de tool input e emissão de saída de hook — `plugins/phoenix-security-review/hooks/lib/common.sh` · `emit_json`
✓ Servidor MCP em Node sobre JSON-RPC/stdio que expõe a busca CTI como ferramenta com inputSchema e handshake initialize/tools/list/tools/call — `plugins/phoenix-cti-search/mcp-server.js` · `TOOLS`
✓ Script de validação estrutural de marketplace de plugins/skills que confere nomes duplicados, fontes inexistentes, frontmatter fora da spec e arquivos de referência citados mas ausentes — `scripts/validate-marketplace.py` · `check_name`
✓ Buscador CTI real que roteia por tipo de consulta (CVE/actor/malware) para tiers de domínios, busca via Brave/SerpAPI, pontua por autoridade e recentência e extrai CVEs, MITRE T-IDs e IPs — `plugins/phoenix-cti-search/index.js` · `routeTiers`

### sverweij/dependency-cruiser — garimpar

- Código: 1839 arquivos, 24 KB; linguagens: mjs 245 arq., cjs 16 arq., ts 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias de mecanismo, não código: o motor de regras declarativas com baseline de violações conhecidas e o cálculo de 'código de saída sugerido' servem de modelo para guardas de arquitetura entre crates do zylos no CI (inspiração para F13/F26), e a cache incremental por conteúdo serve de referência para reindexação incremental do RAG (22.8). Não dá para depender diretamente, pois é JavaScript/Node.
- Já no plano: parcial — F13.9 (cargo deny/auditoria no CI) e F22.8 (reindexação incremental) cobrem o espírito dos usos, mas nenhum item cobre análise de grafo de dependências entre crates

✓ Pipeline que enriquece módulos com detecção de ciclos, métricas, agregação por pastas e análise de alcançabilidade/dependentes, produzindo um resumo com estatísticas — `src/analyze/index.mjs` · `analyze`
✓ Extração recursiva de dependências com conjunto de visitados, controle de profundidade (maxDepth) e 'doNotFollow' — `src/extract/index.mjs` · `extractRecursive`
✓ Motor de validação de regras com severidades (error/warn/info) e três categorias: regras proibidas, permitidas e obrigatórias, para módulo, dependência e pasta — `src/validate/index.mjs` · `validateDependency`
✓ BaseLine de violações conhecidas: compara violações novas contra um arquivo de violações aceitas e calcula código de saída sugerido, incluindo entradas de baseline obsoletas — `src/analyze/summarize/index.mjs` · `getBaselineDiffCounts`
✓ CLI com mais de 25 formatos de relatório (dot, mermaid, metrics, html, teamcity etc.) resolvidos por tabela de tipo para módulo — `src/report/index.mjs` · `TYPE2MODULE`
✓ Camada de cache de resultados com estratégias por conteúdo e por metadados e verificação de compatibilidade de opções entre execuções — `src/cache/cache.mjs` · `options-compatible.mjs`
✓ Inicialização de configuração por inferência do ambiente (detecta tsconfig, babel, webpack, monorepo, bun) e escrita de scripts no manifest — `src/cli/init-config/index.mjs` · `getOneShotConfig`
✓ CLI assíncrona que normaliza opções, extrai configs de resolve/TS/babel em paralelo, emite eventos de progresso via barramento e termina com código de saída — `src/cli/index.mjs` · `executeCli`

### unclecode/crawl4ai — garimpar

- Código: 1007 arquivos, 230 KB; linguagens: py 103 arq., js 6 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência de mecanismos para o zylos-rastreador e o F22: filtragem BM25/pruning antes do provedor (economia de tokens), crawling adaptativo que para quando o contexto basta, extração estruturada CSS/XPath sem LLM e a arquitetura de egress anti-SSRF (proxy de pinning, validação de IP por salto) que reforça o F14.3/F26.4. Não é Rust, então vale como design a portar, não como dependência.
- Já no plano: F22 (22.3 busca híbrida BM25), 34.6 (operações de leitura em sites sem API), F14.3/F26.4 (egress e SSRF)

✓ Crawler assíncrono central com arun/arun_many, pool de navegadores e despachante adaptativo de memória — `crawl4ai/__init__.py` · `AsyncWebCrawler`
✓ Crawling adaptativo por foraging de informação que decide quando já há contexto suficiente para a consulta (estado com frequências de termos, saturação e embeddings) — `crawl4ai/adaptive_crawler.py` · `CrawlState`
✓ Filtragem de conteúdo antes do LLM com BM25 e pruning (reduz tokens do contexto) — `crawl4ai/content_filter_strategy.py` · `BM25ContentFilter`
✓ Política de egress da biblioteca com proxy de pinning que bloqueia SSRF em todo cliente HTTP que busca URL escolhida pelo chamador — `crawl4ai/egress_policy.py` · `set_egress_proxy`
✓ Servidor FastAPI com autenticação por token, semáforo global de páginas, fila de jobs limitada e egress broker que valida IP de destino e par em cada redirecionamento — `deploy/docker/server.py` · `capped_arun`
✓ Extração estruturada sem LLM via CSS/XPath, além de estratégias de chunking e geração de markdown — `crawl4ai/extraction_strategy.py` · `JsonCssExtractionStrategy`
✓ CLI de crawling com perfis de navegador autenticados, configs YAML e Q&A sobre o conteúdo via litellm — `crawl4ai/cli.py` · `BrowserProfiler`
✓ Seeding assíncrono de URLs (sitemaps/link previews) e mapeamento de domínio para escopo de crawl — `crawl4ai/async_url_seeder.py` · `AsyncUrlSeeder`

### yusufkaraaslan/skill_seekers — garimpar

- Código: 3153 arquivos, 106 KB; linguagens: py 292 arq., tsx 72 arq., ts 10 arq., sh 8 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O método de gerar skills a partir de fontes (docs, repositório, exemplos de testes, --help) e de dividir skills grandes com skill roteador complementa os itens de skills do plano (37.12, 34.8, 32.6/34.20), e a curadoria/validação de skills com cache e embeddings dialoga com F22/F34.20. O código em si é Python/FastAPI/React, então serviria como referência de método, não de implementação.
- Já no plano: 37.12, 34.8, 34.20, 32.6; parcialmente F22 (22.1-22.4) — a geração de skills a partir de documentação/repos não está coberta explicitamente

✓ CLI unificada com subcomandos create/detect/enhance/package/upload/doctor que converte documentação, repositórios e PDFs em skills, com despacho por classes (CreateCommand.execute()) e módulos — `src/skill_seekers/cli/main.py` · `COMMAND_CLASSES`
✓ Servidor MCP próprio com ferramentas scrape_docs, scrape_github, scrape_pdf, package_skill, split_config e generate_router, migrado para implementação FastMCP — `src/skill_seekers/mcp/server.py` · `call_tool`
✓ API FastAPI de embeddings com geração única e em lote, cache por hash (EmbeddingCache em SQLite) e endpoint de embedding de conteúdo de skill via chunking de SKILL.md — `src/skill_seekers/embedding/server.py` · `embed_batch`
✓ HUD web (React/TSX) que serve o backend FastAPI embutido, com detecção de CLIs instaladas por probing de subprocessos com cache TTL e status do transporte MCP stdio/HTTP — `src/skill_seekers/web/app.py` · `probe_mcp_status`
✓ Extração de exemplos de uso a partir de arquivos de teste e extração de padrões de configuração como comandos dedicados — `src/skill_seekers/cli/main.py` · `extract-test-examples`
✓ Divisão de configs grandes por tópico com geração de skill roteador (split_config + generate_router) exposta também via MCP — `src/skill_seekers/mcp/server.py` · `generate_router`
✓ API pública de catálogo de configs com filtros por categoria/tag/tipo, download protegido contra path traversal e health check — `api/main.py` · `download_config`
✓ Suíte de workflows YAML como presets (security-focus etc.) com CRUD via MCP e na HUD — `src/skill_seekers/web/app.py` · `create_workflow`

### agricidaniel/claude-canvas — descartar

- Código: 52 arquivos, 70 KB; linguagens: py 4 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa 6 algoritmos de layout (grid, dagre/Sugiyama simplificado, radial, força com Fruchterman-Reingold, linear, auto) para reposicionar nós de arquivos .canvas do Obsidian — `scripts/canvas_layout.py` · `layout_dagre`
✓ Detecta contenção de nós em grupos por centro do bounding box, imitando o comportamento do Obsidian — `scripts/canvas_layout.py` · `find_group_membership`
✓ Instancia 12 arquétipos de template JSON (kanban, presentation, gallery etc.) com substituição de parâmetros, geração de IDs únicos e layout pós-instanciação — `scripts/canvas_template.py` · `instantiate_template`
✓ Valida JSON Canvas: IDs duplicados, caminhos absolutos em nós file, z-index de grupos, sobreposição de nós >10% e alinhamento à grade de 20px, com opção --fix — `scripts/canvas_validate.py` · `validate_canvas`
✓ Suite de testes que roda os três scripts via subprocess e verifica pass/fail de templates, layouts (4 direções do dagre, dry-run, guardas de backup .bak) e caminhos de erro do validador — `scripts/test_all.py` · `test_templates`
✗ Setup chega dependências opcionais (Pillow, ImageMagick, Playwright) e declara que os scripts centrais usam apenas a stdlib do Python 3.10+ — `bin/setup.sh` · `main`

### cytoscape/cytoscape.js — descartar

- Código: 819 arquivos, 46 KB; linguagens: mjs 170 arq., js 89 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Fábrica que cria instâncias do núcleo do grafo ou registra extensões via cytoscape.use — `src/index.mjs` · `cytoscape.use`
✓ Coleção de nós/arestas com pool de elementos, IDs únicos, validação de source/target e serialização JSON — `src/collection/index.mjs` · `Collection`
✓ Núcleo do grafo com zoom, pan, batch, animação, mount/unmount de container e modo headless — `src/core/index.mjs` · `Core`
✓ Motor de stylesheet com seletores, regras CSS de grafo e propriedades mapeadas — `src/style/index.mjs` · `Style`
✓ Parser e casamento de seletores de grafo (tipo Coleção, filtro por função, string) — `src/selector/index.mjs` · `Selector`
✓ Registro de extensões apenas dos tipos layout e renderer — `src/extensions/index.mjs` · `extensions`
✓ Utilitários genéricos: uuid, cópia rasa, memoize, avisos — `src/util/index.mjs` · `uuid`
✗ Suite de benchmarks de algoritmos de grafo (dijkstra, betweenness, karger-stein etc.) — `benchmark/suite/index.js` · `index.js`

### davila7/claude-code-templates — descartar

- Código: 10496 arquivos, 200 KB; linguagens: py 888 arq., ts 175 arq., tsx 122 arq., sh 80 arq., js 79 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — o padrão de rodar `claude -p` como agente externo já é coberto pelo item 27.9 do plano; o resto é catálogo de prompts/markdown e infra de telemetria do próprio repositório, sem mecanismo transferível.
- Já no plano: 27.9/27.10 (agentes externos Claude Code e Codex CLI); skills e plugins têm contrapartes em 37.12 e 32.9/35.4

✓ CLI Rust define flags espelhando o CLI Node e separa caminho nativo (instalação de componentes) da delegação ao Node — `cli-rust/src/cli.rs` · `has_install_flags`
✓ Instalação múltipla de componentes (agent/command/mcp/setting/hook/skill) com dry-run e execução de prompt pós-instalação via `claude -p` — `cli-rust/src/main.rs` · `run_install`
✓ Instalador suporta instalar agentes, comandos, MCPs, hooks e skills em lote a partir de flags — `cli-rust/src/main.rs` · `MultiSpec`
✓ CLI Node substitui comandos python3 por python no Windows ao processar configuração — `cli-tool/src/index.js` · `replacePythonCommands`
✓ Navegador de catálogo interativo que instala o que o usuário escolhe no terminal — `cli-tool/src/index.js` · `runCatalogBrowser`
✓ Worker Cloudflare envia relatório semanal de KPIs (GitHub, npm, Supabase, GA) por Telegram — `cloudflare-workers/pulse/index.js` · `runReport`
✓ Worker monitora mudanças na documentação com hash SHA-256 do conteúdo e notifica Telegram — `cloudflare-workers/docs-monitor/index.js` · `sendTelegramNotification`
✓ Worker de newsletter seleciona componentes por peso de downloads para composição de e-mail — `cloudflare-workers/newsletter/index.js` · `selectComponents`

### debpalash/omnivoice-studio — descartar

- Código: 4784 arquivos, 217 KB; linguagens: py 577 arq., ts 409 arq., tsx 360 arq., swift 128 arq., kt 115 arq.; licença detectada: AGPL (modelo: AGPL (copyleft forte, de alto risco para mistura com código proprietário))
- Serve ao zylos: Nada essencial: é uma suíte de voz, não de agentes. A única ideia transplantável é o shim stdio↔Streamable-HTTP com replay de sessão MCP, mas o F27 já planeja MCP completo (27.1-27.6) e o padrão de segurança de credenciais só-loopback/https é coberto pela postura geral de segurança (F26).
- Já no plano: F27 (27.1-27.6, MCP servidor/cliente e transporte stdio) e F26 (segurança de credenciais); nada deste repositório é novo

✓ Proxy MCP que lê JSON-RPC do stdin e repassa para um backend HTTP Streamable-HTTP, com replay de handshake quando a sessão expira (404) — `backend/mcp_shim/__main__.py` · `_handle_request`
✓ Shim mantém estado de sessão MCP (id, initialize, initialized) compartilhado entre requisições — `backend/mcp_shim/__main__.py` · `_Session`
✓ CLI de fala para terminais e ganchos de agente que transcreve áudio e lê documento de capacidades de um backend local ou remoto — `backend/speech_client/__main__.py` · `_transcribe`
✓ Cliente HTTP com recusa de redirecionamento credenciado e checagem de loopback antes de enviar Bearer por http simples — `backend/speech_client/__main__.py` · `_RejectCredentialRedirect`
✓ CLI principal que inicia o app desktop em segundo plano para alcançar o backend local, com descoberta via arquivo backend.json — `cli/voicestudio_cli/runtime.py` · `start_backend`
✓ Descoberta do backend publicado valida esquema, porta e exige loopback para registro local — `cli/voicestudio_cli/runtime.py` · `discovery`
✓ CLI com árvore de comandos para TTS/ASR/VOZ, incluindo comandos de integração MCP que geram config para clientes como claude-code e cursor — `cli/voicestudio_cli/__main__.py` · `build_parser`
✓ Pipeline local/CI com Dagger que espelha os checks do ci.yml com passos endereçados por conteúdo — `.dagger/src/voicestudio/main.py` · `Voicestudio`

### denizsafak/abogen — descartar

- Código: 363 arquivos, 48 KB; linguagens: py 141 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Conversão de livros em audiolivro com pipeline de TTS baseado em Kokoro, com mapeamento de línguas e batching — `plugins/kokoro/engine.py` · `KokoroEngine`
✓ Arquitetura de plugins de TTS com protocolos Engine/EngineSession e contratos testados — `abogen/tts_plugin/engine.py` · `EngineSession`
✓ Interface gráfica desktop em PyQt6 com correções específicas de plataforma (DLL do PyTorch no Windows, libxcb no Linux) — `abogen/pyqt/main.py` · `qt_message_handler`
✓ Web UI em Flask com upload de arquivos, fila de trabalhos e assistente em etapas — `abogen/webui/app.py` · `create_app`
✓ Rotas do assistente web processam upload e texto colado em arquivos temporários — `abogen/webui/routes/main.py` · `wizard_upload`
✓ Segundo motor de TTS (SuperTonic) adaptado ao mesmo protocolo de plugins — `plugins/supertonic/engine.py` · `SuperTonicEngine`
✓ Ponto de entrada que lança a web UI e configura ambiente de Hugging Face/GPU — `abogen/main.py` · `main`

### dutradotdev/mcp-portal-transparencia — descartar

- Código: 97 arquivos, 41 KB; linguagens: js 9 arq., ts 9 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código aproveitável em si (é TypeScript e específico de uma API pública brasileira); a única ideia genérica — expor todos os endpoints de uma spec OpenAPI automaticamente como ferramentas MCP — já está no plano como 28.8 e se encaixa no servidor MCP do F27A.
- Já no plano: 28.8 (importar OpenAPI), 28.7 (http.requisitar), F27A (servidor MCP completo)

✓ Servidor MCP que carrega a especificação OpenAPI do Portal da Transparência e gera uma ferramenta MCP para cada operação, nomeando com prefixo portal_ e teto de 64 caracteres — `src/mcp-server.ts` · `generateMCPTools`
✓ Executa a chamada HTTP real substituindo parâmetros de caminho e montando query string, autenticando com header configurável (chave-api-dados) — `src/mcp-server.ts` · `executeApiCall`
✓ Baixa e valida a spec OpenAPI com SwaggerParser, mantendo cache e detectando mudanças de versão — `src/core/SwaggerLoader.ts` · `SwaggerLoader`
✓ Autenticação por API key com validação de formato, teste contra endpoint e mascaramento para log — `src/core/Authentication.ts` · `getMaskedApiKey`
✓ Gerador de clientes TypeScript por tag da OpenAPI usando templates Handlebras — `src/core/ClientGenerator.ts` · `ClientGenerator`
✓ Logger winston que força todos os níveis para stderr para não corromper o transporte stdio do MCP — `src/logging/Logger.ts` · `Logger`
✓ Grande parte do repositório é andaime (97 arquivos, 41 KB): tarefas do taskmaster, relatórios de cobertura e demo que só imprime texto no console — `demo-ministerio-fazenda.js` · `ferramentas`

### dweve-ai/hedl — descartar

- Código: 1261 arquivos, 56 KB; linguagens: rs 486 arq., sh 11 arq., py 8 arq., cs 4 arq., h 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: adotar um formato serializado novo (HEDL) para dados de agentes não está no plano e o ganho de tokens já é coberto por 25.2/34.21 (índice só por nome, esquema sob demanda, cache de prompt). No máximo a metodologia do contador de tokens poderia inspirar benchmarks, mas isso não justifica garimpo.
- Já no plano: 25.2 (eficiência de tokens), 34.21, 30.10 (benchmark de tokens do code mode), 37.7 (cache de prompt)

✓ Parser próprio do formato HEDL com análise léxica, resolução de referências, coerção de tipos e parsing paralelo (feature) — `crates/hedl-core/src/lib.rs` · `parse_with_limits`
✓ Canonicalização determinística com saída estável, limites de recursão (1000 níveis) e strategies de quoting — `crates/hedl-c14n/src/lib.rs` · `canonicalize_with_config`
✓ CLI completa com conversões bidirecionais JSON/YAML/XML/CSV/Parquet, validação em lote paralela e hooks para agentes de IA — `crates/hedl-cli/src/lib.rs` · `CliCommand`
✓ Conversor CSV↔HEDL com inferência de tipos, limites de segurança (max rows/cell/colunas) e round-trip testado — `crates/hedl-csv/src/lib.rs` · `from_csv_with_config`
✓ FFI C com error handling thread-local, poison pointers contra double-free, callbacks zero-copy e operações assíncronas — `crates/hedl-ffi/src/lib.rs` · `hedl_get_last_error_threadsafe`
✓ Framework de benchmark de eficiência de tokens comparando HEDL vs JSON/YAML/XML, com accuracy contra LLMs e ground truth — `crates/hedl-bench/src/lib.rs` · `compare_formats`
✓ Telemetria de uso de tokens e métricas de economia por comando/conversão — `crates/hedl-analytics/src/lib.rs` · `track_format_conversion`
✗ Projeto com 1261 arquivos, fuzz targets para CLI, proptest de round-trip e auditoria de dependências no CI — `crates/hedl-cli/fuzz/fuzz_targets/fuzz_parse.rs` · `fuzz_parse`

### haris-musa/excel-mcp-server — descartar

- Código: 429 arquivos, 50 KB; linguagens: py 267 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como servidor MCP de terceiros pronto (F27A/F37.16), o zylos pode apenas listá-lo e conectá-lo via cliente MCP; nenhum trecho do código Python (motor de fórmulas, CFB, openpyxl) é portável ou necessário ao núcleo Rust.
- Já no plano: 27A (núcleo do servidor MCP), 27.24 (servidores MCP externos), 37.16 (cliente MCP completo), 32.9/35.4 (integridade de plugins/MCP)

✓ Servidor MCP com dois transportes (stdio e Streamable HTTP) que recusa escutar em host não-local sem token de autenticação — `src/excel_mcp/cli.py` · `main`
✓ Motor próprio que avalia fórmulas do Excel como o Excel faria, com memoização, detecção de referência circular e teto de trabalho (MAX_WORK) — `src/excel_mcp/calc/engine.py` · `Engine`
✓ Orçamento de células pré-parse via XML streaming para impedir que pastas de trabalho enormes estourarem memória — `src/excel_mcp/cell_budget.py` · `CellBudget`
✓ Guardas contra zip bomb (fator de descompactação e razão de compressão) nos limites do servidor — `src/excel_mcp/config.py` · `Limits`
✓ Implementação própria de leitura e escrita de arquivos Compound File Binary ([MS-CFB]) para vbaProject.bin, com validação de setores antes do olefile — `src/excel_mcp/cfb.py` · `read_entries`
✓ Monkey-patching do openpyxl para preservar estilos, eixos e nomes de gráficos que a biblioteca descarta ao reler — `src/excel_mcp/chart_roundtrip.py` · `install`
✓ Camada de erros de domínio tipada, com cada erro virando erro de ferramenta MCP com mensagem orientada ao modelo — `src/excel_mcp/errors.py` · `ExcelMCPError`
✓ Modo somente leitura e restrição de diretórios permitidos (--allow-dir / EXCEL_MCP_READ_ONLY) como política de segurança — `src/excel_mcp/config.py` · `Settings`

### hoppscotch/hoppscotch — descartar

- Código: 2525 arquivos, 19 KB; linguagens: ts 861 arq., vue 387 arq., rs 101 arq., js 27 arq., mjs 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI 'hopp' só tem o comando 'test' que roda coleções Hoppscotch em CI, com reporter JUnit e iterações por CSV — `packages/hoppscotch-cli/src/index.ts` · `test`
✓ App desktop Tauri é apenas um painel de registro de apps externos por código OTP de pareamento, com bandeja e eventos de janela — `packages/hoppscotch-agent/src/App.vue` · `handleRegistrationReceived`
✓ Backend NestJS com GraphQL, guards de token de infra e de PAT, SSO GitHub/Google/Microsoft e aviso de segredos de exemplo no bootstrap — `packages/hoppscotch-backend/src/main.ts` · `warnIfExampleSecrets`
✓ Web app inicializa um kernel por modo (web/desktop) e serviços via DI antes de montar o app Vue, com Monaco e workers de TypeScript — `packages/hoppscotch-common/src/index.ts` · `createHoppApp`
✓ Pacote próprio de realce de linguagem GraphQL para CodeMirror, com grammar Lezer e tags de estilo — `packages/codemirror-lang-graphql/src/index.js` · `GQLLanguage`
✓ Interceptadores NestJS para access token e token de infra mais guads de throttler no backend — `packages/hoppscotch-backend/src/interceptors/infra-token.interceptor.ts` · `InfraTokenInterceptor`
✗ Pacote de dados exporta tipos de REST, GraphQL, coleções, variáveis predefinidas e utilidades JWT/Hawk — `packages/hoppscotch-data/src/index.ts` · `createHoppApp`

### jamiepine/voicebox — descartar

- Código: 752 arquivos, 43 KB; linguagens: py 124 arq., ts 118 arq., tsx 113 arq., rs 18 arq., sh 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 27.1, 27.2, 27.5 (servidor MCP completo e transporte) já cobrem a única sobreposição; áudio/voz não aparece no plano e não serve ao zylos

✓ Backend é FastAPI de síntese de voz com múltiplos backends de TTS trocáveis, não um gateway de modelos de agente — `backend/backends/base.py` · `check_cuda_compatibility`
✓ Monta um servidor MCP via FastMCP com transporte Streamable HTTP e lifespan composto dentro da app FastAPI — `backend/app.py` · `build_mcp_server`
✓ Gateway de servidor no app Tauri: auto-start do servidor Python sidecar, detecção de porta ocupada e polling de health — `app/src/App.tsx` · `isVoiceboxHealthResponse`
✓ SPA React com rotas de TTS, histórias, vozes, capturas e efeitos — nada relacionado a agentes ou cockpit de IA — `app/src/router.tsx` · `createRouter`
✓ Clientes de API gerados por openapi-typescript para transcrição e geração de áudio — `app/src/lib/api/index.ts` · `DefaultService`
✓ Fila de tarefas em segundo plano e marcação de gerações obsoletas como falhas na inicialização — `backend/app.py` · `create_background_task`
✓ Aba de configurações MCP no app desktop focada em ligar clientes de voz a agentes — `app/src/components/ServerTab/MCPPage.tsx` · `MCPPage`

### k2-fsa/omnivoice — descartar

- Código: 89 arquivos, 62 KB; linguagens: py 48 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Modelo de TTS com clonagem de voz e voice design, geração via `model.generate` com parâmetros de difusão (num_step, guidance_scale) — `omnivoice/cli/infer.py` · `OmniVoice`
✓ Demo web Gradio para clonagem e design de voz, carregando Whisper para transcrição do áudio de referência — `omnivoice/cli/demo.py` · `build_demo`
✓ Inferência em lote distribuída por GPUs com workers em ProcessPoolExecutor e agrupamento por duração — `omnivoice/cli/infer_batch.py` · `cluster_samples_by_duration`
✓ Treino/fine-tuning distribuído via HuggingFace Accelerate, incluindo LoRA — `omnivoice/cli/train.py` · `OmniTrainer`
✓ Mesclagem de adaptador LoRA no modelo base para checkpoint autossuficiente — `omnivoice/cli/merge_lora.py` · `load_lora_adapter`
✓ Collators de treino com padding e sequence packing para atenção bidirecional (objetivo de difusão mascarada) — `omnivoice/data/collator.py` · `PackingDataCollator`
✓ Agrupamento por duração de áudio em buckets para datasets streaming — `omnivoice/data/batching.py` · `StreamLengthGroupDataset`
✓ Avaliação de voz: similaridade de locutor (ECAPA-TDNN/WavLM), MOS (UTMOS) e WER em benchmarks como Seed-TTS e FLEURS — `omnivoice/eval/speaker_similarity/sim.py` · `sim`

### llcoolblaze/claude-boris — descartar

- Código: 55 arquivos, 14 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F14.1 (trait de governança), 14.8 (livro de evidências/API), 37.2 (ZYLOS.md/AGENTS.md), 37.12-37.13 (skills e subagentes declarados em arquivo), 37.4 (modos de permissão nomeados), 34.5 (investigador de CI) já cobrem as ideias com implementação real em Rust

✓ O repositório inteiro são 55 arquivos com ~14 KB, sendo o único código um script shell de instalação que apenas escreve arquivos .md via heredoc — `install.sh` · `set -e`
✓ Define 14 'agentes' como arquivos Markdown com frontmatter name/description/tools, sem implementação, ex. o orquestrador master — `install.sh` · `boris`
✓ O agente de memória persistente apenas descreve ler/escrever arquivos .md em .claude/memory/, sem lógica de indexação ou recuperação — `install.sh` · `memory-bank`
✓ O agente de segurança só delega a comandos npm/audit e varredura textual, sem implementação própria — `install.sh` · `security-auditor`
✓ O sistema de modos restringe ferramentas por modo (architect read-only, code completo etc.) como texto de prompt, não como enforcement de código — `install.sh` · `mode-controller`
✓ 18 'comandos' são slash commands com interpolação de shell (!`git status`) que o próprio Claude Code executa, sem lógica própria — `install.sh` · `ci-loop`
✓ O log de auditoria é um agente prompt-only descrito para conformidade SOC 2/ISO 27001, sem gravação real implementada no repositório — `install.sh` · `audit-logger`

### m1k1o/neko — descartar

- Código: 787 arquivos, 28 KB; linguagens: go 138 arq., tsx 44 arq., ts 42 arq., sh 15 arq., c 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente TypeScript exporta um núcleo de conexão ao servidor (NekoClient, transportes WebRTC e WebSocket) separado da GUI, utilizável de qualquer framework — `client/core/src/index.ts` · `NekoClient`
✓ Transporte WebRTC do cliente com detecção de suporte no navegador — `client/core/src/transport/webrtc.ts` · `WebRTCTransport`
✓ Entrada de teclado/mouse remotos via DataChannel do WebRTC — `client/core/src/input/datachannel.ts` · `DataChannelInput`
✓ Sistema de plugins do cliente com slots de GUI (side.tab, header.item, member.menu) e despacho de eventos por prefixo de mensagem — `client/src/plugins/index.ts` · `registerSlot`
✓ Estado da GUI em zustand com configurações do visualizador persistidas e limites de sala (login/controle) — `client/src/state/app.ts` · `createAppStore`
✓ i18n com i18next, carregamento sob demanda por idioma via import.meta.glob e detecção do idioma do navegador — `client/src/i18n/index.ts` · `initI18n`
✓ Ferramenta em Go que concatena Dockerfiles multi-stage reescrita caminhos de contexto e prefixando ARGs — `utils/docker/main.go` · `ProcessDockerfile`
✓ Servidor Go com CLI via cobra (cmd.Execute) e logging zerolog — `server/cmd/neko/main.go` · `Execute`

### mcp-fortress/mcp-fortress — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas Markdown, JSON de marketplace e um site estático (docs/index.html, styles.css, script.js), sem nenhum arquivo de código-fonte — `docs/index.html` · `não há símbolos de código`
✗ O resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' nos trechos centrais — `README.md` · `não há símbolos de código`
✗ O repositório é um plugin Claude Code (skill + marketplace), não uma biblioteca Rust — `claude-code-skill/skills/mcp-fortress/SKILL.md` · `não há símbolos de código`
✗ Os arquivos centrais são relatórios de segurança em Markdown (MCP_SECURITY_REPORT, MCP_TOOL_SECURITY_TESTS, POSTMARK_MCP_ANALYSIS), não implementação — `MCP_SECURITY_REPORT.md` · `não há símbolos de código`

### microsoft/omniparser — descartar

- Código: 78 arquivos, 84 KB; linguagens: py 27 arq., sh 6 arq., ps1 3 arq.; licença detectada: LICENSE: Attribution 4.0 International  (modelo: Attribution 4.0 International (CC-BY-4.0))
- Serve ao zylos: nada
- Já no plano: não

✓ Detecta ícones de GUI com detector YOLOv9 TorchScript baixado do HuggingFace, com preprocessamento e NMS próprios — `util/yolov9.py` · `YOLOv9Detector`
✓ Classe que encapsula o pipeline de parsing de tela: YOLO para ícones + OCR + modelo de legenda (Florence-2/BLIP-2), retornando imagem anotada e conteúdo estruturado — `util/omniparser.py` · `Omniparser`
✓ Filtra caixas delimitadoras sobrepostas (IoU) mesclando detecções de YOLO e OCR — `util/utils.py` · `remove_overlap_new`
✓ Anotação visual de detecções com rótulos numerados, com posicionamento automático de rótulos para evitar sobreposição — `util/box_annotator.py` · `BoxAnnotator`
✓ Agente de computer-use com laço de amostragem integrado a Gradio, suportando provedores OpenAI/Anthropic/Bedrock/Vertex — `omnitool/gradio/app.py` · `sampling_loop_sync`
✓ Servidor Flask dentro da VM Windows que executa comandos shell arbitrários via JSON sem verificação de segurança (explicitamente marcado como perigoso) — `omnitool/omnibox/vm/win11setup/setupscripts/server/main.py` · `execute_anything`
✓ Benchmark de grounding que envia screenshot + lista de bboxes ao GPT-4o e extrai o ID da caixa a clicar — `eval/ss_pro_gpt4o_omniv2.py` · `GPT4XModel`
✓ Demo Gradio standalone do parser de tela com thresholds ajustáveis de box/IoU e OCR PaddleOCR/EasyOCR — `gradio_demo.py` · `get_som_labeled_img`

### microsoft/playwright-mcp — descartar

- Código: 44 arquivos, 21 KB; linguagens: js 4 arq., sh 2 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Como código, nada — não há implementação de servidor MCP, ferramentas de navegador ou sandbox neste repositório. Como produto, o binário @playwright/mcp poderia ser consumido pelo zylos como um servidor MCP externo de automação de navegador (o plano já cobre clientes MCP nos itens 27.x/37.16), mas isso não exige garimpar este código.
- Já no plano: F27 (27.1-27.6: servidor/núcleo MCP), 37.16 (cliente MCP completo), 32.9 (integridade de servidores MCP); automação de navegador não é foco do plano

✓ O ponto de entrada é um wrapper que só decora um comando de CLI importado de dentro do playwright-core, sem implementação local de ferramentas ou transporte — `cli.js` · `decorateMCPCommand`
✓ A biblioteca exporta uma única função de conexão vinda do bundle externo do playwright-core, confirmando que o servidor MCP não está neste repositório — `index.js` · `createConnection`
✓ Script de manutenção que sincroniza versão do Playwright, versão do Node no Dockerfile e copia config.d.ts do pacote upstream — `roll.js` · `copyConfig`
✓ Gerador de documentação que extrai ferramentas do bundle, valida capabilities desconhecidas e reescreve seções do README entre marcadores — `update-readme.js` · `formatToolForReadme`
✓ Testes e2e do protocolo MCP por navegador, com projeto condicional de Chromium dentro de Docker via variável MCP_IN_DOCKER — `playwright.config.ts` · `defineConfig`
✓ Script de build de imagem Docker multi-arquitetura (amd64/arm64) com retry para instabilidade de QEMU no arm64 — `utils/docker/build.sh` · `MAX_ATTEMPTS`
✓ Publicação de imagens com tags stable/canary, manifesto multi-arch e anotação de fim de vida via oras — `utils/docker/publish_docker.sh` · `attach_eol_manifest`

### microsoft/vibevoice — descartar

- Código: 111 arquivos, 113 KB; linguagens: py 41 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — na prática seria no máximo referência de design (buffer de janela deslizante no streaming ASR), mas o zylos é Rust sem componente de voz no plano e o código é PyTorch pesado em GPU.
- Já no plano: não

✓ Serviço de TTS em streaming que gera áudio em chunks por WebSocket com FastAPI, via thread em segundo plano e AudioStreamer — `demo/web/app.py` · `StreamingTTSService`
✓ Streaming de áudio token a token implementado como streamer customizado acoplado ao generate do transformers — `vibevoice/modular/streamer.py` · `AudioStreamer`
✓ Cabeça de difusão modular para sintetizar fala com scheduler DPM-Solver próprio — `vibevoice/schedule/dpm_solver.py` · `dpm_solver`
✓ ASR em streaming que transcreve por janela deslizante com chunk_frames/lookahead_frames e buffer consumido (não indexado) para limitar memória em gravações longas — `demo/vibevoice_asr_streaming_fastapi_demo.py` · `transcribe_window`
✓ Plugin vLLM expondo o modelo de ASR em streaming como servidor API com testes de API e recuperação automática — `vllm_plugin/asr_streaming_server.py` · `asr_streaming_server`
✓ Pipeline de inferência batch de ASR com comparação batch vs. single e métricas de tokens/RTF — `demo/vibevoice_asr_inference_from_file.py` · `VibeVoiceASRBatchInference`
✓ Demo Gradio de ASR com hotwords/context_info e suporte opcional a liger-kernel para Qwen2 — `demo/vibevoice_asr_gradio_demo.py` · `VibeVoiceASRInference`
✓ Inferência de TTS em tempo real a partir de arquivo com pré-fill de voz a partir de .pt via torch.load weights_only — `demo/realtime_model_inference_from_file.py` · `VoiceMapper`

### modaic-ai/gepa-viz — descartar

- Código: 60 arquivos, 30 KB; linguagens: tsx 14 arq., ts 8 arq., py 5 arq., mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um visualizador do otimizador de prompts GEPA, não do laço de execução de agentes. No máximo inspiração visual para o rastro estilo LangSmith (23.9), mas os mecanismos (SSE, snapshot JSON) já existem no gateway/cockpit do zylos.
- Já no plano: 23.9 (rastro visual estilo LangSmith) e 30.7 cobrem a visualização de rastro/grafo de execuções; visualização de otimização de prompts não existe no plano, mas também não faz falta

✓ CLI Python com dois subcomandos: `serve` abre um dashboard estático a partir de um run.json em disco e `live` sobe um servidor que produtores remotos alimentam via /ingest — `python/src/gepa_viz/cli.py` · `serve`
✓ Servidor HTTP embutido com duas modalidades (estática e live) que serve o SPA empacotado, /run.json, /config.json e /events — `python/src/gepa_viz/server.py` · `make_server`
✓ Classe Hub faz fan-out thread-safe do snapshot completo do run para filas de clientes SSE, guardando o último estado para quem conecta tarde — `python/src/gepa_viz/server.py` · `Hub`
✓ Rota POST /ingest aceita um snapshot JSON empurrado por um produtor remoto e publica no hub (só em modo live) — `python/src/gepa_viz/server.py` · `do_POST`
✓ Componente React renderiza o grafo de candidatos (arestas de reflexão, rejeitados tracejados, máscara de Pareto) com d3-force, zoom e tooltips de feedback — `client/packages/react/src/components/Graph.tsx` · `Graph`
✓ Helpers de dados do cliente: busca do run.json, teste de candidato melhorado e máscara de Pareto por predição — `client/packages/react/src/lib/run.ts` · `paretoMask`
✓ Biblioteca React exporta componentes (Donut, ParetoGrid, PromptDiff) e hooks de streaming (RunProvider, useRun) para reuso em outros apps — `client/packages/react/src/index.ts` · `useRun`

### nazdridoy/kokoro-tts — descartar

- Código: 23 arquivos, 57 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que converte texto, EPUB e PDF em áudio usando o modelo Kokoro ONNX local — `kokoro_tts/__init__.py` · `check_required_files`
✓ Extração de texto de EPUB com ebooklib e BeautifulSoup — `kokoro_tts/__init__.py` · `extract_text_from_epub`
✓ Fatiamento de texto em pedaços por limite de caracteres respeitando frases — `kokoro_tts/__init__.py` · `chunk_text`
✓ Extração de capítulos de EPUB via metadados e TOC do ebooklib — `kokoro_tts/__init__.py` · `extract_chapters_from_epub`
✓ Validação e mistura de vozes com pesos normalizados via numpy — `kokoro_tts/__init__.py` · `validate_voice`
✓ Listagem de vozes e idiomas suportados lidos do modelo carregado — `kokoro_tts/__init__.py` · `list_available_voices`
✓ Spinner de progresso em thread com flag global de parada — `kokoro_tts/__init__.py` · `spinning_wheel`

### nexu-io/html-anything — descartar

- Código: 15455 arquivos, 78 KB; linguagens: js 1751 arq., ts 1474 arq., tsx 595 arq., mjs 89 arq., py 40 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada essencial: a fila serial de mutações com gate de confirmação e o empacotador com hash/manifesto são ideias finas, mas o plano já cobre aprovação (F15), integridade de plugins/skills com SHA-256 e OSV (32.9) e assinatura Ed25519 (35.4); o resto é produto Electron/TS fora do escopo Rust do zylos.
- Já no plano: 32.9, 35.4, F15, F17, 27.2/37.16

✓ Runtime de capacidades locais composto por cinco 'átomos' (detect, exec, install-component, credential, config) com fila serial de mutações e gate de confirmação com callback — `packages/local-atoms/index.ts` · `createLocalAtomsRuntime`
✓ Servidor de ponte loopback em 127.0.0.1 com allowlist de Origin por canal, token de sessão timing-safe, corpo JSON limitado a 64 KB e SSE — `packages/connect-script/server.ts` · `isOriginAllowed`
✓ CLI de conexão registra servidores MCP remotos em agentes CLI externos (codex, claude) via templates embutidos — `packages/connect-script/cli.ts` · `parseConnectCliArgs`
✓ Empacotador de pacotes de motion valida manifesto contra esquema próprio, rejeita caminhos não portáveis e colisões NFC, e verifica SHA-256 de cada arquivo — `packages/motion-package/index.mjs` · `inspectPackage`
✓ Motor de edição planeja movimentos de clipe de forma otimista contra uma composição HyperFrames antes de aplicar — `packages/edit-core/index.ts` · `planClipMove`
✓ Resolução de caminhos por plataforma com runner de shell de login injetável e testes determinísticos de dependências — `packages/local-atoms/path-resolver.ts` · `createPathResolver`
✓ Verificação de assinatura de código e verificações de publisher permitido na instalação de componentes e execução — `packages/local-atoms/index.ts` · `CodeSignatureVerifier`
✗ Shell Electron com registro de capacidades, guardas de IPC, armazenamento seguro de segredos e políticas de janela — `desktop/src/main-ipc.ts` · `ipc-guard (arquivo citado; provedor principal em main.ts) `

### opendcai/dataflow — descartar

- Código: 574 arquivos, 46 KB; linguagens: py 393 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Typer com detecção de modelos (adapter vs base) em diretório e bridge para chat via llamafactory-cli — `dataflow/cli.py` · `start_chat`
✓ Pipeline de avaliação que carrega modelos com vLLM, gera respostas e roda juiz (judge) por bench — `dataflow/cli_funcs/cli_eval.py` · `EvaluationPipeline`
✓ Serving local de LLM via vLLM com parâmetros de tensor parallel, temperatura e memória GPU — `dataflow/cli_funcs/cli_eval.py` · `LocalModelLLMServing_vllm`
✓ Storage em arquivos JSONL com cache por passo de pipeline — `dataflow/cli_funcs/cli_eval.py` · `FileStorage`
✓ Geração de respostas de benchmark usando ReasoningAnswerGenerator com prompt customizável — `dataflow/cli_funcs/cli_eval.py` · `ReasoningAnswerGenerator`
✓ Prompt tipado por template f-string com validação de campos faltantes (raise ou vazio) — `dataflow/statics/scaffold/{{cookiecutter.repo_name}}/{{cookiecutter.package_name}}/prompts/core.py` · `MyFormatStringPrompt`
✓ Scaffold de novos projetos via cookiecutter — `dataflow/cli_funcs/cli_init.py` · `init_repo_scaffold`
✓ Logging colorido estilo loguru com nível SUCCESS customizado e split stdout/stderr — `dataflow/logger.py` · `get_logger`

### petergyang/no-ai-slop — descartar

- Código: 14 arquivos, 4 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script único do repositório apenas valida o manifest JSON, empacota SKILL.md/eval.md/LICENSE em um ZIP e confere a integridade do pacote — `scripts/build_plugin.py` · `build_plugin`
✓ Validação de campos obrigatórios do manifest (name, version, skills, interface) e de prompts limitados a 3 entradas de 128 caracteres — `scripts/build_plugin.py` · `validate_source`
✓ Verificação de que os arquivos empacotados são byte a byte iguais aos canônicos — `scripts/build_plugin.py` · `validate_build`
✗ Conteúdo central do projeto é uma skill em Markdown (prompt), não código — `skills/no-ai-slop/SKILL.md` · `SKILL.md`
✗ Plugin declarado para Codex com configuração de agente OpenAI em YAML, não para Rust — `agents/openai.yaml` · `openai.yaml`
✗ CI apenas empacota/valida o plugin, sem testes de comportamento — `.github/workflows/plugin.yml` · `plugin.yml`

### petermost/sourcetrail — descartar

- Código: 2271 arquivos, 20 KB; linguagens: h 707 arq., cpp 530 arq., java 166 arq., sh 29 arq., hpp 4 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: Nada diretamente: é C++/Qt/GPL, e indexação de grafo de código já está coberta pela rodada F38 (codegraph) e pelo item 37.18 (LSP). No máximo, inspiração conceitual de separar indexador em processo com IPC.
- Já no plano: F38 (codegraph), 37.18

✓ CLI modo sem GUI que carrega projeto, pacotes de linguagem e indexa com tratamento de SIGINT/SIGTERM — `src/app/main.cpp` · `setupConsoleWindow`
✓ Indexador roda em processo separado e comunica-se por memória compartilhada/UUID de instância — `src/indexer/main.cpp` · `InterprocessIndexer`
✓ Grafo de símbolos em memória com nós, arestas tipadas (EDGE_MEMBER), cópia e remoção recursiva — `src/lib/data/graph/Graph.cpp` · `Graph::addNodeAndAllChildrenAsPlainCopy`
✓ Arquitetura de plugins de linguagem com módulos C++ e Java registrados em factory — `src/app/main.cpp` · `addLanguagePackages`
✓ Projeto de exemplo embutido para tutorial da GUI, não código do produto — `bin/app/user/projects/tutorial/src/main.cpp` · `start_tour`
✗ Testes de detecção de caminhos de include e parsing C++ com fixtures próprias — `bin/test/data/CxxIncludeProcessingTestSuite/test_header_search_path_detection_finds_path_inside_sub_directory/include/a.h` · `CxxIncludeProcessingTestSuite`

### ai/skyvern — indisponível

repositório inexistente ou privado

### iamzhihuix/skills-manage — indisponível

repositório inexistente ou privado

### phoenix-demo/security-skills-claude-code — indisponível

repositório inexistente ou privado

### project/docling — indisponível

repositório inexistente ou privado
