# Catálogo — lote 089

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 7 · descartar 36 · indisponível 7 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [cloudflare/computer](https://github.com/cloudflare/computer) | garimpar | Código real e denso (VFS sobre SQLite, protocolo de sincronização com change packs, execução remota capnp em Rust, módulos de code mode) com mecanismos que inspiram fases já planejadas, mas acoplado a Cloudflare Workers/TypeScript. |
| 2 | [leightonvanrooijen/utopia](https://github.com/leightonvanrooijen/utopia) | garimpar | CLI Go real de orquestração do Claude Code (motor de conectores com launch/join/cancel, roteador de validadores por modelo barato, captura de uso do stream-json) com mecanismos concretos que se sobrepõem em parte ao F37/F34, mas com pieces reaproveitáveis |
| 3 | [phiresky/ripgrep-all](https://github.com/phiresky/ripgrep-all) | garimpar | Código Rust real e maduro de extração de texto recursiva de PDFs, arquivos, e-mails e SQLite, útil como referência para a ingestão do RAG do zylos, mas a licença AGPL restringe copiar direto e o plano já cobre a maior parte. |
| 4 | [traycerai/traycer](https://github.com/traycerai/traycer) | garimpar | Código TS/Electron real e bem testado de gerenciamento de host/serviço com journaling de transições e grants de adoção com nonce; não é Rust nem gateway de modelos, mas os padrões de ciclo de vida de daemon/serviço do SO excedem em detalhe o F20. |
| 5 | [trycua/cua](https://github.com/trycua/cua) | garimpar | Infra pesada de VMs e computer-use (lume em Swift, driver Rust, bench Python) que tangencia o zylos só pela parte de sandbox/benchmark de desktop; o restante é produto concorrente à parte. |
| 6 | [tryghost/ghost](https://github.com/tryghost/ghost) | garimpar | É o Ghost CMS em TypeScript/Node (não é infra de agentes Rust), mas a estrutura real de skills, hooks e assinatura de apps no monorepo tem mecanismos concretos que o plano só cobre parcialmente. |
| 7 | [winstonkoh87/athena-public](https://github.com/winstonkoh87/athena-public) | garimpar | Projeto Python (não Rust) com muito material promocional/documental, mas tem código real de roteador cognitivo, CLI de memória e quarentena de taint que valem uma olhada de conceito. |
| 8 | [abjur/home](https://github.com/abjur/home) | descartar | Site institucional em Hugo + blog RMarkdown da ABJ (2017), sem mecanismo de software reaproveitável para agentes de IA. |
| 9 | [ai-boost/awesome-a2a](https://github.com/ai-boost/awesome-a2a) | descartar | Repositório sem nenhum código real: é só uma lista de curadoria (README, CONTRIBUTING, LICENSE, banner), com zero bytes de código em qualquer linguagem. |
| 10 | [allangrds/awesome-ai](https://github.com/allangrds/awesome-ai) | descartar | Repositório sem nenhum código: só um README.md, sem licença e sem arquivos-fonte, típico de lista/curadoria. |
| 11 | [anil-matcha/awesome-generative-ai-apps](https://github.com/anil-matcha/awesome-generative-ai-apps) | descartar | Apesar do nome 'awesome', é uma coleção de apps demo independentes (Next.js/Python) sem mecanismos de agente reutilizáveis; não é uma lista curada nem código aplicável ao zylos. |
| 12 | [anonymouspolar1/annocaselaw](https://github.com/anonymouspolar1/annocaselaw) | descartar | Pesquisa acadêmica em Python sobre predição/annotation de casos judiciais dos EUA via APIs de LLM; sem relação com agentes Rust do zylos. |
| 13 | [dvorka-oss/mindforger](https://github.com/dvorka-oss/mindforger) | descartar | Aplicação de notas em C++/Qt (não Rust) com memória de conhecimento em arquivos Markdown; nada de agentes de IA, gateway, execução de código ou mecanismos reaproveitáveis ao zylos. |
| 14 | [filipecalegario/awesome-vibe-coding](https://github.com/filipecalegario/awesome-vibe-coding) | descartar | É apenas uma lista de curadoria (README e traduções, 11 arquivos, zero bytes de código); não há nenhum código real para avaliar. |
| 15 | [heman10x-ngu/openjev-verdict-2.0](https://github.com/heman10x-ngu/openjev-verdict-2.0) | descartar | Motor de decisão/classificador bancário em Python/PyTorch (intenção bancária), sem relação com agentes de IA Rust; só o demo WebGPU é JS e nada é reaproveitável ao zylos. |
| 16 | [hesreallyhim/awesome-claude-code](https://github.com/hesreallyhim/awesome-claude-code) | descartar | É uma lista curada de links (awesome list) com scripts Python para automatizar o README/CSV/PRs; não há código de agentes nem mecanismo reaproveitável ao núcleo Rust do zylos. |
| 17 | [indutny/bn.js](https://github.com/indutny/bn.js) | descartar | Biblioteca JS de aritmética de inteiros grandes, sem relação com agentes de IA, Rust ou qualquer componente do zylos. |
| 18 | [jaraco/zipp](https://github.com/jaraco/zipp) | descartar | Biblioteca Python de acesso Path-like a zipfiles, sem relação com agentes de IA, gateway, ferramentas ou qualquer subsistema do zylos. |
| 19 | [jefoshub/stf-ilhas](https://github.com/jefoshub/stf-ilhas) | descartar | Script Python/Selenium acadêmico e interativo de raspagem do STF, frágil (find_element_by_* obsoletos, sleeps fixos, intervenção manual) e sem nada reaproveitável para um agente Rust. |
| 20 | [juanmanuel252022-arch/system_prompts_leaks](https://github.com/juanmanuel252022-arch/system_prompts_leaks) | descartar | É apenas uma coleção de prompts de sistema vazados em Markdown (117 arquivos, ~14 KB de código, só 1 arquivo JS); não há mecanismo de software reaproveitável, só documentos/texto, e sem licença. |
| 21 | [logicrw/awesome-jev-projects](https://github.com/logicrw/awesome-jev-projects) | descartar | É um site catálogo/curadoria de projetos (React/TSX estático com avatares e sorteio), sem mecanismo de agentes reaproveitável em Rust. |
| 22 | [luongnv89/claude-howto](https://github.com/luongnv89/claude-howto) | descartar | Repositório de tutorial/documentação do Claude Code (skills, hooks e prompts em Markdown/Shell/Python de exemplo), sem mecanismo Rust reaproveitável para o zylos. |
| 23 | [microsoft/web-dev-for-beginners](https://github.com/microsoft/web-dev-for-beginners) | descartar | Material didático de desenvolvimento web (HTML/CSS/JS/Vue/Python de exemplo) sem qualquer mecanismo relacionado a agentes de IA, gateway, sandbox, MCP ou coordenação; nada reaproveitável ao zylos. |
| 24 | [noirblancrouge/youngserif](https://github.com/noirblancrouge/youngserif) | descartar | É apenas o template de fontes do Google Fonts (Young Serif): arquivos de fontes compiladas, provas HTML e scripts de inicialização de template — nenhum mecanismo útil ao zylos. |
| 25 | [onmyway133/awesome-jev](https://github.com/onmyway133/awesome-jev) | descartar | Não há nenhum código: só README, CONTRIBUTING, LICENSE e .gitignore — é uma lista de curadoria, sem mecanismo reaproveitável. |
| 26 | [python/importlib_metadata](https://github.com/python/importlib_metadata) | descartar | Backport maduro de metadados de pacotes Python, sem relação com os mecanismos Rust do zylos. |
| 27 | [qwikdev/qwik](https://github.com/qwikdev/qwik) | descartar | Framework web TypeScript (Qwik), sem relação com agentes de IA em Rust; a categoria JURIDICO_BR era errada e nada do código é reaproveitável ao zylos. |
| 28 | [rohitg00/ai-engineering-from-scratch](https://github.com/rohitg00/ai-engineering-from-scratch) | descartar | Repositório educacional (curso/manual de engenharia de IA) com scripts de captura de exemplos; nenhum componente reaproveitável para o zylos. |
| 29 | [tropicai-research/bluexv2](https://github.com/tropicai-research/bluexv2) | descartar | Pipeline de benchmark de provas (BLUEX-v2) em Python, sem nada de agentes/gateway/Rust; não há mecanismo reaproveitável ao zylos. |
| 30 | [uhlerlab/morph](https://github.com/uhlerlab/morph) | descartar | Pesquisa em biologia computacional (PyTorch, perturbação genética de células únicas), sem relação com agentes de IA, Rust ou qualquer subsistema do zylos. |
| 31 | [uthealth-ontology/evo](https://github.com/uthealth-ontology/evo) | descartar | Sem nenhum código real: é apenas uma ontologia OWL (evo.owl + catalog-v001.xml) com README e licença, sem funções, estruturas ou mecanismos executáveis. |
| 32 | [vercel-labs/json-render](https://github.com/vercel-labs/json-render) | descartar | Biblioteca TS/TSX para renderizar UI a partir de specs JSON geradas por LLM (GenUI); nada em Rust nem nos domínios do zylos. |
| 33 | [volcengine/verl](https://github.com/volcengine/verl) | descartar | Framework Python de RL (PPO/GRPO) para treinar LLMs com Ray/vLLM/Megatron — domínio, linguagem e escala (clusters GPU) sem relação com o código Rust de agentes do zylos. |
| 34 | [vshulcz/deja-vu](https://github.com/vshulcz/deja-vu) | descartar | É um binário Go de memória/recall de sessões de agentes de código com plugins para hosts de terceiros; mecanismo valioso mas fora do escopo INFRA_E_DEVOPS e amplamente coberto pelas fases de memória do plano. |
| 35 | [web-infra-dev/midscene](https://github.com/web-infra-dev/midscene) | descartar | Monorepo TypeScript de automação de UI por IA (navegador, Android, desktop) para testes E2E; não é Rust, mecanismos centrais não são reaproveitáveis e o que toca o zylos já está coberto no plano. |
| 36 | [wfzyx/von](https://github.com/wfzyx/von) | descartar | É um modelo Python de decisão rápida (classificação/julgamento) com servidor FastAPI e SDK; nada de infra de agentes Rust aplicável ao zylos. |
| 37 | [xhtoken/sglang](https://github.com/xhtoken/sglang) | descartar | Motor de inferência LLM de larga escala (Python+CUDA) com gateway Rust em Rust próprio; enorme, fora do escopo de agente e o plano já cobre gateway/provedores locais por integração, não por assimilação. |
| 38 | [yandex/yalm-100b](https://github.com/yandex/yalm-100b) | descartar | É um fork empacotado do Megatron-LM em Python/PyTorch para treinar e servir o YaLM 100B em cluster multi-GPU, sem qualquer mecanismo reaproveitável para o zylos em Rust. |
| 39 | [yang-song/score_sde_pytorch](https://github.com/yang-song/score_sde_pytorch) | descartar | Código de pesquisa acadêmica em PyTorch/JAX para modelos generativos baseados em score (SDE), sem relação com agentes de IA, gateways, execução segura ou infraestrutura do zylos. |
| 40 | [zeframlou/call-me](https://github.com/zeframlou/call-me) | descartar | Código real, mas é um servidor MCP em TypeScript/Bun para ligações telefônicas (Twilio/Telnyx + TTS/STT), domínio de voz/telefone que o plano do zylos não persegue e que não agrega ao núcleo Rust; sem licença. |
| 41 | [zeroxleo/ml-master](https://github.com/zeroxleo/ml-master) | descartar | Agente de ciência de dados (Kaggle/MLE-Bench) em Python com busca MCTS; domínio, linguagem e mecanismos não se encaixam no zylos, sem licença definida. |
| 42 | [zgcagi/zgcm-1](https://github.com/zgcagi/zgcm-1) | descartar | É um pipeline de processamento de dados para treinar um modelo de linguagem (ZGCM-1), em Python, com Megatron-LM vendorizado; nada relacionado a agentes de IA, gateway, CLI ou infraestrutura Rust do zylos. |
| 43 | [zhihz/openjev](https://github.com/zhihz/openjev) | descartar | Projeto Python de pesquisa em tomada de decisão probabilística com LLM (Qwen + LoRA + calibração), sem relação com gateway de agentes, ferramentas, sandbox ou qualquer parte do stack Rust do zylos |
| 44 | [leifdiao/vibe-radar](https://github.com/leifdiao/vibe-radar) | indisponível | repositório inexistente ou privado |
| 45 | [login/device](https://github.com/login/device) | indisponível | repositório inexistente ou privado |
| 46 | [repos/akshayg999](https://github.com/repos/akshayg999) | indisponível | repositório inexistente ou privado |
| 47 | [repos/github](https://github.com/repos/github) | indisponível | repositório inexistente ou privado |
| 48 | [repos/hkuds](https://github.com/repos/hkuds) | indisponível | repositório inexistente ou privado |
| 49 | [thunlp/lexkairos](https://github.com/thunlp/lexkairos) | indisponível | repositório inexistente ou privado |
| 50 | [xnhyacinth/awesome](https://github.com/xnhyacinth/awesome) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### cloudflare/computer — garimpar

- Código: 1051 arquivos, 66 KB; linguagens: ts 278 arq., mjs 17 arq., rs 13 arq., sh 12 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referências de desenho para o F30 (code mode): o builder de módulos codemode e a criação de membro com escopo/erro tipado valem como referência direta. O protocolo de change packs sobre SQLite (packs, cursores, aplicação em transação) e o guard de egress/read-only podem inspirar o F18/F34.23 (sandbox persistente entre turnos com estado de arquivos) e o F14.3 (egress). O remote-exec Rust com reattach e encaminhamento de sinais é paralelo ao item 21.3/32.13 (terminal vivo).
- Já no plano: F30 (30.1-30.10 code mode), F17 (executores/sandbox), F14.3 (egress), 32.13 (terminais vivos), 34.23 (sandbox persistente)

✓ Builder de módulos de code mode com membros callable/iterable/fallback e escopo de contexto, para expor o workspace como programa ao agente — `packages/computer/src/index.ts` · `createCodemodeModule`
✓ Política de egress tipada para execução no workspace, além de tipos de runtime com interrupção, kill e truncamento de saída — `packages/computer/src/index.ts` · `WorkspaceEgressPolicy`
✓ Protocolo de sincronização de arquivos com change packs codificados/decodificados, blocos planejados por tamanho e cursores/watermarks — `packages/dofs/src/index.ts` · `encodeChangePack`
✓ Sistema de arquivos completo (stat, readdir, grep, find, links, mounts passthrough e guarda de leitura) sobre SQLite com schema versionado e inode raiz — `packages/dofs/src/index.ts` · `SQLiteWorkspaceProvider`
✓ Servidor SyncRPC que aplica lotes de mudanças em transação única, com hooks beforeFetch/afterApply e semântica de replay distinta para peers e escritores externos — `packages/rpc/src/server.ts` · `SyncRPCServer`
✓ Executável Rust no container com plano de dados capnp sobre unix socket, reattach a comandos mantidos, encaminhamento de sinais e passagem de stdio — `packages/remote-exec/src/run.rs` · `reply`
✓ CLI de artefatos que cria repositório, emite token com TTL e registra remote git credenciado, com help legível por agente — `packages/computer/src/artifacts/cli.ts` · `runArtifactsCLI`
✓ Processo em container com sessões capnp geradas de esquema exec.capnp, keeper de jobs e sync — `packages/remote-exec/src/main.rs` · `exec_capnp`

### leightonvanrooijen/utopia — garimpar

- Código: 345 arquivos, 106 KB; linguagens: go 83 arq., sh 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: O motor de conectores (launch/join/cancel com gate e livro de resolução) e o roteador de validadores por modelo barato com viés de recall são mecanismos concretos que enriqueceriam o laço do agente e a revisão sob pedido (F37, 34.11/34.22). A captura de uso direto do result do claude complementa 37.7 (custo/cache). É Go com GPL, então só como referência de design, não código.
- Já no plano: F37 (37.1, 37.9, 37.16), 34.11, 34.18, 34.22, 35.8

✓ Drain colhe todo handle em execução no fim do loop e cada resolução (join/cancel/drain) é registrada num livro de resolução com duração, código de saída e bloco de falha que alimenta a próxima iteração — `internal/ralph/engine.go` · `Drain`
✓ Wrapper do binário claude com modos de permissão (default/bypassPermissions/acceptEdits/dontAsk), whitelist de ferramentas, --model, --effort e --max-turns por invocação — `internal/claude.go` · `WithPermissionMode`
✓ Captura de uso de tokens/custo lendo o objeto result do `--output-format json`/`stream-json` do claude, com modelo resolvido pelo modelUsage e estados de uso indisponível distintos — `internal/claude_usage.go` · `cliResultPayload`
✓ Roteador de relevância para validadores: modelo barato (haiku) escolhe quais validadores rodam sobre o diff, com viés de recall, bypass para always-run e fallback para rodar todos se a chamada falhar — `internal/validators/router.go` · `SelectApplicable`
✓ Resolução de credenciais por modo de autenticação (assinatura vs api-key em .utopia/.env filtrado ao prefixo ANTHROPIC_), decidindo ambiente e seleção reportável num único lugar — `internal/credentials.go` · `ResolveAuth`
✓ Store YAML genérica com diretórios configuráveis (specs/ADRs/concepts/domain), work items em árvore por spec e busca recursiva por ID (FindWorkItem) — `internal/store.go` · `YAMLStore`
✓ Teto de turnos por invocação com detecção de esgotamento do cap ('Reached max turns') tratada como condição do trabalho, não erro — `internal/claude.go` · `DetectTurnExhaustion`
✗ Motor de eventos que lança, junta e cancela ações de conectores por Subscription, com GateError bloqueando no primeiro join que falha e estados running/joined/cancelled/drained — `internal/ralph/engine.go` · `Engine.Emit`

### phiresky/ripgrep-all — garimpar

- Código: 92 arquivos, 47 KB; linguagens: rs 24 arq.; licença detectada: AGPL (modelo: AGPL (LICENSE.md))
- Serve ao zylos: A arquitetura de trait FileAdapter + recursão + cache de extração serve de referência para o pipeline de ingestão e fatiamento do F22 (22.4) e para o RAG multimodal do 34.7, evitando reimplementar detecção de tipo e extração de PDFs/arquivos/e-mails. O adaptador SQLite e o de mbox também podem inspirar conectores de leitura. Por ser AGPL, usar como inspiração ou processo externo, não copiar código no repositório do zylos.
- Já no plano: 22.3, 22.4, 22.8 (F22) cobrem busca/fatiamento/índice; 34.7 cobre RAG multimodal. A extração de texto bruto de formatos variados não aparece explicitamente no índice.

✓ Trait de adaptadores que converte arquivos em texto, com metadados de matchers por extensão e mime type, versionamento de cache e recursão dentro de arquivos — `src/adapters.rs` · `FileAdapter`
✓ Recursão sobre adaptadores com limite de profundidade de arquivos aninhados (zip dentro de tar etc.) — `src/preproc.rs` · `loop_adapt`
✓ Escolha de adaptador por extensão ou mime (tree_magic) em modo 'accurate' — `src/preproc.rs` · `choose_adapter`
✓ Cache de saída dos adaptadores comprimido com zstd, com teto de tamanho e descarte transparente — `src/caching_writer.rs` · `async_read_and_write_to_cache`
✓ Chave de cache dependente dos adaptadores ativos e versão do adaptador — `src/preproc_cache.rs` · `CacheKey`
✓ Adaptador que extrai texto de bancos SQLite diretamente — `src/adapters/sqlite.rs` · `SqliteAdapter`
✓ Suporte a e-mails aninhados com anexos (mbox/eml), útil para ingestão de corpora de comunicação — `src/adapters/mbox.rs` · `MboxAdapter`
✓ Adaptadores nativos de zip, tar e descompressão genérica implementados em Rust — `src/adapters/decompress.rs` · `DecompressAdapter`

### traycerai/traycer — garimpar

- Código: 14279 arquivos, 51 KB; linguagens: ts 5166 arq., tsx 1761 arq., cjs 37 arq., mjs 35 arq., java 19 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria de referência para o F20 (daemon/serviço do sistema): journaling de transições e ativação com probes por SO (launchd, systemd, WSL), grant de adoção com nonce e ack de spawn, e álgebra de evidências fail-closed para decidir entre 'presente/ausente/indeterminado' ao detectar o serviço. São padrões transferíveis para Rust, não código reaproveitável diretamente.
- Já no plano: parcialmente: F20 (20.1 supervisor, 20.2 serviço do Windows, 20.3 systemd/launchd) cobre o básico; o journaling de transições/ativação e os probes de mundo por SO não estão no plano

✓ Grant de adoção de inicialização do host: arquivo com nonce, validade por janela de tempo fail-closed, lease que segura a capacidade do pai até o filho confirmar o spawn com ack — `clients/shared/host-start-adoption/index.ts` · `publishHostStartAdoption`
✓ Consumo atômico do grant que recusa prova expirada, órfã ou de início manual sem roubá-la, retornando um resultado tipado em vez de booleano — `clients/shared/host-start-adoption/index.ts` · `consumeHostStartAdoption`
✓ Álgebra de evidências de ciclo de vida com registros duráveis decodificados, sentinela booleana e reparo canônico por versão — `clients/shared/host-lifecycle/index.ts` · `decodeDurableRecord`
✓ Journal de transição do substrato com fases, governador de eligibilidade e registro de falha/saúde sustentada — `clients/shared/host-lifecycle/index.ts` · `advanceTransitionJournal`
✓ Journal de ativação de instalação com fases tipadas (ACTIVATION_PHASES) e avançar/falhar/concluir versionado — `clients/shared/host-lifecycle/index.ts` · `advanceActivationJournal`
✓ Parsers por SO do estado do serviço: launchctl print no macOS e unit-file do systemd com classificação de linger no Linux — `clients/shared/host-lifecycle/index.ts` · `parseLaunchctlPrintFields`
✓ Protocolo com registros de mensagens versionados separados por domínio (auth, persistence) obtidos via registro em vez de esquemas crus — `protocol/src/index.ts` · `persistenceRecordRegistry`
✓ Adaptadores de lane por classe de dados que decodificam o contrato de fio em envelopes do runtime de réplicas, sem projetar nem renderizar — `clients/shared/epic-lanes/index.ts` · `createEpicStateLaneAdapter`

### trycua/cua — garimpar

- Código: 11923 arquivos, 86 KB; linguagens: rs 2000 arq., py 944 arq., ts 755 arq., sh 461 arq., tsx 350 arq.; licença detectada: MIT (modelo: MIT no repositório, mas vários arquivos centrais trazem cabeçalho FSL-1.1-MIT (licença funcional, não MIT); conferir crate a crate)
- Serve ao zylos: O cua-bench é um modelo concreto de harness de avaliação de agentes com tarefas de desktop verificáveis (setup/evaluate/solve), útil como referência para evals (cf. 22.6 e benchmark do F30). O lume e o driver de computer-use são infra de VM macOS/computer-use fora do escopo do plano. O resto (spaces, notch, viewer) é produto de UI sem paralelo no zylos.
- Já no plano: parcialmente: sandbox/executores (17.x), benchmark (30.10, 26.7) e evals de RAG (22.6) cobrem o espírito, mas nada de harness de tarefas de desktop com verificação estrutural como o cua-bench

✓ CLI e servidor local para construir, rodar e gerenciar VMs macOS, com subcomandos registrados e telemetria consentida — `libs/lume/src/Main.swift` · `Lume`
✓ Framework de benchmark de agentes em desktop com tarefas declarativas de setup/avaliação (ex.: tarefa KiCad que compara netlists estruturalmente) — `libs/cua-bench/cua_bench/core.py` · `Task`
✓ Ambiente de tarefa instala o KiCad, semeia esquemático inicial e avalia a saída por netlist de referência ou contagem de componentes — `libs/cua-bench/KiCad-task/main.py` · `evaluate`
✓ Carrega um ambiente a partir de main.py externo como módulo Python e cria a Environment correspondente — `libs/cua-bench/cua_bench/core.py` · `make`
✓ App desktop Electron carrega biblioteca nativa, liga bridge IPC e suporta deep link com esquema próprio e modo E2E demo — `apps/cua-spaces-desktop/src/main.ts` · `startNativeHost`
✓ Um único bundle Tauri/React decide a superfície pela label da janela (viewer, pip, main, teleport-picker) — `apps/cua-spaces/src/main.tsx` · `pickSurface`
✓ App React com bridges injetáveis (spaces, teleport, window drag, tray) e clock injetado para testes determinísticos — `apps/cua-spaces/src/App.tsx` · `App`
✓ Pipa e viewer como rotas dedicadas da web app, importadas sob demanda — `apps/cua-spaces-web/src/main.tsx` · `PipView`

### tryghost/ghost — garimpar

- Código: 9991 arquivos, 20 KB; linguagens: ts 2892 arq., tsx 1288 arq., js 847 arq., mjs 60 arq., jsx 51 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A estrutura de skills declarativas com permissões/validação separados e os hooks (.claude/hooks, AGENTS.md) servem de referência para os itens de skills e instruções de projeto (37.12, 37.2, 37.3). O esquema de assinatura de apps com chaves e anti-sobrescrita do app-sdk é referência para a assinatura de plugins/skills com anti-replay (35.4) e integridade (32.9). O pipeline/Frame tipado da api-framework é padrão de referência para as rotas do gateway.
- Já no plano: 37.12, 37.2, 37.3, 32.9, 35.4 (parcialmente); o pipeline tipado e o barramento de eventos não têm item dedicado

✓ SDK de apps com CLI que cria chaves de identidade e assina manifest (ghost-app.json), recusando sobrescrever manifest assinado ou gravar dentro do diretório de chaves, com checagem de caminho canônico e links — `packages/app-sdk/src/cli.ts` · `refuseToOverwrite`
✓ SDK de página que conecta um app dentro do Admin ao Ghost via connect, com escopos, permissões tipadas (AppPermissionKey) e overlays — `packages/app-sdk/src/index.ts` · `connect`
✓ Validação de payloads por esquema JSON nomeado, com catálogo de esquemas e validador isolado — `packages/admin-api-schema/src/index.ts` · `validate`
✓ Framework de API com pipeline em estágios, Frame tipado e define-method com inferência de tipos para controllers — `packages/api-framework/src/index.ts` · `pipeline`
✓ Restrição de decodificadores do libvips aplicada antes de qualquer decodificação de imagem (segurança de processamento nativo), com sharp opcional e timeout — `packages/image-transform/src/index.ts` · `setAllowedDecoders`
✓ Barramento de eventos de domínio com compatibilidade dupla ESM/CommonJS no mesmo pacote — `packages/domain-events/src/index.ts` · `DomainEvents`
✓ Pacote de constantes compartilhadas de checkout com contrato medido contra a API real do Stripe e testado por script de sonda (e2e/scripts/probe-stripe-constraints.ts) — `packages/checkout/src/index.ts` · `CHECKOUT_PORTS`
✗ Estrutura declarativa de skills de agente por diretório (SKILL.md com permissões, referências e validação) espelhada em .agents e .claude, com hooks de setup — `.agents/skills/add-admin-api-endpoint/SKILL.md` · `permissions.md`

### winstonkoh87/athena-public — garimpar

- Código: 1123 arquivos, 60 KB; linguagens: py 195 arq., sh 7 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve pouco como código (é Python e dependente de Supabase/cloud), mas os conceitos são aproveitáveis: quarentena monotônica de memória contaminada com confirmação humana (reforça F14.7 e F35.6), roteador de modo de processamento por complexidade/falhas (relacionado a 34.16/37.9) e diagnóstico de saúde de memória no estilo do 'zylos-cli doutor'.
- Já no plano: Parcialmente: 14.7, 34.20, 35.6 e 37.9 cobrem taint/memória e roteamento; a quarentena monotônica com clear por confirmação humana é o detalhe não coberto explicitamente

✓ CLI com subcomandos init/check/doctor/save/memory que inicializa workspace com diretórios .agent, .context e .framework e marcador .athena_root — `src/athena/__main__.py` · `run_check`
✓ Orquestrador de boot que carrega identidade, memória, orçamento de tokens com auto-compactação e lança um sidecar em processo separado — `src/athena/boot/orchestrator.py` · `apply_diskcache_hardening`
✓ Roteador cognitivo que classifica cada consulta em modos (INSTANT a ULTRADEEP) por regex de complexidade, comandos explícitos (/think, /ultrathink) e contagem de falhas, escalando o modo após 2 tentativas falhas — `scripts/core/orchestration/router.py` · `CognitiveRouter`
✓ CLI de memória com avaliação de saúde, verificação de aprendizados pendentes, esquecimento atômico por frase e quarentena de taint monotônica que só pode ser limpa com confirmação humana explícita — `src/athena/cli/memory.py` · `register_memory_subparser`
✓ Scripts de gancho de segurança que bloqueiam segredos, memória contaminada e comportamento destrutivo como guardas de PreToolUse — `.agent/scripts/security/block_tainted_memory.py` · `block_tainted_memory`
✓ Servidor MCP leve expondo DuckDB como motor OLAP local com validação de nome de tabela contra injeção SQL e teto de 500 linhas por consulta — `src/athena/duckdb_mcp_server.py` · `duckdb_mcp_server`
✓ Edge Function em Supabase que sincroniza logs de sessão do GitHub para o Supabase gerando embeddings com a API do Gemini — `supabase/functions/sync-athena/index.ts` · `syncSessions`
✗ Grande volume de conteúdo não-código: ~30 workflows em Markdown, ~50 documentos de conceitos/protocolos e casos de estudo, mais de 1100 arquivos no total com só ~200 de Python — `docs/META_PATTERNS.md` · `META_PATTERNS`

### abjur/home — descartar

- Código: 426 arquivos, 0 KB; linguagens: sh 2 arq.; licença detectada: LICENSE: YEAR: 2017 COPYRIGHT HOLDER: ABJ (modelo: LICENSE própria de 2017 ( holder ABJ); tema hugo-universal-theme com LICENSE própria)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de deploy que clona o branch gh-pages usando um token e publica o site estático gerado — `_deploy.sh` · `GITHUB_PAT`
✓ Deploy condicionado ao branch master no Travis CI — `_deploy.sh` · `TRAVIS_BRANCH`
✓ Publicação copiando o conteúdo de public/ para o repositório de saída do site — `_deploy.sh` · `site-output`
✓ Pacote R com apenas tema de gráficos e banner para ggplot2 — `R/abj.theme.R` · `abj.theme`
✗ Site construído sobre o tema Hugo universal-theme, com layouts e partials estáticos — `themes/hugo-universal-theme/layouts/index.html` · `index.html`
✗ Conteúdo do blog em RMarkdown com posts jurídicos de 2017 (CNJ, TJSP, CARF) — `content/blog/2017-01-27-numero-cnj.Rmd` · `Rmd`
✗ Dados do site apenas em YAML de template (carrossel, clientes, depoimentos) — `data/carousel/design.yaml` · `design`

### ai-boost/awesome-a2a — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 27C e 27.17–27.19 já cobrem A2A como servidor e cliente no zylos; a lista não agrega código a isso

✓ A árvore contém apenas 6 arquivos de metadados/documentação e um banner, sem nenhum arquivo de código — `README.md` · `awesome-a2a`
✓ Licença MIT cobrindo apenas a documentação da lista — `LICENSE` · `MIT`
✗ Arquivo de diretrizes de contribuição para a lista, não para implementação — `CONTRIBUTING.md` · `CONTRIBUTING`
✗ Configuração de mensagens de commit do repositório da lista — `.gitmessage` · `git`
✗ Banner visual do repositório, confirmando natureza de material de divulgação — `assets/banner.png` · `banner`

### allangrds/awesome-ai — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas um arquivo, README.md, e nenhum código-fonte em nenhuma linguagem — `README.md` · `README`
✗ O resumo declara 1 arquivo e 0 KB, sem bytes de código em nenhuma linguagem — `README.md` · `README`
✗ Não há arquivo de licença no repositório — `README.md` · `README`
✗ Não há Cargo.toml, crates, testes nem qualquer mecanismo implementado — `README.md` · `README`

### anil-matcha/awesome-generative-ai-apps — descartar

- Código: 2311 arquivos, 42 KB; linguagens: js 1114 arq., mjs 137 arq., jsx 111 arq., py 60 arq., ts 38 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente de voz demo que liga Deepgram STT + OpenAI gpt-3.5-turbo + TTS com memória de conversa em lista Python — `ai_agents/AI-Voice-Agent/app.py` · `conversation_memory`
✓ Servidor FastAPI com WebSocket que processa fala e devolve texto e áudio via fila asyncio — `ai_agents/AI-Voice-Agent/server/main.py` · `websocket_endpoint`
✓ Clonador de resumo de conversa que pede JSON estruturado ao LLM com response_format json_object — `ai_agents/AI-Voice-Agent/server/main.py` · `extract_conversation_summary`
✓ Gerador de shorts do YouTube que roda pipeline em subprocesso e mantém registro de jobs em memória (sem persistência) — `video_generation/AI-Youtube-Shorts-Generator/server/main.py` · `run_shorts_pipeline`
✓ App Electron de estúdio de geração que registra provedores locais de inferência — `platforms/Open-Generative-AI/electron/main.js` · `registerLocalInference`
✓ Roteador de SPA em JS vanilla que carrega componentes de studio por página via import dinâmico — `platforms/Open-Generative-AI/src/main.js` · `navigate`
✓ API FastAPI de proxy de agente criativo, essencialmente um shell de rotas — `platforms/Open-AI-Design-Agent/server/app/main.py` · `app`
✓ Apps SaaS样板 repetidos com Stripe checkout e Prisma, sem lógica de agente além de rotas CRUD — `ai_agents/ai-knowledge-base/src/lib/stripe.js` · `stripe`

### anonymouspolar1/annocaselaw — descartar

- Código: 982 arquivos, 22 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe que chama OpenAI/Gemini/OpenRouter para prever desfecho de apelações (affirm/reverse/mixed), com retentativas e tabela de preços — `src/api_helpers.py` · `JudgmentPredictionAPI`
✓ Anotação de casos jurídicos via prompts que pedem JSON com citações literais do texto — `src/api_helpers.py` · `AnnotatorOpenAI`
✓ Avaliação por substring comum mais longa, precisão/recall por intervalos e F1 — `src/eval_helpers.py` · `calculate_score`
✓ Intervalo de confiança por bootstrap de F1 ponderado — `src/eval_helpers.py` · `compute_ci`
✓ Prompts e esquemas de resposta para os 5 tipos de annotation (Facts, Procedural History etc.) — `src/prompts.py` · `response_schema`
✓ Amostragem de casos em treino/validação/teste ignorando anotações vazias — `src/api_helpers.py` · `sample_cases`
✗ A maior parte do repositório são ~980 arquivos .docx de casos judiciais, não código — `data/cases_docx/0001_Caselaw_AZ_1490855-Sasha.docx` · `N/A`

### dvorka-oss/mindforger — descartar

- Código: 1088 arquivos, 41 KB; linguagens: h 274 arq., cpp 220 arq., ts 10 arq., js 3 arq., c 3 arq.; licença detectada: LGPL (modelo: LGPL/GPL v2+ (cabeçalhos GPL v2 no código da lib; o resumo declara LGPL))
- Serve ao zylos: nada
- Já no plano: não

✓ Memória aprende um repositório indexando arquivos Markdown do disco e carregando outlines em memória (cache AST), sem embeddings nem busca vetorial — `lib/src/mind/memory.cpp` · `Memory::learn`
✓ Índice de repositório é uma varredura recursiva com opendir/readdir que separa arquivos por extensão (md, pdf, txt) — `lib/src/repository_indexer.cpp` · `RepositoryIndexer::updateIndexMemory`
✓ Persistência é gravar o outline de volta em arquivo Markdown via FilesystemPersistence — `lib/src/mind/memory.cpp` · `Memory::remember`
✓ A parte de LLM do app é apenas UI de configuração de provedores (OpenAI, Ollama, OpenRouter) em diálogos do Qt — `app/src/qt/dialogs/add_llm_provider_dialog.h` · `add_llm_provider_dialog`
✓ Exportação limitada a HTML/Markdown/CSV do acervo de outlines — `lib/src/mind/memory.cpp` · `Memory::exportToCsv`
✓ UI de produtividade (kanban, Eisenhower, tags, FTS) em Qt Widgets, sem relação com cockpit web em Leptos — `app/src/qt/kanban_column_model.h` · `kanban_column_model`
✓ Licença do trecho de lib é GPL v2+, incompatível com uso cómodo num projeto proprietário — `lib/src/mind/memory.cpp` · `MindForgerException`

### filipecalegario/awesome-vibe-coding — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: CC0 1.0 Universal  (modelo: CC0 1.0 Universal)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença CC0 1.0 Universal, domínio público — `LICENSE` · `CC0 1.0 Universal`
✗ Repositório com 11 arquivos, todos documentação/markdown, sem nenhuma linguagem de código (bytes de código: nenhuma) — `README.md` · `awesome-vibe-coding`
✗ Contém lista de recursos organizada como curadoria, com versão traduzida para chinês — `README-CN.md` · `README-CN`
✗ Versão traduzida para japonês da mesma lista, confirmando natureza só de documentação — `README-JP.md` · `README-JP`
✗ Versão traduzida para coreano, sem código associado — `README-KR.md` · `README-KR`
✗ Lista curada em português, sem implementação — `README-PT.md` · `README-PT`
✗ Arquivo de acompanhamento de itens a testar, ainda como documentação, não como código executável — `to-test.md` · `to-test`
✗ Configuração local de ferramenta de agente de código (settings), não funcionalidade do próprio repositório — `.claude/settings.local.json` · `settings.local.json`

### heman10x-ngu/openjev-verdict-2.0 — descartar

- Código: 191 arquivos, 62 KB; linguagens: py 54 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de decisão não autoregressivo baseado em GLiClass/ModernBERT que avalia consultas tipadas em lote, com calibração por temperatura e fallback ONNX — `core/engine_encoder.py` · `DecisionEngine`
✓ Calibração post-hoc com temperatura escalar ajustada via L-BFGS e persistência em JSON — `core/calibration.py` · `TemperatureCalibrator`
✓ Orquestrador de DAG topológico que interrompe nós dependentes quando o pai abstenhe — `core/dag.py` · `DecisionDAG`
✓ Adapter causal que lê logits da última posição em slots de resposta de token único com validação de fronteira de tokenização — `core/engine_causal.py` · `CausalDecisionAdapter`
✓ Contrato de formatação de prompt/labels compartilhado entre treino, inferência ONNX e navegador — `core/formatting.py` · `build_model_input`
✓ Glossário semântico de 77 intenções bancárias (Banking77) para classificação zero-shot — `core/banking_glossary.py` · `BANKING_GLOSSARY`
✓ Servidor HTTP estático simples para o demo WebGPU com proteção contra directory traversal — `webgpu-demo/server.js` · `MIME_TYPES`
✓ Perda composta CE+Brier e cálculo de ECE com estratégias equal_width/equal_mass/adaptive — `core/calibration.py` · `compute_ece`

### hesreallyhim/awesome-claude-code — descartar

- Código: 56 arquivos, 35 KB; linguagens: py 21 arq.; licença detectada: LICENSE: Awesome Claude Code © 2026 by hesreallyhim is licensed under Creative Commons Attribution-NonCommercial-NoDerivatives 4. (modelo: CC BY-NC-ND 4.0 (não comercial, sem derivados — incompatível com reaproveitamento))
- Serve ao zylos: nada
- Já no plano: não

✓ Gera o README a partir de um CSV-fonte e config.yaml, com validação fail-closed de categorias — `generate_readme.py` · `load_active_rows`
✓ Formata entradas markdown com badges Shields.io, escapando HTML de campos enviados por terceiros — `resources/awesome-list-entry-formatter.py` · `format_entry`
✓ Valida categorias e subcategorias contra config.yaml, compartilhado entre scripts e bot de issue — `resources/categories.py` · `subcategory_error`
✓ Gera IDs opacos aleatórios de 8 caracteres hexadecimais — `resources/ids.py` · `generate_resource_id`
✓ Adiciona recurso ao CSV com guarda contra duplicidade de link e modo --dry-run — `resources/add_resource.py` · `link_exists`
✓ Reclassifica uma linha do CSV in-place, validando a categoria alvo — `resources/move_resource.py` · `find_row_indices`
✗ Pipeline de submissão de recursos: issue form → aprovação → append no CSV → abrir PR via gh CLI — `resources/create_resource_pr.py` · `create_resource_pr / main`

### indutny/bn.js — descartar

- Código: 21 arquivos, 104 KB; linguagens: js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa aritmética de inteiros grandes em JS com palavras de 26 bits e representação interna em array — `lib/bn.js` · `BN`
✓ Faz parsing de números hexadecimais e em bases 2-36 com endianidade be/le — `lib/bn.js` · `_parseHex`
✓ Gera código de multiplicação combinada otimizada por tamanho de operando — `util/genCombMulTo.js` · `genCombMulTo`
✓ Tém aritmética modular em contexto de redução (Montgomery para primos como k256) — `lib/bn.js` · `redSqr`
✓ Compara desempenho contra BigInt, bignum, bigi, sjcl e outras bibliotecas de BigInt em JS — `benchmarks/index.js` · `add`
✓ Gera código de multiplicação desenrolada de 10x10 palavras para benchmark — `util/genCombMulTo10.js` · `genCombMulTo`

### jaraco/zipp — descartar

- Código: 37 arquivos, 18 KB; linguagens: py 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (MIT historicamente, mas não confirmado no resumo))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa interface Traversable (Path) sobre zipfile, com iterdir, glob e leitura de texto/binário — `zipp/__init__.py` · `Path`
✓ Subclasse de ZipFile que adiciona diretórios implícitos à namelist — `zipp/__init__.py` · `CompleteDirs`
✓ Subclasse que memoriza namelist com functools.cached_property para consulta rápida — `zipp/__init__.py` · `FastLookup`
✓ Tradutor de padrões glob para regex com restrição de ** por segmento — `zipp/glob.py` · `Translator`
✓ Camada de compatibilidade que expõe zipp.Path como zipfile.Path em namespace — `zipp/compat/overlay.py` · `HashableNamespace`
✓ Mix-in para salvar estado de __init__ e permitir pickle — `zipp/__init__.py` · `InitializedState`
✓ Utilitários de functools reimportados de jaraco.functools para salvar argumentos de método — `zipp/_functools.py` · `save_method_args`

### jefoshub/stf-ilhas — descartar

- Código: 12 arquivos, 6 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Raspagem interativa do portal de jurisprudência do STF com menu no terminal para escolher classe de acórdãos (ADI ou HC) — `main.py` · `choice`
✓ Automatiza navegador Chrome via Selenium e extrai campos de cada acórdão (relator, partes, ementa, decisão) — `main.py` · `Chrome`
✓ Monta URLs de busca fixas com filtros de data e órgão julgador para ADIs e HCs — `main.py` · `chrome_options`
✓ Percorre paginação clicando no próximo link do paginator da página — `main.py` · `pagination`
✓ Acumula registros em DataFrame do pandas e grava CSV a cada iteração — `main.py` · `dataset`
✓ Trata quebras exigindo intervenção manual do usuário para retomar a raspagem — `main.py` · `input`
✓ Projeto de mestrado com comentários de orientadores e última verificação em 2022, sem testes nem CI — `main.py` · `MÓDULO 1 - RASPAGEM DE DADOS`
✗ Sem arquivo de licença; inclui chromedriver.exe binário no repositório — `requirements.txt` · `requirements.txt`

### juanmanuel252022-arch/system_prompts_leaks — descartar

- Código: 117 arquivos, 14 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (não declarada))
- Serve ao zylos: Poderia servir apenas como referência qualitativa de estilo de prompts (ex.: tom conciso do Claude Code no F37), mas não há código, função ou mecanismo aproveitável; e usar prompts vazados de terceiros traz risco jurídico sem licença.
- Já no plano: não (F37 cobre paridade de comportamento por implementação própria, não por vazamentos)

✓ O único arquivo de código é o prompt do Claude Code em JS, que é texto de instrução, não lógica executável do zylos — `Anthropic/claude-code.js` · `WebFetch`
✓ Diretórios organizam leaks por fornecedor, sem qualquer biblioteca ou runtime — `Anthropic/claude-code.md` · `claude-code`
✓ Conteúdo de prompt de memória do Claude.ai é documentação vazada, não implementação — `Anthropic/claude-ai-memory-system.md` · `memory`
✗ O repositório é composto de arquivos .md com textos de prompts de sistema de vários fornecedores (Anthropic, Google, OpenAI, xAI, Perplexity), sem código de execução — `readme.md` · `readme`
✗ Arquivos descrevem ferramentas como tool-web-search e tool-python apenas como documentação de comportamento de produto de terceiros — `OpenAI/tool-web-search.md` · `tool-web-search`
✗ Inclui workflows prontos de CI de terceiros (claude-code-review), não mecanismo próprio — `.github/workflows/claude-code-review.yml` · `claude-code-review`
✗ Sem arquivo de licença na árvore — `.gitignore` · `gitignore`

### logicrw/awesome-jev-projects — descartar

- Código: 1271 arquivos, 109 KB; linguagens: mjs 35 arq., tsx 15 arq., ts 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Front-end React que renderiza catálogo de projetos com filtros, busca e localização; nenhum código de agente ou gateway — `src/App.tsx` · `function App`
✓ Renderização estática do mesmo app para o site — `src/entry-server.tsx` · `renderHome`
✓ Ponto de entrada que apenas monta o React e escolhe o idioma pela URL — `src/main.tsx` · `initialSnapshot`
✓ Componente de sorteio aleatório de projeto (gamificação do catálogo), não executa nada — `src/components/GachaDialog.tsx` · `GachaDialog`
✓ Botão de copiar comando git clone para a área de transferência, utilitário de UI — `src/components/CopyCloneButton.tsx` · `CopyCloneButton`
✓ Componente de cartão 'projeto do dia', derivado de discovery.mjs, sem lógica de IA — `src/components/DailyProject.tsx` · `DailyProject`
✓ Workflow de CI que só valida/deploya o site Pages, não há servidor de modelos — `.github/workflows/deploy-pages.yml` · `deploy-pages`

### luongnv89/claude-howto — descartar

- Código: 875 arquivos, 28 KB; linguagens: sh 41 arq., py 29 arq., js 11 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é material didático para usuários do Claude Code; os hooks em shell/python são exemplos isolados, não um motor reutilizável, e o plano já cobre ganchos de laço do agente (37.3), auditoria (16.8, 35.1) e verificação de dependências (13.9, 35.11) com mecanismo próprio mais forte.
- Já no plano: 37.3 (ganchos do laço do agente), 37.4 (modos de permissão), 34.1 (classificador de risco de comando), 13.9/35.11 (auditoria de dependências), 35.1 (recibos de execução), 37.2 (instruções de projeto em arquivo)

✓ Rastreador de uso de contexto por sessão: conta tokens do transcript (tiktoken ou estimativa ~4 chars/token), salva pré-contagem em arquivo temporário isolado por session_id e reporta delta no evento Stop — `06-hooks/context-tracker-tiktoken.py` · `handle_stop`
✓ Versão sem dependências do mesmo rastreador, usando estimativa por caracteres — `06-hooks/context-tracker.py` · `count_tokens_estimate`
✓ Hook PostToolUse que detecta manifest de dependências (package.json, Cargo.toml, go.mod etc.) e roda npm audit, pip-audit, cargo audit, govulncheck, bundler-audit e trivy — `06-hooks/dependency-check.sh` · `ISSUES_FOUND`
✓ Hook PreToolUse que bloqueia comandos destrutivos (rm -rf /, fork bomb, mkfs) com padrões regex e registra decisão BLOCK/WARN/ALLOW em audit.log — `06-hooks/pre-tool-check.sh` · `BLOCKED_PATTERNS`
✓ Hook que roda testes (npm test, pytest, go test, cargo test) antes de git commit e bloqueia com exit 2 em falha — `06-hooks/pre-commit.sh` · `COMMAND`
✓ Hook que formata código in-place conforme extensão (prettier, black, gofmt, rustfmt) após Write — `06-hooks/format-code.sh` · `FILE_PATH`
✓ Hooks de notificação Slack/Discord/email em git push, com escape JSON puro em bash (json_string) e truncamento seguro de UTF-8 — `06-hooks/notify-team.sh` · `json_string`
✗ Maioria do repositório é documentação/tutorial em Markdown (skills .claude/skills/*/SKILL.md, slash commands 01-slash-commands/*.md, subagentes 04-subagents/*.md, configs MCP em JSON), traduzido para fa/ e ja/ — `CATALOG.md` · `INDEX.md`

### microsoft/web-dev-for-beginners — descartar

- Código: 13878 arquivos, 49 KB; linguagens: js 24 arq., vue 11 arq., py 5 arq., mjs 3 arq., jsx 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Jogo de digitação em JavaScript puro manipulando DOM, sem relação com agentes — `4-typing-game/solution/index.js` · `startGame`
✓ Jogo de nave em canvas com loop requestAnimationFrame e lógica de colisão, projeto didático — `6-space-game/solution/app.js` · `loop`
✓ API Express de banco em memória para aula de REST, persistência apenas em objeto JS — `7-bank-project/api/server.js` · `db`
✓ App de banco com localStorage e roteador caseiro para ensinar SPA — `7-bank-project/solution/app.js` · `updateRoute`
✓ Extensão de navegador chamando API de carbono via axios, tutorial de chrome.runtime — `5-browser-extension/solution/src/index.js` · `displayCarbonUsage`
✓ Exemplo didático de LangChain com uma única invocação de LLM, 320 bytes — `10-ai-framework-project/code/python/app.py` · `ChatOpenAI`
✓ App Vue de quiz apenas com roteamento e componente de saudação — `quiz-app/src/App.vue` · `QuizGreeting`

### noirblancrouge/youngserif — descartar

- Código: 126 arquivos, 13 KB; linguagens: py 5 arq.; licença detectada: sem arquivo de licença (modelo: OFL (OFL.txt presente; sem arquivo de licença de código))
- Serve ao zylos: nada
- Já no plano: não

✓ Script de imagem promocional da fonte usando drawbot_skia e fontTools, desenhando 'AaBb' e metadados de git — `documentation/image1.py` · `draw_auxiliary_text`
✓ Script do template que reescreve URLs do README e gera OFL.txt com copyright do ano atual — `scripts/customize.py` · `lose`
✓ Script de primeira execução que cria .init.stamp para não rodar de novo e fixa dependências com pip freeze — `scripts/first-run.py` · `touch`
✓ Parser YAML simplista que extrai familyName e lista de fontes de sources/config.yaml — `scripts/read-config.py` · `parser`
✓ Script que baixa plist de filtro de glifos do repositório glyphsets e grava em sources — `scripts/update-custom-filter.py` · `requests`
✗ Artefatos binários de fontes (TTF/OTF/woff2) e relatórios fontbakery/diffbrowsers, não código funcional — `fonts/variable/Young-Serif[wght].ttf` · `Young-Serif[wght]`

### onmyway133/awesome-jev — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código-fonte; a árvore tem apenas 4 arquivos de metadados e documentação — `README.md` · `nenhum (arquivo sem código)`
✗ Nenhuma linguagem de programação detectada (bytes de código: nenhuma) e nenhum trecho de código central disponível — `CONTRIBUTING.md` · `nenhum (arquivo sem código)`
✗ Licença MIT presente apenas como arquivo de licença padrão, sem código ao qual se aplique — `LICENSE` · `nenhum (arquivo sem código)`
✗ Único arquivo técnico é um .gitignore, sem qualquer implementação de agentes, gateway, MCP ou RAG — `.gitignore` · `nenhum (arquivo sem código)`
✗ Não há funções, structs ou símbolos em nenhum arquivo — impossível avaliar mecanismo concreto pelo código — `README.md` · `nenhum (arquivo sem código)`

### python/importlib_metadata — descartar

- Código: 69 arquivos, 60 KB; linguagens: py 18 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa descoberta de entry points com parser próprio de seções e seleção imutável — `importlib_metadata/__init__.py` · `EntryPoint`
✓ Converte metadados de pacote para JSON conforme PEP 566 — `importlib_metadata/_adapters.py` · `Message`
✓ Cache de método por instância sobre functools.lru_cache — `importlib_metadata/_functools.py` · `method_cache`
✓ Utilitários de iteração como bucket e unique_everseen copiados de more_itertools — `importlib_metadata/_itertools.py` · `bucket`
✓ Context manager de captura de exceções reutilizável — `importlib_metadata/_context.py` · `ExceptionTrap`
✓ Dicionário default congelável para evitar mutação durante iteração — `importlib_metadata/_collections.py` · `FreezableDefaultDict`
✓ Limpeza do meta_path e restauração do finder da stdlib para testes — `conftest.py` · `remove_importlib_metadata`
✓ Benchmarks de discovery, entry_points e import time — `exercises.py` · `discovery_perf`

### qwikdev/qwik — descartar

- Código: 5558 arquivos, 31 KB; linguagens: ts 1182 arq., tsx 752 arq., js 72 arq., rs 26 arq., mjs 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de criação de projetos Qwik que valida versão do Node e orquestra scaffolding interativo — `packages/create-qwik/index.ts` · `runCli`
✓ Plugin ESLint com regras específicas do framework Qwik (escopo lexical, loaders, JSX) — `packages/eslint-plugin-qwik/index.ts` · `qwikEslint9Plugin`
✓ Servidor MCP em Node/stdio que expõe ferramentas de inspeção de páginas Qwik e busca em documentação embutida — `packages/mcp/src/server.ts` · `createMcpServer`
✓ Plugin Vite que faz ponte MCP para o dev server com descoberta por arquivo de sessão e token Bearer, restrito a loopback — `packages/mcp/src/index.ts` · `qwikMcp`
✓ CLI MCP que descobre sessões em node_modules/.cache/qwik-mcp e repassa chamadas ao dev server — `packages/mcp/src/cli.ts` · `readProjectInfo`
✓ Plugin Vite/Rolldown do compilador (optimizer) do Qwik — `packages/qwik-vite/src/index.ts` · `qwikVite`
✓ Biblioteca DOM sintético usada para parse de HTML fora do navegador — `packages/qwik-dom/lib/index.js` · `createIncrementalHTMLParser`
✓ Helpers de autenticação Supabase para Qwik (cliente browser e servidor) — `packages/supabase-auth-helpers-qwik/src/index.ts` · `createBrowserClient`

### rohitg00/ai-engineering-from-scratch — descartar

- Código: 18763 arquivos, 320 KB; linguagens: py 1736 arq., js 815 arq., ts 628 arq., sh 278 arq., rs 130 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Site do curso é JavaScript estático que renderiza fases e lições do currículo, com tema e modal de navegação — `site/app.js` · `renderPhases`
✓ CLI de prática que avalia soluções de exercícios Python contra testes e fixtures por camadas (examples, properties, edge) — `scripts/practice/run.py` · `evaluate`
✓ Roteiro de captura de transcrições do protocolo A2A (agent cards, SendMessage, GetTask, webhooks, assinatura JWS do card) — `manuals/a2a-101/capture/run.py` · `scenario_cards`
✓ Kit de captura de lição sobre sandboxes Docker com mascaramento de segredos por regex (tokens, portas, digests) — `manuals/docker-sandboxes-101/capture/run.py` · `mask_text`
✓ Captura determinística de lição LangChain/LangGraph bloqueando rede externa via getaddrinfo local-only — `manuals/langchain-101/capture/run.py` · `guard_network`
✓ Lições de certificação são Markdown + quiz JSON + main.py de exercício, sem biblioteca de agentes — `certifications/claude/lessons/16-multi-agent-orchestration-and-delegation/code/main.py` · `main`
✓ CI do repo gera cheatsheets, traduções e book, não testes de agente em Rust — `.github/workflows/curriculum.yml` · `curriculum`
✗ Skills do Claude Code no repo são documentos de curso (figuras, aulas, entrevistas), não habilidades de execução — `.claude/skills/interview-prep/SKILL.md` · `SKILL.md`

### tropicai-research/bluexv2 — descartar

- Código: 20 arquivos, 60 KB; linguagens: py 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera legendas técnicas em português para imagens de questões usando Gemini via OpenRouter, escrevendo de volta em JSON de questões — `dataset_pipeline/generate_captions.py` · `generate_caption`
✓ Decomponde gabaritos oficiais em critérios binários de correção via Sabiá-4 (Maritaca) com retry e checkpoints — `dataset_pipeline/generate_marking_criteria.py` · `generate_criteria`
✓ Avaliador LLM-as-a-Judge que julga respostas contra rúbrica com esquema JSON estrito e normalização de critérios — `evaluation/evaluate_answers.py` · `evaluate_with_sabia`
✓ Executa inferência em dezenas de modelos via OpenRouter/Maritaca, resolvendo placeholders de imagem e paralelizando com semáforos — `inference/run_inference.py` · `load_questions_from_hf`
✓ Substitui placeholders [IMAGE N] por legendas de imagem nos enunciados e gabaritos — `inference/run_inference.py` · `_resolve_captions`
✓ Escrita atômica de JSON via arquivo temporário + os.replace para persistência segura — `evaluation/evaluate_answers.py` · `safe_write_json`
✗ Resultados do benchmark e acordos humanos são apenas JSONs de dados, não código — `results/capability_scores.json` · `capability_scores`

### uhlerlab/morph — descartar

- Código: 69 arquivos, 97 KB; linguagens: py 28 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa o modelo MORPH em PyTorch para prever resposta de expressão gênica a perturbações, com encoders e cross-attention sobre matriz de gene sets — `morph/model.py` · `MORPH`
✓ Dataset PyTorch que carrega dados AnnData de células únicas e mapeia alvos de perturbação para embeddings (DepMap, one-hot) — `morph/dataset.py` · `SCDataset`
✓ Pipeline de treino/validação com argparse, seed, early stopping e salvamento de config/splits — `morph/run.py` · `train_validate`
✓ Avaliação com métricas R², RMSE, pearson/spearman e MMD por perturbação — `morph/evaluate.py` · `evaluate_single_model`
✓ Subprojeto de active learning para escolher perturbações a rotular, com warm-up e schedules de alpha/beta — `analysis/active_learning/src/run.py` · `train_warmup_model`
✓ Scripts shell que orquestram treino e avaliação em loops de datasets/seeds/representações — `morph/run.sh` · `null_label`

### uthealth-ontology/evo — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: 
- Já no plano: não

✗ O repositório tem apenas 4 arquivos e nenhuma linguagem de código detectada (0 bytes de código) — `README.md` · `(nenhum símbolo — arquivo sem código executável)`
✗ O conteúdo central é uma ontologia em formato OWL/XML, não software — `evo.owl` · `(nenhum símbolo — documento de ontologiaOWL)`
✗ Catálogo de resolução de IRIs típico de projetos OWL, sem lógica de programa — `catalog-v001.xml` · `(nenhum símbolo — apenas mapeamento de URIs)`
✗ Licença do repositório é Apache-2.0, mas não há software a reutilizar — `LICENSE` · `(nenhum símbolo — texto legal)`
✗ Nenhuma função, struct ou classe aparece em qualquer arquivo da árvore — `evo.owl` · `(ausente em todo o repositório)`

### vercel-labs/json-render — descartar

- Código: 1793 arquivos, 27 KB; linguagens: ts 263 arq., svelte 165 arq., tsx 162 arq., swift 25 arq., js 9 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Define um núcleo com schema de spec, streaming por patches RFC 6902 e parser de stream misto (chat + GenUI), todo em TypeScript — `packages/core/src/index.ts` · `createSpecStreamCompiler`
✓ Gera código a partir do spec com travessia de árvore e serialização de props — `packages/codegen/src/index.ts` · `CodeGenerator`
✓ Painel de devtools em React que inspeciona spec, estado, ações e stream de mensagens do AI SDK — `packages/devtools-react/src/index.tsx` · `JsonRenderDevtools`
✓ Diretivas padrão de template (format, math, i18n) para expressões em props — `packages/directives/src/index.ts` · `standardDirectives`
✓ Validação estrutural de spec com correção automática — `packages/core/src/index.ts` · `validateSpec`
✓ Catálogo de componentes com prompt template e inferência de tipos — `packages/core/src/index.ts` · `defineCatalog`
✗ Exemplos de uso são apps Next.js com rotas de API e widgets, não bibliotecas reutilizáveis em Rust — `examples/dashboard/app/api/v1/widgets/route.ts` · `route`

### volcengine/verl — descartar

- Código: 1282 arquivos, 110 KB; linguagens: py 335 arq., sh 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é código Python de treinamento RL em cluster de GPU, sem componente de gateway de modelos, execução de ferramentas, MCP ou cockpit reaproveitável em Rust. No máximo inspiração conceitual (sticky sessions/least-loaded no roteador), mas o zylos já cobre roteamento no gateway (F18/F25).
- Já no plano: não

✓ Treina modelos com algoritmos de RL rodando workers distribuídos em Ray, com integração a vLLM e SGLang como motores de rollout — `setup.py` · `extras_require`
✓ Balanceador de carga global com sessão sticky (LRU request_id→server) e seleção least-loaded entre réplicas de rollout — `verl/workers/rollout/router.py` · `GlobalRequestLoadBalancer`
✓ Configurações de engine para paralelismo Megatron (TP/PP/EP/CP) e FSDP com offload de parâmetros e otimizador — `verl/workers/config/engine.py` · `McoreEngineConfig`
✓ Ferramenta CLI que mescla checkpoints FSDP/Megatron/VeOmni de volta ao formato HuggingFace — `verl/model_merger/__main__.py` · `FSDPModelMerger`
✓ Gerenciador de ambiente uv com um único lock universal, extras mutuamente exclusivos por backend e prefetch para cache em Docker — `manage_envs.py` · `CONFLICT_SETS`
✓ CI gigante de e2e por backend e hardware (vLLM, SGLang, Ascend NPU, ROCm), irrelevante para o pipeline Rust do zylos — `.github/workflows/e2e_ppo_trainer.yml` · `e2e_ppo_trainer`
✓ Buffer de memória 1-D contíguo para zerar/reparticionar tensores no engine Megatron — `verl/workers/engine/megatron/utils/memory.py` · `MemoryBuffer`

### vshulcz/deja-vu — descartar

- Código: 2281 arquivos, 183 KB; linguagens: go 844 arq., py 18 arq., sh 16 arq., mjs 16 arq., js 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O conceito de recall/blame/fix sobre sessões passadas poderia inspirar o item 34.20 (memória em três camadas), mas o plano já cobre memória semântica (F22) e rastro (14.6). Os parsers de formatos de sessão de dezenas de harnesses teriam valor só se o zylos precisasse importar histórico externo, o que não está no escopo.
- Já no plano: F22 (22.1-22.8), 34.20, 14.6

✓ Indexa transcrições de sessões de agentes de código da máquina e responde perguntas de recall, blame e fix a partir delas — `cmd/deja/main.go` · `loadFileSources`
✓ Registra ferramentas de recall, blame, fix e how que o host chama antes de editar, rodar comandos ou planejar — `extensions/dsh/index.js` · `defineTool`
✓ Monta a chamada do binário com proteção contra queries começando com travessão e paginação de recall com limit/offset — `extensions/dsh/lib.js` · `recallArgv`
✓ Detecta se o instalador já wireou hooks/MCP para não injetar recall duas vezes no host — `extensions/kimi/lib.mjs` · `installerOwns`
✓ Resolve o binário deja em ordem (env, PATH, locais conhecidos) antes de executar hooks — `extensions/grok/lib.mjs` · `resolveDeja`
✓ Exibe hooks de fim de sessão e de chamadas de ferramenta que injetam contexto adicional no turno do agente — `cmd/deja/main.go` · `runHookPromptMode`
✓ Cache de prompt e quadro de notas por sessão com limites de linhas, sessões e TTL — `extensions/dsh/lib.js` · `noteBoard`
✗ Constrói e busca um índice em disco das sessões passadas, com versionamento do formato que força rebuild completo quando parsers mudam — `internal/index/index.go` · `rebuildInProgress`

### web-infra-dev/midscene — descartar

- Código: 3911 arquivos, 15 KB; linguagens: ts 855 arq., tsx 199 arq., mjs 42 arq., hpp 7 arq., js 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código direto (TypeScript, acoplado a Playwright/Puppeteer e ADB). A única ideia já prevista no plano é gravação de fluxo virando skill/script (35.9), que o plano cobre melhor.
- Já no plano: 35.9 (rotina por demonstração) cobre a ideia do gravador; automação de navegador já entra em 32.14 e F25

✓ Agente para Android que envolve ações de dispositivo (voltar, home, apps recentes, shell ADB) num espaço de ações do modelo, com criação de agente a partir de dispositivo ADB — `packages/android/src/agent.ts` · `AndroidAgent`
✓ Agente para computador local e via RDP, com criação de dispositivos locais e RDP e conexão antes de agir — `packages/computer/src/agent.ts` · `agentForComputer`
✓ CLI que executa scripts YAML de automação (arquivos, concorrência, retry, headed, keepWindow) em vez de modo por URL — `packages/cli/src/index.ts` · `runFrameworkTestConfig`
✓ Empacotamento de ferramentas do agente Android como CLI com prefixo removido (android_) — `packages/android/src/cli.ts` · `runToolsCLI`
✓ Adaptador de dispositivo via scrcpy/ADB para controle remoto de Android — `packages/android/src/index.ts` · `ScrcpyDeviceAdapter`
✓ Agentes de teste expostos como definições de nós para runner de testes — `packages/android/src/index.ts` · `androidAgentTestRunnerNodeDefinitions`
✗ Gravador de extensão de Chrome que gera scripts Playwright e YAML a partir da gravação de eventos — `apps/chrome-extension/src/extension/recorder/generators/playwrightGenerator.ts` · `playwrightGenerator`

### wfzyx/von — descartar

- Código: 181 arquivos, 48 KB; linguagens: py 90 arq., ts 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de inferência único (System One) com backend próprio de marcação de opções, não gateway de modelos — `src/von/engine.py` · `VonEngine`
✓ Servidor HTTP FastAPI com compatibilidade TypeSafe e endpoint /v1/systemone — `src/von/server.py` · `system_one_endpoint`
✓ Cliente local/remoto (in-process ou HTTP via httpx) para consultas de decisão — `src/von/client.py` · `VonClient`
✓ Recalibração de confiança por mapa de temperatura com validação cruzada — `src/von/calibrate.py` · `fit_map`
✓ API de conveniência decide/judge/rate para classificação e julgamento sim/não — `src/von/api.py` · `decide`
✓ Detecção de dispositivo (CUDA, ROCm, MPS, OpenVINO, DirectML) para inferência — `src/von/device.py` · `_detect_device`
✗ Chains de decisão declarativas em TOML com runner próprio — `src/von/chains/runner.py` · `runner`
✗ Pacote JS client no repositório, não cockpit Leptos nem app Tauri — `js/src/client.ts` · `client`

### xhtoken/sglang — descartar

- Código: 8411 arquivos, 104 KB; linguagens: py 3266 arq., rs 333 arq., h 79 arq., sh 63 arq., cpp 45 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um motor de inferência/GPU, não um framework de agentes. No máximo, pode servir como provedor backend OpenAI-compatível (o plano F28 já trata provedores locais como endpoints externos) e inspiration pontual no gateway Rust (health/readiness, graceful shutdown — já cobertos em F18).
- Já no plano: F18 (gateway servindo cockpit, saúde, encerramento limpo), F28A (provedores locais), 28.5-28.6 (descoberta e línguas compatíveis)

✓ Gateway Rust de inferência com CLI completa de roteamento entre workers, políticas cache_aware/power_of_two e modo PD disagregado — `sgl-model-gateway/src/main.rs` · `CliArgs`
✓ Servidor axum com rotas OpenAI-completas (chat, completions, rerank, embeddings, responses) delegando a um RouterTrait — `sgl-model-gateway/src/server.rs` · `v1_chat_completions`
✓ API de conversas persistidas com storage de conversas e itens (estilo Responses API) — `sgl-model-gateway/src/server.rs` · `v1_conversations_create`
✓ Router experimental enxuto KV-aware com descoberta de workers, índice de eventos KV e registry de carga ativa com janitor de requisições velhas — `experimental/sgl-router/src/main.rs` · `ActiveLoadRegistry`
✓ Encerramento gracioso com handlers SIGTERM/SIGINT e shutdown do axum — `experimental/sgl-router/src/main.rs` · `shutdown_signal`
✓ Bridge Python↔Rust via pyo3 expondo servidor gRPC de runtime com tokenizer Rust e handle de shutdown — `rust/sglang-grpc/src/lib.rs` · `GrpcServerHandle`
✓ Módulo WASM no gateway para rotas plugáveis — `sgl-model-gateway/src/lib.rs` · `wasm`
✗ Repositório carrega biblioteca extensa de skills para Claude Code (refactor verificado, triagem de incidentes, babysit de PR) — `.claude/skills/mechanical-refactor-verify/SKILL.md` · `SKILL.md`

### yandex/yalm-100b — descartar

- Código: 158 arquivos, 25 KB; linguagens: py 96 arq., sh 6 arq., cpp 3 arq., h 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com código do Megatron-LM da NVIDIA))
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts de treino GPT-2/BERT/ICT com DeepSpeed e paralelismo Megatron (zero stage 3), não infraestrutura de agentes — `megatron_lm/pretrain_gpt2.py` · `pretrain`
✓ Buffer de memória contíguo do Megatron para reduzir fragmentação em GPU via PyTorch/CUDA — `megatron_lm/megatron/memory.py` · `MemoryBuffer`
✓ Pipeline de tokenização e datasets GPT2/BERT/sp para pré-treino — `megatron_lm/megatron/data/dataset_utils.py` · `build_train_valid_test_datasets`
✓ Download de checkpoint de 100B de pesos .pt de um bucket S3 do Yandex — `download/download.sh` · `curl`
✓ Ambiente Docker CUDA 11 com DeepSpeed para rodar o treino — `docker/run.sh` · `docker`
✓ Fusão de kernels CUDA (softmax mascarado) acoplada a PyTorch — `megatron_lm/megatron/fused_kernels/scaled_masked_softmax.cpp` · `scaled_masked_softmax`
✓ Fine-tuning de tarefas GLUE/RACE/zero-shot, fora do escopo de agentes — `megatron_lm/tasks/main.py` · `get_tasks_args`

### yang-song/score_sde_pytorch — descartar

- Código: 82 arquivos, 54 KB; linguagens: py 66 arq., cpp 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de treino/avaliação de modelos de difusão com checkpoints e EMA, em Python, sem qualquer componente de agentes ou serviços — `run_lib.py` · `train`
✓ Implementação de SDEs contínuos (VP, subVP, VE) para geração de imagens — `sde_lib.py` · `VPSDE`
✓ Perda de treino score-matching com weighting por likelihood — `losses.py` · `get_sde_loss_fn`
✓ Geração controlada por máscara (inpainting) e colorização via amostrador Predictor-Corrector — `controllable_generation.py` · `get_pc_inpainter`
✓ Estimativa de log-likelihood não enviesada com traço de Hutchinson e ODE solver do SciPy — `likelihood.py` · `get_likelihood_fn`
✓ Cálculo de FID/Inception score com TensorFlow Hub e TFGAN para avaliação de imagens — `evaluation.py` · `get_inception_model`
✓ Kernels CUDA customizados para ativação fundida e up/down sampling — `op/fused_bias_act.cpp` · `fused_bias_act`
✓ Carregamento de datasets de imagens (CIFAR10, CelebA, LSUN, FFHQ) via TensorFlow — `datasets.py` · `get_dataset`

### zeframlou/call-me — descartar

- Código: 21 arquivos, 69 KB; linguagens: ts 11 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada essencial: o zylos já cobre MCP servidor (27.1) e assinatura/anti-replay (35.4/35.1). No máximo, o padrão de webhook com assinatura Ed25519 e janela anti-replay serve de referência menor; o canal de voz por telefone não está no plano e o código é TypeScript, não Rust.
- Já no plano: não (MCP em 27.1-27.6, assinatura/anti-replay em 35.4/35.1, canais em 15.8)

✓ Servidor MCP stdio expõe ferramentas initiate_call/continue_call/speak_to_user/end_call que fazem o agente ligar para o telefone do usuário — `server/src/index.ts` · `CallManager`
✓ Fábrica de provedores seleciona telefone (Telnyx/Twilio), TTS (OpenAI/Kokoro) e STT por variáveis de ambiente — `server/src/providers/index.ts` · `createProviders`
✓ Servidor HTTP + WebSocket recebe streams de mídia dos provedores, valida token por chamada e extrai só áudio inbound para transcrição — `server/src/phone-call.ts` · `extractInboundAudio`
✓ Verificação de assinatura de webhooks: HMAC-SHA1 do Twilio e Ed25519 com janela anti-replay de 5 min do Telnyx, comparação timing-safe para token de WebSocket — `server/src/webhook-security.ts` · `validateTelnyxSignature`
✓ Túnel ngrok gerenciado com health check periódico e reconexão com backoff exponencial, notando mudança de URL pública — `server/src/ngrok.ts` · `attemptReconnect`
✓ Provedor Telnyx usa Call Control API v2 com streaming bidirecional PCMU e TTS nativo da chamada — `server/src/providers/phone-telnyx.ts` · `startStreaming`
✓ STT usa a Realtime API da OpenAI com VAD no servidor e reconexão automática da sessão de transcrição — `server/src/providers/stt-openai-realtime.ts` · `OpenAIRealtimeSTTSession`

### zeroxleo/ml-master — descartar

- Código: 121 arquivos, 71 KB; linguagens: py 23 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente MCTS com nó virtual raiz, journal de soluções e locks de thread para busca paralela — `agent/mcts_agent.py` · `MCTSAgent`
✓ Loop principal paralelo de passos de busca com ThreadPoolExecutor reenviando nós filhos — `main_mcts.py` · `step_task`
✓ Resultado de experimento devolve o melhor nó (código + métrica de validação) — `__init__.py` · `Experiment`
✓ Servidor Flask de validação de submissões contra dados privados do MLE-Bench — `grading_server.py` · `run_validation`
✓ Roteamento de provedores LLM entre OpenAI e Qwen/DeepSeek por prefixo do nome do modelo — `backend/__init__.py` · `determine_provider`
✓ Cliente OpenAI com backoff para erros de rate limit/timeout e function calling forçado — `backend/backend_openai.py` · `backoff_create`
✓ Esquema JSON de ferramenta para o modelo submeter revisão (is_bug, métrica, summary) — `agent/mcts_agent.py` · `review_func_spec`
✓ Script de execução com limite de tempo, afinidade de CPU e modelos de código/feedback configuráveis — `run.sh` · `TIME_LIMIT_SECS`

### zgcagi/zgcm-1 — descartar

- Código: 7189 arquivos, 21 KB; linguagens: py 1712 arq., sh 36 arq., cpp 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de limpeza de dados em Python com passos de streaming e contadores por decisão (keep/drop), para estágios pretrain/midtrain/posttrain — `data-process/src/zgcm_data_pipeline/core.py` · `Pipeline`
✓ CLI de limpeza por categoria que lê/escreve JSONL e gera manifest e summary — `data-process/src/zgcm_data_pipeline/cli.py` · `build_parser`
✓ Código do Megatron-LM da NVIDIA vendorizado repetido em três cópias (midtrain, pretrain, sft) para treinar o modelo — `midtrain/Megatron-LM/megatron/core/dist_checkpointing/core.py` · `CheckpointingConfig`
✓ Gerenciamento de checkpoints distribuídos do Megatron, sem relação com o runtime de agentes do zylos — `midtrain/Megatron-LM/megatron/core/dist_checkpointing/core.py` · `maybe_load_config`
✓ Configuração de qualidade/dedup/length passada como JSON na linha de comando do pipeline de dados — `data-process/src/zgcm_data_pipeline/stages/midtrain/cli.py` · `main`
✓ Pipeline de midtrain com mistura de datasets e buckets — `data-process/src/zgcm_data_pipeline/stages/midtrain/pipeline.py` · `MIDTRAIN_CATEGORIES`
✗ Datasets de treino para tool use e código agêntico usados apenas como fontes de dados de treinamento — `data-process/src/zgcm_data_pipeline/stages/posttrain/datasets/dolci_tooluse.py` · `DATASET_PROFILES`

### zhihz/openjev — descartar

- Código: 160 arquivos, 50 KB; linguagens: py 62 arq., sh 5 arq., cjs 1 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Runtime de decisão que carrega checkpoint PyTorch, injeta LoRA no encoder Qwen e produz probabilidades por candidato com temperatura por tipo de pergunta — `decisionmaking/runtime.py` · `DecisionRuntime`
✓ Servidor FastAPI local que expõe /decide, /status, /quality e evidências de avaliação casadas por SHA-256 do checkpoint — `decisionmaking/server.py` · `evaluation_evidence`
✓ Baseline de instrução congelada com leitura de próximo-token por rótulo, reuso de KV de prefixo compartilhado e pensamento curto gateado por entropia — `decisionmaking/instruction.py` · `InstructionBaseline`
✓ LoRA mínimo em projeções de atenção (q_proj, v_proj) com pesos base congelados e validação de chaves/valores do adaptador — `decisionmaking/adapters.py` · `inject_lora`
✓ Auditoria de vazamento entre splits por group_id e texto normalizado, com hash SHA-256 de cada split — `decisionmaking/data.py` · `audit_splits`
✓ Encoder Qwen com cache LRU limitado de hidden states e verificação de tokens máximos sem truncamento silencioso — `decisionmaking/encoder.py` · `QwenEncoder`
✓ UI web bilingue (en/zh) com modos base, KV+Debias+DynCal e Adaptive+DynCal sobre candidatos fornecidos pelo usuário — `web/app.js` · `renderResults`
✗ Testes dedicados a modos, calibrador, prefix KV e API indicando projeto de benchmark/avaliação, não infraestrutura de agentes — `tests/test_prefix_kv.py` · `test_prefix_kv`

### leifdiao/vibe-radar — indisponível

repositório inexistente ou privado

### login/device — indisponível

repositório inexistente ou privado

### repos/akshayg999 — indisponível

repositório inexistente ou privado

### repos/github — indisponível

repositório inexistente ou privado

### repos/hkuds — indisponível

repositório inexistente ou privado

### thunlp/lexkairos — indisponível

repositório inexistente ou privado

### xnhyacinth/awesome — indisponível

repositório inexistente ou privado
