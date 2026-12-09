# Catálogo — lote 010

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 13 · descartar 43 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [smartcomputer-ai/agent-os](https://github.com/smartcomputer-ai/agent-os) | analisar a fundo | Código Rust real e denso: kernel event-sourced com journal/receipts/snapshot/shadow e sistema de schemas AIR com hashing canônico — mecanismos concretos que dialogam com itens do plano (recibos 35.1, regressão hermética 34.2, checkpoints 37.5) |
| 2 | [cloudflare/security-audit-skill](https://github.com/cloudflare/security-audit-skill) | garimpar | Validadores JSON endurecidos e um esquema de relatório de auditoria de segurança são mecanismos concretos e testados que se encaixam na verificação/paridade de segurança do plano, mas o restante é documentação de skill (markdown) sem código. |
| 3 | [codeabra/iai-personal-memory-engine](https://github.com/codeabra/iai-personal-memory-engine) | garimpar | Código real e robusto, mas núcleo é um host Python com módulos Rust embutidos via PyO3; só os kernels Rust (hipervetores, store ACID próprio, gate de paridade com fixtures douradas) são aproveitáveis, pois o motor de memória/RAG do zylos (F22) já cobre embeddings e índice vetorial. |
| 4 | [datalab-to/marker](https://github.com/datalab-to/marker) | garimpar | Código Python maduro de conversão de documentos (PDF/OCR/Markdown) com pipeline real de processadores e RAG multimodal potencial, mas é Python pesado com modelos VLM, não Rust; útil só como referência/ingestão de documentos. |
| 5 | [datalab-to/surya](https://github.com/datalab-to/surya) | garimpar | OCR de documento com VLM e múltiplos backends (vllm/llamacpp/mlx) tem código real e mecanismos aproveitáveis para o RAG multimodal e provedores locais do zylos, mas é Python e fora do escopo central. |
| 6 | [gitlawb/openclaude](https://github.com/gitlawb/openclaude) | garimpar | Implementação TS/Node substancial de um CLI de agente tipo Claude Code (gRPC, permissões, skills, transporte), mas em TypeScript e com módulos centrais inertes; mecanismos pontuais podem inspirar itens do plano, que já cobre quase tudo. |
| 7 | [mervinpraison/praisonai](https://github.com/mervinpraison/praisonai) | garimpar | Código Python real e maduro (monorepo com CLI headless, browser agent, aprovação, SSE), mas em Python/TypeScript — serve como referência de design, não de código direto para o Rust do zylos. |
| 8 | [najmuzzaman-mohammad/gawkbot](https://github.com/najmuzzaman-mohammad/gawkbot) | garimpar | Código real e maduro (Go + TS + Swift) de orquestrador multiagente com broker de tarefas, revisão por pares entre bots e MCP, mas quase tudo que interessa já é coberto pelas fases F15/F21/F22/F27/F31 do plano. |
| 9 | [openlair/dr-claw](https://github.com/openlair/dr-claw) | garimpar | Gateway multi-provedor em Node com desktop Electron e ingestão de sessões locais de outras CLIs é código real, mas quase tudo que interessa ao zylos já está coberto pelo plano; o mecanismo de descoberta/vigia de pastas de sessões de provedores é o único gancho reaproveitável |
| 10 | [otodock/oto-dock](https://github.com/otodock/oto-dock) | garimpar | Plataforma real e madura de agentes (proxy gateway Python, CLI de Claude Code/Codex, satélite em máquina remota, rig de testes E2E) que pode render mecanismos pontuais, mas é Python/TS (não Rust) e o grosso já está coberto pelo plano. |
| 11 | [phyagentos/phyagentos-core](https://github.com/phyagentos/phyagentos-core) | garimpar | Código Python real e testado (memória com recibos idempotentes, verificação semântica, skills, canais), mas é outra linguagem/pilha que o zylos (Rust); vale só para garimpar ideias de design já parcialmente cobertas pelo plano. |
| 12 | [rightnow-ai/openfang](https://github.com/rightnow-ai/openfang) | garimpar | Código Rust real e extenso de plataforma de agentes (kernel, 40 canais, CLI, desktop Tauri, aprovações, vault) com mecanismos concretos reutilizáveis, mas amplo e concorrente ao zylos; vale extrair peças específicas, não adotar o todo. |
| 13 | [use-agent-os/agent-os](https://github.com/use-agent-os/agent-os) | garimpar | Código Python/TypeScript real e maduro (runtime de agentes, gateway, ACP, MCP, desktop), mas em Python — útil como referência de mecanismos, não como código reaproveitável direto no Rust do zylos. |
| 14 | [zhou-shilin/aether](https://github.com/zhou-shilin/aether) | garimpar | App Android de agente de IA em Kotlin/TypeScript com código real e denso (runtime Alpine proot, execução de ferramentas, memória de agente, MCP com OAuth), mas Kotlin/TS — só partes conceituais e o adaptador MCP servem de referência ao zylos Rust. |
| 15 | [0xsp-srd/aether](https://github.com/0xsp-srd/aether) | descartar | Ferramenta forense de memória Windows em Zig (caça a C2/shellcode), sem qualquer relação com memória/RAG de agentes de IA e em linguagem diferente do ecossistema Rust do zylos. |
| 16 | [andrisgauracs/needle-2-esp32](https://github.com/andrisgauracs/needle-2-esp32) | descartar | Engine C em C para ESP32-S3 rodando um LLM quantizado localmente com tool calling por gramática; não é memória/RAG nem tem código Rust reaproveitável ao zylos. |
| 17 | [capy-ui/capy](https://github.com/capy-ui/capy) | descartar | Biblioteca GUI em Zig real e bem escrita, mas sem qualquer relação com agentes de IA e em linguagem que o zylos (Rust/Leptos/Tauri) não pode reaproveitar. |
| 18 | [danielmiessler/lifeos](https://github.com/danielmiessler/lifeos) | descartar | Sistema pessoal de life-management em TypeScript/Bun sobre o Claude Code (skill/hooks/scripts), sem gateway de modelos, execução sandboxada, MCP/ACP ou qualquer mecanismo Rust reaproveitável pelo zylos. |
| 19 | [diwenne/openreply](https://github.com/diwenne/openreply) | descartar | SaaS Next.js de automação de DM do Instagram (alternativa ao ManyChat) sem nenhum mecanismo reaproveitável para agentes de IA, gateway de modelos, MCP real, RAG ou coordenação de agentes. |
| 20 | [google/artemis](https://github.com/google/artemis) | descartar | Agente Python de automação de UI em Android (ADB/Gemini) muito específico de dispositivo móvel; arquitetura interessante mas dominio e linguagem não se encaixam no zylos Rust. |
| 21 | [google/skills](https://github.com/google/skills) | descartar | É um catálogo de skills/plugins em Markdown com alguns scripts Python pontuais de APIs Google; nada de mecanismo reaproveitável em Rust que o plano não cubra. |
| 22 | [googlecloudplatform/aether](https://github.com/googlecloudplatform/aether) | descartar | É um compilador de linguagem própria (AetherScript) com backend LLVM, sem relação com agentes de IA; módulos centrais como codegen são placeholders e a concorrência é análise semântica de stubs, nada reaproveitável ao plano. |
| 23 | [gszhangwei/open-spdd](https://github.com/gszhangwei/open-spdd) | descartar | CLI em Go apenas para detectar ferramentas de IA e instalar arquivos Markdown de templates de prompt/comandos; código real mas sem mecanismo aproveitável pelo zylos. |
| 24 | [imbad0202/academic-research-skills](https://github.com/imbad0202/academic-research-skills) | descartar | Coleção de skills/prompts em Markdown para Claude Code (pesquisa acadêmica) com alguns scripts Python utilitários, sem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 25 | [imbad0202/academic-research-skills-codex](https://github.com/imbad0202/academic-research-skills-codex) | descartar | É essencialmente um pacote de skills de pesquisa acadêmica em Markdown/Python para Claude Code/Codex, sem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 26 | [imelonart/ai-playbook](https://github.com/imelonart/ai-playbook) | descartar | Coleção de POVs e notas em Python com tutoriais padrão de LangChain/OpenAI, sem mecanismo novo ou reaproveitável em Rust para o zylos. |
| 27 | [irisx-ai/iris-ai](https://github.com/irisx-ai/iris-ai) | descartar | Casca de Electron/React com UI de sistema e nenhum mecanismo de agente real: a ponte IPC expõe apenas um objeto vazio e as estatísticas são parcialmente inventadas com Math.random. |
| 28 | [kakaobrain/solvent](https://github.com/kakaobrain/solvent) | descartar | Framework Python de previsão de estrutura de proteínas (AlphaFold/IgFold), sem qualquer relação com agentes de IA, gateway de modelos, MCP, sandbox ou cockpit; nada aproveitável ao zylos. |
| 29 | [karpathy/arxiv-sanity-lite](https://github.com/karpathy/arxiv-sanity-lite) | descartar | Projeto Python autocontido de recomendação de artigos do arXiv (TF-IDF+SVM, Flask, e-mails), sem mecanismo reaproveitável para agentes de IA em Rust nem coberto pelo plano. |
| 30 | [karpathy/arxiv-sanity-preserver](https://github.com/karpathy/arxiv-sanity-preserver) | descartar | Pipeline Python legado de ingestão e recomendação de papers do arXiv (TF-IDF + SVM por usuário); código real, mas em scripts avulsos sem nada que o plano do zylos não cubra melhor em Rust. |
| 31 | [karpathy/convnetjs](https://github.com/karpathy/convnetjs) | descartar | Biblioteca JavaScript de redes neurais convolucionais para navegador, sem qualquer relação com agentes de IA, gateway, ferramentas ou coordenação; o plano já cobre embeddings locais via ONNX (F22.1). |
| 32 | [karpathy/eigenlibsvm](https://github.com/karpathy/eigenlibsvm) | descartar | C++ antigo (2012) de SVM binário com libsvm/Eigen, sem licença no repositório e sem relação com agentes de IA em Rust do zylos. |
| 33 | [karpathy/jobs](https://github.com/karpathy/jobs) | descartar | Pipeline pontual de ciência de dados (raspar BLS, pontuar exposição a IA com LLM, gerar site) sem mecanismo reaproveitável para agentes; é dado/relatório, não infraestrutura. |
| 34 | [karpathy/lifejs](https://github.com/karpathy/lifejs) | descartar | Simulador de evolução (vida artificial) em JavaScript puro para navegador, sem qualquer relação com agentes de IA, gateway de modelos ou qualquer parte do zylos. |
| 35 | [karpathy/paper-notes](https://github.com/karpathy/paper-notes) | descartar | Repositório sem nenhum código (22 arquivos, 0 bytes de código): só notas em Markdown e capturas de tela de leituras de artigos de 2016, nada reaproveitável ao zylos. |
| 36 | [karpathy/random-forest-matlab](https://github.com/karpathy/random-forest-matlab) | descartar | O resumo não contém nenhum trecho de código real (0 bytes de código, nenhum conteúdo de arquivo), apenas a árvore de nomes de arquivos MATLAB, e o domínio (floresta aleatória/SVM em MATLAB) não tem relação com o zylos. |
| 37 | [karpathy/recurrentjs](https://github.com/karpathy/recurrentjs) | descartar | Biblioteca didática de RNN/LSTM em JavaScript puro, sem licença e sem relação com os agentes, gateway ou infraestrutura Rust do zylos. |
| 38 | [karpathy/reinforcejs](https://github.com/karpathy/reinforcejs) | descartar | Biblioteca didática de aprendizado por reforço em JavaScript de 2015 (gridworld/puckworld), sem relação com agentes de IA, gateway de modelos, MCP, RAG ou qualquer componente do zylos; além disso não há arquivo de licença. |
| 39 | [karpathy/rendergit](https://github.com/karpathy/rendergit) | descartar | Script Python de ~17 KB que achata um repositório em uma página HTML estática (com modo CXML para LLM); é ferramenta de triagem manual, sem mecanismo reaproveitável ao Rust do zylos e sem licença declarada. |
| 40 | [karpathy/researchpooler](https://github.com/karpathy/researchpooler) | descartar | Python 2 arcaico (2012) para baixar e indexar PDFs de NIPS com bag-of-words; sem licença, sem relação com Rust/agentes do zylos |
| 41 | [karpathy/scholaroctopus](https://github.com/karpathy/scholaroctopus) | descartar | Não há código real: apenas README, um HTML de renderização e bibliotecas de terceiros (D3, jQuery), sem licença e sem nenhum mecanismo reaproveitável. |
| 42 | [karpathy/scriptsbots](https://github.com/karpathy/scriptsbots) | descartar | Simulador de vida artificial em C++/OpenGL (agentes biológicos evoluindo por mutação/crossover), sem relação com agentes de IA, gateways de modelos ou qualquer parte do zylos. |
| 43 | [liquidslr/system-design-notes](https://github.com/liquidslr/system-design-notes) | descartar | Repositório sem nenhum código: são só Markdowns de estudo de system design com imagens, nada executável ou reaproveitável. |
| 44 | [mrifqidaffaaditya/wa-akg](https://github.com/mrifqidaffaaditya/wa-akg) | descartar | Gateway de WhatsApp auto-hospedado em Next.js/Prisma (Baileys), sem relação com agentes de IA em Rust; categoria FERRAMENTAS_CLI estava errada desde a origem. |
| 45 | [playbooks-ai/playbooks](https://github.com/playbooks-ai/playbooks) | descartar | Framework Python real e maduro, mas é um runtime alternativo de agentes em Markdown/playbooks — o zylos já cobre orquestração, MCP, memória, code mode e coordenação nas fases próprias, e código Python não é reaproveitável em Rust. |
| 46 | [redhat-et/ripwire](https://github.com/redhat-et/ripwire) | descartar | Motor de contexto de código em C/C++ acompanhado de um enorme harness de benchmarks em Python/shell; não há componente Rust reaproveitável e o plano já cobre benchmarks, busca de código e inteligência de contexto. |
| 47 | [ruliana/ai-playbooks](https://github.com/ruliana/ai-playbooks) | descartar | Repositório só de documentação/prompts em Markdown (25 arquivos, zero bytes de código), sob licença Creative Commons, sem nenhum mecanismo executável reaproveitável para o zylos. |
| 48 | [scrapegraphai/scrapegraph-ai](https://github.com/scrapegraphai/scrapegraph-ai) | descartar | Apesar da categoria antiga MEMORIA_E_RAG, o código real é uma biblioteca Python/LangChain de web scraping baseada em grafos de nós LLM, sem memória/RAG persistente implementado no repositório, e o plano do zylos já cobre o que haveria de útil. |
| 49 | [sechak-ag/capptivo](https://github.com/sechak-ag/capptivo) | descartar | Capptivo é um app de gravação/edição de tela em Tauri+React (captura, anotação, zoom, legendas via Whisper, export GPU) — não é CLI de agentes de IA nem tem qualquer mecanismo de gateway, MCP, sandbox, memória ou coordenação de agentes; a categoria FERRAMENTAS_CLI estava errada. |
| 50 | [shadcn-labs/pdfcn](https://github.com/shadcn-labs/pdfcn) | descartar | É um site de documentação/registry de componentes PDF em React (Next.js), sem mecanismo reaproveitável para o núcleo Rust do zylos; os trechos centrais são gráficos SVG para PDF e docs MDX. |
| 51 | [skyvern-ai/skyvern](https://github.com/skyvern-ai/skyvern) | descartar | Automação de navegador por agente em Python/TypeScript sob AGPL — pilha incompatível com o zylos (Rust) e a licença impede reaproveitar código; o que valeria (fluxo de navegador gravado virando skill, sessão de navegador persistente) já está coberto pelo plano. |
| 52 | [skzl-ai/boris-cherny-claude-code-playbook](https://github.com/skzl-ai/boris-cherny-claude-code-playbook) | descartar | Não há código real: é um repositório de documentação/dicas em Markdown sobre o Claude Code, sem nenhum byte de código executável. |
| 53 | [snailsploit/claude-red](https://github.com/snailsploit/claude-red) | descartar | É uma biblioteca de ~85 SKILL.md ofensivos de segurança com três scripts Python de empacotamento/conversão; não há mecanismo executável de agentes aproveitável e o conteúdo é tutorial/documento, não código. |
| 54 | [stirling-tools/stirling-pdf](https://github.com/stirling-tools/stirling-pdf) | descartar | Projeto de manipulação de PDF (Java/Spring + frontend TS + engine Python) cuja parte de IA é específica de PDF; quase nada do mecanismo é reaproveitável pelo plano do zylos. |
| 55 | [tencent/teamai-cli](https://github.com/tencent/teamai-cli) | descartar | CLI TypeScript de times AI com motor de workflow e manutenção de conhecimento em git, vasto coberto pelo plano (F27/F31/F37) e sem mecanismo reaproveitável em Rust que o zylos ainda não tenha; além de massivamente orientado a docs/markdown. |
| 56 | [the-swarm-corporation/agentos](https://github.com/the-swarm-corporation/agentos) | descartar | SDK Python fino em cima da biblioteca swarms com poucos arquivos, sem orquestração própria, sem governança/sandbox/persistência e nada reaproveitável para um projeto Rust. |
| 57 | [tt-a1i/simplify-codebase](https://github.com/tt-a1i/simplify-codebase) | descartar | Ferramenta JS de visualização SVG (cleanup maps) para skill de limpeza de código; nada em Rust nem relacionado a agentes de IA, e é majoritariamente skill/docs com renderizador de diagramas. |

## Detalhe por repositório

### smartcomputer-ai/agent-os — analisar a fundo

- Código: 817 arquivos, 96 KB; linguagens: rs 379 arq., tsx 53 arq., ts 17 arq., sh 15 arq., py 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O kernel com journal/receipts/snapshot-replay e shadow runner é uma referência de implementação concreta para os recibos de execução (35.1), testes de regressão herméticos com fixtures (34.2) e checkpoints/rewind (37.5). O design de tool registry/perfil opt-in também informa 14.2 e 37.13. A avaliação por casos JSON com taxa mínima serve de modelo ao eval do RAG (22.6) e do coordenador (31.9).
- Já no plano: 35.1, 34.2, 34.4, 37.5, 14.2, 22.6, 31.9 — cobrem as ideias, mas não a implementação existente

✓ Serialização CBOR canônica (RFC 8949 determinística) com hash SHA-256 estável e prefixo 'sha256:', validada contra vetores de teste da spec — `crates/aos-cbor/src/lib.rs` · `to_canonical_cbor`
✓ Registro de ferramentas e perfis explicitamente opt-in: estado padrão é chat sem ferramentas, com presets locais por provedor (openai/anthropic) — `crates/aos-agent/src/lib.rs` · `local_coding_agent_tool_registry`
✓ Harness de avaliação de agente com casos JSON (ler/escrever/patch/grep), múltiplas execuções por caso e taxa mínima de aprovação que falha o CLI se abaixo do limiar — `crates/aos-agent-eval/src/main.rs` · `CaseRunSummary`
✓ Proc-macro que gera exportação JSON de schemas e workflows AIR a partir de structs Rust, validando opções obrigatórias (name, module, state, event) — `crates/aos-air-macros/src/lib.rs` · `aos_workflow`
✓ Modelo de dados AIR v2 com validação semântica e verificação de tipos de valores literais — `crates/aos-air-types/src/lib.rs` · `validate_manifest`
✓ Helpers de build/upload de mundos autorais: compilação de workflows, bundles com hash e patch de módulos placeholder — `crates/aos-authoring/src/lib.rs` · `build_bundle_from_local_world`
✓ CLI de nó com subcomandos (air, chat, profile, universe, world) e chat TUI com SSE, cache de blobs e seleção de provedor/modelo — `crates/aos-cli/src/main.rs` · `Command`
✓ Motor de avaliação de expressões determinístico para o modelo de valores do AIR — `crates/aos-air-exec/src/lib.rs` · `eval_expr`

### cloudflare/security-audit-skill — garimpar

- Código: 22 arquivos, 61 KB; linguagens: cjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os validadores endurecidos (limites, canonicalKey, sanitização de diagnóstico) servem de referência para o verificador independente (14.10), recibos de execução (35.1) e validação de findings de segurança/fuzzing (F26). O esquema de relatório com IDs de cobertura canônicos pode inspirar o livro de evidências do F14. A documentação de classes de ataque é material de referência para o modelo de ameaças (26.1).
- Já no plano: parcial: F26 (26.1, 26.2, 26.3) e 14.10/35.1 cobrem verificação e segurança, mas nenhum item prevê validador endurecido de JSON estilo coverage ledger

✓ Validador do livro de cobertura com limites conservadores de tamanho, profundidade e campos antes e depois do JSON.parse — `skills/security-audit/validate-coverage-ledger.cjs` · `preflightJsonText`
✓ Interpretador próprio de JSON Schema sem dependências externas para validar findings contra report-schema.json — `skills/security-audit/validate-findings.cjs` · `collectSchemaErrors`
✓ Especificação de relatório de auditoria com severidades rankadas de informational a critical — `skills/security-audit/validate-findings.cjs` · `SEVERITY_RANK`
✓ Chave canônica determinística com ordenação de chaves e teto de bytes para dedup de enum/uniqueItems — `skills/security-audit/validate-findings.cjs` · `canonicalKey`
✓ IDs de cobertura canônicos codificados por percent-encoding com verificação NFC — `skills/security-audit/validate-coverage-ledger.cjs` · `encodeCanonicalRef`
✓ Sanitização de diagnósticos contra caracteres de controle/invisíveis e nomes reservados do Windows — `skills/security-audit/validate-coverage-ledger.cjs` · `escapeUnsafeDiagnosticCharacters`
✓ Maior parte do repositório é documentação de skill em Markdown (checklists de auditoria), não código — `skills/security-audit/SKILL.md` · `SKILL.md`
✗ Testes dos validadores presentes no repositório — `skills/security-audit/validate-coverage-ledger.test.cjs` · `validate-coverage-ledger.test.cjs`

### codeabra/iai-personal-memory-engine — garimpar

- Código: 1873 arquivos, 26 KB; linguagens: py 386 arq., rs 109 arq., sh 25 arq., ts 9 arq., ps1 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os kernels de hipervetor e o gate de paridade com fixtures douradas poderiam inspirar/entrar no motor de memória local do F22 e no critério de paridade de stores; o padrão de memória em camadas (episódica/semântica/procedimental com consolidação) dialoga com o item 34.20. O store B-tree próprio não vale a pena frente ao sqlite-vec já planejado; o wrapper MCP é redundante com F27A. 
- Já no plano: F22 (22.1–22.5), 34.20, 32.6; parcialmente F27A para o servidor MCP

✓ Kernels Rust de computação hiperdimensional com três camadas de hipervetor (BSC para memória episódica, FHRR para semântica, VSA esparso para procedimental) e projeção SimHash congelada 384→10000, expostos ao Python via PyO3 — `crates/lilli-hd/src/lib.rs` · `register`
✓ Store embutido ACID feito à mão em Rust sem dependência de banco: pager, B-tree com custo de inserção pela altura da árvore, WAL para atomicidade em crash e codec de registros, com testes de recuperação após crash e proptest — `crates/lillibrain/src/lib.rs` · `Store`
✓ Motor de subconjunto SQL em Rust que rejeita no parse o que não suporta (joins, subqueries, CTEs, window functions) e promete paridade linha a linha com sqlite3 — `crates/lilliengine/src/lib.rs` · `EngineError`
✓ Harness de paridade que prova por fixtures douradas que os componentes Rust batem com a implementação de referência antes de qualquer adoção — `crates/lilli-parity/src/lib.rs` · `VerifyReport`
✓ Grafo de memória em Python com embeddings armazenados como buffer contíguo float32 (não lista boxed) para controlar RAM, cache de centralidade invalidado por mutação e travessia de dois saltos determinística com atribuição de origem e provência — `src/iai_mcp/graph.py` · `MemoryGraph`
✓ Pipeline de consolidação estilo sono (REM/SWS) que roda sobre o store como parte do ciclo de memória — `src/iai_mcp/lilli/cycle/orchestrator.py` · `SleepPipeline`
✓ Servidor MCP em TypeScript (SDK oficial, transporte stdio) com bridge para o núcleo Python, instruções de sistema com breakpoint de cache de prompt, detecção de daemon doente e auto-cura com heartbeat — `mcp-wrapper/src/index.ts` · `buildServer`
✗ Suite extensa de benchmarks reais de qualidade de recall (LongMemEval, LoCoMo, deriva de fatos pessoais, contrações longitudinais) com resultados versionados em JSON/CSV — `bench/longmemeval_blind.py` · `longmemeval_blind`

### datalab-to/marker — garimpar

- Código: 281 arquivos, 54 KB; linguagens: py 138 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com MODEL_LICENSE separada para os pesos/modelos — verificar antes de empacotar modelos))
- Serve ao zylos: Serviria como referência para o item 34.7 (RAG multimodal: pipeline de fatiamento de PDFs, tabelas e figuras ligadas à seção) e como fonte para ingestão de documentos do F22, idealmente chamado como processo externo (ferramenta/subprocesso) ou via servidor FastAPI dele, não portado para Rust. O design de blocos tipados do schema e a normalização de markdown também informam o fatiamento estrutural do item 22.4.
- Já no plano: 34.7 (RAG multimodal), 22.4 (fatiamento por estrutura), F22 (memória/RAG); não há fase que cubra conversão PDF→Markdown como ferramenta dedicada

✓ Servidor FastAPI com upload em streaming com teto de tamanho e validação de caminho dentro de diretório permitido (evita path traversal) — `marker/scripts/server.py` · `_validate_local_filepath`
✓ Conversor de PDF configurável por modo (no_ocr/fast/balanced/vllm) com backend OCR selecionável — `marker/scripts/server.py` · `_run_conversion_sync`
✓ Construtor de dicionário de modelos com quatro modos de inferência: OCR ONNX em processo (Indra) e VLM Surya — `marker/models.py` · `create_model_dict`
✓ Pipeline de processadores LLM para refinamento de tabelas, equações, fórmulas manuscritas e descrição de imagens — `marker/processors/llm/llm_table.py` · `LLMTableProcessor`
✓ Schema de documento com blocos tipados (tabela, equação, figura, citação, TOC) e agrupamentos — `marker/schema/document.py` · `Document`
✓ Harness de benchmark reproduzível com concorrência por processo e medição de throughput páginas/s contra servidor de inferência — `benchmarks/inference.py` · `_work`
✓ Normalização de saída markdown para pontuar em olmOCR-bench (LaTeX→Unicode, sub/sup, escape fora de math) — `benchmarks/postprocess.py` · `postprocess`
✓ Renderização para vários formatos de saída (markdown, JSON, HTML, chunks) — `marker/renderers/markdown.py` · `MarkdownRenderer`
✗ Providers de múltiplos formatos de entrada (PDF, EPUB, HTML, PowerPoint, planilha) com registro — `marker/providers/registry.py` · `registry`

### datalab-to/surya — garimpar

- Código: 112 arquivos, 19 KB; linguagens: py 42 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com MODEL_LICENSE separado para os pesos))
- Serve ao zylos: Pode servir de referência para o item 34.7 (RAG multimodal: pipeline de figuras/tabelas ligadas ao texto) e para o F28A (provedores locais: padrão de spawn/saúde de servidor llama.cpp/vLLM com porta livre e keep-alive). Os modelos GGUF oficiais e o padrão de settings por env são reutilizáveis como integração OCR no zylos-rag/zylos-rastreador.
- Já no plano: 34.7 (RAG multimodal), F28/F28A (provedores locais, detecção de hardware), F22 (memória/RAG); OCR em si não é coberto

✓ Pacote expõe preditores de OCR, layout e reconhecimento de tabelas com carregamento tardio — `surya/__init__.py` · `SuryaInferenceManager`
✓ Seleção e spawn de backends de inferência locais (vllm, llama.cpp, mlx) com porta livre e keep-alive configuráveis por ambiente — `surya/settings.py` · `Settings`
✓ Backend llama.cpp para servir o modelo GGUF localmente com slots paralelos e orçamento de KV-cache por slot — `surya/inference/backends/llamacpp.py` · `llamacpp`
✓ Heurística de página/região em branco combinando fração de pixels quase brancos e desvio padrão por canal — `surya/common/blank.py` · `is_blank_region`
✓ Caixa poligonal com validação de bbox, interseção, escala e margens — `surya/common/polygon.py` · `PolygonBox`
✓ Script CLI de OCR de texto sobre imagens/PDFs — `surya/scripts/ocr_text.py` · `ocr_text`
✓ Remoção de caixas duplicadas/contidas e expansão de bbox — `surya/common/util.py` · `clean_boxes`
✗ Empacotamento do repositório como skill (SKILL.md) para uso por agentes — `surya/skills/SKILL.md` · `SKILL.md`

### gitlawb/openclaude — garimpar

- Código: 3810 arquivos, 272 KB; linguagens: ts 2027 arq., tsx 592 arq., js 31 arq., mjs 5 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco diretamente: é TypeScript, e o zylos já planeja MCP, ACP, daemon, subagentes, skills e paridade com Claude Code (F27, F37). O protocolo gRPC de chat com permissões (action_required/prompt_id) e o transporte híbrido SSE/WebSocket podem servir de referência de design para 27.19/37.16 e para o F35/F38, mas não como código reaproveitável.
- Já no plano: F27 (MCP, ACP, agentes externos), F37 (37.14, 37.16, 37.19), F20 (daemon), F31 (coordenador); itens de transporte de streaming já cobertos por agui_api/eventos SSE

✓ Servidor gRPC duplex com streaming de texto, tool_result, permissão via canUseTool e sessões em memória com evicção (MAX_SESSIONS=1000) — `src/grpc/server.ts` · `GrpcServer`
✓ Motor de consulta que orquestra ferramentas, agentes embutidos e cache de estado de arquivo — `src/grpc/server.ts` · `QueryEngine`
✓ Modo assistente (KAIROS) é stub inerte: isAssistantMode sempre false e prompts vazios no build aberto — `src/assistant/index.ts` · `isAssistantMode`
✓ Daemon supervisor é stub inerte que resolve imediatamente sem supervisionar nada — `src/daemon/main.ts` · `daemonMain`
✓ Entrypoint CLI com importações dinâmicas para inicialização rápida, sessões em segundo plano e finalizador de registro — `src/entrypoints/cli.tsx` · `prepareBackgroundSessionFinalizer`
✓ Roteamento de processo em segundo plano por flag de marcador dedicada — `src/main.tsx` · `BACKGROUND_PROCESS_MARKER_FLAG`
✓ Camada de transporte CLI com SSE, WebSocket e transporte híbrido para streaming — `src/cli/transports/HybridTransport.ts` · `HybridTransport`
✗ Bridge de permissões callbacks entre UI e processo principal — `src/bridge/bridgePermissionCallbacks.ts` · `bridgePermissionCallbacks`

### mervinpraison/praisonai — garimpar

- Código: 7669 arquivos, 132 KB; linguagens: py 2173 arq., ts 485 arq., rs 88 arq., sh 24 arq., js 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referências de design, não código: o CLI headless com approval gate respondível e doctor comparando piso de versão é um bom modelo para o `zylos-cli doutor` (F17.8) e o modo sem tela (37.20); a detecção de doom loop e a normalização fuzzy de ações de navegador podem inspirar o 34.5 e o rastreador (34.6).
- Já no plano: Parcialmente: F17.8 (diagnóstico), 37.20 (modo sem tela), 34.5/34.6 (CI vermelho, leitura de sites), 15.x (aprovação já cobre o gate); o resto não

✓ CLI headless que dirige o motor do desktop via HTTP loopback: inicia o servidor, lê o porto do lockfile, valida /health com PROTOCOL_VERSION e responde approval_request em modo sem tela — `src/praisonai-desktop/cli.py` · `cmd_chat`
✓ Resposta estruturada do agente de navegador com detecção de erro, progresso de objetivo, blockers e normalização de ações que o LLM devolve em texto livre — `src/praisonai-browser/praisonai_browser/agent.py` · `normalize_action`
✓ Servidor WebSocket FastAPI com validação de Origin, exigência de token para bind não-loopback e rastreamento de conexões por sessão — `src/praisonai-browser/praisonai_browser/server.py` · `BrowserServer`
✓ Registro global de callbacks de aprovação para operações perigosas de ferramenta, com decisão por (função, argumentos, nível de risco) — `src/praisonai-agents/praisonaiagents/main.py` · `register_approval_callback`
✓ Callback de tool_call por thread via contextvars para não vazar entre agentes concorrentes — `src/praisonai-agents/praisonaiagents/main.py` · `_tool_call_override`
✓ Ring buffer limitado de logs de erro com trava de thread para evitar vazamento de memória — `src/praisonai-agents/praisonaiagents/main.py` · `error_logs`
✓ Comando doctor que compara a versão instalada contra o piso lido do provision.rs do shell Rust, e sai com erro se abaixo — `src/praisonai-desktop/cli.py` · `cmd_doctor`
✓ Tipos de callback de autonomia incluindo detecção de doom loop com ação de recuperação — `src/praisonai-agents/praisonaiagents/main.py` · `SUPPORTED_CALLBACK_TYPES`

### najmuzzaman-mohammad/gawkbot — garimpar

- Código: 3484 arquivos, 90 KB; linguagens: go 888 arq., tsx 562 arq., ts 355 arq., mjs 51 arq., sh 47 arq.; licença detectada: LICENSE: # License  (modelo: LICENSE presente mas não identificada (conteúdo '# License'), licença efetivamente indeterminada)
- Serve ao zylos: Pouco além do que o plano já prevê: as ideias de convergência de revisores com timeout, cascata de desbloqueio entre tarefas dependentes e o portão de aprovação para despacho externo são os únicos mecanismos que poderiam inspirar itens em F15/F31/F21. A base Go/TS/Swift não é reaproveitável no projeto Rust.
- Já no plano: F15 (15.2-15.7 aprovação), F21 (SOAR/webhook), F22 (memória/wiki), F27 (27.2/27.4 MCP de equipe e bots como ferramentas), F31 (31.1-31.6 coordenador de projetos), F34.3 (coordenação no mesmo repositório)

✓ CLI gawkbot roda broker de equipe com tarefas que transicionam de ciclo de vida (running→review→decision), atribuição de revisores e notas de revisão com severidade — `cmd/wuphf-seed/main.go` · `seedTutorial1`
✓ Cliente WebSocket para daemon externo (OpenClaw) com handshake, inscrição em sessões, envio de mensagens e detecção de gap de eventos com sequência — `cmd/wuphf-oc-probe/main.go` · `SessionsMessagesSubscribe`
✓ Portão de aprovação para despacho de payloads a consumidores (Slack, Drive, Notion) com checagem de esquema, bloqueios e modo de simulação — `cmd/review-bundle-handoff/main.go` · `buildApprovalGate`
✓ Bench de recuperação do wiki com portão de embarque (taxa de aprovação ≥85%) e backends plugáveis (sqlite, gbrain, memória) — `cmd/bench-slice-1/main.go` · `runner.Run`
✓ Migração de memória legada (GBrain) para wiki em Markdown com dry-run, limite e renomeação por colisão — `cmd/wuphf/memory.go` · `runMemoryMigrate`
✓ Avaliação de resultados em processo contra um 'office' sintético com checagens marcadas como lacunas conhecidas que viram guardas de regressão — `cmd/office-eval/main.go` · `RunOfficeEvals`
✓ Servidor MCP de equipe via stdio para os bots usarem como ferramentas, além de ponte MCP para o computador do bot — `cmd/wuphf/main.go` · `mcp-team`
✗ Pacote de agente em TypeScript com executor de ferramentas, runtime de ferramentas em worker sandbox e provisionamento do agente — `agent/src/executor.ts` · `toolRuntime`

### openlair/dr-claw — garimpar

- Código: 1348 arquivos, 184 KB; linguagens: tsx 122 arq., js 113 arq., ts 87 arq., py 73 arq., jsx 64 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: O mecanismo de vigia e indexação das pastas nativas de sessões de outras CLIs (Claude, Codex, Gemini) com filtro por extensão, debounce e deduplicação de snapshots poderia inspirar o 27.14/34.x (diagnóstico e importação de sessões externas). O token de sessão do desktop (segredo por lançamento trocado por JWT) é um padrão simples para o F19. O resto é paridade já planejada, em JavaScript, sem proveito direto para o núcleo Rust.
- Já no plano: F19 (desktop), F27 (27.1-27.7 MCP, 27.9-27.14 agentes externos/Claude/Codex), F28 (28.1-28.6 provedores locais), 34.14 (diagnóstico do doutor)

✓ Gateway Express/WebSocket que despacha sessões para múltiplos backends (Claude SDK, Codex, Cursor, Gemini, OpenRouter, GPU local) com ciclo completo iniciar/abortar/status por provedor — `server/index.js` · `queryLocalGPU`
✓ Vigia chokidar sobre as pastas nativas de sessões dos provedores (~/.claude/projects, ~/.codex/sessions etc.), filtrando por extensão (.jsonl, .db) e retransmitindo snapshots com debounce e assinatura para evitar broadcasts idênticos — `server/index.js` · `setupProjectsWatcher`
✓ App desktop Electron que gera o servidor local como processo filho, escolhe porta livre, espera /health e troca um segredo por lançamento por um JWT, sem tela de login — `electron/main.mjs` · `desktopSessionToken`
✓ Migração de dados legados no desktop (auth.db e raiz de workspaces antigos copiados para o caminho novo na primeira execução) — `electron/main.mjs` · `resolveSharedDatabasePath`
✓ Broadcast de progresso de descoberta de projetos para todos os clientes WebSocket conectados — `server/index.js` · `broadcastProgress`
✓ CLI própria com comandos start/chat/status/update, verificação de nova versão no npm e detecção do modo de instalação (git/npx/npm) — `server/cli.js` · `checkForUpdates`
✓ Tipos do frontend definem o catálogo de provedores de sessão como união literal ('claude'\|'cursor'\|'codex'\|'gemini'\|'openrouter'\|'local'\|'nano') com metadados por projeto — `src/types/app.ts` · `SessionProvider`
✓ Rotas MCP próprias (servidor e utilitários) plugadas no mesmo gateway — `server/index.js` · `mcpRoutes`

### otodock/oto-dock — garimpar

- Código: 4641 arquivos, 156 KB; linguagens: py 1239 arq., ts 329 arq., tsx 306 arq., sh 33 arq., swift 18 arq.; licença detectada: LICENSE: # Functional Source License, Version 1.1, ALv2 Future License  (modelo: FSL-1.1-M (Functional Source License 1.1 com conversão futura para Apache-2.0) — restrição de uso competitivo, exigir revisão antes de reaproveitar código)
- Serve ao zylos: Ideias pontuais: o rig E2E (quebrar/consertar o produto em cenários com relatório pass/fail) fortalece o item 34.2; a guarda de boot com rollback de atualização e o drift por hash vendado dialogam com 20.6 e 35.4; o par satélite/máquina remota remota dá referência para acesso fora da rede (F29/32.12). O núcleo de gateway/MCP/CLI de agentes externos já está coberto pelas fases F27 e F30.
- Já no plano: F27 (27.8-27.13 agentes externos/CLI, 27A MCP), 20.6 (atualização coordenada), 34.2 (rastro vira teste de regressão), 35.4 (assinatura/integridade), F29/32.12 (acesso remoto)

✓ Gateway multiagente com camadas de execução por CLI persistente de Claude Code (`claude -p` com resumo de sessão e hooks de permissão), Codex e LLM direto, com formato unificado de eventos (tool_start, tool_end, done) — `proxy/app.py` · `_BoundedWebSocketProtocol`
✓ Daemon satélite que se pareia com o servidor via WebSocket, com guarda de boot que detecta crash-loop de auto-atualização e faz rollback para `satellite.previous` antes de importar os subpacotes pesados — `satellite/__main__.py` · `_check_post_update_state`
✓ Verificação de drift por hash SHA-256 dos módulos vendados no satélite, abortando o boot se o código local divergir do hash gravado no proxy — `satellite/__main__.py` · `_verify_installer_drift`
✓ Runner E2E que opera a instalação como pessoa e como programa externo, com camadas scripted/live/claims, cenários que quebram e consertam o próprio produto, e relatório pass/fail — `rig/run.py` · `Context`
✓ Servidor de telefone sobre AudioSocket do Asterisk com pipeline VAD → STT → LLM → TTS por chamada, limites de conexões pendentes por peer e reserva para os PBX configurados — `phone/main.py` · `CallPipeline`
✓ Dashboard web/React com rotas por agente (chat, agendamentos, gatilhos, MCP, skills, conversas) e recuperação de chunk obsoleto no preload do Vite — `dashboard/src/App.tsx` · `NavigationGuard`
✓ Protocolo uvicorn customizado com prazo para cabeçalhos de requisição e limite de buffer de escrita de WebSocket com aborto de leitor travado — `proxy/app.py` · `_HeaderDeadlineProtocol`

### phyagentos/phyagentos-core — garimpar

- Código: 326 arquivos, 38 KB; linguagens: py 130 arq., sh 4 arq., ts 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de recibos duráveis idempotentes para consolidação de memória e a fronteira de corte por virada de usuário seriam úteis ao F22/F35.8 e ao 32.6 (curador de memória). O modelo de verificação semântica por objeto JSON reforça o 32.3/35.3 como referência de design. O resto (canais, bridge WhatsApp, frota de robôs, skills em Python) não se aproveita na pilha Rust.
- Já no plano: Parcialmente: F22 (22.5 memória do agente), 35.8 (contexto em 3 camadas), 32.6 (curador de memória), 32.3 (juiz por evidência), 37.12 (skills), 35.3 (catálogo de pedidos); recibos idempotentes aproximam-se de 32.4

✓ Runtime de skills com manifesto, catálogo, instalador e travas de execução — arquitetura de skills empacotadas — `PhyAgentOS/skill_runtime/manager.py` · `manifest`
✓ Pipeline de experiência do agente com análise, ativação, evolução e redação de dados sensíveis — `PhyAgentOS/agent/experience/redaction.py` · `redaction`
✗ Memória em duas camadas (MEMORY.md de fatos de longo prazo + HISTORY.md grepável) consolidada por LLM via ferramenta save_memory, com trancas por sessão e recibos duráveis em .consolidations que tornam retries idempotentes — `PhyAgentOS/agent/memory.py` · `MemoryStore._apply_receipt`
✗ Escolha de fronteira de consolidação por virada de usuário (nunca corta no meio de um turno) com offset durável em metadados da sessão — `PhyAgentOS/agent/memory.py` · `MemoryConsolidator.pick_consolidation_boundary`
✗ Verificação semântica stateless por modelo com temperatura 0 e timeout, exigindo resposta em objeto JSON — `PhyAgentOS/verification/engine.py` · `VerificationEngine.complete`
✗ Ferramenta única agent_mode para o próprio agente gerenciar modos/provedores (add, remove, update, list, switch) — `PhyAgentOS/agent/tools/agent.py` · `AgentModeTool.execute`
✗ Registro de embodimento compartilhado/frota: resolve workspaces, ENVIRONMENT.md e LESSONS.md por robô ou compartilhados a partir da config — `PhyAgentOS/embodiment_registry.py` · `EmbodimentRegistry.resolve_environment_path`
✗ Ponte WhatsApp em Node (Baileys) falando WebSocket com o backend Python, vinculada a 127.0.0.1 com handshake de token opcional — `bridge/src/server.ts` · `BridgeServer.start`

### rightnow-ai/openfang — garimpar

- Código: 538 arquivos, 350 KB; linguagens: rs 247 arq., py 6 arq., js 2 arq., ps1 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes; o metadado 'sem licença' está errado))
- Serve ao zylos: Referência para o roteador de canais com bindings por especificidade (F15.8/F22 canais), o padrão de servidor embutido no desktop Tauri (F19) e o rate limiter GCRA (F16.7). A lista de 40 canais mostra quais integrações valem priorizar. O restante (kernel monolítico, webchat próprio) é concorrente ao desenho do zylos.
- Já no plano: Parcialmente: 15.8 (canais), 16.7 (rate limit), 19.x (desktop Tauri) e 20.x (daemon) já cobrem os mecanismos equivalentes; nada do plano cobre o roteador por bindings com especificidade nem a lista ampla de canais

✓ Daemon HTTP axum que boota o kernel e registra rotas de agentes, sessões, mensagens em streaming, MCP servers por agente e saúde detalhada — `crates/openfang-api/src/server.rs` · `build_router`
✓ Embutimento do servidor+kernel dentro do app desktop Tauri, com desligamento gracioso e porta aleatória em loopback — `crates/openfang-desktop/src/server.rs` · `ServerHandle`
✓ Roteador de mensagens de canais para agentes com prioridade bindings > rota direta > padrão por usuário > padrão por canal > padrão global — `crates/openfang-channels/src/router.rs` · `AgentRouter`
✓ Camada com dezenas de integrações de mensageria (Telegram, Discord, Slack, Matrix, WhatsApp...) que normalizam para ChannelMessage — `crates/openfang-channels/src/lib.rs` · `ChannelMessage`
✓ CLI com subcomandos de daemon, aprovações, vault de credenciais, cron, triggers, TUI e modo MCP stdio — `crates/openfang-cli/src/main.rs` · `Commands`
✓ Notificações nativas do SO filtrando apenas eventos críticos do event bus (crash, cota, shutdown) — `crates/openfang-desktop/src/lib.rs` · `KernelState`
✓ Rate limiting GCRA e middleware de autenticação com aviso fail-closed quando sem api_key em bind não-loopback — `crates/openfang-api/src/rate_limiter.rs` · `create_rate_limiter`
✓ Kernel com scheduler, cron, metering de custo, capabilities e event_bus internos — `crates/openfang-kernel/src/kernel.rs` · `OpenFangKernel`

### use-agent-os/agent-os — garimpar

- Código: 4360 arquivos, 607 KB; linguagens: py 1007 arq., ts 412 arq., tsx 315 arq., sh 9 arq., mjs 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de design, não de código (Python/TS vs. Rust): a escalada de cancelamento do ACP, os estágios do TurnRunner, a política de failover/compaction e o contrato de readiness do gateway mapeiam em F27C (ACP), F14/F15 (governança/aprovação), F18 (gateway) e F19 (desktop). Alguns mecanismos (recibos de compaction durável, savings telemetry do router, guardas contra DNS rebinding) refinam itens existentes do plano.
- Já no plano: 27.15–27.28 (ACP), 27.1–27.6 (MCP servidor), F14/F15 (governança e aprovação), 18.5–18.8 (gateway), F19 (desktop), F30 (code mode não), 35.8 (compaction/contexto em camadas)

✓ Runtime ACP completo: spawn de harness por sessão, initialize/session/new, turnos com eventos normalizados, escada de cancelamento (session/cancel → SIGTERM → SIGKILL) e erros tipados (ACP_HARNESS_MISSING, ACP_SPAWN_FAILED etc.) — `src/agentos/acp/runtime.py` · `AcpRuntimeImpl`
✓ Laço de agente com máquina de estados explícita: política de tentativas (Retry/Failover/CompactThenRetry), guarda de repetição em stream, watchdog de progresso e verificação de tool_choice forçado — `src/agentos/engine/agent.py` · `run_agent_loop`
✓ TurnRunner como ponto único de convergência para Web UI, CLI e canais, com estágios de turno (InputStage, PromptAssemblerStage, StreamConsumerStage, TurnFinalizerStage) e telemetria de economia do router — `src/agentos/engine/runtime.py` · `TurnRunner`
✓ Gateway Starlette com middleware de segurança (LoopbackHostMiddleware contra DNS rebinding CVE-2026-53869, AuthGuard, SecurityHeadersMiddleware), health/ready/startupz e snapshots de circuit breaker por provedor — `src/agentos/gateway/app.py` · `create_gateway_app`
✓ Servidor MCP via FastMCP expondo ferramentas e recursos das sessões do AgentOS por uma ponte — `src/agentos/mcp_server/server.py` · `AgentOSMCPBridge`
✓ CLI Typer com sub-apps de memória (status/index/curated) que falam RPC com o gateway em execução, com superfície de aprovação local reivindicada no arranque — `src/agentos/cli/main.py` · `claim_local_approval_surface`
✓ App desktop Electron real com supervisor do gateway, proteção de vault (vault-kek), scrub de clipboard, quick-ask global e verificação biometrica — espelho do F19 do zylos, mas em Electron/TS — `desktop/src/main/gateway/supervisor.ts` · `supervisor`
✗ Compaction de contexto com lifecycle durável: recibos de flush, gatilho proativo por tamanho, recusa registrada quando compactar não vale — `src/agentos/engine/runtime.py` · `CompactionCoordinator`

### zhou-shilin/aether — garimpar

- Código: 860 arquivos, 367 KB; linguagens: kt 293 arq., ts 160 arq., swift 17 arq., mjs 6 arq., sh 3 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: A arquitetura de memória por escopo com defesa contra symlink e as ideias do adaptador MCP (descoberta de configs de hosts, fingerprint de ferramentas diretas, OAuth) iluminam os itens 37.13/37.16 e 27A do plano. O runtime Alpine proot é análogo conceptual ao executor WSL2 (17.6) como caso Android, não portável direto. Código majoritariamente Kotlin/TS, não reutilizável como crate Rust.
- Já no plano: 27A/27.16 (cliente MCP, OAuth), 37.13 (subagentes declarados com memória), 17.6 (executor alternativo), 22 (memória)

✓ Executor de ferramentas do agente em Kotlin com testes de roteamento de ferramentas de auto-gerenciamento — `app/src/main/java/com/zhousl/aether/data/AetherToolExecutor.kt` · `AetherToolExecutor`
✓ Runtime Linux Alpine embutido no Android via proot, com ferramentas de shell e filesystem do runtime — `app/src/main/java/com/zhousl/aether/runtime/AlpineRuntime.kt` · `AlpineRuntime`
✓ Roteador entre múltiplos runtimes de execução (Alpine, Termux, local) — `app/src/main/java/com/zhousl/aether/runtime/RuntimeRouter.kt` · `RuntimeRouter`
✓ Memória persistente de subagentes com escopos user/project/local, defesa contra symlink e travessia de caminho, índice MEMORY.md truncado a 200 linhas — `extensions/pi-subagents/src/memory.ts` · `resolveMemoryDir`
✓ Extensão MCP completa para agente de código: ferramentas diretas com prefixo por servidor, sincronização por fingerprint, OAuth por servidor, aprovação de ferramenta MCP — `extensions/pi-mcp-adapter/index.ts` · `syncDirectTools`
✓ CLI que descobre configurações MCP de hosts (Claude Code, Codex, Cursor, Windsurf, VS Code) e importa como fontes — `extensions/pi-mcp-adapter/cli.js` · `findAvailableImports`
✓ Subagentes autônomos estilo Claude Code com ferramentas Agent/get_subagent_result/steer_subagent, escopo de ferramentas e notificação estruturada em XML — `extensions/pi-subagents/src/index.ts` · `formatTaskNotification`
✓ API de extensões tipada com registro de superfícies, componentes, ações, interceptação de operações e armazenamento por extensão — `packages/extension-api/src/index.ts` · `AetherExtensionAPI`

### 0xsp-srd/aether — descartar

- Código: 23 arquivos, 139 KB; linguagens: zig 10 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de varredura de memória de processos com modos --scan, --dump, --read e --hunt para detectar IOCs e implantes — `src/main.zig` · `parseArgs`
✓ Percorre regiões de memória com VirtualQueryEx aplicando camadas L1-L5 de detecção (páginas privadas executáveis, hook prologue, diff com disco) — `src/memory.zig` · `walkAndScan`
✓ Detector de beaconing C2 que pontua conexões TCP por coeficiente de variação dos intervalos e presença em polls — `src/network_m.zig` · `computeBeaconScore`
✓ Saída de resultados em JSON com severidade, mapeamento MITRE e escaping manual — `src/output.zig` · `writeJsonResults`
✓ Habilita SeDebugPrivilege para inspecionar processos privilegiados — `src/privilege.zig` · `enableDebugPrivilege`
✓ Verificação de endereço inicial de threads classificando shellcode privado, módulos ocos e trampolines de spoof — `src/scanner.zig` · `ThreadStatus`
✗ Scanner de assinaturas com índice de primeiro byte para padrões ASCII e UTF-16LE carregados de arquivos JSON de regras — `src/scanner.zig` · `Scanner.buildIndex`

### andrisgauracs/needle-2-esp32 — descartar

- Código: 39 arquivos, 58 KB; linguagens: c 11 arq., h 6 arq., py 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de inferência em C lê pesos quantizados de um blob .cact mapeado em flash, com dequantização CQ por linha e GEMV — `host/nd_dump.c` · `nd_cq_dequant_row`
✓ Chamadas de ferramenta são geradas sob gramática compilada do esquema JSON, rejeitando nomes de ferramenta alucinados, enums inválidos e propriedades não declaradas — `host/nd_gtest.c` · `nd_gstate_byte`
✓ Prefixo constante do prompt (ferramentas) é pré-preenchido uma vez e reutilizado via snapshot/rewind do modelo — `esp32/needle_demo/main/main.c` · `prime_prefix`
✓ Paralelização GEMV dividindo linhas entre os dois núcleos com handshake de semáforos no FreeRTOS — `esp32/needle_demo/main/main.c` · `rows_dual_core`
✓ Despacho de chamadas geradas para tabela de ferramentas com leitura simplificada de argumentos, sem parser JSON completo — `esp32/needle_demo/main/main.c` · `dispatch_call`
✓ Validação do leitor C contra referência NumPy do formato .cact v3 (tag 0x05E12A83), com erro relativo de dequantização e GEMV — `tools/check_engine.py` · `dequant`
✓ Validação do tokenizador C contra SentencePiece do HF, id por id, incluindo marcadores de chat — `tools/check_tokenizer.py` · `c_encode`
✓ Probe de hardware para LED WS2812 e PSRAM no ESP32-S3 — `esp32/led_probe/main/main.c` · `ws2812_set`

### capy-ui/capy — descartar

- Código: 517 arquivos, 34 KB; linguagens: zig 104 arq., java 2 arq., js 2 arq., c 1 arq., h 1 arq.; licença detectada: MPL-2.0 (modelo: MPL-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Toolkit de UI multiplataforma em Zig com componentes (Button, TextArea, Tabs, Slider) e seleção de backend por sistema operacional via switch de builtin.os — `src/capy.zig` · `Button`
✓ Backends concretos por plataforma: win32 (GDI+), GTK, macOS AppKit, WASM e Android, cada um com implementação própria dos widgets — `src/backend.zig` · `DrawContext`
✓ API C estável exportando funções como capy_init, capy_window_init e capy_button_new para uso da biblioteca a partir de C — `src/c_api.zig` · `capy_window_init`
✓ Sistema de assets por URI que resolve esquemas asset://, file:// e http(s):// com AssetHandle unificado de leitura — `src/assets.zig` · `AssetHandle`
✓ Controller de animação com callbacks por frame e remoção de átomos animados encerrados — `src/AnimationController.zig` · `AnimationController`
✓ Áudio de baixo nível com AudioGenerator e callback de escrita por canal a 44100 Hz — `src/audio.zig` · `AudioGenerator`
✓ Testes de backend incluindo fuzzing de TextField e Button via std.testing.fuzz — `src/backend.zig` · `fuzzTextField`

### danielmiessler/lifeos — descartar

- Código: 4296 arquivos, 109 KB; linguagens: ts 1659 arq., tsx 171 arq., sh 18 arq., js 7 arq., mjs 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de julgamento via API do Cloudflare Workers AI com tipos de pergunta/senha (noul, choice, score) e redação de segredos antes do envio — `LifeOS/install/LIFEOS/ASSAY/Engine.ts` · `redactForEngine`
✓ Daemon cron em Bun que carrega PULSE.toml, valida expressões cron e expande variáveis de ambiente — `LifeOS/install/LIFEOS/PULSE/lib.ts` · `parseConfigToml`
✓ Roteador de agentes que resolve modelos por tier/vendor a partir de registro estático e aponta drift de pinos — `LifeOS/install/LIFEOS/ROUTER/Router.ts` · `routeOf`
✓ Router de findings que registra achados como issues no GitHub via CLI gh com idempotência por marcador — `LifeOS/install/LIFEOS/SOCRATES/Router.ts` · `planRoutes`
✓ Registro de estado append-only com selo, backup offsite e leitura incremental por cursor de consumidor — `LifeOS/install/LIFEOS/STATVS/index.ts` · `writeEvent`
✓ Dashboard Electron com views isoladas (contextIsolation, sandbox, sem nodeIntegration) — `LifeOS/install/LIFEOS/PULSE/Dashboard/main.ts` · `recoverView`
✓ Fachada RES com registro fechado de tipos, escrita controlada e resolução de aliases — `LifeOS/install/LIFEOS/CENSVS/index.ts` · `mint`
✓ Comparação entre ledger ao vivo e record RES de execuções de workflow dentro de janela temporal — `LifeOS/install/LIFEOS/CENSVS/live/run.ts` · `runSource`

### diwenne/openreply — descartar

- Código: 307 arquivos, 32 KB; linguagens: ts 99 arq., tsx 70 arq., mjs 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Automação Instagram: responde DM privado quando alguém comenta palavra-chave, via API oficial do Meta — `app/page.tsx` · `Home`
✓ Catálogos i18n tipados com verificação de chave faltante em tempo de compilação para en/pt-BR/ru/es/zh-TW — `lib/i18n/index.ts` · `createI18n`
✓ Autenticação por magic link (Resend ou SMTP próprio) com adapter Prisma e criação automática de workspace — `lib/auth.ts` · `authConfig`
✓ Hash de IP com salt e token HMAC para deduplicar cliques de destinatário em links rastreados — `lib/tracking/server.ts` · `hashRecipientId`
✓ Cache stale-while-revalidate em sessionStorage para chamadas lentas da API do Instagram — `lib/client-cache.ts` · `readCache`
✓ Manifest PWA standalone para checar campanhas pelo celular — `app/manifest.ts` · `manifest`
✓ Suíte de testes cobrindo worker de DM, reconciliação de comentários, rate limiter e OAuth — domínio todo é Instagram/marketing — `__tests__/dm-worker.test.ts` · `dm-worker`

### google/artemis — descartar

- Código: 817 arquivos, 135 KB; linguagens: py 324 arq., ts 28 arq., java 9 arq., sh 7 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco: é Python, focado em Android/ADB. Apenas conceitos (níveis de verificação em presets, replay de traces com eventos intercalados, comitê de debate) servem de inspiração para F14/F23, já cobertos pelo plano.
- Já no plano: F14 (governança/livro de evidências), 23.9 (rastro visual estilo LangSmith), 34.11 (conselho multiprovedor), 32.3 (juiz de objetivo por evidência)

✓ Servidor MCP stdio/SSE com FastMCP que registra ferramentas e gerencia um serviço 'awake' em thread separada — `mcp_server/server.py` · `main`
✓ Console admin FastAPI com ciclo de vida completo: fila de tarefas, locks de dispositivo, recuperação de sessões órfãs e encerramento limpo de workers — `apps/admin_console/server.py` · `on_shutdown`
✓ Motor de dados que transforma traces em eventos entrelaçados (thought/tool_call) com deduplicação de sub-chamadas por ancestralidade — `artemis/data_engine/engine.py` · `build_interleaved_events`
✓ Config de agente com níveis de verificação (off/final/checkpoints/strict) que mapeiam presets para overrides do Checker — `artemis/config/agent.py` · `checker_overrides_for_level`
✓ Verificação por checkpoints com quota de reparos, barreira de settlement e política de falha de assert — `artemis/config/agent.py` · `CheckerConfig`
✓ Coordenação de runtime via arquivos de porta IPC e descoberta por endpoint de status local — `artemis/config/runtime.py` · `read_ipc_port`
✓ Comité multiproagente configurável com rodadas de debate para o Operador — `artemis/config/agent.py` · `CommitteeConfig`
✗ Camada multiplataforma (darwin/linux/windows) para abstração de SO — `artemis/platform/base.py` · `base`

### google/skills — descartar

- Código: 1659 arquivos, 13 KB; linguagens: py 167 arq., sh 40 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Skill que busca todos os spans de um trace do Cloud Trace e envolve a saída em tags de telemetria não confiável — `skills/cloud/cloud-trace-querying/scripts/fetch_entire_trace/src/main.py` · `fetch_entire_trace`
✓ Bridge HTTP FastAPI somente leitura para compartilhamento NFS, com proteção contra path traversal — `skills/cloud/google-cloud-filestore-nfs-browser/scripts/bridge_server/main.py` · `safe_path`
✓ Endpoint de saúde que reporta montagem e uso de disco do compartilhamento — `skills/cloud/google-cloud-filestore-nfs-browser/scripts/bridge_server/main.py` · `health`
✓ Busca de arquivos por glob e grep com limites de tamanho e de resultados — `skills/cloud/google-cloud-filestore-nfs-browser/scripts/bridge_server/main.py` · `search_files`
✓ Leitura de arquivos com janelas head/tail e detecção de binário — `skills/cloud/google-cloud-filestore-nfs-browser/scripts/bridge_server/main.py` · `read_file`
✗ Launcher de scripts que executa Python com dependências gerenciadas e suporte a mock GCP para testes offline — `skills/cloud/cloud-trace-querying/scripts/run_python_with_deps/run.sh` · `run_python_with_deps`
✗ Estrutura dominante do repositório é documentação de skills (SKILL.md + references), não código de produto — `skills/cloud/api-gateway-mcp-server/SKILL.md` · `SKILL.md`

### googlecloudplatform/aether — descartar

- Código: 842 arquivos, 127 KB; linguagens: rs 110 arq., sh 8 arq., c 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca é um compilador de AetherScript com pipeline de compilação (lexer, parser, LLVM backend), não um sistema de agentes — `src/lib.rs` · `Compiler`
✓ CLI só tem subcomandos de compilação/verificação/AST/tokens, nada de gateway, ferramentas ou modelos — `src/main.rs` · `Commands`
✓ Análise de concorrência assume que todos os tipos são Send/Sync sem verificação real — `src/concurrency/mod.rs` · `ConcurrencyAnalyzer`
✓ Validador de contratos de metadados de função (pré/pós-condições, expectativas de desempenho) — `src/contracts/mod.rs` · `ContractValidator`
✓ AST define contratos e anotações de ownership para a linguagem própria — `src/ast/mod.rs` · `FunctionMetadata`
✓ Módulo de debug configura DWARF, LSP e breakpoints para a linguagem compilada — `src/debug/mod.rs` · `DebugSupport`
✗ Geração de código é placeholder explícito (comentário diz que será implementado depois) — `src/codegen/mod.rs` · `codegen`

### gszhangwei/open-spdd — descartar

- Código: 83 arquivos, 32 KB; linguagens: go 22 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um gerenciador de templates de prompt em Markdown para ferramentas de código alheias; o zylos já tem skills (37.12), instruções de projeto (37.2) e detecção de ambiente próprias, com muito mais profundidade.
- Já no plano: 37.2, 37.12, 34.8

✓ CLI em Go (cobra) que detecta a ferramenta de IA do diretório atual (Cursor, Claude Code, Antigravity, Copilot, OpenCode, Codex) e resolve o diretório de configuração dela — `cmd/root.go` · `detector.Detect`
✓ Comando que gera arquivos de template de comandos no diretório da ferramenta detectada, via estratégia por ferramenta — `cmd/generate.go` · `StrategyFor`
✓ Estratégias específicas para instalar skills nos formatos de Codex e Antigravity — `internal/templates/codex_strategy.go` · `GenerateAll`
✓ Desinstalador que classifica o método de instalação e monta um plano determinístico de passos antes de executar — `cmd/uninstall.go` · `buildPlanForOS`
✓ Dica única de PATH com arquivo marcador no diretório de configuração do usuário — `cmd/pathcheck.go` · `maybePrintPathHint`
✓ Comando de listagem de templates com filtro por categoria e saída silenciosa para pipes — `cmd/list.go` · `ListAvailable`
✓ Testes cobrem detector, estratégias de template e executor de desinstalação com seams para exec.Command — `tests/cmd/uninstall_executor_test.go` · `SwapExecCommandForTest`
✗ Templates são Markdown embutido no binário (spec-driven prompt templates), não lógica executável — `internal/templates/embed.go` · `NewEmbeddedTemplateManager`

### imbad0202/academic-research-skills — descartar

- Código: 2888 arquivos, 78 KB; linguagens: py 476 arq., sh 8 arq., js 3 arq.; licença detectada: LICENSE: Copyright (c) 2026 Cheng-I Wu  (modelo: Copyright (c) 2026 Cheng-I Wu (LICENSE dedicada, sem SPDX identificado))
- Serve ao zylos: Nada no núcleo: é conteúdo de prompts/skills para Claude Code, não biblioteca ou serviço. As únicas ideias tangenciais (guarda de escrita via hook, abertura sem symlink, parser de blocos com hash) já têm equivalentes no plano (F14 egress/perfil, F17 executores, 32.9 integridade de skills).
- Já no plano: não (camadas de segurança já cobertas por F14, 32.9 e 35.1; skills por 37.12)

✓ A esmagadora maioria dos 2888 arquivos é Markdown de prompts/protocolos para skills de Claude Code (revisão de artigos, deep research, pipeline), não código — `deep-research/SKILL.md` · `deep-research`
✓ Hook PreToolUse em shell que protege escopo de escrita, com degradação graciosa para pass-through quando não há Python real (portabilidade Windows) — `hooks/run_guard.sh` · `run_bounded`
✓ Wrapper JavaScript de compatibilidade que adapta os comandos /ars-* e skills ao runner Pi, transformando input em prompts — `pi/wrapper.js` · `hideArsSkills`
✓ Abertura de arquivo sem seguir symlinks com dois backends (dir_fd no POSIX, lstat best-effort no Windows) e rejeição de reparse points — `scripts/_anchored_open.py` · `open_under`
✓ Parser de blocos Markdown com marcadores <!--block:BXXXX--> e hashes SHA-256 normalizados para modo de revisão diff/patch atômica — `scripts/_block_parser.py` · `parse_document`
✓ Constantes compartilhadas para auditoria de fidelidade de claims com versão de regra e hash SHA-256 do prompt de juiz como chave de cache — `scripts/_claim_audit_constants.py` · `is_true_partial_breakdown`
✓ Primitivas de evidência: hash de arquivo, checagem de contenção e rejeição de componentes symlink dentro da raiz de evidência — `scripts/_e4_evidence.py` · `assert_no_symlink_components`
✓ CI extensa com ~14 workflows, mas todos governam o próprio repositório de skills (invariantes, freshness, monotonicidade de testes), não um produto executável — `.github/workflows/command-invariants.yml` · `command-invariants`

### imbad0202/academic-research-skills-codex — descartar

- Código: 5400 arquivos, 71 KB; linguagens: py 962 arq., sh 16 arq., js 6 arq.; licença detectada: LICENSE: Copyright (c) 2026 Cheng-I Wu  (modelo: Copyright (c) 2026 Cheng-I Wu (LICENSE dedicada, não licença open-source padrão clara))
- Serve ao zylos: Ideias isoladas poderiam inspirar o egress/guard de escrita (run_guard.sh) e a verificação de caminhos sem symlink em ferramentas de arquivo, mas são mecanismos pequenos e o plano já cobre egress, sandbox e integridade de plugins com algo mais forte.
- Já no plano: não (parcialmente coberto por F14.3 egress, 17.9/32.9 integridade e F17 executores)

✓ Hook PreToolUse em shell que localiza um Python real (ignorando stubs da Microsoft Store) e roda o guard de escopo de escrita como subprocesso supervisionado, com pass-through em degradação — `skills/academic-research-suite/ars/hooks/run_guard.sh` · `run_bounded`
✓ Wrapper JS para o runner Pi que injeta instruções de compatibilidade ARS no system prompt e esconde skills quando inativo — `skills/academic-research-suite/ars/pi/wrapper.js` · `hideArsSkills`
✓ Abertura de arquivo sem seguir symlinks com dois backends (dir_fd no POSIX, lstat best-effort no Windows) e rejeição de reparse points — `skills/academic-research-suite/ars/scripts/_anchored_open.py` · `open_under`
✓ Parser de blocos Markdown para modo de revisão diff/patch, com marcadores <!--block:B0001-->, hash SHA-256 normalizado e escrita atômica — `skills/academic-research-suite/ars/scripts/_block_parser.py` · `parse_document`
✓ Hashing e normalização de PDF (pypdf, NFC, substituição de surrogates órfãos) para calibração de revisores — `skills/academic-research-suite/ars/scripts/_calibration_pdf_text.py` · `extract_manuscript_text`
✓ Constantes compartilhadas de auditoria de fidelidade de claims (vereditos SUPPORTED/UNSUPPORTED/AMBIGUOUS, detector de afirmações não citadas) — `skills/academic-research-suite/ars/scripts/_claim_audit_constants.py` · `is_true_partial_breakdown`
✓ Primitivas de sistema de arquivos para fronteira de evidência: sha256 de arquivo, verificação de ausência de symlinks e de arquivo regular dentro de uma raiz — `skills/academic-research-suite/ars/scripts/_e4_evidence.py` · `assert_no_symlink_components`
✓ A maior parte do repositório são agentes/protocolos em Markdown (deep-research, academic-paper, academic-pipeline), não código executável — `plugins/ars-codex/skills/academic-research-suite/ars/deep-research/WORKFLOW.md` · `deep-research`

### imelonart/ai-playbook — descartar

- Código: 47 arquivos, 18 KB; linguagens: py 10 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (código sem licença definida; LICENSEs apenas em subpastas de material de terceiros))
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts mínimos de exemplo que apenas chamam a API da OpenAI/Azure (completions, chat e embeddings) — `POVs/ai-101/langchain-py-openai.py` · `chat_completion`
✓ POV que monta um HTTPAdapter para usar o 'on your data' do Azure OpenAI com Azure AI Search, sem lógica própria além da configuração — `POVs/melonOpenAIRagGPT/melonOpenAIRagGPT.py` · `setup_byod`
✓ Pipeline de ingestão genérico de LangChain: carregadores por extensão, RecursiveCharacterTextSplitter e Chroma, derivado do template localGPT — `POVs/melonRagGPT/ingest.py` · `process_documents`
✓ Chat RAG de linha de comando com Ollama e RetrievalQA, apenas consumo de bibliotecas — `POVs/melonRagGPT/melonRagGPT.py` · `RetrievalQA`
✓ Variante 'Lite' do mesmo pipeline com menos carregadores, duplicação quase total do código — `POVs/melonRagGPTLite/ingest.py` · `load_documents`
✓ Configuração trivial do Chroma lida de variáveis de ambiente — `POVs/melonRagGPT/constants.py` · `CHROMA_SETTINGS`
✓ Sem arquivo de licença na raiz; apenas LICENSEs de pastas copiadas de terceiros — `POVs/LICENSE` · `LICENSE`
✗ A maior parte do repositório são PDFs de papers e notas Markdown de Azure/Data, não código — `AI-Research/README.md` · `README`

### irisx-ai/iris-ai — descartar

- Código: 127 arquivos, 16 KB; linguagens: tsx 14 arq., ts 7 arq., mjs 1 arq., js 1 arq., h 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O app Electron só cria uma janela fullscreen transparente e registra captura de tela; não há lógica de agente, modelo ou gateway — `src/main/index.ts` · `setDisplayMediaRequestHandler`
✓ A ponte preload expõe um objeto api vazio, sem nenhuma ferramenta ou chamada de agente — `src/preload/index.ts` · `api`
✓ As estatísticas de sistema misturam dados reais com valores fabricados: temperatura estimada e rede (tx/rx/latência) saem de Math.random — `src/main/lib/system.ts` · `fetchSystemStats`
✓ Listagem de apps instalados via comandos de shell por plataforma (PowerShell Get-StartApps, mdfind, ls .desktop) — `src/main/lib/system.ts` · `fetchInstalledApps`
✓ A tela de aplicativos apenas lista apps e invoca open-app via IPC; sem orquestração ou automação real — `src/renderer/src/views/APP.tsx` · `AppsView`
✓ O componente raiz só gerencia estado de conexão/mudo simulado (toggleConnection alterna booleans) — `src/renderer/src/IRISRoot.tsx` · `IndexRoot`
✗ Pasta testing/ parece preenchimento fake (isolate.cc, weights.tensor, gc.rs soltos sem build coerente), não código funcional do projeto — `testing/core/engine/v8/isolate.cc` · `isolate.test.ts`

### kakaobrain/solvent — descartar

- Código: 158 arquivos, 23 KB; linguagens: py 102 arq., sh 2 arq., cpp 2 arq., h 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Framework de treinamento de modelos de folding de proteínas construído sobre Detectron2, com trainer e parser de argumentos próprios — `train_net.py` · `DefaultTrainer`
✓ Compila extensão CUDA nativa (atenção inplace) e faz fallback para stub C++ quando não há CUDA — `setup.py` · `CUDAExtension`
✓ Pipeline de dados com download e parsing de mmCIF do PDB via rsync/aria2c — `datasets/download_pdb_mmcif.sh` · `MMCIF_DIR`
✓ Demo de inferência que recebe sequências FASTA e escreve PDB não relaxado — `demo/predictor.py` · `FoldingDemo`
✓ Arquitetura de modelo com trunks Evoformer/Geoformer/IgFold e embedders ESM/OmegaPLM — `solvent/models/trunk/evoformer.py` · `evoformer`
✓ Kernel CUDA de softmax para atenção com variantes Triton de layer_norm e matmul — `solvent/utils/kernel/triton/layer_norm.py` · `layer_norm`
✓ Datasets de avaliação específicos de proteínas (CAMEO, CASP14, SAbDab) — `solvent/data/datasets/casp14.py` · `casp14`

### karpathy/arxiv-sanity-lite — descartar

- Código: 26 arquivos, 44 KB; linguagens: py 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Daemon que consulta a API do arXiv via cron e grava artigos num banco SQLite com lógica de versão mais nova substitui a antiga — `arxiv_daemon.py` · `store`
✓ Treino de TF-IDF sobre títulos/resumos/autores e salvamento em pickle como feature store — `compute.py` · `TfidfVectorizer`
✓ Ranking por SVM Linear treinado sob demanda a partir das tags do usuário, retornando pids, scores e palavras com maior peso — `serve.py` · `svm_rank`
✓ Busca textual simples com contagem de termos e pesos fixos (autores 10, título 20, resumo 1) — `serve.py` · `search_rank`
✓ Recomendação por usuário com LinearSVC por tag, filtro de recência e exclusão do já marcado, enviada por e-mail via SendGrid — `send_emails.py` · `calculate_recommendation`
✓ Camada única de acesso a dados com SqliteDict comprimido por zlib e escrita atômica de pickle — `aslite/db.py` · `CompressedSqliteDict`
✓ Cliente da API do arXiv com feedparser e extração de id/versão da URL — `aslite/arxiv.py` · `parse_response`
✓ Geração de miniaturas de PDFs via ImageMagick com timeout de 20 segundos e melhor esforço — `thumb_daemon.py` · `Popen`

### karpathy/arxiv-sanity-preserver — descartar

- Código: 30 arquivos, 46 KB; linguagens: py 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (22.1–22.4: embeddings ONNX, índice vetorial, busca híbrida BM25+vetor, fatiamento), 22.8 (reindexação incremental) e 34.20 (memória em camadas) já cobrem busca semântica e índices de forma mais moderna que este TF-IDF/SVM em pickle

✓ Constrói vetores TF-IDF de todos os textos de papers e pré-computa, em lotes, os 50 vizinhos mais próximos de cada documento, salvando em pickle — `analyze.py` · `TfidfVectorizer`
✓ Treina um LinearSVC por usuário a partir da biblioteca dele para gerar recomendações personalizadas — `buildsvm.py` · `LinearSVC`
✓ Consulta a API do arXiv com paginação, espera e deduplicação por id+versão, persistindo o banco em pickle — `fetch_papers.py` · `parse_arxiv_url`
✓ Converte PDFs em texto chamando o binário externo pdftotext via os.system, criando arquivo vazio quando falha — `parse_pdf_to_text.py` · `pdftotext`
✓ Gera thumbnails com ImageMagick e trata travamento do convert com deadline de 20 segundos e terminate — `thumb_pdf.py` · `Popen`
✓ Precomputa cache de ordenação por data, contagem de top papers e um índice de busca ponderado por IDF por campo (título, autores, categorias, resumo) — `make_cache.py` · `makedict`
✓ Servidor Flask com busca pontuada por termos com pequeno bônus de recência, similares por versão e rate limit global — `serve.py` · `papers_search`

### karpathy/convnetjs — descartar

- Código: 56 arquivos, 36 KB; linguagens: js 26 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o que é pertinente — embeddings locais e índice vetorial — já está coberto por F22.1 e F22.2, sem qualquer ligação com este código)

✓ Implementa camada convolucional com forward e backward manuais em loops JavaScript sobre o tipo Vol — `src/convnet_layers_dotproducts.js` · `ConvLayer`
✓ Implementa camada totalmente conectada com propagação e retropropagação diretas — `src/convnet_layers_dotproducts.js` · `FullyConnLayer`
✓ Implementa softmax como camada de perda com retropropagação por verossimilhança negativa — `src/convnet_layers_loss.js` · `SoftmaxLayer`
✓ Implementa perda L2 de regressão e perda com margem (SVM estruturada) — `src/convnet_layers_loss.js` · `RegressionLayer`
✓ Implementa ReLU, sigmoid, maxout e tanh como camadas de não-linearidade com serialização toJSON/fromJSON — `src/convnet_layers_nonlinearities.js` · `MaxoutLayer`
✓ Implementa max pooling com guarda das coordenadas do máximo (switchx/switchy) para retropropagar — `src/convnet_layers_pool.js` · `PoolLayer`
✓ Implementa normalização local de resposta (LRN) em janela ao longo da profundidade — `src/convnet_layers_normalization.js` · `LocalResponseNormalizationLayer`
✓ Exporta a biblioteca tanto para window (navegador) quanto para module.exports (Node.js) — `src/convnet_export.js` · `convnetjs`

### karpathy/eigenlibsvm — descartar

- Código: 6 arquivos, 12 KB; linguagens: h 2 arq., cpp 1 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença no repositório (cabeçalhos mencionam 'BSD licence' de 2012, mas não há texto da licença))
- Serve ao zylos: nada
- Já no plano: não

✓ Envolve SVM binário com kernel linear sobre dados densos Eigen, treinando com o libsvm — `include/eigenlibsvm/svm_utils.h` · `SVMClassifier`
✓ Treino empacota matrizes Eigen no formato svm_problem do libsvm (índices a partir de 1 e marcador -1) — `src/svm_utils.cpp` · `train`
✓ Predição retorna rótulos, com opção de probabilidade quando habilitada (assume 2 classes) — `src/svm_utils.cpp` · `test`
✓ Extrai w e b do modelo linear somando vetores de suporte, pois o libsvm não fornece w direto — `src/svm_utils.cpp` · `getw`
✓ Salva e carrega modelo via svm_save_model/svm_load_model do libsvm — `src/svm_utils.cpp` · `saveModel`
✓ Serialização própria de matrizes Eigen em binário e ASCII (.eig/.eig.txt) com stream C++ — `include/eigenlibsvm/eigen_extensions.h` · `serialize`
✓ Configuração fixa de hiperparâmetros do libsvm (C_SVC, kernel LINEAR, C=1.0) com ajuste só de C — `src/svm_utils.cpp` · `SVMClassifier`
✗ Teste C++ com CMake como infra de build — `test/svm_test.cpp` · `svm_test`

### karpathy/jobs — descartar

- Código: 362 arquivos, 39 KB; linguagens: py 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Raspa páginas de ocupações do BLS OOH com Playwright não-headless, salvando HTML bruto em cache por slug — `scrape.py` · `sync_playwright`
✓ Extrai Quick Facts e tabela de projeções do HTML do BLS em linhas CSV, com imputação anual/horária de salário (2080 h) — `make_csv.py` · `extract_occupation`
✓ Extrai a lista de ocupações do índice A-Z do BLS, deduplicando por URL e registrando apelidos — `parse_occupations.py` · `aliases`
✓ Converte páginas HTML em Markdown reutilizando o parser de detalhe — `process.py` · `parse_ooh_page`
✓ Pontua exposição a IA (0-10) de cada ocupação via OpenRouter com prompt de sistema fixo e cache incremental em scores.json — `score.py` · `score_occupation`
✓ Mescla CSV de estatísticas com scores e gera site/data.json para visualização — `build_site_data.py` · `main`
✓ Gera prompt.md consolidado com tabelas agregadas por faixa de exposição/salário/escolaridade para colar em um LLM — `make_prompt.py` · `fmt_pay`

### karpathy/lifejs — descartar

- Código: 3 arquivos, 44 KB; linguagens: js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (sem licença declarada))
- Serve ao zylos: nada
- Já no plano: não

✓ Renderer desenha agentes em canvas 2D com olhos, espinho e barras de saúde, via requestAnimationFrame — `Life.js` · `Life.Renderer`
✓ Simulação roda em Web Worker e o renderer troca mensagens init/select com ele — `Life.js` · `init`
✓ Mundo mantém grade de comida, agentes herbívoros/carnívoros, reprodução sexuada e assexuada com mutação — `Worker.js` · `Life.World`
✓ Entradas sensoriais do agente incluem visão multicolorida, olfato, som, audição, sensor de sangue e desconforto de temperatura — `Worker.js` · `setInputs`
✓ Saídas do cérebro controlam rodas, sprint, som, doação de comida e comprimento do espinho — `Worker.js` · `processOutputs`
✓ Cérebro dos agentes é uma rede de neurônios com conexões serializadas como grafo para visualização — `Life.js` · `getBrain`
✓ Reprodução sexual e morte/decadência de corpo com bônus de fertilidade para vizinhos — `Worker.js` · `asexuallyReproduce`

### karpathy/paper-notes — descartar

- Código: 22 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O resumo do código declara 'Linguagens (bytes de código): nenhuma' e '(nenhum arquivo de código encontrado)', ou seja, não há função, struct ou módulo executável no repositório. — `Readme.md` · `nenhum símbolo de código existe no trecho`
✗ A árvore contém apenas .md, .gitignore e imagens PNG de capturas de tela de 2016, sem nenhum arquivo-fonte (Rust, Python, JS etc.). — `matching_networks.md` · `nenhum símbolo de código existe no trecho`
✗ Os diretórios de imagens cobrem três artigos antigos (matching networks, VIN, WikiReading) e nada além disso. — `vin.md` · `nenhum símbolo de código existe no trecho`
✗ Não há arquivo de licença no repositório, segundo o cabeçalho do resumo. — `wikireading.md` · `nenhum símbolo de código existe no trecho`
✗ Sem mecanismos concretos de agentes, gateway, RAG, sandbox, MCP ou coordenador que o plano do zylos não cubra já. — `.gitignore` · `nenhum símbolo de código existe no trecho`

### karpathy/random-forest-matlab — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore lista apenas 15 arquivos sem nenhum byte de código recuperável, incluindo demos de floresta e SVM — `README.txt` · `(nenhum símbolo verificável: nenhum trecho de código foi fornecido)`
✗ Há arquivos de biblioteca de treino/teste de árvores e floresta em MATLAB (.m), com nomes sugestivos de treino e teste de árvore — `lib/treeTrain.m` · `(nenhum símbolo verificável: nenhum trecho de código foi fornecido)`
✗ Há par de arquivos de treino e teste para classificador fraco e SVM — `lib/svmTrain.m` · `(nenhum símbolo verificável: nenhum trecho de código foi fornecido)`
✗ Sem arquivo de licença detectado, o que impede reuso seguro — `README.txt` · `(nenhum símbolo verificável: nenhum trecho de código foi fornecido)`
✗ Demos prontos de floresta e SVM indicam material tutorial/de demonstração, não biblioteca integrável — `demos/forestdemo.m` · `(nenhum símbolo verificável: nenhum trecho de código foi fornecido)`

### karpathy/recurrentjs — descartar

- Código: 21 arquivos, 18 KB; linguagens: js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa um mini-motor de autodiff com matriz própria e passos de backprop encadeados num grafo — `src/recurrent.js` · `Graph`
✓ Define uma classe Mat com pesos e gradientes e serialização toJSON/fromJSON — `src/recurrent.js` · `Mat`
✓ Implementa forward e inicialização de LSTM multicamada com portas de entrada, esquecimento e saída — `src/recurrent.js` · `forwardLSTM`
✓ Inicializa os parâmetros do LSTM camada por camada — `src/recurrent.js` · `initLSTM`
✓ Otimizador RMSProp com corte de gradiente — `src/recurrent.js` · `Solver`
✓ Softmax numéricamente estável sem passo reverso — `src/recurrent.js` · `softmax`
✓ Utilitário de visualização de perda em canvas 2D — `src/vis.js` · `Graph`
✓ A maior parte do repositório são imagens e scripts de jQuery para a demo — `external/jquery-1.8.3.min.js` · `jquery`

### karpathy/reinforcejs — descartar

- Código: 43 arquivos, 172 KB; linguagens: js 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa mini-biblioteca de redes neurais com matriz própria, grafo de retropropagação e solver RMSProp, tudo em JavaScript puro — `lib/rl.js` · `Mat`
✓ Grafo de autodiff com operações tanh/sigmoid/relu/mul que empurram funções de backward — `lib/rl.js` · `Graph`
✓ Solver de otimização com RMSProp, clipping de gradiente e regularização L2 — `lib/rl.js` · `Solver`
✓ Ambiente 2D simulado com paredes, itens (comida/veneno), sensores de olho e laço tick para agentes de RL — `waterworld.js` · `World`
✓ Agente com codificação 1-of-k dos sensores, ações discretas e chamadas brain.act/backward — `waterworld.js` · `Agent`
✓ Páginas HTML de demo que são tutoriais interativos no navegador, não biblioteca utilizável como serviço — `gridworld_dp.html` · `gridworld_dp`
✓ Dependências externas vendadas (jQuery, underscore, marked, highlight.js, MathJax) para renderizar a página de demo — `external/marked.js` · `Lexer`

### karpathy/rendergit — descartar

- Código: 4 arquivos, 17 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: Nada diretamente: é um utilitário Python de uso único (achatar repo em HTML/CXML), não integra com gateway, agentes ou cockpit. No máximo serve como inspiração de UX para gerar contexto de repositório, algo que o F30/F34 já tratam por outros caminhos.
- Já no plano: não

✓ Clona repositório com git clone --depth 1 e captura o commit HEAD — `rendergit.py` · `git_clone`
✓ Decide incluir/excluir arquivo por tamanho máximo e classificação de binário — `rendergit.py` · `decide_file`
✓ Detecta binário por extensão, byte nulo e falha de decodificação UTF-8 — `rendergit.py` · `looks_binary`
✓ Gera árvore de diretórios com fallback em Python quando o comando tree não existe — `rendergit.py` · `generate_tree_fallback`
✓ Produz texto no formato CXML (<documents>/<document index>) para consumo por LLM — `rendergit.py` · `generate_cxml_text`
✓ Renderiza código com Pygments e Markdown com extensões fenced_code, tables e toc, em página HTML com sidebar TOC — `rendergit.py` · `build_html`
✓ Estruturas de decisão e metadados de arquivo definidas como dataclasses — `rendergit.py` · `RenderDecision`

### karpathy/researchpooler — descartar

- Código: 10 arquivos, 14 KB; linguagens: py 9 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Extrai texto de PDF via PDFMiner baixando por URL — `pdf_read.py` · `convertPDF`
✓ Converte texto em bag of words e grava nos dicionários de publicações — `nips_add_pdftext.py` · `stringToWordDictionary`
✓ Calcula similaridade por sobreposição de vocabulário entre publicações — `repool_analysis.py` · `publicationSimilarityNaive`
✓ Busca URL de PDF pelo título via API do Google desativada (ajax.googleapis.com) — `google_search.py` · `getPDFURL`
✓ Demo que abre PDFs no programa padrão do SO — `demo1.py` · `openPDFs`
✓ Utilitários que carregam/salvam a base pickled de publicações — `repool_util.py` · `loadPubs`
✗ Baixa os anais de NIPS 2003-2010 raspando HTML com BeautifulSoup antigo e salva pickle — `nips_download_parse.py` · `nips_download_parse`

### karpathy/scholaroctopus — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório tem apenas 6 arquivos e nenhum byte de código próprio (linguagens: nenhuma) — `README.md` · `README.md`
✗ Renderização é uma página HTML estática com bibliotecas de terceiros embutidas (D3 e jQuery 1.8.3), não componente reutilizável — `render/index.html` · `index.html`
✗ Minificado de terceiro, não código do projeto — `render/d3.min.js` · `d3.min.js`
✗ Minificado de terceiro, não código do projeto — `render/jquery-1.8.3.min.js` · `jquery-1.8.3.min.js`
✗ Dados de visualização empacotados em JSON, sem lógica associada — `render/data5.json` · `data5.json`
✗ Sem arquivo de licença — `README.md` · `README.md`

### karpathy/scriptsbots — descartar

- Código: 33 arquivos, 34 KB; linguagens: h 11 arq., cpp 10 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente é uma criatura com saúde, posição, olhos e reprodução por mutação, não um agente de IA — `Agent.h` · `Agent`
✓ O agente roda um cérebro genérico com tick/mutate/crossover; o escolhido é um MLP — `Agent.h` · `MLPBrain brain`
✓ Rede neural recorrente AND/OR com caixas, pesos e mutação para evolução artificial — `DWRAONBrain.cpp` · `DWRAONBrain::tick`
✓ Cérebro 'assembly' interpretando operandos num vetor de floats, para evolução — `AssemblyBrain.cpp` · `AssemblyBrain::tick`
✓ Interface gráfica GLUT com câmera, zoom e teclas; nada de CLI/API/daemon — `GLView.cpp` · `GLView::processNormalKeys`
✓ Mundo com dinâmica de comida, carnívoros/herbívoros e reprodução — `Agent.cpp` · `Agent::reproduce`
✓ Ponto de entrada apenas configura GLUT e abre a janela 'Scriptbots' — `main.cpp` · `main`

### liquidslr/system-design-notes — descartar

- Código: 422 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com 422 arquivos e nenhum byte de código em nenhuma linguagem; só Readme.md e imagens — `01. Scaling/Readme.md` · `Readme`
✗ Capítulo de rate limiter é documentação teórica com diagramas (token bucket, sliding window), não implementação — `04. Rate Limiter/Readme.md` · `Readme`
✗ Capítulo de consistent hashing é texto didático com imagens de hash ring e virtual nodes — `05. Consistent Hashing/Readme.md` · `Readme`
✗ Capítulo de key-value store cobre quorum, vector clock e merkle tree apenas como imagens e texto — `06. Key-Value Store/Readme.md` · `Readme`
✗ Capítulo de web crawler é só arquitetura desenhada (politeness, prioritizer), sem código — `09. Web Crawler/Readme.md` · `Readme`
✗ Capítulo de chat system descreve websocket e fanout em imagens, sem implementação — `12. Chat System/Readme.md` · `Readme`
✗ Não há arquivo de licença no repositório — `.gitignore` · `.gitignore`
✗ Estrutura é tutorial de entrevistas (estimativa back-of-the-envelope, framework de design), não biblioteca — `02. Back Of the Envelope Estimation/Readme.md` · `Readme`

### mrifqidaffaaditya/wa-akg — descartar

- Código: 303 arquivos, 49 KB; linguagens: ts 133 arq., tsx 85 arq., js 9 arq., mjs 2 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Next.js customizado com Socket.IO que inicializa o gerenciador de sessões WhatsApp (waManager.setup) e roda migrações Prisma no boot — `src/server/index.ts` · `waManager`
✓ Bind dos eventos do socket Baileys (messages.upsert, messaging-history.set, contacts.upsert) que persiste mensagens e contatos no Prisma e despacha webhooks — `src/modules/whatsapp/store/index.ts` · `bindSessionStore`
✓ Handler de mensagens que salva cada mensagem via processAndSaveMessage, faz auto-read e despacha comandos de bot — `src/modules/whatsapp/store/index.ts` · `processAndSaveMessage`
✓ Middleware/proxy que exige sessão NextAuth ou header x-api-key validado para todas as rotas /api — `src/proxy.ts` · `proxy`
✓ Dispatch de webhooks por evento (message.status, group.update, contact.update) gravando logs — `src/modules/whatsapp/store/index.ts` · `dispatchWebhook`
✓ Handler de comandos de bot rodado em background a cada mensagem nova de uma sessão — `src/modules/whatsapp/bot/command-handler.ts` · `handleBotCommand`
✓ Heartbeat de telemetria a cada 30 s para servidor externo de monitoramento, com opt-out por variável de ambiente — `src/server/index.ts` · `sendHeartbeat`
✗ Camada de gateway com dezenas de rotas REST para enviar mensagens, mídia, enquetes, stickers, broadcast e agendar envios por sessão — `src/app/api/messages/[sessionId]/[jid]/send/route.ts` · `route`

### playbooks-ai/playbooks — descartar

- Código: 408 arquivos, 141 KB; linguagens: py 117 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com comandos de compilar e rodar arquivos .pb, extraindo entry point CLI do public.json compilado — `src/playbooks/cli.py` · `compile`
✓ Orquestrador principal que carrega, compila e executa playbooks com agentes, via EventBus — `src/playbooks/main.py` · `Playbooks`
✓ Runtime asyncio que gerencia ciclo de vida de agentes como tasks, com cancelamento gracioso — `src/playbooks/program.py` · `AsyncAgentRuntime`
✓ Servidor de debug estilo DAP com breakpoints condicionais e stepping por agente — `src/playbooks/debug/server.py` · `DebugServer`
✓ Configuração em camadas (TOML projeto/usuário, env, CLI) com perfis e mascaramento de segredos — `src/playbooks/config.py` · `load_config`
✓ Compilador de Markdown para AST de playbooks com engine de expressões e imports — `src/playbooks/compilation/compiler.py` · `Compiler`
✗ Integração MCP via agente e transporte dedicados — `src/playbooks/transport/mcp_transport.py` · `mcp_transport`

### redhat-et/ripwire — descartar

- Código: 6080 arquivos, 2149 KB; linguagens: h 360 arq., py 97 arq., sh 38 arq., cpp 23 arq., js 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um motor de contexto em C/C++ com harness de avaliação próprio; o zylos já planeja benchmark próprio (26.7, 30.10), busca de arquivos (34.16) e inteligência de código via LSP (37.18). No máximo serve como referência de metodologia de benchmark head-to-head, não como código.
- Já no plano: 26.7, 30.10, 34.16, 34.21, 37.18

✓ Runner A/B que compara o binário ripwire (--for com --token-budget) contra o mapa de repositório do aider em orçamento igual de tokens, medindo acerto por grep e bytes de saída — `bench/r8/run.sh` · `AIDER_FLAGS`
✓ Runner que compara ripwire com codegraph sobre um corpus, gravando hit/bytes por pergunta num TSV e resumindo com awk — `bench/r7/run.sh` · `scores.tsv`
✓ Harness head-to-head contra tgrep/rg que mede tempo e pico de RSS por braço, com cache frio/quente, e remove caminhos reais dos resultados antes de gravar o JSON — `bench/tgrep-h2h/run.py` · `peak_rss_run`
✓ Indexação e ciclo de vida de servidor do tgrep controlados pelo harness, esperando 'Indexing: complete' antes das medições — `bench/tgrep-h2h/run.py` · `tgrep_index`
✓ Fixtures multilinguagem de formas de chamada (bare, qualificada, ponteiro de função, template) para avaliar extração de contexto — `bench/h4fixtures/cpp/main.cpp` · `freeFn`
✗ Suite de edição de agentes com fixtures e resultados esperados por tarefa, avaliando edições de código por transcript — `bench/agentloop/editsuite/fixture/stats.py` · `expected`

### ruliana/ai-playbooks — descartar

- Código: 25 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Creative Commons Attribution 4.0 International License  (modelo: Creative Commons Attribution 4.0 International (CC-BY-4.0))
- Serve ao zylos: nada
- Já no plano: não

✓ Metadados confirmam 0 bytes de código e nenhuma linguagem de programação detectada — `CLAUDE.md` · `CLAUDE.md`
✗ A árvore contém apenas arquivos .md (comandos, playbooks, exemplos) e LICENSE; não há nenhum arquivo de código-fonte ou manifest de build — `README.md` · `README.md`
✗ Comandos do Claude Code em Markdown para criar e avaliar posts de blog, não código executável — `.claude/commands/create-playbook.md` · `create-playbook.md`
✗ Exemplos são documentos narrativos em Markdown, não projetos com código — `examples/claude-code-noninteractive-blog/README.md` · `README.md`
✗ Playbooks são guias em Markdown sobre ferramentas de terceiros (DuckDB, Altair, Neovim, Podman), sem implementação — `playbooks/duckdb-analytics-playbook.md` · `duckdb-analytics-playbook.md`
✗ Licença do repositório é Creative Commons Attribution 4.0, não compatível com a prática de código do projeto — `LICENSE` · `LICENSE`

### scrapegraphai/scrapegraph-ai — descartar

- Código: 393 arquivos, 55 KB; linguagens: py 140 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Python/LangChain de scraping, não memória/RAG. O único achado curioso é o padrão do PlasmateLoader (motor de navegador leve em Rust que devolve SOM/markdown com 10-100x menos tokens, com fallback para Chromium), que poderia inspirar o item 34.6 do plano como alternativa de leitura barata no zylos-rastreador — mas é uma dependência externa, não código reaproveitável.
- Já no plano: F22 (memória/RAG local real), 34.6 (operações de leitura em sites sem API no zylos-rastreador) e 22.x cobrem o terreno; não há lacuna.

✓ Gera grafos de scraping dirigidos a partir de um prompt em linguagem natural, usando uma extraction chain do LangChain com esquema graph_schema e descrição dos nós de nodes_metadata — `scrapegraphai/builders/graph_builder.py` · `GraphBuilder`
✓ Carregador de páginas com Playwright ou undetected_chromedriver, com proxy, retry_limit, aviso quando a resposta HTTP >= 400 (página de erro/captcha) e rolagem para conteúdo lazy — `scrapegraphai/docloaders/chromium.py` · `ChromiumLoader`
✓ Carregador alternativo que chama o binário externo plasmate (motor de navegador em Rust que devolve SOM/markdown com menos tokens) e cai para o ChromiumLoader em caso de resposta vazia — `scrapegraphai/docloaders/plasmate.py` · `PlasmateLoader`
✓ Integração de fetching via API de serviço externo Browserbase, com sessão por project_id e busca de links em modo sync ou async — `scrapegraphai/docloaders/browser_base.py` · `browser_base_fetch`
✓ Busca via serviço pago Scrape.do com token, modo proxy e geocodificação, retornando o texto bruto da resposta — `scrapegraphai/docloaders/scrape_do.py` · `scrape_do_fetch`
✓ Catálogo de ~25 grafos prontos de scraping (CSV, JSON, XML, multi-batch, search, speech, code generator) derivados de AbstractGraph — `scrapegraphai/graphs/__init__.py` · `AbstractGraph`
✗ Fábrica de LLM que resolve o provedor por prefixo do nome do modelo entre ~20 provedores conhecidos (openai, ollama, anthropic, deepseek etc.) e faz fallback silencioso de 8192 tokens marcado em model_tokens_defaulted — `scrapegraphai/graphs/abstract_graph.py` · `AbstractGraph._create_llm`
✗ Existe um nó de RAG pontual no pipeline, mas não há índice vetorial, store ou memória de longo prazo no repositório — o 'RAG' é só um passo de busca dentro do grafo — `scrapegraphai/nodes/rag_node.py` · `RagNode`

### sechak-ag/capptivo — descartar

- Código: 685 arquivos, 45 KB; linguagens: ts 183 arq., rs 91 arq., tsx 58 arq., mjs 7 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de renderização GPU em Rust com shaders WGSL para composição, blur e NV12, separado da app Tauri — `src-tauri/engine/src/gpu/compositor.rs` · `compositor`
✓ Motor de renderização separado com testes golden de frames — `src-tauri/engine/tests/golden.rs` · `golden`
✓ Linha do tempo do editor com segmentos, zoom, legendas e cursor — `src-tauri/engine/src/timeline/segments.rs` · `segments`
✓ Exportação/renderização por pipeline de vídeo próprio — `src-tauri/engine/src/export.rs` · `export`
✓ Motor de anotação em canvas com histórico/redo de traços, formas e texto — `src/annotation/engine.ts` · `AnnotationEngine`
✓ Download de modelo Whisper para legendas locais — `src-tauri/permissions/autogenerated/delete_whisper_model.toml` · `delete_whisper_model`
✓ App multi-janela Tauri (gravação, câmera, área, anotação, editor) com permissões por janela — `src-tauri/capabilities/editor.json` · `editor`
✓ i18n tipada com 11 línguas e fallback para inglês — `src/lib/i18n/index.ts` · `translate`

### shadcn-labs/pdfcn — descartar

- Código: 775 arquivos, 82 KB; linguagens: tsx 216 arq., ts 158 arq., mjs 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um catálogo de blocos/componentes PDF com playground web; o zylos já cobre geração de relatórios via RAG/código no plano e não usa React/Next no cockpit.
- Já no plano: não

✓ Componente de gráficos (barras, linhas, pizza/donut) renderizado com primitivas SVG para PDF, com funções separadas por tipo de gráfico — `apps/web/registry/bases/forme/components/graph/graph.tsx` · `renderBarChart`
✓ Funções utilitárias de caminho e coordenadas polares usadas pelos gráficos — `apps/web/registry/bases/takumi/components/graph/graph.tsx` · `polarToCartesian`
✓ Página de API que gera PDF pelo provedor @formepdf/core (marcado como serverExternalPackages) — `apps/web/next.config.mjs` · `nextConfig`
✓ Playground no navegador que renderiza PDF num Web Worker e exporta tipos de sucesso/erro de renderização — `apps/web/components/playground/index.ts` · `useRenderWorker`
✓ Definições de sons sintetizados (sine/noise com envelope e FM) geradas por @web-kits/audio para feedback de UI — `apps/web/audio/core.ts` · `SoundDefinition`
✓ Mapa de componentes MDX do site de docs, incluindo wrapper de pré-visualização de PDF — `apps/web/mdx-components.tsx` · `mdxComponents`
✓ Site expõe rotas well-known para skills de agente e catálogo de API, mas é descoberta/documentação, não execução — `apps/web/app/.well-known/agent-skills/index.json/route.ts` · `route`

### skyvern-ai/skyvern — descartar

- Código: 5762 arquivos, 766 KB; linguagens: py 1661 arq., ts 989 arq., tsx 723 arq., js 21 arq., sh 14 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: o código é Python/TypeScript sob AGPL, e as ideias aproveitáveis (extensão de navegador como ponte CDP do agente, gravar fluxo no navegador virando skill, sessões de navegador persistentes) já aparecem no plano em 32.13/32.14, 34.6 e 35.9.
- Já no plano: 32.13, 32.14, 34.6, 35.9

✓ CLI Python que carrega opcionalmente telemetria PostHog e chama um app Typer — `skyvern/__main__.py` · `main`
✓ Servidor agente FastAPI/uvicorn com controle de concorrência e WebSocket configurado por limite de upload — `skyvern/forge/__main__.py` · `create_api_app`
✓ Runtime que faz ponte CDP com uma extensão de navegador local, com relay servidor, token de pareamento e reconexão de abas — `skyvern/browser_extension/runtime.py` · `BrowserExtensionRuntime`
✓ Registro de alvos virtuais para abas controladas via extensão — `skyvern/browser_extension/runtime.py` · `VirtualTargetRegistry`
✓ Frontend React com rotas de tarefas, workflows, sessões de navegador, credenciais e integrações OAuth — `skyvern-frontend/src/router.tsx` · `createBrowserRouter`
✓ SDK cliente TypeScript exportando cliente de API e páginas de navegador com agente — `skyvern-ts/client/src/index.ts` · `SkyvernClient`
✓ App React com telemetria PostHog e feature flags em runtime — `skyvern-frontend/src/App.tsx` · `App`

### skzl-ai/boris-cherny-claude-code-playbook — descartar

- Código: 18 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore com 18 arquivos, todos .md/.json/.html, sem nenhum arquivo Rust, Python ou outro código fonte — `TIPS.md` · `TIPS`
✓ Esquema JSON apenas descrevendo a estrutura de dados das dicas, sem lógica que a consuma — `data/tips-schema.json` · `tips-schema`
✓ Comandos do Claude Code em Markdown (prompts), não implementação de ferramenta — `.claude/commands/scan-x.md` · `scan-x`
✓ Agente declarativo do Claude Code em Markdown, sem código — `.claude/agents/tip-scout.md` · `tip-scout`
✓ Página HTML estática de visualização, sem lógica de agente — `index.html` · `index`
✗ Rotinas manuais em Markdown para varredura e verificação de fontes, sem automação em código — `routines/weekly-verify.md` · `weekly-verify`

### snailsploit/claude-red — descartar

- Código: 96 arquivos, 17 KB; linguagens: py 3 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de mecanismo: o zylos já tem pipeline próprio de skills (37.12, 34.8, 32.6) e o conteúdo é metodologia ofensiva documental, não código reaproveitável.
- Já no plano: não (o plano cobre skills em 34.8, 37.12 e integridade em 32.9/35.4, mas nada aqui acrescenta a isso)

✓ Converte arquivos Markdown de skills em YAML frontmatter e empacota cada skill em ZIP, lendo de INPUT_DIR 'skills' e escrevendo em 'skills-converted' — `convert_skills.py` · `parse_skill`
✓ Gera os ZIPs por diretório convertido usando zipfile.ZipFile com ZIP_DEFLATED — `convert_skills.py` · `create_zips`
✓ Regenera o claude-skills.json a partir do frontmatter real dos SKILL.md no disco, com fallback regex quando PyYAML falta — `regen_index.py` · `frontmatter`
✓ Builder alternativo de manifesto que varre Skills/<categoria>/<skill>/SKILL.md e monta JSON com contagens de skills e categorias — `tools/build_manifest.py` · `parse_frontmatter`
✓ Instalador shell que apenas copia a árvore Skills/ para ~/.claude/skills/claude-red via rsync ou cp, com --dry-run e --category — `install.sh` · `list_categories`
✗ A árvore Skills/ contém só SKILL.md por categoria (web, wireless, privesc etc.), ou seja, conteúdo documental sem código de execução — `Skills/web/offensive-ssrf/SKILL.md` · `SKILL.md`

### stirling-tools/stirling-pdf — descartar

- Código: 9367 arquivos, 67 KB; linguagens: tsx 1907 arq., ts 1712 arq., java 1644 arq., py 149 arq., sh 39 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de padrões já cobertos: o roteamento por enum para modelos locais sem tool calling ecoa o item 28.4, e o semáforo de concorrência por provedor é trivial. O núcleo (PDF em Java, engine Python) não se encaixa no código Rust do zylos.
- Já no plano: 28.4 (modo sem ferramentas nativas), 34.11 (limite por provedor) cobrem o pouco que seria aproveitável

✓ Orquestrador de agentes que roteia capacidades (pdf_edit, pdf_question, pdf_review, pdf_create, user_spec) por ferramentas de saída e por enum para modelos locais como Ollama — `engine/src/stirling/agents/orchestrator.py` · `OrchestratorAgent`
✓ Modelos de provedor (Anthropic/OpenAI) com semáforo de concorrência compartilhado entre tiers fast/smart e cliente httpx que corrige content null para Ollama — `engine/src/stirling/services/runtime.py` · `ConcurrencyLimitedModel`
✓ RAG com backend de store configurável entre SQLite-vec e pgvector, com embedder e top_k configuráveis — `engine/src/stirling/services/runtime.py` · `SqliteVecStore`
✓ API FastAPI do engine com middleware de segredo compartilhado e portão por usuário em todas as rotas, exceto /health — `engine/src/stirling/api/app.py` · `EngineSharedSecretMiddleware`
✓ App desktop Tauri com guard de navegação, deep links, instância única, spawn do backend Java e updater — `frontend/src-tauri/src/lib.rs` · `is_app_url`
✓ Testes de conformidade MCP via scripts Node que validam links de download, tokens de compartilhamento e acesso anônimo/privado — `testing/mcp/lib.mjs` · `checkResultLink`
✓ Pipeline de extração de Markdown de PDF com detector de títulos e parser de tabelas (Tabula) — `app/common/src/main/java/stirling/software/common/pdf/PdfMarkdownConverter.java` · `PdfMarkdownConverter`
✗ Cluster in-process com locks distribuídos, job store e rate limit store para múltiplas réplicas — `app/common/src/main/java/stirling/software/common/cluster/DistributedLock.java` · `InProcessDistributedLock`

### tencent/teamai-cli — descartar

- Código: 2915 arquivos, 355 KB; linguagens: ts 999 arq., js 49 arq., mjs 13 arq., py 3 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de ideias: a sincronização de sessões entre CLIs (SessionFlow) e o formato comum de IR de sessões inspiram o 37.21 (sessões portáteis); o reporte estruturado por tentativa com custo/tokens dialoga com 35.2 e o guardian de fleet com 37.3. Mas tudo em TypeScript e orientado a times/git, não ao núcleo Rust do zylos.
- Já no plano: 37.3, 37.12, 37.21, 35.2, F31 (coordenação), F27 (agentes externos)

✓ CLI real em TypeScript (commander) com comandos, migração de dados legados e hooks preAction com dry-run guard — `src/index.ts` · `triggersMigration`
✓ Motor de workflow de 181 KB com leases, limites, fan-out, loops e negociação de capacidades entre drivers — `src/workflow/engine.ts` · `withRun`
✓ Reporte de resultado de tentativa por step com tokens, custo, sessão, PR e mudanças de branch — `src/workflow/engine.ts` · `ReportInput`
✓ Registro de provedores git (TGit, GitHub, GitLab, GitCode, Codeup, genérico) com detecção por URL — `src/providers/index.ts` · `getProviderFromUrl`
✓ Leitura de uso de tokens em vários formatos de transcript de ferramentas (claude-jsonl, codex-rollout, opencode-db) — `src/token-usage/index.ts` · `readTokenUsage`
✓ Sistema de recursos do repo com handlers tipados (skills, rules, wiki, workflows, scorers) — `src/resources/index.ts` · `getHandler`
✓ Manutenção de conhecimento: confiança, prune, quente/frio e promoção de learnings — `src/maintenance/index.ts` · `findPromotionCandidates`
✓ SessionFlow: migração e sincronização de sessões entre Claude Code, Codex, Cursor e similares via IR comum — `src/session-flow/index.ts` · `adapters/index.js`
✓ Guardian de fleet que intercepta o processo filho via variável de ambiente em vez de carregar a tabela de comandos — `src/cli.ts` · `runFleetGuardian`

### the-swarm-corporation/agentos — descartar

- Código: 39 arquivos, 84 KB; linguagens: py 9 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe principal apenas instancia um Agent da biblioteca externa swarms com uma lista de ferramentas e chama agent.run; a lógica é toda do framework de terceiros — `agentos_sdk/main.py` · `AgentOS`
✓ Plano opcional só injeta um prompt de planejamento antes da execução, sem coordenação de múltiplos agentes nem delegação estruturada — `agentos_sdk/main.py` · `reasoning_agent`
✓ RAG é wrapper de ChromaDB com chunking por contagem aproximada de palavras, sem busca híbrida nem índice próprio — `agentos_sdk/rag.py` · `RAGSystem`
✓ Painel de terminal é cosmético, com barras de progresso e contadores fixos (ferramentas sempre ONLINE) — `agentos_sdk/dashboard.py` · `Dashboard`
✓ Ferramenta de navegador apenas delega à biblioteca browser_use com modelo hardcoded gpt-4o — `agentos_sdk/tools.py` · `BrowserAgent`
✓ Workspace se resume a ler/definir a variável de ambiente ARTIFACTS_DIR, sem isolamento ou sandbox — `agentos_sdk/workspace.py` · `check_workspace_dir`
✓ Suite de testes mínima para um SDK de 39 arquivos — `tests/test_workspace.py` · `test_workspace`

### tt-a1i/simplify-codebase — descartar

- Código: 46 arquivos, 156 KB; linguagens: mjs 12 arq., js 1 arq.; licença detectada: MIT (modelo: MIT (com LICENSE.archify e NOTICE.md no subdiretório visualization))
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de renderização que carrega um JSON de diagrama, valida contra esquema e escreve um HTML com template — `visualization/archify-core/renderers/shared/cli.mjs` · `loadDiagram`
✓ Validador de documento cleanup-map: checa nós (1 a 18), relacionamentos (máx. 32), findings (1 a 5), papéis, tipos e evidência "confirmed" — `visualization/render-cleanup-map.mjs` · `validateDocument`
✓ Calcula caminho direcionado mais curto em BFS sobre relacionamentos para rotas de findings — `visualization/render-cleanup-map.mjs` · `shortestDirectedPath`
✓ Extensão de visualizador no navegador que marca nós/arestas de corte, estágios (before/cut/after/verify) e gaveta de evidências — `visualization/cleanup-extension.js` · `markCut`
✓ Renderizador de arquitetura com layout em grade fixa, cálculo de fronteiras (wraps) e títulos de limite com iteração de legibilidade — `visualization/archify-core/renderers/architecture/render-architecture.mjs` · `layoutBoundaryTitles`
✓ Biblioteca de geometria pura para detecção de colisão e folga entre rotas e rótulos — `visualization/archify-core/renderers/shared/geometry.mjs` · `segmentRectClearance`
✓ Limite de projetado mínimo para legibilidade em desktop (fonte projetada em função da largura do viewBox) — `visualization/archify-core/renderers/shared/desktop-readability.mjs` · `minimumReadableSourceTextPx`
✗ O repositório é um skill de limpeza de código (SKILL.md + referências em Markdown) cuja parte de código é apenas um renderizador de mapas de limpeza em HTML/SVG — `SKILL.md` · `SKILL.md`
