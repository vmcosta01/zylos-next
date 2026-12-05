# Catálogo — lote 076

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 3 · descartar 44 · indisponível 3 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [gsd-build/get-shit-done](https://github.com/gsd-build/get-shit-done) | garimpar | Harness real de orquestração de agentes em fases (TypeScript, MIT) com mecanismos concretos de execução por plano, worktrees com segurança e lock de workspace que reforçam itens do F37 e F31, embora quase tudo tenha paralelo no plano. |
| 2 | [igorgawrys1/claude-code-ui](https://github.com/igorgawrys1/claude-code-ui) | garimpar | Código TypeScript real e enxuto que observa sessões do Claude Code via JSONL e hooks, detectando estados (trabalhando/esperando/aprovação) e publicando em stream durável — mecanismo reaproveitável para monitorar agentes externos no zylos. |
| 3 | [iofficeai/aionui](https://github.com/iofficeai/aionui) | garimpar | Shell Electron/Web/mobile completo e maduro (não é só UI): orquestração de backend como subprocesso, recuperação de falha de startup, host web com proxy e ACP como runtimes instaláveis servem de referência de engenharia, embora em TypeScript e já cobertos em desenho pelo plano. |
| 4 | [dylni/os_str_bytes](https://github.com/dylni/os_str_bytes) | descartar | Crate utilitário genérico de manipulação de OsStr/OsString sem mecanismo específico de agentes; o plano não tem fase de utilitários de string de plataforma e algo equivalente já seria dependência direta, não garimpo de código. |
| 5 | [eifetx/pixelify-sans](https://github.com/eifetx/pixelify-sans) | descartar | Repositório de fonte tipográfica (arquivos .otf/.ttf/.glyphs), sem nenhum código executável; nada aproveitável para o zylos. |
| 6 | [eliben/pyelftools](https://github.com/eliben/pyelftools) | descartar | Biblioteca Python madura para parsing de ELF/DWARF, sem qualquer relação com agentes de IA, gateway, sandbox ou coordenação do zylos. |
| 7 | [emscripten-core/emsdk](https://github.com/emscripten-core/emsdk) | descartar | emsdk é apenas um instalador de toolchain Emscripten (download/ativação de SDK via Python e scripts de shell), sem mecanismo reaproveitável para o zylos. |
| 8 | [facebook/react](https://github.com/facebook/react) | descartar | Biblioteca/framework de UI JS (React) com um compilador Rust de otimização de JSX; nenhum mecanismo do domínio de agentes de IA do zylos. |
| 9 | [faridsafi/react-native-gifted-chat](https://github.com/faridsafi/react-native-gifted-chat) | descartar | Biblioteca de UI de chat em React Native/TypeScript sem qualquer relação com agentes de IA, Rust ou mecanismos de orquestração; nada além de componentes visuais de chat. |
| 10 | [fhujinwu/dcp](https://github.com/fhujinwu/dcp) | descartar | Não há código real: apenas um README.md, sem nenhum arquivo de código, licença ou trecho verificável. |
| 11 | [floci-io/floci](https://github.com/floci-io/floci) | descartar | Floci é um emulador de nuvem AWS (estilo LocalStack) em Java/Quarkus, com código real mas totalmente fora do escopo Rust de agentes de IA do zylos. |
| 12 | [fonthausen/crimsonpro](https://github.com/fonthausen/crimsonpro) | descartar | É um repositório de fontes tipográficas (Crimson Pro) com arquivos binários de fontes e provas em InDesign/PDF; o único código é o build com fontmake/gftools, sem relação com agentes de IA, Rust ou qualquer mecanismo do zylos. |
| 13 | [freedomscientific/standards-support](https://github.com/freedomscientific/standards-support) | descartar | Repositório de HTML/CSS/JS de teste manual de acessibilidade ARIA sem código Rust; bytes de código zerados e nenhum mecanismo aproveitável ao zylos. |
| 14 | [gadael/icsdb](https://github.com/gadael/icsdb) | descartar | Gerador de arquivos .ics de feriados por país/estado em JavaScript, sem relação com agentes, gateway ou qualquer mecanismo do zylos. |
| 15 | [gatech-eic/diffratio-mod](https://github.com/gatech-eic/diffratio-mod) | descartar | Pesquisa em PyTorch de roteamento de tokens por diferençabilidade para blocos PixArt (geração de imagem), sem qualquer relação com agentes de IA, gateway, sandbox, memória/RAG ou os domínios do zylos. |
| 16 | [golang/tools](https://github.com/golang/tools) | descartar | Conjunto de ferramentas utilitárias em Go (análise estática, benchmarks, bisect, callgraph) sem qualquer relação com agentes de IA, gateway de modelos ou UI; a categoria DESIGN_E_UI não corresponde ao conteúdo. |
| 17 | [goodfire-ai/sae-manifold](https://github.com/goodfire-ai/sae-manifold) | descartar | Pesquisa interpretável de SAEs em Python (PyTorch/nnsight) para análise de ativações de LLM; nada de agentes, gateway, ferramentas ou infraestrutura usável pelo zylos. |
| 18 | [google-labs-code/design.md](https://github.com/google-labs-code/design.md) | descartar | CLI TypeScript de lint/export de tokens de design (DESIGN.md) para design systems; é código real, porém não guarda relação com agentes de IA, gateway, sandbox ou qualquer frente do zylos. |
| 19 | [google/fonts](https://github.com/google/fonts) | descartar | Repositório de catálogo de fontes (TTF + CI de fontes); nada de agentes, gateway, sandbox ou qualquer mecanismo reaproveitável ao zylos. |
| 20 | [google/fuzzing](https://github.com/google/fuzzing) | descartar | A maior parte do repositório são dicionários de fuzzing, docs e tutoriais; o único código real é um codificador protobuf→DER para fuzzing de ASN.1/X.509, sem mecanismo reaproveitável ao Rust do zylos. |
| 21 | [hitsz-tmg/icl-state-vector](https://github.com/hitsz-tmg/icl-state-vector) | descartar | Pesquisa acadêmica em Python sobre vetores de tarefa em ativações de transformers (ICL/task vectors) para LLMs locais com hooks; nada reutilizável para o stack Rust de agentes do zylos, sem licença. |
| 22 | [hkunlp/chunkllama](https://github.com/hkunlp/chunkllama) | descartar | Pesquisa acadêmica em PyTorch sobre atenção em blocos para contexto longo (paper ChunkLlama), sem relação com agentes de IA, gateway, MCP, RAG/serviços ou qualquer componente Rust do zylos |
| 23 | [hsivonen/idna_adapter](https://github.com/hsivonen/idna_adapter) | descartar | Crate mínimo de adaptação para o back-end Unicode do idna (UTS#46), sem relação com agentes de IA e sem mecanismo reaproveitável pelo zylos. |
| 24 | [indexmap-rs/equivalent](https://github.com/indexmap-rs/equivalent) | descartar | Crate minúsculo de dois traits genéricos de comparação de chaves de mapa (BaseIndex/IndexMap), sem nenhum mecanismo ligado a agentes; só faria sentido como dependência transitiva de estrutura de dados, não como código a assimilar. |
| 25 | [isaacs/once](https://github.com/isaacs/once) | descartar | Utilitário JS minúsculo (wrap de função para rodar uma única vez), sem relação com Rust, agentes, gateway ou qualquer área do zylos. |
| 26 | [j178/prek-action](https://github.com/j178/prek-action) | descartar | GitHub Action TypeScript para instalar e rodar o prek (pre-commit) em CI, sem mecanismo aproveitável ao núcleo Rust do zylos; a antiga categoria DESIGN_E_UI não se aplica. |
| 27 | [jchanvfx/nodegraphqt](https://github.com/jchanvfx/nodegraphqt) | descartar | Biblioteca Python/PySide2 de editor de grafo de nós visual (UI), sem relação com agentes de IA, Rust ou qualquer mecânica do zylos. |
| 28 | [jcreekmore/pem-rs](https://github.com/jcreekmore/pem-rs) | descartar | Biblioteca minúscula de parse/encode PEM sem relação com agentes de IA; o zylos não precisa manipular chaves PEM diretamente. |
| 29 | [jeromefroe/lru-rs](https://github.com/jeromefroe/lru-rs) | descartar | Biblioteca genérica de cache LRU madura e popular, sem relação com agentes de IA; o zylos a consumiria como dependência comum, não como código a assimilar. |
| 30 | [jhpratt/powerfmt](https://github.com/jhpratt/powerfmt) | descartar | Biblioteca de formatação Rust (SmartDisplay, buffer sem heap) sem qualquer relação com agentes de IA, gateways, sandbox ou coordenação; nada do plano é coberto ou beneficiado. |
| 31 | [jiahaozhenbang/fads-icl](https://github.com/jiahaozhenbang/fads-icl) | descartar | Pesquisa acadêmica em Python sobre in-context learning (classificação few-shot com GPT-2/Llama e classificadores sklearn), sem qualquer relação com agentes de IA, Rust ou infraestrutura do zylos. |
| 32 | [kaguratart/paper-to-course](https://github.com/kaguratart/paper-to-course) | descartar | Pipeline JS de geração de cursos interativos (HTML/Markdown/PPTX) a partir de papers; não há Rust nem mecanismo útil aos agentes/gateway/cockpit do zylos. |
| 33 | [karpathy/svmjs](https://github.com/karpathy/svmjs) | descartar | SVM binário em JS puro de 2011 (tutorial/demo de canvas), sem relação com agentes de IA, Rust ou qualquer mecanismo reaproveitável pelo zylos; categoria DESIGN_E_UI e veredito SKIP anteriores se confirmam pelo código. |
| 34 | [katharostech/cfg_aliases](https://github.com/katharostech/cfg_aliases) | descartar | Macro de conveniência para aliases de #[cfg] em build.rs; utilitário genérico minúsculo sem relação com agentes, gateway, cockpit ou qualquer área do zylos. |
| 35 | [kiooeht/modthespire](https://github.com/kiooeht/modthespire) | descartar | Mod loader Java para Slay the Spire (patching de bytecode via Javassist/ASM, UI Swing, Workshop Steam); nada transferível ao gateway/agentes Rust do zylos. |
| 36 | [kokakiwi/rust-hex](https://github.com/kokakiwi/rust-hex) | descartar | Biblioteca utilitária madura de encoding/decoding hex, sem relação com agentes de IA e categoria DESIGN_E_UI incorreta. |
| 37 | [kosinkadink/comfyui-videohelpersuite](https://github.com/kosinkadink/comfyui-videohelpersuite) | descartar | Extensão ComfyUI para manipulação de vídeo/imagens com PyTorch e ffmpeg, sem relação com agentes de IA, gateways de modelos ou qualquer mecanismo do ecossistema zylos. |
| 38 | [libb64/libb64](https://github.com/libb64/libb64) | descartar | Biblioteca C/C++ minúscula de codificação/decodificação base64, sem relação com agentes de IA, gateway, sandbox ou qualquer área do plano do zylos. |
| 39 | [lidapengpeng/paper-review-system](https://github.com/lidapengpeng/paper-review-system) | descartar | Código Python real (MCP servers, parsers, APIs acadêmicas) mas domínio é revisão de papers, sem mecanismo reaproveitável que o plano do zylos já não cubra. |
| 40 | [louislam/uptime-kuma](https://github.com/louislam/uptime-kuma) | descartar | É um sistema de monitoramento de uptime em JavaScript/Vue (Node.js + Express + Vue), sem relação com agentes de IA, gateway de modelos ou qualquer mecanismo do domínio do zylos. |
| 41 | [mafintosh/end-of-stream](https://github.com/mafintosh/end-of-stream) | descartar | Utilitário Node.js de 2013 para detectar fim/erro em streams; JavaScript, domínio alheio ao Rust do zylos e sem mecanismo reaproveitável não coberto pelo plano. |
| 42 | [mafintosh/is-my-json-valid](https://github.com/mafintosh/is-my-json-valid) | descartar | Validador JSON Schema em JavaScript com geração de código dinâmico, sem relação com o stack Rust do zylos e sem mecanismo não coberto pelo plano (37.10 já prevê resposta garantida por esquema JSON). |
| 43 | [mafintosh/pump](https://github.com/mafintosh/pump) | descartar | Microlib Node.js de 2015 para encadear streams com destruição correta em erro; sem relação com agentes de IA e irrelevante para um projeto Rust moderno. |
| 44 | [magicuidesign/magicui](https://github.com/magicuidesign/magicui) | descartar | Biblioteca de componentes React/Tailwind animados (site Next.js de docs/marketing); nada de agentes, gateways de modelo ou infraestrutura de IA, sem sobreposição com o plano do zylos. |
| 45 | [mattcone/markdown-guide](https://github.com/mattcone/markdown-guide) | descartar | Não há código real: é um site de documentação em Jekyll (Markdown, HTML e CSS) sobre a sintaxe do Markdown, sem nada reaproveitável para Rust ou agentes. |
| 46 | [mcgoo/vcpkg-rs](https://github.com/mcgoo/vcpkg-rs) | descartar | Build helper para linkar bibliotecas C/C++ do vcpkg em build.rs de crates Rust — sem relação com agentes de IA, gateway, sandbox de execução de código, memória/RAG ou qualquer mecanismo do zylos. |
| 47 | [mendableai/firecrawl](https://github.com/mendableai/firecrawl) | descartar | Raspador web em TypeScript/Rust real e bem construído, mas sob licença AGPL copyleft (incompatível com assimilação no zylos) e os mecanismos aproveitáveis já são cobertos pelo plano. |
| 48 | [guides/creating-playbooks](https://github.com/guides/creating-playbooks) | indisponível | repositório inexistente ou privado |
| 49 | [justmish/quick-claude](https://github.com/justmish/quick-claude) | indisponível | repositório inexistente ou privado |
| 50 | [labs-code/design.md](https://github.com/labs-code/design.md) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### gsd-build/get-shit-done — garimpar

- Código: 1854 arquivos, 136 KB; linguagens: ts 171 arq., cjs 107 arq., mjs 19 arq., js 13 arq., sh 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de desenho para o 37.15 (fluxos de muitos agentes com divisão de mudança em worktrees e re-execução por fase) e para o 34.3 (aviso de coordenação no mesmo repositório via lock de planning e detecção de sub-repos). Os códigos de erro tipados e o lock de workspace também iluminam o 34.2 (contrato de teste de regressão). É TypeScript, então só o desenho se porta, não o código.
- Já no plano: F37 37.12, 37.13, 37.15, 37.21; F31 31.3/31.4; F34 34.2, 34.3, 34.15

✓ SDK público que executa planos de fase e marcos completos com custo e eventos: classe GSD com executePlan e runPhase que monta PhaseRunner, ContextEngine e PromptFactory — `sdk/src/index.ts` · `executePlan`
✓ Runner de fase que descobre fases incompletas do roadmap, executa em ordem e redescobre fases inseridas dinamicamente após cada conclusão — `sdk/src/index.ts` · `PhaseRunner`
✓ Motor de contexto por fase com truncamento e manifesto de arquivos (PHASE_FILE_MANIFEST) e escopo de ferramentas por fase — `sdk/src/index.ts` · `ContextEngine`
✓ Lock de workspace de planejamento com múltiplos workstreams (com workstream ativo em .planning/workstreams/<nome>/) — `get-shit-done/bin/lib/core.cjs` · `withPlanningLock`
✓ Módulo de segurança de worktree: resolve contexto, parse porcelain, planeja e executa prune, inspeciona saúde antes de merge — `get-shit-done/bin/lib/core.cjs` · `resolveWorktreeContext`
✓ CLI de query com roteamento por prefixo de argv e tração de help contextual por subcomando — `sdk/src/cli.ts` · `parseCliArgs`
✓ Normalização idempotente de chaves legadas de configuração com migração explícita e opt-in de escrita em disco — `sdk/src/configuration/index.ts` · `normalizeLegacyKeys`
✓ Códigos de erro tipados congelados (ERROR_REASON) com modo --json-errors para asserção estruturada em testes — `get-shit-done/bin/lib/core.cjs` · `ERROR_REASON`

### igorgawrys1/claude-code-ui — garimpar

- Código: 55 arquivos, 32 KB; linguagens: ts 21 arq., tsx 6 arq., sh 5 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O mecanismo de detectar estado de agente externo (working/waiting/approval) combinando parsing de JSONL com hooks de ciclo de vida serve à F37 (zylos cuidando dos próprios PRs) e ao item 37.14 (monitor de processo longo e trabalho em segundo plano visível). A associação sessão→repo/branch→PR com cache e o resumo de sessão informam os itens 35.5 e 32.10 (painel de agentes paralelos). O formato de sinal por arquivos de hooks é referência simples para os ganchos do laço do agente (37.3).
- Já no plano: 37.14, 37.3, 37.1, 35.5, 32.10; partially F20.1 (supervisor/observação)

✓ Daemon observa logs de sessão do Claude Code em ~/.claude/projects/**/*.jsonl com debounce e emite eventos de sessão criada/atualizada/removida — `packages/daemon/src/cli.ts` · `SessionWatcher`
✓ Hook de PermissionRequest grava arquivo de sinal para detectar quando o agente espera aprovação de ferramenta, instalado via jq no settings.json — `packages/daemon/scripts/setup-hooks.sh` · `PERMISSION_HOOK`
✓ Publica estado das sessões num stream durável (HTTP em 127.0.0.1:4450) com eventos insert/update/delete tipados por esquema — `packages/daemon/src/server.ts` · `StreamServer`
✓ Extrai saída recente e ferramenta pendente das entradas do log (tool_use de Read/Edit/Write/Bash/Grep) para exibição ao vivo — `packages/daemon/src/server.ts` · `extractPendingTool`
✓ Detecta repo/branch do diretório de trabalho lendo .git/config e HEAD, com cache por cwd e expiração de 60 s — `packages/daemon/src/git.ts` · `getGitInfoCached`
✓ Consulta PRs do GitHub por branch associado à sessão, com polling e cache, e limpa o PR quando a branch muda — `packages/daemon/src/github.ts` · `queuePRCheck`
✓ Resumos e metas da sessão gerados por IA, com metas em cache e resumos atualizados com mais frequência — `packages/daemon/src/summarizer.ts` · `generateAISummary`
✓ UI React com TanStack Router e Radix agrupa sessões por repo com pontuação de atividade — `packages/ui/src/routes/index.tsx` · `groupSessionsByRepo`
✗ Máquina de estados dedicada para derivar status da sessão (working/waiting/approval/idle) com contagem de mensagens e última atividade — `packages/daemon/src/status-machine.ts` · `status-machine.ts`

### iofficeai/aionui — garimpar

- Código: 2347 arquivos, 90 KB; linguagens: ts 574 arq., tsx 356 arq., js 20 arq., ps1 7 arq., sh 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de produto (não de código Rust): padrões de startup do app desktop (lock de instância única, deep link, recuperação de banco corrompido, travamento de PATH no Windows), orquestrador web-host com backend subprocesso e o modelo do app mobile com cartões de aprovação para o item de acesso pelo celular (25.3/35.12). Os mecanismos de ACP já estão planejados em F27 e não devem ser copiados.
- Já no plano: Parcialmente: 18.5 (gateway servindo o cockpit), 20.1 (supervisor inicia o gateway como filho), 27.11/27.15-27.28 (ACP e runtimes externos), 25.3/35.12 (celular); o resto (recuperação de banco corrompido, web-host CLI, reconciliador de instalação de runtimes) não está coberto

✓ Orquestra o backend binário como subprocesso próprio (spawn, health check com timeout, recuperação de banco corrompido com confirmação do usuário) — `packages/desktop/src/index.ts` · `BackendLifecycleManager`
✓ CLI web empacotada com bun que resolve binário do backend, diretório de dados, log e porta, faz fallback para modo frontend-only se o backend não existir e semeia senha de admin no primeiro boot — `packages/web-cli/src/index.ts` · `startWebHost`
✓ Módulo web-host reutilizável que sobe backend e servidor estático e devolve handle combinado com stop(), localUrl e networkUrl (acesso LAN com allowRemote) — `packages/web-host/src/index.ts` · `startWebHost`
✓ Preload faz ponte de estado de startup do backend ao renderer com subscribe/getState, expondo porta, idioma e falha estruturada BackendStartupFailureInfo — `packages/desktop/src/preload/main.ts` · `contextBridge`
✓ Runtime de agentes ACP externos (codex-acp, claude-agent-acp) tratados como recursos instaláveis com reconciliador de integridade de instalação e diálogos de recuperação — `packages/desktop/src/renderer/main.tsx` · `createRuntimeInstallationReconciler`
✓ Pontes de IPC com limite de payload de 50 MB, broadcast a todas as janelas e a clientes WebSocket, e guard contra serialização que estoura — `packages/desktop/src/common/adapter/main.ts` · `MAX_IPC_PAYLOAD_SIZE`
✓ Reconciliação de idioma Arco+i18n com backfill de locales incompletos para pt-BR, zh-TW, ru-RU etc. — `packages/desktop/src/renderer/main.tsx` · `completeArcoLocale`
✓ App mobile Expo/React Native com chat, arquivos, WebSocket e cartões de confirmação de ferramenta, consumindo o mesmo backend — `mobile/src/context/WebSocketContext.tsx` · `WebSocketContext`

### dylni/os_str_bytes — descartar

- Código: 41 arquivos, 59 KB; linguagens: rs 22 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT na árvore))
- Serve ao zylos: Nada diretamente; no máximo seria dependência opcional para manipular caminhos com UTF-8 inválido no Windows (F17 sandbox nativo e ferramentas de arquivos), mas é utilitário genérico que se pega do crates.io, não código a assimilar.
- Já no plano: não

✓ Fornece trait de extensão com métodos análogos aos de str (contains, split_once, trim) para OsStr sem panics com UTF-8 inválido — `src/ext.rs` · `OsStrBytesExt`
✓ Implementa a especificação de codificação WTF-8 para conversões de strings de plataforma no Windows — `src/windows/convert/wtf8/mod.rs` · `encode_wide`
✓ Converte OsStr para bytes e bytes para OsString no Windows revertendo conversões da biblioteca padrão — `src/windows/convert/mod.rs` · `os_str_from_bytes`
✓ Iterator Utf8Chunks que separa OsStr em pedaços válidos e inválidos de UTF-8 — `src/iter/mod.rs` · `Utf8Chunks`
✓ Backends por plataforma selecionados por cfg: common (unix/wasi/sgx), wasm e windows — `src/lib.rs` · `imp`
✓ Operações de busca podem usar memchr para complexidade linear, com fallback implementado no próprio crate — `src/ext.rs` · `find`
✓ Métodos IO-safe (from_io_bytes, to_io_bytes) para converter entre bytes de usuário e strings de plataforma sem erro em streams no Windows — `src/lib.rs` · `OsStrBytes`
✗ Suíte extensa de testes: casos de borda, aleatórios, índices raw e integração — `tests/edge_cases.rs` · `edge_cases`

### eifetx/pixelify-sans — descartar

- Código: 35 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: SIL Open Font License (OFL.txt); sem licença de software)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença OFL presente mas nenhum arquivo de licença de software (0 bytes de código) — `OFL.txt` · `OFL`
✗ Repositório distribui fontes binárias em otf, ttf, woff2 e variável, sem nenhum arquivo de código — `fonts/ttf/PixelifySans-Regular.ttf` · `PixelifySans-Regular`
✗ Fonte variável com eixo de peso — `fonts/variable/PixelifySans[wght].ttf` · `PixelifySans[wght]`
✗ Arquivo-fonte do Glyphs para edição da tipografia — `sources/PixelifySans.glyphs` · `PixelifySans.glyphs`
✗ Configuração de build da fonte para o Glyphs — `sources/config.yaml` · `config.yaml`
✗ Formatos de design intermediários (designspace, VFC, VFJ), não código — `sources/other formats/Pixelify Sans.designspace` · `Pixelify Sans.designspace`

### eliben/pyelftools — descartar

- Código: 366 arquivos, 181 KB; linguagens: py 54 arq.; licença detectada: LICENSE: pyelftools is in the public domain (see below if you need more details).  (modelo: domínio público (declarado no LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de parsing de binários ELF com API de alto nível sobre ELFFile, seções, símbolos e segmentos — `elftools/elf/elffile.py` · `ELFFile`
✓ Parser completo de DWARF com tabelas de abreviação, DIEs e line programs — `elftools/dwarf/dwarfinfo.py` · `DWARFInfo`
✓ Framework declarativo de parsing binário (construct) embutido no projeto, com parse/build/sizeof — `elftools/construct/core.py` · `Construct`
✓ Utilitários de parsing que incluem decodificadores ULEB128 e SLEB128 e leitura com checagem de limites — `elftools/common/construct_utils.py` · `ULEB128`
✓ CLI readelf.py que reproduz a saída do readelf para cabeçalho, flags por arquitetura (ARM, MIPS, RISC-V, LoongArch) e seções — `scripts/readelf.py` · `ReadElf`
✓ CLI dwarfdump.py equivalente ao llvm-dwarfdump para inspeção de DIEs, ranges e location lists — `scripts/dwarfdump.py` · `DWARFExprParser`
✓ Tratamento de arquivos corrompidos com exceções dedicadas e checagem de faixa de arquivo antes de ler — `elftools/common/utils.py` · `check_file_range`
✗ Suíte de testes extensa com corpus de arquivos ELF de teste para múltiplas arquiteturas — `test/test_elffile.py` · `test_elffile`

### emscripten-core/emsdk — descartar

- Código: 138 arquivos, 142 KB; linguagens: cc 27 arq., py 10 arq., sh 7 arq., js 2 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script CLI em Python que baixa e instala pacotes do SDK Emscripten de URLs do Google Storage, com detecção de SO/arquitetura — `emsdk.py` · `exit_with_error`
✓ Wrapper PowerShell que localiza Python embutido e invoca emsdk.py, depois aplica variáveis de ambiente geradas — `emsdk.ps1` · `EMSDK_PY`
✓ Script de ambiente sourcing que detecta bash/zsh/ksh e chama 'emsdk construct_env' para exportar variáveis — `emsdk_env.sh` · `emsdk`
✓ Automação de release que atualiza emscripten-releases-tags.json e cria branch git de versão — `scripts/create_release.py` · `version_key`
✓ Atualiza o workspace Bazel baixando prebuilts por plataforma e calculando sha256 — `scripts/update_bazel_workspace.py` · `revisions_item`
✓ Teste de imagem Docker que compila e roda main.js com Node e embuilder — `docker/test_dockerimage.sh` · `embuilder`
✗ Toolchain Bazel para compilar C/C++ com Emscripten (wrappers emcc/emar e extração de binário wasm) — `bazel/emscripten_toolchain/wasm_binary.py` · `wasm_binary`

### facebook/react — descartar

- Código: 7285 arquivos, 7 KB; linguagens: js 1451 arq., ts 208 arq., rs 118 arq., sh 18 arq., tsx 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada para o núcleo de agentes; o único tangencial é o padrão de arquivos CLAUDE.md/.claude/skills como repositório dirigido por agentes, já coberto pelo item 37.2 (ZYLOS.md) e 37.12 (skills). O compilador Rust de JS não serve ao gateway, sandbox, RAG, MCP ou cockpit.
- Já no plano: 37.2 e 37.12 (padrão de instruções/skills de projeto em arquivo); o restante, não e sem relevância

✓ Compilador React escrito em Rust com pipeline de passes em múltiplos crates (AST própria, HIR, SSA, inferência, otimização e codegen de funções reativas) — `compiler/crates/react_compiler/src/entrypoint/pipeline.rs` · `pipeline`
✓ AST de JavaScript/JSX em Rust com visitor, escopos e round-trip de teste — `compiler/crates/react_compiler_ast/src/visitor.rs` · `visitor`
✓ Análise de reatividade que infere escopos reativos e efeitos de mutação/aliasing — `compiler/crates/react_compiler_inference/src/infer_mutation_aliasing_effects.rs` · `infer_mutation_aliasing_effects`
✓ Validações de uso de hooks e dependências exaustivas como passes do compilador — `compiler/crates/react_compiler_validation/src/validate_exhaustive_dependencies.rs` · `validate_exhaustive_dependencies`
✓ Biblioteca de teste que monta alvos de evento sintéticos e sequências de Pointer/Mouse/Touch sobre dispatchEvent — `packages/dom-event-testing-library/index.js` · `createEventTarget`
✓ App desktop Electron do DevTools com janela, contextIsolation e preload — `packages/react-devtools/app.js` · `BrowserWindow`
✗ Habilidades e instruções para agentes de IA atuarem no próprio repositório (skills de fix, verify, port de passos do compilador) — `compiler/.claude/skills/compiler-port/SKILL.md` · `SKILL.md`

### faridsafi/react-native-gifted-chat — descartar

- Código: 226 arquivos, 58 KB; linguagens: ts 34 arq., tsx 32 arq., cjs 3 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de componentes de chat para React Native com exportação de UI (bolhas, avatar, composer, typing indicator) e não há lógica de agentes, gateway ou modelos — `src/index.ts` · `GiftedChat`
✓ Componente de bolha de mensagem com gestos de toque e longa pressão para abrir seletor de reações com emojis — `src/Bubble/index.tsx` · `Bubble`
✓ Bolha renderiza textos, imagens, vídeo e áudio da mensagem via renderizadores substituíveis — `src/Bubble/index.tsx` · `renderMessageVideo`
✓ Lista de mensagens invertida com FlatList animada, rolagem até o fim e cabeçalho flutuante de dia — `src/MessagesContainer/index.tsx` · `MessagesContainer`
✓ Suporte a responder mensagem por gesto de swipe com ícone animado de reply — `src/Message/index.tsx` · `ReanimatedSwipeable`
✓ Indicador de digitação animado com três pontos usando reanimated — `src/TypingIndicator/index.tsx` · `TypingIndicator`
✓ Envio de mensagens gera id com Math.random, anexa usuário e data, e limpa o rascunho de reply após enviar — `src/GiftedChat/index.tsx` · `_onSend`
✓ Quick replies embutidas na mensagem como botões de resposta rápida — `src/Bubble/index.tsx` · `renderQuickReplies`

### fhujinwu/dcp — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório contém um único arquivo, README.md, sem qualquer código — `README.md` · `README.md`
✗ O resumo declara 'nenhuma' linguagem de código (0 bytes de código) — `README.md` · `README.md`
✗ Não há trechos de arquivos centrais: '(nenhum arquivo de código encontrado)' — `README.md` · `README.md`
✗ Não existe arquivo de licença no repositório — `README.md` · `README.md`

### floci-io/floci — descartar

- Código: 10129 arquivos, 13 KB; linguagens: java 3792 arq., py 178 arq., sh 27 arq., mjs 3 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um emulador de serviços AWS em Java (Lambda, Bedrock, S3, DynamoDB etc.), sem relação com gateway de modelos, agentes, cockpit Leptos, MCP ou SOAR do zylos; nem o design de UI, nem os testes de compatibilidade de SDKs AWS são reaproveitáveis.
- Já no plano: não

✓ Implementa um runtime Lambda Node.js que converte console.log em eventos JSON de log no formato AWS, com filtro por nível e AsyncLocalStorage por requisição — `src/main/resources/lambdaweb/index.mjs` · `patch`
✓ Grava o tipo de erro de inicialização do app do usuário em arquivo /tmp para manter o significado do código de saída, imitando o comportamento da AWS — `src/main/resources/lambdaweb/index.mjs` · `INIT_ERROR_FILE`
✓ Expõe modelo de gateway do Bedrock AgentCore apenas como registro de metadados, sem roteamento MCP real — `src/main/java/io/floci/aws/services/bedrockagentcorecontrol/model/Gateway.java` · `Gateway`
✓ Suíte de compatibilidade CDK que configura endpoint Floci, deriva host/porta do URL e roda testes bats com relatório JUnit — `compatibility-tests/compat-cdk/run.sh` · `FLOCI_ENDPOINT`
✓ Suíte OpenTofu contra um Floci já em execução, delegando ao mesmo entrypoint do container Docker (run-bats-in-container.sh), com resultados por arquivo bats — `compatibility-tests/compat-opentofu/run.sh` · `RESULTS_DIR`
✓ Stack de teste CDK que provisiona recursos contra conta fictícia 000000000000 na região us-east-1 — `compatibility-tests/compat-cdk/lib/floci-stack.ts` · `FlociTestStack`
✗ Helm chart com deployment, PVC, RBAC, ingress, hooks de init e testes de snapshot dos templates — `charts/floci/templates/deployment.yaml` · `charts/floci`

### fonthausen/crimsonpro — descartar

- Código: 407 arquivos, 2 KB; linguagens: sh 1 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: OFL (SIL Open Font License); sem arquivo de licença para código)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é um release de fontes: OTF, TTF, variáveis e webfonts woff2 — `fonts/otf/CrimsonPro-Regular.otf` · `CrimsonPro-Regular`
✓ Script de build gera fontes estáticas e variáveis com fontmake e pós-processa com gftools (fix-dsig, fix-nonhinting, gen-stat, qa) — `old/sources/build.sh` · `fontmake`
✓ Pós-processamento em Python ajusta nomes da fonte variável e remove a tabela MVAR via fontTools — `old/sources/postprocessing.py` · `TTFont`
✓ Grande pasta de provas antigas em InDesign/PDF/JPG, sem código executável — `old/00 Proofs/Crimson_Pres_01.indd` · `Crimson_Pres_01`
✓ Licença de fonte Open Font License presente, mas sem arquivo de licença de software — `OFL.txt` · `OFL`
✗ CI apenas para build das fontes — `.github/workflows/build.yaml` · `build.yaml`

### freedomscientific/standards-support — descartar

- Código: 596 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Suite de testes manuais ARIA servida de host local (test-aria.fsi.local_8080), com páginas de widgets (slider, treegrid, toolbar) para inspeção por leitor de tela — `assets/tests/ARIAtests/test-aria.fsi.local_8080/aria_examples/CodeTalks/widgets/treegrid/treegrid.sample2.html` · `treegrid`
✓ Código JavaScript de exemplos de chat/live regions em jQuery antigo, não biblioteca reutilizável — `assets/tests/ARIAtests/test-aria.fsi.local_8080/aria_examples/CodeTalks/live/chat_chatFunctions.js` · `chat`
✓ Arquivo aria.html na raiz como página de referência de ARIA, junto a README e LICENSE — `aria.html` · `aria`
✗ Repositório sem bytes de código e sem trechos de arquivos centrais; só HTML de testes ARIA baixados por HTTrack (pasta hts-cache com doit.log e new.lst) — `assets/tests/ARIAtests/hts-cache/doit.log` · `hts-log`
✗ Notas textuais de testes de acessibilidade (CodeTalks, Dojo) sem lógica executável — `assets/tests/ARIAtests/test-aria.fsi.local_8080/aria_examples/TestNotes/CodeTalksCheckbox1.txt` · `CodeTalksCheckbox1`
✗ Assets estáticos de marcação (badges de teste, fontes RobotoSlab) sem relação com agentes de IA — `assets/images/badge-check.svg` · `badge-check`

### gadael/icsdb — descartar

- Código: 264 arquivos, 17 KB; linguagens: js 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Build processa os ICS da pasta data/, aplica eventos especiais e salva os calendários traduzidos em build/ por idioma — `src/build.js` · `processDataFolder`
✓ Cria um arquivo de calendário por estado/cantão filtrando eventos pela propriedade CATEGORIES — `src/localities.js` · `localities`
✓ Gera datas recorrentes de feriados religiosos via cálculo da Páscoa (date-easter) e define RDATE nos eventos — `src/specialevents.js` · `updateEasterMonday`
✓ Traduz SUMMARY, DESCRIPTION e X-WR-CALNAME com i18next e avisa traduções faltantes — `src/ical.js` · `Ical.prototype.translate`
✓ Carrega o objeto icalendar com i18n por idioma (fr-FR/en-US) a partir dos JSON de i18n — `src/geticalendar.js` · `getIcalendar`
✓ Lista literal de estados dos EUA usada para fatiar o calendário us-all — `src/us-states.js` · `module.exports`
✓ Gera o README com links para os ICS construídos lendo build/en-US — `src/build.js` · `createReadme`

### gatech-eic/diffratio-mod — descartar

- Código: 4 arquivos, 9 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa interpolação entre dois bins de kept_ratio com STE para tornar o ceil diferenciável — `diffcr_pseudo.py` · `STE_Ceil`
✓ Seleciona top-k de tokens por peso de roteador e mantém os restantes para bypass — `diffcr_pseudo.py` · `select_topk_and_remaining_tokens`
✓ Bloco transformer PixArt com router linear e razão de tokens mantidos aprendida — `diffcr_pseudo.py` · `PixArtBlock`
✓ Encontra os dois bins candidatos mais próximos da razão alvo para interpolação no treino — `diffcr_pseudo.py` · `find_nearest_bins`
✓ Perda MSE entre a razão média de módulos e a razão alvo — `diffcr_pseudo.py` · `calculate_diffcr_loss`
✓ Repositório tem apenas 4 arquivos (código, README, LICENSE, .gitignore), um único arquivo Python de ~9 KB — `diffcr_pseudo.py` · `PixArtBlock`

### golang/tools — descartar

- Código: 2960 arquivos, 85 KB; linguagens: go 1431 arq., sh 4 arq., c 1 arq., h 1 arq.; licença detectada: LICENSE: Copyright 2009 The Go Authors.  (modelo: BSD-style, Copyright The Go Authors (LICENSE do Go))
- Serve ao zylos: nada
- Já no plano: não

✓ Ferramenta de bisseção que roda um comando alvo com padrões PATTERN variados para achar conjuntos mínimos de mudanças que causam falha — `cmd/bisect/main.go` · `Bisect`
✓ Busca recursiva por conjuntos mínimos de mudanças, com suporte a inversão (Disable) e limite de conjuntos — `cmd/bisect/main.go` · `Search`
✓ Ferramenta que funde um pacote Go em arquivo único, renomeando identificadores e reescrevendo imports — `cmd/bundle/main.go` · `bundle`
✓ Ferramenta de grafo de chamadas com algoritmos static/cha/rta/vta sobre SSA, com saída digraph/graphviz/template — `cmd/callgraph/main.go` · `doCallgraph`
✓ Benchmark de velocidade de compilação/linkagem do compilador Go comparando via toolstash/benchstat — `cmd/compilebench/main.go` · `runBenchmarks`
✓ Framework de análise estática com passes (appends, assign, buildtag, cgocall etc.), diagnóstico e sugestões de correção — `go/analysis/checker/checker.go` · `checker`
✓ Ferramenta que reescreve imports para caminhos canônicos com comentário de import — `cmd/fiximports/main.go` · `fiximports`

### goodfire-ai/sae-manifold — descartar

- Código: 9 arquivos, 74 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Carrega checkpoint de SAE BatchTopK apenas para inferência (encode/decode) e aceita outros arquétipos (TopK, JumpReLU) — `saes.py` · `BatchTopKSAE`
✓ Extrai ativações da camada 19 do Llama-3.1-8B via nnsight e cacheia em memmap float32 — `background.py` · `extract_background`
✓ Constrói oito datasets de 'manifolds' (cores, idade, geografia, anos etc.) com rótulos de estrutura conhecida — `data.py` · `MANIFOLDS`
✓ Perseguição gulosa de subespaço sobre direções do decoder com curva de variância explicada e detecção de cotovelo — `subspace_capture.py` · `find_support_greedy`
✓ Cinco matrizes de similaridade entre features (cosseno, coativação, correlação, MI, Ising inverso) com cache por checkpoint — `unsupervised_clustering.py` · `compute_ising`
✓ Clustering não supervisionado das features via Leiden/spectral sobre grafos de similaridade limiarizados — `unsupervised_clustering.py` · `load_or_encode_codes`
✓ Filtro de outliers de norma para remover attention sinks nas ativações — `data.py` · `filter_norm_outliers`
✓ Pipeline de reprodução de figuras de paper (curvas de reconstrução vs PCA e baselines aleatórios) — `subspace_capture.py` · `plot_greedy_variance_curves`

### google-labs-code/design.md — descartar

- Código: 135 arquivos, 42 KB; linguagens: ts 51 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI 'agent-first' para DESIGN.md com subcomandos lint, diff, export e spec — `packages/cli/src/index.ts` · `runMain`
✓ Função lint() analisa conteúdo de DESIGN.md e retorna relatório com designSystem, findings e summary — `packages/cli/src/linter/index.ts` · `lint`
✓ Conjunto padrão de 11 regras de lint (referências quebradas, contraste, tokens órfãos etc.) composto por descritores — `packages/cli/src/linter/linter/rules/index.ts` · `DEFAULT_RULES`
✓ Comparação de dois DESIGN.md detectando regressão de erros/avisos e diferenças de tokens via diff de Maps — `packages/cli/src/commands/diff.ts` · `diffMaps`
✓ Exportação de tokens para Tailwind v4/v3, W3C Design Tokens (DTCG) e variáveis CSS — `packages/cli/src/commands/export.ts` · `TailwindV4EmitterHandler`
✓ Script de verificação de empacotamento npm em 4 fases (build limpo, pack audit, smoke test de consumidor) — `packages/cli/scripts/check-package.ts` · `phase4`
✓ Leitura de arquivo ou stdin com erros amigáveis e serialização de saída em JSON ou Markdown — `packages/cli/src/utils.ts` · `readInput`

### google/fonts — descartar

- Código: 20103 arquivos, 118 KB; linguagens: py 22 arq., js 8 arq., rs 8 arq., jsx 2 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (as fontes individuais têm OFL/Apache por pasta; o código de CI sem licença explícita))
- Serve ao zylos: nada
- Já no plano: não

✓ Script de CI que classifica mudanças do git diff (nova família, modificada, metadados, designer) para rodar validações de fontes — `.ci/whatchanged.py` · `directory_check_types`
✓ Roda o validador fontspector e comenta o relatório no PR via gh CLI — `.ci/run.py` · `run_fontspector`
✓ Rust port do registro de eixos do Google Fonts, com reconstrução das tabelas name/fvar/STAT via fontations — `axisregistry/src/lib.rs` · `AxisRegistry`
✓ Crate WASM que decompila fontes (sfnt/TTC/WOFF2) em árvore JSON no navegador usando read-fonts/skrifa — `.ci/fonttree/src/lib.rs` · `FontFile`
✓ Valida fontes com o ftxvalidator do macOS e mapeia severidades para WARN/FAIL — `.ci/ftxvalidator.py` · `parse_ftxvalidator_report`
✓ Testes pytest que verificam consistência de tags de famílias de fontes (faixa de valores, produto cartesiano de eixos) — `.ci/test_font_tags.py` · `test_vf_tags_are_cross_product`
✓ Testes de perfis de designers validando info.pb (protobuf) e bio.html — `.ci/test_profiles.py` · `load_info_proto`
✓ ~20 mil arquivos dos quais a grande maioria são binários .ttf e METADATA.pb por família de fonte — `apache/aclonica/METADATA.pb` · `Aclonica`

### google/fuzzing — descartar

- Código: 111 arquivos, 40 KB; linguagens: cc 5 arq., h 4 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: 26.2 (fuzzing com cargo fuzz) e 26.3 (proptest) já cobrem a ideia de fuzzing de parsers; este repositório não acrescenta mecanismo novo

✓ Codificador de PDU ASN.1 para DER com limite de recursão (kRecursionLimit=200) para evitar estouro de pilha em PDUs aninhadas — `proto/asn1-pdu/asn1_pdu_to_der.cc` · `ASN1PDUToDER::EncodePDU`
✓ Cabeçalho da classe com métodos privados de codificação de tag, comprimento e valor (X.690) — `proto/asn1-pdu/asn1_pdu_to_der.h` · `PDUToDER`
✓ Codificadores DER de tipos universais ASN.1 (Boolean, Integer, BitString, OctetString, ObjectIdentifier, UTCTime, GeneralizedTime) — `proto/asn1-pdu/asn1_universal_types_to_der.cc` · `EncodeTimestamp`
✓ Utilidades de codificação: inteiros variáveis base 128/256 e inserção de tag e comprimento — `proto/asn1-pdu/common.cc` · `InsertVariableIntBase128`
✓ Funções de codificação especializadas para extensões de certificado X.509 (KeyUsage com máscara de bits, BasicConstraints, AuthorityKeyIdentifier) — `proto/asn1-pdu/x509_certificate_to_der.cc` · `EncodeExtensionValue`
✓ Constantes de tag ASN.1 compartilhadas entre os codificadores — `proto/asn1-pdu/common.h` · `kAsn1ObjectIdentifier`
✓ Macro que declara sobrecargas do template Encode para cada tipo de mensagem protobuf do certificado — `proto/asn1-pdu/x509_certificate_to_der.h` · `DECLARE_ENCODE_FUNCTION`
✗ ~80 dos 111 arquivos são apenas dicionários de tokens para fuzzers (.dict), sem código executável — `dictionaries/README.md` · `não há símbolo de código (arquivo de documentação)`

### hitsz-tmg/icl-state-vector — descartar

- Código: 58 arquivos, 91 KB; linguagens: py 8 arq., sh 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (nenhuma licença declarada))
- Serve ao zylos: nada
- Já no plano: não

✓ Classe de avaliação de vetores de tarefa ICL com métodos para ler/gravar ativações e ajustar otimizadores de task vectors — `TVeval.py` · `ICLVectorEvaluator`
✓ Framework que carrega LLMs (llama/gptj) com hooks via baukit TraceDict para ler/gravar ativações por camada — `TVframework.py` · `Evaluator`
✓ Implementa oito otimizadores de task vector (Adam, AdaGrad, RMS, one-step etc.) aplicados sobre ativações — `optimizer.py` · `AdamOptimizer`
✓ Script de experimento que executa benchmarks de função vetorial sobre LLM llama-2-7b com intervenção de ativações por cabeça de atenção — `function_vector_implement.py` · `indirect_act_effect`
✓ Tabela fixa de camadas ótimas por tarefa sintética para modelos llama versus não-llama — `selected_layers.py` · `get_data_layers`
✓ Métrica top_k sobre logits e answer_ids para avaliar tasks de ICL — `utils.py` · `metric_average`
✓ Script de agregação de resultados de task vectors por tarefa (antonym, ag_news etc.) usando intervenção 'add#0#1' — `aggregation.py` · `tv_write_then_read`
✗ Coleção de 40 JSONs de dados de tarefas sintéticas de ICL (data/ e agg_data/), sem código Rust — `data/ag_news/0.json`

### hkunlp/chunkllama — descartar

- Código: 858 arquivos, 88 KB; linguagens: py 329 arq., sh 19 arq., h 16 arq., cpp 9 arq., hpp 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Faz monkey-patch do forward da atenção do Llama em transformers, substituindo a atenção por versão em blocos com flash attention — `chunkllama_attn_replace.py` · `replace_with_chunkllama`
✓ Implementa embedding rotatório customizado com caches de cos/sin separados por bloco (q, qc, k) — `chunkllama_attn_replace.py` · `ChunkLlamaRotaryEmbedding`
✓ Funde saídas de atenção de vários blocos via soma ponderada por log-sum-exp estável — `chunkllama_attn_replace.py` · `merge_attn_outputs`
✓ Versão de decodificação incremental com KV cache usando flash_attn_with_kvcache e correção via CUDA flash_attn_2_cuda — `flash_decoding_chunkllama.py` · `new_flash_attn_with_kvcache`
✓ Script de demo que lê PDF com PyMuPDF, monta prompt [INST] e faz perguntas ao modelo em laço interativo — `run_chunkllama_100k.py` · `parse_pdf2text`
✓ Variante de inferência distribuída com DeepSpeed (tensor parallel, injection_policy no o_proj/down_proj) — `run_chunkllama_100k_ds.py` · `load_model`
✓ Métricas de avaliação few-shot tipo SCROLLS (exact match, F1, rouge) — `few-shot/scrolls_metrics/scrolls.py` · `scrolls`
✗ Benchmark needle-in-a-haystack para recuperar agulha em contexto longo — `needle_in_a_haystack/retrieve_needle.py` · `retrieve_needle`

### hsivonen/idna_adapter — descartar

- Código: 7 arquivos, 11 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT na árvore; Copyright The rust-url developers))
- Serve ao zylos: nada
- Já no plano: não

✓ Define máscaras de bits para Joining_Type (esquerda/dual, direita/dual) usadas na validação de rótulos IDN — `src/lib.rs` · `LEFT_OR_DUAL_JOINING_MASK`
✓ Define máscaras de Bidi_Class para detectar domínio RTL e regras de primeiro/último/caractere do meio de rótulo — `src/lib.rs` · `RTL_MASK`
✓ Estrutura Adapter que agrega Uts46MapperBorrowed e mapas de propriedades Unicode (GeneralCategory, BidiClass, JoiningType) — `src/lib.rs` · `Adapter`
✓ Construtor const usando dados compilados no binário (feature compiled_data) — `src/lib.rs` · `new`
✓ Delega normalização e validação UTS#46 ao icu_normalizer via iteradores de char — `src/lib.rs` · `map_normalize`
✓ Consulta de propriedades por caractere: is_virama, is_mark, bidi_class, joining_type — `src/lib.rs` · `is_virama`
✓ Tipos newtype transparentes com operação de interseção de máscara — `src/lib.rs` · `BidiClassMask`
✓ Crate no_std com único arquivo Rust de ~11 KB; existe LICENSE-APACHE/LICENSE-MIT na árvore mas o resumo aponta 'sem arquivo de licença' consolidado — `src/lib.rs` · `JoiningTypeMask`

### indexmap-rs/equivalent — descartar

- Código: 7 arquivos, 4 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (dupla))
- Serve ao zylos: nada
- Já no plano: não

✓ Define o trait Equivalent para busca por tipo Q diferente da chave K em mapas hash, com contrato de que o hash do implementador deve bater com o da chave — `src/lib.rs` · `Equivalent`
✓ Define o trait Comparable para ordenação em mapas ordenados, exigindo consistência com Equivalent (compare igual a equivalent) — `src/lib.rs` · `Comparable`
✓ Trait Equivalent tem implementação blanket que reaproveita Borrow + Eq, igual à restrição de HashMap — `src/lib.rs` · `equivalent`
✓ Trait Comparable tem implementação blanket que reaproveita Borrow + Ord, igual à restrição de BTreeMap — `src/lib.rs` · `compare`
✓ Crate é no_std, sem dependências, ~3,6 KB em um único arquivo de código — `src/lib.rs` · `no_std`
✓ Documentação com exemplo de uso lookup de &str em mapa com chave String e struct Pair comparável componente a componente — `src/lib.rs` · `Pair`
✗ Licença dupla com arquivos LICENSE-APACHE e LICENSE-MIT na raiz (o resumo marca 'sem arquivo de licença', mas a árvore mostra os dois) — `LICENSE-APACHE` · `LICENSE-APACHE`

### isaacs/once — descartar

- Código: 12 arquivos, 2 KB; linguagens: sh 2 arq., js 2 arq.; licença detectada: LICENSE.md: # Blue Oak Model License  (modelo: Blue Oak Model License (LICENSE.md))
- Serve ao zylos: nada
- Já no plano: não

✓ Função `once` memoiza a primeira chamada: guarda `f.called` e `f.value` e devolve o valor antigo em chamadas seguintes — `once.js` · `once`
✓ Variante `onceStrict` lança `new Error(f.onceError)` se a função for chamada mais de uma vez — `once.js` · `onceStrict`
✓ Exporta os wrappers via `wrappy` e adiciona `once`/`onceStrict` ao `Function.prototype` sob `module.exports.proto` — `once.js` · `wrappy`
✓ Teste unitário do comportamento de execução única existe em JavaScript — `test/once.js` · `once`
✓ Script Node que preenche o campo `repository` do `package.json` a partir de `GITHUB_REPOSITORY` — `.github/workflows/package-json-repo.js` · `pf`
✓ Script de manutenção que reescreve intervalos de anos de copyright nos arquivos LICENSE via perl — `.github/workflows/copyright-year.sh` · `datestr`
✗ Script de CI que faz commit e push automaticamente se houver arquivos modificados (`git status --porcelain`) — `.github/workflows/commit-if-modified.sh` · `commit-if-modified`

### j178/prek-action — descartar

- Código: 36 arquivos, 175 KB; linguagens: ts 8 arq., mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Orquestra instalação, cache e execução do prek em uma action de CI, com passo pós-run que salva o cache — `src/main.ts` · `run`
✓ Restaura e salva cache do prek no GitHub Actions, com chave composta por SO, arquitetura, imagem e hash dos arquivos de configuração — `src/cache.ts` · `restorePrekCache`
✓ Baixa o binário prek para a plataforma/arquitetura, verifica checksum SHA-256 e o coloca no tool cache — `src/install.ts` · `installPrek`
✓ Mapeia plataforma/arquitetura/libc do runner para os alvos Rust dos assets de release — `src/install.ts` · `getRustTargetFor`
✓ Resolve versão (latest, range semver) via manifest baixado, com checksums embutidos gerados por script — `src/manifest.ts` · `resolveVersion`
✓ Roda o prek com argumentos extras parseados e faz poda do cache após sucesso — `src/prek.ts` · `runPrek`
✓ Cobre suporte a Windows (zip/bsdtar, prek.exe, LOCALAPPDATA) e musl/gnu no Linux — `src/prek.ts` · `getDefaultPrekCacheDir`

### jchanvfx/nodegraphqt — descartar

- Código: 186 arquivos, 142 KB; linguagens: py 56 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Framework de grafo de nós em Python/Qt com controlador principal que gerencia nós, portas e undo stack — `NodeGraphQt/base/graph.py` · `NodeGraph`
✓ Fábrica que registra tipos de nós por identificador e alias e cria instâncias — `NodeGraphQt/base/factory.py` · `NodeFactory`
✓ Comandos de undo/redo concretos para mover, adicionar, remover nós e conectar portas via QUndoCommand — `NodeGraphQt/base/commands.py` · `PortConnectedCmd`
✓ Menus de contexto do grafo e de nós com atalhos e comandos executáveis — `NodeGraphQt/base/menu.py` · `NodeGraphMenu`
✓ Widgets embutidos de paleta, árvore de nós e binário de propriedades — `NodeGraphQt/custom_widgets/nodes_palette.py` · `NodesPaletteWidget`
✓ Enums de estilo/UI do visualizador (grade, cores, tipos de pipe), puro visual — `NodeGraphQt/constants.py` · `PipeLayoutEnum`
✓ Nós embutidos de backdrop, grupo e porta, todos voltados a edição visual — `NodeGraphQt/nodes/backdrop_node.py` · `BackdropNode`
✗ Exemplo de uso é apenas montar grafo visual em QApplication — `examples/basic_example.py` · `hotkey_functions`

### jcreekmore/pem-rs — descartar

- Código: 10 arquivos, 48 KB; linguagens: rs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece parser e codificador de dados PEM com suporte a headers e múltiplos blocos — `src/lib.rs` · `Pem`
✓ Parser manual sem regex, com capturas de BEGIN/END, headers e dados — `src/parser.rs` · `parse_captures`
✓ Iterator para vários blocos PEM em sequência na mesma entrada — `src/parser.rs` · `CaptureMatches`
✓ Enum de erros tipados do parser PEM — `src/errors.rs` · `PemError`
✓ Configuração de encoding com quebra de linha e largura configuráveis — `src/lib.rs` · `EncodeConfig`
✓ Implementação serde opcional por feature e modo no_std — `src/lib.rs` · `HeaderMap`
✓ Benchmarks criterion de parse e encode — `benches/pem_benchmark.rs` · `criterion_benchmark`

### jeromefroe/lru-rs — descartar

- Código: 7 arquivos, 137 KB; linguagens: rs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente como código; no máximo seria uma dependência comum se o gateway/daemon precisar de cache LRU (caching de respostas, índices), o que se resolve com o crate publicado, não com garimpo. Estruturas internas (KeyRef, MaybeUninit) são artesanato genérico sem mecanismo específico para agentes.
- Já no plano: não

✓ Implementa cache LRU com operações O(1) get/get_mut/put/pop sobre HashMap + lista duplamente ligada com nós sigila — `src/lib.rs` · `LruCache`
✓ Usa ponteiros crus com MaybeUninit para as entradas da lista ligada, no estilo da antiga lru_cache da std — `src/lib.rs` · `LruEntry`
✓ Suporta modo no_std com alocação via crate alloc e hashmap opcional do hashbrown por feature — `src/lib.rs` · `DefaultHasher`
✓ Permite chave buscada por referência via tipos de compatibilidade Borrow sem alocar a chave na consulta — `src/lib.rs` · `KeyRef`
✓ Oferece construtores com capacidade fixa, sem alocação prévia e cache sem limite de eviction — `src/lib.rs` · `unbounded`
✓ put captura e devolve o par removido por capacidade quando pedido — `src/lib.rs` · `push`
✗ CI própria no GitHub Actions com testes — `.github/workflows/main.yml` · `main.yml`

### jhpratt/powerfmt — descartar

- Código: 31 arquivos, 46 KB; linguagens: rs 8 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT e Apache-2.0 (LICENSE-MIT e LICENSE-Apache nos dois crates))
- Serve ao zylos: nada
- Já no plano: não

✓ Buffer de string de tamanho fixo que evita alocação no heap usando MaybeUninit — `powerfmt/src/buf.rs` · `WriteBuffer`
✓ Trait que expõe metadados (largura) antes da formatação, com macro padded_width_of para calcular a largura sem formatar — `powerfmt/src/smart_display.rs` · `SmartDisplay`
✓ Macro de atributo que gera impl de Display delegando ao SmartDisplay — `powerfmt-macros/src/smart_display/delegate.rs` · `implementation`
✓ Macro que torna um struct de metadados privado visível publicamente via módulo reexportado — `powerfmt-macros/src/smart_display/private_metadata.rs` · `vis_prepend_super`
✓ Extensão de Formatter para preencher com largura conhecida sem recalcular — `powerfmt/src/ext.rs` · `FormatterExt`
✓ Implementações de SmartDisplay para tipos primitivos e wrappers padrão (bool, str, String, Arc, inteiros) — `powerfmt/src/smart_display_impls.rs` · `impl_uint`
✓ Opções de formatação (fill, alinhamento, sinal) replicadas do Formatter padrão — `powerfmt/src/smart_display.rs` · `FormatterOptions`

### jiahaozhenbang/fads-icl — descartar

- Código: 12 arquivos, 35 KB; linguagens: py 7 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline PyTorch que extrai hidden states do último token de um LLM (GPT-2/Llama) para usar como features de classificadores sklearn (KNN, SVM, MLP, Logistic Regression) — `fads-icl.py` · `llm_gen`
✓ Baseline de in-context learning que classifica via logits por label verbs com softmax e argmax — `icl.py` · `parse_response`
✓ Fila circular de embeddings com buffers registrados para armazenar âncoras/labels e inferência kNN por distância KL — `utils/anchor.py` · `AnchorStore`
✓ Segunda fila circular quase idêntica (código duplicado) para o conjunto de treino, com get_data por índices de features — `utils/trainset.py` · `TrainsetStore`
✓ Datasets de classificação few-shot (sst2, agnews, dbpedia, trec etc.) com subsampling balanceado por classe e seed — `utils/dataset.py` · `BASEDataset`
✓ Templates de prompt por dataset para modo train/inference — `utils/template.py` · `make_prompt`
✓ Scripts bash de experimento fixando CUDA_VISIBLE_DEVICES e rodando varreduras de seeds/shots com gpt2-xl — `run_fads-icl.sh` · `LLM_DIR`
✓ Seleção de dataset e métodos por cadeias de if/elif no main, com resultados gravados em CSV — `fads-icl.py` · `classification_by_feature`

### kaguratart/paper-to-course — descartar

- Código: 15 arquivos, 65 KB; linguagens: js 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor JS monolítico copiado verbatim para o curso com navegação, quiz, drag-and-drop, tooltips de glossário e animações — `references/main.js` · `initDnD`
✓ Pipeline de build que monta index.html a partir de _base.html, módulos e _footer, e gera Markdown e PPTX — `scripts/build-all.js` · `buildHtml`
✓ Conversão HTML→Markdown via regex, com fallback sem jsdom, preservando tabelas, listas e callouts — `scripts/build-all.js` · `htmlToMarkdown`
✓ Conversor dedicado HTML→Markdown que extrai módulos/screens via JSDOM — `scripts/html-to-md.js` · `extractModules`
✓ Gerador de PPTX que consome slides-config.json ou config inline e delega ao builder — `scripts/generate-pptx.js` · `build`
✓ Builder de slides com layouts tipados (título, outline, cards, grid, steps, flow, tabela) sobre pptxgenjs — `scripts/slides-builder.js` · `buildContentSlide`
✗ Empacotado como skill/plugin Claude (.claude-plugin), não biblioteca Rust — `.claude-plugin/plugin.json` · `SKILL.md`

### karpathy/svmjs — descartar

- Código: 28 arquivos, 16 KB; linguagens: js 3 arq.; licença detectada: sem arquivo de licença (modelo: MIT (header no lib/svm.js e MIT-LICENSE na raiz; sem arquivo LICENSE padrão))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa um SVM binário com algoritmo SMO, kernels linear e RBF, truncando alfas pequenos para guardar só vetores de suporte — `lib/svm.js` · `SVM`
✓ Serialização/desserialização do modelo em JSON, recusando kernel customizado e persistindo pesos ou vetores de suporte conforme o kernel — `lib/svm.js` · `toJSON`
✓ Funções utilitárias internas de números aleatórios e vetor de zeros usadas no treinamento — `lib/svm.js` · `randi`
✓ Pequeno motor de jogo em canvas para a demo, com laço update/draw e tratamento de mouse e teclado — `demo/npg_include/npgmain.js` · `NPGinit`
✓ Classe vetorial 2D básica com operações in-place e produto interno — `demo/npg_include/vector2D.js` · `Vector2D`
✓ Pacote npm minúsculo (28 arquivos, ~16 KB) cujo restante é demo jQuery UI, imagens e PDF do paper do SMO — `package.json` · `svmjs`

### katharostech/cfg_aliases — descartar

- Código: 9 arquivos, 13 KB; linguagens: rs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — no máximo seria uma dependência de build trivial se o zylos quisesse aliases de cfg mais legíveis; não cobre nenhum mecanismo do plano
- Já no plano: não

✓ Fornece uma única macro declarativa `cfg_aliases!` sem dependências de `syn`/`quote`, destinada ao uso em scripts `build.rs` — `src/lib.rs` · `cfg_aliases`
✓ Resolve aliases consultando variáveis de ambiente do Cargo (`CARGO_CFG_*`) em tempo de compilação — `src/lib.rs` · `@cfg_is_set`
✓ Verifica presença de features via variáveis `CARGO_FEATURE_*` — `src/lib.rs` · `@cfg_has_feature`
✓ Testa se um valor está dentro de uma lista separada por vírgulas de um cfg (ex.: target_env) — `src/lib.rs` · `@cfg_contains`
✓ Parser token-a-token para expressões `all(...)`, `any(...)` e `not(...)` derivado do `target_cfg!` do tectonic_cfg_support — `src/lib.rs` · `@parser`
✓ Regras de agrupamento de cláusulas separadas por vírgula antes da emissão como `&&`/`\|\|` — `src/lib.rs` · `@parser_clause`
✓ Regra de emissão que converte `all(...)` em conjunção de chamadas recursivas da macro — `src/lib.rs` · `@parser_emit`
✓ Há um teste de integração cobrindo o comportamento do crate — `tests/test.rs` · `test`

### kiooeht/modthespire — descartar

- Código: 255 arquivos, 30 KB; linguagens: java 221 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT (com código embutido de terceiros: javassist sob MPL/LGPL/Apache e clapper util))
- Serve ao zylos: Nada. É um carregador de mods específico de um jogo Java; os mecanismos (patching de bytecode, Swing, Workshop da Steam) não se aplicam ao zylos.
- Já no plano: não

✓ Carrega classes modificadas em memória para o Javassist, implementando ClassPath sobre um mapa de bytecode — `src/main/java/com/evacipated/cardcrawl/modthespire/ByteArrayMapClassPath.java` · `ByteArrayMapClassPath`
✓ Baixa arquivos e reinicia o próprio processo com ProcessBuilder passando os argumentos originais do Loader — `src/main/java/com/evacipated/cardcrawl/modthespire/DownloadAndRestarter.java` · `downloadAndRestart`
✓ Consulta a API de releases do GitHub para checar atualização e localizar o asset .jar para download — `src/main/java/com/evacipated/cardcrawl/modthespire/GithubUpdateChecker.java` · `getLatestDownloadURL`
✓ Injeta e remove valores de enums em runtime via reflexão, ajustando campos $VALUES e mapas de switch — `src/main/java/com/evacipated/cardcrawl/modthespire/EnumBusterReflect.java` · `addByValue`
✓ Visitor ASM que detecta se o jogo é beta lendo PUTSTATIC do campo isBeta no <clinit> — `src/main/java/com/evacipated/cardcrawl/modthespire/GameBetaFinder.java` · `GameBetaFinder`
✓ Visitor ASM que extrai a versão do jogo de constantes string via expressão regular — `src/main/java/com/evacipated/cardcrawl/modthespire/GameVersionFinder.java` · `GameVersionFinder`
✓ Exceção dedicada reportando ID de mod duplicado entre dois ModInfo — `src/main/java/com/evacipated/cardcrawl/modthespire/DuplicateModIDException.java` · `DuplicateModIDException`
✓ Cliente de atualização com fallback: se /releases/latest não existir, busca a lista e pega a primeira pré-release — `src/main/java/com/evacipated/cardcrawl/modthespire/GithubUpdateChecker.java` · `obtainLatestRelease`

### kokakiwi/rust-hex — descartar

- Código: 15 arquivos, 24 KB; linguagens: rs 4 arq.; licença detectada: sem arquivo de licença (modelo: Dupla Apache-2.0 OR MIT (LICENSE-APACHE e LICENSE-MIT; sem arquivo de licença único))
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece encode/decode hex com traits ToHex/FromHex e no_std, #![forbid(unsafe_code)] — `src/lib.rs` · `ToHex`
✓ Decodificação por tabela de lookup de 256 entradas com erro tipado — `src/lib.rs` · `DECODE_TABLE`
✓ Erro dedicado com variantes InvalidHexCharacter, OddLength, InvalidStringLength — `src/error.rs` · `FromHexError`
✓ Suporte serde para serializar bytes como string hex — `src/serde.rs` · `serialize`
✓ decode_to_slice valida comprimento par e igual ao buffer de saída — `src/lib.rs` · `decode_to_slice`
✓ Benchmarks criterion comparando com faster_hex, rustc_hex e data_encoding — `benches/hex.rs` · `bench_encode`
✓ Implementa FromHex para [u8; N] genérico — `src/lib.rs` · `FromHex`

### kosinkadink/comfyui-videohelpersuite — descartar

- Código: 45 arquivos, 91 KB; linguagens: py 13 arq., js 3 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor expõe rotas aiohttp que fazem streaming de vídeo transcodificado via subprocesso ffmpeg para o navegador — `videohelpersuite/server.py` · `view_video`
✓ Endpoint de teste compara vídeos de saída com ffprobe e ffmpeg (blend grainextract) contra fixtures — `testframework/server.py` · `test`
✓ Nós em lote fazem encode/decode de VAE fatiando tensores em blocos de per_batch com barra de progresso — `videohelpersuite/batched_nodes.py` · `VAEDecodeBatched`
✓ Nós dividem e fundem latentes/imagens/máscaras com estratégias de resolução e upscale via comfy.utils — `videohelpersuite/image_latent_nodes.py` · `MergeLatents`
✓ Hook no previewer de latente do ComfyUI envia previews animados binários por WebSocket ao cliente — `videohelpersuite/latent_preview.py` · `WrappedPreviewer`
✓ Carregador de imagens de diretório com hash SHA-256 para detecção de mudança e validação de caminho — `videohelpersuite/load_images_nodes.py` · `is_changed_load_images`
✓ Consulta de metadados de vídeo com PyAV cacheada por mtime do arquivo — `videohelpersuite/server.py` · `query_video`

### libb64/libb64 — descartar

- Código: 30 arquivos, 14 KB; linguagens: h 5 arq., c 2 arq., cc 1 arq.; licença detectada: LICENSE.md: Copyright-Only Dedication (based on United States law) or Public Domain Certification  (modelo: Copyright-Only Dedication / Domínio Público (LICENSE.md))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa decodificação base64 em C com tabela de valores e máquina de estados por blocos — `src/cdecode.c` · `base64_decode_block`
✓ Implementa codificação base64 em C com quebra de linha configurável via chars_per_line — `src/cencode.c` · `base64_encode_block`
✓ Encerramento do bloco codificado com padding '=' conforme o estado — `src/cencode.c` · `base64_encode_blockend`
✓ Cabeçalho C público com estado de decodificação (step e plainchar) — `include/b64/cdecode.h` · `base64_decodestate`
✓ Cabeçalho C público com estado de codificação e cálculo de comprimento com checagem de overflow — `include/b64/cencode.h` · `base64_encode_length`
✓ Wrapper C++ que codifica streams de istream para ostream com buffer — `include/b64/encode.h` · `encoder`
✓ Executável de linha de comando de exemplo para codificar/decodificar arquivos — `base64/base64.cc` · `main`

### lidapengpeng/paper-review-system — descartar

- Código: 60 arquivos, 30 KB; linguagens: py 19 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP FastMCP com ferramentas de verificação de referências, busca de trabalhos relacionados e SOTA, rodando em stdio — `academic-search-mcp/server.py` · `verify_reference`
✓ Descoberta de métodos concorrentes combinando CodeSOTA e Semantic Scholar com asyncio.gather — `academic-search-mcp/competing_methods.py` · `find_competing_methods`
✓ Rate limiter assíncrono por API com cache LRU com TTL e detecção automática de taxas por chave de ambiente — `academic-search-mcp/rate_limiter.py` · `RateLimiter`
✓ Verificação de referências contra CrossRef + DBLP + Semantic Scholar com status verified/mismatch/not_found — `academic-search-mcp/verification.py` · `verify_single_reference`
✓ Parser de PDF acadêmico com engines pymupdf e marker, extração de título, seções, referências e figuras — `paper-parser-mcp/server.py` · `parse_paper`
✓ Script de avaliação rápida de paper:时效 de citações, estrutura, anonimização, rigor estatístico e métricas de eficiência — `scripts/quick-assess.py` · `analyze_references`
✓ Descoberta de citações faltantes filtrando títulos existentes e ordenando por contagem de citações — `academic-search-mcp/discovery.py` · `find_missing_citations`

### louislam/uptime-kuma — descartar

- Código: 959 arquivos, 100 KB; linguagens: js 329 arq., vue 186 arq., mjs 27 arq., ts 25 arq., go 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com Socket.IO, autenticação Better Auth e métricas Prometheus; não é um gateway de modelos de IA — `server/server.js` · `UptimeKumaServer`
✓ Catálogo de ~120 formulários de notificação (Slack, Telegram, Webhook etc.), código de frontend Vue, não mecanismo de agente — `src/components/notifications/index.js` · `NotificationFormList`
✓ Roteador Vue SPA com páginas de dashboard, monitor e status page, sem cockpit de agentes — `src/router.js` · `createRouter`
✓ Pipeline próprio de release com build de imagens Docker multiplataforma e verificação de tags no ghcr.io — `extra/release/lib.mjs` · `buildImage`
✓ Workflows de CI com revisão por IA dos próprios PRs (ai-review, ai-slop), mas sem mecanismo reaproveitável ao Rust do zylos — `.github/workflows/ai-review.yml` · `ai-review`
✗ Migrations Knex para tabelas de monitor, heartbeat e status page — domínio de monitoramento de serviços — `db/knex_migrations/2023-08-18-0301-heartbeat.js` · `createTable`

### mafintosh/end-of-stream — descartar

- Código: 8 arquivos, 5 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exporta uma única função eos que registra listeners de end/finish/error/close num stream e chama o callback uma única vez (via once) quando ambos os lados terminam — `index.js` · `eos`
✓ Trata streams legados sem _writableState ligando end/close a um handler alternativo — `index.js` · `onlegacyfinish`
✓ Detecta fechamento prematuro: se close dispara com lado ainda legível/gravável não encerrado, retorna erro 'premature close' — `index.js` · `onclosenexttick`
✓ Suporta child processes ouvindo o evento exit e reportando o código de saída como erro — `index.js` · `isChildProcess`
✓ Retorna função de cancelamento que remove todos os listeners registrados — `index.js` · `cancelled`
✓ Tem testes reais com tape cobrindo fs streams, pipe, spawn, socket TCP e respostas HTTP — `test.js` · `tape`

### mafintosh/is-my-json-valid — descartar

- Código: 52 arquivos, 21 KB; linguagens: js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.10 (resposta em formato garantido por esquema JSON) e 26.2 (fuzzing de parser de argumentos de ferramenta) já cobrem validação de esquema no zylos

✓ Compila um JSON Schema em uma função de validação JavaScript gerada por código, usando generate-function e um cache de esquemas por $ref — `index.js` · `compile`
✓ Gera verificações de tipo embutidas (number, integer, string, array, object) como expressões de código-fonte em vez de funções de runtime — `index.js` · `types`
✓ Aplica validação de formatos por regex ou função, com limite de tamanho antes de testar regex para evitar ReDoS — `index.js` · `testLimitedRegex`
✓ Resolve referências $ref internas e externas via JSON Pointer, com esquemas adicionais passados em opções — `index.js` · `get`
✓ Filtra propriedades adicionais quando additionalProperties é false, removendo-as do objeto validado — `index.js` · `visit`
✓ Define formatos de string (date, email, ipv4, ipv6, hostname, phone) como regexes ou funções dedicadas — `formats.js` · `exports`
✓ Suporte a requisição de arquivo de esquema .schema/.json ao lado do módulo chamador — `require.js` · `compile`
✓ Suíte de testes completa com fixtures do JSON Schema draft-4 para required, pattern, uniqueItems, etc. — `test/json-schema-draft4/required.json` · `required`

### mafintosh/pump — descartar

- Código: 12 arquivos, 4 KB; linguagens: js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Função pump encadeia 2+ streams via pipe e propaga o primeiro erro, destruindo todos os streams da cadeia — `index.js` · `pump`
✓ destroyer trata fechamento de stream com end-of-stream e evita callback duplo usando once — `index.js` · `destroyer`
✓ Caso especial para streams de fs usa close para evitar vazamento de file descriptor — `index.js` · `isFS`
✓ Caso especial para requisições HTTP usa abort em vez de end — `index.js` · `isRequest`
✓ Teste em Node encadeia readStream/transform/writeStream e destrói para validar limpeza — `test-node.js` · `toHex`
✓ Teste em navegador valida que pump retorna o último stream da cadeia — `test-browser.js` · `check`

### magicuidesign/magicui — descartar

- Código: 974 arquivos, 19 KB; linguagens: tsx 157 arq., ts 26 arq., mjs 4 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exporta um registro shadcn de componentes UI nomeados 'magicui', filtrando itens descontinuados — `apps/www/registry/index.ts` · `registry`
✓ Site de docs/marketing em Next.js com componentes de página como hero e testimonials — `apps/www/components/sections/hero.tsx` · `Hero`
✓ Componentes UI padrão (shadcn) como botão, diálogo e abas — `apps/www/components/ui/tabs.tsx` · `Tabs`
✓ Wrappers MDX para documentação (renderização de código, prévia de componente) — `apps/www/mdx-components.tsx` · `mdxComponents`
✓ Configuração de docs com fumadocs para conteúdo MDX de componentes — `apps/www/source.config.ts` · `defineDocs`
✓ Componentes animados documentados (ex.: beam animado, grade animada) — decoração de UI, não lógica de agente — `apps/www/content/docs/components/animated-beam.mdx` · `AnimatedBeam`
✗ Script de CI para publicar artigos de blog a partir de payload JSON, automação de marketing — `.github/scripts/publish-articles.cjs` · `publish-articles`

### mattcone/markdown-guide — descartar

- Código: 325 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Attribution-ShareAlike 4.0 International  (modelo: Attribution-ShareAlike 4.0 International (CC BY-SA 4.0), com LICENSE-CODE separada)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem de programação; conteúdo é documentação de sintaxe Markdown em arquivos .md — `_basic-syntax/overview.md` · `overview`
✓ API JSON estática que só expõe a cheat-sheet de sintaxe Markdown — `api/v1/cheat-sheet.json` · `cheat-sheet`
✓ CI apenas testa o build do site Jekyll — `.github/workflows/tests.yml` · `tests`
✓ Include HTML de navegação do site, sem lógica — `_includes/nav.html` · `nav`
✗ Site Jekyll com layouts HTML e gem de build, não biblioteca nem serviço — `_layouts/default.html` · `default`
✗ Catálogo de ferramentas que suportam Markdown (dados YAML, não código) — `_data/tools.yml` · `tools`

### mcgoo/vcpkg-rs — descartar

- Código: 847 arquivos, 78 KB; linguagens: rs 3 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes, apesar do resumo apontar 'sem arquivo de licença'))
- Serve ao zylos: nada
- Já no plano: não

✓ Função pública que localiza um pacote do vcpkg e emite metadados de linkagem para o Cargo em build scripts — `src/lib.rs` · `find_package`
✓ Struct de configuração com opções como emitir includes, cópia de DLLs e override de VCPKG_ROOT — `src/lib.rs` · `Config`
✓ Struct que descreve a biblioteca encontrada com caminhos de link, includes, DLLs e triplet vcpkg — `src/lib.rs` · `Library`
✓ Enum de erros específicos do domínio de build (VcpkgNotFound, LibNotFound, NotMSVC) — `src/lib.rs` · `Error`
✓ Detecção de triplet alvo (estático/dinâmico, sufixo .lib/.a) a partir do nome do triplet — `src/lib.rs` · `TargetTriplet`
✓ CLI companheira que faz probe de pacote e imprime caminhos e metadados do cargo — `vcpkg_cli/src/main.rs` · `main`
✗ Teste de sistema que instala curl, zeromq e openssl no vcpkg e roda o binário de verificação — `systest/run.sh` · `main`

### mendableai/firecrawl — descartar

- Código: 1547 arquivos, 109 KB; linguagens: ts 269 arq., java 93 arq., php 83 arq., py 65 arq., rs 62 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: a licença AGPL impede copiar código, e o único gap que poderia ser útil (ingestão de páginas web para o RAG, tema do item 34.6) seria referência conceitual apenas — o mecanismo de política de rede com recusa de rede privada e o crawl respeitando robots.txt valem como inspiração de requisitos, não como código.
- Já no plano: parcialmente: MCP servidor é o F27A (27.1-27.6), encerramento limpo é o 18.7, e leitura de sites sem API é o 34.6; ingestão web para o RAG não está coberta, mas sob AGPL não aproveita

✓ CLI local em Rust com subcomandos scrape/crawl/map/search e até servidor MCP via stdio, com política de rede que recusa alvos em localhost/rede privada — `apps/local/src/main.rs` · `launch_mcp`
✓ Núcleo Rust do raspador reexporta módulos de limpeza de HTML, crawler e parser de documentos sem bindings de Node — `apps/local/src/lib.rs` · `crawler`
✓ SDK Rust define tipos de agente web com aprovações pendentes de chamadas pagas e de termos de provedores — `apps/rust-sdk/src/agent.rs` · `AgentPendingApproval`
✓ API Express com encerramento limpo em SIGTERM/SIGINT fechando HTTP, filas NUQ, webhooks e tracing em ordem — `apps/api/src/index.ts` · `startServer`
✓ Serviço em Go de conversão HTML para Markdown com limite de tamanho de upload via MaxBytesReader — `apps/go-html-to-md-service/main.go` · `NewConverter`
✓ Arquitetura de módulos plugáveis (auth, billing, idempotência, webhooks, limites) tipada em um registry de serviço — `apps/api/src/service/index.ts` · `createService`
✗ Núcleo nativo em Rust com telemetria, parsers de PDF/documento e macro de tipos kinded — `apps/api/native/crates/firecrawl-core/src/lib.rs` · `firecrawl-core`

### guides/creating-playbooks — indisponível

repositório inexistente ou privado

### justmish/quick-claude — indisponível

repositório inexistente ou privado

### labs-code/design.md — indisponível

repositório inexistente ou privado
