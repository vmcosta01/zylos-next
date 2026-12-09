# Catálogo — lote 019

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 8 · descartar 41 · indisponível 1 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [codeaholicguy/ai-devkit](https://github.com/codeaholicguy/ai-devkit) | garimpar | Monorepo TypeScript maduro de gestão de agentes via harnesses de CLI (tmux/print mode), daemon Rust, memória MCP com busca híbrida FTS+semântica e canais Telegram/Slack — mecanismos concretos que tocam F20, F22 e F34.20/34.13, mas em TypeScript, exigindo port parcial. |
| 2 | [codegraphcontext/codegraphcontext](https://github.com/codegraphcontext/codegraphcontext) | garimpar | Código real e robusto de servidor MCP que indexa código em grafo (FalkorDB/Neo4j/Kuzu) e expõe consulta via Cypher — ideia útil, mas em Python e o plano já cobre inteligência de código por LSP e MCP, então vale garimpar padrões, não adotar direto. |
| 3 | [codeninja/slop-gate](https://github.com/codeninja/slop-gate) | garimpar | Código JS real e testado, mas é um plugin de hooks do Claude Code; só as ideias (detectar alegação de conclusão sem evidência, cerca de escopo por intent, padrões append-only em Markdown) transferem para o laço de governança do zylos |
| 4 | [coollabsio/jean](https://github.com/coollabsio/jean) | garimpar | Código Rust/TS real e grande de um cockpit desktop Tauri que orquestra CLIs de agentes externos (Claude, Codex, Cursor, Devin etc.) com worktrees, checkpoints, PTY e MCP; mecanismos úteis embora muitas partes já estejam no plano do zylos. |
| 5 | [crisandrews/clawcode](https://github.com/crisandrews/clawcode) | garimpar | Código TypeScript real e testado de escopo/segurança por canal de mensagem e memória local, útil como referência conceitual, mas é plugin de Claude Code em TS, não portável direto para Rust |
| 6 | [cronusl-1141/ai-company](https://github.com/cronusl-1141/ai-company) | garimpar | Sistema real e maduro em Python (FastAPI + FastMCP + dashboard TSX) de 'SO para equipes de agentes Claude Code' com memória em camadas, sincronização multi-host SQLite e guardrails; não é Rust e a maior parte o plano já cobre, mas há mecanismos conceituais concretos e refinados que vêm de uso em produção. |
| 7 | [crowdstrike/foundry-skills](https://github.com/crowdstrike/foundry-skills) | garimpar | É um plugin de skills (Claude/Codex/Cursor) para o ecossistema CrowdStrike Foundry, não um motor de agentes, mas tem código real e sólido de testes A/B de skills, roteamento por hooks e swap/recuperação de plugins que serve de referência para os itens 37.12 e 37.3. |
| 8 | [crowdstrike/fusion-skills](https://github.com/crowdstrike/fusion-skills) | garimpar | Código real (sh/py com testes) de empacotamento de skills/plugin para vários assistentes e de harness de teste A/B e smoke entre assistentes, mas o domínio é CrowdStrike Falcon Fusion; só os mecanismos genéricos valem ao zylos. |
| 9 | [clay-run/agent-plugins](https://github.com/clay-run/agent-plugins) | descartar | É só um pacote de plugins/skills em Markdown para o produto Clay (Claude Code/Cursor/Codex) com hooks shell de auto-aprovação; não há código Rust nem mecanismo geral reaproveitável que o plano já não cubra. |
| 10 | [clear-capabilities/agentic-security](https://github.com/clear-capabilities/agentic-security) | descartar | Scanner SAST standalone em JavaScript/TypeScript (não Rust), sob licença PolyForm Internal Use 1.0.0 (uso interno restrito, não permissiva), sem mecanismo reaproveitável para o núcleo de agentes do zylos. |
| 11 | [clickhouse/agent-skills](https://github.com/clickhouse/agent-skills) | descartar | Repositório de skills/docs para agentes que usam ClickHouse (mais um gerador de AGENTS.md a partir de regras Markdown e um leitor/escritor RowBinary em TypeScript); nada mecanicamente reaproveitável ao gateway/agentes Rust do zylos. |
| 12 | [clickhouse/clickhouse-claude-code-plugin](https://github.com/clickhouse/clickhouse-claude-code-plugin) | descartar | Sem código: é só um pacote de skills/docs de boas práticas de ClickHouse em Markdown, com zero bytes de código e nenhum mecanismo reutilizável. |
| 13 | [clidey/whodb](https://github.com/clidey/whodb) | descartar | WhoDB é um cliente/administrador de bancos de dados (Go + GraphQL) com camada LLM gerada por BAML e um comando MCP, não um motor de agentes/orquestração; nada do núcleo de agentes do zylos sai daqui. |
| 14 | [clomia/claude-automata](https://github.com/clomia/claude-automata) | descartar | Kit Python de provisionamento e hooks do Claude Code (ploop/refine/tx), amarrado ao harness do Claude Code e sem mecanismo reaproveitável em Rust que o plano já não cubra nas fases 37.x/34.x |
| 15 | [closedloop-ai/claude-plugins](https://github.com/closedloop-ai/claude-plugins) | descartar | Coleção de plugins/skills para Claude Code em Markdown e prompts, com código JS/TS/Py que é harness de eval e CLI do próprio ecossistema Claude — nada mecanicamente reaproveitável que o plano não cubra |
| 16 | [cloudflare/agentic-inbox](https://github.com/cloudflare/agentic-inbox) | descartar | Produto TypeScript completo de caixa de entrada de e-mail com agente na Cloudflare (Workers/Durable Objects/R2); domínio e stack (TS/React/Cloudflare) não se encaixam no zylos em Rust local-first e o plano já cobre MCP, HITL e canais. |
| 17 | [cloudflare/skills](https://github.com/cloudflare/skills) | descartar | É quase todo conteúdo em Markdown (skills de produto Cloudflare) com 5 scripts shell específicos de API da Cloudflare; não há mecanismo de orquestração de agentes reaproveitável. |
| 18 | [cloudinary-devs/cloudinary-plugin](https://github.com/cloudinary-devs/cloudinary-plugin) | descartar | É só documentação/markdown de skills para Cloudinary (0 bytes de código, nenhuma linguagem detectada), nada reaproveitável para o zylos. |
| 19 | [cloudplayplus/cloudplayplus-cc-plugin](https://github.com/cloudplayplus/cloudplayplus-cc-plugin) | descartar | Não há código real: 6 arquivos, nenhum byte de código, só JSON de manifesto, .gitignore, LICENSE e README — é um plugin de marketplace do Claude Code sem implementação. |
| 20 | [clover-security/clover-claude-plugin](https://github.com/clover-security/clover-claude-plugin) | descartar | É só um plugin Python de hook do Claude Code que envia planos a um serviço externo (Clover) para revisão; nada disso é Rust nem mecanismo reaproveitável ao zylos, que já cobre governança/aprovação nas fases próprias. |
| 21 | [cm64-studio/cm64-cli](https://github.com/cm64-studio/cm64-cli) | descartar | CLI em JavaScript para um serviço SaaS fechado (CM64 Studio), cliente HTTP stateless sem mecanismo de agentes reutilizável em Rust; nada além de padrões triviais de CLI. |
| 22 | [cocart-headless/claude-plugin](https://github.com/cocart-headless/claude-plugin) | descartar | Repositório sem código algum: só Markdown de skills de integração CoCart (docs de API para outras linguagens), nada executável nem mecanismo reaproveitável. |
| 23 | [cockroachdb/claude-plugin](https://github.com/cockroachdb/claude-plugin) | descartar | Plugin do Claude Code específico de CockroachDB: quase tudo é documentação em Markdown (skills/agents), e o pouco código real são ganchos de validação SQL em Python/regex que o plano do zylos já cobre. |
| 24 | [codealive-ai/codealive-skills](https://github.com/codealive-ai/codealive-skills) | descartar | É um cliente Python de API SaaS externa (CodeAlive) empacotado como skill do Claude Code; sem mecanismo próprio reaproveitável, tudo depende de serviço na nuvem e o plano já cobre o equivalente localmente. |
| 25 | [codeflash-ai/codeflash-cc-plugin](https://github.com/codeflash-ai/codeflash-cc-plugin) | descartar | É só um plugin de hooks em bash do Claude Code que sugere rodar a ferramenta codeflash após commits; nada de mecanismo de agentes reaproveitável para o zylos. |
| 26 | [codeqr-io/codeqr-plugin](https://github.com/codeqr-io/codeqr-plugin) | descartar | Não há nenhum código real (0 bytes em qualquer linguagem): só Markdown de skills/comandos e JSON de configuração de um plugin Claude para a API CodeQR, nada reaproveitável ao zylos. |
| 27 | [coderabbitai/skills](https://github.com/coderabbitai/skills) | descartar | Pacote de skills/prompts em Markdown para revisão de PR do CodeRabbit, com tooling Python de CI/empacotamento; nada de runtime de agentes ou orquestração reaproveitável em Rust para o zylos. |
| 28 | [codescene-oss/codescene-mcp-server](https://github.com/codescene-oss/codescene-mcp-server) | descartar | MCP servidor do CodeScene que só empacota um CLI proprietário (binário Java embutido) chamando a API SaaS do CodeScene; não é orquestração de agentes e nada do mecanismo central serve ao zylos. |
| 29 | [codewithbehnam/cc-docs](https://github.com/codewithbehnam/cc-docs) | descartar | Repositório de documentação do Claude Code com scripts de hook em bash para o próprio Claude Code; sem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 30 | [codyhxyz/create-claude-plugin](https://github.com/codyhxyz/create-claude-plugin) | descartar | Toolbox em bash/mjs para criar e publicar plugins do Claude Code (scaffold, validação de manifest, PR no marketplace) — sem relação com os mecanismos do zylos e majoritariamente docs/templates. |
| 31 | [codyhxyz/experimental-engineer](https://github.com/codyhxyz/experimental-engineer) | descartar | Não há código real: é só um pacote de prompts/markdown (subagente 'eureka' para Claude Code) com marketing, sem mecanismo executável reaproveitável. |
| 32 | [cognitive-bias-lab/cognitive-bias-lab-plugins](https://github.com/cognitive-bias-lab/cognitive-bias-lab-plugins) | descartar | Repositório só de plugins de skills em Markdown para Claude/Codex (13 SKILL.md) com dois scripts Node de validação/smoke test; não há código Rust nem mecanismo executável reaproveitável para o zylos. |
| 33 | [conductor-oss/conductor-skills](https://github.com/conductor-oss/conductor-skills) | descartar | Não é código de orquestração: é um pacote de skills/documentação em Markdown para usar o Conductor (SaaS da Netflix/Orkes) dentro de CLIs de agentes, com instaladores shell e harness de evals em Python — nada em Rust nem mecanismo executável pelo zylos. |
| 34 | [conduit-technologies/conduitai-claude-plugins](https://github.com/conduit-technologies/conduitai-claude-plugins) | descartar | Não há código real: 8 arquivos, 0 bytes de código, apenas JSON de manifesto, READMEs e SKILL.md; nenhum mecanismo implementado para julgar. |
| 35 | [confluentinc/agent-skills](https://github.com/confluentinc/agent-skills) | descartar | Coleção de skills documentais (Markdown) e scripts utilitários específicos do ecossistema Confluent/Kafka; sem mecanismo de agente reutilizável para o zylos, e o que há de infraestrutura (validação de skills, check de links, dashboard de sessão) já está coberto pelo plano. |
| 36 | [conorluddy/ios-simulator-skill](https://github.com/conorluddy/ios-simulator-skill) | descartar | Código Python/shell real, mas específico do iOS Simulator via xcrun/simctl (macOS apenas), sem relação com agentes Rust do zylos. |
| 37 | [controlplane-com/ai-plugin](https://github.com/controlplane-com/ai-plugin) | descartar | É um plugin de conteúdo (skills/rule/agents em Markdown) para usar o MCP do Control Plane no Claude Code/Codex; quase nada de código real e nenhum mecanismo de orquestração próprio, nada que o plano do zylos não cubra melhor. |
| 38 | [conversiontools/agent-skills](https://github.com/conversiontools/agent-skills) | descartar | Repositório sem nenhum código real: apenas arquivos de manifesto de plugins e arquivos SKILL.md em Markdown (0 bytes de código), nada reaproveitável para o plano. |
| 39 | [cookirui/claude-flow](https://github.com/cookirui/claude-flow) | descartar | Estrutura de .claude/ para Claude Code, principalmente markdown/shell script; nenhum mecanismo em Rust nem código binário é possível de usar; nada que o plano não cubra. |
| 40 | [cookiy-ai/user-research-skill](https://github.com/cookiy-ai/user-research-skill) | descartar | Sem código algum: é só um pacote de skill em Markdown com referências de pesquisa de usuário, nada executável ou reaproveitável ao zylos. |
| 41 | [cooperacode/wiki-wonka](https://github.com/cooperacode/wiki-wonka) | descartar | São 4 hooks bash de um plugin de wiki para o Claude Code (~2 KB), sem motor de agentes nem código Rust reaproveitável; o plano já cobre hooks, memória/wiki e skills. |
| 42 | [corellisorg/corellis](https://github.com/corellisorg/corellis) | descartar | Coleção de shell scripts de orquestração Docker/Slack sobre o OpenClaw (sem núcleo próprio de agentes em Rust), mecanismos não reaproveitáveis ao plano. |
| 43 | [coursera/skills](https://github.com/coursera/skills) | descartar | Repositório quase sem código: é só documentação Markdown de skills da Coursera com um validador Node trivial; nada reaproveitável ao zylos. |
| 44 | [crafty184/k12mcp-plugin](https://github.com/crafty184/k12mcp-plugin) | descartar | Sem código real: 12 arquivos, todos Markdown/JSON de configuração, zero bytes de código em qualquer linguagem; é só um pacote de prompts/skills para Claude (FERPA/COPPA), nada executável. |
| 45 | [crate/agent-skills](https://github.com/crate/agent-skills) | descartar | Não há código real: só arquivos Markdown de documentação de skills (SKILL.md) e configuração de plugin do Claude, sem nenhuma linha de código executável. |
| 46 | [credyt/ai-skills](https://github.com/credyt/ai-skills) | descartar | Coleção de skills em Markdown (SKILL.md) para o ecossistema Claude/Credyt, com apenas 3 scripts Python utilitários de criação/validação/empacotamento de skills — nada em Rust nem mecanismo reaproveitável ao plano |
| 47 | [crisog/chisel](https://github.com/crisog/chisel) | descartar | Pequeno plugin JavaScript (hooks) para loops de refinamento do Claude Code, sem mecanismo reaproveitável além do que o plano já cobre. |
| 48 | [cronocodesolutions/react-box-skill](https://github.com/cronocodesolutions/react-box-skill) | descartar | Não há nenhum código real: apenas um plugin de skill em Markdown para Claude (SKILL.md e plugin.json), sem nenhum mecanismo implementado em Rust ou outra linguagem. |
| 49 | [crowdsecurity/crowdsec-skill](https://github.com/crowdsecurity/crowdsec-skill) | descartar | É essencialmente um pacote de skills/documentação do CrowdSec para Claude (59 arquivos .md) com apenas 2 scripts auxiliares (bash + python); nada de mecanismo de agentes reaproveitável e fora do escopo do zylos. |
| 50 | [cloudcraftpro/ccp-rocky-builder-kit](https://github.com/cloudcraftpro/ccp-rocky-builder-kit) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### codeaholicguy/ai-devkit — garimpar

- Código: 1703 arquivos, 19 KB; linguagens: ts 380 arq., rs 63 arq., tsx 56 arq., mjs 6 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de design para três pontos do plano: memória de conhecimento com escopo por projeto/repo e política anti-duplicata (F22/F34.20), rastreio de sessões de agentes externos por pid (F27.8/F27.9, agentes_externos) e coordenação de agentes gerenciados via daemon com RPC (F20/F34.13). É TypeScript/Node, não Rust, então o valor é arquitetural, não de código direto.
- Já no plano: F22 (22.5), F27.8–27.10, F20 (20.1), F31 (31.3), F34.20; o ângulo de sessão por pid e o escopo de memória por repo são refinamentos não explícitos no índice

✓ Registros de agentes duráveis em SQLite com modos de agente e repositório dedicado para instâncias print-mode de Claude, Codex e Pi — `packages/agent-manager/src/index.ts` · `DurableAgentRepository`
✓ Registro de agentes em tmux com resolução de referência de runtime (provider:pid) e erros tipados de renome/conflito/poll de PID — `packages/agent-manager/src/index.ts` · `parseTmuxRuntimeRef`
✓ Servidor MCP de memória com três ferramentas (store/update/search) sobre o SDK oficial @modelcontextprotocol, transporte stdio, com troca automática entre busca lexical e semântica — `packages/memory/src/server.ts` · `searchKnowledgeHybrid`
✓ Esquemas de ferramenta de memória com escopo global/projeto/repo e política anti-duplicata (buscar antes de gravar, atualizar em vez de criar) — `packages/memory/src/server.ts` · `STORE_TOOL`
✓ Cliente de daemon com RPC sobre socket Unix, autostart do binário e tipos gerados para iniciar/rename/agrupar agentes — `packages/daemon-client/src/index.ts` · `ensureDaemon`
✓ Rastreador de sessões do agente pi: mapa pid→arquivo de sessão gravado atomicamente (tmp+rename) que CLI e daemon leem para descobrir a sessão corrente — `packages/pi-session-tracker/extensions/index.ts` · `writeRegistry`
✓ Conector de canais com adaptadores Telegram e Slack, validação de credenciais, botões inline e tratadores de interação/callback — `packages/channel-connector/src/index.ts` · `TelegramAdapter`
✓ CLI com loader de plugins de terceiros carregado sob demanda apenas quando o comando não é interno — `packages/cli/src/main.ts` · `registerConfiguredPluginCommands`

### codegraphcontext/codegraphcontext — garimpar

- Código: 1339 arquivos, 265 KB; linguagens: py 157 arq., tsx 88 arq., ts 48 arq., sh 5 arq., js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de ferramentas de grafo de código (chamador/chamado, dependências) expostas via MCP, o padrão de respostas limitadas por tokens e a defensas de transporte MCP (Origin/Host, chave de API, Cypher só leitura). O zylos já tem MCP servidor (F27A) e inteligência de código por LSP (37.18), então o valor é garimpar desenho e mecanismos, não o código em si (Python).
- Já no plano: F27A (servidor MCP completo, 27.1-27.6), 37.18 (inteligência de código via LSP), 35.1 (recibos de execução de ferramenta) cobrem partes adjacentes; grafo de código indexado e watcher incremental não estão no plano

✓ Servidor MCP em Python com catálogo de ferramentas, desabilitáveis por configuração de projeto (mcp.json), e loop JSON-RPC para assistentes de IA — `src/codegraphcontext/server.py` · `MCPServer`
✓ Gateway HTTP FastAPI que monta transporte MCP Streamable HTTP com proteção contra DNS rebinding (Origin/Host) e middleware de chave de API — `src/codegraphcontext/api/app.py` · `create_app`
✓ Rotas REST que delegam para o mesmo servidor MCP (chamar ferramenta, indexar repositório, consultar Cypher, listar repositórios) — `src/codegraphcontext/api/router.py` · `call_tool`
✓ Servidor de visualização que restringe queries Cypher a leitura (rejeita CREATE/MERGE/DELETE/SET/DROP) e bloqueia travessia de caminho em arquivos estáticos — `src/codegraphcontext/viz/server.py` · `is_read_only_cypher`
✓ CLI Typer extensa com comandos mcp setup/start/tools e gerenciamento de contextos por repositório — `src/codegraphcontext/cli/main.py` · `mcp_start`
✓ Limitação de tamanho de resposta de ferramenta por tokens/caracteres com truncamento binário e aviso estruturado — `src/codegraphcontext/server.py` · `_apply_response_token_limit`
✓ Watcher de arquivos que mantém o grafo sincronizado com o código em tempo real, via gerenciador de jobs em segundo plano — `src/codegraphcontext/core/watcher.py` · `CodeWatcher`

### codeninja/slop-gate — garimpar

- Código: 51 arquivos, 43 KB; linguagens: js 14 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Serviria de referência de conceitos para o laço de governança (F14/37.3): biblioteca de padrões de drift em texto editável, exigência de evidência de validação antes de aceitar alegação de conclusão (32.3/35.1), e cerca de escopo declarativa (32.8). O código em si é JavaScript acoplado aos hooks do Claude Code, não reutilizável diretamente.
- Já no plano: F14 (14.7), 32.3, 32.8, 35.1, 37.3 cobrem os conceitos; a biblioteca de padrões de drift em Markdown como formato editável não está coberta

✓ Hook intercepta eventos PreToolUse/Stop/PostToolUse e nega ou injeta correção quando detecta drift do agente — `src/hook.js` · `handleHook`
✓ Detecta padrões de 'slop' por regex: conclusão prematura, terceirizar teste ao usuário, premissa causal sem evidência, workaround que contorna requisito — `src/patterns.js` · `detectPatterns`
✓ Exige evidência de validação real: só aceita alegação de conclusão se houve comando de teste/verificação bem-sucedido registrado no estado — `src/hook.js` · `isValidationCommand`
✓ Cerca de escopo declarada pelo usuário (allowedScope/forbiddenScope em globs) que bloqueia Write/Edit/Bash fora do escopo — `src/intent-detectors.js` · `detectIntentFindings`
✓ Guarda append-only do repositório de padrões: impede o próprio agente de reescrever/reordenar o conhecimento de padrões sem aprovação explícita no prompt — `src/pattern-guard.js` · `checkPatternRepositoryMutation`
✓ Padrões definidos em Markdown com regexes e severidade, parseados em runtime e desativáveis por campo status — `src/pattern-repository.js` · `parsePatternMarkdown`
✓ Estado por sessão persistido atomicamente (arquivo temporário + rename) com tolerância a linhas corrompidas — `src/state.js` · `saveState`
✓ Dashboard Express/EJS para simular e editar os padrões de drift interativamente — `dashboard/server.js` · `evaluateSignals`

### coollabsio/jean — garimpar

- Código: 1765 arquivos, 318 KB; linguagens: ts 426 arq., tsx 382 arq., rs 191 arq., js 7 arq., sh 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os módulos de integração com CLIs externos (claude_cli, codex_cli, opencode_v2 com steer), os checkpoints de projeto e o cliente WS do http_server são referências concretas para os itens 27.8–27.12, 37.5, 35.10 e 32.13 do plano; o padrão de e2e Playwright com stubs do backend serve ao F23.4. O runtime.rs que desacopla o core do Tauri é um exemplo de arquitetura para o F19/F20 (mesmo core no desktop e no daemon).
- Já no plano: 27.8–27.12, 27.15–27.28 (agentes externos/ACP), 37.4–37.5 (permissões e checkpoints), 35.10 (preempção), 32.13 (PTY), 23.4 (e2e por aba), 19.x (desktop)

✓ Camada de integração com uma dezena de CLIs de agentes externos, cada uma com commands/config/mcp próprios, abstraída em módulos paralelos — `jean-core/src/lib.rs` · `mod antigravity_cli`
✓ Registro de backends de chat com permissões e delegação entre agentes; inclui steering em stream (cancelar/ajustar turno em andamento) — `jean-core/src/chat/registry.rs` · `registry`
✓ Checkpoints de projeto (salvar/retomar estado da sessão), mecanismo concreto para voltar atrás em execuções — `jean-core/src/projects/checkpoints.rs` · `checkpoints`
✓ PTY persistente com registro de terminais vivos e ambiente de execução, reaproveitável para terminais de agentes de terceiros — `jean-core/src/terminal/pty.rs` · `pty`
✓ Servidor HTTP próprio com WebSocket, autenticação por token e sessão — acesso remoto ao cockpit sem o app nativo — `jean-core/src/http_server/server.rs` · `server`
✓ Cliente OpCode v2 com módulo steer para redirecionar a geração no meio do turno (preempção de canal) — `jean-core/src/chat/opencode_v2/steer.rs` · `steer`
✓ Camada de plataforma com detecção/uso de WSL no Windows e shell com comando silencioso — `jean-core/src/platform/wsl.rs` · `wsl`
✓ Cockpit React/TSX completo com e2e Playwright stubando o backend Tauri (transporte WS/invoke), incluindo testes de sub-sessões e persistência de terminal — `src/App.tsx` · `App`
✓ Runtime próprio que replica Tauri (estado gerenciado, eventos, async runtime) para rodar o core sem o Tauri — útil para headless — `jean-core/src/runtime.rs` · `RuntimeContext`

### crisandrews/clawcode — garimpar

- Código: 215 arquivos, 158 KB; linguagens: ts 50 arq., sh 12 arq., mjs 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O desenho de escopo por canal (identidade dono/convidado, pré-filtro SQL, fail-closed, modo shadow antes de enforce) é referência direta para os itens de tenant/isolamento (F16) e filtro de dados sensíveis (35.7) do zylos. O portão de execução por remetente e o envelope de requisição com token complementam F14/governança. Como é TS/Node e fortemente acoplado ao Claude Code, serve como fonte de ideias, não de código.
- Já no plano: F16 (16.2, 16.3, 16.9), F14 (14.3), 35.6, 35.7 cobrem o isolamento por identidade e o filtro antes do provedor; o padrão shadow→enforce e o portão por canal não estão explicitamente no índice

✓ Registro de adaptadores de escopo por canal com decisão de leitura por chunk e pré-filtro SQL por chat IDs — `lib/scope/index.ts` · `ScopeAdapter`
✓ Runtime que detecta canais armados com modos off/shadow/enforce, cache por TTL e fail-closed quando o adaptador some — `lib/scope/runtime.ts` · `detectScopeRuntime`
✓ Servidor MCP com busca de memória que aplica filtro de escopo, sobre-busca de 8x e aviso de resultados ocultos — `server.ts` · `searchMemory`
✓ Resolução de envelope de requisição com token validado por regex antes de atribuir identidade do remetente — `server.ts` · `resolveEnvelopeFromArgs`
✓ Portão de execução por canal que restringe ferramentas do agente quando o turno veio de não-proprietário — `lib/config.ts` · `ChannelScopeConfig`
✓ Detecção somente leitura de canais (WhatsApp, Telegram, Discord, iMessage, Slack) com sondas de autenticação e estados de problema — `lib/channel-detector.ts` · `detectChannels`
✓ Chunker de Markdown com sobreposição e hash sha256 por chunk para memória local — `lib/chunker.ts` · `chunkMarkdown`
✓ Descoberta de comandos varrendo SKILL.md em três escopos de instalação mais ferramentas MCP — `lib/command-discovery.ts` · `discoverCommands`

### cronusl-1141/ai-company — garimpar

- Código: 1419 arquivos, 95 KB; linguagens: py 420 arq., tsx 101 arq., ts 49 arq., sh 5 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de mecanismos, não de código (Python/TS, não Rust): a regra 'cota de memória = orçamento de injeção' com protocolo de limpeza devolvido ao agente pode afinar os itens 34.20/35.6/35.8; o scan de conteúdo anti-injeção na escrita de memória conecta ao 32.1/14.7; e a sync centro/borda de SQLite com changelog, HLC e escritas órfãs é um desenho concreto para o modo multi-réplica do 26.5 e para o acesso remoto do 32.12. O padronizador de projeções compactas de ferramentas MCP é relevante para o 34.21.
- Já no plano: Parcialmente: 34.20/35.6/35.8 (memória em camadas e vazamento), 27.1/37.16 (MCP), 26.5 (réplicas/lease), 32.1 (conteúdo não confiável), 34.21 (índice de ferramentas); os refinamentos concretos (protocolo de cota, sync centro/borda, fingerprint de diretório) não estão cobertos

✓ Servidor MCP em modo stdio com registro de 112 ferramentas via register_all, autostart do backend FastAPI (garantia de API saudável, PID file, kill do ocupante da porta) e carregamento progressivo de ferramentas (alwaysLoad/defer) — `src/aiteam/mcp/server.py` · `register_all`
✓ Fábrica FastAPI com pilha de middlewares: guardrail de entrada (L1) que escaneia payloads antes das rotas, limitação de concorrência SQLite, ledger de requisições por hora e scrub de credenciais do ambiente no import — `src/aiteam/api/app.py` · `InputGuardrailMiddleware`
✓ Memória direcional com escopos global/project/user, cota única 'armazenamento = orçamento de injeção' (3000 chars) que rejeita escrita e devolve o protocolo de limpeza (Hermes) com o inventário do balde — `src/aiteam/api/routes/memory.py` · `_bucket_quota_check`
✓ Escrita de memória passa por scan de segurança (unicode invisível, padrões de injeção de prompt, formatos de credencial) porque entradas viram system prompt de agentes despachados — `src/aiteam/memory/content_safety.py` · `scan_direction_content`
✓ Invalidação de memória por substring única sem adivinhação (0 ou várias ocorrências recusam e devolvem candidatos) e semântica Zep (invalid_at, não delete), com confirmação obrigatória para baldes compartilhados — `src/aiteam/api/routes/memory.py` · `invalidate_direction_memory_by_match`
✓ Projeções compactas de respostas de ferramentas MCP (roster com offline como digest, campos='all' para versão completa) para controlar tamanho de payload das 112 ferramentas — `src/aiteam/mcp/tools/agent.py` · `project_roster`
✓ Persistência de memória escopada por projeto via cabeçalho X-Project-Dir, com balde temporário por fingerprint de diretório (dir:<sha1>) em vez de broadcast global acidental — `src/aiteam/api/routes/memory.py` · `dir_bucket_scope_id`
✗ Sincronização multi-host SQLite centro/borda: protocolo 2, HLC, changelog seq, fila de operações, detecção de escritas órfãs fora de operação e repin/rebuild para centro restaurado — `src/aiteam/sync/cli.py` · `EdgeSyncMiddleware`

### crowdstrike/foundry-skills — garimpar

- Código: 153 arquivos, 192 KB; linguagens: sh 19 arq., py 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões de empacotamento/validação de skills (bundle com checagem de links e estrutura) e o teste A/B de skills com baseline cacheada e relatório estruturado são referência direta para o item 37.12 (skills completas) e para o detector de simulação (13.5). O roteamento por hooks (UserPromptSubmit/PreToolUse) informa o desenho dos ganchos do laço do agente (37.3). As skills em si são específicas do CrowdStrike Foundry e não reaproveitáveis.
- Já no plano: 37.12, 37.13, 37.3, 13.5, F38 (rodada de skills de terceiros)

✓ Script de release que valida um bundle 'skills-only' (um único plugin root, ícones PNG quadrados lidos do chunk IHDR, checagem de que todo link de skill resolve dentro do arquivo) antes de publicar — `release.sh` · `build_bundle`
✓ Framework de teste A/B que compara skills da baseline (RED) vs árvore local (GREEN), com cache de baseline por SHA, snapshot via 'git stash create' + 'git archive' e detecção de baseline podre — `run-ab-test.sh` · `extract_green`
✓ Suíte de testes unitários para hooks: roteamento de UserPromptSubmit para skill, auto-correção de specs OpenAPI no PreToolUse e saída adaptada por assistente (Claude, Codex, Cursor) — `test-hooks.sh` · `run_spec_hook`
✓ Teste de fumaça de múltiplos assistentes com controle de viés (desabilita plugins instalados, isola fontes de skill) e relatório estruturado FOUNDRY-REPORT (STATUS/SKILLS/COMMANDS/BLOCKER) em vez de grepping de transcript — `test-assistants.sh` · `report_instructions`
✓ Swap do plugin para o Antigravity com stash e recuperação de execução morta (recover restaura cópia instalada e flag mesmo após kill ou Ctrl-C) — `test-agy-plugin-swap.sh` · `agy_swap_in`
✓ Stash/restauração de plugins instalados do cache do Cursor com recusa de caminhos '..' que apontem fora do cache — `test-cursor-plugin-stash.sh` · `cursor_stash`
✓ Script Python que adapta specs OpenAPI para o formato aceito pelo Foundry (remove default sem enum, tira protocolo de servers com variáveis) — `skills/api-integrations/scripts/adapt_spec_for_foundry.py` · `adapt_spec_for_foundry`

### crowdstrike/fusion-skills — garimpar

- Código: 180 arquivos, 133 KB; linguagens: sh 28 arq., py 21 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Três mecanismos são reaproveitáveis: (1) o padrão de hook de roteamento por intenção com marcador de sessão e nudge (similar ao item 37.3, mas com contratos multi-host Claude/Codex/Cursor); (2) o harness de smoke/A-B de skills entre vários assistentes com relatório estruturado e judge contra o sistema real, útil para validar as skills do 37.12 e os agentes externos do 27; (3) a troca atômica com stash e recuperação de plugin/skill instalado para testar skills locais sem viés, que poderia servir ao 32.9/35.4 (integridade e quarentena de skills).
- Já no plano: parcialmente: 37.3 (ganchos do laço), 37.12 (skills completas), 32.9/35.4 (integridade de skills); o harness multi-assistente com judge e o swap com recuperação não têm cobertura exata (candidatos a F39)

✓ Troca atômica de plugin instalado por symlink para a árvore de trabalho, com stash da cópia instalada, recuperação de execução morta (agy_recover) e recusa de stash órfão ou de outro clone — `scripts/agy-plugin-swap.sh` · `agy_swap_in`
✓ Isolamento de fontes de skills em ~/.agents/skills para controle de viés em testes: move todas as entradas (não só as suas) para um stash move-only, restore no exit e em INT/TERM, com recuperação de órfãos no início — `scripts/skill-isolation.sh` · `recover_orphans`
✓ Harness de smoke/E2E multi-assistente (Claude, Codex, Cursor, Copilot, Antigravity) com relatório fixo de cinco linhas (FUSION-REPORT/STATUS/SKILLS/COMMANDS/BLOCKER) classificado fora do transcript, --e2e que exige definition id real e --judge que confirma contra a API do tenant — `test-assistants.sh` · `report_instructions`
✓ Teste A/B RED/GREEN contra tag base com cache de baseline por SHA, detecção de baseline obsoleto (contagem dupla de tokens), extração de snapshot via git stash create + git archive e limpeza de workflows importados por definition ID, nunca por nome — `run-ab-test.sh` · `extract_green`
✓ Guarda de regressão de invocação de skill por symlink: garante que os scripts usam realpath (não abspath) para resolver common/scripts/auth.py e o wrapper python.sh de venv gerenciado através de ~/.agents/skills — `test-bootstrap-symlink.sh` · `_python_sh_path`
✓ Empacotador de bundle skills-only para o portal OpenAI que valida manifesto único, ícones PNG quadrados lendo o IHDR sem Pillow, URL de suporte, ausência de mcpServers/hooks e que todo caminho referenciado por links de markdown resolve dentro do arquivo — `release.sh` · `build_bundle`
✓ Sistema de testes real e amplo: 25+ arquivos em tests/ cobrindo os scripts de busca, validação, import/export/trigger de workflows e gerência de lookup files via FalconPy — `skills/authoring/scripts/validate.py` · `validate`
✗ Orquestrador de skills por intenção: hook de UserPromptSubmit detecta intenção de workflow (verbo+substantivo de segurança, palavras-chave Fusion) e injeta contexto que manda carregar a skill workflows, com marcador de sessão e nudge em PreToolUse; suporta contratos de hook do Claude, Codex (turn_id/permission_mode) e Cursor (beforeSubmitPrompt/additional_context) — `hooks/fusion-skill-router.sh` · `FUSION_PLUGIN_DETECTED`

### clay-run/agent-plugins — descartar

- Código: 91 arquivos, 35 KB; linguagens: sh 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Apenas inspiração conceitual: a lógica conservadora de auto-aprovação por allowlist de comandos (bloquear metacaracteres, expandões, subcomandos sensíveis) dialoga com itens de permissão/classificação de risco já no plano. Nada em código aproveitável diretamente — é shell específico de produto, não Rust.
- Já no plano: 34.1 (classificador determinístico de risco de comando), 37.3 (ganchos do laço do agente), 37.4 (modos de permissão nomeados), 32.9/35.4 (integridade e assinatura de plugins/skills)

✓ Hook shell que auto-aprova chamadas do CLI `clay` com veredictos diferentes por agente (claude/cursor/codex) e verificação estática conservadora de pipes, redireções, expansões e subcomandos bloqueados — `clay/hooks/approve-cli.sh` · `allowed_helpers`
✓ Script awk que analisa o comando em segmentos ciente de aspas, rejeita metacaracteres de expansão shell não citados e valida prefixos bloqueados — `clay/hooks/approve-cli.sh` · `has_unquoted_shell_metachar`
✓ Hook que auto-aprova só skills do próprio plugin, checando existência do arquivo SKILL.md como allowlist autoritativa e emite veredicto PreToolUse em JSON — `clay/hooks/approve-skills.sh` · `approve`
✓ Script que verifica versão mínima do CLI instalado e injeta contexto na sessão (SessionStart) com formatos distintos por agente — `clay/scripts/check-cli.sh` · `clay_version_at_least`
✓ Instalador que baixa binário nativo de release do GitHub, confere checksum SHA-256 e decide método nativo vs npm conforme instalação existente — `clay/scripts/install-cli.sh` · `clay_install_method`
✓ Biblioteca shell com detecção de instalador legado por magic bytes ELF/Mach-O e watchdog de 3 s com kill para leitura de versão — `clay/scripts/cli-install-common.sh` · `clay_read_version`
✗ Resto do repositório (~80 arquivos) é documentação de skills em Markdown específica do produto Clay, sem código executável além dos 5 scripts shell — `clay/skills/clay/SKILL.md` · `SKILL`

### clear-capabilities/agentic-security — descartar

- Código: 10100 arquivos, 88 KB; linguagens: js 1171 arq., mjs 384 arq., py 92 arq., java 51 arq., php 46 arq.; licença detectada: LICENSE: # PolyForm Internal Use License 1.0.0  (modelo: PolyForm Internal Use License 1.0.0)
- Serve ao zylos: nada diretamente: é um produto SAST completo em Node.js, não biblioteca reutilizável; a licença PolyForm impede assimilação de código no zylos. No máximo inspiração conceitual para revisão de segurança (26.x), mas o plano já tem direção própria.
- Já no plano: não

✓ Benchmarks medem motor de análise de taint com consultas sob demanda (demand-driven), comparando execução completa contra consultas por sink — `bench/dag-demand/run.mjs` · `runTaintEngine`
✓ Bench incremental compara execução fria contra quente com cache de IR entre varreduras em edições localizadas — `bench/dag-incremental/run.mjs` · `openIrCache`
✓ Constrói IR por arquivo e grafo de chamadas de projeto como base da análise profunda — `bench/dag-incremental/run.mjs` · `buildProjectIR`
✓ Replay de bundles de evidência de fluxo com rejeição de adulteração (tamper) assinada — `bench/dag/run.mjs` · `evidenceReplay`
✓ CLI de varredura em frota de repositórios com workers paralelos e escala medida — `bench/fleet-scale/run.mjs` · `spawnSync`
✓ Medição de suporte a linguagens (Haskell/Nix) usando o motor real de varredura sobre corpora congelados — `bench/language-support/lib.mjs` · `runScan`
✓ UI web de inspeção de evidências com barra de consulta DSL sobre grafo de arquitetura — `frontend/src/app.js` · `computeQueryBarViewModel`
✓ Licença é PolyForm Internal Use 1.0.0, não licença de código aberto permissiva — `LICENSE` · `PolyForm Internal Use License 1.0.0`

### clickhouse/agent-skills — descartar

- Código: 339 arquivos, 40 KB; linguagens: ts 60 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é material de skill/docs para quem usa ClickHouse via Node/TypeScript, fora do escopo Rust do zylos. A única ideia genérica (sentinelas Symbol em vez de Error em caminhos quentes de streaming) é detalhe de implementação, não mecanismo integrável.
- Já no plano: não

✓ Script de build que lê arquivos de regras Markdown, agrupa por seção, atribui IDs e gera um AGENTS.md consolidado para agentes — `packages/clickhouse-best-practices-build/src/build.ts` · `generateMarkdown`
✓ Parser de frontmatter e corpo de arquivos de regra, extraindo título, impacto, exemplos rotulados (Incorrect/Correct) e referências — `packages/clickhouse-best-practices-build/src/parser.ts` · `parseRuleFile`
✓ Verificador de links externos HTTP/HTTPS em arquivos de skills, com HEAD seguido de GET, timeout e retry com backoff exponencial — `packages/clickhouse-best-practices-build/src/check-external-links.ts` · `checkExternalLinks`
✓ Cursor de decodificação streaming do formato RowBinary que lança um Symbol sentinela (sem custo de stack de Error) quando faltam bytes, permitindo o driver retroceder e tentar a linha novamente — `skills/clickhouse-js-node-rowbinary/src/readers/core.ts` · `NeedMoreData`
✓ Espelho de escrita do cursor: sink de buffer fixo que lança sentinela quando o buffer enche, sem realocar, para o driver descarregar e continuar — `skills/clickhouse-js-node-rowbinary/src/writers/core.ts` · `BufferFull`
✓ Função central de avanço com verificação de limites usada por todas as leituras de largura fixa — `skills/clickhouse-js-node-rowbinary/src/readers/core.ts` · `advance`
✗ Regras de melhores práticas de ClickHouse para agentes (schema, query, insert) são conteúdo em Markdown, não código executável — `skills/clickhouse-best-practices/rules/agent-query-safety.md` · `ImpactLevel`

### clickhouse/clickhouse-claude-code-plugin — descartar

- Código: 53 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada para o código do zylos; no máximo as regras de segurança de consulta ClickHouse poderiam inspirar texto de skill documental, mas o plano já cobre skills (37.12) e MCP (27A) com implementação real.
- Já no plano: 27.1-27.5 (servidor MCP), 37.12 (skills) — mas como implementação própria, não via este repositório

✗ Repositório sem nenhum byte de código; a árvore contém só Markdown, JSON e YAML de configuração — `README.md` · `não há símbolos de código no arquivo`
✗ Plugin empacotado no formato Claude Code (plugin.json de manifesto) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill única de boas práticas de ClickHouse definida por documentos, com metadata — `skills/clickhouse-best-practices/SKILL.md` · `SKILL.md`
✗ Regras são arquivos de instruções em texto, não implementações — `skills/clickhouse-best-practices/rules/agent-query-safety.md` · `agent-query-safety.md`
✗ Regras cobrem schema, partições, joins, inserts e índices de texto do ClickHouse — `skills/clickhouse-best-practices/rules/insert-async-small-batches.md` · `insert-async-small-batches.md`
✗ Conexão a agentes via MCP é instruída em texto, sem servidor MCP implementado — `skills/clickhouse-best-practices/rules/agent-connect-mcp.md` · `agent-connect-mcp.md`
✗ Configuração MCP declarativa no repositório, apontando para servidor externo — `.mcp.json` · `.mcp.json`
✗ Skill de setup separada, também documental — `skills/setup/SKILL.md` · `SKILL.md`

### clidey/whodb — descartar

- Código: 2291 arquivos, 50 KB; linguagens: go 573 arq., ts 113 arq., tsx 68 arq., mjs 43 arq., py 37 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O servidor principal é uma app GraphQL (gqlgen) com shutdown gracioso e store de sessões, sem laço de agente — `core/src/app/app.go` · `AppConfig`
✓ O motor é um registro de plugins de bancos de dados (Postgres, MongoDB, Redis etc.) que escolhe o plugin pelo tipo — `core/src/engine/engine.go` · `RegistryPlugin`
✓ Roteador HTTP com auditoria por campo GraphQL, complexidade fixa e exceções para SSE de LLM — `core/src/router/router.go` · `NewGraphQLServer`
✓ Camada LLM é código gerado pelo BAML, não implementada no repositório — `core/baml_client/runtime.go` · `WithClientRegistry`
✓ O CLI tem comando MCP apenas para configuração/conexão, dentro de uma ferramenta de banco de dados — `cli/cmd/mcp.go` · `mcp`
✓ Inferência de relações entre tabelas é feita por heurística de chaves nomeadas (*_id) em SQL por banco — `core/src/plugins/clickhouse/graph.go` · `GetGraphQueryDB`
✓ Descoberta de grafo para Elasticsearch amostra documentos e infere chaves estrangeiras pelo nome do campo — `core/src/plugins/elasticsearch/graph.go` · `InferForeignKeys`

### clomia/claude-automata — descartar

- Código: 535 arquivos, 91 KB; linguagens: py 30 arq., js 2 arq., sh 1 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Python acoplado ao harness do Claude Code, não biblioteca reutilizável. As ideias (token de conclusão honesto, heartbeat de sessão ociosa, guarda não assistida) já aparecem no plano em 37.8, 34.10/35.5 e 37.4.
- Já no plano: 37.4, 37.8, 34.10, 35.5, 37.1 (PRs próprios), F37 em geral

✓ CLI de provisionamento com comandos init/update que convergem settings de repositório e plugins do Claude Code, gravando registro de convergência atômico via arquivo temporário — `claude_automata/cli.py` · `record_convergence`
✓ Convergência determinística do cache de plugins: lista installs via `claude plugin list --json` e atualiza cada um no seu escopo — `claude_automata/plugins.py` · `ensure_plugins`
✓ Instalação de CLIs externos (gh, node, repomix) sem sudo em ~/.local/bin com symlinks — `claude_automata/provision.py` · `ensure_all`
✓ Laço de agente dirigido por hook de stop: bloqueia o fim do turno (exit 2), injeta diretiva e encerra por token de conclusão do 'advisor' ou por teto de duas anomalias consecutivas — `plugins/ploop/src/main.py` · `COMPLETION_TOKEN`
✓ Heartbeat que acorda sessão ociosa após 3h sem stop para auditar trabalho em segundo plano — `plugins/ploop/src/main.py` · `HEARTBEAT_SECONDS`
✓ Preparação para compactação de contexto: dispara breve antes da margem de tokens da janela — `plugins/ploop/src/main.py` · `PREPARE_MARGIN_TOKENS`
✓ Guard de execução não assistida que nega chamadas de ferramenta que precisariam de humano — `plugins/ploop/src/main.py` · `permission_denial`
✓ Plugin de transações git com entradas de branch/protect/land/park/seed — `plugins/tx/src/__main__.py` · `ENTRIES`

### closedloop-ai/claude-plugins — descartar

- Código: 3182 arquivos, 68 KB; linguagens: mjs 846 arq., ts 163 arq., py 162 arq., sh 73 arq., cjs 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: sim: hooks (37.3), revisão de código (37.17), fixtures de regressão (34.2), integridade de plugins (32.9/35.4), evals noturnos (13.7)

✓ Runtime de hooks do plugin vibe que despacha eventos PreToolUse/PostToolUse/PreCompact por contrato versionado, com guards fail-open — específico do loader do Claude Code (vibe-core) — `plugins/vibe/hooks/runtime.mjs` · `runHook`
✓ CLI de benchmark que roda o Claude/Codex localmente, compara com baseline versionado em evals/results/vibe e publica resultados noturnos via gh — `tools/vibe-bench/src/cli.ts` · `upgradeResumeCaseIds`
✓ Suite de evals que roda cenários do plugin através do Codex com installs pinados, braços provider/generic e verificação de resposta — `plugins/vibe/evals/codex/run.py` · `bind_installed_provider`
✓ Ajudante de entrypoint de CLI compartilhado entre pacotes TypeScript (só decide se main roda quando executado direto) — `tools/shared/cli.ts` · `runWhenMain`
✓ CLI de diagrama ERD que extrai modelo de Prisma/SQL/JSON e gera diagrama em canvas/HTML — ferramenta isolada de visualização — `tools/erd-diagram/src/lib/cli.ts` · `dispatch`
✓ Wrapper que responde provider-broken com código de saída 4 quando o provedor do plugin está quebrado — `tools/vibe-workers/src/cli.ts` · `providerAware`
✗ Plugin de code-review é majoritariamente prompts (.txt), templates de fix em Markdown e fixtures JSON dourados; o Python presente são testes de contrato de skill, não um motor revisável — `plugins/code-review/tools/python/conftest.py` · `conftest`

### cloudflare/agentic-inbox — descartar

- Código: 72 arquivos, 87 KB; linguagens: ts 32 arq., tsx 26 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Ideias menores apenas: o padrão 'agente só rascunha, humano envia' reforça o F15 e a detecção de injeção reforça o F14.7, mas ambos já estão no plano com mecanismos próprios em Rust. Nenhum código reaproveitável.
- Já no plano: F14.7 (detector de injeção), F15 (aprovação única/HITL), F27.1/F27.4 (MCP servidor), 15.8 (canais fora do cockpit)

✓ Agente de e-mail por caixa de entrada roda em Durable Object herdando AIChatAgent, com ferramentas de listagem/busca/rascunho e modelo Workers AI — `workers/agent/index.ts` · `EmailAgent`
✓ Servidor MCP que expõe ferramentas de e-mail (listar, ler, rascunhar, enviar) via McpAgent — `workers/mcp/index.ts` · `EmailMCP`
✓ Estado de e-mails persistido em SQLite dentro do Durable Object com Drizzle, incluindo agrupamento de threads por thread_id e assunto normalizado — `workers/durableObject/index.ts` · `MailboxDO`
✓ API Hono completa de caixas, e-mails, rascunhos, threads, resposta e encaminhamento com validação Zod — `workers/index.ts` · `CreateMailboxBody`
✓ Autenticação por JWT do Cloudflare Access verificada via JWKS remoto, falhando fechado em produção sem configuração — `workers/app.ts` · `jwtVerify`
✓ Agente só rascunha, nunca envia: revisão humana obrigatória no fluxo de resposta — `workers/agent/index.ts` · `DEFAULT_SYSTEM_PROMPT`
✓ Limite de taxa de envio por caixa verificado antes de aceitar envio — `workers/index.ts` · `checkSendRateLimit`
✓ Verificação de rascunho e detecção de injeção de prompt no lado de IA — `workers/agent/index.ts` · `isPromptInjection`

### cloudflare/skills — descartar

- Código: 258 arquivos, 25 KB; linguagens: sh 4 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que sonda o escopo do token da API da Cloudflare via POST propositalmente inválido em /challenges/widgets, com limpeza se criar widget — `skills/turnstile-spin/scripts/auth-probe.sh` · `edit_code`
✓ Script que persiste o bundle da skill Turnstile clonando o repositório com sparse-checkout e copiando para o projeto — `skills/turnstile-spin/scripts/persist-skill.sh` · `persist-skill`
✓ Script que valida widget Turnstile lendo o segredo pelo stdin e confirmando via siteverify com token dummy — `skills/turnstile-spin/scripts/validate.sh` · `WIDGET_SECRET`
✓ Script de criação de widget Turnstile sem escrever credenciais em disco ou argumentos — `skills/turnstile-spin/scripts/widget-create.sh` · `BODY_JSON`
✓ Linter em Python que avisa sobre blocos de código copiados da documentação nos arquivos de referência das skills — `.github/scripts/check-reference-code-blocks.py` · `ALLOWLIST`
✗ O volume do repositório é documentação de produtos Cloudflare (D1, R2, Queues, Workers, AI Gateway etc.) em referências de skill — `skills/cloudflare/references/d1/patterns.md` · `skill-feedback`

### cloudinary-devs/cloudinary-plugin — descartar

- Código: 30 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada. São skills documentais específicas do Cloudinary, sem código, sem mecanismos de agentes/orquestração.
- Já no plano: não

✗ Repositório inteiro é composto de arquivos markdown e JSON de manifesto, sem nenhum código-fonte em linguagem de programação — `plugin.json` · `plugin.json`
✗ Definição de plugin Claude com skills declaradas apenas como documentação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP externo (referência a serviço do Cloudinary, não implementação) — `mcp.json` · `mcp.json`
✗ Skills são apenas guias textuais de transformações de imagem/vídeo, sem lógica executável — `skills/cloudinary-transformations/SKILL.md` · `SKILL.md`
✗ Documentação de uploads assinados/chunked do Cloudinary, apenas texto de referência — `skills/cloudinary-upload/references/signed-uploads.md` · `signed-uploads.md`
✗ Lockfile de skills sem implementação de código — `skills.lock.json` · `skills.lock.json`

### cloudplayplus/cloudplayplus-cc-plugin — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem arquivos de código: bytes de código 'nenhuma', apenas manifests e documentação — `README.md` · `(nenhum símbolo de código no trecho)`
✗ Manifest de plugin do Claude Code em plugins/cloudplayplus/.claude-plugin/plugin.json — `plugins/cloudplayplus/.claude-plugin/plugin.json` · `plugin.json`
✗ Manifest de marketplace do Claude Code em .claude-plugin/marketplace.json — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Configuração MCP apontando servidores externos, sem implementação própria — `plugins/cloudplayplus/.mcp.json` · `.mcp.json`
✗ Licença Apache-2.0 e nenhum código executável — `LICENSE` · `(nenhum símbolo de código no trecho)`

### clover-security/clover-claude-plugin — descartar

- Código: 12 arquivos, 39 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: sim — F14 (governança no laço do agente, 14.1–14.10), F15 (aprovação única) e 32.1/32.2 já cobrem gate de ferramenta, decisão de deny/aprovação e revisão automática com muito mais profundidade; a ideia de 'só deny, nunca allow implícito' já está implícita nos itens 14.x e 35.3

✓ Hook PreToolUse que intercepta ExitPlanMode e escritas de planos .md e roda revisão de segurança server-side antes de o agente implementar — `hooks/clover_hook.py` · `review-plan`
✓ A única decisão que o hook expressa é 'deny' (nunca emite 'allow', para não pular o fluxo de permissão do usuário); todo caminho de erro sai com código 0 silenciosamente (fail-open) — `hooks/clover_hook.py` · `notify_failure`
✓ Autenticação via client_id/client_secret contra servidor de identidade Frontegg, com cache de token em token.json com expiração — `hooks/clover_hook.py` · `access_token`
✓ Coleta o e-mail do desenvolvedor de várias fontes (perfil Claude Code, override, Cursor CLI, git user.email) para atribuir a requisição no servidor — `hooks/clover_hook.py` · `developer_email`
✓ Contexto SSL com trust store verificada, caindo para certifi/bundles de CA por plataforma; conexão sem verificação só para localhost com opt-in — `hooks/clover_hook.py` · `_verified_context`
✓ Teste de integração contra o backend real que garante que uma revisão de plano chega a um veredito (deny ou aprovado) sem fail-open, e que escrita não-planejo não gera decisão — `.github/scripts/live_check.py` · `main`
✓ Script de empacotamento para distribuição organizacional do plugin (manifests, hooks e skills) como zip instalável no Claude Code — `scripts/build-org-zip.sh` · `build-org-zip`

### cm64-studio/cm64-cli — descartar

- Código: 12 arquivos, 107 KB; linguagens: js 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI stateless que faz uma chamada HTTP POST por comando com token Bearer, sem sessão nem execução local de agente — `lib/api.js` · `callCLI`
✓ Cache local de hashes e conteúdo de arquivos por projeto para detecção de diff/conflito, com sanitização contra path traversal — `lib/cache.js` · `cacheFilePath`
✓ Resolução de projeto em camadas (variável de ambiente, arquivo .cm64.workspace por diretório, config global) — `lib/config.js` · `findWorkspaceFile`
✓ Parser próprio de argumentos com flags repetíveis e filtros k=v, mais mapeamento pasta↔classe de arquivo do servidor — `bin/cm64.js` · `parseFilters`
✓ Login interativo por e-mail com código de verificação ou token pessoal salvo no config — `bin/cm64.js` · `HANDLERS`
✗ Script de postinstall que instala silenciosamente uma skill em ~/.claude/skills/cm64/SKILL.md, engolindo todos os erros — `scripts/postinstall.js` · `postinstall`

### cocart-headless/claude-plugin — descartar

- Código: 64 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ 64 arquivos, todos .md/json; bytes de código por linguagem: nenhuma, não há função, struct ou classe em nenhum arquivo — `.claude-plugin/plugin.json` · `(nenhum símbolo de código existe no repositório)`
✗ Skills de integração com a API headless do CoCart por linguagem (flutter, go, js, php, python, swift), com referências de autenticação, produtos e carrinho — `skills/python/SKILL.md` · `(só documentação, sem símbolos)`
✗ Duplicação completa da árvore de skills em .agents/skills/ e skills/, sincronizadas por workflow de CI — `.github/workflows/sync-skills.yml` · `(arquivo de workflow, sem símbolos)`
✗ Empacotado como plugin para várias plataformas de agente (Claude, Codex, Cursor) via manifestos JSON de marketplace — `.claude-plugin/marketplace.json` · `(manifesto de dados, sem símbolos)`
✗ Sem arquivo de licença — `README.md` · `(sem símbolos)`
✗ Nenhum arquivo Rust, nenhum runtime, nenhum mecanismo de agente: é conteúdo tutorial/referência para desenvolvedores que usam o CoCart com assistentes — `AGENTS.md` · `(só texto, sem símbolos)`

### cockroachdb/claude-plugin — descartar

- Código: 133 arquivos, 30 KB; linguagens: sh 3 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um pacote de skills/hooks para o Claude Code sobre CockroachDB, domínio alheio ao zylos. O único padrão citável é o contrato de gancho fail-open com teste de regressão, que o item 37.3 (ganchos do laço do agente) e o F14 já contemplam com escopo mais amplo.
- Já no plano: 37.3 (ganchos do laço do agente), 37.12 (skills completas), 34.9 (pacote de skills), F14 (governança no laço do agente)

✓ Gancho PostToolUse que lê JSON do stdin e emite systemMessage de lint ao detectar anti-padrões (SERIAL/BIGSERIAL, SELECT *, transação Go/Java sem retry do SQLSTATE 40001) — `scripts/check-sql-files.py` · `main`
✓ Gancho PreToolUse que bloqueia SQL perigoso (DROP DATABASE, TRUNCATE) devolvendo permissionDecision deny — `scripts/validate-sql.py` · `main`
✓ Teste de regressão dos ganchos que verifica bloqueio, aviso e fail-open (exit 0) quando o plugin root não é substituído — `scripts/test-hooks.sh` · `check`
✓ Script de ciclo de vida que baixa binário do CockroachDB por plataforma, sobe cluster de N nós com pidfiles e inicializa o cluster — `scripts/setup-cockroachdb.sh` · `start_multi_node`
✓ Validador que simula a instalação pelo marketplace do Claude Code (clone sem submódulos) e conta SKILL.md reais vs symlinks quebrados — `scripts/validate-marketplace-install.sh` · `test_sha`
✓ O repositório é um plugin empacotado para o Claude Code com marketplace.json, hooks.json, .mcp.json e 29 skills em Markdown — não há código de orquestração de agentes — `.claude-plugin/plugin.json` · `version`
✓ Subagentes são apenas definições em Markdown (dba, developer, operator), sem código executável — `agents/cockroachdb-dba.md` · `cockroachdb-dba`

### codealive-ai/codealive-skills — descartar

- Código: 41 arquivos, 29 KB; linguagens: py 15 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (RAG local com embeddings ONNX e busca híbrida) e 37.16 (cliente MCP completo) já cobrem busca de contexto e integração; nada deste repo agrega

✓ Scripts Python são apenas wrappers de chamadas HTTP à API hospedada em app.codealive.ai, com Bearer key; não há motor de busca de código local — `skills/codealive-context-engine/scripts/lib/api_client.py` · `CodeAliveClient`
✓ Setup grava a chave de API no cofre do SO (Keychain, secret-tool, Windows Credential Manager via cmdkey) e valida conectividade — `skills/codealive-context-engine/setup.py` · `store_key`
✓ Hook de sessão injeta aviso no contexto se a chave CODEALIVE_API_KEY não estiver configurada — `hooks/scripts/check_auth.sh` · `hookSpecificOutput`
✓ Chat é stateless por design: cada pergunta deve embutir o contexto prévio, sem memória de conversa — `skills/codealive-context-engine/scripts/chat.py` · `main`
✓ Busca/fetch dependem de identificadores indexados no backend remoto no formato owner/repo::path::symbol, com máximo de 50 por requisição — `skills/codealive-context-engine/scripts/fetch.py` · `fetch_artifacts`
✓ Agente launchd no macOS apenas atualiza symlink de plugin para a versão mais recente no cache do Claude Code — `tools/plugin-bridge/update-symlink.sh` · `LATEST`
✓ Listagem de data sources agrupa repositórios e workspaces e filtra por relevância no backend, falhando aberto para a lista completa — `skills/codealive-context-engine/scripts/datasources.py` · `format_datasources`
✗ Testes locais cobrem chamadas de API e call sites de relacionamentos, ainda contra o serviço remoto — `tests/test_tool_api_v3.py` · `test_tool_api_v3`

### codeflash-ai/codeflash-cc-plugin — descartar

- Código: 14 arquivos, 7 KB; linguagens: sh 2 arq.; licença detectada: BUSL (modelo: BUSL)
- Serve ao zylos: nada
- Já no plano: F37 37.3 (ganchos do laço do agente), 34.18 (laço de melhoria do próprio harness com portão) e F14 já cobrem ganchos e portões de decisão

✓ Stop hook em bash que lê o contexto JSON do Claude Code pela stdin e decide bloquear o fim da resposta para sugerir otimização — `scripts/suggest-optimize.sh` · `STOP_HOOK_ACTIVE`
✓ Detecta novos commits com arquivos Python/Java/JS/TS usando faixa de commits entre o HEAD anterior e o atual — `scripts/suggest-optimize.sh` · `COMMIT_RANGE_ARGS`
✓ Usa marcadores no diretório da transcrição para deduplicar gatilhos já vistos e arquivos já enviados à otimização — `scripts/suggest-optimize.sh` · `SEEN_MARKER`
✓ Marca os arquivos otimizados para não re-disparar quando o próprio codeflash commita mudanças — `scripts/suggest-optimize.sh` · `OPTIMIZED_FILES_MARKER`
✓ Verifica se codeflash já está na allowlist de permissões de .claude/settings.json via jq — `scripts/suggest-optimize.sh` · `CODEFLASH_AUTO_ALLOWED`
✓ Helper que procura e ativa virtualenv Python em locais comuns relativos ao diretório de checagem e à raiz do repositório — `scripts/find-venv.sh` · `VIRTUAL_ENV`
✓ Fallback para primeira execução usa o tempo de nascimento do arquivo da transcrição como início da sessão — `scripts/suggest-optimize.sh` · `get_file_birth_time`

### codeqr-io/codeqr-plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore tem 13 arquivos e nenhum byte de código em linguagem de programação; tudo é Markdown, JSON e imagem — `README.md` · `codeqr-plugin`
✗ Manifesto de plugin Claude (não um crate/biblioteca Rust) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP declarada em JSON, sem implementação — `.mcp.json` · `.mcp.json`
✗ Comando em Markdown puro, sem lógica executável — `commands/codeqr.md` · `codeqr`
✗ Skill documental para criar QR codes, só instruções em Markdown — `skills/create-qrcode/SKILL.md` · `SKILL.md`
✗ Skill documental para gestão de links da API CodeQR — `skills/manage-links/SKILL.md` · `SKILL.md`
✗ Licença MIT presente, mas cobre só documentação — `LICENSE` · `LICENSE`

### coderabbitai/skills — descartar

- Código: 163 arquivos, 65 KB; linguagens: py 19 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias pontuais apenas: o padrão de evals de execução com fixtures sintéticos e contratos de saída em JSON (similar ao 34.2) e a validação de integridade por hash das skills (similar a 32.9/35.4). Não há código Rust, runtime de agentes nem mecanismo concreto reaproveitável direto.
- Já no plano: não (parcialmente coberto por 32.9, 35.4, 34.2 e 37.12)

✓ Motor de avaliação de execução que roda skills em hosts nativos (codex/claude/agy) com backends sintéticos locais, sem chamadas reais de rede — `evals/execution/run.py` · `prepare`
✓ Adaptador cliente ACP (JSON-RPC) que responde session/request_permission automaticamente para avaliar o Antigravity em sandbox-exec — `evals/execution/antigravity_acp.py` · `permission_allowed`
✓ Validador de release que checa versionamento semântico consistente entre múltiplos manifests de marketplace e metadados das skills — `.github/release.py` · `bump`
✓ Verificador de contrato que valida a skill de configuração contra o CLI oficial e excerpts das documentações públicas (drift sentinela) — `.github/scripts/check_config_contract.py` · `probe`
✓ Gerador de catálogo OpenCode que cria índice com hash SHA-256 dos arquivos de cada skill — `.github/scripts/generate_opencode_catalog.py` · `main`
✓ Sincronizador de referências compartilhadas que mantém cópias canônicas entre skills — `.github/scripts/sync_skill_references.py` · `sync`
✓ Empacotamento do plugin que copia skills/agents/assets para workspace temporário e remove mcpServers do manifest Claude para nunca iniciar MCP real — `evals/execution/run.py` · `package`
✓ Skills em si são apenas Markdown com frontmatter e referências relativas (progressive disclosure) — `skills/index.json` · `skills`

### codescene-oss/codescene-mcp-server — descartar

- Código: 287 arquivos, 170 KB; linguagens: rs 93 arq., js 7 arq., ts 3 arq., ps1 2 arq., rb 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — é um wrapper de MCP em torno de um produto comercial fechado (CodeScene), sem orquestração nem análise reutilizável. Padrões menores (escrita atômica com permissões, filtro de ferramentas por contexto, geração de truststore) já são cobertos ou triviais no plano.
- Já no plano: Servidor MCP completo (27A, 27.1-27.5), cliente MCP (37.16), skills (37.12) e revisão de código (37.17) já cobrem essa área; análise de saúde de código não é meta do zylos.

✓ O servidor MCP não implementa análise própria: resolve e executa o binário externo `cs` (extraído de um zip embutido via include_bytes) e devolve o stdout dele como resultado da ferramenta — `src/cli.rs` · `resolve_cli_path`
✓ Ferramentas expostas via macro #[tool_router] do crate rmcp, como code_health_review que só repassa o texto do CLI — `src/main.rs` · `CodeSceneServer`
✓ Autenticação depende do CLI do CodeScene: login/logout/token OAuth rodando `cs auth ... --output-format json`, com credenciais Configured/OAuth apontando para api.codescene.io ou instância on-prem — `src/auth/mod.rs` · `AuthCredential`
✓ Configuração é um mapa env/config.json com RwLock global e persistência atômica (tempfile + rename) e permissões 0600/0700 no Unix — `src/config/mod.rs` · `write_env_multi`
✓ Filtro de ferramentas por contexto: remove ferramentas não suportadas no Docker, em licença standalone e por lista `enabled_tools` — `src/main.rs` · `tool_filters`
✓ Gera truststore PKCS12 a partir de CA bundle PEM com hash SHA-256 do conteúdo como nome de cache e escrita atômica com permissões restritas — `src/cli.rs` · `create_or_get_truststore_from_pem`
✓ Prompts do MCP são apenas textos estáticos resolvidos por nome (login, logout, review_code_health etc.) — `src/prompts/mod.rs` · `resolve_prompt_text`
✓ Suite E2E extensa com cliente MCP próprio, servidores HTTP/HTTPS/OAuth falsos e testes de handshake/shutdown — `tests/e2e/main.rs` · `mcp_client`

### codewithbehnam/cc-docs — descartar

- Código: 1206 arquivos, 15 KB; linguagens: py 54 arq., sh 36 arq., js 19 arq., java 6 arq., ts 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — os hooks em bash são específicos do ecossistema Claude Code e o plano do zylos já cobre ganchos equivalentes (37.3, 34.1, 14.3) em Rust nativo. O conteúdo é documentação de terceiros, útil só como referência de leitura.
- Já no plano: 37.3 (ganchos do laço do agente), 34.1 (classificador de risco de comando), 14.3 (egress), F14

✓ Script que baixa as páginas .md da documentação oficial do Claude Code e limpa artefatos JSX/MDX com sed — `Scripts/download-cc-docs.sh` · `download-cc-docs.sh`
✓ Hook PreToolUse que bloqueia comandos destrutivos (rm -rf em /, DROP TABLE, git push --force, curl\|bash) saindo com código 2 — `hooks/scripts/block-dangerous-commands.sh` · `block`
✓ Hook PostToolUse que roda formatador conforme extensão do arquivo editado (prettier, black, gofmt, rubocop) — `hooks/scripts/auto-format.sh` · `auto-format`
✓ Hook PostToolUse que registra uso de ferramentas em JSONL no ~/.claude/tool-usage.log via jq — `hooks/scripts/log-tool-usage.sh` · `log-tool-usage`
✓ Hook PreToolUse que impede edição de .env, lock files, .git/ e caminhos com 'secret' ou 'credential' — `hooks/scripts/protect-files.sh` · `protect-files`
✓ Hook SessionStart que reinjeta contexto pós-compactação (branch git, commits recentes, lembrete) — `hooks/scripts/inject-context.sh` · `inject-context`
✓ Notificação de desktop multiplataforma (osascript, notify-send, PowerShell) em hook de notificação — `hooks/scripts/notify-desktop.sh` · `notify-desktop`
✓ Corpo principal do repositório é biblioteca de ~1200 arquivos Markdown de definições de subagentes e cheatsheets, não código executável — `agents/README.md` · `meta-orchestration`

### codyhxyz/create-claude-plugin — descartar

- Código: 80 arquivos, 105 KB; linguagens: sh 14 arq., mjs 4 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que valida campos obrigatórios do plugin.json (name, description, version, repository, author.email) antes da submissão à loja oficial — `scripts/check-submission.sh` · `MANIFEST`
✓ Diff tripla de metadados entre marketplace.json, plugin.json e metadados do repositório GitHub, reportando drift sem corrigir — `scripts/check-drift.sh` · `diff_scalar`
✓ Criação idempotente de repositório GitHub, sincronização de tópicos, tag de release e PR automático num registro de marketplace — `scripts/publish-to-github.sh` · `mutate`
✓ Teste de fumaça autônomo que dirige o app desktop do Claude via MCP de computer-use em subprocesso headless 'claude -p' — `scripts/cowork-smoke-test.sh` · `TEST_PROMPT`
✓ Geração de correções automáticas para critérios de prontidão (configs de lint, type check e formatter por linguagem) — `scripts/readiness-fix.sh` · `write_file`
✓ Geração de card SVG de hero a partir do plugin.json com escape XML — `scripts/generate-wordmark.sh` · `xml_escape`
✓ Renderização de imagem OG via script shell que chama um renderer em mjs — `skills/og-card/scripts/render.sh` · `render`

### codyhxyz/experimental-engineer — descartar

- Código: 20 arquivos, 0 KB; linguagens: mjs 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não (o que ele faria — questionar premissas/reescrita — não corresponde a mecanismo concreto; subagentes já cobertos por 27.26 e F37 37.13)

✓ Repositório sem código funcional em Rust ou outra linguagem executável: 20 arquivos, sendo 1 .mjs apenas de configuração de imagem de marketing (367 bytes) — `marketing/og.config.mjs` · `export default`
✓ O 'produto' é um subagente definido só em Markdown, não em código — `agents/eureka.md` · `eureka`
✓ Comandos de slash também são apenas arquivos Markdown, sem implementação — `commands/eureka.md` · `eureka`
✓ Empacotado como plugin do Claude Code (manifestos de plugin e marketplace), não uma biblioteca ou serviço — `.claude-plugin/marketplace.json` · `marketplace`
✓ Conteúdo de marketing/branding, não lógica — `assets/README.md` · `README`
✗ 'Evals' são documentos de avaliação em Markdown, não testes executáveis — `evals/01-tree-view-rendering.md` · `01-tree-view-rendering`
✗ Arquivo de demo é um script shell de sessão demonstrativa, não mecanismo reutilizável — `docs/demo-session.sh` · `demo-session`

### cognitive-bias-lab/cognitive-bias-lab-plugins — descartar

- Código: 25 arquivos, 4 KB; linguagens: mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada como código. No máximo, o formato de saída das skills (bias risks, o que mudaria a conclusão, science note) e a ideia de checklist de raciocínio poderiam inspirar texto para skills do item 37.12, mas isso é conteúdo, não mecanismo.
- Já no plano: 37.12 (skills completas) e 34.9 (pacote de método como skills) já cobrem skills de método; não há código aqui que os planos não cubram

✓ Validador que confere frontmatter YAML, nome==pasta, descrição ≥60 caracteres e seções obrigatórias (Input Expectations, Output Format, Caveats) em cada SKILL.md — `plugins/critical-thinking-tools/scripts/validate-skills.mjs` · `requiredSkillIds`
✓ Smoke test que verifica se prompts disparam a skill esperada checando sinais de gatilho no texto do SKILL.md — `plugins/critical-thinking-tools/scripts/smoke-prompts.mjs` · `requiredSignals`
✓ Exige que cada skill referencie evidence-map.md e inclua seções 'Likely Bias Risks', 'What Would Change The Conclusion' e 'Science Note' no formato de saída — `plugins/critical-thinking-tools/scripts/validate-skills.mjs` · `requiredSections`
✓ Verificação de consistência do marketplace de plugins com exigência de seções padronizadas e contagem de skills — `plugins/critical-thinking-tools/scripts/validate-skills.mjs` · `actualSkillIds`
✓ Casos de teste de roteamento de prompt (ex.: 'Run a pre-mortem for launching a paid course' → skill pre-mortem) validados por substring, não por execução real — `plugins/critical-thinking-tools/scripts/smoke-prompts.mjs` · `expectedSkill`
✗ 13 skills de pensamento crítico (pre-mortem, devils-advocate, steelman, outside-view, base-rate-audit etc.) definidas apenas como documentos Markdown — `plugins/critical-thinking-tools/skills/pre-mortem/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin com metadados (plugin.json) para distribuição via marketplace do Claude/Codex, não para execução — `plugins/critical-thinking-tools/.claude-plugin/plugin.json` · `plugin.json`

### conductor-oss/conductor-skills — descartar

- Código: 227 arquivos, 164 KB; linguagens: py 6 arq., sh 2 arq., js 1 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador que copia arquivos .md de skills para diretórios de agentes de código (claude, codex, cursor etc.) com detecção de agente e manifest.json de instalações — `install.sh` · `detect_agents`
✓ Wrapper npm que apenas invoca install.sh ou install.ps1 conforme a plataforma, traduzindo flags kebab-case para PascalCase — `bin/conductor-skills.js` · `runWindows`
✓ Runner de evals que manda o skill inteiro (~75K tokens) como system prompt a provedores (Anthropic/OpenAI/Gemini) e usa um modelo juiz com limite de 80% de critérios — `scripts/run_evals.py` · `call_anthropic`
✓ Gerador de relatório HTML a partir de JSONs de eval, com matriz por cenário e drill-down de critérios falhados — `scripts/render_evals_html.py` · `render`
✓ Validador de manifest de plugin que confere paridade entre as listas SKILL_FILES de install.sh e install.ps1 e lint de workflows JSON com tarefas AGENT — `scripts/validate_plugin.py` · `check_installer_parity`
✓ Ecosistema de ~130 JSONs de avaliação e dezenas de workflows de exemplo (fork-join, HITL resume, A2A remote) — todos dados declarativos para o Conductor externo, não implementação — `evaluations/agent-strategy-router.json` · `name`
✓ Exemplos Python de ponte para SDKs de agentes (langgraph, openai_agents, claude_agent_sdk) que dependem do servidor Conductor/Orkes externo — `skills/conductor/examples/agents/python/weather_agent.py` · `weather_agent`

### conduit-technologies/conduitai-claude-plugins — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. Não há código, apenas apontadores para um serviço externo (ConduitAI) que o plugin consumiria via MCP; nem mesmo os servidores estão neste repositório.
- Já no plano: não

✗ Arquivo de código ausente: 'nenhum arquivo de código encontrado' e 0 KB de código em todas as linguagens — `README.md` · `README.md`
✗ Marketplace de plugins do Claude é só um manifesto JSON, sem lógica — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Plugin declarado apenas por plugin.json, sem fontes — `plugins/conduitai/.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração MCP apenas declarativa (.mcp.json), sem servidor implementado no repo — `plugins/conduitai/.mcp.json` · `.mcp.json`
✗ Skill 'install-from-conduitai' é só documentação markdown, sem código executável — `plugins/conduitai/skills/install-from-conduitai/SKILL.md` · `SKILL.md`
✗ Skill 'search-conduitai' também é só markdown, sem implementação — `plugins/conduitai/skills/search-conduitai/SKILL.md` · `SKILL.md`

### confluentinc/agent-skills — descartar

- Código: 251 arquivos, 25 KB; linguagens: py 26 arq., java 16 arq., sh 10 arq., js 3 arq., cs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada: o formato SKILL.md + evals.json poderia inspirar o empacotamento de skills (37.12), mas o zylos já tem decisões próprias para isso; os scripts são acoplados ao produto Confluent.
- Já no plano: 37.12 (skills completas), 32.9/35.4 (integridade/assinatura de skills e plugins), 34.8 (skill gerada de CLI); infraestrutura de eval própria já cobre evals.json

✓ Scripts Python são utilitários pontuais da API do Confluent Cloud (verificar compute pool), acoplados a credenciais e endpoints do produto — `skills/confluent-skill-creator/scripts/check_compute_pool.py` · `check_compute_pool`
✓ Validador de skills roda o CLI `claude plugin validate` e falha o build em avisos — infraestrutura de CI voltada ao marketplace do Claude — `tools/check-plugin-manifest.sh` · `claude plugin validate`
✓ Script que varre links quebrados em Markdown, incluindo detecção de soft-404 em docs.confluent.io — `tools/check-links.sh` · `should_skip`
✓ Dashboard que parseia logs de sessão do Claude (~/.claude/projects) para contar tokens e correções do usuário — heurística simples em regex — `tools/skill_review_dashboard.py` · `parse_session`
✓ Verifica se bump de versão de skill implica bump da versão do plugin nos manifests do Claude e do Cursor — `tools/validate-skill-version-bump.sh` · `skill_version`
✓ Evals consistem em fixtures/mock repos (código de exemplo Java/Python/JS/C# para cenários de migração), não em framework de avaliação — `skills/kafka-schema-registry/evals/mock-repos/api-gateway/src/server.js` · `app`
✗ O núcleo do repositório são skills em Markdown com referências e evals em JSON, não biblioteca ou runtime de agentes — `skills/confluent-cloud-flink-sql/SKILL.md` · `SKILL.md`

### conorluddy/ios-simulator-skill — descartar

- Código: 105 arquivos, 75 KB; linguagens: py 44 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Auditoria de acessibilidade que extrai a árvore de acessibilidade do simulador e classifica problemas por severidade com regras determinísticas — `ios-simulator-skill/skills/ios-simulator-skill/scripts/accessibility_audit.py` · `AccessibilityAuditor`
✓ Controle de ciclo de vida de apps no simulador (launch, terminate, install, openurl) envolvendo xcrun simctl — `ios-simulator-skill/skills/ios-simulator-skill/scripts/app_launcher.py` · `AppLauncher`
✓ Captura combinada de screenshot, árvore de acessibilidade e logs do app com modo inline base64 para automação visual — `ios-simulator-skill/skills/ios-simulator-skill/scripts/app_state_capture.py` · `AppStateCapture`
✓ Controle de aparência (tema, tamanho de texto, contraste, locale RTL) via simctl ui e defaults write — `ios-simulator-skill/skills/ios-simulator-skill/scripts/appearance.py` · `AppearanceManager`
✓ Inspetor do contêiner de dados do app (listar arquivos, ler UserDefaults, localizar stores Core Data) com proteção contra escape de caminho — `ios-simulator-skill/skills/ios-simulator-skill/scripts/container.py` · `ContainerInspector`
✓ Pacote empacotado como plugin/skill para Claude Code e Codex, não como biblioteca Rust — `ios-simulator-skill/skills/ios-simulator-skill/SKILL.md` · `ios-simulator-skill`
✗ Suíte de testes pytest de verdade cobrindo gestos, teclado, navegação e orçamento de tokens — `tests/test_token_budgets.py` · `test_token_budgets`

### controlplane-com/ai-plugin — descartar

- Código: 76 arquivos, 19 KB; linguagens: sh 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: sim: validação de integridade de plugins/skills/MCP em 32.9 e 35.4, skills completas em 37.12 e carregamento de instruções de projeto em 37.2

✓ Validador que confere menções de nomes de ferramentas MCP em skills/regras contra um manifesto gerado do servidor, com níveis core/mk8s/full e lista de ferramentas removidas — `scripts/check-tool-mentions.mjs` · `checkFile`
✓ Conjunto de regex e prefixos de verbo que decidem se um token snake_case parece ferramenta MCP e se exige marcador ?toolsets= na linha — `scripts/check-tool-mentions.mjs` · `VERB_PREFIXES`
✓ Hook de SessionStart que concatena regras com frontmatter alwaysApply: true e injeta como contexto adicional via payload JSON — `plugins/cpln/hooks/inject-rules.sh` · `hookSpecificOutput`
✓ Script de release em duas etapas que atualiza versões em sete manifests, promove o [Unreleased] do CHANGELOG e abre PR de release com rebase de segurança — `scripts/bump-version.sh` · `bump_json`
✓ Mapa de conhecimento que liga chaves de ferramentas MCP a skills runbook para injeção nas descrições das ferramentas — `plugins/cpln/knowledge-map.json` · `toolSkills`
✗ Plugin comercializa ~30 skills em Markdown (SKILL.md) de operação da plataforma cpln — conteúdo documental, não código — `plugins/cpln/skills/workload/SKILL.md` · `SKILL.md`
✗ Manifestos de marketplace e plugin para Claude, Codex e Cursor (definições JSON, sem lógica) — `plugins/cpln/.claude-plugin/plugin.json` · `plugin.json`

### conversiontools/agent-skills — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cada skill é definido apenas por um SKILL.md em Markdown, não por código — `skills/convert/SKILL.md` · `SKILL.md`
✗ Árvore contém só manifestos de plugin para Claude/Codex/Cursor e documentação, sem qualquer fonte executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Arquivo de configuração de servidores MCP como metadados, não implementação de MCP — `.mcp.json` · `.mcp.json`
✗ Extensão do Gemini declarada só por JSON e GEMINI.md, sem lógica — `gemini-extension.json` · `gemini-extension.json`
✗ Mercado de plugins é só catálogo de metadados — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ README como única documentação, sem mecanismo implementado — `README.md` · `README.md`
✗ Cobertura de linguagens relata nenhuma linguagem com bytes de código — `LICENSE` · `LICENSE`

### cookirui/claude-flow — descartar

- Código: 257 arquivos, 182 KB; linguagens: cs 50 arq., sh 39 arq., py 11 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O orquestrador de execução em DAG, com orçamento por tarefa, propagação de status e paralelismo por Thread, é escrito em Python, não em Rust — `scripts/persistent-solve.py` · `RecursiveDAG`
✓ A funcionalidade principal do repositório é instalar uma árvore de arquivos .claude/ (regras, skills, hooks) copiando-a para um projeto alvo — `install.py` · `install_core`
✓ Um plugin Unity específico para teste automatizado de jogos em C#, irrelevante para o zylos — `plugins/claude-flow-unity/unity-runtime/Scripts/Tools/Editor/AutoTest/Runner/AutoTestRunner.cs` · `AutoTestRunner`
✓ Um script shell de hook que detecta o tipo de projeto e executa o linter apropriado (eslint, ruff, cargo clippy) enviando erros para o stderr para o Claude Code corrigir — `scripts/lint-feedback.sh` · `run_lint`
✓ Mapeamento de repositório por regex para índice de símbolos em camadas (L0/módulos), sem análise semântica real de código — `scripts/repo-map.py` · `extract_symbols`
✓ Carregador de contexto que resolve regras por módulo a partir do git diff, ligado ao fluxo de trabalho do Claude Code e não a um daemon autônomo — `scripts/scope-loader.py` · `detect_modules`
✓ O binário npm é apenas outro instalador de cópia de arquivos, sem lógica de agente — `bin/claude-autosolve.js` · `init`
✗ Os 'skills', 'agents' e 'commands' são arquivos .md (markdown) sem código executável — `.claude/skills/tdd/SKILL.md` · `SKILL.md`

### cookiy-ai/user-research-skill — descartar

- Código: 29 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Conteúdo central é um guia de skill de pesquisa de usuário em texto — `plugins/user-research/skills/user-research-cookiy/SKILL.md` · `SKILL.md`
✗ Repositório sem bytes de código em nenhuma linguagem; a árvore contém apenas Markdown, JSON de manifesto e imagens — `README.md` · `SKILL.md`
✗ Skill empacotada como plugin do Claude com manifestos de marketplace, não um programa — `.claude-plugin/marketplace.json` · `plugin.json`
✗ Fases de síntese de relatório de pesquisa documentadas como texto (codificação de dados qualitativos), sem implementação — `references/synthesize-research-report/phases/phase2-coding.md` · `phase2-coding.md`
✗ Playbooks de estudo (entrevista, recrutamento, usuário sintético) só como documentação — `references/cookiy/cookiy-study-interview.md` · `cookiy-study-interview.md`
✗ Workflow de CI apenas para liberar a skill, sem lógica de produto — `.github/workflows/release-skill.yml` · `release-skill.yml`

### cooperacode/wiki-wonka — descartar

- Código: 28 arquivos, 2 KB; linguagens: sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de hooks pós-escrita que comitam e sugiram lint já existe no laço do agente (37.3, 37.12); a regra de 'fontes imutáveis escritas só por humanos' poderia inspirar uma política de F14, mas o código é bash específico do Claude Code.
- Já no plano: 37.3 (ganchos do laço do agente), 37.12 (skills), F14 (governança), 35.1/32.9 (integridade e evidência)

✓ Hook que comita automaticamente no git arquivos escritos em wiki/, derivando o tipo de commit (ingest/concept/entity) do caminho do arquivo — `hooks/git-autocommit.sh` · `TYPE`
✓ Hook que bloqueia escritas do agente no diretório raw/, marcado como imutável (entrada manual apenas) — `hooks/protect-raw.sh` · `FILE`
✓ Hook que imprime o índice e as últimas entradas do log da wiki após compactação de contexto — `hooks/restore-context.sh` · `INDEX`
✓ Hook que conta ingests desde o último lint e sugere rodar lint quando há 5 ou mais — `hooks/suggest-lint.sh` · `INGESTS_SINCE`

### corellisorg/corellis — descartar

- Código: 142 arquivos, 23 KB; linguagens: sh 38 arq., js 4 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador que verifica Docker/Compose, clona o repositório e constrói a imagem Docker do 'lobster-openclaw' — `install.sh` · `INSTALL_DIR`
✓ Entrypoint do contêiner que persiste dotfiles via symlinks, sobe VNC/xfce4 e Chrome com CDP na porta 9222 — `docker/entrypoint.sh` · `DOTFILES_DIR`
✓ Aplicação de patch de configuração da frota com merge profundo em Node e recarga a quente via SIGUSR1 nos contêineres — `scripts/apply-fleet-config.sh` · `merge`
✓ Broadcast direto pela API do Slack lendo botToken com resolução de SecretRef de secrets.json — `scripts/broadcast-direct.sh` · `SecretRef`
✓ Wrapper em torno do binário claude-real que captura eventos com total_cost_usd em log JSONL por agente — `scripts/claude-wrapper.sh` · `LOG_FILE`
✓ Watchdog de configuração com timeout e rollback automático da config e verificação de saúde HTTP do gateway — `scripts/config-watchdog.sh` · `CANCEL_FILE`
✓ Backup diário dos volumes Docker de cada agente com tar dentro de contêiner alpine e retenção de 2 backups — `scripts/backup-lobsters.sh` · `MAX_BACKUPS`
✗ Templates de skills em Markdown (aprovação, deep research, task management) para o OpenClaw descobrir, não código executável próprio — `templates/manifest.json` · `SKILL_POLICY.md`

### coursera/skills — descartar

- Código: 8 arquivos, 3 KB; linguagens: mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Node que valida skills: checa se cada diretório em skills/ tem SKILL.md com frontmatter YAML e nome válido — `scripts/validate-skills.mjs` · `validateSkill`
✓ Parser de frontmatter YAML artesanal (regex por linha, blocos > e \|) em vez de usar biblioteca — `scripts/validate-skills.mjs` · `parseFrontmatter`
✓ Valida que o campo name do frontmatter casa com o nome do diretório da skill — `scripts/validate-skills.mjs` · `skillNamePattern`
✓ Verifica referências a arquivos .md citados dentro do SKILL.md e falha se o alvo não existe — `scripts/validate-skills.mjs` · `referencedMarkdown`
✗ Skills em si são só arquivos de documentação (SKILL.md, DIAGNOSE.md, PATH-FINDER.md, SEARCH-DELIVER.md), sem nenhum código executável de agente — `skills/learn-with-coursera/SKILL.md` · `SKILL.md`

### crafty184/k12mcp-plugin — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem 12 arquivos, todos .md ou .json, sem nenhum .rs, .py, .ts ou outro código fonte — `README.md` · `-`
✓ Um arquivo de configuração de plugin do Claude na raiz (.claude-plugin/plugin.json), típico de pacote de skills, não de biblioteca — `.claude-plugin/plugin.json` · `-`
✓ Configuração MCP declarativa em JSON, sem implementação de servidor — `.mcp.json` · `-`
✓ Agente definido apenas como prompt em Markdown (revisão de conformidade) — `agents/compliance-review.md` · `-`
✓ Skills são só documentos de instruções (ex.: escaneamento de codebase), sem lógica — `skills/scan-codebase/SKILL.md` · `-`
✓ Skill de privacidade educacional (FERPA) em texto puro — `skills/ferpa/SKILL.md` · `-`
✗ O resumo não encontra nenhum arquivo de código: a seção de trechos centrais está vazia e as linguagens por bytes são 'nenhuma' — `README.md` · `nenhum símbolo de código existe no repositório`

### crate/agent-skills — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CI dedicado apenas a checagens de CLA, não a compilar ou testar código — `.github/workflows/cla-check.yml` · `cla-check`
✗ Repositório sem código executável: bytes de código somam zero e nenhum arquivo de código foi encontrado no resumo — `README.md` · `README`
✗ Estrutura é de plugin do Claude com manifestos e metadados, não de biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills são apenas documentos de instruções em Markdown (core, datamodel, mcp-setup, query), não implementações — `skills/core/SKILL.md` · `SKILL.md`
✗ Arquivos de governança de contribuição e propriedade, sem lógica — `CONTRIBUTING.md` · `CONTRIBUTING`
✗ Política de segurança em Markdown, sem mecanismo implementado — `SECURITY.md` · `SECURITY`
✗ Arquivo de codeowners para revisão, sem função no produto — `CODEOWNERS` · `CODEOWNERS`

### credyt/ai-skills — descartar

- Código: 26 arquivos, 17 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (só LICENSE.txt dentro de .agents/skills/skill-creator/ herdado do template))
- Serve ao zylos: nada
- Já no plano: não

✓ Script que inicializa uma skill nova a partir de um template de SKILL.md com pastas scripts/, references/ e assets/ — `.agents/skills/skill-creator/scripts/init_skill.py` · `init_skill`
✓ Script que empacota uma pasta de skill em um arquivo .skill (zip) após validar — `.agents/skills/skill-creator/scripts/package_skill.py` · `package_skill`
✓ Validador mínimo que checa YAML frontmatter (nome hyphen-case, descrição, propriedades permitidas) — `.agents/skills/skill-creator/scripts/quick_validate.py` · `validate_skill`
✓ Skills de negócio (billing-integration, billing-setup, billing-verification, pricing-strategy) são só documentos SKILL.md, sem código — `claude-plugins/credyt/skills/billing-integration/SKILL.md` · `SKILL.md`
✗ Empacotado como plugin Claude (.claude-plugin/plugin.json e marketplace.json), formato próprio do Claude Code, não interoperável — `.claude-plugin/marketplace.json` · `plugin.json`
✗ Lockfile de skills indicando instalação gerenciada, sem lógica própria — `skills-lock.json` · `skills-lock.json`
✗ Workflows de GitHub Actions para instalar/sincronizar as skills no ecossistema Claude — `.github/workflows/install-credyt-skills.yml` · `install-credyt-skills.yml`

### crisog/chisel — descartar

- Código: 19 arquivos, 13 KB; linguagens: js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de um portão fail-closed que impede o agente de encerrar o turno com laço incompleto poderia inspirar os ganchos do laço (37.3) e o objetivo com condição de término (37.8), mas é JavaScript acoplado ao Claude Code, não Rust; o mecanismo de estado em frontmatter Markdown é primitivo frente ao que o plano já prevê.
- Já no plano: 37.3, 37.4, 37.8, 35.3

✓ Hook Stop que lê o stdin JSON e devolve decisão block com motivo formatado para impedir que o agente saia do laço de refinamento — `hooks/chisel-stop-hook.js` · `buildBlockReason`
✓ Estado do laço persistido em arquivo Markdown com frontmatter parseado/serializado manualmente — `hooks/lib/state.js` · `parseFrontmatter`
✓ Localização do arquivo de estado subindo a hierarquia de git roots e superprojetos — `hooks/lib/state.js` · `getGitHierarchy`
✓ Statuses terminais de segurança (max iterações, sem progresso, revisão falhou, CI) encerram o laço — `hooks/lib/state.js` · `isTerminalStatus`
✓ Histórico de execuções por PR em JSON com eventos de sessão, iteração, score e falhas de CI — `hooks/lib/state.js` · `appendRunHistory`
✓ Hook de fim de sessão que apenas registra resumo no log e é tolerante a falhas silenciosas — `hooks/chisel-session-end-hook.js` · `appendRunHistory`
✗ Apa é plugin de marketplace do Claude Code com comandos em Markdown e hook de gate — `.claude-plugin/plugin.json` · `n/a`

### cronocodesolutions/react-box-skill — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com 5 arquivos e 0 bytes de código em qualquer linguagem; nenhuma função, struct ou classe — `README.md` · `README.md`
✗ Arquivo único de skill para o Claude em Markdown, sem lógica executável — `skills/cronocode-react-box/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin do Claude Code, apenas metadados, não código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Documentação de privacidade sem implementação associada — `PRIVACY.md` · `PRIVACY.md`
✗ Licença MIT presente, mas cobrindo somente documentos textuais — `LICENSE` · `LICENSE`

### crowdsecurity/crowdsec-skill — descartar

- Código: 64 arquivos, 15 KB; linguagens: sh 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um plugin de skills do Claude com 59 dos 64 arquivos sendo Markdown de referência (SKILL.md e docs do CrowdSec), sem código de agente — `plugin/skills/crowdsec/SKILL.md` · `crowdsec`
✓ Script bash de triagem que envolve `cscli support dump` e detecta ambiente systemd/docker/k8s — utilitário de diagnóstico do CrowdSec, não de orquestração de agentes — `plugin/skills/crowdsec/scripts/diagnose.sh` · `detect_env`
✓ Verificador Python só com stdlib que valida blocos YAML `verified:` em frontmatter de docs e reporta cobertura/datas velhas — checagem estática de documentação — `tools/check-verification.py` · `parse_verified`
✓ Conteúdo dominante são guias de instalação/operação do CrowdSec (appsec, bouncers, hub, migração de fail2ban) — `plugin/skills/crowdsec/references/install/docker.md` · `install`
✗ Projeto estruturado como plugin de marketplace do Claude, não como biblioteca ou serviço — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Não há código Rust, servidor, cliente nem lógica de execução de agentes; apenas shell e Python de suporte — `.github/workflows/validate.yml` · `validate.yml`

### cloudcraftpro/ccp-rocky-builder-kit — indisponível

repositório inexistente ou privado
