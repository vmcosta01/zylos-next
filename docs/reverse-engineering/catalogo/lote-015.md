# Catálogo — lote 015

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 6 · descartar 42 · indisponível 2 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [ankitkr3/compounded](https://github.com/ankitkr3/compounded) | garimpar | Código real e testado (Python puro, stdlib) com um mecanismo concreto de escada de confiança para skills/memória aprendidas, que complementa os itens 32.6, 34.20 e 37.12 do plano sem ser coberto por eles |
| 2 | [anthropics/anthropic-cli](https://github.com/anthropics/anthropic-cli) | garimpar | CLI Go sólida da API da Anthropic com três mecanismos concretos e bem-feitos (viewer web de sessão com segurança exemplar, camada declarativa plan/apply com lockfile e dispatcher de sandboxes em Kubernetes), mas a maior parte (aprovação de ferramenta, rastro, cockpit, gateway) já está coberta pelo plano do zylos |
| 3 | [anthropics/claude-agent-sdk-demos](https://github.com/anthropics/claude-agent-sdk-demos) | garimpar | Coleção de demos em TS/Python sobre o Claude Agent SDK, com código real mas sem licença; útil como referência de padrões (canUseTool bloqueante, hooks, subagentes, UI dinâmica), não como dependência. |
| 4 | [anthropics/claude-plugins-public](https://github.com/anthropics/claude-plugins-public) | garimpar | Catálogo de plugins com muito Markdown, mas tem código real e bem pensado: servidores MCP de canais (Telegram/Discord/iMessage) com emparelhamento e allowlist, e scanner de segurança com sandbox e relay de provedor. |
| 5 | [apurvbazari/claude-plugins](https://github.com/apurvbazari/claude-plugins) | garimpar | Código real em shell/Python para plugins do Claude Code (gates de CI, auditoria de docs, hooks), útil só como referência de boas práticas de CI, não como componente do zylos. |
| 6 | [armoriq/armorclaude](https://github.com/armoriq/armorclaude) | garimpar | Plugin Node.js maduro de governança por hooks para o Claude Code (intenção, política, auditoria WAL, daemon de sockets) — não é Rust, mas tem mecanismos concretos reaproveitáveis para as fases F14/F15/F20 do zylos. |
| 7 | [andyuninvited/tinman_for_claudecode](https://github.com/andyuninvited/tinman_for_claudecode) | descartar | Pequeno utilitário Python (22 arquivos, 31 KB) que agenda chamadas ao CLI `claude` com um checklist em Markdown; é código real mas simples, em Python, com mecanismo já coberto pelo plano do zylos e licença GPL incompatível. |
| 8 | [aneja5/forge-skills](https://github.com/aneja5/forge-skills) | descartar | Repositório de prompts/skills em Markdown para Claude Code, sem código Rust ou mecanismo real de agentes; o conteúdo é essencialmente documentação e scripts shell auxiliares. |
| 9 | [anil-matcha/ai-voice-agent](https://github.com/anil-matcha/ai-voice-agent) | descartar | Script Python único de demo de voz (Deepgram STT + OpenAI + TTS) sem estrutura de agente, orquestração nem mecanismo reaproveitável ao zylos. |
| 10 | [anil-matcha/open-ai-design-agent](https://github.com/anil-matcha/open-ai-design-agent) | descartar | App web de design criativo (canvas Konva + proxy FastAPI para Muapi) sem mecanismo de agente/orquestração reaproveitável em Rust para o zylos. |
| 11 | [animaapp/mcp-server-guide](https://github.com/animaapp/mcp-server-guide) | descartar | Repositório de documentação/skills em Markdown para o serviço Anima, sem código funcional (só um script shell de espelho de arquivos), nada reaproveitável ao zylos. |
| 12 | [animeshpatni94/parrot](https://github.com/animeshpatni94/parrot) | descartar | É só um skill/prompt anti-repetição para o Claude Code com hooks de instalação e evals pequenos em Python/JS — nada de orquestração de agentes, gateway, MCP ou código Rust reaproveitável. |
| 13 | [anipotts/claude-code-tips](https://github.com/anipotts/claude-code-tips) | descartar | É um site de conteúdo (Astro) com guias e dicas; o código real nos trechos é só de componentes de UI Starwind, sem mecanismo de agente reaproveitável |
| 14 | [annondeveloper/ui-kit](https://github.com/annondeveloper/ui-kit) | descartar | Biblioteca de componentes React/TypeScript (UI kit com MCP para gerar TSX), sem qualquer mecanismo de agentes/orquestração aplicável ao zylos, que é Rust e usa Leptos, não React. |
| 15 | [anotb/management-consulting-plugin](https://github.com/anotb/management-consulting-plugin) | descartar | Pacote só de documentos Markdown (skills/prompts de consultoria) sem nenhum código executável; não há mecanismo reaproveitável para o zylos. |
| 16 | [anthropics/claude-agent-sdk](https://github.com/anthropics/claude-agent-sdk) | descartar | O repositório não é um SDK de agentes em si, mas a infraestrutura de automação do próprio repo (triagem de issues via GitHub Actions, wrappers de segurança em shell, exemplos de session stores em TypeScript) sem motor de agentes reaproveitável em Rust. |
| 17 | [anthropics/claude-code](https://github.com/anthropics/claude-code) | descartar | Código TypeScript são plugins/hooks do Claude Code (mods de diff, agents-md, telemetria, segurança) para um produto de licença proprietária; mecanismos equivalentes já estão no plano e nada é reaproveitável em Rust. |
| 18 | [anthropics/courses](https://github.com/anthropics/courses) | descartar | Repositório de material didático (notebooks Jupyter de tutorial de API/prompting), sem biblioteca, serviço ou mecanismo reaproveitável em código; além disso a licença CC BY-NC 4.0 impede uso no produto. |
| 19 | [anthropics/knowledge-work-plugins](https://github.com/anthropics/knowledge-work-plugins) | descartar | Coleção de skills em Markdown para Claude Code com alguns scripts Python de domínio específico (bio-ciência/CI), sem mecanismo reaproveitável para o zylos. |
| 20 | [anthropics/launch-your-agent](https://github.com/anthropics/launch-your-agent) | descartar | Não há código real: só Markdown/HTML de skills do Claude (SKILL.md, referências e templates de UI), nada executável ou reaproveitável em Rust. |
| 21 | [aomi-labs/skills](https://github.com/aomi-labs/skills) | descartar | Repositório de skills/documentação para crypto (aomi), quase sem código executável real e nada reaproveitável ao plano do zylos. |
| 22 | [apiiro/mcp-server](https://github.com/apiiro/mcp-server) | descartar | Não há código nenhum: 10 arquivos, zero bytes de código, só JSON de manifestos de plugin (Claude/Cursor/Gemini) e um SKILL.md em Markdown. |
| 23 | [apimatic/context-matic](https://github.com/apimatic/context-matic) | descartar | Não há nenhum código real: 21 arquivos, zero bytes de código, apenas configs de plugin MCP (Claude/Cursor), skills em Markdown e templates de issue. |
| 24 | [apollographql/skills](https://github.com/apollographql/skills) | descartar | Repositório de skills em Markdown para o ecossistema Apollo/GraphQL com scripts bash de apoio; não há mecanismo de orquestração de agentes reaproveitável e o conteúdo é específico de Apollo |
| 25 | [apolloio/apollo-mcp-plugin](https://github.com/apolloio/apollo-mcp-plugin) | descartar | Não há código real: é um pacote de manifesto/skills (JSON e Markdown) do Apollo para clientes MCP, sem nenhuma linha de código executável |
| 26 | [aporthq/aport-agent-guardrails](https://github.com/aporthq/aport-agent-guardrails) | descartar | Projeto TypeScript/Python/Bash que só empacota hooks e chama uma API externa de avaliação (o motor vive em outro repo), sem mecanismo Rust reaproveitável que o plano do zylos ainda não cubra. |
| 27 | [aptos-labs/aptos-agent-skills](https://github.com/aptos-labs/aptos-agent-skills) | descartar | Repositório só de documentação Markdown (skills/prompts para Claude) para a blockchain Aptos, sem nenhum código executável e sem relação com o plano do zylos. |
| 28 | [archcore-ai/archcore-plugin](https://github.com/archcore-ai/archcore-plugin) | descartar | É um plugin de hooks/skills em shell e TypeScript para Claude Code/Cursor/Copilot/Codex, sem nada de Rust nem de agentes de IA em si; é documentação de método (skills .md) com guardas de hook, mecanismo que o plano já cobre melhor. |
| 29 | [arescope/gemini-plugin-cc](https://github.com/arescope/gemini-plugin-cc) | descartar | Plugin Claude Code em JavaScript/MJS que empacota a CLI do Antigravity (agy) para consultas e revisões; é orquestração de processo externo, não mecanismo reaproveitável além do que o plano já cobre. |
| 30 | [ariadne-coil/future-video-render-claude-plugin](https://github.com/ariadne-coil/future-video-render-claude-plugin) | descartar | Plugin Claude (Python stdlib) que apenas submete/consulta/cancela renders num serviço de vídeo externo via API HTTP; nada de Rust, orquestração ou mecanismo reaproveitável ao zylos. |
| 31 | [arianlopezc/trabuco](https://github.com/arianlopezc/trabuco) | descartar | Gerador/scaffolder de projetos Java Spring Boot (Go+CLI+plugin Claude) com orquestrador de migração em 14 fases e servidor MCP; nada de gateway de modelos, agentes de runtime, sandbox, memória/RAG ou cockpit que o zylos não já cubra com mais profundidade. |
| 32 | [aristoapp/claude-membase](https://github.com/aristoapp/claude-membase) | descartar | Plugin TypeScript exclusivo para Claude Code que envia memória/wiki para um serviço remoto via OAuth; nada disso é reaproveitável para o zylos, cujas fases F22/F27 já cobrem memória local e MCP com outro desenho. |
| 33 | [armosec/armoctl](https://github.com/armosec/armoctl) | descartar | CLI Go do produto ARMO (CSP/compliance) para API de terceiros; só a convenção de gerar skills a partir da árvore de comandos é curiosidade, nada de mecanismo de agentes reaproveitável. |
| 34 | [arnaudovproject/mutter](https://github.com/arnaudovproject/mutter) | descartar | Coleção de skills Markdown e um script Python de validação de docs/tasks para harnesses Claude/Cursor/OpenCode; sem engine de agentes, gateway ou código Rust, e nada que o plano não cubra. |
| 35 | [arnav1906/intern-101](https://github.com/arnav1906/intern-101) | descartar | Conjunto de plugins/skills Python para extrair e indexar transcrições de sessões do Claude Code/Codex em Markdown local; mecanismo útil (parser de .jsonl e índice de contexto) mas específico do formato de sessão desses harnesses, sem componente reaproveitável pelo plano do zylos. |
| 36 | [arneesh/agent-protocols](https://github.com/arneesh/agent-protocols) | descartar | Coleção de skills em Markdown e hooks bash para plugin do Claude Code, sem Rust e sem mecanismo genérico que o plano não cubra |
| 37 | [arpan-k09/claude-voice-cue](https://github.com/arpan-k09/claude-voice-cue) | descartar | JS pequeno que só toca um aviso sonoro quando o Claude Code pede input; mecanismo trivial e fora do escopo Rust do zylos |
| 38 | [arslan70/haytham](https://github.com/arslan70/haytham) | descartar | Pipeline de validação de ideias de negócio em Python/markdown para Claude Code (prompts, hooks e validadores de documento), sem motor de agentes ou qualquer mecanismo reaproveitável em Rust pelo plano. |
| 39 | [arturl95/merit-aktiva-skills](https://github.com/arturl95/merit-aktiva-skills) | descartar | Repositório sem nenhum código: só Markdown de skills/instruções para o ERP Merit Aktiva (contabilidade estoniana), sem mecanismo executável reaproveitável para o zylos. |
| 40 | [arturnbull/designer-notes](https://github.com/arturnbull/designer-notes) | descartar | Ferramenta JS de anotação visual de design em páginas HTML com skills para Claude/Cursor/Codex; código real, mas nada reaproveitável para a plataforma de agentes em Rust do zylos. |
| 41 | [arturseo-geo/cowork-backlink-intelligence](https://github.com/arturseo-geo/cowork-backlink-intelligence) | descartar | Não há nenhum código real: só Markdown de skills/comandos, YAML de registro de falhas e JSON de configuração; é material de prompt para Claude Code, não um projeto reaproveitável. |
| 42 | [arturseo-geo/cowork-geo-plugin](https://github.com/arturseo-geo/cowork-geo-plugin) | descartar | Repositório sem nenhum código real: apenas arquivos Markdown de skills/comandos, YAML declarativo e metadados de plugin do Claude Code; 0 bytes de código e nenhum mecanismo implementado. |
| 43 | [arturseo-geo/cowork-seo-content-pipeline](https://github.com/arturseo-geo/cowork-seo-content-pipeline) | descartar | Repositório sem nenhum código real: só Markdown (comandos, skills), YAML de metadados e JSON de configuração — documentação/prompt de pipeline de SEO, nada reaproveitável para o zylos. |
| 44 | [arturseo-geo/cowork-social-automation](https://github.com/arturseo-geo/cowork-social-automation) | descartar | Não há nenhum código real: 0 bytes de código, só Markdown de prompts/skills, YAML de config e templates; nada mecanicamente reaproveitável ao zylos. |
| 45 | [arturseo-geo/cowork-vps-ops](https://github.com/arturseo-geo/cowork-vps-ops) | descartar | Repositório sem nenhum código real (0 bytes de código em 21 arquivos): apenas Markdown de skills/comandos, YAML declarativo e templates para uso manual com Claude Code em um VPS. |
| 46 | [arturseo-geo/cowork-wordpress-publisher](https://github.com/arturseo-geo/cowork-wordpress-publisher) | descartar | Repositório só com Markdown/JSON (23 arquivos, 0 KB de código, nenhuma linguagem de programação): prompts e skills para Claude, sem mecanismo executável; a regra manda descartar quando não há código real. |
| 47 | [arzitech/project-notion](https://github.com/arzitech/project-notion) | descartar | Não há código real: 11 arquivos só de documentação (skills em Markdown e plugin.json), zero bytes de código e nenhum mecanismo executável. |
| 48 | [asaferdman23/career-brand-plugin](https://github.com/asaferdman23/career-brand-plugin) | descartar | Não há código real além de um script de notificação de 674 bytes; o restante é documentação/definições de skill em Markdown e YAML, sem mecanismo reaproveitável ao zylos. |
| 49 | [apertura-ai/arquestra-claude-plugin](https://github.com/apertura-ai/arquestra-claude-plugin) | indisponível | repositório inexistente ou privado |
| 50 | [arxiv/2606.24937](https://github.com/arxiv/2606.24937) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### ankitkr3/compounded — garimpar

- Código: 56 arquivos, 81 KB; linguagens: py 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de escada de confiança (proposto→verificado→confiável→autônomo com contadores de uso/correção e varredura de propostas obsoletas) serve como referência concreta para o 32.6 (curador de memória/skills em segundo plano) e para o 37.12 (skills completas com confiança progressiva). O scanner de ameaças em skills propostas reforça o 32.9 (integridade de skills/plugins). A injeção de regras aprendidas com orçamento de caracteres é um padrão útil para o laço do agente (F14/37.3).
- Já no plano: parcialmente: 32.6, 32.9, 34.20, 37.12 cobrem curadoria e skills, mas nenhuma cobre a escada de confiança com contadores de uso/correção nem a varredura de propostas obsoletas

✓ Banco SQLite em WAL com schema versionado para rastrear estado, contadores de uso e correções de cada skill proposta — `scripts/_lib.py` · `SCHEMA_SQL`
✓ Escada de confiança com estados proposed→verified→trusted→autonomous e limiares numéricos de promoção/demotião — `scripts/_lib.py` · `PROMOTION_VERIFIED_TO_TRUSTED_USES`
✓ Scanner de segurança que rejeita skills com padrões de injeção de prompt, comandos perigosos e caracteres bidi invisíveis — `scripts/_lib.py` · `scan_for_threats`
✓ Stop-hook que analisa o último turno do transcript e decide deterministicamente se vale propor uma skill, com canal de correção em duas vias (frase do usuário + reconhecimento do assistente corroborado por dúvida) — `scripts/auto_propose.py` · `CORRECTION_PATTERNS`
✓ Injeção de contexto no SessionStart que injeta USER.md e regras aprendidas com orçamento de caracteres — `scripts/memory_inject.py` · `build_rules_block`
✓ Finalização da verificação que move a skill entre estados conforme o veredito JSON de um subagente verificador — `scripts/finalize_verification.py` · `PASS_VERDICTS`
✓ Export/import portátil em .tar.gz de skills e estado de confiança, com exclusões de privacidade e merge de USER.md — `scripts/archive.py` · `collect_skills_for_export`
✓ Proposta de skill com validação de frontmatter, teto de tamanho, hint mínimo e recusa de sobrescrever skill ativa — `scripts/skill_propose.py` · `REQUIRED_FRONTMATTER_FIELDS`

### anthropics/anthropic-cli — garimpar

- Código: 629 arquivos, 89 KB; linguagens: go 271 arq., sh 8 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com LICENSE-MIT adicional))
- Serve ao zylos: O padrão de segurança do viewer de sessões (código de boot de uso único, CSP com nonce, Host/Origin/Sec-Fetch-Site, token em sessionStorage) serve de referência direta para o item 32.12 (acesso remoto) e para o F18.6 (cabeçalhos de segurança do cockpit servido pelo gateway). O ciclo de testes com verificação de convergência (re-plan no-op após apply) é um critério de aceite reaproveitável para o F34.18/F37.1 (laço de melhoria e PRs próprios). A camada declarativa com lockfile e drift é a única ideia não coberta, mas é Go e específica da API da Anthropic — valeria só como inspiração para 'estado declarativo dos bots' no F31.
- Já no plano: Aprovação de ferramenta (F15, 27.22), cockpit/sessão web (F18.5, F18.6, F23), CSP com nonce (18.6), sandbox remota (34.23 usa níveis locais, não K8s), rastro/timeline (14.6, 23.9), PRs próprios com convergência (37.1), skills por CLI --help (34.8). Não coberto: camada declarativa plan/apply/lockfile/drift e dispatcher de warm pool de sandboxes

✓ Servidor web local do viewer de sessões com proteção contra DNS-rebinding (validação de Host), CSP com nonce por resposta, códigos de boot de uso único com TTL de 2 minutos e checagem de Sec-Fetch-Site para bloquear replay de credencial — `internal/sessions/web/server.go` · `hostAndOriginOK`
✓ Fluxo de confirmação de uso de ferramenta via web com mensagens tipadas user.tool_confirmation (allow\|deny) que viram chamadas Session.Confirm — equivalente direto do laço de aprovação do zylos — `internal/sessions/web/server.go` · `serveSend`
✓ Camada declarativa estilo Terraform sobre a API da Anthropic: planner com lockfile, ordenação topológica de dependências entre recursos, detecção de drift recusada até --force e ciclo de referência descrito como caminho a→b→a — `internal/declarative/core/graph.go` · `TopoOrder`
✓ Framework de testes de aceitação que exige convergência: após cada apply, um novo plan tem de ser no-op e um novo apply não pode escrever nada, com teardown que confere que todo recurso criado foi destruído ou arquivado — `internal/declarative/acctest/run.go` · `Run`
✓ Runner de conformidade agnóstico de ferramenta (interface Adapter/Session) que compara planos esperados contra reais e faz edições fora-de-banda no servidor para testar detecção de drift — `internal/declarative/conformance/run.go` · `Session`
✓ Dispatcher Kubernetes que dá a cada sessão CMA um pod de sandbox, entrega token por sessão via HTTPS, acka o item de trabalho só depois do pod coletar e dimensiona handoffs concorrentes pelo warm pool — `sandboxes/dispatcher/cmd/cma-dispatcher/main.go` · `serve`
✓ CLI gerada por API resource cobrindo mensagens, batches, skills, organization, RBAC, analytics e limites de gasto, com autocompletar de shell para bash/zsh/fish/pwsh — `pkg/cmd/cmd.go` · `Command`
✗ TUI de sessões com transcript, ferramentas e sanitização de eventos, além de timeline com fold de eventos — `internal/sessions/tui/timeline.go` · `timeline`

### anthropics/claude-agent-sdk-demos — garimpar

- Código: 269 arquivos, 44 KB; linguagens: ts 86 arq., tsx 38 arq., js 13 arq., py 12 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório (apenas excel-demo e skills têm LICENSE; uso do código restrito))
- Serve ao zylos: O padrão de canUseTool bloqueante com pendências por id e limpeza em desconexão serve de referência para o F15/F37.3 (aprovação no laço e ganchos). O tracker de subagentes com registro JSONL por sessão e os ganchos PreToolUse/PostToolUse ilustram o 37.13 e o 34.2 (rastro como evidência). A renderização de componentes dinâmicos sanitizados é referência para cartões ricos no cockpit (F23), mas tudo é TypeScript/Python, não Rust.
- Já no plano: F15 (15.4-15.8), 37.3, 37.13, 34.2, F23

✓ Servidor WebSocket que bloqueia a execução do agente em canUseTool até o navegador responder uma pergunta, com promessas pendentes por id e rejeição ao desconectar — `ask-user-question-previews/server.ts` · `runQuery`
✓ Renderização sanitizada (DOMPurify) de previews HTML gerados pelo modelo dentro de opções de pergunta ao usuário — `ask-user-question-previews/client/App.tsx` · `QuestionView`
✓ Sistema de listeners/actions com templates carregados de arquivos e hot-reload via watcher, sobre IMAP IDLE e SQLite — `email-agent/server/server.ts` · `ListenersManager`
✓ Cliente Python que define subagentes especializados (researcher, data-analyst, report-writer) via AgentDefinition e hooks PreToolUse/PostToolUse com tracker — `research-agent/research_agent/agent.py` · `AgentDefinition`
✓ Componentes React registrados dinamicamente e renderizados como abas do chat a partir de um registry — `email-agent/client/components/custom/ComponentRegistry.ts` · `ComponentRegistry`
✓ Stream de mensagens do SDK (assistant, tool_use, user, result) repassado ao cliente por WebSocket com estados de status — `email-agent/client/App.tsx` · `useWebSocket`
✓ Tracker de subagentes que grava chamadas de ferramenta em JSONL por sessão — `research-agent/research_agent/utils/subagent_tracker.py` · `SubagentTracker`

### anthropics/claude-plugins-public — garimpar

- Código: 941 arquivos, 145 KB; linguagens: py 147 arq., ts 68 arq., mjs 21 arq., js 20 arq., sh 18 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O contrato de canal MCP ('claude/channel' com meta de mensagem) e o padrão de aprovação por código de letras no chat servem de referência para o F15.8 (aprovação fora do cockpit via Telegram) e para o design dos zylos-channels. As travas de exfiltração (assertSendable, allowlist de saída) e o relay de provedor único do scanner informam F14.3 (egress) e F26. O resto (skills em Markdown, catálogo de plugins) é material de Inspiração para 37.2/37.12, não código a portar.
- Já no plano: 15.8, 15.3, F14.3, F26.1, 37.2, 37.12, 27A (MCP) cobrem a maior parte; o mecanismo de confirmação por código de 5 letras no chat e o contrato de canal via notificação MCP não aparecem textualmente no índice

✓ Servidor MCP do Telegram com controle de acesso: emparelhamento por código de 6 hex com expiração de 1h, allowlist por DM, política por grupo com exigência de menção, e trava de saída assertAllowedChat — `external_plugins/telegram/server.ts` · `gate`
✓ Confirmação de permissão por chat usa código de 5 letras (a-z sem 'l') em regex estrita, que rejeita sim/nho conversacional — mecanismo antifalsificação para aprovar execução pelo celular — `external_plugins/discord/server.ts` · `PERMISSION_REPLY_RE`
✓ Servidor iMessage lê o chat.db SQLite local (readonly) com polling por ROWID e decodifica attributedBody typedstream para extrair texto de mensagens — `external_plugins/imessage/server.ts` · `parseAttributedBody`
✓ Canal fakechat: MCP com capability experimental 'claude/channel' e entrega de mensagens via notificação notifications/claude/channel com meta (chat_id, message_id, file_path) — contrato de canal para testes sem serviço externo — `external_plugins/fakechat/server.ts` · `deliver`
✓ CLI do plugin de segurança roda Claude Code dentro de sandbox com relay de um único provedor (anthropic/bedrock/vertex/foundry), rejeitando variáveis de ambiente conflitantes antes de subir — `plugins/claude-security/scripts/cli.py` · `route`
✓ Estado de acesso dos canais é gravado atomicamente (tmp + rename, modo 0600) e corrompido é renomeado para .corrupt-* e reiniciado do zero — `external_plugins/telegram/server.ts` · `saveAccess`
✓ Canais protegem contra exfiltração: assertSendable recusa enviar arquivos do próprio estado do canal (access.json, .env) fora do inbox — `external_plugins/discord/server.ts` · `assertSendable`
✓ Anti-orfão no Telegram: grava PID do poller, verifica via ps que o holder é realmente server.ts antes de matar (evita reciclagem de PID), para o conflito 409 do getUpdates — `external_plugins/telegram/server.ts` · `PID_FILE`

### apurvbazari/claude-plugins — garimpar

- Código: 539 arquivos, 29 KB; linguagens: sh 38 arq., py 36 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os gates de CI (pin de actions por SHA, verificação de que uma revisão do agente realmente rodou, validação de referências em docs) são ideias pequenas e diretas para o F13/F37 do zylos. O resto é ecossistema de plugins do Claude Code, sem mecanismo aproveitável no gateway, daemon ou cockpit.
- Já no plano: 13.5, 13.9, 37.1 (parcialmente); gates de integridade de plugins/skills/MCP em 32.9 e 35.4

✓ CLI de detecção de manutenção com modos detect/mentioned/lesson que compara estado do repositório contra uma ref base e escreve relatório atômico — `onboard/scripts/maintain-lib/__main__.py` · `detect_mode`
✓ Auditor de documentação com modo gate que coleta obrigações abertas e retorna código 1 se houver pendências — `.claude/skills/release-docs/scripts/docs-lib/__main__.py` · `run`
✓ Verificação de CI que falha o job se a action do Claude saiu verde sem ter rodado de fato (conclusão vazia) — `.github/scripts/assert-claude-run-complete.sh` · `CLAUDE_CONCLUSION`
✓ Script de hardening de supply chain que exige cada action externa pinada em SHA de 40 hex com comentário de versão — `.github/scripts/check-action-pinning.sh` · `check-action-pinning`
✓ Gate que valida numeração de fases/steps em Markdown por forma de declaração (heading, negrito, item de lista) — `.github/scripts/check-phase-numbering.sh` · `is_allowed_step_token`
✓ Verificador que valida referências .md/.json citadas em prose resolvendo caminho relativo ou da raiz, com isenção de colisão de basename — `.github/scripts/check-ref-paths.sh` · `is_collision_exempt`
✓ Gate que garante que o plugin onboard delega a notificação ao /notify:setup e nunca emite hooks por repositório — `.github/scripts/check-notify-delegation.sh` · `check-notify-delegation`

### armoriq/armorclaude — garimpar

- Código: 185 arquivos, 115 KB; linguagens: mjs 65 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões de invalidação de token de intenção por mudança de chave/política/compilador, o WAL de auditoria com flush durável e o daemon com locks por sessão podem inspirar os itens 14.x, 15.x e 20.x do plano. A guarda de shell e a avaliação de política também são referências para o egress (14.3) e as políticas declarativas (32.8). Não copiar código: é JavaScript/Node, não Rust.
- Já no plano: F14 (14.1-14.9), F15 (15.1-15.9), F20 (20.1-20.7) e 32.8 já cobrem governança, aprovação e daemon; o que não está coberto é o detalhe de invalidação de token por drift de política/chave e o envio de auditoria em WAL com reentrega (34.4 tem portão diferencial parecido).

✓ Motor central de hooks (PreToolUse/PostToolUse etc.) que avalia política, tokens de intenção e decide permitir/bloquear chamadas de ferramenta — `scripts/lib/engine.mjs` · `handlePreToolUse`
✓ Compilação e avaliação de política com IR normalizado e decisão por regra correspondente — `scripts/lib/engine.mjs` · `evaluatePolicy`
✓ WAL de auditoria com envio em lote ao backend e offsets avançados (flush por intervalo/limite) — `scripts/daemon.mjs` · `shipLogin`
✓ Daemon de socket Unix com PID claim, locks por sessão e encerramento por ociosidade — `scripts/daemon.mjs` · `withSessionLock`
✓ Roteador de hooks que despacha ao daemon via socket e faz fallback in-process se inalcançável — `scripts/hook-router.mjs` · `dispatchInDaemon`
✓ Verificação remota de passo de intenção (IAP verify-step) que nega chamada localmente permitida — `scripts/lib/engine.mjs` · `formatRemoteVerifyDeny`
✓ Guarda de shell que protege caminhos sensíveis contra escrita/edição por comandos — `scripts/lib/engine.mjs` · `invokesPolicyAdmin`
✓ Compilação de política para entrada OPA quando o motor de enforcement é externo — `scripts/lib/engine.mjs` · `compileToOpaInput`

### andyuninvited/tinman_for_claudecode — descartar

- Código: 22 arquivos, 31 KB; linguagens: py 7 arq., sh 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: Nada de código aproveitável: é Python, GPL e envolve o CLI do Claude Code, enquanto o zylos é Rust com provedores próprios. A ideia de check-in proativo periódico já está coberta pelos itens do plano e a instalação como serviço (launchd/cron/systemd/Windows) é exatamente o que a fase F20 faz, incluindo Windows que aqui não existe.
- Já no plano: F20 (20.3 systemd e launchd, 20.4 rotação de log), F32.7 e 35.5 (check-ins proativos/agenda), 37.14 (trabalho em segundo plano)

✓ CLI que roda um heartbeat único ou em laço contínuo, com subcomandos run/install/uninstall/status/logs/init — `tinman/__main__.py` · `cmd_run`
✓ Injeção de prefixo de segurança no prompt conforme configuração (notify-only, sem comandos, pedir confirmação) — `tinman/heartbeat.py` · `DEFAULT_HEARTBEAT_MD`
✓ Notificação do resultado para um endpoint HTTP externo (C3Poh) via POST JSON — `tinman/heartbeat.py` · `_send_c3poh`
✓ Configuração com três presets de segurança (sane, paranoid, chaos) que controlam ações autônomas, limite de ações por batida e comandos permitidos — `tinman/config.py` · `PRESET_SANE`
✗ Motor do heartbeat que lê um checklist HEARTBEAT.md, invoca o CLI `claude --print` com timeout de 120 s e classifica o resultado como ok/alert/error/skipped_empty — `tinman/heartbeat.py` · `HeartbeatRunner.run_loop`
✗ Log estruturado em JSON lines com rotação por número máximo de linhas — `tinman/logger.py` · `HeartbeatLogger.tail`
✗ Instalação como job de sistema via launchd no macOS e crontab no Linux, sem suporte a Windows — `tinman/scheduler.py` · `Scheduler.install_linux`

### aneja5/forge-skills — descartar

- Código: 190 arquivos, 11 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de inspiração: a ideia de hash de conteúdo + rastro de dependência entre artefatos gerados (forge-check) ecoa os recibos de execução (35.1) e a curadoria de skills (37.12/32.6), mas em bash e sem lógica reaproveitável. As skills em si são prompts genéricos que o zylos já planeja gerar próprios.
- Já no plano: 37.12, 37.13, 32.6, 35.1 (skills e artefatos versionados/verificados); conceito de skills de método também em 34.9

✓ Instalador que baixa arquivos SKILL.md do GitHub e valida se o download veio vazio ou sem frontmatter YAML — `install.sh` · `verify_install`
✓ Script de integridade que recalcula sha256 do corpo de artefatos .forge/ e marca MODIFIED ou STALE por dependência desatualizada — `bin/forge-check.sh` · `body_hash`
✓ Hook de início de sessão que injeta a meta-skill using-forge-skills como mensagem JSON com fallback jq/python3 — `hooks/session-start.sh` · `json_encode`
✓ Pipeline de skills em Markdown puramente documental (grill → spec → architect → plan → build → review → ship), sem implementação de orquestração — `hooks/session-start.sh` · `ENCODED`
✓ Catálogo de ~42 skills como arquivos .md (por ex. tdd, spec-driven-development, parallel-execution-strategy), não há engine que as execute — `install.sh` · `SKILL`
✓ Código total do repositório: apenas 3 arquivos shell (~11 KB); todo o resto é Markdown — `README.md` · `forge-skills`
✗ Empacotamento como plugin do Claude Code via manifestos JSON de marketplace — `.claude-plugin/plugin.json` · `plugin.json`

### anil-matcha/ai-voice-agent — descartar

- Código: 6 arquivos, 11 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente de voz monolítico: captura microfone via Deepgram LiveTranscription e envia transcrições ao OpenAI — `app.py` · `on_message`
✓ Memória de conversa é apenas uma lista em memória, sem persistência — `app.py` · `conversation_memory`
✓ TTS via HTTP direto à API Deepgram, sintetizando por frase — `app.py` · `synthesize_audio`
✓ Reprodução do áudio com pygame, mutando o microfone durante a fala para evitar eco — `app.py` · `play_audio`
✓ Divisão da resposta em frases antes de sintetizar — `app.py` · `segment_text_by_sentence`
✓ Prompt fixo de recepcionista de restaurante embutido como string — `app.py` · `prompt`
✓ Chamada de chat com modelo fixo gpt-3.5-turbo, sem gateway, ferramentas ou governança — `app.py` · `chat_completion`

### anil-matcha/open-ai-design-agent — descartar

- Código: 45 arquivos, 160 KB; linguagens: js 9 arq., py 5 arq., mjs 3 arq., jsx 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Backend é apenas um proxy FastAPI que expõe o router do agente criativo e um health check — `server/app/main.py` · `creative_agent_router`
✓ Canvas de design usa react-konva com transformação de imagens, vídeos e áudio, nada de lógica de agente — `packages/design-agent/src/CanvasArea.jsx` · `CanvasArea`
✓ Frontend consome SSE/eventos e aplica operações de canvas (move/arrange) recebidas do servidor — `packages/design-agent/src/CreativeCanvas.jsx` · `processEvent`
✓ Visualizador de plano renderiza DAG de nós de plano por camadas topológicas, só apresentação — `packages/design-agent/src/components/PlanVisualizer.jsx` · `PlanVisualizer`
✓ Modo embed envia cabeçalho x-agent-embed-code em vez de Bearer e guarda session_id no localStorage — `packages/design-agent/src/CreativeCanvas.jsx` · `getHeaders`
✓ Sessões e skills são buscadas por HTTP e aplicadas só ao estado de UI — `packages/design-agent/src/CreativeCanvas.jsx` · `fetchSkills`
✓ Projeto é Next.js + FastAPI em JS/Python, sem Rust e sem gateway/executores/sandbox — `client/next.config.mjs` · `nextConfig`

### animaapp/mcp-server-guide — descartar

- Código: 34 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Único código executável do repositório é um script bash que gera espelhos de SKILL.md reescrevendo links relativos em absolutos — `scripts/build-mirror.sh` · `build-mirror.sh`
✗ O repositório empacota skills como plugin do Claude Code via manifestos de marketplace/plugin — `.claude-plugin/plugin.json` · `plugin.json`
✗ Contém configuração de MCP apenas como arquivos de configuração declarativos (.mcp.json, .cursor/mcp.json), não implementação de servidor — `.mcp.json` · `mcp.json`
✗ CI verifica apenas se o espelho de SKILL.md está desatualizado (build-mirror falha se stale) — `.github/workflows/check-mirror.yml` · `check-mirror.yml`
✗ Skills são documentação em Markdown com referências de fluxo de trabalho e ferramentas MCP, sem lógica — `skills/anima/SKILL.md` · `SKILL.md`
✗ Cada skill inclui apenas um manifesto YAML declarativo de agentes OpenAI, sem código — `skills/anima/agents/openai.yaml` · `openai.yaml`
✗ Nenhum arquivo Rust/TypeScript/Python; 2 KB de código total em sh — `server.json` · `server.json`

### animeshpatni94/parrot — descartar

- Código: 36 arquivos, 17 KB; linguagens: js 3 arq., py 2 arq., ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Skill anti-repetição aplicado como system prompt em três braços de avaliação contra o CLI do Claude Code, sem motor de agentes próprio — `evals/llm_run.py` · `run_claude`
✓ Mede apenas compressão de tokens e taxa de repetição dos snapshots, com tokenizer aproximado (tiktoken) — `evals/measure.py` · `repetition_ratio`
✓ Hook SessionStart que lê o SKILL.md e imprime o conteúdo para o Claude Code injetar no prompt de sistema — `hooks/parrot-activate.js` · `findSkillMd`
✓ Resolução de caminho do SKILL.md para instalação como plugin ou standalone, só para achar o arquivo de regras — `hooks/parrot-config.js` · `findSkillMd`
✓ Hook que detecta comandos '/parrot lite\|full\|off' digitados pelo usuário e emite uma mensagem de sistema — `hooks/parrot-mode-tracker.js` · `COMMANDS`
✓ Instalador que copia hooks e SKILL.md e registra eventos SessionStart/UserPromptSubmit no settings.json do Claude Code — `hooks/install.sh` · `addHook`
✓ Mesma instalação via PowerShell para Windows, baixando arquivos do repositório se não houver cópia local — `hooks/install.ps1` · `addHook`

### anipotts/claude-code-tips — descartar

- Código: 535 arquivos, 8 KB; linguagens: ts 69 arq., mjs 36 arq., py 28 arq., sh 12 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código: é um site editorial de dicas com componentes Astro de UI. Os itens sobre skills e hooks já são cobertos pelo plano sem precisar deste material.
- Já no plano: 37.12 (skills), 37.3 (ganchos do laço do agente)

✓ Exporta um mapa de variantes do componente acordeão, apenas boilerplate de biblioteca de UI — `src/components/starwind/accordion/index.ts` · `AccordionVariants`
✓ Exporta o conjunto de variantes do componente button para o site — `src/components/starwind/button/index.ts` · `ButtonVariants`
✓ Monta CardVariants com card, cardAction, cardContent etc., só marcação de UI — `src/components/starwind/card/index.ts` · `CardVariants`
✓ Exporta DialogVariants com backdrop, content, footer, title, apenas UI de diálogo — `src/components/starwind/dialog/index.ts` · `DialogVariants`
✓ Componente dropdown com ~18 subpartes (checkbox item, radio group, separator), tudo UI — `src/components/starwind/dropdown/index.ts` · `DropdownVariants`
✓ Componente item com partes Root/Actions/Content/Description, padrão idêntico de reexport — `src/components/starwind/item/index.ts` · `ItemVariants`
✗ A maior parte do repositório são documentos Markdown (content/guides, content/handbook, examples) e assets de mídia, não lógica executável — `content/guides/claude-code/getting-started.md` · `getting-started`

### annondeveloper/ui-kit — descartar

- Código: 1304 arquivos, 74 KB; linguagens: tsx 830 arq., ts 125 arq., js 8 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um kit de componentes React/TSX para aplicações web, enquanto o cockpit do zylos é Leptos/WASM Rust e o plano não tem lacuna de UI React; o MCP dele serve apenas documentação de UI, não agentes.
- Já no plano: não

✓ Biblioteca de componentes React com motor de animação física própria (spring, decay, gravity) — `src/index.ts` · `solveSpring`
✓ Servidor MCP que expõe ferramentas list_components, get_component, search_components e generate_snippet para gerar código TSX de UI — `src/mcp/server.ts` · `createServer`
✓ Subpath de IA que busca componentes num banco embutido e gera composições de código multi-framework a partir de templates — `src/ai/index.ts` · `generateFromTemplate`
✓ CLI em Node com comandos init/add/create/theme/figma-export/mcp para copiar fontes de componentes e configurar MCP no Claude/Cursor — `src/cli/index.ts` · `parseFlags`
✓ Camada 'lite' de variantes leves dos componentes que auto-injetam CSS via useStyles — `src/lite/index.ts` · `LiteButtonProps`
✓ Componentes de domínio para dashboards (gráficos, log viewer, topology, pipeline DAG) — `src/domain/index.ts` · `TopologyGraph`
✓ Diretório demo com ~200 páginas de showcase em Vite/React, sem código de agente — `demo/src/pages/McpPage.tsx` · `McpPage`

### anotb/management-consulting-plugin — descartar

- Código: 55 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem; todos os 55 arquivos são JSON de metadados, Markdown de skills, CI YAML e ativos — `README.md` · `management-consulting`
✓ Estrutura típica de plugin de skills para assistentes: manifesto do plugin e catálogo de marketplace, não implementação — `.claude-plugin/plugin.json` · `plugin`
✓ Cada 'skill' é apenas um SKILL.md com referências em Markdown (ex.: metodologia de due diligence), sem lógica — `skills/due-diligence/SKILL.md` · `due-diligence`
✓ CI apenas empaciona/publica o plugin, não testa nenhum código — `.github/workflows/ci.yml` · `ci`
✗ Conteúdo de entrega para cliente é documentação de modelos de slides e relatórios, não gerador de pptx — `skills/client-deliverables/references/pptx-generation.md` · `pptx-generation`
✗ Único arquivo não-documental é um JSON de avaliação sem executor anexado — `tests/evals.json` · `evals`
✗ Skill de modelagem financeira é texto de convenções e frameworks, sem planilha ou código — `skills/financial-modeling/references/valuation-and-risk.md` · `valuation-and-risk`

### anthropics/claude-agent-sdk — descartar

- Código: 37 arquivos, 18 KB; linguagens: sh 2 arq., py 1 arq.; licença detectada: LICENSE.md: © Anthropic PBC. All rights reserved. Use is subject to Anthropic's [Commercial Terms of Service](https://www.anthropic. (modelo: Proprietária (© Anthropic PBC, Commercial Terms of Service) — cópia de código não permitida; só inspiration de design.)
- Serve ao zylos: Pouca coisa: o padrão de wrapper restritivo do `gh` (allowlist de subcomandos/flags) e a ideia de checador de CI que valida permissões de jobs que chamam agentes poderiam inspirar itens de segurança do zylos (F26, 37.1), mas nada é código Rust reutilizável. Os session stores de exemplo não passam de referência para o 18.x/22.x.
- Já no plano: 37.1 e 37.2 (o zylos cuida dos próprios PRs e instruções de projeto) já cobrem o papel de automação do repo; 26.x cobre revisão de segurança/CI; 18.x/22.x cobrem persistência de sessões. Nada do SDK em si é coberto porque o SDK não está neste repo como código.

✓ Script bash que edita rótulos de issue do GitHub, lendo o número do issue do payload do evento e filtrando rótulos válidos com `gh label list` — `scripts/edit-issue-labels.sh` · `ADD_LABELS`
✓ Wrapper do CLI `gh` que só permite subcomandos específicos (issue view/list, search issues, label list) e flags permitidas, com escopo forçado ao repositório atual via GH_REPO — `scripts/gh.sh` · `ALLOWED_FLAGS`
✓ Script Python de CI que valida workflows do GitHub Actions que chamam o Claude Code, exigindo runner com firewall de egress e `--permission-mode auto` em modelo compatível — `.github/scripts/check_workflow_hardening.py` · `permission_mode_problem`
✓ Verifica política de firewall de egress em YAML exigindo `mode: enforce` e lista `allow` de hosts — `.github/scripts/check_workflow_hardening.py` · `check_policy`
✓ Exemplo TypeScript de session store persistente em PostgreSQL com testes de conformidade — `examples/session-stores/postgres/src/PostgresSessionStore.ts` · `PostgresSessionStore`
✓ Exemplo TypeScript de session store em Redis com teste de conformidade ao vivo — `examples/session-stores/redis/src/RedisSessionStore.ts` · `RedisSessionStore`
✓ Exemplo TypeScript de session store em S3 com teste de conformidade compartilhada — `examples/session-stores/s3/src/S3SessionStore.ts` · `S3SessionStore`
✗ Conjunto é quase todo infra de CI/workflows e exemplos; não há biblioteca de agentes, loop de execução, gateway nem orquestração implementados no código presente — `README.md` · `README`

### anthropics/claude-code — descartar

- Código: 3442 arquivos, 4 KB; linguagens: ts 2839 arq., tsx 25 arq., sh 4 arq., py 1 arq., ps1 1 arq.; licença detectada: LICENSE.md: © Anthropic PBC. All rights reserved. Use is subject to Anthropic's [Commercial Terms of Service](https://www.anthropic. (modelo: Proprietária — © Anthropic PBC, Commercial Terms of Service)
- Serve ao zylos: nada
- Já no plano: F37.2 (instruções de projeto AGENTS.md), F37.3 (ganchos do laço do agente), F14 (governança), 16.8 (auditoria), 32.9/35.4 (integridade de plugins)

✓ Pacote de hooks organizado como barril de módulos (files, frames, modes, names, telemetry) para injeção de AGENTS.md — `mods/agents-md/hooks/index.ts` · `register`
✓ Mod de diff com submódulos de git, classify, ask, views e todos, voltado a exibir diffs no Claude Code — `mods/diff/hooks/index.ts` · `todos`
✓ Hooks de segurança padrão com recusas de identidade, política e reload de prompt — `mods/sec-default/hooks/index.ts` · `policy`
✓ Telemetria estruturada por eventos com envio em lote e gate de analytics — `mods/telemetry/hooks/index.ts` · `sender`
✓ Submódulo de telemetria do agents-md com carregamento de contagens e eventos de modo — `mods/agents-md/hooks/telemetry/index.ts` · `quietly`
✓ Módulo de acesso do diff expõe vereditos de leitura por arquivo — `mods/diff/hooks/access/index.ts` · `read-verdict`
✗ Licença proprietária: uso sujeito aos Commercial Terms of Service da Anthropic — `LICENSE.md` · `LICENSE.md`

### anthropics/courses — descartar

- Código: 223 arquivos, 36 KB; linguagens: py 9 arq.; licença detectada: LICENSE: Attribution-NonCommercial 4.0 International  (modelo: Attribution-NonCommercial 4.0 International (CC BY-NC 4.0) — uso não comercial, incompatível com produto)
- Serve ao zylos: nada — é material de ensino sobre a API do provedor, não código componente. No máximo inspiração pedagógica para evals (o F22.6 já cobre conjunto de avaliação).
- Já no plano: não

✓ Notebooks são tutoriais interativos de prompting com dicas e soluções em strings, não biblioteca executável — `prompt_engineering_interactive_tutorial/Anthropic 1P/hints.py` · `exercise_1_1_hint`
✓ Código Python existente são pequenos geradores de prompt para exercícios de avaliação com promptfoo — `prompt_evaluations/05_prompt_foo_code_graded_animals/prompts.py` · `chain_of_thought_prompt`
✓ Transformador de saída trivial para extrair resposta entre tags — `prompt_evaluations/05_prompt_foo_code_graded_animals/transform.py` · `get_transform`
✓ Avaliador customizado chama a API do Claude para julgar resumos (julgamento por modelo) — `prompt_evaluations/09_custom_model_graded_prompt_foo/custom_llm_eval.py` · `llm_eval`
✓ Avaliador determinístico por contagem de palavra via regex para promptfoo — `prompt_evaluations/07_prompt_foo_custom_graders/count.py` · `get_assert`
✓ Maioria do repositório são notebooks .ipynb e imagens, sem pacote Rust/Python instalável — `README.md` · `README`
✓ Definições de ferramentas de exemplo apenas como texto em JSONSchema dentro de prompt de tutorial — `prompt_engineering_interactive_tutorial/AmazonBedrock/utils/hints.py` · `exercise_10_2_1_solution`

### anthropics/knowledge-work-plugins — descartar

- Código: 1283 arquivos, 97 KB; linguagens: py 26 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Conversor de arquivos de instrumentos de laboratório para o formato Allotrope (ASM) com detecção automática de fornecedor por padrões de colunas e palavras-chave — `bio-research/skills/instrument-data-to-allotrope/scripts/convert_to_asm.py` · `detect_instrument_type`
✓ Adiciona metadados de procedência (hash SHA-256, versão de biblioteca, timestamp) ao JSON convertido para auditoria — `bio-research/skills/instrument-data-to-allotrope/scripts/convert_to_asm.py` · `add_provenance_metadata`
✓ Validador de saída ASM que checa técnicas válidas, unidades e campos mal aninhados, com classe de resultado de validação — `bio-research/skills/instrument-data-to-allotrope/scripts/validate_asm.py` · `ValidationResult`
✓ Achata JSON hierárquico ASM em linhas tabulares para CSV, extraindo informações do dispositivo — `bio-research/skills/instrument-data-to-allotrope/scripts/flatten_asm.py` · `flatten_asm`
✓ Gera scripts Python e notebooks Jupyter autônomos a partir de templates por fornecedor de instrumento — `bio-research/skills/instrument-data-to-allotrope/scripts/export_parser.py` · `generate_script`
✓ Pré-checagem de ambiente para pipelines nf-core: Docker, Nextflow, Java, recursos e rede, cada checagem retornando resultado estruturado — `bio-research/skills/nextflow-development/scripts/check_environment.py` · `EnvironmentReport`
✓ Detecção do pipeline nf-core apropriado pontuando arquivos e diretórios contra configurações YAML de pipelines — `bio-research/skills/nextflow-development/scripts/detect_data_type.py` · `calculate_pipeline_scores`
✓ Geração de parser autônomo embutida em template de string Python (código gerado, não mecânismo de agente) — `bio-research/skills/instrument-data-to-allotrope/scripts/export_parser.py` · `SCRIPT_TEMPLATE`

### anthropics/launch-your-agent — descartar

- Código: 18 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código (linguagens: nenhuma) e trechos centrais vazios — nenhum arquivo .rs, .py ou .ts na árvore — `README.md` · `(nenhum símbolo — não há trecho de código no resumo)`
✗ O conteúdo principal é uma skill de Claude para conduzir entrevista e gerar blueprint de agente, não uma implementação — `.claude/skills/launch-your-agent/SKILL.md` · `(nenhum símbolo — arquivo de instruções em Markdown)`
✗ Exemplo de build sheet em JSON para guiar construção de agente, documento de referência e não lógica — `.claude/skills/launch-your-agent/references/build-sheet.example.json` · `(nenhum símbolo — exemplo de dados)`
✗ Documentação de primitivas de API (cma-api.md) apenas como referência textual — `.claude/skills/launch-your-agent/references/cma-api.md` · `(nenhum símbolo — docs)`
✗ Únicos arquivos não-texto são templates CSS/HTML de página de visão geral do agente — `ui/agent-overview-example.html` · `(nenhum símbolo — HTML/CSS de apresentação)`

### aomi-labs/skills — descartar

- Código: 136 arquivos, 37 KB; linguagens: sh 5 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gerenciador de distribuição de skills em plataformas via registry YAML, com comandos de sync/diff/push de branches git-pr e health checks HTTP — `aomi-skill-manager.sh` · `cmd_status`
✓ Gerador one-off obsoleto que só encerra com mensagem apontando para os SKILL.md — `setup-aomi.py` · `SystemExit`
✓ Template bash de helpers read-only que detecta o binário aomi checando capacidades de tx export/submit/preflight antes de usar — `aomi-transact/templates/aomi-workflow.sh` · `aomi_detect`
✓ Helpers que preparam pagamento exigindo USER_ADDR e AOMI_CHAIN_ID explícitos e nunca instalam nem auto-assinam — `aomi-transact/templates/aomi-workflow.sh` · `aomi_prepare`
✓ Scaffold end-to-end de app aomi-sdk: roda aomi-build init, faz stage do Cargo.toml e roda cargo build como sinal de compilação — `aomi-build/templates/quick-scaffold.sh` · `quick-scaffold`
✓ Helper read-only que lista Commits pendentes da sessão em JSON — `cryptoskill/aomi/templates/aomi-workflow.sh` · `aomi_pending`
✓ Helper que exporta um Commit exato para revisão, com aviso de que a saída não é prova de pagamento — `plugins/aomi/skills/transact/templates/aomi-workflow.sh` · `aomi_review`

### apiiro/mcp-server — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas manifestos de plugins e configuração MCP, sem nenhum arquivo de código — `.mcp.json` · `.mcp.json`
✗ A única 'funcionalidade' é um skill em Markdown chamado secure-prompt, não um servidor MCP implementado — `skills/apiiro-mcp-secure-prompt/SKILL.md` · `SKILL.md`
✗ Registros de plugin para três editores/assistentes (Claude, Cursor, Gemini), puro empacotamento — `.claude-plugin/plugin.json` · `plugin.json`
✗ Distribuição como extensão Gemini, sem implementação de transporte ou ferramentas MCP — `gemini-extension.json` · `gemini-extension.json`
✗ Arquivo de registro de servidor para catálogos MCP, metadados e não código — `server.json` · `server.json`

### apimatic/context-matic — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém só JSON de configuração, Markdown, imagens e templates; nenhuma linguagem de programação com bytes de código — `README.md` · `context-matic`
✓ Config de servidor MCP para o Cursor, novamente só apontadores, não lógica — `.cursor-mcp.json` · `mcpServers`
✓ Skill documental em Markdown com evals, sem código que a execute — `skills/integrate-context-matic/SKILL.md` · `integrate-context-matic`
✓ Evals declarados em JSON, sem runner ou implementação no repositório — `skills/integrate-context-matic/evals/evals.json` · `evals`
✓ Skill de onboarding igualmente só documental — `skills/onboard-context-matic/SKILL.md` · `onboard-context-matic`
✗ Plugin empacotado para marketplace do Claude Code, sem implementação — `.claude-plugin/plugin.json` · `plugin.json`

### apollographql/skills — descartar

- Código: 198 arquivos, 65 KB; linguagens: sh 17 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código reaproveitável: os mecanismos genéricos (bootstrap com pin/cache, lock de instalação, redação de segredo na saída, not_run como resultado explícito) são padrões simples que o plano já cobre com mais profundidade. As skills em si são documentação de produtos Apollo, sem relação com o zylos.
- Já no plano: 37.12 (skills completas), 34.9 (pacote de método como skills), 30.8 (programa que funcionou vira skill), 13.5 (detector de simulação/not_run)

✓ Script de bootstrap genérico que baixa binário de releases do GitHub com canais release/edge, suporte a GH_TOKEN e verificação de versão com pin — `skills/graphos-factory/graphos-factory-core/scripts/bootstrap.sh` · `resolve_tag`
✓ Cache por produto em ~/.cache/graphos-factory-core/<owner>-<repo>, lendo pin e repositório de crate/Cargo.toml ou release.env — `skills/graphos-factory/graphos-factory-core/scripts/cache.sh` · `GRAPHOS_FACTORY_CORE_CACHE_DIR`
✓ Hook de SessionStart que instala binário com lock por mkdir (timeout de 60 s, lock órfão expira em 4 min) e injeta PATH/variáveis via $CLAUDE_ENV_FILE — `skills/graphos-factory/scripts/session-start.sh` · `CLAUDE_ENV_FILE`
✓ Camada de verificação que envia esquema ao GraphOS com redação da APOLLO_KEY em toda a saída e classe de saída not_run (exit 3) como resultado de primeira classe — `skills/graphos-factory/scripts/supergraph-check.sh` · `say`
✓ Suíte e2e com WireMock + Apollo Router reais: stubs classificados por metadata x-cases/x-shared, montagem flat com contabilidade de stub-hit e reset de journal entre casos — `skills/graphos-factory/graphos-factory-core/scripts/e2e.sh` · `case_for_name`
✓ Camada de composição via rover supergraph compose que trata exit 127 como skipped e exit 3 (ELv2 não aceito) como not_run, nunca como pass — `skills/graphos-factory/graphos-factory-core/scripts/compose.sh` · `elv2_require`
✓ Env para shells sem hook de plugin: coloca binários no PATH e exporta GRAPHOS_FACTORY_CORE_SCRIPTS/GRAPHOS_FACTORY_TARGET_SCRIPTS — `skills/graphos-factory/scripts/env.sh` · `GRAPHOS_FACTORY_CORE_SCRIPTS`
✗ A maior parte do repositório são skills em Markdown (SKILL.md e references/*.md) para produtos Apollo (Router, Federation, Apollo Client, Rover), sem código Rust ou de orquestração — `skills/apollo-router/SKILL.md` · `SKILL.md`

### apolloio/apollo-mcp-plugin — descartar

- Código: 22 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Workflow de CI apenas para publicar o pacote de plugin, sem código de produto — `.github/workflows/publish-mcp.yml` · `publish-mcp`
✗ Árvore de 22 arquivos sem nenhum byte de código executável (nenhuma linguagem registrada) e trechos centrais vazios ('nenhum arquivo de código encontrado') — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP declarativa em JSON, apontando para o servidor Apollo remoto, não implementando nada — `mcp_config.json` · `mcp_config`
✗ Skill em Markdown puramente documental de estratégia de GTM, sem lógica — `skills/gtm-strategist/SKILL.md` · `SKILL.md`
✗ Referência doutrinária em Markdown, conteúdo de texto para prompts, sem código — `skills/gtm-strategist/references/strategist-doctrine.md` · `strategist-doctrine`
✗ Manifesto de servidor MCP para registro (formato server.json), apenas metadados — `server.json` · `server.json`

### aporthq/aport-agent-guardrails — descartar

- Código: 458 arquivos, 7 KB; linguagens: sh 55 arq., py 43 arq., ts 24 arq., js 14 arq., mjs 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o zylos já tem governança própria no laço do agente (F14), egress, livro de evidências e passaporte de aprovação (F15) em Rust; o aport depende de API externa e hooks bash/TS. No máximo serve de referência de nomes de políticas (policy packs por ferramenta), que o item 14.2 já cobre.
- Já no plano: 14.1, 14.2, 14.3, 14.7 (F14) e 15.x (F15) já cobrem governança, perfil de ferramenta, egress e aprovação

✓ O servidor local é apenas um proxy HTTP que repassa requisições para a API externa api.aport.io, onde roda o motor de avaliação — `src/server/index.js` · `server.listen`
✓ O pacote core só reexporta um Evaluator e tipos de decisão; o corpo da avaliação não está neste repositório — `packages/core/src/index.ts` · `Evaluator`
✓ Integração com Claude Code é via script bash de hook que aponta para caminho em ~/.claude, sem lógica própria — `packages/claude-code/src/index.ts` · `getHookPath`
✓ CLI TypeScript é placeholder que só imprime o nome do framework; o despacho real é o binário bash bin/agent-guardrails — `packages/core/src/cli.ts` · `runCli`
✓ Middleware de CrewAI expõe apenas wrappers antes de chamada de ferramenta — `packages/crewai/src/index.ts` · `beforeToolCall`
✓ Passaporte/agente e configuração ficam em JSON/YAML locais (.aport/policy.yaml), validados por funções de carga — `packages/core/src/core/passport.ts` · `loadPassport`
✓ Extensão OpenClaw decide permitir/bloquear via módulo JS local com evaluator local opcional — `extensions/openclaw-aport/decision.js` · `decision`

### aptos-labs/aptos-agent-skills — descartar

- Código: 55 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é conteúdo de conhecimento para agentes Claude sobre a blockchain Aptos (Move, SDK TS), sem código, protocolo ou mecanismo que o zylos possa assimilar.
- Já no plano: não

✗ Árvore de 55 arquivos sem nenhum arquivo de código (bytes de código: nenhuma); todo o conteúdo é SKILL.md e notas em Markdown — `n/a (nenhum arquivo de código na árvore)` · `n/a`
✗ Formato de plugin do Claude Code: manifesto de marketplace, não mecanismo executável — `.claude-plugin/marketplace.json` · `n/a`
✗ Skill de auditoria de segurança de contratos Move, apenas texto de instruções — `skills/move/security-audit/SKILL.md` · `n/a`
✗ CI apenas valida formatação dos Markdowns (validate-skills.yml), não compila nem testa código — `.github/workflows/validate-skills.yml` · `n/a`
✗ Skills do SDK TypeScript de Aptos são documentos de referência, sem implementação — `skills/sdk/typescript/ts-sdk-client/SKILL.md` · `n/a`
✗ Padrões de Move (objetos, fungible assets) são documentação de domínio blockchain, sem motor reaproveitável — `patterns/move/OBJECTS.md` · `n/a`

### archcore-ai/archcore-plugin — descartar

- Código: 96 arquivos, 44 KB; linguagens: sh 3 arq., tsx 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin multi-host que detecta o host pelo stdin JSON (cursor, copilot, codex, claude-code, opencode) e normaliza nomes de ferramenta MCP — `plugins/archcore/bin/lib/normalize-stdin.sh` · `archcore_hook_block`
✓ Guarda que impede hooks rodando dentro do cache de plugins do host, com caminhada limitada para cima procurando manifests — `plugins/archcore/bin/lib/plugin-cache-guard.sh` · `archcore_plugin_cache_guard`
✓ Detector de diretório de projeto 'funcionalmente vazio' (sem .md de pelo menos 200 bytes) — `plugins/archcore/bin/lib/empty-state.sh` · `archcore_is_functionally_empty`
✓ Hook em TypeScript para Claude Code que rastreia turnos, edições e planos em atoms e sugere o próximo passo — `plugins/archcore/hooks/next-step.tsx` · `nextStep`
✓ Heurísticas por regex (incluindo russo) para classificar prompt como decisão do usuário versus instrução de trabalho — `plugins/archcore/hooks/next-step.tsx` · `isDecision`
✓ Parser leve de comandos shell que detecta git push / gh pr create reais (não dry-run) para sinalizar push — `plugins/archcore/hooks/next-step.tsx` · `isPush`
✗ Repositório é quase todo Markdown de skills/método (SDD, ADR, PRD, grounding); código real são 3 scripts sh e 1 tsx — `plugins/archcore/skills/_shared/verdict-contract.md` · `SKILL.md`

### arescope/gemini-plugin-cc — descartar

- Código: 61 arquivos, 56 KB; linguagens: mjs 13 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Padrões menores já cobertos ou superados pelo plano: delegação a agente externo (27.8-27.12), gate de revisão (37.17), jobs em segundo plano (37.14) e reconciliação de processos órfãos (F20/F26.5). No máximo, a ideia de fingerprint da árvore para portões idempotentes e a checagem dupla do modo de permissão do subprocesso são detalhes que reforçam itens existentes, não justificam nova fase.
- Já no plano: 27.8, 27.9, 27.10, 27.14, 37.14, 37.17, F20 (20.1), 32.4

✓ Roda o agente externo `agy` em modo headless via spawnSync, com prompt entregue por stdin como evento stream-json e timeout com folga de backstop — `scripts/lib/agy.mjs` · `runAgy`
✓ Valida/normaliza aliases de modelo e nível de esforço e monta flags `--model=`/`--effort=` no formato `--nome=valor` para evitar injeção de flag — `scripts/lib/agy.mjs` · `buildAgyArgs`
✓ Parseia stdout stream-json do agy, extraindo o envelope de resultado, `conversation_id`, usage e `permission_mode` do evento init — `scripts/lib/agy.mjs` · `parseAgyOutput`
✓ Reforça modo somente-leitura do agy com overlay de settings e falha a execução se o modo de permissão reportado não for `request-review` (readOnlyViolated) — `scripts/lib/agy.mjs` · `buildAgyArgs`
✓ Spawna trabalhos longos como worker detached, grava prompt em arquivo para não estourar limite de argv e registra o pid para cancelamento — `scripts/gemini-companion.mjs` · `startBackgroundJob`
✓ Reconcilia jobs órfãos: marca como erro os 'running' cujo pid não está mais vivo (checando zumbis via /proc no Linux) — `scripts/lib/job-control.mjs` · `reconcileOrphanedJobs`
✓ Encerra árvore de processos de jobs da sessão no SessionEnd (taskkill /T /F no Windows, kill de grupo de processo no POSIX) — `scripts/session-lifecycle-hook.mjs` · `handleSessionEnd`
✓ Portão de revisão no Stop hook: fingerprint SHA-256 da árvore de trabalho para não re-rodar sobre as mesmas mudanças, falhando aberto com aviso explícito — `scripts/stop-review-gate-hook.mjs` · `workingTreeFingerprint`

### ariadne-coil/future-video-render-claude-plugin — descartar

- Código: 12 arquivos, 16 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de três subcomandos (submit, status, cancel) construída com argparse para interagir com a API do Future Video Studio — `plugins/future-video-studio/skills/render/scripts/future_video_render.py` · `build_parser`
✓ Envio multipart de arquivos de mídia junto com um request JSON para o endpoint /renders — `plugins/future-video-studio/skills/render/scripts/future_video_render.py` · `encode_multipart`
✓ Detecção de tipo MIME de upload por assinatura de bytes (JPEG, PNG, WEBP, WAV, MP3, MP4, PDF) — `plugins/future-video-studio/skills/render/scripts/future_video_render.py` · `detect_upload_mime_type`
✓ Proteção de exfiltração de chave: recusa enviar a API key para host fora da allowlist HTTPS, com escape via flag/env — `plugins/future-video-studio/skills/render/scripts/future_video_render.py` · `validate_agent_origin`
✓ Validação de que URLs de status/cancel vêm da resposta anterior e ficam sob /renders/ (evita SSRF básico) — `plugins/future-video-studio/skills/render/scripts/future_video_render.py` · `validate_render_url`
✓ Polling de job até estado terminal com intervalo e timeout configuráveis — `plugins/future-video-studio/skills/render/scripts/future_video_render.py` · `poll_job`
✓ Checagem de consistência entre assets declarados no JSON e arquivos enviados — `plugins/future-video-studio/skills/render/scripts/future_video_render.py` · `validate_asset_filenames`
✗ Skill é só documentação markdown com assets SVG; sem engine de render ou lógica de agentes no repositório — `plugins/future-video-studio/skills/render/SKILL.md` · `SKILL.md`

### arianlopezc/trabuco — descartar

- Código: 575 arquivos, 47 KB; linguagens: go 107 arq., java 28 arq., sh 8 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em Go sobre mcp-go com transporte stdio, redirecionando stdout interno para stderr para não colidir com JSON-RPC — `internal/mcp/server.go` · `Start`
✓ Orquestrador de migração com máquina de estados de 14 fases, gate de aprovação abstrato (CLI ou plugin), tags pré/pós por fase e rollback via reset hard — `internal/migration/orchestrator/orchestrator.go` · `Orchestrator`
✓ Gate de aprovação modelado como interface com ações approve/edit-and-approve/reject e recursão de retry segurando lock por PID — `internal/migration/orchestrator/orchestrator.go` · `Gate`
✓ Geradores determinísticos de arquivos para comandos add (entity, endpoint, etc.) que só criam arquivos e se recusam a sobrescrever — `internal/addgen/emit.go` · `emitFile`
✓ Geração de scaffolds Java de entidades para SQL e Mongo com repositorios Spring Data e migrações Flyway — `internal/addgen/entity.go` · `GenerateEntity`
✓ Validação pós-aplicação via funil de compilação/testes com rollback automático ao pre-tag quando falha — `internal/migration/orchestrator/orchestrator.go` · `RunPhase`
✓ Instruções do servidor MCP estratificam planos em camadas por módulo Maven e delegam a subagente planejador — `internal/mcp/server.go` · `registerAllTools`
✓ Verificação de evidência de origem em cada item aplicado como guarda fora de escopo — `internal/migration/orchestrator/orchestrator.go` · `VerifyEvidence`

### aristoapp/claude-membase — descartar

- Código: 64 arquivos, 64 KB; linguagens: ts 19 arq., cjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o padrão de spool durável com dedupe por hash e recuperação de inflight é um bom detalhe, mas o F18 (estado persistente) e o F22 (memória local com sqlite-vec) já cobrem isso em Rust e local. A marcação do contexto recuperado como dado não confiável (F14/F32.1) também já está no plano.
- Já no plano: F18, F22, F27, 32.1, 35.6

✓ Servidor MCP com ferramentas registerTool (add_memory, login, logout, get_status, set_project_config) que só encaminham a uma API remota autenticada por tokens OAuth — `src/mcp/server.ts` · `registerTool`
✓ CLI de login/logout/recall/remember que chama createClient contra apiUrl remota e não tem armazenamento local próprio — `src/cli.ts` · `commandRecall`
✓ Fila de captura durável em JSONL com lock por arquivo, dedupe por SHA-256 e recuperação de inflight stale, para envio atrasado ao serviço remoto — `src/spool/index.ts` · `flushSpool`
✓ Sanitização de texto antes de armazenar: redação de tokens (sk-, ghp_, xox), chaves, bearer e blocos privados — `src/sanitize/index.ts` · `sanitizeMembaseText`
✓ Resolução do escopo de projeto derivada do git remote (.git/config) com slug normalizado — `src/project/index.ts` · `resolveProjectSlug`
✓ Pré-fetch de contexto injetado no início da sessão, marcado como dado não confiável e com teto de caracteres — `src/format/index.ts` · `buildRecallContext`
✓ Hooks de transcript do Claude Code que alimentam a captura automática de conversas (consentimento em captureMode) — `src/hooks/transcript.ts` · `transcript`

### armosec/armoctl — descartar

- Código: 313 arquivos, 7 KB; linguagens: go 162 arq., sh 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Apenas a ideia de gerar documentação de skill a partir da árvore de comandos já está coberta (34.8 e 37.12); nada do código Go, acoplado à API do ARMO, é aproveitável.
- Já no plano: 34.8, 37.12 (skills geradas/carregamento progressivo); F21 e 34.5 já cobrem o lado de SOAR/incidentes

✓ CLI em Go/cobra com clusters de comandos (incidentes, vulns, posture) que chamam a API REST do ARMO via POST paginado — `cmd/attackchains/list.go` · `ListCmd`
✓ Fábrica de cliente HTTP compartilhada injetável nos comandos (chave de API e GUID de cliente) — `cmd/cliclient/client.go` · `ClientFor`
✓ Gerador que percorre a árvore de comandos cobra e escreve um skills/armoctl-<cluster>/SKILL.md por cluster registrado — `cmd/gen-skill-docs/main.go` · `renderSkill`
✓ Registro central de metadados de skill (nome, descrição, receitas, cheatsheet) preenchido por init de cada cluster — `cmd/attackchains/skill.go` · `skillmeta.Register`
✓ Módulo de segurança embutido na CLI com auditoria das ações perigosas — `internal/safety/safety.go` · `safety`
✓ Cliente HTTP interno com retry e paginação reutilizáveis — `internal/apiclient/retry.go` · `retry`
✓ Gerador de regras seccomp a partir de dados de runtime do produto — `cmd/seccomp/generate.go` · `generate`
✓ Mecanismos ECS (conectar cluster AWS via CloudFormation, patch wrapping de imagens) específicos do ARMO — `ecs/cluster/connect.go` · `connect`

### arnaudovproject/mutter — descartar

- Código: 202 arquivos, 179 KB; linguagens: py 3 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Python com ~30 subcomandos de validação estrutural de tarefas, planos, PRD e ADR em Markdown, retornando código de saída por erros/avisos — `scripts/mutter.py` · `validate_prd_file`
✓ Validador de plano que confere seções obrigatórias (Affected, Risks) e verifica existência real dos caminhos citados no repositório — `scripts/mutter.py` · `validate_plan_file`
✓ Parser de seções Markdown por headings '## ' usado como base de todas as validações — `scripts/mutter.py` · `parse_sections`
✓ Script que normaliza frontmatter das skills do Claude e regenera skills idênticas byte a byte para o Cursor — `scripts/sync_cursor_skills.py` · `build_claude_frontmatter`
✓ Plugin OpenCode que injeta bootstrap de roteamento na primeira mensagem do usuário e registra o diretório de skills no config — `.opencode/plugins/mutter.js` · `MutterPlugin`
✓ Structs de relatório de validação com nível error/warn e código de saída para CI — `scripts/mutter.py` · `Report`
✓ Verificação de comandos dentro de bloco cercado na seção Verify de tarefas — `scripts/mutter.py` · `verify_fenced_commands`
✗ Distribuição como plugin de marketplace para Claude/Codex/Cursor composta só de SKILL.md e comandos Markdown, sem código de runtime — `mutter-claude/.claude-plugin/plugin.json` · `plugin.json`

### arnav1906/intern-101 — descartar

- Código: 80 arquivos, 17 KB; linguagens: py 32 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Limpa transcrições .jsonl de sessões em JSON enxuto, filtrando tools mantidas (TOOL_KEEP), frases repetidas e injeções de skill — `plugins/intern-101-claude/scripts/chat_context_extractor.py` · `TOOL_KEEP`
✓ Resumo de chamadas de ferramenta para linhas curtas (Read/Write/Edit/Bash/Grep/Glob/WebFetch) — `plugins/intern-101-claude/scripts/chat_context_extractor.py` · `_summarise_tool`
✓ Extrai seções Markdown por cabeçalho ('Summary', 'Key Topics', 'Key Decisions & Findings') dos contextos do dia — `plugins/intern-101-claude/scripts/daily_update.py` · `_extract_sections`
✓ Detecta sessões novas comparando UUIDs de arquivos .jsonl com IDs já registrados nos .md do diretório de contextos — `plugins/intern-101-claude/scripts/extract_today.py` · `_get_known_session_ids`
✓ Une índices de contextos de raiz do git e do CWD, deduplicando por filename e pegando os 5 mais recentes — `plugins/intern-101-claude/scripts/catchup.py` · `_load_index`
✓ Bootstrap que grava helper para localizar o diretório de sessões do Claude (~/.claude/projects) por hash do caminho — `plugins/intern-101-claude/scripts/project_index_manager.py` · `find_project_dir`
✓ Empacota o plugin codex (manifest, skills, scripts) num zip instalável usando só a stdlib — `tools/build_codex.py` · `build`
✓ Hook de fim de turno que apenas lembra de rodar /extract-today se não houver contextos do dia — `plugins/intern-101-claude/hooks/stop_extract_prompt.py` · `main`

### arneesh/agent-protocols — descartar

- Código: 65 arquivos, 20 KB; linguagens: sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook de sessão injeta a meta-skill de descoberta de protocolos no contexto, apenas concatenando o conteúdo de um SKILL.md em JSON — `hooks/session-start.sh` · `SKILLS_DIR`
✓ Hook simplify-ignore esconde blocos de código com marcadores simplify-ignore-start/end substituindo por placeholders BLOCK_<hash> durante a sessão e restaurando no Stop — `hooks/simplify-ignore.sh` · `filter_file`
✓ Hook faz backup do original em cache com lock atômico por mkdir e recuperação de lock obsoleto (>60s) — `hooks/simplify-ignore.sh` · `file_id`
✓ Pós-edição expande placeholders com substituição bash nativa e fallback difuso quando o modelo altera o texto do placeholder — `hooks/simplify-ignore.sh` · `escape_glob`
✓ Suíte de testes bash extrai filter_file do hook com sed e valida 10 cenários (bloco único, multi-linha, HTML, JSON malformado, newline final) — `hooks/simplify-ignore-test.sh` · `assert_eq`
✓ Script de skill idea-refine só cria o diretório docs/ideas e emite um JSON de status, sem lógica real — `skills/idea-refine/scripts/idea-refine.sh` · `IDEAS_DIR`
✓ A maior parte do repositório são 65 arquivos de Markdown (SKILL.md, agentes, referências, comandos), com só 4 arquivos de shell — `AGENTS.md` · `AGENTS.md`

### arpan-k09/claude-voice-cue — descartar

- Código: 20 arquivos, 14 KB; linguagens: js 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o equivalente de notificação do zylos já está coberto por 31.6/35.10, e o gancho de notificação de permissão não agrega; hooks do laço do agente já em 37.3)

✓ Registra hooks nos eventos PermissionRequest e Notification do Claude Code editando ~/.claude/settings.json com backup e escrita atômica — `src/installer.js` · `install`
✓ Instalação idempotente: upsert que localiza a própria entrada pelo marcador claude-voice-cue sem tocar hooks de terceiros — `src/installer.js` · `upsertEventEntry`
✓ Desinstalação varre todos os eventos de hooks removendo só as entradas próprias — `src/installer.js` · `uninstall`
✓ TTS multiplataforma não bloqueante: say no macOS, espeak no Linux, PowerShell SAPI no Windows, sino como fallback — `src/notifier.js` · `speak`
✓ Caminho rápido no macOS pré-gera um .aiff com `say -o` e usa afplay para evitar o cold start do node/say — `src/installer.js` · `defaultGenerateAudio`
✓ CLI com subcomandos status/install/uninstall/test — `bin/claude-voice-cue.js` · `cmdInstall`
✓ Launcher do plugin faz spawn detached e unref para não bloquear a UI do editor — `scripts/cue.js` · `detachAndForget`

### arslan70/haytham — descartar

- Código: 167 arquivos, 72 KB; linguagens: py 10 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Praticamente nada: é um framework de prompts/validação de documentos para pipelines de ideia de negócio no Claude Code, não um runtime de agentes. A ideia de validação por schema de artefatos de sessão já é coberta de forma mais forte pelo livro de evidências (F14.4-14.5) e rastro (F14.6); compressão de contexto já aparece no 37.6/F35.8.
- Já no plano: F14.4-14.6, 37.6, 35.8

✓ Hooks bash que bloqueiam lançamento de subagentes se o arquivo de gate da fase anterior não existir (.haytham/session/phase-N/gate-decision.json) — `scripts/check_phase_prereqs.sh` · `check_prereq`
✓ Validador PostToolUse de JSON em .haytham/session/ baseado em dicionário de schemas com campos obrigatórios — `scripts/validate_schema.py` · `SCHEMAS`
✓ Validador de OpenSpec que checa estrutura, gramática de SHALL (verbos proibidos), Gherkin Given/When/Then e cobertura de IDs CAP-F-*/CAP-NF-* — `scripts/validate_openspec.py` · `validate_coverage`
✓ Detecção de domínios regulados por regex e alerta de frameworks de conformidade (HIPAA, PCI-DSS, COPPA, FERPA) em relatório de validação — `scripts/validate_som.py` · `validate_regulated_domain_safety`
✓ Verificação de consistência aritmética de valores de mercado (SOM) com razão maior que 2.0 entre seções — `scripts/validate_som.py` · `validate_som_arithmetic`
✓ CLI de compressão de markdown para economia de tokens, com detecção de tipo de arquivo e backup do original — `.agents/skills/caveman-compress/scripts/cli.py` · `compress_file`
✓ Benchmark de compressão medindo tokens salvos com tiktoken (o200k_base) e validação do par original/comprimido — `.agents/skills/caveman-compress/scripts/benchmark.py` · `benchmark_pair`
✓ Preservação de tags de evidência ([Verified:], [Estimate:], [Assumption]) entre arquivos de pesquisa a montante e o briefing — `scripts/validate_schema.py` · `validate_markdown`

### arturl95/merit-aktiva-skills — descartar

- Código: 38 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo de agente em Markdown, sem implementação — `agents/merit-bookkeeper.md` · `merit-bookkeeper`
✗ Árvore de 38 arquivos contém apenas .md, .json de plugin e LICENSE, com zero bytes de código em qualquer linguagem — `README.md` · `README`
✗ Skill de contabilidade estoniana com referências estáticas de documentação — `skills/estonian-bookkeeping/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin do Claude (pack de skills/agentes em Markdown) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Exemplo em formato de guia passo a passo (doc, não código) — `examples/post-domestic-sales-invoice.md` · `post-domestic-sales-invoice`
✗ Referência de alíquotas de IVA como texto estático — `skills/estonian-bookkeeping/references/vat-rates-2026.md` · `vat-rates-2026`

### arturnbull/designer-notes — descartar

- Código: 20 arquivos, 252 KB; linguagens: js 5 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador que copia skills e ferramentas para ~/.claude/skills, ~/.cursor e ~/.agents e registra hook PreToolUse no settings.json — `bin/cli.js` · `copyDir`
✓ Servidor HTTP local (porta 3847) que grava feedback em Markdown no projeto, com sanitize de filename e proteção de path traversal — `serve.js` · `tryListen`
✓ Script injetado na página com estado de comentários, edições de texto/CSS, undo/redo (limite 200) e persistência em localStorage — `designer-notes.js` · `captureUndoState`
✓ Hook PreToolUse que parses stdin JSON, valida o caminho do projeto e chama setup.js — `hook.sh` · `hookSpecificOutput`
✓ Setup determinístico: injeta <script src="designer-notes.js"> antes de </body>, detecta/inicia o servidor e cria changelog — `setup.js` · `injectScript`
✓ Arquivamento de feedback: move feedback-<data>.md para feedback-archive.md e sinaliza limpeza ao cliente por polling — `serve.js` · `clearSignal`
✗ Checador de atualização consultando o registry do npm com timeout de 2s e exit code sempre 0 — `check-update.js` · `checkForUpdate`

### arturseo-geo/cowork-backlink-intelligence — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ As skills são arquivos de instrução em Markdown (descoberta de links, domínios expirados, lacunas de concorrentes, verificação de links) — `skills/link-discovery/SKILL.md` · `link-discovery`
✓ Os comandos são Markdown de slash commands, não implementações — `commands/discover.md` · `discover`
✗ A árvore tem 21 arquivos e nenhum código-fonte em linguagem alguma (bytes de código: nenhuma) — `README.md` · `README.md`
✗ A pasta agents contém apenas um arquivo de prompt em Markdown para campanha de backlinks — `agents/link-campaign.md` · `link-campaign.md`
✗ O registro de falhas é um YAML de dados, não lógica executável — `failure_registry.yml` · `failure_registry.yml`
✗ Configuração de MCP é apenas um arquivo JSON de pontos de entrada — `.mcp.json` · `.mcp.json`
✗ É empacotado como plugin do Claude Code (.claude-plugin), sem Rust ou qualquer runtime próprio — `PROJECT_CONTEXT.md` · `PROJECT_CONTEXT.md`

### arturseo-geo/cowork-geo-plugin — descartar

- Código: 23 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore com 23 arquivos, nenhum arquivo de código-fonte (Rust, Python etc.) e bytes de código = nenhuma — `.claude-plugin/plugin.json` · `plugin.json`
✗ Conjunto de 'skills' definidos só como documentos Markdown (definições de prompt, não implementação) — `skills/geo-scoring/SKILL.md` · `SKILL.md`
✗ Comandos do Claude Code também só em Markdown — `commands/geo-score.md` · `geo-score.md`
✗ Registro de falhas em YAML declarativo, sem lógica que o processe — `failure_registry.yml` · `failure_registry.yml`
✗ Agente declarado como prompt em Markdown — `agents/weekly-geo-monitor.md` · `weekly-geo-monitor.md`
✗ Configuração MCP apenas como ponteiro de cliente, não servidor implementado — `.mcp.json` · `.mcp.json`

### arturseo-geo/cowork-seo-content-pipeline — descartar

- Código: 23 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Comandos do Claude Code definidos só como Markdown, sem implementação — `commands/audit.md` · `audit`
✓ Skills são apenas documentos de instruções em Markdown — `skills/keyword-research/SKILL.md` · `keyword-research`
✓ Configuração de MCP apenas declarativa, sem servidor implementado — `.mcp.json` · `mcp`
✓ Definição de plugin do Claude Code, novamente só metadados — `.claude-plugin/plugin.json` · `plugin`
✗ Nenhum arquivo de código encontrado: 23 arquivos, zero bytes de código em qualquer linguagem — `README.md` · `cowork-seo-content-pipeline`
✗ Arquivo de registro de falhas em YAML, sem lógica que o consuma — `failure_registry.yml` · `failure_registry`

### arturseo-geo/cowork-social-automation — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem 21 arquivos e nenhuma linguagem de código (0 bytes); nenhum trecho de código foi encontrado nos arquivos centrais — `README.md` · `README.md`
✗ Repositório é um pacote de prompts para Claude: skills em Markdown como gerador de posts e calendário editorial, sem implementação — `skills/post-generator/SKILL.md` · `SKILL.md`
✗ Comandos definidos apenas como texto em Markdown, sem lógica executável — `commands/generate.md` · `generate.md`
✗ Agente descrito só em Markdown (lote semanal de social media), sem engine ou runner — `agents/weekly-social-batch.md` · `weekly-social-batch.md`
✗ Registro de falhas é um YAML declarativo de configuração, não um mecanismo de código — `failure_registry.yml` · `failure_registry.yml`
✗ Empacotado como plugin do Claude com plugin.json e .mcp.json declarativos, sem servidor MCP implementado — `.claude-plugin/plugin.json` · `plugin.json`

### arturseo-geo/cowork-vps-ops — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore não contém nenhum arquivo de código executável (nada em .rs/.py/.sh); linguagens por bytes de código retornam 'nenhuma' e o tamanho é 0 KB — `README.md` · `NENHUM_SIMBOLO_DE_CODIGO`
✗ As 'skills' são só instruções em Markdown para um agente externo, não implementações reutilizáveis — `skills/log-analyser/SKILL.md` · `SKILL.md`
✗ As 'commands' são documentos de procedimento manual (backups, logs, nginx, health), não automação codificada — `commands/backups.md` · `backups.md`
✗ Há um registro declarativo de falhas em YAML, sem lógica de consumo no próprio repositório — `failure_registry.yml` · `failure_registry.yml`
✗ Empacotado como plugin do Claude Code com manifest e configuração MCP, apontando para agentes de terceiros — `.claude-plugin/plugin.json` · `plugin.json`
✗ Um agente único em Markdown (resumo semanal) sem qualquer mecanismo de orquestração — `agents/monday-digest.md` · `monday-digest.md`

### arturseo-geo/cowork-wordpress-publisher — descartar

- Código: 23 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agentes e comandos são prompts em Markdown para o plugin Claude, não implementação — `agents/full-publish.md` · `full-publish`
✓ Configuração de MCP é só um JSON de declaração, sem servidor implementado — `.mcp.json` · `mcp`
✓ Plugin é declarado por JSON de metadados, sem binários ou biblioteca — `.claude-plugin/plugin.json` · `plugin`
✗ Árvore não contém nenhum arquivo de código-fonte (.rs, .py, .ts etc.), só Markdown, YAML e JSON — `README.md` · `README`
✗ Mecanismo de registro de falhas é apenas um arquivo YAML de dados, sem lógica — `failure_registry.yml` · `failure_registry`
✗ Skills são documentos SKILL.md, sem código que possa ser reaproveitado — `skills/image-seo/SKILL.md` · `SKILL`

### arzitech/project-notion — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código-fonte; linguagens em bytes de código é 'nenhuma' e o trecho de arquivos centrais está vazio — `README.md` · `README.md`
✓ Skill em Markdown que documenta fluxo de planejamento de tarefas no Notion, sem código — `skills/plan-notion-task/SKILL.md` · `plan-notion-task`
✓ Skill em Markdown para implementar tarefas integradas ao Notion, apenas texto de instrução — `skills/implement-notion-task/SKILL.md` · `implement-notion-task`
✓ Skill em Markdown para inicializar um projeto com estrutura de banco no Notion — `skills/init-project-notion/SKILL.md` · `init-project-notion`
✓ Skill em Markdown para brainstorm de tarefas, sem lógica executável — `skills/brainstorm-notion-task/SKILL.md` · `brainstorm-notion-task`
✗ É um plugin do Claude definido só por manifesto JSON, sem qualquer implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Referências em Markdown descrevendo a estrutura de bancos de dados do Notion, apenas documentação — `skills/init-project-notion/references/notion-database-structure.md` · `notion-database-structure`
✗ Referências de contexto em Markdown para as skills, sem implementação — `skills/implement-notion-task/references/context.md` · `context.md`

### asaferdman23/career-brand-plugin — descartar

- Código: 21 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. O único código executável é um disparador de notificações de SO de 674 bytes; o zylos já tem canais de notificação (Telegram, bandeja do desktop) planejados nas fases F15/F31. As skills em Markdown não têm mecanismo novo.
- Já no plano: não

✓ Script bash de notificação por sistema operacional (osascript no macOS, notify-send no Linux, MessageBox via powershell.exe em outros) — `hooks/notify.sh` · `notify-send`
✓ Usa modo estrito de bash com `set -euo pipefail` — `hooks/notify.sh` · `set -euo pipefail`
✓ Detecta o sistema via `uname -s` num `case` — `hooks/notify.sh` · `uname`
✓ No macOS usa AppleScript para exibir notificação com título fixo 'Claude Code' — `hooks/notify.sh` · `osascript`
✓ No fallback Windows invoca powershell.exe com System.Windows.Forms para caixa de mensagem, suprimindo erros com `\|\| true` — `hooks/notify.sh` · `powershell.exe`
✓ Sempre silencia falhas de notificação (`>/dev/null 2>&1 \|\| true`), ou seja, melhor-esforço sem tratamento de erro — `hooks/notify.sh` · `powershell.exe`
✓ O repositório é um plugin Claude Code com skills em Markdown (skills/brand/SKILL.md, skills/career/SKILL.md) e hooks declarativos em JSON, sem lógica executável em linguagem de programação — `hooks/notify.sh` · `uname`

### apertura-ai/arquestra-claude-plugin — indisponível

repositório inexistente ou privado

### arxiv/2606.24937 — indisponível

repositório inexistente ou privado
