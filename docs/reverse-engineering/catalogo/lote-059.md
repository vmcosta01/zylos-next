# Catálogo — lote 059

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 3 · descartar 41 · indisponível 6 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [airaise/claude-channel-googlechat](https://github.com/airaise/claude-channel-googlechat) | garimpar | Servidor MCP funcional de ponte Google Chat <-> Claude Code com controle de acesso por allowlist/pairing e parser de três formatos de evento — mecanismo concreto de canal, mas em TypeScript e dependente de GCP. |
| 2 | [akram012388/cc-dm](https://github.com/akram012388/cc-dm) | garimpar | MCP server real em TypeScript (Bun + SQLite WAL) para mensagens entre sessões Claude Code (DM, broadcast, relay de permissões), com testes; mecanismo de barramento/identidade e relay de aprovação é reaproveitável, mas o zylos já planeja coisas próximas. |
| 3 | [vercel-labs/skills](https://github.com/vercel-labs/skills) | garimpar | CLI TypeScript real e testada que resolve exatamente o ciclo de vida de skills (descoberta, lock, instalação em dezenas de agentes, sanitização e auditoria) e pode inspirar/portar mecanismos para o gerenciador de skills do zylos, embora o plano já cubra parte (37.12, 32.9, 35.4). |
| 4 | [0xbaiqi/claude-sounds-plugin](https://github.com/0xbaiqi/claude-sounds-plugin) | descartar | Plugin de efeitos sonoros para Claude Code (hooks tocam .mp3) em shell/Python/JS; nada relacionado a agentes, gateway ou ferramentas do zylos. |
| 5 | [10xgenomics/txg-mcp](https://github.com/10xgenomics/txg-mcp) | descartar | Servidor MCP em TypeScript que empacota a CLI proprietária do 10x Genomics Cloud para bioinformática; código real mas de domínio específico, sem mecanismo genérico que o plano não cubra já. |
| 6 | [1jehuang/mermaid-rs-renderer](https://github.com/1jehuang/mermaid-rs-renderer) | descartar | Renderizador Mermaid puramente Rust (SVG/PNG) de alta qualidade, mas fora do escopo do zylos: nada no plano cobre ou precisa de renderização de diagramas Mermaid. |
| 7 | [1nickpappas/move-code-quality-skill](https://github.com/1nickpappas/move-code-quality-skill) | descartar | Não há código nenhum: 5 arquivos, 0 bytes de código, sem trechos de código — apenas README, SKILL.md e metadados. |
| 8 | [42crunch-ai/claude-plugins](https://github.com/42crunch-ai/claude-plugins) | descartar | Não há nenhum código real: 28 arquivos, todos Markdown/JSON (marketplace, READMEs e SKILL.md de prompts), sem bytes de código nem licença de raiz. |
| 9 | [4v3ngr/alauncher](https://github.com/4v3ngr/alauncher) | descartar | Launcher de TV Android em Flutter/Dart para organizar apps em categorias com papéis de parede; nada de agentes, gateway, MCP ou qualquer mecanismo aproveitável ao zylos. |
| 10 | [actions/create-github-app-token](https://github.com/actions/create-github-app-token) | descartar | É uma GitHub Action em JavaScript para emitir tokens de GitHub App em CI, sem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 11 | [ad-up-vc/adup-claude-plugin](https://github.com/ad-up-vc/adup-claude-plugin) | descartar | Plugin de marketing Claude Code feito só de Markdown (skills/prompts), scripts bash de empacotamento/upload e config MCP; nada de Rust ou mecanismo reaproveitável para o zylos. |
| 12 | [adhamhossamm/hotmarks-forclaudecode](https://github.com/adhamhossamm/hotmarks-forclaudecode) | descartar | Plugin TypeScript pequeno para Claude Code que extrai marcadores de ênfase do prompt do usuário e injeta lembretes no contexto; sem mecanismo reaproveitável para o zylos. |
| 13 | [adhenawer/claude-snapshot](https://github.com/adhenawer/claude-snapshot) | descartar | CLI JavaScript de backup/restauração da configuração do Claude Code (settings, plugins, hooks, MCP); mecanismo específico do ecossistema Claude, sem peça reaproveitável para o Rust do zylos |
| 14 | [agoric/agoric-sdk](https://github.com/agoric/agoric-sdk) | descartar | SDK de blockchain (Cosmos/JS/Go) sem relação com agentes de IA em Rust; nada mecanicamente reaproveitável ao zylos. |
| 15 | [ai-screams/howl](https://github.com/ai-screams/howl) | descartar | É um binário Go que renderiza a statusline do Claude Code (cosmético de terminal), sem mecanismo reaproveitável ao Rust/zylos |
| 16 | [aight-cool/aight-channel-plugin](https://github.com/aight-cool/aight-channel-plugin) | descartar | Plugin TypeScript específico do ecossistema Claude Code (canal de celular via relay Cloudflare), sem mecanismo reaproveitável que o plano não cubra. |
| 17 | [aisa-one/skill-creator](https://github.com/aisa-one/skill-creator) | descartar | É só um plugin/skill de docs do Claude com dois scripts Python triviais (template + validador de frontmatter); nada mecanicamente aproveitável para o zylos. |
| 18 | [akoserwal/export-conversation-skill](https://github.com/akoserwal/export-conversation-skill) | descartar | Sem código real: é só um plugin de documentação do Claude Code (Markdown + install.sh que cria um symlink), sem nenhum mecanismo reaproveitável para o zylos. |
| 19 | [albschu/claude-stats](https://github.com/albschu/claude-stats) | descartar | Script Python de ~10 KB que só lê JSONLs locais do Claude Code e imprime estatísticas de tokens/custo no terminal; nada reaproveitável para um projeto Rust de agentes. |
| 20 | [alecloudenback/claudecodejulialsp](https://github.com/alecloudenback/claudecodejulialsp) | descartar | Não há nenhum código real: apenas manifesto de plugin, README e documentos; é só um wrapper de plugin do Claude Code, sem mecanismo aproveitável. |
| 21 | [alexlexer/solidity-lsp](https://github.com/alexlexer/solidity-lsp) | descartar | Não há código algum: apenas 3 arquivos (plugin.json, .lsp.json e README), sem bytes de código e sem licença. |
| 22 | [aliarifsoydas/gsc-pap-claude-plugin](https://github.com/aliarifsoydas/gsc-pap-claude-plugin) | descartar | Sem nenhum código: apenas arquivos de manifestação/configuração (plugin.json, mcp.json) e documentação, com 0 bytes de código em qualquer linguagem. |
| 23 | [aliksir/conversation-log](https://github.com/aliksir/conversation-log) | descartar | Não há código algum: 8 arquivos, zero bytes de código; é só um plugin/skill em Markdown para registrar conversas, sem mecanismo executável. |
| 24 | [aliksir/lesson-skill-loop](https://github.com/aliksir/lesson-skill-loop) | descartar | CLI Node.js isolada para transformar lições em skills do Claude, sem Rust, sem gateway/daemon/MCP — mecanismo útil em conceito, mas já coberto pelo plano e sem peça reaproveitável direta |
| 25 | [aliksir/npm-postinstall-attack-scanner](https://github.com/aliksir/npm-postinstall-attack-scanner) | descartar | Scanner bash pontual e estático com base de pacotes comprometidos hardcoded, sem mecanismo genérico reaproveitável ao zylos |
| 26 | [vanguard-oss/vanguard-advisor-tools](https://github.com/vanguard-oss/vanguard-advisor-tools) | descartar | Plugin Claude de um único script Python que renderiza PDF de portfólios Vanguard com reportlab — domínio de assessoria financeira, sem relação com Rust/agentes do zylos e sem licença. |
| 27 | [vanikya/vanikya-ai-mcp](https://github.com/vanikya/vanikya-ai-mcp) | descartar | Não há nenhum código real: só arquivos Markdown de skills/comandos e JSONs de manifesto de plugin Claude/MCP, sem linguagem de programação detectada. |
| 28 | [videozero/claude-plugin](https://github.com/videozero/claude-plugin) | descartar | Não há código algum: só README, JSONs declarativos do plugin Claude e um SKILL.md em Markdown; nada reaproveitável para o zylos. |
| 29 | [vincentboillotdevalliere/sofware-engineer-skills](https://github.com/vincentboillotdevalliere/sofware-engineer-skills) | descartar | Sem nenhum código real: só 4 arquivos Markdown (SKILL.md/README), sem licença e sem bytes de código. |
| 30 | [vivy-yi/awesome-skills](https://github.com/vivy-yi/awesome-skills) | descartar | É uma lista curada de repositórios de skills com tutoriais e um único script Python de manutenção da própria lista — nada de mecanismo executável reaproveitável ao zylos. |
| 31 | [voicenterteam/claude-marketplace](https://github.com/voicenterteam/claude-marketplace) | descartar | É um marketplace de plugins/skills em Markdown para o Claude (Voicenter), sem nenhum código executável real — 0 bytes de código, nenhum arquivo fonte encontrado. |
| 32 | [voxel51/fiftyone-skills](https://github.com/voxel51/fiftyone-skills) | descartar | É essencialmente um pacote de skills/plugin em Markdown para FiftyOne (SDK de visão computacional em Python), sem mecanismo genérico reaproveitável pelo zylos; a maior parte do conteúdo é documentação/tutorial, e o que é código (gerador de AGENTS.md, validador de template, watcher do App) já está coberto pelo plano. |
| 33 | [willdma95/castellano-rae-skill](https://github.com/willdma95/castellano-rae-skill) | descartar | Não há código real: é só documentação de uma skill Claude em Markdown/JSON, sem mecanismo reaproveitável para o zylos. |
| 34 | [windshock/oh-my-secuaudit](https://github.com/windshock/oh-my-secuaudit) | descartar | Coleção de skills/scripts Python/Shell para auditoria de segurança de aplicações Java/Spring, sem código Rust e sem mecanismo reaproveitável além do que o plano já cobre. |
| 35 | [wingspanhq/mcp-claude-plugin](https://github.com/wingspanhq/mcp-claude-plugin) | descartar | Sem nenhum código real: só arquivos Markdown de skills e JSON de manifesto de plugin do Wingspan, sem linguagem de programação e 0 bytes de código. |
| 36 | [xiaotianzhao/read-paper-plugin](https://github.com/xiaotianzhao/read-paper-plugin) | descartar | Não há código real: 5 arquivos, 0 bytes de código, apenas JSON de manifesto, LICENSE e SKILL.md/README; é um plugin de skill do Claude, sem mecanismo implementado. |
| 37 | [year-of-the/vaper](https://github.com/year-of-the/vaper) | descartar | Widget cosmético de status line do Claude Code em Python (converte tokens do dia em joules/unidades de brincadeira), sem relação com agentes Rust do zylos. |
| 38 | [yeslogic/prince-pdf-claude](https://github.com/yeslogic/prince-pdf-claude) | descartar | Não há código real: 3 arquivos de configuração/documentação, zero bytes de código em qualquer linguagem. |
| 39 | [yoelf22/claude-housekeeping-plugin](https://github.com/yoelf22/claude-housekeeping-plugin) | descartar | Não há código real: só plugin.json, LICENSE, README e um SKILL.md de skill; nenhum byte de código. |
| 40 | [yoooche/data-converter-plugin](https://github.com/yoooche/data-converter-plugin) | descartar | Não há código algum: só plugin.json, README e um SKILL.md de tutorial, sem bytes de código em nenhuma linguagem. |
| 41 | [zcaceres/markdownify-mcp](https://github.com/zcaceres/markdownify-mcp) | descartar | Servidor MCP em TypeScript para converter PDF/imagem/áudio/web/repo para Markdown, domínio fora do escopo do zylos e já coberto pelo plano (RAG/fatiamento de documentos, F22); só o rigor SSRF de fetch é ilustrativo, nada reaproveitável como código. |
| 42 | [zhaoxuya520/reverse-skill](https://github.com/zhaoxuya520/reverse-skill) | descartar | Pacote de skills/scripts de pentest e reverse engineering em bash/powershell/python, sem nenhum Rust e sem mecanismo reaproveitável que o plano do zylos já não cubra. |
| 43 | [zhucl1006/skills](https://github.com/zhucl1006/skills) | descartar | Repositório de skills em Markdown (templates e prompts para redação/planejamento/testes de performance) com um único script Python de geração de relatório de load test; nada reaproveitável como mecanismo para o zylos. |
| 44 | [zxkane/aws-skills](https://github.com/zxkane/aws-skills) | descartar | Coleção de skills/plugins de documentação e templates Python/Shell voltados à AWS AgentCore/CDK, sem mecanismo Rust reaproveitável ao zylos. |
| 45 | [aero25x/solana-bulk-balance-tracker](https://github.com/aero25x/solana-bulk-balance-tracker) | indisponível | repositório inexistente ou privado |
| 46 | [yarmoluk/ckg-skills](https://github.com/yarmoluk/ckg-skills) | indisponível | repositório inexistente ou privado |
| 47 | [yosefhayim/ai-guard-plugins](https://github.com/yosefhayim/ai-guard-plugins) | indisponível | repositório inexistente ou privado |
| 48 | [you/my-plugin](https://github.com/you/my-plugin) | indisponível | repositório inexistente ou privado |
| 49 | [your_username/ui-ux-pro-max-skill](https://github.com/your_username/ui-ux-pro-max-skill) | indisponível | repositório inexistente ou privado |
| 50 | [your-org/your-plugin](https://github.com/your-org/your-plugin) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### airaise/claude-channel-googlechat — garimpar

- Código: 14 arquivos, 25 KB; linguagens: ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de canal (gating de remetente com allowlist/pairing expirável, parser multi-formato de eventos e divisão de mensagens) serve de referência para o crates/zylos-channels (item 15.8) e integrações abertas do F28, se reimplementado em Rust; a dependência de GCP/Pub/Sub e a stack TS limitam o reaproveitamento direto.
- Já no plano: 15.8 (aprovação fora do cockpit em crates/zylos-channels), F28 (integrações abertas); a ponte específica Google Chat não está coberta

✓ Servidor MCP (SDK oficial) com transporte stdio que expõe ferramentas para troca de mensagens entre Google Chat e Claude Code — `server.ts` · `StdioServerTransport`
✓ Controle de acesso com três políticas (allowlist, pairing com código de 6 caracteres que expira em 10 minutos, open) persistido em access.json — `server.ts` · `checkAccess`
✓ Parser que detecta e normaliza três formatos de evento do Google Chat: Workspace Events (envelope CloudEvents), Workspace Add-ons e formato tradicional de Cloud Function — `server.ts` · `parsePubSubMessage`
✓ Recebe mensagens via Cloud Pub/Sub e usa a Google Chat API (googleapis) para enviar respostas, filtrando mensagens de bots e @mentions não direcionados — `server.ts` · `parseWorkspaceEventsFormat`
✓ Divisão automática de mensagens para o limite de 4096 caracteres com reserva de continuação e atraso entre chunks — `server.ts` · `MAX_MESSAGE_LENGTH`
✓ Validação de configuração na inicialização que encerra o processo com erro se GCP_PROJECT_ID, assinatura Pub/Sub ou credenciais estiverem ausentes — `server.ts` · `validateConfig`
✗ É empacotado como plugin do Claude Code com skills de acesso e configuração em Markdown e manifesto de plugin — `.claude-plugin/plugin.json` · `plugin.json`

### akram012388/cc-dm — garimpar

- Código: 29 arquivos, 39 KB; linguagens: ts 6 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de barramento local SQLite WAL com heartbeat/expiração de sessões e relay de aprovação entre agentes serve de referência para o F31 (coordenador de projetos) e para o item 34.3 (coordenação de agentes no mesmo repositório). O relay de permissões por canal lembra os itens 27.22 e 35.3, e o mecanismo de allowlist/blocklist pode inspirar políticas de comunicação entre bots.
- Já no plano: Parcial: 34.3, 31.1–31.6, 27.22, 35.3

✓ Servidor MCP via stdio que declara capacidade experimental claude/channel e ferramentas register, dm, who e broadcast — `src/server.ts` · `ListToolsRequestSchema`
✓ Barramento de mensagens em SQLite com WAL, tabelas sessions e messages e migrações por ALTER TABLE tolerante a coluna duplicada — `src/bus.ts` · `initBus`
✓ Envio de DM com escopo por projeto: só entrega a sessões com o mesmo project tag, com allowlist/blocklist por sessão — `src/tools.ts` · `handleDm`
✓ Broadcast filtrado por papel do remetente (roles permitidos) e por projeto — `src/tools.ts` · `handleBroadcast`
✓ Registro de sessão com nome único (rejeita nome em uso por outra sessão), role e projeto, sanitizados e limitados a 64 chars — `src/tools.ts` · `handleRegister`
✓ Heartbeat de 30s com expiração de sessões fantasma após 60s e limpeza de mensagens não entregues após 15s — `src/heartbeat.ts` · `startHeartbeat`
✓ Relay de permissões: parse de veredicto 'yes/no + id' via regex e notificações de pedido de aprovação com expiração de 5 minutos — `src/permission.ts` · `parseVerdict`
✗ Suite de testes em Bun cobrindo bus, heartbeat, permissões, sanitize, tools e integração — `tests/integration.test.ts` · `tests`

### vercel-labs/skills — garimpar

- Código: 248 arquivos, 117 KB; linguagens: ts 82 arq., mjs 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de lockfile (skills-lock.json com fonte, hash e commit pinado), o diretório canônico com links por agente e a sanitização/auditoria antes de instalar são diretamente reaproveitáveis no gerenciador de skills e plugins do zylos (F37.12 e 32.9/35.4), inclusive como referência de formato de arquivo e de códigos de erro estáveis. O modo de instalação symlink/copy/link por plataforma (junction no Windows) também serve ao F17/F19.
- Já no plano: 37.12 (skills completas), 32.9 (integridade de plugins/skills/MCP), 35.4 (assinatura de plugins e skills); o formato de lockfile e a instalação multi-agente não têm item equivalente

✓ Gerencia skills com subcomandos completos (add, use, remove, list, find, update, install de lockfile, init, sync) com opções como --global, --agent, --skill, --rename e --frozen-lockfile — `src/cli.ts` · `showHelp`
✓ Expõe API programática pública com contrato congelado em snapshot: instalação, listagem, remoção, busca e resolução de fontes de skills — `src/index.ts` · `installSkills`
✓ Instala skills em dezenas de agentes (claude-code, cursor, codex, zed, windsurf etc.) criando links relativos, com fallback para cópia e junction no Windows — `src/agents/installer.ts` · `createSymlink`
✓ Diretório canônico compartilhado (~/.agents/skills) com detecção por instalação de cada agente via marcadores de projeto e pastas de config, evitando links redundantes para agentes universais — `src/agents/definitions.ts` · `agents`
✓ Detecta quando o CLI roda dentro de um agente de IA (variáveis de ambiente) e nesse caso pula prompts interativos usando padrões sensatos — `src/agents/detect.ts` · `isRunningInAgent`
✓ Validação de segurança contra path traversal em nomes de skill e subcaminhos, com códigos de diagnóstico permanentes (SKILLS_UNSAFE_SKILL_NAME, SKILLS_UNSAFE_SUBPATH) — `src/diagnostics.ts` · `editDistance`
✓ Sanitização de nomes e metadados de skill usada ao instalar, inclusive sanitizando nomes de subagentes vindos de input do usuário para evitar traversal — `src/agents/installer.ts` · `getEveSubagentSkillsDir`
✓ Integridade por hash do conteúdo da skill (rawContent para hashing) e auditoria de segurança de fontes antes da instalação, com flag --bypass-audit explícita — `src/types.ts` · `Skill`

### 0xbaiqi/claude-sounds-plugin — descartar

- Código: 24 arquivos, 83 KB; linguagens: sh 4 arq., py 2 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Toca arquivos .mp3 de forma assíncrona quando hooks do Claude Code disparam (stop, notification, error, permission), via afplay/paplay/aplay ou PowerShell no Windows — `scripts/play.sh` · `SOUND_FILE`
✓ Formato de pacote .cstheme com magic bytes e checksum SHA-256 do conteúdo ZIP, validado antes de instalar — `scripts/cstheme.py` · `_parse`
✓ Servidor HTTP local (http.server) com API JSON para gerenciar temas e hooks, servindo UI estática com CORS liberado — `scripts/server.py` · `Handler`
✓ Configuração global e por projeto (~/.claude/claude-sounds-xapipro/config.json e .claude/sounds.json) com override de hooks por projeto — `scripts/manage.sh` · `cmd_hook`
✓ UI web com abas (status, temas, loja, projetos), upload drag-and-drop e i18n zh/en — `scripts/ui/app.js` · `applyLang`
✓ Instalação como plugin do Claude Code via marketplace local com escopo user ou projeto — `install.sh` · `PLUGIN_DIR`
✗ Loja de temas remota: busca index.json de um GitHub raw, baixa, valida e instala pacotes via subprocess — `scripts/server.py` · `cmd_fetch_index`

### 10xgenomics/txg-mcp — descartar

- Código: 35 arquivos, 67 KB; linguagens: ts 8 arq., js 2 arq., cjs 1 arq., mjs 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um adaptador MCP de domínio bioinformático para um serviço externo proprietário. A ideia de soft timeout com retorno in_progress e o mascaramento de segredo em logs já têm equivalentes nos itens 34.23/34.1 e F14 do plano.
- Já no plano: F27A (servidor MCP completo, 27.1-27.6) e 27.2 já cobrem servir MCP via stdio; mascaramento de segredo é F35.7; operações longas com retorno parcial lembram 34.23/35.10

✓ Cria um servidor MCP sobre o SDK oficial com capacidades de tools, prompts e resources, exposto via transporte stdio — `src/index.ts` · `createServer`
✓ Cada ferramenta valida argumentos com zod e monta a linha de comando da CLI txg (ex.: analyses create cellranger count) para executá-la via processo filho — `src/tools.ts` · `registerTools`
✓ Gerencia o binário txg empacotado por plataforma (darwin/linux/windows), com timeout duro e soft timeout que devolve resultado in_progress enquanto o comando continua em segundo plano — `src/txg-cli-manager.ts` · `TxgCliManager`
✓ Mascara o token de acesso nas respostas e nos logs ao reconstruir o comando executado — `src/middleware.ts` · `redactAccessToken`
✓ Especificações detalhadas de CSV de configuração (multi e aggr) do Cell Ranger são embutidas como dados para as ferramentas de spec — `src/multi-csv-spec.ts` · `getMultiCsvConfigSpec`
✓ Prompt MCP que instrui o LLM a confirmar parâmetros caros com o usuário antes de criar análises, com regras de lote e validação — `src/prompts.ts` · `registerPrompts`
✓ Flag de pagamento aceita só sob condições estritas, sempre enviando --accept-payment=false por padrão por segurança — `src/tools.ts` · `addAcceptPaymentFlag`

### 1jehuang/mermaid-rs-renderer — descartar

- Código: 1137 arquivos, 335 KB; linguagens: rs 59 arq., py 21 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos não tem geração/renderização de diagramas Mermaid em nenhuma fase do plano. O único uso hipotético seria visualizar fluxos SOAR/Fluxos ou rastros como diagrama no cockpit (F23.9), mas isso poderia ser feito depois, se surgir a demanda.
- Já no plano: não

✓ Pipeline de renderização Mermaid em Rust puro em três estágios: parse, layout e render SVG, com API de biblioteca (render, render_with_options, parse_mermaid_strict) — `src/lib.rs` · `render_with_options`
✓ CLI completo (binário mmdr) com opções de entrada/saída, tema, formatos svg/png, dump de layout e timing JSON — `src/cli.rs` · `run`
✓ Calcula layout por tipo de diagrama (flowchart, sequência, classe, estado, ER, gantt, mindmap, gitgraph etc.) via despacho em compute_layout_with_metrics — `src/layout/mod.rs` · `compute_layout_with_metrics`
✓ Motor de layout em camadas para fluxogramas com snapshots e métricas por estágio (layered_layout_us, port_assignment_us, edge_routing_us, label_placement_us) — `src/layout/mod.rs` · `LayoutStageMetrics`
✓ Erros de parse tipados com linha/coluna e sugestões de nomes parecidos, destinados a loops de correção por LLM — `src/error.rs` · `ParseError`
✓ Geometria compartilhada de arestas: encurtamento de caminho para pontas de seta e ângulo tangente do endpoint — `src/edge_geometry.rs` · `apply_endpoint_insets`
✓ Configuração extensiva e serializável de temas/espaçamentos por tipo de diagrama (ex.: GitGraphConfig, MindmapConfig, RequirementConfig) — `src/config.rs` · `GitGraphConfig`
✓ Suite de benchmarks extensa com mais de cem fixtures .mmd e comparações SVG contra o mermaid-cli oficial — `benches/renderer.rs` · `bench`

### 1nickpappas/move-code-quality-skill — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.12 já cobre skills completas; não há código para assimilar

✓ Árvore contém apenas 5 arquivos, todos documentação/metadados, sem nenhum arquivo fonte — `README.md` · `move-code-quality-skill`
✓ Tamanho total do repositório é 0 KB — `README.md` · `move-code-quality-skill`
✗ Repositório sem bytes de código em nenhuma linguagem ('Linguagens: nenhuma') — `SKILL.md` · `SKILL.md`
✗ Conteúdo central é um SKILL.md, ou seja, um prompt/instrução, não mecanismo executável — `SKILL.md` · `SKILL.md`
✗ Licença MIT presente apenas como arquivo de licença, sem código a que se aplique — `LICENSE` · `LICENSE`
✗ Sem trechos de código em nenhum arquivo ('nenhum arquivo de código encontrado') — `CONTRIBUTING.md` · `CONTRIBUTING.md`

### 42crunch-ai/claude-plugins — descartar

- Código: 28 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas plugins/api-security-testing/LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório é um marketplace de plugins para Claude com apenas metadados JSON e documentação, sem linguagem de programação detectada — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ O único 'plugin' é de testes de segurança de API (42Crunch), definido só por arquivos de skills em Markdown — `plugins/api-security-testing/.claude-plugin/plugin.json` · `plugin.json`
✗ As skills são instruções em prosa para fluxos de auditoria/scan de OpenAPI e GraphQL, não implementação — `plugins/api-security-testing/skills/42crunch-audit/SKILL.md` · `SKILL.md`
✗ Fluxo de auditoria de API descrito apenas como documento de referência — `plugins/api-security-testing/references/audit-workflow.md` · `audit-workflow.md`
✗ Templates de scanconf apenas como Markdown, sem gerador ou código que os produza — `plugins/api-security-testing/references/scanconf-templates.md` · `scanconf-templates.md`
✗ Schema de relatório de auditoria documentado em texto, sem validador ou struct — `plugins/api-security-testing/references/audit-report-schema.md` · `audit-report-schema.md`
✗ Imagens estáticas de instalação no marketplace, confirmando natureza puramente documental — `docs/images/claude-plugin-install.png` · `claude-plugin-install.png`

### 4v3ngr/alauncher — descartar

- Código: 91 arquivos, 60 KB; linguagens: dart 35 arq., kt 1 arq., js 1 arq., sh 1 arq.; licença detectada: GPL (modelo: GPL-3.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Launcher Android em Flutter que lista, categoriza e inicia apps via MethodChannel nativo — `lib/alauncher_channel.dart` · `aLauncherChannel`
✓ Persistência em SQLite via drift com apps, categorias e associação app-categoria — `lib/database.dart` · `aLauncherDatabase`
✓ Migrações de esquema versionadas (schemaVersion 5) com PRAGMA foreign_keys e WAL — `lib/database.dart` · `MigrationStrategy`
✓ Grid de apps com categorias em linha ou grade renderizadas por tipo — `lib/alauncher.dart` · `aLauncher`
✓ Política de navegação por foco controlada por controle remoto (TV), linha a linha com cálculo geométrico — `lib/custom_traversal_policy.dart` · `RowByRowTraversalPolicy`
✓ Papel de parede com fetch do Unsplash e escolha de imagem local — `lib/unsplash_service.dart` · `UnsplashService`
✓ Serviço de apps que consulta o canal nativo e mantém estado com provider — `lib/providers/apps_service.dart` · `AppsService`
✓ Ações de navegação/voltar com detecção de launcher padrão — `lib/actions.dart` · `BackAction`

### actions/create-github-app-token — descartar

- Código: 72 arquivos, 14 KB; linguagens: js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada diretamente: é JavaScript de CI do GitHub, não código de agente. Só vale como referência comportamental (escopo mínimo de permissões, revogação pós-uso, mascaramento de segredo) para os itens 16.6/16.5 do plano, que já cobrem tokens pessoais e cofre.
- Já no plano: 16.5, 16.6 (cofre e tokens pessoais) e parcialmente 37.1 (zylos cuida dos próprios PRs); nada de novo

✓ Cria tokens de instalação de GitHub App via @octokit/auth-app, com saída `token`, `installation-id` e `app-slug` — `lib/main.js` · `main`
✓ Resolve o alvo da instalação entre enterprise, owner e repositórios específicos, com fallback para GITHUB_REPOSITORY — `lib/main.js` · `resolveInstallationTarget`
✓ Valida e normaliza a lista de repositórios (`owner/repo` ou repo simples) rejeitando owner divergente — `lib/main.js` · `normalizeRepositoryTarget`
✓ Retenta a obtenção do token 3 vezes apenas para erros 5xx ou de rede usando p-retry — `lib/main.js` · `createTokenRetryOptions`
✓ Revoga o token no pós-execução da action, pulando se já expirado — `lib/post.js` · `post`
✓ Coleta inputs `permission-*` do ambiente e os converte em objeto de permissões com underscores — `lib/get-permissions-from-inputs.js` · `getPermissionsFromInputs`
✓ Exige NODE_USE_ENV_PROXY=1 quando há variáveis de proxy configuradas, para suporte nativo a proxy — `lib/request.js` · `ensureNativeProxySupport`

### ad-up-vc/adup-claude-plugin — descartar

- Código: 50 arquivos, 22 KB; linguagens: sh 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ install.sh apenas instala o plugin via CLI do Claude Code e configura conector MCP OAuth/chave, sem lógica de agente — `install.sh` · `claude`
✓ scripts/pack.sh empacota o plugin num zip reprodutível e valida manifestos/contrato de conector único — `scripts/pack.sh` · `pack`
✓ scripts/sync-report-contract.sh sincroniza templates de relatório byte a byte de outro repositório (central-api) — `scripts/sync-report-contract.sh` · `sync-report-contract`
✓ upload.sh faz PUT de arquivo criativo numa URL pré-assinada presignada via curl, com dedupe por checksum sha256 feito por ferramentas externas — `skills/creative-workspace/scripts/upload.sh` · `upload.sh`
✓ inspect.sh sonda metadados de mídia (sips/ffprobe/identify) e emite um JSON com aspect_label — `skills/creative-workspace/scripts/inspect.sh` · `inspect.sh`
✓ A lógica real de negócio (gateway, ferramentas MCP, central-api) vive fora deste repositório, que só contém prompts e glue shell — `.mcp.json` · `mcpServers`
✗ Repositório é um plugin Claude Code: skills são arquivos Markdown de marketing (Google/Facebook/TikTok Ads, ROAS), sem código de runtime próprio — `skills/google-ads/SKILL.md` · `SKILL.md`

### adhamhossamm/hotmarks-forclaudecode — descartar

- Código: 46 arquivos, 13 KB; linguagens: ts 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — o zylos já cobre instruções de projeto (37.2), ganchos do laço do agente (37.3) e memória em camadas (34.20) com muito mais escopo; isto é apenas marcação de ênfase em prompt.
- Já no plano: 37.2, 37.3, 34.20

✓ Hook lê JSON do stdin (prompt do usuário), processa marcadores e escreve texto no stdout para o Claude Code — `src/hook.ts` · `processPrompt`
✓ Parser extrai diretivas de **negrito** e ênfases de __sublinhado__, ignorando blocos de código — `src/parser.ts` · `parseMarkers`
✓ Diretivas persistentes ficam em arquivo JSON na pasta do projeto, com limite de 4 e comandos !clear e !remove: — `src/session.ts` · `updateSession`
✓ Configuração mesclada de .hotmarks do projeto ou da home, com modos reminder/transform/both — `src/config.ts` · `loadConfig`
✓ CLI com apenas dois comandos, setup e uninstall, que cria ou apaga o arquivo de configuração — `src/cli/index.ts` · `runSetup`
✓ Gera lembrete de contexto com reconhecimento obrigatório, contagem de diretivas e checagem de obsolescência — `src/hook.ts` · `buildReminder`
✓ Testes unitários com vitest cobrindo parser, hook, config e CLI — `tests/parser.test.ts` · `parseMarkers`

### adhenawer/claude-snapshot — descartar

- Código: 29 arquivos, 28 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (backup/restauração própria já coberto por 18.4; integridade por checksums/assinatura por 32.9 e 35.4)

✓ Coleta settings.json, arquivos .md globais, scripts de hooks, manifests de plugins instalados e servidores MCP da home do Claude — `src/snapshot.mjs` · `collect`
✓ Classifica servidores MCP pela origem do comando (npm, pip, binário, manual) — `src/snapshot.mjs` · `classifyMcpMethod`
✓ Constrói manifest com checksums SHA-256 de settings, md, hooks e servidores MCP — `src/snapshot.mjs` · `buildManifest`
✓ Exporta o snapshot como tarball gzip com diretório de staging temporário — `src/snapshot.mjs` · `exportSnapshot`
✓ Normaliza caminhos da máquina exportadora para $HOME e detecta a raiz da home quando difere — `src/snapshot.mjs` · `normalizePaths`
✓ Lê o manifest de dentro do tarball existente para restauração/inspeção — `src/snapshot.mjs` · `readManifestFromTar`
✓ Cobertura por testes com fixtures de home falsa do Claude e manifest dourado — `tests/snapshot.test.mjs` · `snapshot`

### agoric/agoric-sdk — descartar

- Código: 4682 arquivos, 15 KB; linguagens: js 1211 arq., ts 620 arq., go 154 arq., sh 101 arq., mjs 28 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em JavaScript com subcomandos cosmos/open/init/install/follow/run/deploy/publish/start voltados a uma chain Cosmos — `packages/agoric-cli/src/main.js` · `main`
✓ Executor de scripts do usuário com endowments limitados e scratch pad — `packages/agoric-cli/src/run.js` · `runMain`
✓ Kernel de vats persistente com controlador, mailbox, timer, bridge e plugin — `packages/SwingSet/src/index.js` · `buildVatController`
✓ Orquestração de chains interblockchain com registro de chains e assets — `packages/orchestration/index.js` · `withOrchestration`
✓ Zonas de estado persistente utilitárias (keys, watch-promise) — `packages/base-zone/src/index.js` · `make-once`
✓ Cliente de leitura de valores de chain com leader/follower e formatos de saída — `packages/casting/src/main.js` · `follower`
✓ Repositório é JS/TS/Go (4682 arquivos) com CI extenso e proposals de upgrade de chain — `a3p-integration/proposals/z:acceptance/test/core-eval.test.js` · `core-eval`

### ai-screams/howl — descartar

- Código: 109 arquivos, 58 KB; linguagens: go 12 arq., py 2 arq., sh 2 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um adorno de statusline específico do ecossistema Claude Code, em Go, sem lógica de agente, execução ou gateway que interesse ao zylos
- Já no plano: não

✓ Binário que lê JSON de stdin e imprime statusline ANSI para o Claude Code — `cmd/howl/main.go` · `runSubagent`
✓ Calcula KPIs derivados da sessão (percentual de contexto, eficiência de cache, espera de API, custo por minuto) — `internal/metrics.go` · `ComputeMetrics`
✓ Renderiza linhas com códigos de cor ANSI, incluindo modo de perigo quando o contexto passa de um limiar — `internal/render.go` · `renderDangerMode`
✓ Lê configuração do usuário em ~/.claude/hud/config.json com presets e limiares validados — `internal/config.go` · `LoadConfig`
✓ Renderiza linhas do painel de subagentes com uso de tokens por tarefa — `internal/subagent.go` · `RenderSubagentRows`
✓ Executa subprocesso git com timeout de 1s para obter branch e estado sujo — `internal/git.go` · `GetGitInfo`
✓ Lê a conta ativa do ~/.claude.json com degradação graciosa — `internal/account.go` · `GetAccountInfo`

### aight-cool/aight-channel-plugin — descartar

- Código: 27 arquivos, 67 KB; linguagens: ts 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (acesso por celular já coberto por F25.3, F29 e 32.12; intermediação por canais por F15.8; nada do mecanismo específico do Claude Code é reaproveitável)

✓ Servidor MCP em TypeScript que expõe ferramentas reply e react para responder mensagens vindas de um app de celular via relay externo — `src/index.ts` · `mcp.setRequestHandler`
✓ Protocolo tipado de mensagens WebSocket entre plugin, relay e app, com union discriminada e validação de tamanho/campos — `src/protocol.ts` · `parseInboundMessage`
✓ Cliente de relay que faz pairing por código, autentica por token na primeira mensagem WS e reconecta com backoff exponencial e jitter — `src/relay-client.ts` · `RelayClient`
✓ Descoberta de skills lendo SKILL.md com frontmatter YAML de diretórios globais e do projeto, com cache de 30s — `src/skills.ts` · `discoverSkills`
✓ Rate limiter de mensagens por minuto com janela deslizante — `src/utils.ts` · `createRateLimiter`
✓ Limpeza de inbox por idade e teto de tamanho total com eliminação LRU — `src/utils.ts` · `cleanInbox`
✓ Intercepta a ferramenta AskUserQuestion via hook PreToolUse para renderizá-la como cartões tocáveis no app — `src/protocol.ts` · `OutboundUserQuestion`
✓ Modifica globalmente ~/.claude/settings.json (desativa thinking) com arquivos de claim por PID e restauração em caso de crash — `src/index.ts` · `writeSettingsAtomic`

### aisa-one/skill-creator — descartar

- Código: 10 arquivos, 15 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que cria um diretório de skill a partir de um template de SKILL.md com TODOs, escrevendo exemplos placeholder em scripts/, references/ e templates/ — `skills/skill-creator/scripts/init_skill.py` · `init_skill`
✓ Validador de skill que faz parse do frontmatter YAML, checa chaves permitidas, convenção de nome hyphen-case e limites de tamanho (64/1024 caracteres) — `skills/skill-creator/scripts/quick_validate.py` · `validate_skill`
✓ Template de SKILL.md embutido como string no código, com quatro padrões de estrutura sugeridos (workflow, tarefa, referência, capacidades) — `skills/skill-creator/scripts/init_skill.py` · `SKILL_TEMPLATE`
✓ Caminho base fixo e específico de ambiente (/home/ubuntu/skills), sem configurabilidade — `skills/skill-creator/scripts/quick_validate.py` · `SKILLS_BASE_PATH`
✓ Resolução de caminho de skill por nome relativo ou caminho absoluto — `skills/skill-creator/scripts/quick_validate.py` · `resolve_skill_path`
✓ Resto do repositório é só Markdown (README, comandos, referências) e dois JSONs de marketplace, sem código de runtime além dos dois scripts — `.claude-plugin/plugin.json` · `plugin`

### akoserwal/export-conversation-skill — descartar

- Código: 14 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único script executável apenas cria um symlink do repositório dentro de ~/.claude/plugins e verifica a existência do plugin.json, sem lógica de exportação — `install.sh` · `CLAUDE_PLUGINS_DIR`
✓ O script valida a instalação checando o arquivo de manifesto do plugin — `install.sh` · `plugin.json`
✓ O repositório declara uso do plugin via comando de barra do Claude Code (/export-conversation:export), ou seja, a funcionalidade depende do host Claude Code — `install.sh` · `export-conversation:export`
✓ Não há nenhum arquivo Rust, Python ou outro de implementação; a árvore só tem docs, exemplos em Markdown e um script de instalação de ~2 KB — `README.md` · `README.md`
✗ A suposta função de exportar conversas é definida como instrução em Markdown (skill), não como código — `skills/export/SKILL.md` · `SKILL.md`

### albschu/claude-stats — descartar

- Código: 7 arquivos, 10 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Lê arquivos de sessão JSONL do diretório ~/.claude/projects e extrai usage de mensagens assistant — `claude_stats.py` · `parse_session_file`
✓ Agrega tokens por projeto e por data a partir dos JSONLs de sessão — `claude_stats.py` · `aggregate_data`
✓ Calcula custo em USD com tabela fixa de preços por milhão de tokens — `claude_stats.py` · `calc_cost`
✓ Converte nomes de diretório de projeto em caminhos (ex.: '-home-albert-GitHub-noxtcore' -> 'GitHub/noxtcore') — `claude_stats.py` · `extract_project_name`
✓ Renderiza resumo em texto com barra de atividade diária e top 5 projetos — `claude_stats.py` · `render_summary`
✓ Renderiza tabela detalhada por projeto com input/output/cache/custo — `claude_stats.py` · `render_detailed`
✓ CLI com flags --detailed e --days via argparse — `claude_stats.py` · `main`

### alecloudenback/claudecodejulialsp — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore com 5 arquivos e zero bytes de código em qualquer linguagem; nenhum arquivo fonte — `README.md` · `plugin.json`
✓ Sem trechos de código central: a seção 'trechos dos arquivos centrais' está vazia — `README.md` · `plugin.json`
✗ Manifesto de plugin do Claude Code (não um agente nem gateway) — o único arquivo estrutural é configuração, não código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Licença MIT registrada no repositório — `LICENSE` · `LICENSE`
✗ Documentação de privacidade em vez de implementação; nada de LSP, agente ou runtime — `PRIVACY.md` · `PRIVACY.md`

### alexlexer/solidity-lsp — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com apenas 3 arquivos e 0 KB, sem nenhuma linguagem de código detectada — `README.md` · `README`
✗ Estrutura de plugin do Claude sem implementação — `.claude-plugin/plugin.json` · `plugin`
✗ Arquivo de configuração de LSP, não um servidor LSP implementado — `.lsp.json` · `lsp`

### aliarifsoydas/gsc-pap-claude-plugin — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore tem 12 arquivos e nenhum com código (bytes de código: nenhuma) — `README.md` · `inexistente`
✗ É um plugin distribuído como manifestação .claude-plugin, não uma implementação — `.claude-plugin/plugin.json` · `inexistente`
✗ Configuração MCP apenas declarativa (aponta para servidor externo) — `.mcp.json` · `inexistente`
✗ Manifestação de extensão Gemini sem código junto — `gemini-extension.json` · `inexistente`
✗ Registro de catálogo (Glama) sem implementação — `glama.json` · `inexistente`
✗ Instalação via documentação para LLMs, não código executável — `llms-install.md` · `inexistente`

### aliksir/conversation-log — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhum arquivo de código no repositório (bytes de código: nenhum); só Markdown e JSON de manifesto — `README.md` · `conversation-log`
✓ Skill em Markdown descrevendo registro de conversas, não implementação executável — `skills/conversation-log.md` · `conversation-log`
✓ Sem testes, sem binários, sem código-fonte em nenhuma linguagem — `CHANGELOG.md` · `CHANGELOG`
✗ Regra de detecção automática de chat escrita como instrução em Markdown, sem lógica de código — `rules/auto-detect-chat.md` · `auto-detect-chat`
✗ Manifesto de plugin do Claude, apenas metadados de empacotamento — `.claude-plugin/plugin.json` · `plugin`

### aliksir/lesson-skill-loop — descartar

- Código: 21 arquivos, 76 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de 'lição vira skill verificada' e a detecção de lições duplicadas por similaridade inspiram os itens 32.6/34.20 (curador de memória e skills) e o 30.8 (programa que funcionou vira skill), mas o código em si é um script Node autônomo sem valor de integração.
- Já no plano: 32.6, 34.20, 30.8, 37.12

✓ Analisa padrões de tags em arquivos lessons/*.md para propor candidatos a skill, com limiar mínimo de ocorrências — `skill-loop.js` · `THRESHOLD`
✓ Detecta a stack de um projeto lendo manifests de topo (package.json, Cargo.toml, go.mod etc.) para filtrar lições — `skill-loop.js` · `STACK_MANIFESTS`
✓ Detecta pares de lições com mesmo tema via similaridade Jaccard e janela de dias, gerando merge-plan.json — `skill-loop.js` · `jaccardMin`
✓ Valida e aplica plano de merge em modo dry-run, recusando TBD residual e conflito com outros modos — `skill-loop.js` · `APPLY_PLAN_ACTIONS`
✓ Executa merge real com backup e restaura via manifest de restauração, uma única vez — `skill-loop.js` · `rollbackPlanDir`
✓ Verifica versão no npm e permite autoatualização global via npm install — `skill-loop.js` · `selfUpdate`
✓ Diretórios de lições e skills configuráveis por variáveis de ambiente com fallback para ~/.claude/skills — `skill-loop.js` · `LESSON_SKILL_SKILLS_DIR`
✓ Suite de testes node com fixtures de planos de merge (merge total, misto, TBD residual) — `test/skill-loop.test.mjs` · `sample-plan-all-merge.json`

### aliksir/npm-postinstall-attack-scanner — descartar

- Código: 8 arquivos, 12 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Varre package-lock.json e package.json contra uma lista fixa de pacotes comprometidos com versão e dependência maliciosa — `scan.sh` · `KNOWN_COMPROMISED`
✓ Mantém lista de dependências maliciosas conhecidas checadas nos lockfiles e em node_modules — `scan.sh` · `KNOWN_MALICIOUS_DEPS`
✓ Lista domínios C2 e hosts de payload conhecidos e faz grep em arquivos .js de pacotes instalados — `scan.sh` · `KNOWN_C2_DOMAINS`
✓ Detecta scripts postinstall/preinstall suspeitos procurando padrões como eval, child_process, execSync e base64 — `scan.sh` · `KNOWN_PAYLOAD_HOSTS`
✓ Avisa sobre faixas de versão flutuantes (^ ou ~) para os pacotes visados, recomendando fixar versão exata — `scan.sh` · `PHASE4_ISSUES`
✓ Verifica o cache local do npm procurando os .tgz das versões comprometidas — `scan.sh` · `NPM_CACHE`
✓ Código de saída 0/1 para integrar a CI e passo de remediação manual (rotacionar segredos, limpar cache) — `scan.sh` · `FOUND_ISSUES`
✗ Empacotado como skill/plugin de Claude Code, não como biblioteca ou serviço — `claude-code/SKILL.md` · `SKILL.md`

### vanguard-oss/vanguard-advisor-tools — descartar

- Código: 5 arquivos, 16 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script gera PDF estilizado de portfólios de modelos Vanguard em dois modos, advisor e client, usando reportlab — `skills/model-prep/scripts/make_model_pdf.py` · `make_model_pdf`
✓ Função validate bloqueia campos advisor-only (practice_value, matched_to) quando o modo é client, como controle de compliance — `skills/model-prep/scripts/make_model_pdf.py` · `validate`
✓ Controle de compliance por listas de termos banidos sempre e no modo client (taxonomia interna e vocabulário advisor) — `skills/model-prep/scripts/make_model_pdf.py` · `BANNED_ALWAYS`
✓ Tabelas renderizadas com cada célula como Paragraph para permitir quebra de linha e evitar estouro de coluna — `skills/model-prep/scripts/make_model_pdf.py` · `_data_table`
✓ Escapa & soltos preservando entidades XML/HTML existentes antes de passar pelo parser de Paragraph — `skills/model-prep/scripts/make_model_pdf.py` · `_markup_safe`
✗ Repositório é essencialmente documentação: só há um SKILL.md, dois arquivos de referência Markdown e um plugin.json além do script — `skills/model-prep/SKILL.md` · `SKILL.md`

### vanikya/vanikya-ai-mcp — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem licença na raiz do repositório (apenas LICENSE dentro do plugin, termos não verificados))
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem; todos os arquivos são .md, .json e package.json — `README.md` · `vanikya-ai-mcp`
✓ Comando de setup definido só como prompt Markdown, sem script ou binário — `plugins/vanikya-ai-mcp/commands/vanikya-setup.md` · `vanikya-setup`
✓ Manifesto de plugin do Claude Code apontando para skills em Markdown — `plugins/vanikya-ai-mcp/.claude-plugin/plugin.json` · `vanikya-ai-mcp`
✓ Marketplace.json do Claude plugin na raiz, sem servidor MCP implementado — `.claude-plugin/marketplace.json` · `vanikya-ai-mcp`
✓ package.json sem fonte TypeScript/JavaScript correspondente na árvore — `plugins/vanikya-ai-mcp/package.json` · `vanikya-ai-mcp`
✗ Skills declaradas apenas como documentação Markdown (imagine, creative-insights, seo-analysis, setup, credits), sem implementação — `plugins/vanikya-ai-mcp/skills/imagine/SKILL.md` · `SKILL.md`
✗ LICENSE existe apenas dentro do plugin, não na raiz; metadados do repositório reportam 'sem arquivo de licença' — `plugins/vanikya-ai-mcp/LICENSE` · `LICENSE`

### videozero/claude-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código em nenhuma linguagem de programação (0 KB); os 8 arquivos são imagens, JSON de configuração, Markdown e .gitignore — `.claude-plugin/plugin.json` · `nenhum símbolo — JSON declarativo`
✗ Marketplace declarativo de plugins do Claude (índice de plugins/skills), sem lógica executável — `.claude-plugin/marketplace.json` · `nenhum símbolo — JSON declarativo`
✗ Arquivo de configuração MCP meramente declarativo, apontando servidores; não há implementação de cliente ou servidor MCP — `.mcp.json` · `nenhum símbolo — configuração`
✗ Único conteúdo funcional é uma skill em Markdown (instruções em texto para fazer vídeos), não um mecanismo de código — `skills/make-video/SKILL.md` · `nenhum símbolo — Markdown`
✗ README apenas documental, sem trechos de código — `README.md` · `nenhum símbolo — documentação`

### vincentboillotdevalliere/sofware-engineer-skills — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório é inteiramente documentação: nenhuma linguagem de código e nenhum arquivo fonte — `README.md` · `README`
✗ Skill declarativa de revisão de código em Markdown, sem implementação — `pr-review-fix/SKILL.md` · `SKILL.md`
✗ Skill declarativa de busca de código morto em Markdown, sem implementação — `dead-code-hunter/SKILL.md` · `SKILL.md`
✗ Skill declarativa de detecção de lacunas de teste em Markdown, sem implementação — `test-gap-finder/SKILL.md` · `SKILL.md`

### vivy-yi/awesome-skills — descartar

- Código: 56 arquivos, 7 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python de manutenção que carrega e ordena skills.json por estrelas e escreve notas de atualização diárias — `.skills/scripts/shared.py` · `save_skills_json`
✓ Chamadas à API do GitHub via subprocess do CLI gh com espera de rate limit — `.skills/scripts/shared.py` · `gh_api`
✓ Classificador de categoria de repositório por palavras-chave (code-review, devops, security etc.) — `.skills/scripts/shared.py` · `infer_category`
✓ Geração automática de tags por plataforma (claude-code, cursor, codex) e linguagem — `.skills/scripts/shared.py` · `auto_tags`
✓ Verificação de URLs do GitHub com curl e extração de links de arquivos Markdown — `.skills/scripts/shared.py` · `extract_github_links`
✓ Skills próprias do repositório são apenas arquivos SKILL.md descritivos (coletores de blogs/papers, atualizador de estrelas) — `.skills/SKILL.md` · `SKILL.md`
✗ Repositório é essencialmente documentação: tutoriais, papers e notas de atualização em Markdown — `tutorials/the-skill-md-pattern.md` · `README`

### voicenterteam/claude-marketplace — descartar

- Código: 124 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código: a árvore contém só Markdown, JSON de manifesto e workflows; o resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `.claude-plugin/marketplace.json` · `marketplace`
✓ Agente de Claude definido só em Markdown para depurar chamadas de voz — `.claude/agents/voicebot-call-debugger.md` · `voicebot-call-debugger`
✓ Bot builder com comandos e agente em Markdown, mais scripts Python de exemplo/verificação, não uma biblioteca — `plugins/voicenter-bot-builder/examples/verify.py` · `verify`
✓ Validação do marketplace feita por workflow de CI de conteúdo, não por código de produto — `.github/workflows/plugin-validate.yml` · `plugin-validate`
✓ Acoplado a API externa proprietária (Voicenter): skills de PBX/telefonia documentadas, não mecanismos genéricos — `docs/plugins/voicenter-api.md` · `voicenter-api`
✓ Servidor de API apenas como stub Python de exemplo — `plugins/voicenter-bot-builder/examples/stub-api-server.py` · `stub-api-server`
✗ Plugins de skills Voicenter definidos apenas como documentos SKILL.md (active-calls, click2call, voicebot etc.), sem implementação — `plugins/voicenter-api/skills/active-calls/SKILL.md` · `SKILL`
✗ Contrato de verificação em referência textual, não em código — `plugins/voicenter-bot-builder/docs/reference/verification-output-contract.md` · `verification-output-contract`

### voxel51/fiftyone-skills — descartar

- Código: 103 arquivos, 29 KB; linguagens: py 4 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada de código reaproveitável: o domínio (FiftyOne/vision) é alheio ao zylos. A única ideia tangencial — validar skills por frontmatter e regenerar um índice em AGENTS.md — já tem equivalente nos itens 32.9, 35.4 e 37.2/37.12 do plano.
- Já no plano: 32.9, 35.4 (integridade/assinatura de skills e plugins), 37.2 (instruções de projeto em arquivo), 37.12 (skills completas)

✓ Gerador que descobre SKILL.md recursivamente, valida o frontmatter YAML (chaves permitidas, nome kebab-case, limite de descrição) e reescreve a seção de skills do AGENTS.md entre marcadores — `scripts/generate_agents.py` · `load_skills`
✓ Script de lançamento do FiftyOne App que mantém o processo vivo num laço de vigilância por arquivo-gatilho e faz refresh via WebSocket sem fechar a sessão (alternativa a session.wait()) — `skills/fiftyone-app-playwright/scripts/launch_app.py` · `watch`
✓ Validador de marketplace de plugins em JavaScript que confere JSON, nomes kebab-case, caminhos relativos seguros e frontmatter de skills/agents/commands — `scripts/validate-template.mjs` · `validateComponentFrontmatter`
✓ Template de modelo remoto do zoo do FiftyOne que implementa a interface de configuração Torch (config parsing, predict_all) apenas como esqueleto com NotImplementedError — `skills/fiftyone-zoo-remote-model/template/zoo.py` · `YourModel`
✓ Template de entry point de fonte remota com download_model/load_model que apenas delega a YourModel e não implementa nada — `skills/fiftyone-zoo-remote-model/template/__init__.py` · `load_model`
✗ A esmagadora maioria dos 103 arquivos é SKILL.md/README/referência em Markdown (importação/exportação de datasets, curadoria, avaliação, troubleshooting), ou seja conteúdo didático do ecossistema FiftyOne, não código — `skills/fiftyone-sdk-guidance/SKILL.md` · `SKILL.md`

### willdma95/castellano-rae-skill — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Creative Commons Attribution-NonCommercial 4.0 International (CC BY-NC 4.0)  (modelo: CC BY-NC 4.0 (não comercial, incompatível com uso que exija liberdade comercial))
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável; todas as linguagens de código têm zero bytes — `LICENSE` · `Creative Commons Attribution-NonCommercial 4.0 International`
✗ É um pacote de plugin para Claude com manifesto, não para o ecossistema Rust do zylos — `.claude-plugin/plugin.json` · `plugin.json`
✗ A skill é uma definição em Markdown para ensino de castellano, sem lógica implementada — `skills/castellano-rae/SKILL.md` · `SKILL.md`
✗ Há arquivo de avaliações apenas como dados JSON, não como testes de código — `skills/castellano-rae/evals/evals.json` · `evals.json`
✗ Referências de conteúdo são documentos de texto (gramática, léxico, ortografia), não mecanismos de software — `skills/castellano-rae/references/gramatica.md` · `gramatica.md`
✗ Conteúdo adicional é material de referência regional, sem código — `skills/castellano-rae/references/regionalismos.md` · `regionalismos.md`

### windshock/oh-my-secuaudit — descartar

- Código: 279 arquivos, 61 KB; linguagens: py 43 arq., sh 11 arq., java 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um plugin de skills para Claude focado em pentest/auditoria de apps Java, sem Rust. Apenas a ideia de um contrato de esquema validado entre skills (findings com provenance) ecoa itens de skills do plano, mas não é mecanismo novo.
- Já no plano: não

✓ Validador Python que confere estrutura de skills e contratos de esquema JSON (finding/task-output/reporting) entre skills produtoras, comparando enums canônicos de severity e provenance e até hash SHA-256 de esquema compartilhado — `scripts/validate_skills_repo.py` · `check_finding_schema_base`
✓ Script que converte CSV de achados (rule_id, message, uri, severity) para SARIF 2.1.0 — `plugins/oh-my-secuaudit/skills/sec-audit-dast/scripts/sarif_from_csv.py` · `to_level`
✓ Script que agrega contagens de severidade a partir de relatórios JSON ou SARIF e gera índice resumido de reporting — `plugins/oh-my-secuaudit/skills/sec-audit-dast/scripts/generate_reporting_summary.py` · `count_from_sarif`
✓ Script bash de varredura que roda regras semgrep Java contra módulos alvo, filtrando artefatos de build e testes — `plugins/oh-my-secuaudit/skills/sec-cluster/templates/sweep.sh` · `RULES_DIR`
✓ Script bash que enumera controllers/endpoints Java e verifica cobertura de autenticação (@PreAuthorize, interceptores, auth em service) emitindo veredito por módulo — `plugins/oh-my-secuaudit/skills/sec-cluster/templates/auth_enum.sh` · `auth_interceptor`
✓ Ferramenta Java que reconstrói documento OpenAPI 3.0.3 por reflexão a partir de um jar Spring Boot explodido, com metadados de provenance x-secuaudit-* — `plugins/oh-my-secuaudit/skills/sec-audit-static/tools/scripts/ExtractOas.java` · `ExtractOas`
✓ Script heurístico que apenas divide linhas de saída do httpx em CSV, sem lógica de segurança real — `plugins/oh-my-secuaudit/skills/sec-audit-dast/scripts/asm_findings_to_csv.py` · `parse_httpx_line`

### wingspanhq/mcp-claude-plugin — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (37.12 trata de skills próprias do zylos; este repo é conteúdo de skills de um SaaS terceiro)

✗ Árvore de 19 arquivos não contém nenhum arquivo de código (nenhuma linguagem por bytes) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Repositório é um pacote de skills em Markdown para o Wingspan (pagamentos, contratados) — `skills/using-wingspan-tools/SKILL.md` · `SKILL.md`
✗ Marketplace.json indica distribuição como plugin do Claude, não biblioteca reutilizável — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Documenta superfície de ferramentas do Wingspan, sem implementação — `docs/tool-surface.md` · `tool-surface.md`
✗ Configuração de servidor MCP apontando para ferramentas externas do Wingspan — `.mcp.json` · `.mcp.json`
✗ Suporte também a plugin do Codex, mas ainda só manifesto — `.codex-plugin/plugin.json` · `plugin.json`

### xiaotianzhao/read-paper-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código; a árvore contém apenas manifestos, licença e documentos Markdown — `README.md` · `read-paper`
✗ Plugin empacotado para o marketplace do Claude com manifesto de plugin — `.claude-plugin/plugin.json` · `plugin.json`
✗ Registro no marketplace do Claude além do plugin em si — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Definição de skill em formato de documentação, sem implementação — `skills/read-paper/SKILL.md` · `SKILL.md`
✗ Licença MIT no repositório — `LICENSE` · `LICENSE`

### year-of-the/vaper — descartar

- Código: 11 arquivos, 16 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador idempotente que escreve launcher shell e edita a statusLine do settings.json do Claude Code — `scripts/install.py` · `install`
✓ Widget que soma tokens do dia lendo transcripts JSONL em ~/.claude/projects e converte em joules — `scripts/water-meter.py` · `sum_todays_tokens`
✓ Coeficientes fixos de joules por tipo de token (output, input, cache_creation, cache_read) — `scripts/water-meter.py` · `joules_for`
✓ Quatro modos de exibição (water, calories, bullets, btc) como funções de formatação trocáveis — `scripts/water-meter.py` · `MODES`
✓ Remoção do widget da cadeia de statusLine, tratando também o caso de chain 'wrapped' de personas — `scripts/install.py` · `strip_vaper`
✗ Instalação pelo hook SessionStart via marketplace de plugin do Claude Code — `.claude-plugin/plugin.json` · `plugin.json`

### yeslogic/prince-pdf-claude — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório contém apenas um manifesto de plugin do Claude, sem nenhum arquivo de código fonte — `.claude-plugin/plugin.json` · `plugin.json`
✗ O repositório declara uma configuração de servidores MCP, sem implementação de cliente ou servidor MCP própria — `.mcp.json` · `.mcp.json`
✗ O único conteúdo restante é documentação em Markdown — `README.md` · `README.md`
✗ Nenhuma linguagem de programação registrada nos bytes de código e tamanho total de 0 KB — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`

### yoelf22/claude-housekeeping-plugin — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.12 (skills completas) já cobre o tema; nada deste repositório agrega

✓ Sem arquivos .rs, .ts, .py ou qualquer fonte; nada para reaproveitar mecanicamente — `skills/houseKeeping/SKILL.md` · `houseKeeping`
✗ Repositório contém apenas 4 arquivos, sem nenhum byte de código em nenhuma linguagem — `README.md` · `houseKeeping`
✗ Definição de plugin do Claude Code (manifesto JSON), não código executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill única de housekeeping descrita em Markdown, sem implementação — `skills/houseKeeping/SKILL.md` · `SKILL.md`
✗ Licença MIT presente — `LICENSE` · `LICENSE`

### yoooche/data-converter-plugin — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com apenas 3 arquivos e 0 KB de código; nenhuma linguagem de programação detectada — `README.md` · `data-converter`
✓ Estrutura de plugin do Claude Code, não um projeto Rust — `.claude-plugin/plugin.json` · `plugin`
✗ Skill em Markdown documentando conversão de dados, sem implementação — `skills/data-converter/SKILL.md` · `SKILL`

### zcaceres/markdownify-mcp — descartar

- Código: 208 arquivos, 36 KB; linguagens: ts 72 arq., js 2 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um servidor MCP único-tema (conversão para Markdown) em TypeScript, enquanto o zylos já tem seu próprio servidor MCP em Rust e pipeline de documentos/RAG planejado (F22, item 22.4 de fatiamento por estrutura). No máximo, o padrão de fetch com IP fixado e allowlist de redirecionamento serve de referência conceitual para o egress/rede (14.3, 28.7), sem código aproveitável.
- Já no plano: F22 (22.4 fatiamento de documentos, 22.1 embeddings), 27A (servidor MCP próprio), 14.3 egress

✓ Servidor MCP com transportes stdio e HTTP streamable, criando handlers para tools/list e tools/call — `src/server.ts` · `createServer`
✓ Conversão de arquivos locais e URLs para Markdown delegando ao binário Python markitdown via execFile — `src/Markdownify.ts` · `_markitdown`
✓ Fetch seguro anti-SSRF que valida e fixa o IP a cada salto de redirecionamento, com teto de bytes e timeout — `src/Markdownify.ts` · `safeFetch`
✓ Servidor HTTP com guardas de Host/Origin permitidos antes de encaminhar ao handler MCP — `src/http.ts` · `createHttpServer`
✓ Converte repositórios Git inteiros para Markdown usando o repomix com proxy git fixado — `src/Markdownify.ts` · `fromRepo`
✓ Conjunto de ferramentas configurável (compacto) com validação de argumentos por esquema — `src/server.ts` · `toolsForToolset`
✓ Política de acesso a arquivos locais que desabilita leitura por transporte HTTP a menos que liberado explicitamente — `src/server.ts` · `resolveFileAccessPolicy`

### zhaoxuya520/reverse-skill — descartar

- Código: 633 arquivos, 62 KB; linguagens: ps1 41 arq., sh 23 arq., py 11 arq., java 3 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Bridge MCP em Node que expõe ferramentas do Burp Suite via JSON-RPC 2.0 stdio, com autenticação por token Bearer lido de arquivo — `burp-mcp-full/mcp-bridge.js` · `callTool`
✓ Extensão Java para Burp que serve API HTTP na porta 9876 para as 78 ferramentas — `burp-mcp-full/src/main/java/com/burpmcp/BurpMcpExtension.java` · `BurpMcpExtension`
✓ Script de bootstrap que instala ferramentas de Kali via apt/pip/npm e downloads de GitHub Release com verificação SHA-256 — `kali/scripts/bootstrap-reverse.sh` · `install_github_release`
✓ Gerador de índice de ferramentas reversas em Markdown/JSON com verificação de disponibilidade, registro MCP e serviços online — `kali/scripts/refresh-tool-index.sh` · `resolve_tool`
✓ Setup único para Kali 2026.1 que registra servidores MCP (kali-server, metasploit-mcp, hexstrike) no cliente — `kali/scripts/quick-setup.sh` · `banner`
✓ Entrypoint de container Docker para montar o pacote de skills — `docker/entrypoint.sh` · `exec`
✓ Ferramentas de reversão de APK via scripts shell/powershell (decode, frida-run, rebuild-sign-install) — `skills/apk-reverse/scripts/frida-run.sh` · `frida-run`
✗ Coleção de SKILL.md para CTF/pentest (mais de 40 skills com agentes e referências), sem lógica executável própria — `CTF-Sandbox-Orchestrator/ctf-sandbox-orchestrator/SKILL.md` · `CTF-Sandbox-Orchestrator`

### zhucl1006/skills — descartar

- Código: 49 arquivos, 45 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é quase todo Markdown de skills (SKILL.md, templates e referências); só 1 arquivo de código real na árvore — `README.md` · `SKILL.md`
✓ Script que converte artefatos de ferramentas de load test (Locust, k6, JMeter) em summary.json e relatório HTML offline, com esquema versionado — `perf-test-report/scripts/loadreport.py` · `SCHEMA_VERSION`
✓ Classifica erros de requisição por mensagem (timeout, conexão, código HTTP, GraphQL, asserção de negócio) — `perf-test-report/scripts/loadreport.py` · `classify_error`
✓ Adaptadores por formato de fonte; por exemplo parseia o HTML do Locust lendo window.templateArgs embutido — `perf-test-report/scripts/loadreport.py` · `adapt_locust_html`
✓ Agrega amostras brutas em séries temporais por bucket de 5 segundos com percentis p50/p90/p95/p99 — `perf-test-report/scripts/loadreport.py` · `from_samples`
✓ Parser de timestamp flexível (epoch s/ms e ISO 8601) — `perf-test-report/scripts/loadreport.py` · `parse_ts`
✗ Skills de escrita/planejamento (epic-writer, spec-writer, user-story-writer) são só YAML de config e Markdown sem código executável — `spec-writer/agents/openai.yaml` · `n/a (só config/markdown)`

### zxkane/aws-skills — descartar

- Código: 65 arquivos, 31 KB; linguagens: py 6 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Validador de marketplace em Python puro que checa JSON, frontmatter de SKILL.md, symlinks e skills órfãs — `scripts/ci/validate_marketplace.py` · `check_orphans`
✓ Template de servidor A2A em Python com Strands, Agent Card em /.well-known/agent-card.json — `plugins/aws-agentic-ai/skills/aws-agentic-ai/scripts/a2a-server-template.py` · `A2AServer`
✓ Template de servidor AG-UI com SSE via EventEncoder no endpoint /invocations — `plugins/aws-agentic-ai/skills/aws-agentic-ai/scripts/agui-server-template.py` · `EventEncoder`
✓ Lambda de custom resource do CloudFormation que cria/apaga gateway MCP e registra target Lambda via boto3 — `plugins/aws-agentic-ai/skills/aws-agentic-ai/scripts/gateway-custom-resource-lambda.py` · `handle_create`
✓ Template MCP mínimo com FastMCP em transporte streamable-http — `plugins/aws-agentic-ai/skills/aws-agentic-ai/scripts/mcp-server-template.py` · `FastMCP`
✓ Runtime FastAPI com SSE, ciclo de vida de MCPClient e agente criado por requisição — `plugins/aws-agentic-ai/skills/aws-agentic-ai/scripts/runtime-fastapi-template.py` · `invocations`
✓ Script de validação de stacks CDK que roda cdk synth e confere tamanho e contagem de recursos — `plugins/aws-iac/skills/aws-cdk-development/scripts/validate-stack.sh` · `detect_language`

### aero25x/solana-bulk-balance-tracker — indisponível

repositório inexistente ou privado

### yarmoluk/ckg-skills — indisponível

repositório inexistente ou privado

### yosefhayim/ai-guard-plugins — indisponível

repositório inexistente ou privado

### you/my-plugin — indisponível

repositório inexistente ou privado

### your_username/ui-ux-pro-max-skill — indisponível

repositório inexistente ou privado

### your-org/your-plugin — indisponível

repositório inexistente ou privado
